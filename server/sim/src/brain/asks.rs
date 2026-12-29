//! What a body asks of its land every journée, and where its memory
//! answers it (D56 amended, 25 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/lieu-lot1-2026-12-25.md`): what
//! the reading of a point ([`super::dwell`]) is handed.
//!
//! **Taken from the daily weighing's own set.** Every kind of objective
//! the weighing knows ([`Kind::ALL`]) says whether it is answered at a
//! spot the memory keeps ([`Kind::remembered`], a match with no default: a
//! kind added must say). Today two are: the drink, at a water it saw
//! (drunk at or not), and the gathering it eats of, at a place of its
//! notebook seen holding, its kind believed in season, not found bare
//! ([`super::Place::bearing`], the daily choice's own reading). A river
//! for a mill, a grove where beasts come, a zone of flint (the project
//! lead, 25 December 2026) enter by the weighing's set, never by a line
//! here naming what a good place has.
//!
//! **How often, as lived.** A drink comes as many times a journée as it
//! really drank at a bank ([`super::Mind::water_trips`]). A SIMPLIFICATION,
//! named: no memory says how often a body went gathering to eat, so what a
//! journée asks of food is a quantity handed in (`want`, per mille of a
//! day of need for each mouth), brought by those who gather for every
//! mouth. What makes it general: each objective answered keeping, as the
//! drinks do, how many times a journée it came.
//!
//! **Priced as the daily weighing prices it, floors included** (25
//! December 2026, the card's step 2: « an objective that cost far more
//! than usual without its state costs at least as much next time », for
//! every objective, [`super::expect`]). What a gathering spent in a grove
//! without what it wanted is the least a visit there is expected to take,
//! for the same load ([`grove_floor`], `shadow::Laws::gathering`'s own
//! reading); what a way spent, the least a walk to its end takes
//! ([`walk`]). The floor is the spot's, whatever point reads it: one
//! value everywhere.
//!
//! **What a need answered is worth**: the food, what was wanted; a
//! journée's water, a day of need, the note of a place's own count
//! ([`super::fare_detail`]: « a day's worth at most », D53), kept as it
//! is.

use super::expect::{Holder, Holds};
use super::shadow::Kind;
use super::{
    Body, Content, HOUR_UMIN, Mind, PlaceKey, dwell, far, grove_side, need_kj_per_day,
    place_centre, place_of, today_u32,
};
use crate::{Pos, World};

/// Where a kind of objective is answered, when its memory keeps the spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Remembered {
    /// A water it saw.
    Water,
    /// A place of its notebook.
    Place,
}

impl Kind {
    /// Whether this kind is answered at a spot the memory keeps, and
    /// which. What is carried, laid at the hearth or done where it stands
    /// is not a matter of where it lives.
    pub(super) fn remembered(self) -> Option<Remembered> {
        match self {
            Kind::Drink => Some(Remembered::Water),
            Kind::Eat => Some(Remembered::Place),
            Kind::EatHearth
            | Kind::Store
            | Kind::Gesture
            | Kind::Way
            | Kind::Project
            | Kind::Endure
            | Kind::Bed
            | Kind::Embrace
            | Kind::Lay
            | Kind::Beside => None,
        }
    }
}

/// The least a visit to the grove of `at` is expected to take on `today`,
/// in minutes: what a gathering spent there without what it wanted
/// ([`super::expect`], the address `shadow::Laws::grove` keeps it at).
fn grove_floor(rules: &Content, mind: &Mind, at: Pos, today: u32) -> u64 {
    let grove = ((0, 0), place_of(at, grove_side(rules)));
    mind.expect.of(Holder::Place).least(grove, today)
}

