//! The one weighing (D61, amended 5 December 2026; the project lead: «
//! tout doit venir d'un choix du cerveau… Ce qu'on essaie de coder, c'est
//! des règles logiques de la façon de fonctionner du cerveau. Jamais tu
//! dois faire ça ou tu ne dois pas faire ça »).
//!
//! Away from its camp, a body compares its plans to the next dawn, each
//! priced in per mille of its day of need (kilojoules as their share of
//! its day's) by what it perceives and holds:
//!
//! - **Home now**: the walk home its map gives ([`Mind::walk_home`]), at
//!   its pace in the dark as it learnt it for the part past the light, in
//!   the state it is in ([`worth::trip_worth`]); the night with its
//!   family and company; hungry, the share of its hearth's reserve it
//!   knows of; the risk its beliefs put on that walk (the dark, as it
//!   accuses a walk set off in the light it sees now).
//! - **Lie here**: the walk home tomorrow, rested; the night with whom it
//!   would lie here; hungry, the food it sees and its hearth's share,
//!   which waits for it until the morning (a meal sooner is no more food;
//!   the pain of a hungry night is not priced: a simplification, named);
//!   the risk its beliefs put on a night out here ([`night_out_risk`]).
//! - **Stay and gather** (food in its sight, its store not met): lie here,
//!   and gather what the light left gives at the best plant it sees.
//! - **Go on looking** (no food in its sight, its store not met): lie out
//!   there, and what it hopes of the land it does not know, over the light
//!   left ([`Mind::hope_of_unknown`]).
//!
//! Each plan gathers during the light its walks leave: home gathers near
//! home what is left of the light once home (at the rate it sees here: a
//! simplification, named), so that in the morning the plans differ only by
//! the walk and the night, and at its point of no return only staying
//! gathers. The best plan wins: no dice (the project lead, 5 December
//! 2026). Its will is a weight of its own: the cautious count the risk
//! heavier (`worth.risk_percent_by_will`), the bold the hope of the
//! unknown (the will already weighs [`Mind::hope_of_unknown`]).
//!
//! Without a way home it knows (lost in the dark: it came where it thought
//! its camp was and neither sees nor hears it), going home is no plan: it
//! has nowhere to aim.

use super::{
    Body, BodyId, Content, Mind, Pos, Store, World, best_in_sight_kj, dark_risk, holds_dark,
    light_seen, need_kj_per_day, octant, plant_sight_at, today_u32, too_dark, walk_accused, within,
    worth,
};
use crate::memory::{Clue, Record, Sign};

/// The plans a body away weighs ([`plans`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plan {
    /// Home now.
    Home,
    /// Lie where it stands tonight, gathering what it sees while the
    /// light lasts.
    Stay,
    /// Go on looking farther, and lie out there.
    On,
    /// Lie where it stands tonight, gathering nothing.
    Lie,
}

/// Each plan's worth to the next dawn, in per mille of its day of need
/// (D61's unit: a kilojoule is a thousandth of its day's kilojoules over
/// a thousand); `None` for a plan it cannot make.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Plans {
    pub home: Option<i64>,
    pub stay: Option<i64>,
    pub on: Option<i64>,
    pub lie: i64,
    /// The fatigue it felt as it weighed (D61's `felt`).
    pub felt: u32,
}

impl Plans {
    /// The plan worth most; a tie goes to the first of home, stay, go on,
    /// lie.
    pub fn best(&self) -> Plan {
        let mut best = (Plan::Lie, self.lie);
        for (plan, worth) in [
            (Plan::On, self.on),
            (Plan::Stay, self.stay),
            (Plan::Home, self.home),
        ] {
            if let Some(w) = worth
                && w >= best.1
            {
                best = (plan, w);
            }
        }
        best.0
    }

    /// The best plan out against home (the balance D61 told; home with no
    /// way: the best plan out).
    pub fn balance(&self) -> i64 {
        let out = [self.stay, self.on]
            .into_iter()
            .flatten()
            .fold(self.lie, i64::max);
        out - self.home.unwrap_or(0)
    }
}

