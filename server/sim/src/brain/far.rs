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
//! **The journées to come are moments too** (D76 amended, 28 December
//! 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-prevoir-et-garder-2026-12-25.md`,
//! its § 2 and its step 3). A head lived a need every journée it lived
//! ([`super::coming`]): each journée to come is a moment at the list's
//! end as a far moment is, nearer and sure, asking what it and those its
//! hand feeds eat in a journée, and costing with nothing made ready the
//! lesser of two, the need itself or its next answer made that journée.
//! A far moment costs the need itself, at its chance. **A need is
//! counted once**: a far moment sits at its journée with the size it
//! came with, and the journées it covers from there, as many as that
//! size in days of need, are not counted as journées to come as well (a
//! ruling of the main session, 28 December 2026, not the project
//! lead's).
//!
//! **Each moment within what a thing keeps.** What is left is lots, each
//! with the last journée its head believes it good at
//! ([`super::store::Stores::keep`]): a lot relieves the moments up to
//! that journée and none past it, the nearest moment first, the lot
//! ending soonest first, once.
//!
//! **Tonight is the nearest moment** (D76 amended, 28 December 2026, the
//! model's step 4). What tonight still asks, of itself and of those its
//! hand feeds ([`super::eaten::asks`]), is the moment at no journée: it
//! costs the need itself, no next answer being left at the night, where
//! a list ends, and nothing fades it. What its arms hold relieves it
//! unlaid (it is with the body tonight); the later moments only once
//! laid. Before, tonight was a quantity read apart, a written piece: a
//! field of its own ([`super::store::Stores`], « wanted »), a term of
//! its own in the weighing (worth a day of need up to it), and a ceiling
//! eaten first here with no worth. (Rulings of the main session, not the
//! project lead's: the cost, and what is carried.)
//!
//! **One heap, one reading.** For tonight a heap counts as remembered
//! ([`pooling::laid_kj`]), as for the journées after
//! ([`pooling::laid_lots`]): the main session's suggestion, accepted by
//! the project lead on 28 December 2026 (« Je suis d'accord avec ta
//! question, je suis d'accord avec ta suggestion, on y va. »). Before
//! (D58 amended 21 December 2026, undone for tonight): for tonight a
//! heap counted only where it was seen, so out of sight of its camp one
//! gathered tonight's whole ask again whatever lay at home.
//!
//! Before (the written piece removed, 28 December 2026): keeping was yes
//! or no. A food left counted whole at a far moment if believed to keep
//! until it and for nothing at all otherwise, so what keeps three
//! journées was worth nothing for later, and what keeps a cycle nothing
//! before the far moment.
//!
//! Simplifications, named: what a list gathers for later is not eaten
//! within that list; the others' needs then are theirs of a journée as it
//! believes them, by its tie, at the size its own thing came with; whether
//! a heap will still be its own is not read (possession: its lot); those
//! of [`super::coming`] (no crop foreseen coming on; journée by journée).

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
    /// The journées it covers from there: its size in days of need.
    covers: u32,
    /// Its chance, per mille.
    chance: u64,
}

/// A thing left: the last journée to come it is believed good at, and
/// its kilojoules.
type Lot = (u32, u64);

/// A moment at a list's end: the journées to it, what it asks, kJ, and
/// what it costs with nothing made ready, per mille of the need itself
/// (a far moment: its chance; a journée to come: its next answer's
/// price); whether it is a far moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Moment {
    at: u32,
    need_kj: u64,
    cost: u64,
    far: bool,
}

/// The moments a mind holds that something a list leaves relieves, the
/// nearest first, with what it holds for them and its patience.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fars {
    /// Its far moments, the nearest first.
    list: Vec<Far>,
    /// Its far moments and its journées to come, the nearest first.
    moments: Vec<Moment>,
    /// The nearest moment: what tonight still asks, kJ, at the need
    /// itself, unfaded.
    tonight: u64,
    /// What it holds for tonight, kJ ([`held_tonight`]).
    held_tonight: u64,
    /// What it laid where it sleeps, and what it carries (left there
    /// only by a list that lays it): lots, the soonest ending first.
    laid: Vec<Lot>,
    carried: Vec<Lot>,
    /// Its patience: the journées at which a thing is worth half.
    half: u64,
}

