//! The far moment in the weighing (D76 amended, 25 December 2026; the
//! model `content/ai-reserve/review/plan/cerveau/modele-moment-lointain-2026-12-25.md`,
//! its laws 4 and 5, its lot 2; the project lead: « on veut un modèle de
//! cerveau intelligent qui leur permette de bien réagir. De prévoir de la
//! nourriture, de stocker »).
//!
//! **The law.** Each far moment a mind holds ([`super::sequel::Moment`]:
//! a thing a sign recalled, its delay, its chance, the size it came with)
//! puts one more moment at the end of every list weighed. A list is worth
//! there only what it leaves that will still be there: the need relieved
//! then (no more than the size the thing came with, for itself and for
//! those its hand feeds, read as tonight's ask reads them,
//! [`super::eaten::asks`]), times the chance its counts give the thing,
//! what it leaves counted only if its head believes it keeps until then,
//! faded by the person's own patience as a stay's journées are
//! ([`super::place::discounted`]'s curve, [`super::Mind::half_days`]). It
//! can lose the weighing: nothing here sends anyone anywhere.
//!
//! **No kind in the law.** As a note declares what it touches
//! ([`super::noted::Touch`]), what a list leaves declares what it
//! relieves. One thing a list leaves has a declaration today: food laid
//! relieves the hunger and the body melting, as a meal does in the
//! weighing ([`relieved_by_food`]). For a moment of cold, of
//! thirst, of a close one away, a list leaves nothing yet: it is worth
//! nothing there, with no branch of ours.
//!
//! **A kilojoule relieves once**: the nearest moment first, the rest the
//! next (a lean time is held twice, by its hunger and by its body
//! melting).
//!
//! **What is held is not yet laid** (25 December 2026; the study
//! `content/ai-reserve/review/plan/cerveau/suite-lot2-2026-12-25.md`).
//! What a list leaves is what it laid: what its arms still hold at its
//! end is left nowhere, and is worth nothing there until a list lays it
//! ([`super::shadow::Kind::Lay`], or the act « carry home and lay » come
//! home). Before, what it carried counted as laid already: walking home
//! to lay it was worth nothing, and a body stood with its arms full.
//! What it would still gather counts what it carries as on its way
//! ([`Fars::lacking`]).
//!
//! **Keeping is yes or no**: food rots at a date in the world; the head
//! reads what it believes each food keeps ([`super::store::Stores::keep`])
//! against the journées left.
//!
//! Simplifications, named: what a list gathers for later is not eaten
//! within that list; the others' needs then are theirs of a journée as it
//! believes them, by its tie, at the size its own thing came with; whether
//! a heap will still be its own is not read (possession: its lot).

use super::noted::{Need, Noted, Touch};
use super::{Mind, pooling, season_days, today_u32};
use crate::content::Content;
use crate::{Body, World};

/// Whether food left relieves a thing touching `touch`: the declaration
/// of the one thing a list leaves today (the module's text).
fn relieved_by_food(touch: Touch) -> bool {
    matches!(touch, Touch::Gauge(Need::Hunger | Need::Fat))
}

/// One far moment as the weighing reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Far {
    /// The thing expected.
    pub(super) thing: Noted,
    /// The journées left to it.
    pub(super) left: u32,
    /// The need then, kJ: the size the thing came with, of its own day's
    /// eating and of those its hand feeds.
    need_kj: u64,
    /// What it laid where it sleeps that it believes still good then, kJ.
    have_kj: u64,
    /// What it carries that it believes still good then, kJ: left there
    /// only by a list that lays it.
    carried_kj: u64,
    /// Its chance, per mille.
    chance: u64,
}

/// The far moments a mind holds that something a list leaves relieves,
/// the nearest first, and its patience.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fars {
    list: Vec<Far>,
    /// Its patience: the journées at which a thing is worth half.
    half: u64,
}

