//! The others in its head (weighing step 5, 23 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-une-pesee-sous-couches-2026-12-23.md`
//! § 2.5; taken from the abandoned branch's lot 4a, trimmed).
//!
//! A sub-layer of the weighing: it informs, it decides nothing. For each
//! of its own in its notebook ([`super::circle`]) the mind holds:
//!
//! - **the tie**, by what was lived with it: the strength of its hours,
//!   the refuge it was, for a child of its own its care at the child's
//!   age (D69), for its figure its attachment;
//! - **where it is**: where it sees it now, else where it last saw it or
//!   knows it lives; not there any more once it stood in sight of that
//!   place without seeing it ([`see_own`]);
//! - **its hunger**: what its body showed when it last saw it
//!   ([`crate::Condition::hunger_shown`], the one reading of a hunger
//!   another shows), then imagined: risen since at the pace the mind
//!   believes of its OWN hunger ([`Other::hunger_after`]; one imagines
//!   the other from oneself), to the other's size as seen;
//! - **where it sleeps**: where it saw it lying the most nights
//!   ([`super::Mind::bed_of`]).
//!
//! **No telepathy.** Every field is written at a sighting (the other
//! alive within its sight) or counted by the mind since; nothing is read
//! of the other out of its sight. Not held: what the other carries, will
//! bring or means to do, its thirst (nothing shows it today), and the
//! lack of it by day (the model's step 10).
//!
//! In this step the sub-layer is read by the one weighing in shadow only
//! ([`super::shadow::open`]): no choice reads it.

use super::{Mind, care_permille, figure_permille, sight_at, within};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// One other as the mind holds it at a thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Other {
    pub(super) who: BodyId,
    /// The tie, per mille.
    pub(super) tie: i64,
    /// The minutes since it last saw it (0: in sight now).
    pub(super) since: u64,
    /// Its hunger as its body showed it last, in thousandths of a point.
    pub(super) hunger: i64,
    /// Its size as seen, per mille of a grown body's (its need with it).
    pub(super) size: u32,
    /// The day it was born, as the mind saw its age.
    pub(super) born: i64,
    /// Where it believes it sleeps tonight: where it saw it lying the
    /// most nights, else where it believes it is; nowhere it could tell
    /// when it stood in sight of that place and did not see it.
    pub(super) bed: Option<Pos>,
}

impl Other {
    /// Its hunger `elapsed` minutes from now as the mind imagines it: as
    /// last shown, risen since at `own_day`, the thousandths of a point
    /// the mind believes its own hunger rises a journée.
    pub(super) fn hunger_after(&self, own_day: i64, elapsed: u64) -> i64 {
        let minutes = i64::try_from(self.since + elapsed).unwrap_or(i64::MAX / 2);
        (self.hunger + own_day.saturating_mul(minutes) / 1_440).clamp(0, 100_000)
    }
}

/// The others a mind holds at a thought.
#[derive(Debug, Clone, Default)]
pub(super) struct Others {
    pub(super) list: Vec<Other>,
    /// Within this many tiles of a bed, one lies there.
    reach: i32,
}

impl Others {
    /// The others `body`'s mind holds now: its notebook's, each by its
    /// tie, as it sees it or else last saw it. One it believes dead, one
    /// it holds no tie to, one it never saw: not held.
    pub(super) fn of(world: &World, rules: &Content, (body, mind): (&Body, &Mind)) -> Self {
        let here = body.pos();
        let mut out = Others {
            list: Vec::new(),
            reach: sight_at(world, rules, here),
        };
        let now = world.tick().0;
        let per_day = world.calendar().ticks_per_day().max(1);
        let (today, season) = (super::today_u32(world), super::season_days(world));
        for c in mind.circle(rules).filter(|c| c.who != body.id()) {
            if mind.absences.assumes(c.who) {
                continue;
            }
            let tie = tie(world, rules, (body, mind), c);
            if tie == 0 {
                continue;
            }
            // In sight now, it is read as it shows; else as last seen.
            let in_sight = sighted(world, c.who, here, out.reach).map(|b| seen_of(world, rules, b));
            let Some(seen) = in_sight.or(c.seen) else {
                continue;
            };
            let at = if in_sight.is_some() {
                seen.at
            } else {
                super::worlds::seen_at(mind, c.who).unwrap_or(seen.at)
            };
            out.list.push(Other {
                who: c.who,
                tie,
                since: now.saturating_sub(seen.tick) * 1_440 / per_day,
                hunger: seen.hunger,
                size: seen.size,
                born: c.born,
                bed: mind
                    .bed_of(c.who, today, season)
                    .or((in_sight.is_some() || !mind.home_doubted(c, at, today)).then_some(at)),
            });
        }
        out
    }

    /// Those it would lie with at `pos` tonight: those it believes sleep
    /// there ([`Other::bed`]).
    pub(super) fn lying_at(&self, pos: Pos) -> impl Iterator<Item = &Other> + '_ {
        self.list
            .iter()
            .filter(move |o| o.bed.is_some_and(|bed| within(bed, pos, self.reach)))
    }
}

/// `who` alive within `reach` of `here`: a sighting, the only door by
/// which anything of another enters a mind here.
fn sighted(world: &World, who: BodyId, here: Pos, reach: i32) -> Option<&Body> {
    world
        .body(who)
        .filter(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, reach))
}

/// What a sighting of `b` keeps: when, where, and what its body shows.
fn seen_of(world: &World, rules: &Content, b: &Body) -> super::circle::Seen {
    let c = b.condition();
    super::circle::Seen {
        tick: world.tick().0,
        at: b.pos(),
        hunger: i64::try_from(c.hunger_shown(&rules.needs).appetite).unwrap_or(0),
        size: c.size_permille,
    }
}

/// The tie `mind` holds to `c`, per mille: the strength of its hours, the
/// refuge it was, for a child of its own its care at the child's age
/// (D69), for its figure its attachment; the greatest.
pub(super) fn tie(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    c: &super::circle::Close,
) -> i64 {
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    let mut tie = c.strength(rules).max(mind.refuge(rules, c.who));
    if c.child {
        let age = u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year;
        tie = tie.max(i64::try_from(care_permille(rules, mind, age)).unwrap_or(0));
    }
    if mind.figure == Some(c.who) {
        tie = tie.max(figure_permille(world, rules, (body, mind)));
    }
    tie.clamp(0, 1000)
}

/// What `mind` keeps of each of its own it sees now, standing at `here`
/// (read at each thought): when and where, its hunger and its size as
/// they show. One it stands in sight of where it believed it, by
/// either of its memories of a place of it (where it lives, where it last
/// saw it), not seeing it: it believes it there no more.
pub(super) fn see_own(world: &World, rules: &Content, here: Pos, mind: &mut Mind) {
    let sight = sight_at(world, rules, here);
    for i in 0..mind.own.len() {
        let who = mind.own[i].who;
        if let Some(b) = sighted(world, who, here, sight) {
            let seen = seen_of(world, rules, b);
            let c = &mut mind.own[i];
            c.gone_from = None;
            c.seen_gone = false;
            c.seen = Some(seen);
        } else if let Some(seen) = mind.own[i].seen {
            let at = super::worlds::seen_at(mind, who).unwrap_or(seen.at);
            if within(at, here, sight) {
                mind.own[i].gone_from = Some(at);
            }
            if within(seen.at, here, sight) {
                mind.own[i].seen_gone = true;
            }
        }
    }
}
