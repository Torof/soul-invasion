//! Company, a signal of the body that runs all day as by night (D85, lot
//! 1 of « être ensemble », 28 December 2026, in shadow; the card
//! `content/ai-reserve/review/plan/cerveau/etre-ensemble-reel-2026-12-28.md`,
//! law 1; the project lead, 23 December 2026: the body's signals and
//! laws are written fully and from sources, what the brain thinks and
//! chooses is never written).
//!
//! **One law with the night's.** What a presence fills of a body's needs
//! is said once ([`presence::filled`]: [`super::worlds::ties`], the
//! union law, the intimate, the relational, the collective and its care
//! for a child of its own), and a lack rises and is answered by one
//! mechanism ([`Level::occasion`], D79: what is received answers the
//! level carried in the share it gives of what was wanted, then what was
//! wanted and not received is added). The night's caller
//! ([`super::presence`]) reads an expectation at an occasion a night;
//! this one reads the body's need at an occasion an hour of the clock:
//! **wanted**, what all those of its notebook it believes alive would
//! fill were they near; **received**, what those within earshot of where
//! it stands fill (`trials.imitate_tiles`, the reach the night reads its
//! company in), awake or asleep, whoever they are and wherever that is.
//! Company is people: the law names no place and no kind of person.
//!
//! **Its rise** is the one number of the lot
//! (`company.alone_hour_percent`, réglé; Tomova et al. 2020, a weak
//! source): an hour with none of its own raises it, at its emptiest, as
//! an hour of a fast raises the pressing hunger
//! ([`crate::content::Needs::liver_stretch`] of a full liver); the needs
//! share it by the weights a move's ties already hold, by its
//! sociability. One who holds nobody wants nothing, and nothing rises.
//!
//! **In shadow**: read by no choice; told to the measure when asked
//! ([`super::Brains::trace_company`]: [`super::News::CompanyDay`], and
//! at a set-off home what its level would be answered there against
//! what the walk costs, [`super::News::CompanyHome`]).

use super::circle::Close;
use super::lack::Level;
use super::presence;
use super::soi::At;
use super::{Mind, within, worth};
use crate::{Body, BodyId, Content, Pos, World};

/// What a mind holds of its company by day (in shadow): its level in
/// each need ([`presence::LACK_NEEDS`]), in millionths of a day of need.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    levels: [Level; 4],
    /// Its set-offs home since the last tick, for the measure.
    set_offs: Vec<SetOff>,
}

/// An hour's reading of a body's company (the measure): each need by
/// [`presence::LACK_NEEDS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanyHour {
    /// The level after the hour, in millionths of a day of need.
    pub level: [i64; 4],
    /// What all of its own near would fill, per mille of a day of need.
    pub whole: [i64; 4],
    /// What those within earshot fill.
    pub filled: [i64; 4],
}

/// What an hour raises a need wholly empty of `need` per mille of a day
/// of need, in millionths of a day of need: the pressing hunger's rise
/// in an hour of a fast, a full liver's stretch, by the content's
/// percent.
fn rise(rules: &Content, need: i64) -> i64 {
    let fast = i64::try_from(rules.needs.liver_stretch(0).0).unwrap_or(0) / 24;
    need.max(0) * fast / 1000 * i64::from(rules.needs.company.alone_hour_percent) / 100
}

/// `body`'s hour: its level in each need answered by those `with` it and
/// raised by what its own would fill and they do not. `alive` says whom
/// it believes alive.
pub(super) fn hour(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    with: &dyn Fn(BodyId) -> bool,
    alive: &dyn Fn(BodyId) -> bool,
) -> CompanyHour {
    let at = At::of(world, rules);
    let whole = presence::filled(world, rules, (body, mind), &|_| 1000, alive);
    let filled = presence::filled(
        world,
        rules,
        (body, mind),
        &|b| if with(b) { 1000 } else { 0 },
        alive,
    );
    let mut level = [0; 4];
    for (i, l) in mind.company_day.levels.iter_mut().enumerate() {
        level[i] = l.occasion(rise(rules, whole[i]), rise(rules, filled[i]), at);
    }
    CompanyHour {
        level,
        whole,
        filled,
    }
}

