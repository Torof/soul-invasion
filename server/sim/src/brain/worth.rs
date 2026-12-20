//! What a choice is worth (D61; the project lead, 30 November 2026:
//! "avant d'agir, chacun compare ce qu'il espère y gagner, ce que ça lui
//! coûtera et ce qu'il risque, selon ce qu'il veut à ce moment-là et dans
//! l'état où il est, fatigué ou effrayé. Après coup, il juge avec les
//! mêmes poids").
//!
//! One frame, two readers. At the trip's choice ([`super::trip_turn`])
//! each option is worth its gain hoped less its cost less its risk, in
//! per mille of a day of need; the balance of staying out against going
//! home moves the will's chance by the content's curve, so that each body
//! keeps its own inclination and a weight at zero changes nothing. The
//! judge of a trial ([`super::judge`]) takes from the days it lived the
//! same costs and the same lacks, by the same weights.
//!
//! - **Gain**: the company and the family it would sleep with
//!   ([`night_ties`]: what it would lack, the weights a move is chosen
//!   with, by its sociability); the food it sees around it (an hour of the
//!   best plant in sight, the objective's piece, weight at zero).
//! - **Cost**: the walk home, now in the state it is in, or after a night
//!   of rest ([`walk_cost`]): the same walk costs more to a tired body. The
//!   day's other work is taken as the same whatever it chooses.
//! - **Risk**: nothing yet; it comes with fear, the next piece.
//!
//! What it knows, no more: its own state (an evident one), what it sees
//! around it (who lies within the fire's reach, the food in sight), and
//! who slept at its fire the last night it slept at home.

use crate::content::{Content, Exertion, SPENT_POINT};
use crate::map::Pos;
use crate::{Body, BodyId, World};

use super::{Mind, need_kj_per_day, paced_cm, tile_umin, within};

/// A choice's worth, in per mille of a day of need (D61).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Worth {
    /// What it hopes to gain.
    pub gain: i64,
    /// What it will cost.
    pub cost: i64,
    /// What it risks (nothing yet: fear comes next).
    pub risk: i64,
}

impl Worth {
    /// Its gain less its cost less its risk.
    pub fn value(self) -> i64 {
        self.gain - self.cost - self.risk
    }
}

/// Who a body would sleep with, as it knows it: the others within the
/// fire's reach, and what its own apart lack it tonight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Night {
    /// The others with it.
    pub others: u32,
    /// What its own lying elsewhere lack it, and it them, tonight, in per
    /// mille of a day of need, unweighed by the frame ([`night_here`]).
    pub apart: u64,
}

/// What a night lacks a body of sociability `sociable` in company and in
/// its own, in per mille of a day of need (D61; with D50's weights of
/// 30 November 2026, the project lead: "On va faire rentrer le poids de
/// la famille. Il y a aussi le poids de la solitude…"). The company too
/// few others leave it lacking
/// ([`crate::content::Company::lacking_hundredths`]), each other one
/// companion; its own apart ([`Night::apart`]: the laws a move is weighed
/// with, E1 and E2 of the cell, 16 December 2026; before, a spouse named
/// at a quarter of a day, each young child at a tenth, and a spouse
/// counting three companions). Each part by its weight in the frame
/// (`worth.company_percent`, `worth.family_percent`): zero, nothing.
pub(super) fn night_ties(rules: &Content, sociable: u8, night: Night) -> u64 {
    let (company, worth) = (&rules.needs.company, &rules.needs.worth);
    let alone = if worth.company_percent == 0 {
        0
    } else {
        company.lacking_hundredths(sociable, u64::from(night.others) * 100)
            * u64::from(worth.company_percent)
            / 100
    };
    alone + night.apart * u64::from(worth.family_percent) / 100
}

/// Whether the frame weighs the family or the company at all.
pub(super) fn weighs_ties(rules: &Content) -> bool {
    let worth = &rules.needs.worth;
    worth.on() && (worth.family_percent > 0 || worth.company_percent > 0)
}

