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
//! Nothing here decides: the weighing chooses, the proposers act.

use super::carte;
use super::shadow::{Entry, Key, Kind};
use crate::inventory::Inventory;

/// What its body feels and sees, for the states its objectives want.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "three states seen or felt, read together"
)]
pub(super) struct Felt {
    /// Its thirst is felt.
    pub(super) thirst: bool,
    /// Its hunger is felt and its stomach has room.
    pub(super) hunger: bool,
    /// It holds a project not reached.
    pub(super) project: bool,
}

impl Felt {
    /// Whether the state `entry` wants is there, as it feels or sees it.
    fn fills(self, entry: &Entry) -> bool {
        match entry.key().kind {
            Kind::Drink => !self.thirst,
            Kind::Eat | Kind::EatCarried | Kind::EatHearth => !self.hunger,
            Kind::Project => !self.project,
            // What it gathers for its store, its hands' deeds: no state
            // read here; their proposers answer, or do not.
            Kind::Store | Kind::Gesture | Kind::Way | Kind::Endure => false,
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
    /// What its last weighing's winner does first.
    head: Option<Key>,
    /// The objectives after it, in order.
    rest: Vec<Entry>,
    /// Those not done, asleep.
    asleep: Vec<Asleep>,
}

impl Course {
    /// Its lists that can grow, summed into `inv` (a measure).
    pub(super) fn inventory(&self, inv: &mut Inventory) {
        inv.add("mind/course/rest", self.rest.len());
        inv.add("mind/course/asleep", self.asleep.len());
    }

    /// Whether an objective follows its first, its state not yet there.
    pub(super) fn has_next(&self, felt: Felt) -> bool {
        self.rest.iter().any(|e| !felt.fills(e))
    }

    /// Its first objective's state seen, the next goes: those already
    /// filled are let go as seen, the first that is not becomes what it
    /// does. `None`: its list ended.
    pub(super) fn take_next(&mut self, felt: Felt) -> Option<Entry> {
        while !self.rest.is_empty() {
            let e = self.rest.remove(0);
            if !felt.fills(&e) {
                self.head = Some(e.key());
                return Some(e);
            }
        }
        self.head = None;
        None
    }

    /// A weighing chose: its winner does `first`, then `rest`. Answering
    /// « what I hold goes on » (`held`), or the same first again, with
    /// nothing after, the list stays as it was; else the new one takes its
    /// place, and what the old one still held sleeps in its memory.
    pub(super) fn weighed(
        &mut self,
        (first, held): (Key, bool),
        rest: [Option<Entry>; 2],
        (today, grove): (u32, i32),
    ) {
        let after: Vec<Entry> = rest.into_iter().flatten().collect();
        let same = held || self.head == Some(first);
        self.head = Some(first);
        if after.is_empty() && same {
            return;
        }
        for e in std::mem::replace(&mut self.rest, after) {
            if e.key() != first && !self.rest.iter().any(|n| n.key() == e.key()) {
                self.sleeps(e, (today, grove));
            }
        }
        // What is in the course is not asleep.
        let rest = &self.rest;
        self.asleep
            .retain(|a| a.entry.key() != first && !rest.iter().any(|e| e.key() == a.entry.key()));
    }

    /// Nothing held, nothing offered: its list is empty, what it held
    /// sleeps.
    pub(super) fn emptied(&mut self, (today, grove): (u32, i32)) {
        self.head = None;
        for e in std::mem::take(&mut self.rest) {
            self.sleeps(e, (today, grove));
        }
    }

    /// `entry`, not done, stays a memory: one more use, today. A
    /// gathering is one memory a grove of side `grove` (the unit a place
    /// is judged by), as the last one left it.
    fn sleeps(&mut self, entry: Entry, (today, grove): (u32, i32)) {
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
        self.asleep.retain(|a| !felt.fills(&a.entry));
        self.asleep
            .iter()
            .map(|a| (a.entry, a.strength(today)))
            .max_by_key(|(e, strength)| {
                (
                    i128::from(e.expects) * i128::from(*strength),
                    std::cmp::Reverse((e.key().at.x, e.key().at.y)),
                )
            })
    }

    /// `key`'s reason is gone (it did not pay its recall even fresh, or
    /// its proposer answered nothing): erased.
    pub(super) fn erase(&mut self, key: Key) {
        self.asleep.retain(|a| a.entry.key() != key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Pos;

    const THIRSTY_HUNGRY: Felt = Felt {
        thirst: true,
        hunger: true,
        project: false,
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
            (entry(Kind::EatCarried, 0).key(), false),
            [Some(drink), Some(gather)],
            (3, 64),
        );
        // Its meal done, its thirst still felt: the drink goes, the
        // gathering waits its turn.
        assert!(course.has_next(THIRSTY_HUNGRY));
        assert_eq!(course.clone().take_next(THIRSTY_HUNGRY), Some(drink));
        // Its thirst gone meanwhile (it rained in its hollow): the drink is
        // let go as seen, and the gathering, whose state nothing here
        // reads, is not passed for filled: it goes.
        let quenched = Felt {
            thirst: false,
            ..THIRSTY_HUNGRY
        };
        assert_eq!(course.take_next(quenched), Some(gather));
        assert_eq!(course.take_next(quenched), None, "its list ended");
    }

    #[test]
    fn what_it_holds_going_on_keeps_its_list_and_a_new_course_puts_the_old_to_sleep() {
        let mut course = Course::default();
        let (eat, drink, gather) = (
            entry(Kind::EatCarried, 0),
            entry(Kind::Drink, 1),
            entry(Kind::Store, 2),
        );
        course.weighed((drink.key(), false), [Some(gather), None], (3, 64));
        // Weighed again on its way to the water, « what I hold goes on »:
        // the gathering is still after it.
        course.weighed((drink.key(), true), [None, None], (3, 64));
        assert!(course.has_next(THIRSTY_HUNGRY));
        // A meal takes its place: the gathering, not done, sleeps.
        course.weighed((eat.key(), false), [None, None], (3, 64));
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
}