/// What `body`'s level would be answered, in millionths of a day of
/// need, were those of its notebook `there` with it: each need's level
/// in the share they fill of what its own would ([`hour`]'s answer).
pub(super) fn answered(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    there: &dyn Fn(BodyId) -> bool,
    alive: &dyn Fn(BodyId) -> bool,
) -> (i64, i64) {
    let at = At::of(world, rules);
    let whole = presence::filled(world, rules, (body, mind), &|_| 1000, alive);
    let filled = presence::filled(
        world,
        rules,
        (body, mind),
        &|b| if there(b) { 1000 } else { 0 },
        alive,
    );
    let (mut level, mut answered) = (0, 0);
    for (i, l) in mind.company_day.levels.iter().enumerate() {
        let kept = l.read(at.milli, at.day.1);
        level += kept;
        if whole[i] > 0 {
            answered += kept * filled[i].clamp(0, whole[i]) / whole[i];
        }
    }
    (level, answered)
}

/// A set-off home, kept until told (the measure).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SetOff {
    /// When.
    pub(super) at: u64,
    /// The night come.
    pub(super) night: bool,
    /// Its level, the needs together, in millionths of a day of need.
    pub(super) level: i64,
    /// What those it believes at its home would answer of it.
    pub(super) answered: i64,
    /// What the walk costs it now, in per mille of a day of need.
    pub(super) walk: i64,
    /// The walk's minutes.
    pub(super) minutes: u64,
}

impl Held {
    /// Its set-offs home since last taken.
    pub(super) fn take_set_offs(&mut self) -> Vec<SetOff> {
        std::mem::take(&mut self.set_offs)
    }
}

/// `body` sets off home to `camp`, the `night` come or not: kept for the
/// measure, its level, what those of its notebook it believes live
/// within the fire's reach of its home would answer of it
/// ([`Close::believed_at`]), what the walk costs it now
/// ([`worth::walk_now_cost`], by the way its map knows) and the walk's
/// minutes.
pub(super) fn set_off(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    (camp, night): (Pos, bool),
) {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    let there = |b: BodyId| {
        mind.close(b)
            .and_then(Close::believed_at)
            .is_some_and(|p| within(p, camp, reach))
    };
    let (level, answered) = answered(world, rules, (body, mind), &there, &|_| true);
    let tiles = mind.walk_cost(world, rules, (body.pos(), camp));
    let walk = worth::walk_now_cost(world, rules, body, mind, tiles);
    let minutes = worth::walk_minutes(world, rules, body, tiles);
    mind.company_day.set_offs.push(SetOff {
        at: world.tick().0,
        night,
        level,
        answered,
        walk,
        minutes,
    });
}

#[cfg(test)]
mod tests {
    use super::super::lack::Level;
    use super::super::soi::At;

    /// The hand walk of the lot: a need of 500 per mille rising 15 159
    /// millionths an hour alone (a full liver's stretch, 667 thousandths
    /// in 22 hours, at 100 %); four hours alone, then an hour among all
    /// of its own ends it, an hour among half of them halves it.
    #[test]
    fn hours_alone_raise_it_and_those_present_answer_it() {
        let per_hour = 500 * (667_000 * 24 / 22 / 24) / 1000;
        assert_eq!(per_hour, 15_159);
        let at = |hour: u64| At {
            day: (1, 16),
            milli: 1000 + hour * 1000 / 24,
            share: 250,
        };
        let mut level = Level::default();
        for h in 1..=4 {
            level.occasion(per_hour, 0, at(h));
        }
        let alone = level.read(at(4).milli, 16);
        assert_eq!(alone, 60_400, "four hours, less their fade");
        let mut half = level;
        assert_eq!(level.occasion(per_hour, per_hour, at(5)), 0);
        let halved = half.occasion(per_hour, per_hour / 2, at(5));
        assert!(
            (halved - (alone / 2 + per_hour / 2)).abs() < 100,
            "{halved}"
        );
    }
}