/// What `id` would sleep with if it lay at `at` tonight, as it knows it
/// now: one reading for where it stands, its home or any place (the home
/// of one who lives alone, 16 December 2026; before, its home was read in
/// the last night it slept there, never redone when its home or its own
/// changed). Who lies there: one it sees now (within its sight) alive
/// within the fire's reach (`trials.imitate_tiles`) of `at`, and one of
/// its notebook it believes lives there ([`super::worlds::seen_at`]),
/// unless it sees it dead; its deaths known are struck from its notebook
/// at dawn (a death learnt today counts from tomorrow, a simplification,
/// said).
/// The others are the company; what its own lying elsewhere lack it and it
/// them is [`own_apart`] (E1 and E2 of the cell). Who its own are is its
/// notebook (D6), never the world's register.
pub(super) fn night_here(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &Mind),
    at: Pos,
) -> Night {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    let mut night = Night::default();
    let Some(body) = world.body(id) else {
        return night;
    };
    let me = body.pos();
    let sight = super::sight_at(world, rules, me);
    let seen = |b: &Body| within(b.pos(), me, sight);
    let lies = |who: BodyId| match world.body(who) {
        Some(b) if seen(b) && b.condition().vitality.points() == 0 => false,
        Some(b) if seen(b) && within(b.pos(), at, reach) => true,
        _ => {
            mind.close(who).is_some()
                && super::worlds::seen_at(mind, who).is_some_and(|p| within(p, at, reach))
        }
    };
    let infant = |who: BodyId| world.body(who).is_some_and(|b| world.is_infant(b, rules));
    let mut there: Vec<BodyId> = world
        .bodies()
        .iter()
        .filter(|b| seen(b))
        .map(Body::id)
        .chain(mind.own.iter().map(|c| c.who))
        .filter(|&b| b != id && lies(b) && !infant(b))
        .collect();
    there.sort_unstable();
    there.dedup();
    night.others = u32::try_from(there.len()).unwrap_or(u32::MAX);
    night.apart = own_apart(world, rules, (body, mind), &lies);
    night
}

/// Whether `body` lies with its own tonight, as it knows them now (law 1
/// of the nights out, 16 December 2026: home is the camp where its own
/// sleep): it has a figure, and where it lies none of its own is apart
/// ([`night_here`]: those it sees lying within the fire's reach, and
/// those it believes live there, [`super::worlds::seen_at`]).
pub(super) fn with_own(world: &World, rules: &Content, (body, mind): (&Body, &Mind)) -> bool {
    mind.attachment(world, rules, body, &|_| true)
        .figure
        .is_some()
        && night_here(world, rules, (body.id(), mind), body.pos()).apart == 0
}

/// What `body`'s own not `with` it tonight lack it, and it them, in per
/// mille of a day of need ([`night_here`]; E1 and E2 of the cell): its
/// figure apart, the figure's part of its intimate need at its attachment,
/// and as much for its figure without it at its rank among its ties; each
/// child of its own it cares for apart, the child's figure's part (the
/// curve at its age) at its care (D69). Its own are its notebook's.
pub(super) fn own_apart(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    with: &dyn Fn(BodyId) -> bool,
) -> u64 {
    let m = &rules.needs.moving;
    let im = u64::from(m.intimate_permille);
    let mut apart = 0;
    let held = mind.attachment(world, rules, body, &|_| true);
    if let Some(f) = held.figure.filter(|&f| !with(f)) {
        let part = u64::try_from(held.part).unwrap_or(0);
        let weight = u64::try_from(held.weight).unwrap_or(0);
        let lack = im * part / 1000 * weight / 100;
        let theirs = m.others_k_permille.map_or(0, |k| {
            let n = mind
                .ranks(world, rules, body, (&held, &|_| true))
                .iter()
                .find(|x| x.0 == f)
                .map_or(u64::MAX / 2, |x| x.1);
            lack * 1000 / (1000 + u64::from(k).saturating_mul(n)).max(1)
        });
        apart += lack + theirs;
    }
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    for c in mind
        .circle(rules)
        .filter(|c| c.child && c.who != body.id() && !with(c.who))
    {
        let age = u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year;
        let care = super::care_permille(rules, mind, age);
        let part = u64::from(rules.needs.ages.attachment_percent(age).min(100)) * 10;
        apart += im * part / 1000 * care / 1000;
    }
    apart
}