/// What a body weighs with that the caller knows (the thought's own
/// reading).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Seen {
    /// It is hungry.
    pub hungry: bool,
    /// It sees food around it ([`super::sees_food`]).
    pub sighted: bool,
    /// What it still wants to gather today, in kilojoules (its store not
    /// met; 0: met).
    pub wanted_kj: u64,
    /// The share of its hearth's reserve it knows of, in kilojoules.
    pub hearth_kj: u64,
    /// The walk home it would make from here, in tiles, as its map gives
    /// it; `None` when it knows no way home (lost).
    pub home_tiles: Option<u64>,
}

/// The weight of a risk for a body of `will`, in per cent
/// (`worth.risk_percent_by_will`; empty, 100).
pub(super) fn caution_percent(rules: &Content, will: u8) -> i64 {
    let curve = &rules.needs.worth.risk_percent_by_will;
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return 100;
    };
    let w = i64::from(will);
    if w <= i64::from(first.0) {
        return i64::from(first.1);
    }
    for pair in curve.windows(2) {
        let ((a, va), (b, vb)) = (pair[0], pair[1]);
        let (a, va, b, vb) = (i64::from(a), i64::from(va), i64::from(b), i64::from(vb));
        if (a..b).contains(&w) {
            return va + (vb - va) * (w - a) / (b - a);
        }
    }
    i64::from(last.1)
}

/// The plans of `id` at `here`, its camp `camp` ([`Plans`]).
pub(super) fn plans(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    seen: Seen,
) -> Plans {
    let need_kj = need_kj_per_day(rules, body);
    let need = i64::try_from(need_kj.max(1)).unwrap_or(i64::MAX);
    // Kilojoules in per mille of its day.
    let pm = |kj: i64| kj.saturating_mul(1000) / need;
    let caution = caution_percent(rules, mind.will);
    let tiles = seen.home_tiles.unwrap_or(0);
    let tw = worth::trip_worth(world, rules, (id, body, here), mind, (tiles, None));
    let dark = too_dark(world, rules, here);
    let light_min = if dark { 0 } else { mind.light_umin / 1_000_000 };
    let walk_min = worth::walk_minutes(world, rules, body, tiles);
    // A night out, its beliefs say, is dangerous by the hour out in it:
    // lying here, the night it has left; walking home, the part of its walk
    // in the dark, at its learnt pace there, out at night all the same (the
    // belief says « out at night », lying or walking), read as it perceives
    // here (alone, far...: a simplification, named, the walk nearing its
    // camp read as here).
    let night_risk = night_out_risk(world, rules, (id, body, here, camp), mind, memory, None);
    let (night_left, night_whole) = night_ahead(world, mind);
    let lie_risk =
        night_risk * i64::try_from(night_left * 1000 / night_whole.max(1)).unwrap_or(1000) / 1000;
    // Hungry, a meal tonight: at its hearth, or what it sees here; at most
    // its hunger.
    let hunger_kj = if seen.hungry {
        u64::from(body.condition().hunger.points()) * need_kj.max(1) / 100
    } else {
        0
    };
    let sight_kj = if seen.sighted {
        best_in_sight_kj(world, rules, here, mind).unwrap_or(0)
    } else {
        0
    };
    // Food lying in its sight: picked up, not gathered.
    let lying_kj: u64 = if seen.sighted {
        let sight = plant_sight_at(world, rules, here);
        mind.food
            .values()
            .filter(|(p, _)| within(*p, here, sight))
            .map(|&(_, kj)| kj)
            .sum()
    } else {
        0
    };
    let meal = |kj: u64| pm(i64::try_from(kj.min(hunger_kj)).unwrap_or(i64::MAX));
    // What gathering gives over `minutes` of light at `rate` kilojoules an
    // hour, its picking burn taken, at most what it wants.
    let burn = i64::try_from(mind.effort_j.1 / 1000).unwrap_or(0);
    let gathered = |rate: i64, minutes: u64| {
        let net = (rate - burn).max(0) * i64::try_from(minutes).unwrap_or(0) / 60;
        pm(net.min(i64::try_from(seen.wanted_kj).unwrap_or(i64::MAX)))
    };
    let rate_here = i64::try_from(sight_kj).unwrap_or(0);
    // Its hearth's share waits for it: lying out, it eats it when it is
    // home in the morning, after the walk `trip_worth` prices; going home
    // now only eats it sooner, and a meal sooner is no more food. What it
    // sees here it eats besides, its hunger the bound of both.
    // The cold of the night left, weighed as any lack (the night weighed,
    // 12 December 2026): lying here, as much as the fires near it spare it
    // of it; at home, whole (no fire it knows warms its home). Priced as
    // D66 prices the cold felt, the time it takes to undo.
    let cold = night_cold_ahead(world, rules, mind);
    let lie_cold = cold * i64::from(1000 - world.warmth_permille(id)) / 1000;
    let lie = tw.out.value() + meal(sight_kj + lying_kj + seen.hearth_kj)
        - lie_risk * caution / 100
        - lie_cold;
    let home = seen.home_tiles.map(|_| {
        let base = tw.home.value()
            + meal(seen.hearth_kj)
            + gathered(rate_here, light_min.saturating_sub(walk_min));
        // Being lost costs it the night out it would then lie, as this
        // weighing prices lying out against home.
        let walk = dark_walk_price(
            world,
            rules,
            (body, here, camp),
            (mind, memory),
            (walk_min, light_min),
            (night_risk, (base - lie).max(0)),
        );
        base - walk - cold
    });
    let stay = (seen.sighted && seen.wanted_kj > 0 && light_min > 0).then(|| {
        let picked = pm(i64::try_from(lying_kj.min(seen.wanted_kj)).unwrap_or(i64::MAX));
        lie + gathered(rate_here, light_min).max(picked)
    });
    let on = (!seen.sighted && seen.wanted_kj > 0 && light_min > 0)
        .then(|| {
            let (dx, dy) = (here.x - camp.x, here.y - camp.y);
            let dir = u8::try_from(octant(dx, dy)).unwrap_or(0);
            mind.hope_of_unknown(world, rules, (id, dir))
        })
        .filter(|&hope| hope > 0)
        .map(|hope| lie + gathered(hope + burn, light_min));
    Plans {
        home,
        stay,
        on,
        lie,
        felt: tw.felt,
    }
}

