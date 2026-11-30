//! What a choice is worth (D61): the frame at zero changes nothing; the
//! fatigue's weight sends the tired to sleep where they are; the judge
//! weighs the same costs and lacks; the body tires with effort and rests.

use super::worth::{self, Apart, Night};
use super::{
    Food, HeardDays, Judged, Mind, News, Trial, TripChoice, Way, judge, need_kj_per_day,
    past_no_return, trip_turn,
};
use crate::content::{Content, Tiredness, Trips, Worth};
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
    world.bodies[0].condition.tiredness = Gauge::at(tired);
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

#[test]
fn effort_tires_a_load_more_and_rest_rests_awake_slower_than_asleep() {
    let rules = rules(30, Worth::placeholders());
    let map = Map::filled(1000, 1000, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(5, 5));
    let mut events = Vec::new();
    world.queue(Intention::MoveTo {
        body: id,
        target: Pos::new(995, 5),
    });
    // A twentieth of a day walking.
    world.advance(360, &rules, &mut events);
    assert!(world.bodies[0].pos().x < 900, "still walking");
    let walked = world.bodies[0].condition.tiredness.points();
    let walk = Tiredness::placeholders().walk_per_day;
    assert!(
        (walk / 20 - 1..=walk / 20 + 1).contains(&walked),
        "{walked} after a twentieth of a day's walk"
    );
    let effort = world.effort_today(id);
    let (ticks, felt) = (effort.ticks, effort.felt);
    assert!(ticks >= 350 && felt > 0, "{ticks} {felt}");
    // Rest awake: down at its rate, an eightieth of a day.
    world.bodies[0].route.clear();
    world.bodies[0].goal = None;
    world.advance(90, &rules, &mut events);
    let rested = world.bodies[0].condition.tiredness.points();
    let awake = Tiredness::placeholders().rest_awake_per_day / 80;
    assert!(
        (awake - 1..=awake + 1).contains(&(walked - rested)),
        "{walked} then {rested}"
    );
    // A load tires more.
    let t = Tiredness::placeholders();
    let unloaded = t.effort_per_day((true, false, false), (0, 20_000)).unwrap();
    let loaded = t
        .effort_per_day((true, false, false), (10_000, 20_000))
        .unwrap();
    assert_eq!((unloaded, loaded), (480, 600));
    assert_eq!(t.effort_per_day((false, false, false), (0, 20_000)), None);
    assert!(t.rest_asleep_per_day > t.rest_awake_per_day);
}

#[test]
fn worn_out_a_body_walks_slower() {
    let rules = rules(30, Worth::placeholders());
    let mut c = crate::Condition::healthy();
    assert_eq!(c.pace_percent(&rules.needs), 100);
    c.tiredness = Gauge::at(50);
    assert_eq!(c.pace_percent(&rules.needs), 100);
    c.tiredness = Gauge::at(80);
    assert_eq!(c.pace_percent(&rules.needs), 70);
    c.tiredness = Gauge::at(100);
    assert_eq!(c.pace_percent(&rules.needs), 50);
    assert_eq!(c.pace_at(&rules.needs, 0), 100);
}

#[test]
fn the_tiredness_rises_fast_walking_and_falls_fast_at_rest_and_asleep() {
    // The project lead, 1 December 2026: "elle doit fluctuer et être un
    // danger rapidement, mais aussi très facilement redescendre avec le
    // sommeil et le repos". Four game hours of walk: about 80; under an
    // hour and a half sat: back to nothing; an hour asleep clears it.
    let t = Tiredness::placeholders();
    let hour = |per_day: u32| per_day / 24;
    assert_eq!(4 * hour(t.walk_per_day), 80);
    assert!(hour(t.gather_per_day) < hour(t.walk_per_day));
    assert!(hour(t.hands_per_day) < hour(t.walk_per_day));
    assert!(80 / hour(t.rest_awake_per_day) <= 2);
    assert!(hour(t.rest_asleep_per_day) >= 80);
}

/// A body of `world` at `tired` points with `full` rested minutes to walk.
fn weighs(world: &mut World, rules: &Content, tired: u32, full: u64) -> worth::Pause {
    world.bodies[0].condition.tiredness = Gauge::at(tired);
    worth::pause_or_walk(rules, &world.bodies[0], full)
}

#[test]
fn a_tired_body_rests_when_it_arrives_sooner_so_and_never_by_a_threshold() {
    // D61, the project lead, 1 December 2026: three hours of walk at 70 %
    // cost more than an hour sat and three at full pace.
    let rules = rules(30, Worth::placeholders());
    let mut world = far_out(&rules, 50);
    assert!(matches!(
        weighs(&mut world, &rules, 80, 180),
        worth::Pause::Rest { minutes } if (10..=90).contains(&minutes)
    ));
    // Tired but nearly there: it walks on, whatever its tiredness.
    assert_eq!(
        weighs(&mut world, &rules, 90, 10),
        worth::Pause::Walk { again_in: None }
    );
    // Rested on a short walk: nothing to weigh, ever.
    assert_eq!(
        weighs(&mut world, &rules, 0, 60),
        worth::Pause::Walk { again_in: None }
    );
    // Rested on a long walk: it sets off, and a halt will come on the way,
    // before it is worn out.
    match weighs(&mut world, &rules, 0, 600) {
        worth::Pause::Walk { again_in: Some(m) } => assert!((60..=300).contains(&m), "{m}"),
        other => panic!("{other:?}"),
    }
    // No tiredness in the content: never a rest.
    let mut off = rules.clone();
    off.needs.tiredness = None;
    assert_eq!(
        weighs(&mut world, &off, 100, 600),
        worth::Pause::Walk { again_in: None }
    );
}

#[test]
fn sat_to_rest_it_stays_until_its_rest_is_over_hungry_and_thirsty_too() {
    let rules = rules(30, Worth::placeholders());
    let map = Map::filled(1000, 1000, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(10, 10));
    world.bodies[0].condition.tiredness = Gauge::at(85);
    let mut mind = Mind::new(Pos::new(5, 5));
    let mut news = Vec::new();
    let walk = Some(super::Decision {
        intention: Intention::MoveTo {
            body: id,
            target: Pos::new(900, 10),
        },
        why: super::Why::Home,
    });
    let body = world.bodies[0].clone();
    let sat = super::rest_or_walk(&world, &rules, (id, &body), &mut mind, walk, &mut news);
    let sat = sat.expect("a decision");
    assert_eq!(sat.why, super::Why::Rest);
    assert!(matches!(sat.intention, Intention::MoveTo { target, .. } if target == body.pos()));
    let until = mind.resting.expect("resting");
    assert!(until > world.tick().0 && mind.wake_at == Some(until));
    assert!(matches!(news[..], [News::Rested { tired: 85, .. }]));
    // Hungry and thirsty, it stays sat: cut short, it would sit again
    // at once, every think.
    world.bodies[0].condition.hunger = Gauge::at(super::HUNGRY);
    world.bodies[0].condition.thirst = Gauge::at(super::THIRSTY);
    let body = world.bodies[0].clone();
    assert!(super::still_resting(&world, &rules, &body, &mut mind));
    world.tick = crate::Tick(until);
    assert!(!super::still_resting(&world, &rules, &body, &mut mind));
    assert_eq!(mind.resting, None);
}