/// The metres a game hour of walk on the reference ground at the content's
/// speed (D32, D61), each counted as the real metres it stands for (lot
/// 1c, [`crate::content::Movement::walk_scale_permille`]): what a walk
/// ahead tires by the kilometre, an hour walked tiring as a real hour's
/// walk does.
pub(super) fn m_per_hour(world: &World, rules: &Content) -> u32 {
    let seconds_per_day = world.calendar().seconds_per_day();
    u32::try_from(
        u64::from(rules.movement.walk_speed_cm_per_s) * u64::from(seconds_per_day) / 2_400
            * rules.movement.walk_scale_permille(seconds_per_day)
            / 1000,
    )
    .unwrap_or(u32::MAX)
}

/// The minutes of walking `tiles` takes `body` at its pace on the
/// reference ground (a game minute a 1,440th of the game day).
pub(super) fn walk_minutes(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s);
    tiles.saturating_mul(tile_umin(world, cm)) / 1_000_000
}

/// What walking `minutes` costs a body starting with a need for sleep of
/// `sleep` points and a deep fatigue of `tired` points, in per mille of a
/// day of need (D61): each hour `worth.walk_permille_per_hour`, and
/// `worth.tired_permille_per_hour` more at full fatigue felt
/// ([`crate::content::Worth::felt`]), in proportion below; the fatigue
/// felt taken halfway between its start and its end, both gauges rising
/// as the body walks. Deep fatigue is the one felt on a long walk: the
/// short one comes and goes with the pauses.
pub(super) fn walk_cost(
    (rules, soi): (&Content, &super::soi::Soi),
    (sleep, tired): (u32, u32),
    minutes: u64,
    m_per_hour: u32,
) -> i64 {
    let worth = &rules.needs.worth;
    if worth.walk_permille_per_hour == 0 && worth.tired_permille_per_hour == 0 {
        return 0;
    }
    // The pressure for sleep rises by its law (D34, amended 1 December
    // 2026), at the pace it believes (lot 2).
    let sleep_up = u64::from(
        soi.sleep_after(rules, sleep, false, minutes)
            .saturating_sub(sleep.min(100)),
    );
    let tired_up = rules
        .needs
        .tiredness
        .as_ref()
        .and_then(|t| {
            t.per_hour(
                &rules.needs,
                Exertion::Walk {
                    load_permille: 0,
                    m_per_hour,
                },
            )
        })
        .map_or(0, |(_, deep)| {
            deep * soi.tires_deep(rules) / 1000 * minutes / 60 / SPENT_POINT
        });
    let rise = |up: u64, from: u32| u32::try_from((u64::from(from) + up).min(100)).unwrap_or(100);
    let start = worth.felt(sleep, tired);
    let end = worth.felt(rise(sleep_up, sleep), rise(tired_up, tired));
    let per_hour = u64::from(worth.walk_permille_per_hour) * 100
        + u64::from(worth.tired_permille_per_hour) * u64::from(start + end) / 2;
    i64::try_from(minutes * per_hour / 6_000).unwrap_or(i64::MAX)
}

/// The deep fatigue `body` will wake with after tonight's sleep: what it
/// has now, asleep through a night as long as the last it lived
/// (`night_ticks`, K8, 2 December 2026; before, the season's read on the
/// calendar), by the law it knows ([`crate::content::Tiredness::spend`],
/// ten minutes a step).
pub(super) fn rested(world: &World, rules: &Content, body: &Body, night_ticks: u64) -> u32 {
    let Some(tiredness) = &rules.needs.tiredness else {
        return 0;
    };
    let per_day = world.calendar().ticks_per_day();
    let step = per_day / 144;
    let mut spent = body.condition().felt_spent(&rules.needs);
    let mut gut = body.condition().gut_j;
    let passed = rules.needs.gut_j_per_hour() / 6
        * u64::from(body.condition().size_permille.min(1000))
        / 1000;
    for _ in 0..(144 * night_ticks / per_day.max(1)).min(144) {
        let fed = rules.needs.fed(gut);
        tiredness.spend(
            &rules.needs,
            &mut spent,
            Exertion::Rest { asleep: true, fed },
            step,
            per_day,
        );
        gut = gut.saturating_sub(passed);
    }
    u32::try_from(spent.deep / SPENT_POINT).unwrap_or(100)
}

