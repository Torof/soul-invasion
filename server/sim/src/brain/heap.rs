//! The heap measured, in shadow (25 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-possession-et-valeur-2026-12-25.md`,
//! its lot 1; the project lead to its order, the heap first: « Ok, tout
//! ça c'est très bien », then « Très bien, continue. »).
//!
//! Two pieces written and **read by no choice**, and what the vivarium
//! asks of the minds to measure the heaps. The world with them is the
//! world without them.
//!
//! **« What I left, I find again »** (the model's law V5). A thing a mind
//! laid and remembers (`super::handwork::Laid`) is expected where it
//! lies, as it last saw it. Gone beyond its hands' sight and back in it,
//! it is found again: what it remembered there is the expected, what is
//! missing the gap, a share of the expected, kept in the one mechanism of
//! every expectation (`super::expect`, its holder `Holder::Left`:
//! the form of a walk's overrun, the last
//! `super::clock::RETURNS_KEPT`). Found whole, the gap is none; found
//! less, the share missing; gone, the whole. The law names no kind and no
//! act: the memory holds grams for a heap of food and the thing alone for
//! any other, and what its own hand ate or took of it is not missing. How a hope is
//! read from these gaps is the next lot's, with its reader.
//!
//! Simplifications, named: what a hollow it laid holds is not compared
//! (the hollow is found or not); a thing it is taking up itself as its
//! hands look is no finding; a thing forgotten out of its sight
//! (`hands.laid_days`) was never found again and leaves no gap.
//!
//! **What the weighing would have counted with the true load.** Every
//! walk of a list is priced at load zero (`shadow::Laws::exertion`, a
//! falsity the model's lot 3 removes). When its body carries something,
//! the weighing reads its lists once more by the same laws with its
//! body's load (`load_permille`, as its body's walk reads it), and
//! keeps its winner as counted and as loaded, and whether another list
//! would have won (`Loaded`). Its load is its load now for the whole
//! list (what it would lay or take on the way is the lot 3's).

use super::expect::{Holder, Holds};
use super::{Brains, expect};
use crate::content::Content;
use crate::{Body, BodyId, Event, ItemId, Pos};

/// What a mind found again of what it left, since its birth: the
/// findings whole, less, and gone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Found {
    /// Found as it remembered it, or more.
    pub whole: u32,
    /// Found less.
    pub less: u32,
    /// Gone.
    pub gone: u32,
}

/// A mind's expectation of what it left, as the measure reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftMeasure {
    /// Its last lived gaps, each the share missing of what it remembered
    /// there, in thousandths (the newest last).
    pub gaps: Vec<u64>,
    /// Its findings since its birth.
    pub found: Found,
}

/// It finds again a thing it left at `at`: `found` of the `expected` it
/// remembered there (grams of a heap; one for a thing alone). The gap
/// joins its lived ones, as a leg lived joins its holder's.
pub(super) fn found(
    (beliefs, tally): (&mut expect::Beliefs, &mut Found),
    at: Pos,
    (expected, found): (u64, u64),
) {
    if expected == 0 {
        return;
    }
    let missing = expected.saturating_sub(found);
    beliefs
        .of_mut(Holder::Left)
        .lived(((0, 0), (at.x, at.y)), expected + missing, expected);
    if missing == 0 {
        tally.whole += 1;
    } else if missing == expected {
        tally.gone += 1;
    } else {
        tally.less += 1;
    }
}

/// The load of `body` as its walk reads it: what it carries, per mille
/// of the content's full load.
pub(super) fn load_permille(rules: &Content, body: &Body) -> u32 {
    let capacity = u64::from(rules.movement.carry_capacity_g.max(1));
    u32::try_from((u64::from(body.load_g()) * 1000 / capacity).min(1000)).unwrap_or(1000)
}

/// A winning list as its weighing counted it and as its body's load
/// would price it, in millionths of a day of need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Loaded {
    pub(super) counted: i64,
    pub(super) under_load: i64,
    /// Another list wins under the load.
    pub(super) flips: bool,
}

/// What the weighings would have counted with the true load, summed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadWeighed {
    /// The weighings that chose a list.
    pub lists: u64,
    /// Of them, made by a body carrying something.
    pub carrying: u64,
    /// Their winners as counted, summed, in millionths of a day of need.
    pub counted: i64,
    /// The same winners with their walks under the body's load.
    pub loaded: i64,
    /// Those whose winner another list beats under the load.
    pub flips: u64,
}

impl LoadWeighed {
    /// A weighing made, with what its load would have changed.
    pub(super) fn note(&mut self, loaded: Option<Loaded>) {
        self.lists += 1;
        if let Some(l) = loaded {
            self.carrying += 1;
            self.counted = self.counted.saturating_add(l.counted);
            self.loaded = self.loaded.saturating_add(l.under_load);
            self.flips += u64::from(l.flips);
        }
    }

    /// `other` summed into it.
    pub(super) fn add(&mut self, other: Self) {
        self.lists += other.lists;
        self.carrying += other.carrying;
        self.counted = self.counted.saturating_add(other.counted);
        self.loaded = self.loaded.saturating_add(other.loaded);
        self.flips += other.flips;
    }
}