/// Of `lots` (the soonest ending first), the `cap` kJ that end last:
/// what is eaten of them is eaten of the soonest ending first.
fn capped(lots: &[Lot], cap: u64, into: &mut Vec<Lot>) {
    let all = lots.iter().fold(0_u64, |sum, l| sum.saturating_add(l.1));
    let mut gone = all.saturating_sub(cap);
    for &(last, kj) in lots {
        let takes = kj.min(gone);
        gone -= takes;
        if kj > takes {
            into.push((last, kj - takes));
        }
    }
}

impl Fars {
    /// Whether it holds no moment: no far moment and no journée to come
    /// (it eats nothing of its own, or nothing it holds or knows of
    /// keeps a journée). Before (28 December 2026): whether it held no
    /// far moment, the gate of the gathering for later and of laying in
    /// the weighing; a journée to come is a moment, so every head that
    /// eats holds some.
    pub(super) fn is_empty(&self) -> bool {
        self.tonight == 0 && self.moments.is_empty()
    }

    /// What the nearest moment asks, kJ: what tonight still asks.
    pub(super) fn tonight(&self) -> u64 {
        self.tonight
    }

    /// What it holds for tonight, kJ ([`held_tonight`]).
    pub(super) fn held_tonight(&self) -> u64 {
        self.held_tonight
    }

    /// What the nearest moment still lacks of what it holds for it, kJ.
    pub(super) fn tonight_lacks(&self) -> u64 {
        self.tonight.saturating_sub(self.held_tonight)
    }

    /// How many far moments it holds.
    pub(super) fn count(&self) -> usize {
        self.list.len()
    }

    /// The nearest far moment's thing.
    pub(super) fn nearest(&self) -> Option<Noted> {
        self.list.first().map(|f| f.thing)
    }

    /// What `old` kJ left of what it had laid, `laid` kJ of what it
    /// carried laid by the list, and `new` kJ more, believed to keep
    /// `keeps` journées, relieve at its moments, in millionths of a day
    /// of `need` kJ; with what each moment still lacks, summed over
    /// those `new` would reach. `days`: tonight and its journées to come
    /// read with its far moments; without, its far moments alone.
    /// `comes`: the list lays `new` where it sleeps; without, `new` is
    /// in its arms tonight and left nowhere after.
    fn read(
        &self,
        need: u64,
        (old, laid): (u64, u64),
        (mut new, keeps, comes): (u64, u32, bool),
        days: bool,
    ) -> (i64, u64) {
        let need = need.max(1);
        let (mut value, mut lack) = (0_u128, 0_u64);
        let (mut had, mut arms) = (self.laid.clone(), self.carried.clone());
        if days && self.tonight > 0 {
            // The nearest moment: what it holds for tonight relieves it
            // first, out of its arms then out of its heaps, the lot
            // ending soonest first; then what the list gathers.
            let held = self.tonight.min(self.held_tonight);
            let mut asks = held;
            for lot in arms.iter_mut().chain(&mut had) {
                let takes = lot.1.min(asks);
                lot.1 -= takes;
                asks -= takes;
            }
            let fresh = new.min(self.tonight - held);
            new -= fresh;
            lack = self.tonight - held - fresh;
            value = u128::from(held + fresh) * 1_000_000 / u128::from(need);
        }
        if !comes {
            new = 0;
        }
        let mut lots = Vec::with_capacity(had.len() + arms.len() + 1);
        capped(&had, old, &mut lots);
        capped(&arms, laid, &mut lots);
        lots.sort_unstable();
        if new > 0 {
            let at = lots.partition_point(|l| l.0 <= keeps);
            lots.insert(at, (keeps, new));
        }
        let mut from = 0;
        for m in self.moments.iter().filter(|m| days || m.far) {
            while lots.get(from).is_some_and(|l| l.0 < m.at) {
                from += 1;
            }
            let mut lacks = m.need_kj;
            for lot in &mut lots[from..] {
                let takes = lot.1.min(lacks);
                lot.1 -= takes;
                lacks -= takes;
                if lacks == 0 {
                    break;
                }
            }
            if keeps >= m.at && m.cost > 0 {
                lack = lack.saturating_add(lacks);
            }
            let fade = if self.half == 0 {
                1000
            } else {
                self.half * 1000 / (self.half + u64::from(m.at))
            };
            value += u128::from(m.need_kj - lacks) * 1_000_000 / u128::from(need)
                * u128::from(m.cost)
                / 1000
                * u128::from(fade)
                / 1000;
        }
        (i64::try_from(value).unwrap_or(i64::MAX), lack)
    }

