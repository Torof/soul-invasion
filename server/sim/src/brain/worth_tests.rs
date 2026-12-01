//! What a choice is worth (D61): the frame at zero changes nothing; the
//! fatigue's weight sends the tired to sleep where they are; the judge
//! weighs the same costs and lacks; the body tires with effort and rests.

use super::worth::{self, Apart, Night};
use super::{
    Food, HeardDays, Judged, Mind, News, Trial, TripChoice, Way, judge, need_kj_per_day,
    past_no_return, trip_turn,
};
use crate::content::{Content, Exertion, SPENT_POINT, Spent, Tiredness, Trips, Worth};
use crate::map::{Map, Terrain};
use crate::{Calendar, Gauge, Intention, Pos, World};

/// The sample content with the trips' choice at `percent` whatever the
/// will, the frame `worth`, the tiredness on.
fn rules(percent: u32, worth: Worth) -> Content {
    let mut rules = Content::sample();
    rules.needs.trips = Trips {
        stay_percent_by_will: vec![(0, percent)],
        go_on_percent_by_will: vec![(0, percent)],
        sleep_out_percent: 0,
        choice_beyond_minutes: 30,
    };
    rules.needs.tiredness = Some(Tiredness::placeholders());
    rules.needs.worth = worth;
    rules
}

/// The frame on, every weight at zero.
fn at_zero() -> Worth {
    Worth {
        shift_percent_by_permille: Worth::placeholders().shift_percent_by_permille,
        drowsy_from: 80,
        ..Worth::default()
    }
}