impl Brains {
    /// What each ate or took up itself of a thing it laid (in shadow:
    /// what its own hand took is not missing from what it finds again).
    pub(super) fn took_own(&mut self, events: &[Event]) {
        for event in events {
            let (body, item, grams) = match event {
                Event::ItemChanged {
                    item,
                    lost_g,
                    by: Some(by),
                    ..
                } => (by, item, *lost_g),
                // The whole of it: nothing of it is missing.
                Event::ItemRemoved {
                    item, by: Some(by), ..
                } => (by, item, u32::MAX),
                _ => continue,
            };
            if let Some(mind) = self.minds.get_mut(body) {
                mind.handwork.took_own(*item, grams);
            }
        }
    }

    /// `id`'s expectation of what it left (a measure for the vivarium).
    #[must_use]
    pub fn left_measure(&self, id: BodyId) -> Option<LeftMeasure> {
        self.minds.get(&id).map(|m| LeftMeasure {
            gaps: m.expect.of(Holder::Left).gaps().to_vec(),
            found: m.left_found,
        })
    }

    /// What the weighings would have counted with the true load, since
    /// the run began (a measure for the vivarium): the journées closed,
    /// and each living mind's since.
    #[must_use]
    pub fn load_weighed(&self) -> LoadWeighed {
        let mut sum = self.load_weighed;
        for mind in self.minds.values() {
            sum.add(mind.load_weighed);
        }
        sum
    }

    /// Whether `seer` remembers having seen another lay `item` (the
    /// provisional rule's own memory, `super::whose`; a measure).
    #[must_use]
    pub fn saw_laid(&self, seer: BodyId, item: ItemId) -> bool {
        self.minds
            .get(&seer)
            .is_some_and(|m| m.whose.another_s(item))
    }

    /// Whether `layer` remembers `item` as a heap of food it laid where
    /// it sleeps (a measure).
    #[must_use]
    pub fn laid_heap(&self, layer: BodyId, item: ItemId) -> bool {
        self.minds.get(&layer).is_some_and(|m| {
            m.handwork
                .laid
                .iter()
                .any(|l| l.item == item && l.food.is_some())
        })
    }

    /// Whether `mouth` is one of those `hand` feeds: its hand gave to it
    /// lately (`super::dependence`, as `super::eaten::asks` reads
    /// those its hand feeds; a measure).
    #[must_use]
    pub fn feeds(&self, hand: BodyId, mouth: BodyId) -> bool {
        self.minds
            .get(&hand)
            .is_some_and(|m| m.dependence.given_to(mouth) > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edge the runs cannot show: found whole, less and gone write
    /// their gaps, the share missing of what it remembered, in the one
    /// mechanism's form; nothing expected, nothing written.
    #[test]
    fn what_it_left_found_whole_less_or_gone_writes_the_share_missing() {
        let mut beliefs = expect::Beliefs::default();
        let mut tally = Found::default();
        let at = Pos::new(4, 9);
        found((&mut beliefs, &mut tally), at, (500, 500));
        found((&mut beliefs, &mut tally), at, (500, 800));
        found((&mut beliefs, &mut tally), at, (500, 125));
        found((&mut beliefs, &mut tally), at, (1, 0));
        found((&mut beliefs, &mut tally), at, (0, 0));
        assert_eq!(beliefs.of(Holder::Left).gaps(), [0, 0, 750, 1000]);
        assert_eq!(
            tally,
            Found {
                whole: 2,
                less: 1,
                gone: 1
            }
        );
        // The other holders lived nothing of it.
        for by in Holder::ALL {
            assert!(by == Holder::Left || beliefs.of(by).gaps().is_empty());
        }
    }

    /// The guard of the shadow: no weighing, rank or proposer reads what
    /// it left. Only the one mechanism and this module name its holder,
    /// its tally is written by the hands' look and read here, and the
    /// load's measure reaches nothing but its counters.
    #[test]
    fn no_choice_reads_what_it_left_nor_the_load_measured() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![dir.join("brain.rs")];
        files.extend(
            std::fs::read_dir(dir.join("brain"))
                .expect("the brain's sources")
                .map(|e| e.expect("a file").path()),
        );
        assert!(files.len() > 60, "{}", files.len());
        let count = |text: &str, word: &str| text.matches(word).count();
        for path in files {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let text = std::fs::read_to_string(&path).expect("a source");
            // The holder is named by the mechanism and by this module.
            let holder = ["Holder", "Left"].join("::");
            if !matches!(name.as_str(), "expect.rs" | "heap.rs") {
                assert_eq!(count(&text, &holder), 0, "{name} names the holder");
            }
            // Its tally: declared and born in the mind, written by the
            // hands' look, read by this module's measure.
            let tally = ["left", "found"].join("_");
            let allowed = match name.as_str() {
                "brain.rs" => 2,
                "handwork.rs" => 1,
                _ => 0,
            };
            if name != "heap.rs" {
                assert_eq!(count(&text, &tally), allowed, "{name} reads its tally");
            }
            // The gaps of what it left leave by this module's measure.
            let measure = ["left", "measure"].join("_");
            if name != "heap.rs" {
                assert_eq!(count(&text, &measure), 0, "{name} reads the measure");
            }
            // The load measured: counted in the mind and the brains,
            // noted by the thought, never read back.
            let load = ["load", "weighed"].join("_");
            let allowed = match name.as_str() {
                "brain.rs" => 6,
                "rank.rs" => 1,
                "heap.rs" => usize::MAX,
                _ => 0,
            };
            if allowed != usize::MAX {
                assert_eq!(count(&text, &load), allowed, "{name} reads the load");
            }
        }
    }
}