impl Fars {
    /// Whether it holds none.
    pub(super) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// How many it holds.
    pub(super) fn count(&self) -> usize {
        self.list.len()
    }

    /// The nearest moment's thing.
    pub(super) fn nearest(&self) -> Option<Noted> {
        self.list.first().map(|f| f.thing)
    }

    /// What `old` kJ left of what it had laid, `laid` kJ of what it
    /// carried laid by the list, and `new` kJ more, believed to keep
    /// `keeps` journées, relieve at its far moments, in millionths of a
    /// day of `need` kJ; with what each moment still lacks, summed over
    /// those `new` would reach.
    fn read(&self, need: u64, (old, laid): (u64, u64), (new, keeps): (u64, u32)) -> (i64, u64) {
        let need = need.max(1);
        let (mut used, mut value, mut lack) = (0_u64, 0_u128, 0_u64);
        for f in &self.list {
            let reach = keeps >= f.left;
            let stock = f
                .have_kj
                .min(old)
                .saturating_add(f.carried_kj.min(laid))
                .saturating_add(if reach { new } else { 0 });
            let relief = stock.saturating_sub(used).min(f.need_kj);
            used += relief;
            if reach {
                lack += f.need_kj - relief;
            }
            let fade = if self.half == 0 {
                1000
            } else {
                self.half * 1000 / (self.half + u64::from(f.left))
            };
            value += u128::from(relief) * 1_000_000 / u128::from(need) * u128::from(f.chance)
                / 1000
                * u128::from(fade)
                / 1000;
        }
        (i64::try_from(value).unwrap_or(i64::MAX), lack)
    }

    /// What a list that leaves `old` kJ of what it had laid, `laid` kJ of
    /// what it carried, and `new` kJ more keeping `keeps` journées is
    /// worth at its far moments.
    pub(super) fn worth(&self, need: u64, held: (u64, u64), new: (u64, u32)) -> i64 {
        self.read(need, held, new).0
    }

    /// The kilojoules more of a food keeping `keeps` journées that would
    /// still relieve something at its far moments: past them, one more is
    /// worth nothing there. What it carries counts as on its way.
    pub(super) fn lacking(&self, keeps: u32) -> u64 {
        self.read(1, (u64::MAX, u64::MAX), (0, keeps)).1
    }
}

#[cfg(test)]
impl Fars {
    /// One far moment `left` journées ahead (a test's): the need then,
    /// what it laid that keeps till then, its chance per mille; its
    /// patience `half` journées.
    pub(in crate::brain) fn one(
        left: u32,
        (need_kj, have_kj): (u64, u64),
        chance: u64,
        half: u64,
    ) -> Self {
        Fars {
            list: vec![Far {
                thing: Noted::of(super::noted::Source::Lean, 0, true),
                left,
                need_kj,
                have_kj,
                carried_kj: 0,
                chance,
            }],
            half,
        }
    }

    /// The same, carrying `kj` that keeps till its moments (a test's).
    pub(in crate::brain) fn carrying(mut self, kj: u64) -> Self {
        for f in &mut self.list {
            f.carried_kj = kj;
        }
        self
    }
}

/// The far moments `mind` holds now, as its weighing reads them: read at
/// its thought, as what home holds for it is.
pub(super) fn refresh(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    mind.far.list.clear();
    // In shadow: what it had counted for a moment it holds no more.
    super::heap::moments_gone(world, rules, body, mind);
    if mind
        .sequels
        .held()
        .iter()
        .all(|m| !relieved_by_food(m.thing.touch))
    {
        return;
    }
    let day = today_u32(world);
    let per_day = world.calendar().ticks_per_day();
    mind.far.half = mind.half_days(rules, season_days(world));
    let eats = mind.stores.need_kj() + super::eaten::asks(world, rules, body, mind).0;
    let mut list: Vec<Far> = mind
        .sequels
        .held()
        .iter()
        .filter(|m| m.thing.begins && m.size > 0 && relieved_by_food(m.thing.touch))
        .map(|m| {
            let left = m.left(day);
            let by = (u64::from(day) + u64::from(left)) * per_day;
            Far {
                thing: m.thing,
                left,
                need_kj: eats * u64::from(m.size) / 1000,
                have_kj: pooling::kept_kj(world, rules, body.pos(), mind, by),
                carried_kj: super::carried_kept(mind, per_day, by),
                chance: u64::from(m.chance),
            }
        })
        .collect();
    list.sort_by_key(|f| (f.left, f.thing));
    // In shadow: the most it counted as laid for each.
    super::heap::moments_counted(mind, day, list.iter().map(|f| (f.thing, f.have_kj)));
    mind.far.list = list;
}

