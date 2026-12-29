//! The held list (weighing step 2, 23 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-une-pesee-sous-couches-2026-12-23.md`,
//! § 2.2 and § 2.6; the validated model
//! `modele-tenir-objectifs-2026-12-22.md`, laws 0 to 2 and 5 to 7).
//!
//! The course a weighing chose is kept as its objectives in their order:
//! the pieces of its winning sequence ([`super::shadow`]), each with what
//! it is and where (its piece), why (the need its kind serves), who offers
//! it (its proposer) and what it expected ([`Entry`]). Nothing here is
//! written by us: a list holds what the weighing's own sequence held, two
//! objectives at most, and those it remembers.
//!
//! - **Done act after act, with no weighing** (law 2): at an act's end,
//!   the state its first objective wanted seen (its activity done, its
//!   need ceased), the next objective goes by itself through its proposer
//!   ([`Course::take_next`]). One whose state is already seen is let go
//!   as seen, never started.
//! - **Filled by a state seen or felt, and by nothing else**: a thirst
//!   or a hunger no longer felt, its new home stood on ([`Felt`]). Never a
//!   minute passed, never a promise of nothing: an objective with no such
//!   state seen goes on, or its proposer answers nothing and that is news.
//! - **Held when weighed again** (law 7): a weighing that answers « what
//!   I hold goes on » and adds nothing leaves the list as it was.
//! - **Not done, it stays a memory** (laws 0 and 6): an objective a new
//!   course leaves out sleeps with its uses and the journée of its last
//!   ([`Asleep`]), worn by the memory's own law ([`super::carte::hold`]).
//!   At a weighing with nothing held, the strongest comes back to mind if
//!   what it would add now, by its Will and its memory's strength, pays
//!   the price of a recall ([`super::willpower::recalls`], read in
//!   [`super::shadow::weigh`]); taken, it is in its course again. Its need gone, or
//!   not paying its recall even fresh, it is erased. There is no count of
//!   places in the head (before: one active, three waiting).
//!
//! - **Its bed is its list's last objective** (weighing step 3, 23
//!   December 2026): the bed at home its weighing chose for its winning
//!   list ([`super::shadow::Beds`]), away from it. It waits until the hour
//!   the person set itself for its walk there came ([`super::clock`]),
//!   then goes by itself as any objective; it is filled when it stands at
//!   its home. Chosen again at each weighing; never a memory.
//!
//! Nothing here decides: the weighing chooses, the proposers act.

use super::carte;
use super::expect::{LivedLeg, Now, Rang, Serving};
use super::shadow::{Entry, Key, Kind};
use crate::inventory::Inventory;

/// What its body feels and sees, for the states its objectives want.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the states seen or felt, read together"
)]
pub(super) struct Felt {
    /// Its thirst is felt.
    pub(super) thirst: bool,
    /// It is hungry and its stomach has room (weighing step 4, 23
    /// December 2026, [`crate::Condition::hungry`]): what a meal not begun
    /// waits for. Before, any appetite and any room.
    pub(super) hunger: bool,
    /// It is not sated: some appetite, and room in its stomach. What a
    /// meal begun goes on for: hunger opens, satiety closes.
    pub(super) unsated: bool,
    /// It holds a project not reached.
    pub(super) project: bool,
    /// It stands at its home.
    pub(super) home: bool,
    /// The hour it set itself for its walk to its bed came.
    pub(super) hour: bool,
    /// A desire of its body is left to wake ([`crate::desire`]).
    pub(super) desire: bool,
}

impl Felt {
    /// Whether the state `entry` wants is there, as it feels or sees it;
    /// `begun`: it is the objective it serves.
    fn fills(self, entry: &Entry, begun: bool) -> bool {
        match entry.key().kind {
            Kind::Drink => !self.thirst,
            Kind::Eat | Kind::EatHearth if begun => !self.unsated,
            Kind::Eat | Kind::EatHearth => !self.hunger,
            Kind::Project => !self.project,
            Kind::Bed => self.home,
            Kind::Embrace => !self.desire,
            // What it gathers for its store, its hands' deeds: no state
            // read here; their proposers answer, or do not.
            // Its night beside one of its own: its proposer says when it
            // stands there.
            Kind::Store | Kind::Lay | Kind::Gesture | Kind::Way | Kind::Endure | Kind::Beside => {
                false
            }
        }
    }
}