/// What a walk of `walk_min` minutes from `here`, `light_min` minutes of
/// light left, costs it in the dark, in per mille of its day of need, by
/// its will's caution ([`caution_percent`]): the walk's share of the night
/// ([`dark_share`] of its [`dark_minutes`]) out at night, at
/// `night_risk`, the risk its beliefs put on a night out
/// ([`night_out_risk`]), and its belief of the dark ([`dark_walk_risk`]);
/// learnt by its count (P, the night weighed, 12 December 2026), the
/// share of its walks so far that ended lost × `lost_price`, what being
/// lost would cost it. Its belief of the dark prices the walk by its
/// minutes in the dark, as the night out is priced by the hours out in it
/// (6 December 2026: a flat price laid bodies down a minute from their
/// fire, to dodge a small chance of the very night out they chose;
/// measured, the lost grow with the walk: 1 in 288 under 3 minutes, 11 %
/// beyond half an hour). The walk home of [`plans`] and an ember fetched
/// (block 2, lot L4) are priced by it alike.
pub(super) fn dark_walk_price(
    world: &World,
    rules: &Content,
    (body, here, camp): (&Body, Pos, Pos),
    (mind, memory): (&Mind, &Store),
    (walk_min, light_min): (u64, u64),
    (night_risk, lost_price): (i64, i64),
) -> i64 {
    // A walk that ends past the light, set off in the light it sees.
    let walk_dark = walk_min > light_min;
    let counted = super::fears::on(rules);
    let dark_risk_walk = if walk_dark && !counted {
        dark_walk_risk(world, rules, (body, here, camp), mind, memory, 0)
    } else {
        0
    };
    let walk_share = dark_share(world, mind, dark_minutes(mind, (walk_min, light_min)));
    let lost = if walk_dark && counted {
        dark_walk_risk(world, rules, (body, here, camp), mind, memory, lost_price)
    } else {
        0
    };
    ((dark_risk_walk + night_risk) * walk_share / 1000 + lost) * caution_percent(rules, mind.will)
        / 100
}