    /// What a list that leaves `old` kJ of what it had laid, `laid` kJ of
    /// what it carried, and `new` kJ more keeping `keeps` journées is
    /// worth at its moments.
    pub(super) fn worth(&self, need: u64, held: (u64, u64), new: (u64, u32)) -> i64 {
        self.read(need, held, (new.0, new.1, true), true).0
    }

    /// [`Fars::worth`] of a list that sleeps away from where it lays:
    /// the `new` kJ in its arms relieve tonight and are left nowhere.
    pub(super) fn worth_unlaid(&self, need: u64, held: (u64, u64), new: u64) -> i64 {
        self.read(need, held, (new, 0, false), true).0
    }

    /// The kilojoules more of a food keeping `keeps` journées that would
    /// still relieve something at its moments: past them, one more is
    /// worth nothing there. What it carries counts as on its way.
    pub(super) fn lacking(&self, keeps: u32) -> u64 {
        self.read(1, (u64::MAX, u64::MAX), (0, keeps, true), true).1
    }

    /// [`Fars::lacking`] at its far moments alone: the end of a gathering
    /// the rank's order sent, as it was before the journées to come were
    /// read (PROVISIONAL with that order, `rank::gather_store`; what the
    /// nearest moment lacks ends it beside, [`super::store::to_gather`]).
    pub(super) fn lacking_far(&self, keeps: u32) -> u64 {
        self.read(1, (u64::MAX, u64::MAX), (0, keeps, true), false)
            .1
    }

    /// Its moments set from its far moments and the journées to come
    /// `days` (each with what it asks and its price), a need counted
    /// once (the module's text).
    fn set(&mut self, mut list: Vec<Far>, days: &[(u64, u64)]) {
        list.sort_by_key(|f| (f.left, f.thing));
        let covered = |d: u32| {
            list.iter()
                .any(|f| d >= f.left && d - f.left < f.covers.max(1))
        };
        let mut moments: Vec<Moment> = list
            .iter()
            .map(|f| Moment {
                at: f.left,
                need_kj: f.need_kj,
                cost: f.chance,
                far: true,
            })
            .collect();
        moments.extend((1_u32..).zip(days).filter(|(d, _)| !covered(*d)).map(
            |(d, &(need_kj, price))| Moment {
                at: d,
                need_kj,
                cost: price,
                far: false,
            },
        ));
        // The nearest first; of one journée, as its far moments stand.
        moments.sort_by_key(|m| m.at);
        self.list = list;
        self.moments = moments;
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
        let mut fars = Fars {
            laid: vec![(u32::MAX, have_kj)],
            half,
            ..Fars::default()
        };
        fars.set(
            vec![Far {
                thing: Noted::of(super::noted::Source::Lean, 0, true),
                left,
                need_kj,
                covers: 1,
                chance,
            }],
            &[],
        );
        fars
    }

    /// Tonight still asking `kj`, nothing held (a test's).
    pub(in crate::brain) fn asking(kj: u64) -> Self {
        Fars {
            tonight: kj,
            ..Fars::default()
        }
    }

    /// The same, carrying `kj` that keeps till its moments (a test's).
    pub(in crate::brain) fn carrying(mut self, kj: u64) -> Self {
        self.carried = vec![(u32::MAX, kj)];
        self
    }
}

/// What `mind` holds for tonight, kJ: what it carries, and its heaps as
/// it remembers them, as the later moments read them (the module's
/// text; the one place of that reading).
fn held_tonight(world: &World, rules: &Content, body: &Body, mind: &mut Mind) -> u64 {
    super::carried_believed(world, rules, body.id(), mind).saturating_add(pooling::laid_kj(
        world,
        rules,
        body.pos(),
        mind,
    ))
}