/// Of the places of `mind`'s notebook that answer a gathering now, how
/// many, and how many whose grove's floor is longer than a visit (a
/// measure for the trace).
pub(super) fn floored(rules: &Content, (body, mind): (&Body, &Mind), today: u32) -> (u16, u16) {
    let size = (need_kj_per_day(rules, body), body.arms_g(&rules.movement));
    let (mut spots, mut floored) = (0, 0);
    for (key, place) in &mind.places {
        if place.closed_now(&mind.seasons) {
            continue;
        }
        let Some(seen) = place.bearing(&mind.seasons) else {
            continue;
        };
        let spot = (*key, seen.kind, seen.best_kj);
        let Some(free) = place_answer(rules, mind, (size, u32::MAX), spot) else {
            continue;
        };
        spots += 1;
        if grove_floor(rules, mind, free.at, today) > free.minutes {
            floored += 1;
        }
    }
    (spots, floored)
}

/// The place `key` as a spot that answers a gathering of `kind`, an hour
/// of its fullest giving `best_kj`: what its arms take in a visit
/// ([`super::load`], the daily choice's own), for a body needing
/// `need_kj` a journée whose empty arms hold `room_g`, a visit taking at
/// least its grove's floor on `today` for the same load ([`grove_floor`];
/// `u32::MAX`: no floor read). The effort in millionths of a day of need
/// (before, per mille: a visit under a thousandth cost nothing however
/// many it took).
fn place_answer(
    rules: &Content,
    mind: &Mind,
    ((need_kj, room_g), today): ((u64, u32), u32),
    (key, kind, best_kj): (PlaceKey, u16, u64),
) -> Option<dwell::Answer> {
    let bears = mind.seasons.now(kind).map(|b| mind.stores.believed(b));
    let (kj, umin) = super::load(bears, best_kj, room_g);
    let at = place_centre(key, super::place_side(rules));
    let floor = if today == u32::MAX {
        0
    } else {
        grove_floor(rules, mind, at, today)
    };
    let umin = umin.max(floor.saturating_mul(1_000_000));
    (kj > 0).then(|| dwell::Answer {
        at,
        gives: kj * 1000 / need_kj.max(1),
        minutes: umin / 1_000_000,
        effort: i64::try_from(
            mind.effort_j.1.saturating_mul(umin) / HOUR_UMIN * 1000 / need_kj.max(1),
        )
        .unwrap_or(0),
    })
}

/// The drink as a journée asks it of `mind` and the waters it saw.
pub(super) fn water(rules: &Content, mind: &Mind) -> dwell::Asked {
    dwell::Asked {
        asks: mind.water_trips(rules).unwrap_or(1000),
        worth: 1000,
        answers: mind
            .water
            .values()
            .map(|p| dwell::Answer {
                at: p.stand,
                gives: 1000,
                minutes: 0,
                effort: 0,
            })
            .collect(),
    }
}

/// Every place of `mind`'s notebook as a spot that answers a gathering
/// now, once for each kind it saw holding there, believed in season and
/// not found bare ([`super::Place::bearing`]'s reading, kind by kind),
/// with that kind: what is handed to one who asks which of them a later
/// journée would still have. Priced as [`asked`] prices them.
pub(super) fn spots(
    rules: &Content,
    (body, mind): (&Body, &Mind),
    today: u32,
) -> Vec<(u16, dwell::Answer)> {
    let size = (
        (need_kj_per_day(rules, body), body.arms_g(&rules.movement)),
        today,
    );
    mind.places
        .iter()
        .filter(|(_, place)| !place.closed_now(&mind.seasons))
        .flat_map(|(key, place)| place.kinds.iter().map(move |seen| (*key, place, *seen)))
        .filter(|(_, place, seen)| {
            seen.holding > 0
                && mind
                    .seasons
                    .now(seen.kind)
                    .is_some_and(|bears| !place.is_spent(seen.kind, bears.year))
        })
        .filter_map(|(key, _, seen)| {
            let answer = place_answer(rules, mind, size, (key, seen.kind, seen.best_kj))?;
            Some((seen.kind, answer))
        })
        .collect()
}