/// The cold the night left will raise in a body out of every warmth, in
/// per mille of its day of need (the night weighed, 12 December 2026): the
/// night's cold of the season (`cold_per_day_at_night` ×
/// `cold_season_percent`) over the share of the night left, at most a
/// full gauge, priced as D66 prices the cold felt: the time its relief
/// takes (a point of the gauge is `1,000 / cold_relief_per_day` per mille
/// of a day). 0 without a cold of the night or its relief.
pub(super) fn night_cold_ahead(world: &World, rules: &Content, mind: &Mind) -> i64 {
    let needs = &rules.needs;
    let relief = i64::from(needs.cold_relief_per_day);
    if relief == 0 {
        return 0;
    }
    let (left, whole) = night_ahead(world, mind);
    let per_day = world.calendar().ticks_per_day().max(1);
    let rise = u64::from(crate::night_cold(needs, world.time().season));
    let points = (rise * left.min(whole) / per_day).min(100);
    i64::try_from(points).unwrap_or(100) * 1000 / relief
}

/// The risk, in per mille of its day of need, its belief of the dark puts
/// on a walk home set off now from `here` (1 December 2026, D61's risk): the
/// belief's strength × `acting.fear_tenths`, if every suspect holds of the
/// walk as it perceives it ([`walk_accused`]); none without the belief.
/// Learnt by its count (P, 12 December 2026): the share of its walks so
/// that ended lost × `lost_price`, what being lost would cost it.
pub(super) fn dark_walk_risk(
    world: &World,
    rules: &Content,
    (body, here, camp): (&Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    lost_price: i64,
) -> i64 {
    let Some(learning) = rules.needs.learning.as_ref() else {
        return 0;
    };
    let Some(held) = holds_dark(rules, mind) else {
        return 0;
    };
    let light = light_seen(world, rules, here);
    let accused = matches!(memory.get(held.access.record), Some(Record::Belief { suspects, .. })
        if walk_accused(world, rules, (body, here, camp), suspects, Some(light)));
    if !accused {
        return 0;
    }
    if super::fears::night_kind(rules, held.kind).is_some() {
        return super::fears::weight(world, rules, held, lost_price);
    }
    let cycle = world.calendar().days_per_cycle();
    dark_risk(rules, held.strength_on(learning, today_u32(world), cycle))
}

/// The risk, in per mille of its day of need, its beliefs put on a night
/// lying out at `here` (5 December 2026): each belief it holds of a harm that
/// comes to a body lying out ([`night_out_kinds`]), by its strength ×
/// `acting.fear_tenths` (as any fear), in the share of its suspects that
/// hold of this night as it perceives it (alone or not, far from its camp
/// or not, under trees, the moon, the season): lighter in company and
/// near its camp when the belief accuses being alone and far. A suspect of
/// the light one sets off in, or of a load, says nothing of a night lying
/// down and is not counted. No such belief, no risk: the ignorant make the
/// error.
///
/// `night`: whom it would lie with here ([`worth::night_here`]), when the
/// caller counted it already; else counted here, once (the cost study of
/// 6 December 2026: [`out_kj`] counted it, then each belief again).
pub(super) fn night_out_risk(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    memory: &Store,
    night: Option<worth::Night>,
) -> i64 {
    let Some(learning) = rules.needs.learning.as_ref() else {
        return 0;
    };
    let kinds = night_out_kinds(rules);
    if kinds.is_empty() {
        return 0;
    }
    let cycle = world.calendar().days_per_cycle();
    let day = today_u32(world);
    let night = std::cell::Cell::new(night);
    let alone = || {
        let n = night
            .get()
            .unwrap_or_else(|| worth::night_here(world, rules, (id, mind), here));
        night.set(Some(n));
        n.others == 0
    };
    let far = std::cell::OnceCell::new();
    let mut risk = 0;
    for held in mind
        .learner
        .beliefs
        .iter()
        .filter(|h| kinds.contains(&h.kind))
    {
        let Some(Record::Belief {
            sign: Sign::Fear,
            suspects,
            ..
        }) = memory.get(held.access.record)
        else {
            continue;
        };
        let (counted, holding) = out_holding(
            world,
            rules,
            suspects,
            (&alone, &|| {
                *far.get_or_init(|| night_far(world, rules, (body, here, camp), mind))
            }),
            here,
        );
        if counted == 0 || holding == 0 {
            continue;
        }
        // Learnt by its count (P, the night weighed, 12 December 2026):
        // the share of its nights out so that ended in a death × its own
        // death; before, its strength × `fear_tenths`.
        let weight = if super::fears::night_kind(rules, held.kind).is_some() {
            super::fears::weight(
                world,
                rules,
                held,
                super::fears::death_permille(world, rules),
            )
        } else {
            dark_risk(rules, held.strength_on(learning, day, cycle))
        };
        risk += weight * holding / counted;
    }
    risk
}

/// Of a belief of a night out's `suspects`, how many a night lain at
/// `here` is judged by (`counted`: neither the light set off in nor the
/// load) and how many hold there (`alone`: nobody with it; `far`: its walk
/// home far).
pub(super) fn out_holding(
    world: &World,
    rules: &Content,
    suspects: &[crate::memory::Suspect],
    (alone, far): (&dyn Fn() -> bool, &dyn Fn() -> bool),
    here: Pos,
) -> (i64, i64) {
    let (mut counted, mut holding) = (0_i64, 0_i64);
    for s in suspects {
        let holds = match s.clue {
            Clue::SetOffLight(_) | Clue::Loaded => continue,
            Clue::Alone => alone(),
            Clue::Walk(w) => far() == (w == 1),
            Clue::Woods => world.map().get(here) == Some(crate::map::Terrain::Forest),
            Clue::Moon => world.moon_lights(rules),
            Clue::Season(season) => super::season_of_day(world, super::today(world)) == season,
            _ => false,
        };
        counted += 1;
        holding += i64::from(holds);
    }
    (counted, holding)
}

/// Whether lying at `here` is far from its camp: its walk home there is
/// the content's `lost.far_minutes` or more (the same « far » its
/// episodes note; a seer of a body a beast killed judges « far » so,
/// [`super::learning::seer_reads`]).
pub(super) fn night_far(
    world: &World,
    rules: &Content,
    (body, here, _camp): (&Body, Pos, Pos),
    mind: &Mind,
) -> bool {
    let far_minutes = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.lost.as_ref())
        .map_or(u64::MAX, |l| u64::from(l.far_minutes));
    worth::walk_minutes(world, rules, body, mind.walk_home(rules, here)) >= far_minutes
}