/// A field of grass, the camp at (5, 5), one body `tiles` east of it,
/// the clock run on to its point of no return.
fn far_out(rules: &Content, tiles: i32) -> World {
    let map = Map::filled(1000, 1000, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    world.spawn_body(Pos::new(5 + tiles, 5));
    let mut events = Vec::new();
    let id = world.bodies[0].id();
    while past_no_return(
        &world,
        rules,
        world.body(id).unwrap(),
        (Pos::new(5 + tiles, 5), Pos::new(5, 5)),
    )
    .is_err()
    {
        world.advance(10, rules, &mut events);
    }
    assert!(!world.is_night(rules));
    world
}

/// The trip's choice of the body of `world` in the state `(sleep,
/// tired)`, with its seed `seed`: what it chose, its chance, its balance.
fn turned(
    world: &mut World,
    rules: &Content,
    (sleep, tired): (u32, u32),
    seed: u64,
) -> (TripChoice, u32, i64) {
    world.bodies[0].condition.fatigue = Gauge::at(sleep);
    world.bodies[0].condition.weariness = Gauge::at(tired);
    let body = &world.bodies[0];
    let id = body.id();
    let mut mind = Mind::new(Pos::new(5, 5));
    let mut food = Food::default();
    food.refresh(world, rules);
    let mut news = Vec::new();
    trip_turn(
        world,
        rules,
        (id, body, body.pos()),
        &mut mind,
        (&food, seed, false),
        &mut news,
    );
    match news[..] {
        [
            News::Turned {
                choice,
                chance,
                balance,
                ..
            },
        ] => (choice, chance, balance),
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn the_frame_at_zero_leaves_every_trip_choice_as_the_will_gives_it() {
    // D61: the frame built once, reproducing today's behaviour; each piece
    // switched on later. Every state, every seed: the same choice, the
    // will's chance untouched, nothing weighed.
    for percent in [0, 30, 60, 100] {
        let off = rules(percent, Worth::default());
        let zero = rules(percent, at_zero());
        let (mut a, mut b) = (far_out(&off, 400), far_out(&zero, 400));
        for state in [(0, 0), (60, 30), (95, 100), (100, 100)] {
            for seed in 0..20 {
                let was = turned(&mut a, &off, state, seed);
                let is = turned(&mut b, &zero, state, seed);
                assert_eq!(was, is, "{percent} %, {state:?}, seed {seed}");
                assert_eq!((is.1, is.2), (percent, 0));
            }
        }
    }
}

#[test]
fn far_from_home_the_tired_sleep_where_they_are_more_than_the_rested() {
    // D61, the fatigue's weight: the same walk costs more to a tired body;
    // after a night it walks it rested.
    let rules = rules(30, Worth::placeholders());
    let mut world = far_out(&rules, 400);
    let (_, rested_chance, rested) = turned(&mut world, &rules, (40, 0), 1);
    let (_, tired_chance, tired) = turned(&mut world, &rules, (40, 90), 1);
    let (_, drowsy_chance, drowsy) = turned(&mut world, &rules, (98, 0), 1);
    assert_eq!(
        (rested, rested_chance),
        (0, 30),
        "rested: the will's chance"
    );
    assert!(tired > 0 && tired_chance > 30, "{tired} {tired_chance}");
    assert!(drowsy > 0 && drowsy_chance > 30, "{drowsy} {drowsy_chance}");
    // Nearer home, the same fatigue weighs less.
    let mut near = far_out(&rules, 250);
    let (_, _, nearer) = turned(&mut near, &rules, (40, 90), 1);
    assert!(0 < nearer && nearer < tired, "{nearer} against {tired}");
    // Over many draws, the tired stay out more often.
    let mut outs = |state| {
        (0..200)
            .filter(|&seed| turned(&mut world, &rules, state, seed).0 != TripChoice::Home)
            .count()
    };
    let (tired_outs, rested_outs) = (outs((40, 90)), outs((40, 0)));
    assert!(tired_outs > rested_outs, "{tired_outs} {rested_outs}");
}

#[test]
fn a_walk_costs_its_fatigue_felt_and_nothing_with_no_weight() {
    let mut rules = rules(30, Worth::placeholders());
    let cost = |rules: &Content, state| worth::walk_cost(rules, state, 120);
    assert!(cost(&rules, (0, 0)) < cost(&rules, (0, 50)));
    assert!(cost(&rules, (0, 50)) < cost(&rules, (0, 90)));
    // The need for sleep weighs only past `drowsy_from`.
    assert_eq!(cost(&rules, (0, 0)), cost(&rules, (60, 0)));
    assert!(cost(&rules, (60, 0)) < cost(&rules, (95, 0)));
    // Two hours at full fatigue all along: twice the weight an hour.
    let per_hour = i64::from(Worth::placeholders().tired_permille_per_hour);
    assert_eq!(cost(&rules, (0, 100)), 2 * per_hour);
    rules.needs.worth = at_zero();
    assert_eq!(cost(&rules, (100, 100)), 0);
}

#[test]
fn a_night_lacks_the_company_by_sociability_and_the_family_by_its_weights() {
    let mut rules = rules(30, at_zero());
    rules.needs.company = crate::content::Company::placeholders();
    rules.needs.family = crate::content::Family::placeholders();
    let alone_apart = Night {
        others: 0,
        spouse_here: false,
        apart: Apart {
            spouse: true,
            children: 2,
        },
    };
    assert_eq!(
        worth::night_ties(&rules, 100, alone_apart),
        0,
        "weights off"
    );
    rules.needs.worth.company_percent = 100;
    rules.needs.worth.family_percent = 100;
    // Alone: the whole day's need for the most sociable, nothing for the
    // loner; a spouse 250 and two children 100 each apart.
    assert_eq!(worth::night_ties(&rules, 100, alone_apart), 1000 + 450);
    assert_eq!(worth::night_ties(&rules, 0, alone_apart), 450);
    // At the fire with enough, its spouse there: nothing lacked.
    let home = Night {
        others: 6,
        spouse_here: true,
        apart: Apart::default(),
    };
    assert_eq!(worth::night_ties(&rules, 100, home), 0);
    rules.needs.worth.family_percent = 50;
    assert_eq!(worth::night_ties(&rules, 0, alone_apart), 225);
}

/// A trial of sleeping out judged: before and during `days` days each,
/// its gathered a day the day's need before and `gain` per mille of it
/// more during; its toil a day `toil` before and during.
fn judged_out(rules: &Content, world: &World, gain: i64, toil: (u64, u64)) -> (bool, Judged) {
    let body = &world.bodies[0];
    let per_year = world.calendar().days_per_cycle();
    let days = rules.needs.trials.days_for(Way::SleepOut.key(), per_year);
    let need = need_kj_per_day(rules, body);
    let mut mind = Mind::new(body.pos());
    let day = |kj: u64, toil: u64| super::Day {
        gathered_kj: kj,
        toil,
        ..super::Day::default()
    };
    let n = usize::try_from(days).unwrap();
    mind.days = vec![day(need, toil.0); n];
    let before = mind.ways;
    let before_days = mind.lately(days);
    mind.ways.sleep_out = true;
    let more = u64::try_from(i64::try_from(need).unwrap() * (1000 + gain) / 1000).unwrap();
    mind.days.extend(vec![day(more, toil.1); n]);
    let trial = Trial {
        way: Way::SleepOut,
        before,
        started_day: 0,
        before_days,
        heard: HeardDays::default(),
        caller: None,
        problem: None,
    };
    judge(rules, per_year, body, &mind, &trial)
}

#[test]
fn the_judge_takes_the_effort_lived_from_what_the_days_gave() {
    // D61: afterwards it judges with the same weights. A tenth of a day's
    // need more food a day, for a fifth more effort a day: given back.
    let rules = rules(30, Worth::placeholders());
    let world = far_out(&rules, 50);
    let (kept, judged) = judged_out(&rules, &world, 100, (100, 300));
    assert!(!kept && judged.turned, "{judged:?}");
    assert_eq!(judged.lost, 200);
    // The same food for the same effort: kept, nothing turned.
    let (kept, judged) = judged_out(&rules, &world, 100, (300, 300));
    assert!(kept && !judged.turned && judged.lost == 0, "{judged:?}");
    // Less effort for the same food is a gain.
    let (kept, judged) = judged_out(&rules, &world, 0, (300, 100));
    assert!(kept && judged.turned, "{judged:?}");
}

/// `minutes` of `exertion` on `spent` by the placeholders, a day of 7,200
/// ticks.
fn spent_after(mut spent: Spent, exertion: Exertion, minutes: u64) -> Spent {
    let t = Tiredness::placeholders();
    for _ in 0..minutes {
        t.spend(&mut spent, exertion, 5, 7_200);
    }
    spent
}

fn points(raw: u64) -> u64 {
    raw / SPENT_POINT
}

fn round(raw: u64) -> u64 {
    (raw + SPENT_POINT / 2) / SPENT_POINT
}

#[test]
fn short_fatigue_comes_fast_and_goes_fast_the_deep_one_slowly() {
    // The project lead, 1 December 2026: a short fatigue quick both ways,
    // its fall fast at first then slower; a deep one built by the whole
    // day, lowered mostly by a long rest or sleep.
    let walk = Exertion::Walk { load_permille: 0 };
    let rest = Exertion::Rest { asleep: false };
    let hour = spent_after(Spent::default(), walk, 60);
    assert_eq!((round(hour.short), round(hour.deep)), (30, 6));
    // Loaded, both rise faster; gathering and the hands slower.
    let loaded = spent_after(
        Spent::default(),
        Exertion::Walk {
            load_permille: 1000,
        },
        60,
    );
    assert_eq!((round(loaded.short), round(loaded.deep)), (45, 9));
    let gathered = spent_after(Spent::default(), Exertion::Gather, 60);
    let handled = spent_after(Spent::default(), Exertion::Hands, 60);
    assert!(points(gathered.short) < 30 && points(handled.short) < points(gathered.short));
    // At rest the short one falls fast at first, then slower.
    let five = spent_after(hour, rest, 5);
    let ten = spent_after(hour, rest, 10);
    let first = hour.short - five.short;
    let second = five.short - ten.short;
    assert!(first > second && second > 0, "{first} {second}");
    assert!(
        (9..=12).contains(&points(ten.short)),
        "{}",
        points(ten.short)
    );
    // The deep one barely moves in a short pause, falls once settled.
    assert!(
        hour.deep - five.deep < SPENT_POINT / 50,
        "{}",
        hour.deep - five.deep
    );
    let long = spent_after(hour, rest, 120);
    assert!(points(long.deep) <= 6 && points(long.short) == 0);
    // Asleep it falls faster than awake: an hour and a half to a third.
    let slept = spent_after(hour, Exertion::Rest { asleep: true }, 90);
    assert!(slept.deep < spent_after(hour, rest, 90).deep);
    assert_eq!(points(slept.deep), 2);
    // A long rest heals more than the same minutes in short pauses with
    // the walks between them: the walks spend again.
    let mut paused = hour;
    for _ in 0..6 {
        paused = spent_after(paused, rest, 10);
        paused = spent_after(paused, walk, 10);
    }
    let rested = spent_after(spent_after(hour, rest, 60), walk, 60);
    assert!(rested.deep < paused.deep, "{} {}", rested.deep, paused.deep);
}

#[test]
fn productivity_falls_smoothly_with_both_fatigues_and_no_step() {
    let t = Tiredness::placeholders();
    let at = |short: u64, deep: u64| {
        t.permille(Spent {
            short: short * SPENT_POINT,
            deep: deep * SPENT_POINT,
            sat_ticks: 0,
        })
    };
    assert_eq!(at(0, 0), 1000);
    // Every few points of either fatigue cost a little, never a jump.
    for p in 0..100 {
        for (a, b) in [(at(p, 0), at(p + 1, 0)), (at(0, p), at(0, p + 1))] {
            assert!(a >= b && a - b <= 16, "{p}: {a} {b}");
        }
    }
    for p in 0..97 {
        assert!(at(p, 0) > at(p + 3, 0) && at(0, p) > at(0, p + 3), "{p}");
    }
    assert_eq!((at(50, 0), at(100, 0), at(100, 100)), (930, 600, 420));
    // The world reads it: walking, gathering and the hands' gestures.
    let rules = rules(30, Worth::placeholders());
    let mut c = crate::Condition::healthy();
    assert_eq!(c.pace_percent(&rules.needs), 100);
    c.tiredness = Gauge::at(50);
    assert_eq!(c.pace_percent(&rules.needs), 93);
    c.weariness = Gauge::at(100);
    assert_eq!(c.pace_percent(&rules.needs), 65);
    assert_eq!(c.pace_at(&rules.needs, Spent::default()), 100);
}

#[test]
fn a_walk_in_the_world_tires_both_and_a_rest_heals_the_short_one() {
    let rules = rules(30, Worth::placeholders());
    let map = Map::filled(1000, 1000, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(5, 5));
    let mut events = Vec::new();
    world.queue(Intention::MoveTo {
        body: id,
        target: Pos::new(995, 5),
    });
    // An hour's walk: 300 ticks.
    world.advance(300, &rules, &mut events);
    assert!(world.bodies[0].pos().x < 900, "still walking");
    let c = &world.bodies[0].condition;
    let (short, deep) = (c.tiredness.points(), c.weariness.points());
    assert!(
        (29..=30).contains(&short) && (5..=6).contains(&deep),
        "{short} {deep}"
    );
    let effort = world.effort_today(id);
    assert!(effort.walking >= 290 && effort.felt > 0 && effort.slowed > 0);
    // Ten minutes sat: the short one to a third or so, the deep one kept.
    world.bodies[0].route.clear();
    world.bodies[0].goal = None;
    world.advance(50, &rules, &mut events);
    let c = &world.bodies[0].condition;
    assert!(
        (9..=12).contains(&c.tiredness.points()),
        "{}",
        c.tiredness.points()
    );
    assert!(deep - c.weariness.points() <= 1, "{deep}");
}

#[test]
fn rest_burns_its_share_effort_burns_more_and_thirst_follows_the_burn() {
    // D61, amended 1 December 2026: one effort drives the energy, the
    // thirst and the tiredness.
    let mut rules = rules(30, Worth::placeholders());
    rules.needs.rest_burn_percent = 70;
    rules.needs.gather_kj_per_hour = 620;
    rules.needs.thirst_by_burn = true;
    rules.needs.walk_j_per_m = 130;
    let map = Map::filled(100, 100, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(5, 5));
    let mut events = Vec::new();
    // An hour idle, awake: 70 % of an hour of need; thirst the same share.
    world.advance(300, &rules, &mut events);
    let day = world.effort_today(id);
    let need = rules.needs.need_j_per_day();
    let hour = need / 24;
    assert!(
        (hour * 70 / 100).abs_diff(day.burnt_j) < hour / 100,
        "{}",
        day.burnt_j
    );
    let idle_thirst = world.bodies[0].condition.thirst.points();
    let c = &world.bodies[0].condition;
    assert_eq!(
        c.burn_j_per_day(&rules.needs, Exertion::Rest { asleep: false }),
        need * 70 / 100
    );
    assert_eq!(
        c.burn_j_per_day(&rules.needs, Exertion::Gather),
        need * 70 / 100 + 620 * 24_000
    );
    assert!(idle_thirst >= 2, "{idle_thirst}");
    // Walking burns its metres on top, and thirst rises faster.
    let before = (
        world.effort_today(id).burnt_j,
        world.bodies[0].condition.thirst,
    );
    world.queue(Intention::MoveTo {
        body: id,
        target: Pos::new(95, 5),
    });
    world.advance(100, &rules, &mut events);
    let walked = world.effort_today(id).burnt_j - before.0;
    assert!(walked > hour * 70 / 100 / 3, "{walked}");
    let (toil, idle) = world.effort_today(id).thirst;
    let (toil_ticks, idle_ticks) = (world.effort_today(id).ticks, world.effort_today(id).idle);
    assert!(
        toil / u64::from(toil_ticks.max(1)) > idle / u64::from(idle_ticks.max(1)),
        "{toil}/{toil_ticks} {idle}/{idle_ticks}"
    );
    // Absent, the day's need is burnt whatever it does, as before.
    let old = Content::sample();
    assert_eq!(old.needs.rest_burn_percent, 100);
    assert!(!old.needs.thirst_by_burn);
}

/// What a body `spent` weighs with `full` rested minutes of walk ahead,
/// its hunger or thirst at `need` points, by the placeholders.
fn weighs(spent: Spent, full: u64, need: u64) -> worth::Pause {
    let tiredness = Tiredness::placeholders();
    worth::pause_or_walk(
        spent,
        &worth::Ahead {
            tiredness: &tiredness,
            exertion: Exertion::Walk { load_permille: 0 },
            full,
            per_day: 7_200,
            sat_percent: 100 + need,
        },
    )
}

fn spent(short: u64, deep: u64) -> Spent {
    Spent {
        short: short * SPENT_POINT,
        deep: deep * SPENT_POINT,
        sat_ticks: 0,
    }
}

#[test]
fn a_tired_body_pauses_when_rest_and_effort_cost_less_so_and_never_by_a_threshold() {
    // D61, the project lead, 1 December 2026: "plus il se repose et plus
    // ils sont reposés et plus leur productivité augmente"; short pauses
    // are wanted, and a long rest when the deep fatigue is heavy. Out of
    // breath on a walk: a short pause.
    match weighs(spent(80, 10), 180, 0) {
        worth::Pause::Rest { minutes } => assert!((4..=16).contains(&minutes), "{minutes}"),
        other @ worth::Pause::Walk { .. } => panic!("{other:?}"),
    }
    // Rested: nothing to weigh now, and a pause will come on the way,
    // after the best part of an hour; on a short walk, none.
    match weighs(spent(0, 0), 300, 0) {
        worth::Pause::Walk { again_in: Some(m) } => assert!((60..=200).contains(&m), "{m}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        weighs(spent(0, 0), 15, 0),
        worth::Pause::Walk { again_in: None }
    );
    assert_eq!(
        weighs(spent(30, 10), 10, 0),
        worth::Pause::Walk { again_in: None }
    );
    // The pause comes sooner the more tired.
    let again = |short| match weighs(spent(short, 0), 300, 0) {
        worth::Pause::Walk { again_in: Some(m) } => m,
        other => panic!("{other:?}"),
    };
    assert!(again(40) < again(20) && again(20) < again(0));
    // Hungry, a minute sat weighs more: it pauses later and shorter.
    let rest = |need| match weighs(spent(80, 10), 180, need) {
        worth::Pause::Rest { minutes } => minutes,
        worth::Pause::Walk { .. } => 0,
    };
    assert!(rest(100) < rest(0), "{} {}", rest(100), rest(0));
    // A deep fatigue that weighs heavy and a long way ahead: a long rest;
    // a short way ahead, or starving, none.
    let mut heavy = Tiredness::placeholders();
    heavy.deep_percent = vec![(0, 100), (50, 80), (100, 40)];
    let long = |full: u64, need: u64| {
        worth::pause_or_walk(
            spent(0, 90),
            &worth::Ahead {
                tiredness: &heavy,
                exertion: Exertion::Walk { load_permille: 0 },
                full,
                per_day: 7_200,
                sat_percent: 100 + need,
            },
        )
    };
    match long(480, 0) {
        worth::Pause::Rest { minutes } => assert!(minutes >= 30, "{minutes}"),
        other @ worth::Pause::Walk { .. } => panic!("{other:?}"),
    }
    assert!(matches!(long(30, 0), worth::Pause::Walk { .. }));
    assert!(matches!(long(480, 100), worth::Pause::Walk { .. }));
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one story: sat, weighed again, up, sat again"
)]
fn sat_to_rest_it_gets_up_when_a_need_presses_and_never_sits_again_at_once() {
    let rules = rules(30, Worth::placeholders());
    let map = Map::filled(1000, 1000, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(10, 10));
    world.bodies[0].condition.tiredness = Gauge::at(70);
    world.bodies[0].condition.weariness = Gauge::at(20);
    let mut mind = Mind::new(Pos::new(5, 5));
    let mut news = Vec::new();
    let walk = super::Decision {
        intention: Intention::MoveTo {
            body: id,
            target: Pos::new(900, 10),
        },
        why: super::Why::Home,
    };
    let body = world.bodies[0].clone();
    let sat = super::rest_or_walk(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        Some(walk.clone()),
        &mut news,
    );
    let sat = sat.expect("a decision");
    assert_eq!(sat.why, super::Why::Rest);
    assert!(matches!(sat.intention, Intention::MoveTo { target, .. } if target == body.pos()));
    let until = mind.resting.expect("resting").until;
    assert!(until > world.tick().0 && mind.wake_at == Some(until));
    assert!(matches!(
        news[..],
        [News::Rested {
            short: 70,
            deep: 20,
            gathering: false,
            ..
        }]
    ));
    // Weighed again as it is, two game minutes on, it stays sat, and
    // wakes again when its rest is over (a think clears the wake).
    mind.resting.as_mut().expect("resting").weigh_at = world.tick().0;
    mind.wake_at = None;
    assert!(super::still_resting(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        &mut news
    ));
    assert_eq!(mind.wake_at, Some(until));
    // Its rest nearly over, a rest no longer wins: it gets up, and
    // weighing again in the same state, it walks on.
    world.bodies[0].condition.tiredness = Gauge::at(15);
    let body = world.bodies[0].clone();
    mind.resting.as_mut().expect("resting").weigh_at = world.tick().0;
    assert!(!super::still_resting(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        &mut news
    ));
    assert!(matches!(news[..], [_, News::Stood { .. }]));
    let again = super::rest_or_walk(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        Some(walk.clone()),
        &mut news,
    );
    assert_eq!(again, Some(walk.clone()));
    // Sat again, then starving and parched: the minutes sat weigh double,
    // and if the rest no longer wins it gets up; the same weighing will
    // not sit it again at once.
    world.bodies[0].condition.tiredness = Gauge::at(70);
    let body = world.bodies[0].clone();
    news.clear();
    assert!(
        super::rest_or_walk(
            &world,
            &rules,
            (id, &body),
            &mut mind,
            Some(walk.clone()),
            &mut news
        )
        .is_some_and(|d| d.why == super::Why::Rest)
    );
    world.bodies[0].condition.hunger = Gauge::at(100);
    world.bodies[0].condition.thirst = Gauge::at(100);
    world.bodies[0].condition.tiredness = Gauge::at(40);
    let body = world.bodies[0].clone();
    // Two game minutes later, when it weighs again.
    if let Some(sat) = mind.resting.as_mut() {
        sat.weigh_at = world.tick.0;
    }
    let stays = super::still_resting(&world, &rules, (id, &body), &mut mind, &mut news);
    let after = super::rest_or_walk(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        Some(walk.clone()),
        &mut news,
    );
    assert!(
        stays || after == Some(walk.clone()),
        "got up, it does not sit again at once"
    );
    // Its rest over, it gets up.
    world.tick = crate::Tick(until);
    mind.resting = Some(super::Sat {
        since: 0,
        until,
        weigh_at: 0,
        exertion: Exertion::Walk { load_permille: 0 },
        full: 600,
    });
    assert!(!super::still_resting(
        &world,
        &rules,
        (id, &body),
        &mut mind,
        &mut news
    ));
    assert_eq!(mind.resting, None);
}