/// The moments `mind` holds now, as its weighing reads them: read at
/// its thought, as what home holds for it is.
pub(super) fn refresh(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    mind.far = Fars::default();
    // In shadow: what it had counted for a moment it holds no more.
    super::heap::moments_gone(world, rules, body, mind);
    let day = today_u32(world);
    let per_day = world.calendar().ticks_per_day();
    let eats = mind.stores.need_kj() + super::eaten::asks(world, rules, body, mind).0;
    let list: Vec<Far> = mind
        .sequels
        .held()
        .iter()
        .filter(|m| m.thing.begins && m.size > 0 && relieved_by_food(m.thing.touch))
        .map(|m| Far {
            thing: m.thing,
            left: m.left(day),
            need_kj: eats * u64::from(m.size) / 1000,
            covers: m.size.div_ceil(1000),
            chance: u64::from(m.chance),
        })
        .collect();
    let ahead = super::coming::ahead(world, rules, body, mind);
    let lots = |lots: Vec<(u64, u32)>| {
        let mut lots: Vec<Lot> = lots.into_iter().map(|(kj, last)| (last, kj)).collect();
        lots.sort_unstable();
        lots
    };
    let mut far = Fars {
        tonight: ahead.tonight,
        held_tonight: held_tonight(world, rules, body, mind),
        laid: lots(ahead.laid),
        carried: lots(ahead.carried),
        half: mind.half_days(rules, season_days(world)),
        ..Fars::default()
    };
    far.set(list, &ahead.days);
    // In shadow: the most it counted as laid for each far moment, what
    // it laid that it believes still good then.
    let counted: Vec<(Noted, u64)> = far
        .list
        .iter()
        .map(|f| {
            let by = (u64::from(day) + u64::from(f.left)) * per_day;
            (
                f.thing,
                pooling::kept_kj(world, rules, body.pos(), mind, by),
            )
        })
        .collect();
    super::heap::moments_counted(mind, day, counted.into_iter());
    mind.far = far;
}

#[cfg(test)]
mod tests {
    use super::{Far, Fars};
    use crate::brain::noted::{Noted, Source};

    fn far(left: u32, need_kj: u64, chance: u64) -> Far {
        Far {
            thing: Noted::of(Source::Lean, 0, true),
            left,
            need_kj,
            covers: 1,
            chance,
        }
    }

    fn fars(list: Vec<Far>, days: &[(u64, u64)], half: u64) -> Fars {
        let mut f = Fars {
            half,
            ..Fars::default()
        };
        f.set(list, days);
        f
    }

    /// The edges of the far moment a run cannot show apart: what rots
    /// before the moment is worth nothing there; past the size the thing
    /// came with a kilojoule more is worth nothing; a kilojoule relieves
    /// once, the nearest moment first; patience fades the far.
    #[test]
    fn what_a_list_leaves_is_worth_the_need_relieved_then_once_if_it_keeps() {
        let need = 7_500;
        let one = fars(vec![far(16, 30_000, 500)], &[], 16);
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
        let held = Fars::one(16, (30_000, 20_000), 500, 16);
        assert_eq!(held.lacking(64), 10_000);
        // Eaten into, what it held relieves less.
        assert!(held.worth(need, (5_000, 0), (0, 0)) < held.worth(need, (20_000, 0), (0, 0)));
        // What it carries is left there only by a list that lays it, and
        // counts as on its way for what it would still gather.
        let arms = Fars::one(16, (30_000, 0), 500, 16).carrying(8_000);
        assert_eq!(arms.worth(need, (0, 0), (0, 0)), 0);
        assert_eq!(
            arms.worth(need, (0, 8_000), (0, 0)),
            one.worth(need, (0, 0), (8_000, 64))
        );
        assert_eq!(arms.lacking(64), 22_000);
        // Two moments of one lean time: a kilojoule relieves once.
        let two = fars(vec![far(16, 30_000, 500), far(16, 30_000, 500)], &[], 16);
        assert_eq!(
            two.worth(need, (0, 0), (30_000, 64)),
            one.worth(need, (0, 0), (30_000, 64))
        );
        assert_eq!(two.lacking(64), 60_000);
        // No patience read: no fading.
        let patient = fars(vec![far(16, 30_000, 500)], &[], 0);
        assert_eq!(patient.worth(need, (0, 0), (15_000, 64)), 1_000_000);
    }