/// The kinds of problem whose harm comes to a body lying out at night
/// (5 December 2026): a death by a beast (the learning's `beast`), the
/// placeholder of the real animals to come.
pub(super) fn night_out_kinds(rules: &Content) -> Vec<u8> {
    rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.beast.as_ref())
        .and_then(|b| rules.needs.problems.kind_of(&b.problem))
        .into_iter()
        .collect()
}

/// The minutes a walk of `walk_min` minutes at its day's pace walks in
/// the dark, `light_min` minutes of light left: the part past the light,
/// at its pace in the dark as it learnt it ([`Mind::night_pace`]; its
/// day's pace if it never walked in the dark). The walk home of [`plans`]
/// and a search of a way round in the dark (the dark weighed, 8 December
/// 2026) read it alike.
pub(super) fn dark_minutes(mind: &Mind, (walk_min, light_min): (u64, u64)) -> u64 {
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    walk_min.saturating_sub(light_min) * 1000 / pace
}

/// The share of the night ahead as `mind` knows it ([`night_ahead`]), in
/// per mille of the whole night, that `dark_min` minutes of walking in the
/// dark spend ([`dark_minutes`]): the measure its beliefs price a walk in
/// the dark by, as a night out by the hours out in it (6 December 2026).
pub(super) fn dark_share(world: &World, mind: &Mind, dark_min: u64) -> i64 {
    let (night_left, night_whole) = night_ahead(world, mind);
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let ticks = dark_min * per_minute;
    i64::try_from(ticks.min(night_left) * 1000 / night_whole.max(1)).unwrap_or(1000)
}