#[cfg(test)]
mod tests {
    use super::{Far, Fars};
    use crate::brain::noted::{Noted, Source};

    fn far(left: u32, need_kj: u64, have_kj: u64, chance: u64) -> Far {
        Far {
            thing: Noted::of(Source::Lean, 0, true),
            left,
            need_kj,
            have_kj,
            carried_kj: 0,
            chance,
        }
    }

    /// The edges of the law a run cannot show apart: what rots before the
    /// moment is worth nothing there; past the size the thing came with a
    /// kilojoule more is worth nothing; a kilojoule relieves once, the
    /// nearest moment first; patience fades the far.
    #[test]
    fn what_a_list_leaves_is_worth_the_need_relieved_then_once_if_it_keeps() {
        let need = 7_500;
        let one = Fars {
            list: vec![far(16, 30_000, 0, 500)],
            half: 16,
        };
        // A food that keeps 3 journées is not there in 16.
        assert_eq!(one.worth(need, (0, 0), (15_000, 3)), 0);
        assert_eq!(one.lacking(3), 0);
        // One that keeps: 15,000 kJ are two days of need, at one chance
        // in two, at half for a patience of 16 journées at 16 journées.
        assert_eq!(one.worth(need, (0, 0), (15_000, 64)), 500_000);
        assert_eq!(one.lacking(64), 30_000);
        // Past the size, nothing more.
        assert_eq!(
            one.worth(need, (0, 0), (30_000, 64)),
            one.worth(need, (0, 0), (90_000, 64))
        );
        // What it already holds that keeps counts first.
        let held = Fars {
            list: vec![far(16, 30_000, 20_000, 500)],
            half: 16,
        };
        assert_eq!(held.lacking(64), 10_000);
        // Eaten into, what it held relieves less.
        assert!(held.worth(need, (5_000, 0), (0, 0)) < held.worth(need, (20_000, 0), (0, 0)));
        // What it carries is left there only by a list that lays it, and
        // counts as on its way for what it would still gather.
        let arms = Fars {
            list: vec![Far {
                carried_kj: 8_000,
                ..far(16, 30_000, 0, 500)
            }],
            half: 16,
        };
        assert_eq!(arms.worth(need, (0, 0), (0, 0)), 0);
        assert_eq!(
            arms.worth(need, (0, 8_000), (0, 0)),
            one.worth(need, (0, 0), (8_000, 64))
        );
        assert_eq!(arms.lacking(64), 22_000);
        // Two moments of one lean time: a kilojoule relieves once.
        let two = Fars {
            list: vec![far(16, 30_000, 0, 500), far(16, 30_000, 0, 500)],
            half: 16,
        };
        assert_eq!(
            two.worth(need, (0, 0), (30_000, 64)),
            one.worth(need, (0, 0), (30_000, 64))
        );
        assert_eq!(two.lacking(64), 60_000);
        // No patience read: no fading.
        let patient = Fars {
            list: vec![far(16, 30_000, 0, 500)],
            half: 0,
        };
        assert_eq!(patient.worth(need, (0, 0), (15_000, 64)), 1_000_000);
    }
}
