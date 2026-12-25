//! The one weighing (D61, amended 5 December 2026; the project lead: «
//! tout doit venir d'un choix du cerveau… Ce qu'on essaie de coder, c'est
//! des règles logiques de la façon de fonctionner du cerveau. Jamais tu
//! dois faire ça ou tu ne dois pas faire ça »).
//!
//! **Weighing step 3 (23 December 2026): the plans are gone, their
//! readings stay.** Where a body sleeps is the bed of its list, chosen by
//! its one weighing ([`super::shadow::Beds`]): every list is read to each
//! bed it could sleep in. What this module still holds is what that
//! weighing reads of the night: its fears' prices ([`fear_parts`],
//! [`night_out_risk`]), the night's cold ([`night_cold_ahead`]), the night
//! ahead as it knows it ([`night_ahead`]), its caution. What follows
//! describes the four plans as they were weighed here until then, kept
//! for what each reading means.
//!
//! Away from its camp, a body compared its plans to the next dawn, each
//! priced in per mille of its day of need (kilojoules as their share of
//! its day's) by what it perceives and holds:
//!
//! - **Home now**: the walk home its map gives ([`Mind::walk_home`]), at
//!   its pace in the dark as it learnt it for the part past the light, in
//!   the state it is in ([`worth::trip_worth`]); the night with its
//!   family and company; the share of its hearth's reserve it knows of,
//!   as much as its stomach takes; the risk its beliefs put on that walk (the dark, as it
//!   accuses a walk set off in the light it sees now).
//! - **Lie here**: the walk home tomorrow, rested; the night with whom it
//!   would lie here; its hearth's share and the food lying in its sight it
//!   picks up, as much as its stomach takes, which waits for it until the
//!   morning (a meal sooner is no more food; the pain of a hungry night is
//!   not priced: a simplification, named); the risk its beliefs put on a
//!   night out here ([`night_out_risk`]).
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
//! gathers. Food is worth one count, where it arrives (the evening one
//! weighing, 17 December 2026): eaten, or laid at its hearth within what
//! its arms carry; the food lying in its sight is picked up by every plan
//! before it goes, and what waits on the plants tomorrow is no gain of
//! staying (Lee 1979; Kelly 2013). Its thirst counts as any need, felt
//! until the drink each plan gives it, the walk to the water walked
//! tonight. The best plan wins: no dice (the project lead, 5 December
//! 2026); the idea it holds tonight is let go only for a plan worth more
//! over it account by account, a loss counted twice a gain
//! ([`Plans::chosen`]). Its will is a weight of its own: the cautious count
//! the risk heavier (`worth.risk_percent_by_will`), the bold the hope of
//! the unknown (the will already weighs [`Mind::hope_of_unknown`]).
//!
//! Without a way home it knows (lost in the dark: it came where it thought
//! its camp was and neither sees nor hears it), going home is no plan: it
//! has nowhere to aim.

use super::{
    Body, BodyId, Content, Mind, Pos, Store, World, dark_risk, light_seen, need_kj_per_day,
    today_u32, within, worth,
};
use crate::memory::{Clue, Record, Sign};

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

/// D61's minute: a minute of its light, worth its usual day's worth over
/// the light, in thousandths of a per mille of its day of need (as
/// [`super::hungry`] reads it).
fn minute_worth(world: &World, rules: &Content, mind: &Mind) -> i64 {
    let n = &rules.needs;
    let light = (1_440 * u64::from(n.night_from_percent.get(world.time().season)) / 100).max(1);
    i64::try_from(mind.walk(rules).day_worth * 1000 / light).unwrap_or(i64::MAX)
}

/// What a per mille minute of its fear of the falling light costs a body
/// of `caution` (the falling light, 17 December 2026), in ten-billionths
/// of a per mille of its day of need: felt as any need felt (D61: a
/// minute of a need felt whole weighs `worth.need_percent` of a minute's
/// worth more, [`minute_worth`]), by its caution
/// (`worth.risk_percent_by_will`, [`caution_percent`]). No number of its
/// own.
pub(super) fn dread_tenths(
    world: &World,
    rules: &Content,
    _body: &Body,
    mind: &Mind,
    caution: i64,
) -> i128 {
    i128::from(minute_worth(world, rules, mind))
        * i128::from(rules.needs.worth.need_percent)
        * i128::from(caution)
}