/// The night ahead of a body as it knows it (its [`super::Sky`], never the
/// calendar), in ticks: what is left of it and its whole length. By day,
/// the whole night lies ahead; in the night, the night it last lived less
/// what passed since it saw the sky darken. A body that never lived a
/// night counts one tick of a night of one: a night out is the whole.
pub(super) fn night_ahead(world: &World, mind: &Mind) -> (u64, u64) {
    let whole = mind.sky.night_ticks().max(1);
    let now = world.tick().0;
    let left = match (mind.sky.dusk, mind.sky.dawn) {
        (Some(dusk), dawn) if dawn.is_none_or(|d| dusk > d) => {
            whole.saturating_sub(now.saturating_sub(dusk))
        }
        _ => whole,
    };
    (left, whole)
}

/// What a night lying out at `here` costs `id` against its night at home,
/// in kilojoules of its day (the one weighing, 5 December 2026): the
/// company and family it would lack lying here ([`worth::night_here`])
/// beyond what it lacked the last night it slept at home, and the risk its
/// beliefs put on a night out here ([`night_out_risk`]), by its caution.
/// A place it would gather at and lie at tonight is priced as here: whom
/// it would lie with there, it does not know. `u64::MAX` (no such plan):
/// the frame off.
///
/// A child that lives by another's voice lies not out by choice (D69,
/// step 3): `u64::MAX` too, but while its search of a way round home goes
/// on (the dark weighed, 8 December 2026; the project lead: « encore une
/// règle écrite… Il va falloir réfléchir à un système »). Then its night
/// out is priced, and what it weighs going on against: the same, and the
/// law of attachment, its figure lying elsewhere tonight (« ma figure dort
/// là-bas »): its force ([`super::attachment_force_in`]), the alarm whole
/// in the dark. Before, its price was without end, and the light written
/// cut its search instead. Computed only then: its walks by day are
/// weighed as before.
pub(super) fn out_kj(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    memory: &Store,
) -> u64 {
    if !rules.needs.worth.on() {
        return u64::MAX;
    }
    let child = rules.needs.pooling.on()
        && super::voiced_by_other(
            world,
            rules,
            (body, mind),
            false,
            u64::from(rules.needs.pooling.fed_until_years) * 1000,
        );
    let searching_home = mind.detour.is_some_and(|d| d.goal == mind.ways.home);
    if child && !searching_home {
        return u64::MAX;
    }
    let attached = if child && figure_away(world, rules, (mind, here)) {
        super::attachment_force_in(world, rules, (body, mind), too_dark(world, rules, here)).max(0)
    } else {
        0
    };
    let night = worth::night_here(world, rules, (id, mind), here);
    let at_home = mind.home_night.unwrap_or(night);
    let lack = |n| i64::try_from(worth::night_ties(rules, mind.sociable, n)).unwrap_or(0);
    let ties = (lack(night) - lack(at_home)).max(0);
    let risk = night_out_risk(
        world,
        rules,
        (id, body, here, mind.ways.home),
        mind,
        memory,
        Some(night),
    ) * caution_percent(rules, mind.will)
        / 100;
    let permille = u64::try_from(ties + risk + attached).unwrap_or(0);
    permille * need_kj_per_day(rules, body) / 1000
}

/// Whether `mind`'s attachment figure, alive, would lie elsewhere than
/// with it tonight were it to lie at `here`: not within the fire's reach
/// of it (`trials.imitate_tiles`, whom it would lie with,
/// [`worth::night_here`]).
fn figure_away(world: &World, rules: &Content, (mind, here): (&Mind, Pos)) -> bool {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    // Where it sees it, else where it last saw it (E4, 12 December 2026).
    super::figure_of(world, mind)
        .and_then(|f| world.body(f))
        .filter(|f| {
            f.condition().vitality.points() > 0
                && within(f.pos(), here, super::sight_at(world, rules, here))
        })
        .map(crate::Body::pos)
        .or(mind.figure_seen)
        .is_some_and(|at| !within(at, here, reach))
}