/// What the trip's choice weighs, staying out against going home (D61):
/// both options' worth and the fatigue it feels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct TripWorth {
    /// Going home now.
    pub home: Worth,
    /// Staying out (or going on) tonight, home after a night's rest.
    pub out: Worth,
    /// The fatigue it feels now, 0 to 100.
    pub felt: u32,
}

/// The worth of going home now and of staying out tonight for `body` at
/// `here`, `home_tiles` from its home (D61). The walk home costs what it
/// costs now, or after tonight's rest ([`walk_cost`], [`rested`]); the
/// night is worth what it would lack it, here and at home by one reading
/// ([`night_here`]);
/// the food it sees (`food_kj`, an hour of the best plant in sight) by
/// `worth.food_percent`. The walk back from farther after going on is not
/// counted, nor the food hoped beyond: the objective's piece.
pub(super) fn trip_worth(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    (home_tiles, food_kj): (u64, Option<u64>),
) -> TripWorth {
    let c = body.condition();
    let (sleep, tired) = (c.fatigue.points(), c.deep_points(&rules.needs));
    let minutes = walk_minutes(world, rules, body, home_tiles);
    let mut trip = TripWorth {
        felt: rules.needs.worth.felt(sleep, tired),
        ..TripWorth::default()
    };
    let speed = m_per_hour(world, rules);
    trip.home.cost = walk_now_cost(world, rules, body, mind, home_tiles);
    let rest = rested(world, rules, body, mind.sky.night_ticks());
    trip.out.cost = walk_cost((rules, &mind.soi), (0, rest), minutes, speed);
    if weighs_ties(rules) {
        let out = night_here(world, rules, (id, mind), here);
        let at_home = night_here(world, rules, (id, mind), mind.ways.home);
        let lack = |night| i64::try_from(night_ties(rules, mind.sociable, night)).unwrap_or(0);
        trip.out.gain -= lack(out);
        trip.home.gain -= lack(at_home);
    }
    let food = u64::from(rules.needs.worth.food_percent);
    if food > 0
        && let Some(kj) = food_kj
    {
        let need = need_kj_per_day(rules, body).max(1);
        trip.out.gain += i64::try_from(kj * 1000 / need * food / 100).unwrap_or(0);
    }
    trip
}

/// What a walk of `tiles` set off now costs `body`, in per mille of a day
/// of need (D61, [`walk_cost`]): the part past the light at its pace in
/// the dark as it learnt it (3 December 2026, P3), in the state it is in.
pub(super) fn walk_now_cost(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &Mind,
    tiles: u64,
) -> i64 {
    let c = body.condition();
    let minutes = walk_minutes(world, rules, body, tiles);
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    let dark = minutes.saturating_sub(mind.light_umin / 1_000_000);
    let minutes_now = minutes.saturating_add(dark.saturating_mul(1000 - pace) / pace);
    walk_cost(
        (rules, &mind.soi),
        (c.fatigue.points(), c.deep_points(&rules.needs)),
        minutes_now,
        m_per_hour(world, rules),
    )
}

/// What a day's effort cost, in per mille of a day of need (D61): the
/// same weights as a walk's ([`walk_cost`]) over its ticks of effort and
/// the fatigue felt over them ([`World::effort_today`]).
pub(super) fn toil_of(world: &World, rules: &Content, effort: crate::Effort) -> u64 {
    let (ticks, felt) = (effort.ticks, effort.felt);
    let worth = &rules.needs.worth;
    let per_day = world.calendar().ticks_per_day().max(1);
    let hours_x100 = u64::from(worth.walk_permille_per_hour) * 100 * u64::from(ticks)
        + u64::from(worth.tired_permille_per_hour) * felt;
    hours_x100 * 24 / per_day / 100
}