/// What `body` asks every journée and the spots `mind` keeps that answer
/// it (the module's text), each with its kind: `want` per mille of a day
/// of need of food for each of the `mouths` (heads, the young among them
/// gathering nothing). `more`: places and kinds beside its notebook (the
/// tracts, for the trace's count; none for any choice).
pub(super) fn asked(
    rules: &Content,
    (body, mind): (&Body, &Mind),
    (want, (heads, young)): (u64, (u64, u64)),
    (more, today): (&[(PlaceKey, u16)], u32),
) -> Vec<(Kind, dwell::Asked)> {
    let size = (
        (need_kj_per_day(rules, body), body.arms_g(&rules.movement)),
        today,
    );
    Kind::ALL
        .into_iter()
        .filter_map(|kind| {
            let asked = match kind.remembered()? {
                Remembered::Water => water(rules, mind),
                Remembered::Place => {
                    let heads = heads.max(1);
                    let gatherers = heads - young.min(heads - 1);
                    let noted = mind
                        .places
                        .iter()
                        .filter(|(_, place)| !place.closed_now(&mind.seasons))
                        .filter_map(|(key, place)| {
                            let seen = place.bearing(&mind.seasons)?;
                            Some((*key, seen.kind, seen.best_kj))
                        });
                    let beside = more
                        .iter()
                        .filter(|(key, _)| !mind.places.contains_key(key))
                        .filter_map(|&(key, kind)| {
                            let bears = mind.seasons.now(kind)?;
                            Some((key, kind, mind.stores.believed(bears).kj))
                        });
                    dwell::Asked {
                        asks: want * heads / gatherers,
                        worth: i64::try_from(want).unwrap_or(i64::MAX),
                        answers: noted
                            .chain(beside)
                            .filter_map(|spot| place_answer(rules, mind, size, spot))
                            .collect(),
                    }
                }
            };
            Some((kind, asked))
        })
        .collect()
}

/// The land as `mind` walks it, for the reading: a walk one way, its
/// minutes at its own clock of distance ([`Mind::walk_milliminutes`]) and
/// its cost in per mille of a day of need: its energy as it felt it
/// ([`super::Walk`]'s thousand tiles) and what it tires a rested body
/// ([`super::worth::walk_cost`]); the straight line at the detour it
/// learnt ([`super::carte::Carte::detour_permille`]).
pub(super) fn walk(world: &World, rules: &Content, mind: &Mind, (a, b): (Pos, Pos)) -> (u64, i64) {
    let straight = u64::try_from(far(a, b).isqrt()).unwrap_or(u64::MAX);
    let tiles = straight.saturating_mul(mind.carte.detour_permille()) / 1000;
    let minutes = (mind.walk_milliminutes(tiles) / 1000).max(
        mind.expect
            .of(Holder::Way)
            .least(((0, 0), (b.x, b.y)), today_u32(world)),
    );
    let energy = tiles.saturating_mul(mind.walk(rules).kilotile) / 1000;
    let tired = super::worth::walk_cost(
        (rules, &mind.soi),
        (0, 0),
        minutes,
        super::worth::m_per_hour(world, rules),
    );
    (
        minutes,
        i64::try_from(energy)
            .unwrap_or(i64::MAX)
            .saturating_add(tired),
    )
}

/// All that [`walk`] reads beyond its two points: what an answer kept of
/// walks is kept under ([`super::coming`]'s prices; the lightening pass,
/// 28 December 2026). Whoever changes what [`walk`] reads changes this
/// with it: a kept answer is checked against a fresh one in every test
/// build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WalkReads {
    detour: u64,
    tile_umin: u64,
    kilotile: u64,
    floors: Vec<(super::expect::Address, u64, u32)>,
    today: u32,
    beliefs: (i64, u64),
    m_per_hour: u32,
}

/// What [`walk`] reads of `mind` and of `world` now ([`WalkReads`]).
pub(super) fn walk_reads(world: &World, rules: &Content, mind: &Mind) -> WalkReads {
    WalkReads {
        detour: mind.carte.detour_permille(),
        tile_umin: mind.tile_umin,
        kilotile: mind.walk(rules).kilotile,
        floors: mind.expect.floors(Holder::Way),
        today: today_u32(world),
        beliefs: mind.soi.walk_beliefs(rules),
        m_per_hour: super::worth::m_per_hour(world, rules),
    }
}

/// The minutes of light of a journée in `world`'s season.
pub(super) fn light(world: &World, rules: &Content) -> u64 {
    (1_440 * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100).max(1)
}