/// An objective not done, asleep in its memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Asleep {
    entry: Entry,
    /// How many times it was put in a course.
    times: u32,
    /// The journée of the last.
    day: u32,
}

impl Asleep {
    /// The strength of its memory at `today`, in thousandths: its uses,
    /// worn by the time since the last ([`carte::hold`], whose square it
    /// is). Used once today: 1000.
    fn strength(&self, today: u32) -> u64 {
        carte::hold(self.times, self.day, today).isqrt()
    }
}

/// A mind's course: the first objective of its last weighing's winner,
/// those after it, and those it remembers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Course {
    /// What its last weighing's winner does first, with what the weighing
    /// read of it (every objective holds its expectation, 23 December
    /// 2026, [`super::expect`]; before, a name and a place).
    head: Option<Entry>,
    /// Its first objective as it lives it: what it spent against what it
    /// expected ([`Serving`]); `None` asleep, or with nothing held.
    serving: Option<Serving>,
    /// The objectives after it, in order.
    rest: Vec<Entry>,
    /// Those not done, asleep.
    asleep: Vec<Asleep>,
}

impl Course {
    /// The objectives its list holds after `first`, in order, when
    /// `first` is the one it is on (weighing step 5: the held list read
    /// whole by the one weighing in shadow); none otherwise.
    pub(super) fn after(&self, first: Key) -> &[Entry] {
        if self.head.is_some_and(|h| h.key() == first) {
            &self.rest
        } else {
            &[]
        }
    }

    /// Its lists that can grow, summed into `inv` (a measure).
    pub(super) fn inventory(&self, inv: &mut Inventory) {
        inv.add("mind/course/rest", self.rest.len());
        inv.add("mind/course/asleep", self.asleep.len());
    }

    /// Whether `entry` waits: its bed before the hour it set itself for
    /// its walk there (the bed is the last objective of its list, weighing
    /// step 3, 23 December 2026: the list read it reached in the light,
    /// from where it rested until then).
    fn waits(felt: Felt, entry: &Entry) -> bool {
        entry.key().kind == Kind::Bed && !felt.hour
    }

    /// Whether an objective follows its first, its state not yet there.
    pub(super) fn has_next(&self, felt: Felt) -> bool {
        self.rest
            .iter()
            .any(|e| !felt.fills(e, false) && !Self::waits(felt, e))
    }

    /// Its first objective's state seen, the next goes: those already
    /// filled are let go as seen, the first that is not becomes what it
    /// does. `None`: its list ended.
    pub(super) fn take_next(&mut self, felt: Felt, now: Now) -> Option<Entry> {
        while !self.rest.is_empty() {
            if Self::waits(felt, &self.rest[0]) {
                break;
            }
            let e = self.rest.remove(0);
            if !felt.fills(&e, false) {
                self.head = Some(e);
                self.serving = Some(Serving::begin(&e.expects, now));
                return Some(e);
            }
        }
        self.head = None;
        self.serving = None;
        None
    }