/// [`dread_tenths`] in ten-billionths of a kilojoule, at its caution: what
/// a trip's fear of the falling light is priced by ([`super::Trip`]).
pub(super) fn dread(world: &World, rules: &Content, body: &Body, mind: &Mind) -> u64 {
    let caution = caution_percent(rules, mind.will);
    let tenths = dread_tenths(world, rules, body, mind, caution)
        * i128::from(need_kj_per_day(rules, body))
        / 1000;
    u64::try_from(tenths).unwrap_or(0)
}

/// The cold `ticks` of the world's night raise in a body out of every
/// warmth, priced as D66 prices the cold felt (the time its relief
/// takes; [`night_cold_ahead`]), in ten-billionths of a per mille of its
/// day of need.
pub(super) fn cold_ticks_tenths(world: &World, rules: &Content, ticks: u64) -> i128 {
    let needs = &rules.needs;
    let relief = i128::from(needs.cold_relief_per_day);
    if relief == 0 {
        return 0;
    }
    let per_day = i128::from(world.calendar().ticks_per_day().max(1));
    let rise = i128::from(crate::night_cold(needs, world.time().season));
    rise * i128::from(ticks) * 1000 * 10_000_000_000 / per_day / relief
}

/// The one price of the cold (D66; one door, 25 December 2026):
/// thousandths of points of the gauge in per mille of its day of need. A
/// point is worth the time its relief takes, `1,000 /
/// cold_relief_per_day` per mille of a day. The night weighed
/// ([`night_cold_ahead`]), the fire's branch (`super::fire`) and the note
/// of the night it slept (`Brains::note_nights`) all read it here: the
/// same cold has one price.
pub(super) fn cold_priced(rules: &Content, mind: &Mind, milli_points: u64) -> i64 {
    let relief = u64::from(mind.soi.cold_relief(rules).max(1));
    i64::try_from(milli_points / relief).unwrap_or(i64::MAX)
}

/// The cold the night left will raise in a body out of every warmth, in
/// per mille of its day of need (the night weighed, 12 December 2026): the
/// night's cold of the season (`cold_per_day_at_night` ×
/// `cold_season_percent`) over the share of the night left, at most a
/// full gauge, priced as D66 prices the cold felt ([`cold_priced`]). 0
/// without a cold of the night or its relief.
pub(super) fn night_cold_ahead(world: &World, rules: &Content, mind: &Mind) -> i64 {
    if mind.soi.cold_relief(rules) == 0 {
        return 0;
    }
    let (left, whole) = night_ahead(world, mind);
    let per_day = world.calendar().ticks_per_day().max(1);
    let rise = u64::from(mind.soi.night_cold(rules, world.time().season));
    let points = (rise * left.min(whole) / per_day).min(100);
    cold_priced(rules, mind, points * 1000)
}

/// A night out as a body perceives it, for its fears (D, 15 December
/// 2026): walking (set off in the light it sees, loaded or not) or lying;
/// alone or not, its walk home far or not, under trees or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Out {
    /// Walking: the light it set off in ([`crate::memory::LIGHTS`]) and
    /// whether it is loaded; `None`, lying.
    pub(super) walk: Option<(u8, bool)>,
    pub(super) alone: bool,
    pub(super) far: bool,
    pub(super) woods: bool,
}