    /// The new law's edges: a thing left is worth each journée to come
    /// within what it keeps, at that journée's next answer's price, and
    /// nothing past it; the lot ending soonest relieves first; tonight
    /// is relieved first by what is held for it; a need is
    /// counted once, the journées a far moment covers being its own; a
    /// gathering the order sent reads its far moments alone.
    #[test]
    fn a_thing_left_is_worth_each_moment_within_what_it_keeps_a_need_counted_once() {
        let need = 10_000;
        // Four journées asking a day each: a cheap answer the first two,
        // none after. No fading.
        let days = [(need, 100), (need, 100), (need, 1000), (need, 1000)];
        let near = fars(vec![], &days, 0);
        // What keeps one journée is worth that journée at its price,
        // however much of it; what keeps three reaches the third, at the
        // need itself.
        assert_eq!(near.worth(need, (0, 0), (90_000, 1)), 100_000);
        assert_eq!(near.worth(need, (0, 0), (30_000, 3)), 1_200_000);
        assert_eq!(near.lacking(1), 10_000);
        assert_eq!(near.lacking(3), 30_000);
        // The lot ending soonest relieves first: what it holds that
        // keeps one journée spares the load its first journée.
        let mut held = near.clone();
        held.laid = vec![(1, 10_000)];
        assert_eq!(
            held.worth(need, (u64::MAX, 0), (20_000, 3)) - held.worth(need, (u64::MAX, 0), (0, 0)),
            100_000 + 1_000_000
        );
        assert_eq!(held.lacking(3), 20_000);
        // Tonight is the nearest moment: what it holds for tonight
        // relieves it first, at the need itself, and is spent.
        held.tonight = 10_000;
        held.held_tonight = 10_000;
        assert_eq!(held.worth(need, (u64::MAX, 0), (0, 0)), 1_000_000);
        assert_eq!(held.lacking(3), 30_000);
        // A far moment three journées ahead, two days of need in size,
        // one chance in two: the journées it covers are its own.
        let mut lean = fars(
            vec![Far {
                covers: 2,
                ..far(3, 20_000, 500)
            }],
            &days,
            0,
        );
        assert_eq!(lean.moments.len(), 3);
        assert_eq!(lean.lacking(64), 10_000 + 10_000 + 20_000);
        assert_eq!(
            lean.worth(need, (0, 0), (40_000, 64)),
            100_000 + 100_000 + 1_000_000
        );
        // What keeps two journées never reaches it.
        assert_eq!(lean.worth(need, (0, 0), (40_000, 2)), 200_000);
        // The order's end reads the far moment alone, tonight beside.
        lean.tonight = 5_000;
        assert_eq!(lean.lacking_far(64), 20_000);
        assert_eq!(lean.lacking_far(2), 0);
    }

    /// Tonight is the nearest moment: it costs the need itself, unfaded;
    /// what is held for it relieves it first and no later moment after;
    /// what a list gathers relieves it before any journée to come, laid
    /// or not, and the later moments only laid; met, a kilojoule more is
    /// worth only what the later moments give.
    #[test]
    fn tonight_is_the_nearest_moment_at_the_need_itself_relieved_unlaid() {
        let need = 10_000;
        // Tomorrow asks a day at a cheap answer; a patience of one
        // journée halves it; tonight still asks 6,000 kJ.
        let mut f = fars(vec![], &[(need, 100)], 1);
        f.tonight = 6_000;
        assert!(!f.is_empty());
        assert!(!Fars::asking(1).is_empty());
        assert_eq!(f.tonight_lacks(), 6_000);
        // Nothing held: 4,000 kJ gathered relieve tonight, whole.
        assert_eq!(f.worth(need, (0, 0), (4_000, 0)), 400_000);
        assert_eq!(f.worth_unlaid(need, (0, 0), 4_000), 400_000);
        // Past tonight the rest reaches tomorrow only laid, and only if
        // it keeps: 10,000 kJ at a tenth, halved.
        assert_eq!(f.worth_unlaid(need, (0, 0), 20_000), 600_000);
        assert_eq!(f.worth(need, (0, 0), (20_000, 0)), 600_000);
        assert_eq!(f.worth(need, (0, 0), (20_000, 1)), 600_000 + 50_000);
        assert_eq!(f.lacking(0), 6_000);
        assert_eq!(f.lacking(1), 16_000);
        // What it holds for tonight, in its arms unlaid, relieves it
        // first: a gathering is worth what is still lacking alone.
        f.carried = vec![(1, 5_000)];
        f.held_tonight = 5_000;
        assert_eq!(f.tonight_lacks(), 1_000);
        let base = f.worth(need, (0, 0), (0, 0));
        assert_eq!(base, 500_000);
        assert_eq!(f.worth(need, (0, 0), (4_000, 0)) - base, 100_000);
        // Spent on tonight, what it carries leaves nothing to lay for
        // tomorrow.
        assert_eq!(f.worth(need, (0, u64::MAX), (0, 0)), base);
        // Tonight met and more: laid, the rest is tomorrow's.
        f.carried = vec![(1, 9_000)];
        f.held_tonight = 9_000;
        assert_eq!(f.tonight_lacks(), 0);
        assert_eq!(f.lacking(0), 0);
        assert_eq!(
            f.worth(need, (0, u64::MAX), (0, 0)) - f.worth(need, (0, 0), (0, 0)),
            15_000
        );
    }
}