    /// A weighing chose: its winner does `first`, then `rest`. Answering
    /// « what I hold goes on » (`held`), or the same first again, with
    /// nothing after, the list stays as it was; else the new one takes its
    /// place, and what the old one still held sleeps in its memory.
    pub(super) fn weighed(
        &mut self,
        (first, held): (Entry, bool),
        (rest, bed): ([Option<Entry>; 2], Option<Entry>),
        (today, grove): (u32, i32),
        now: Now,
    ) {
        let after: Vec<Entry> = rest.into_iter().flatten().collect();
        let before = self.head.filter(|h| h.key() == first.key());
        let same = held || before.is_some();
        // The same objective chosen again, its leg under way ends against
        // what it was the expectation of and a new one begins; another,
        // it serves it from now.
        match (before, self.serving.as_mut()) {
            (Some(old), Some(serving)) => serving.again(&old.expects, &first.expects, now),
            _ => self.serving = Some(Serving::begin(&first.expects, now)),
        }
        self.head = Some(first);
        let first = first.key();
        // Its bed is its list's last objective, as this weighing chose it.
        self.rest.retain(|e| e.key().kind != Kind::Bed);
        if !(after.is_empty() && same) {
            for e in std::mem::replace(&mut self.rest, after) {
                if e.key() != first && !self.rest.iter().any(|n| n.key() == e.key()) {
                    self.sleeps(e, (today, grove));
                }
            }
            // What is in the course is not asleep.
            let rest = &self.rest;
            self.asleep.retain(|a| {
                a.entry.key() != first && !rest.iter().any(|e| e.key() == a.entry.key())
            });
        }
        self.rest.extend(bed);
    }

    /// Nothing held, nothing offered: its list is empty, what it held
    /// sleeps.
    pub(super) fn emptied(&mut self, (today, grove): (u32, i32)) {
        self.head = None;
        self.serving = None;
        for e in std::mem::take(&mut self.rest) {
            self.sleeps(e, (today, grove));
        }
    }

    /// `entry`, not done, stays a memory: one more use, today. A
    /// gathering is one memory a grove of side `grove` (the unit a place
    /// is judged by), as the last one left it.
    fn sleeps(&mut self, entry: Entry, (today, grove): (u32, i32)) {
        // A bed not reached is no memory: tonight's is chosen again.
        if entry.key().kind == Kind::Bed {
            return;
        }
        let of = |e: &Entry| {
            let at = e.key().at;
            (e.key().kind, at.x.div_euclid(grove), at.y.div_euclid(grove))
        };
        let same = |a: &Entry| {
            a.key() == entry.key() || (a.gathers() && entry.gathers() && of(a) == of(&entry))
        };
        if let Some(a) = self.asleep.iter_mut().find(|a| same(&a.entry)) {
            a.entry = entry;
            a.times = a.times.saturating_add(1);
            a.day = today;
        } else {
            self.asleep.push(Asleep {
                entry,
                times: 1,
                day: today,
            });
        }
    }

    /// The objective that may come back to its mind at a weighing: those
    /// whose state is there are erased; of the others, the one whose
    /// promise by its memory's strength is the greatest, with that
    /// strength in thousandths. The weighing says whether it pays its
    /// recall, by what it would add now ([`super::shadow::weigh`]).
    pub(super) fn recall(&mut self, felt: Felt, today: u32) -> Option<(Entry, u64)> {
        self.asleep.retain(|a| !felt.fills(&a.entry, false));
        self.asleep
            .iter()
            .map(|a| (a.entry, a.strength(today)))
            .max_by_key(|(e, strength)| {
                (
                    i128::from(e.expects.net()) * i128::from(*strength),
                    std::cmp::Reverse((e.key().at.x, e.key().at.y)),
                )
            })
    }

    /// Its first objective, if it holds one.
    pub(super) fn head(&self) -> Option<&Entry> {
        self.head.as_ref()
    }

    /// Whether the state its first objective wants is there.
    pub(super) fn head_filled(&self, felt: Felt) -> bool {
        self.head.is_some_and(|h| felt.fills(&h, true))
    }

    /// The glance at its first objective (each tick, no thought;
    /// [`Serving::glance`]): what it spent against what it expected,
    /// standing where its work is or not; far worse than usual, what it
    /// spent on the leg under way, once.
    pub(super) fn glance(&mut self, at_place: bool, now: Now) -> Option<Rang> {
        let head = self.head.as_ref()?;
        self.serving.as_mut()?.glance(&head.expects, at_place, now)
    }

    /// Asleep, it serves nothing: what it lived of its first objective
    /// so far is let go; its next weighing reads it again.
    pub(super) fn sleeps_now(&mut self) {
        self.serving = None;
    }