/// Whether a fear's `suspects` accuse `out` (D, 15 December 2026): every
/// suspect that says something of it holds, as its count counts an
/// occasion ([`super::fears::occasion`]); the light one set off in and a
/// load say nothing of a night lying. A belief that suspects nothing
/// accuses every night out of its kind. Before, three readings: a walk in
/// the dark judged by every suspect, a night lying by the share of them
/// that held, and a trip's walk home by its own.
pub(super) fn accuses(
    world: &World,
    rules: &Content,
    suspects: &[crate::memory::Suspect],
    out: Out,
) -> bool {
    let mut counted = 0;
    for s in suspects {
        let holds = match s.clue {
            Clue::SetOffLight(l) => match out.walk {
                Some((light, _)) => light >= l,
                None => continue,
            },
            Clue::Loaded => match out.walk {
                Some((_, loaded)) => loaded,
                None => continue,
            },
            Clue::Alone => out.alone,
            Clue::Walk(w) => out.far == (w == 1),
            Clue::Woods => out.woods,
            Clue::Moon => world.moon_lights(rules),
            Clue::Season(season) => super::season_of_day(world, super::today(world)) == season,
            _ => false,
        };
        if !holds {
            return false;
        }
        counted += 1;
    }
    counted > 0 || suspects.is_empty()
}

/// The risk its fears put on a night out, in per mille of its day of need
/// (D, 15 December 2026, the project lead: one reading of beliefs): each
/// fear it holds accuses the night out as it perceives it ([`accuses`]),
/// walking or lying, weighed by its count ([`super::fears::weight`]):
/// the share of its occasions so that went badly × what the bad costs.
/// Returned apart by the unit of their count: (by the walk, by the night).
/// The dark counts walks ending in the dark, lost or home: a walk pays it
/// whole, at `lost_price`, the night out it would then lie; a night lain
/// says nothing of it. The beasts count nights out, lived through or
/// killed: a night pays it whole, a walk by the share of the night its
/// minutes in the dark are ([`dark_share`]), at its own death. Before, a
/// walk in the dark read the dark's belief alone, a night out the beasts'
/// alone, each by its own reading of the suspects; and a trip's walk home
/// the dark's alone. No count (the fears not counted), the belief's
/// strength × `acting.fear_tenths` ([`dark_risk`]). No belief, nothing:
/// the ignorant make the error.
pub(super) fn fear_parts(
    world: &World,
    rules: &Content,
    mind: &Mind,
    memory: &Store,
    (out, lost_price): (&Out, i64),
) -> (i64, i64) {
    let Some(learning) = rules.needs.learning.as_ref() else {
        return (0, 0);
    };
    let lost = learning
        .lost
        .as_ref()
        .and_then(|l| rules.needs.problems.kind_of(&l.problem));
    let beasts = night_out_kinds(rules);
    let cycle = world.calendar().days_per_cycle();
    let day = today_u32(world);
    let (mut by_walk, mut by_night) = (0, 0);
    for held in &mind.learner.beliefs {
        let of_walk = Some(held.kind) == lost;
        if (!of_walk || out.walk.is_none()) && !beasts.contains(&held.kind) {
            continue;
        }
        let Some(Record::Belief {
            sign: Sign::Fear,
            suspects,
            ..
        }) = memory.get(held.access.record)
        else {
            continue;
        };
        if !accuses(world, rules, suspects, *out) {
            continue;
        }
        let weight = if super::fears::night_kind(rules, held.kind).is_some() {
            let price = if of_walk {
                lost_price
            } else {
                super::fears::death_permille(world, rules, mind.loss_percent(rules))
            };
            super::fears::weight(world, rules, held, price)
        } else {
            dark_risk(rules, held.strength_on(learning, day, cycle))
        };
        if of_walk {
            by_walk += weight;
        } else {
            by_night += weight;
        }
    }
    (by_walk, by_night)
}

/// A walk home set off now from `here` as it perceives it ([`Out`]): the
/// light it sees, its load, nobody in its sight, its walk home far, its way
/// mostly under trees.
pub(super) fn walk_out(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
) -> Out {
    let loaded = rules
        .needs
        .learning
        .as_ref()
        .and_then(|l| l.lost.as_ref())
        .is_some_and(|l| {
            let can = u64::from(body.capacity_g(&rules.movement));
            can > 0 && u64::from(body.load_g()) * 100 >= can * u64::from(l.loaded_percent)
        });
    let seen = super::set_off_seen(world, rules, (id, here, camp));
    Out {
        walk: Some((light_seen(world, rules, here), loaded)),
        alone: super::sees_nobody(world, rules, (id, here)),
        far: night_far(world, rules, (body, here, camp), mind),
        woods: seen.woods,
    }
}