    /// The state its first objective wanted came: the legs it lived,
    /// each against what it expected of it.
    pub(super) fn came(&mut self, now: Now) -> [Option<LivedLeg>; 2] {
        match (self.head.as_ref(), self.serving.take()) {
            (Some(head), Some(serving)) => serving.came(&head.expects, now),
            _ => [None; 2],
        }
    }

    /// `key`'s reason is gone (it did not pay its recall even fresh, or
    /// its proposer answered nothing): erased.
    pub(super) fn erase(&mut self, key: Key) {
        self.asleep.retain(|a| a.entry.key() != key);
    }

    /// The act for two with `who` was asked and not answered, seen: every
    /// objective of its list that was that act, weighed before the
    /// answer, is gone with what it was weighed on; offered again, it is
    /// weighed at what is now expected of that person
    /// ([`super::desire`]).
    pub(super) fn unanswered(&mut self, who: crate::BodyId) {
        let with = |e: &Entry| e.piece.who() == Some(who);
        self.asleep.retain(|a| !with(&a.entry));
        self.rest.retain(|e| !with(e));
        if self.head.as_ref().is_some_and(with) {
            self.head = None;
            self.serving = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Pos;

    const NOW: Now = Now {
        tick: 0,
        per_minute: 10,
        worst: [0; 9],
    };

    const THIRSTY_HUNGRY: Felt = Felt {
        thirst: true,
        hunger: true,
        unsated: true,
        project: false,
        home: false,
        hour: false,
        desire: false,
    };

    fn entry(kind: Kind, x: i32) -> Entry {
        Entry::test(kind, Pos::new(x, 0), 5_000)
    }

    /// The edge the runs cannot show (the defect of the branch #630: an
    /// objective thrown away as filled when it was not): an objective
    /// leaves the list only by its state seen or felt; one already filled
    /// is let go as seen, the next that is not is the one that goes.
    #[test]
    fn an_objective_leaves_only_by_its_state_seen_and_one_filled_is_never_started() {
        let mut course = Course::default();
        let (drink, gather) = (entry(Kind::Drink, 1), entry(Kind::Store, 2));
        course.weighed(
            (entry(Kind::EatHearth, 0), false),
            ([Some(drink), Some(gather)], None),
            (3, 64),
            NOW,
        );
        // Its meal done, its thirst still felt: the drink goes, the
        // gathering waits its turn.
        assert!(course.has_next(THIRSTY_HUNGRY));
        assert_eq!(course.clone().take_next(THIRSTY_HUNGRY, NOW), Some(drink));
        // Its thirst gone meanwhile (it rained in its hollow): the drink is
        // let go as seen, and the gathering, whose state nothing here
        // reads, is not passed for filled: it goes.
        let quenched = Felt {
            thirst: false,
            ..THIRSTY_HUNGRY
        };
        assert_eq!(course.take_next(quenched, NOW), Some(gather));
        assert_eq!(course.take_next(quenched, NOW), None, "its list ended");
    }

    /// Hunger opens, satiety closes (weighing step 4): a meal begun is
    /// filled only when it is sated, its hunger fallen back or not; a meal
    /// not begun waits for its hunger.
    #[test]
    fn a_meal_begun_is_filled_only_sated_and_one_not_begun_waits_for_hunger() {
        let mut course = Course::default();
        let meal = entry(Kind::EatHearth, 1);
        course.weighed(
            (entry(Kind::EatHearth, 0), false),
            ([Some(meal), None], None),
            (3, 64),
            NOW,
        );
        // Its food gone at a third of its stomach, its hunger fallen back:
        // not sated, its objective is open.
        let cut_short = Felt {
            thirst: false,
            hunger: false,
            ..THIRSTY_HUNGRY
        };
        assert!(!course.head_filled(cut_short));
        let sated = Felt {
            unsated: false,
            ..cut_short
        };
        assert!(course.head_filled(sated));
        // The meal after it, not begun: with no hunger it is let go as
        // seen, never started.
        assert!(!course.has_next(cut_short));
        assert_eq!(course.take_next(cut_short, NOW), None);
    }

    #[test]
    fn what_it_holds_going_on_keeps_its_list_and_a_new_course_puts_the_old_to_sleep() {
        let mut course = Course::default();
        let (eat, drink, gather) = (
            entry(Kind::EatHearth, 0),
            entry(Kind::Drink, 1),
            entry(Kind::Store, 2),
        );
        course.weighed((drink, false), ([Some(gather), None], None), (3, 64), NOW);
        // Weighed again on its way to the water, « what I hold goes on »:
        // the gathering is still after it.
        course.weighed((drink, true), ([None, None], None), (3, 64), NOW);
        assert!(course.has_next(THIRSTY_HUNGRY));
        // A meal takes its place: the gathering, not done, sleeps.
        course.weighed((eat, false), ([None, None], None), (3, 64), NOW);
        assert!(!course.has_next(THIRSTY_HUNGRY));
        // It comes back by its memory's strength, worn by the journées.
        let (back, fresh) = course.recall(THIRSTY_HUNGRY, 3).expect("remembered");
        assert_eq!((back, fresh), (gather, 1000));
        let (_, worn) = course.recall(THIRSTY_HUNGRY, 12).expect("remembered");
        assert!(worn < fresh, "{worn} against {fresh}");
        // Its reason gone, it is erased.
        course.erase(gather.key());
        assert_eq!(course.recall(THIRSTY_HUNGRY, 12), None);
    }

    /// The edge the runs cannot show (weighing step 3): its bed is its
    /// list's last objective. It waits until its hour came, then goes by
    /// itself; it is filled when it stands at its home; a weighing chooses
    /// it again, and a bed not reached is never a memory.
    #[test]
    fn its_bed_is_the_last_objective_waits_its_hour_and_is_never_a_memory() {
        let mut course = Course::default();
        let (drink, bed) = (entry(Kind::Drink, 1), entry(Kind::Bed, 9));
        let eat = entry(Kind::EatHearth, 0);
        course.weighed((eat, false), ([Some(drink), None], Some(bed)), (3, 64), NOW);
        let quenched = Felt {
            thirst: false,
            ..THIRSTY_HUNGRY
        };
        let at_its_hour = Felt {
            hour: true,
            ..quenched
        };
        // Before its hour, its drink done: nothing follows, its list ended.
        assert!(course.has_next(THIRSTY_HUNGRY));
        assert!(!course.has_next(quenched));
        assert_eq!(course.clone().take_next(quenched, NOW), None);
        // Its hour come: its bed goes, after its drink.
        assert_eq!(course.clone().take_next(at_its_hour, NOW), Some(bed));
        let thirsty_at_its_hour = Felt {
            hour: true,
            ..THIRSTY_HUNGRY
        };
        assert_eq!(
            course.clone().take_next(thirsty_at_its_hour, NOW),
            Some(drink)
        );
        // Standing at its home, its bed is filled: never started.
        let home = Felt {
            home: true,
            ..at_its_hour
        };
        assert!(!course.has_next(home));
        // Weighed again, the same list held: one bed, the one this
        // weighing chose; no bed, none.
        let nearer = entry(Kind::Bed, 5);
        course.weighed((eat, true), ([None, None], Some(nearer)), (3, 64), NOW);
        assert_eq!(course.rest, vec![drink, nearer]);
        course.weighed((eat, true), ([None, None], None), (3, 64), NOW);
        assert_eq!(course.rest, vec![drink]);
        // A new list: the drink left out sleeps, a bed never does.
        course.weighed((eat, true), ([None, None], Some(bed)), (3, 64), NOW);
        course.weighed(
            (entry(Kind::Store, 2), false),
            ([Some(eat), None], None),
            (3, 64),
            NOW,
        );
        assert_eq!(course.asleep.len(), 1);
        assert_eq!(course.asleep[0].entry, drink);
    }
}