/// A walk set off now from `here` as it perceives it, `end` the end of it
/// farthest from its bed (the projection, 23 December 2026): the light it
/// sees and nobody in its sight where it stands, its load; far and under
/// trees by that end's walk home, the same « far » and « woods » its
/// episodes note ([`night_far`]). At `end == here`, [`walk_out`].
pub(super) fn walk_out_by(
    world: &World,
    rules: &Content,
    (id, body, here, camp): (BodyId, &Body, Pos, Pos),
    mind: &Mind,
    end: Pos,
) -> Out {
    let out = walk_out(world, rules, (id, body, here, camp), mind);
    if end == here {
        return out;
    }
    Out {
        far: night_far(world, rules, (body, end, camp), mind),
        woods: super::set_off_seen(world, rules, (id, end, camp)).woods,
        ..out
    }
}

/// The risk its fears put on a night lying out at `here`, in per mille of
/// its day of need, the whole night ([`fear_parts`], by the night; 5
/// December 2026, one reading since D): alone (nobody lying with it), its
/// walk home far, under trees, as it perceives it here.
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
    if rules.needs.learning.is_none() || night_out_kinds(rules).is_empty() {
        return 0;
    }
    let night = night.unwrap_or_else(|| worth::night_here(world, rules, (id, mind), here));
    let out = Out {
        walk: None,
        alone: night.others == 0,
        far: night_far(world, rules, (body, here, camp), mind),
        woods: world.map().get(here) == Some(crate::map::Terrain::Forest),
    };
    fear_parts(world, rules, mind, memory, (&out, 0)).1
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
/// beyond what it would lack at home, read alike, and the risk its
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
            0,
            u64::from(rules.needs.pooling.fed_until_years) * 1000,
        );
    let searching_home = mind.detour.is_some_and(|d| d.goal == mind.ways.home);
    if child && !searching_home {
        return u64::MAX;
    }
    let attached = if child && figure_away(world, rules, (mind, here)) {
        super::attachment_force_in(
            world,
            rules,
            (body, mind),
            world.dark_fear_permille(here, rules),
        )
        .max(0)
    } else {
        0
    };
    let night = worth::night_here(world, rules, (id, mind), here);
    let at_home = worth::night_here(world, rules, (id, mind), mind.ways.home);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Map, Terrain};
    use crate::memory::Suspect;
    use crate::time::Calendar;

    #[test]
    fn a_fear_accuses_a_night_out_when_all_it_suspects_that_says_something_holds() {
        // D (15 December 2026, one reading of beliefs): as its count counts
        // an occasion. A belief of beasts suspecting « alone » and « far »
        // accuses a night lying alone and far, not one in company or near;
        // the light one set off in says nothing of a night lying, and does
        // of a walk; a belief that suspects nothing accuses every night.
        let rules = Content::sample();
        let world = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(8, 8, Terrain::Grass),
        );
        let suspect = |clue| Suspect { clue, kind: 0 };
        let lying = |alone, far| Out {
            walk: None,
            alone,
            far,
            woods: false,
        };
        let beasts = [suspect(Clue::Alone), suspect(Clue::Walk(1))];
        assert!(accuses(&world, &rules, &beasts, lying(true, true)));
        assert!(
            !accuses(&world, &rules, &beasts, lying(false, true)),
            "in company"
        );
        assert!(
            !accuses(&world, &rules, &beasts, lying(true, false)),
            "near"
        );
        let dark = [suspect(Clue::Alone), suspect(Clue::SetOffLight(2))];
        assert!(
            accuses(&world, &rules, &dark, lying(true, true)),
            "the light says nothing of lying"
        );
        let walking = |light| Out {
            walk: Some((light, false)),
            ..lying(true, true)
        };
        assert!(accuses(&world, &rules, &dark, walking(2)));
        assert!(
            !accuses(&world, &rules, &dark, walking(1)),
            "set off in more light"
        );
        assert!(
            accuses(&world, &rules, &[], lying(false, false)),
            "suspects nothing"
        );
    }
}
