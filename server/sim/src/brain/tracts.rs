//! The memory of tracts (D77, lot 2 of the perception, 25 December 2026;
//! the project lead: « il ne voit quasiment pas de la carte… ils ne savent
//! pas retenir ce qu'il y a », « Il se dit, ah bah là, ça a l'air assez
//! vide… Il avance et là il voit un coin riche », « Le fait qu'un endroit
//! soit riche devra toujours être dit et enregistré par un cerveau »).
//!
//! Beside the places of its notebook (D53: squares of
//! `thought.place_tiles`, a few dozen kept, their state exact), a mind
//! keeps the **tracts** of its land: one for each square of
//! [`SQUARES`] × [`SQUARES`] places (128 tiles at today's 16) its eye read
//! a place of. Measured on main (seed 733, 96 journées): the eye read
//! 2,500 to 3,900 places a person before winter and the notebook kept 48.
//!
//! **What a tract holds** is what a person says of a corner of land:
//! whether it walked there or only saw it from outside, when it last
//! looked, which of its places it looked at (« I saw a bit of it »), and
//! for each kind it saw there: how many, as its eye read them place by
//! place (each place counted once), in which places (the size of the
//! thing), and whether they held food at its last sight of them. Never a
//! worth, a richness or a grade: the head derives those when it weighs.
//! Never the world's own count: a tract is filled at the three lines
//! where the eye already writes a place, with what it just read, and by
//! nothing else.
//!
//! **Found bare**: standing in the tract, reading again a place where it
//! knew a kind and seeing none of it holding food, the kind is bare there
//! since that look; seen holding at a later look, it holds again. Within
//! one look, a place holding beats a place bare.
//!
//! **Nothing is forgotten here.** How sure what a tract says still is
//! falls with the journées since it was last seen, by the law of time of
//! every memory lived (`trust.apart_days`: the power-like fade of Wixted
//! and Ebbesen 1991), computed when it is read ([`sure_permille`]), never
//! stored. What sets a tract walked apart from one glimpsed is in what
//! was read: its places looked at, its kinds' places. No bound: the
//! measure tells the bytes each mind holds.
//!
//! **A place against its tract**: each carries the moment of its sight
//! (the place's `looked_day`, the tract's and its kinds' tick); the later
//! sight wins. One look writes both at the same line, so they part only
//! once the notebook forgets the place.
//!
//! **Read by no choice in this lot**: no weighing, no search, no move
//! reads a tract; the world is the same with them as without. The test
//! of this file reads the brain's sources and fails at any line naming
//! this memory but its writes. A known leak, kept as it is and named: the
//! far look's woods ([`super::look::look`]) bring their exact count of
//! crowns from afar, into the notebook as into the tract.
//!
//! Not saved: as the whole mind, a loaded world starts with none.

use std::collections::BTreeMap;

use super::{Brains, PlaceKey};
use crate::content::Content;
use crate::{BodyId, World};

/// The places on a side of a tract (« réglé »: with places of 16 tiles, a
/// tract of 128, the world's middle size of sight).
pub const SQUARES: i32 = 8;

/// Where a tract is: its square's coordinates, a place's divided by
/// [`SQUARES`].
pub type TractKey = (i32, i32);

/// The tract the place `key` lies in, and the place's bit in it.
fn tract_of(key: PlaceKey) -> (TractKey, u64) {
    let bit = key.0.rem_euclid(SQUARES) + SQUARES * key.1.rem_euclid(SQUARES);
    (
        (key.0.div_euclid(SQUARES), key.1.div_euclid(SQUARES)),
        1 << bit,
    )
}

/// What a mind keeps of one kind in a tract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Grown {
    /// Its kind's number.
    kind: u16,
    /// Whether it held food at the last sight of it (`seen` above 0).
    held: bool,
    /// How many of it its eye read, place by place, each place once.
    count: u32,
    /// The places of the tract it saw it in.
    squares: u64,
    /// The tick of its last sight of what it held; 0: never told.
    seen: u64,
}

/// A tract of land as a mind keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Tract {
    /// It stood in it, looking; else it saw it only from outside.
    walked: bool,
    /// The tick of its last look at it.
    seen: u64,
    /// The places of the tract it looked at.
    read: u64,
    /// What it saw there, the kinds rising.
    kinds: Vec<Grown>,
}

/// The tracts a mind keeps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Tracts {
    held: BTreeMap<TractKey, Tract>,
}

impl Tracts {
    /// Its eye read the place `key` at tick `now`, standing in the place
    /// `from`: of each kind, how many it saw there (0: not counted at
    /// this look) and whether any held food (`None`: not seen, from
    /// afar).
    pub(super) fn saw(
        &mut self,
        (key, from): (PlaceKey, PlaceKey),
        now: u64,
        kinds: impl Iterator<Item = (u16, u16, Option<bool>)>,
    ) {
        let (at, bit) = tract_of(key);
        let standing = tract_of(from).0 == at;
        let tract = self.held.entry(at).or_default();
        tract.walked |= standing;
        tract.seen = now;
        tract.read |= bit;
        for (kind, plants, holds) in kinds {
            let i = match tract.kinds.binary_search_by_key(&kind, |k| k.kind) {
                Ok(i) => i,
                Err(i) => {
                    tract.kinds.insert(
                        i,
                        Grown {
                            kind,
                            held: false,
                            count: 0,
                            squares: 0,
                            seen: 0,
                        },
                    );
                    i
                }
            };
            let known = &mut tract.kinds[i];
            let knew = known.squares & bit != 0;
            if plants > 0 && !knew {
                known.squares |= bit;
                known.count = known.count.saturating_add(u32::from(plants));
            }
            match holds {
                Some(true) => (known.held, known.seen) = (true, now),
                // Bare: where it knew the kind, standing there; within
                // one look a place holding beats a place bare.
                Some(false) if standing && knew && !(known.held && known.seen == now) => {
                    (known.held, known.seen) = (false, now);
                }
                _ => {}
            }
        }
    }

    /// Every place where it saw a kind whose tract held food at its last
    /// sight of it, with the kind (the move's trace, 25 December 2026: a
    /// count in shadow of what the tracts would make known around a
    /// place; read by no choice).
    pub(super) fn holding(&self) -> Vec<(PlaceKey, u16)> {
        let mut out = Vec::new();
        for (&(tx, ty), tract) in &self.held {
            for grown in tract.kinds.iter().filter(|g| g.held) {
                for bit in (0..SQUARES * SQUARES).filter(|b| grown.squares & (1 << b) != 0) {
                    out.push((
                        (tx * SQUARES + bit % SQUARES, ty * SQUARES + bit / SQUARES),
                        grown.kind,
                    ));
                }
            }
        }
        out
    }

    /// The bytes it holds, the tree's nodes left out.
    fn bytes(&self) -> u64 {
        let size = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        self.held
            .values()
            .map(|t| {
                size(size_of::<TractKey>() + size_of::<Tract>())
                    + size(t.kinds.capacity() * size_of::<Grown>())
            })
            .sum()
    }
}

/// How sure what was last seen `apart` journées ago still is, in per
/// mille: `half / (half + apart)`, the law of time of what was lived
/// (`trust.apart_days`, Wixted and Ebbesen 1991). 1000 with no law
/// (`half` 0).
#[must_use]
pub fn sure_permille(apart: u64, half: u64) -> u64 {
    if half == 0 {
        return 1000;
    }
    half * 1000 / (half + apart)
}

/// A tract as read for the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TractHeld {
    /// Which tract.
    pub key: TractKey,
    /// Walked, or only glimpsed.
    pub walked: bool,
    /// The journée of its last sight, from 0.
    pub seen_day: u64,
    /// How many of its places were looked at.
    pub read: u32,
    /// The kinds seen there, and those of them last found bare.
    pub kinds: (u32, u32),
    /// The trees and plants read there.
    pub plants: u64,
    /// How sure it still is, in per mille (the law of time, at the read).
    pub sure: u64,
}

/// Each living mind's tracts as read for the measures: the mind, the
/// bytes they take, each tract.
pub type TractsHeld = Vec<(BodyId, u64, Vec<TractHeld>)>;

impl Brains {
    /// Each living mind's tracts (D77). A reading for the vivarium's
    /// measures, never the source of a decision.
    #[must_use]
    pub fn tracts_held(&self, world: &World, rules: &Content) -> TractsHeld {
        let per_day = world.calendar().ticks_per_day().max(1);
        let today = world.tick().0 / per_day;
        let half = u64::from(rules.needs.trust.apart_days);
        self.minds
            .iter()
            .filter(|(id, _)| world.body(**id).is_some())
            .map(|(&id, mind)| {
                let memory = &mind.tracts;
                let held = memory
                    .held
                    .iter()
                    .map(|(&key, t)| {
                        let seen_day = t.seen / per_day;
                        let size = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
                        TractHeld {
                            key,
                            walked: t.walked,
                            seen_day,
                            read: t.read.count_ones(),
                            kinds: (
                                size(t.kinds.len()),
                                size(t.kinds.iter().filter(|k| k.seen > 0 && !k.held).count()),
                            ),
                            plants: t.kinds.iter().map(|k| u64::from(k.count)).sum(),
                            sure: sure_permille(today.saturating_sub(seen_day), half),
                        }
                    })
                    .collect();
                (id, memory.bytes(), held)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files of the brain but this one: `brain.rs` and everything
    /// under `brain/`.
    fn other_sources() -> Vec<(String, String)> {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src.join("brain.rs")];
        for entry in std::fs::read_dir(src.join("brain")).expect("the brain's folder") {
            let path = entry.expect("an entry").path();
            if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tracts.rs") {
                files.push(path);
            }
        }
        files.sort();
        files
            .into_iter()
            .map(|path| {
                let text = std::fs::read_to_string(&path).expect("a source file");
                (path.display().to_string(), text)
            })
            .collect()
    }

    #[test]
    fn no_line_of_the_brain_names_the_tracts_but_their_three_writes() {
        // D77's guard: in this lot no weighing, no search, no move reads
        // a tract. Outside this file the brain names this memory at its
        // module, its field in the mind, what the measures read of it,
        // and the three lines where the eye writes a place. The lot that
        // lets a weighing read it changes this test, in the open.
        let allowed = [
            "mod tracts;",
            "pub use tracts::{SQUARES as TRACT_SQUARES, TractHeld, TractKey, TractsHeld};",
            "tracts: tracts::Tracts,",
            "tracts: tracts::Tracts::default(),",
            // The move's trace (25 December 2026): a count in shadow of
            // what the tracts would make known, read by no choice.
            "let beside = mind.tracts.holding();",
        ];
        let sources = other_sources();
        assert!(sources.len() > 10, "the brain's files are read");
        let mut writes = 0;
        for (file, source) in sources {
            let code = source.split("\n#[cfg(test)]\nmod tests").next().unwrap();
            for (n, line) in code.lines().enumerate() {
                let line = line.trim();
                if line.starts_with("//") || !line.to_lowercase().contains("tracts") {
                    continue;
                }
                if line.starts_with("mind.tracts.saw(") {
                    writes += 1;
                    continue;
                }
                assert!(
                    allowed.contains(&line),
                    "{file}:{}: the brain reads the tracts: {line}",
                    n + 1
                );
            }
        }
        assert_eq!(writes, 3, "the three lines where the eye writes a place");
    }

    #[test]
    fn a_tract_is_born_at_the_first_place_read_and_counts_each_place_once() {
        let mut tracts = Tracts::default();
        // Standing outside (place (20, 3) is of another tract), it reads
        // the place (9, 3), empty: the tract (1, 0) is born glimpsed.
        tracts.saw(((9, 3), (20, 3)), 100, std::iter::empty());
        let tract = &tracts.held[&(1, 0)];
        assert!(!tract.walked && tract.kinds.is_empty());
        assert_eq!((tract.seen, tract.read.count_ones()), (100, 1));
        // Standing in it: 12 of kind 7 holding in one place, 5 in another;
        // the first read again adds nothing.
        tracts.saw(((9, 3), (10, 3)), 200, [(7, 12, Some(true))].into_iter());
        tracts.saw(((10, 3), (10, 3)), 200, [(7, 5, Some(true))].into_iter());
        tracts.saw(((9, 3), (10, 3)), 300, [(7, 12, Some(true))].into_iter());
        let tract = &tracts.held[&(1, 0)];
        assert!(tract.walked);
        assert_eq!(tract.read.count_ones(), 2);
        assert_eq!(tract.kinds[0].count, 17);
        assert_eq!(tract.kinds[0].squares.count_ones(), 2);
        assert_eq!((tract.kinds[0].held, tract.kinds[0].seen), (true, 300));
        // Glimpsed again from outside: it stays walked.
        tracts.saw(((9, 3), (20, 3)), 400, std::iter::empty());
        assert!(tracts.held[&(1, 0)].walked);
        assert_eq!(tracts.held.len(), 1);
    }

    #[test]
    fn a_kind_is_found_bare_standing_where_it_was_known_and_the_later_sight_wins() {
        let mut tracts = Tracts::default();
        let (a, b) = ((9, 3), (10, 3));
        tracts.saw((a, a), 100, [(7, 12, Some(true))].into_iter());
        tracts.saw((b, a), 100, [(7, 5, Some(true))].into_iter());
        let kind = |t: &Tracts| (t.held[&(1, 0)].kinds[0].held, t.held[&(1, 0)].kinds[0].seen);
        // From outside, seen with nothing on it: not « went there ».
        tracts.saw((a, (20, 3)), 150, [(7, 12, Some(false))].into_iter());
        assert_eq!(kind(&tracts), (true, 100));
        // One look, standing there: a bare, b holding. It holds, in
        // either order.
        tracts.saw((a, a), 200, [(7, 12, Some(false))].into_iter());
        tracts.saw((b, a), 200, [(7, 5, Some(true))].into_iter());
        assert_eq!(kind(&tracts), (true, 200));
        tracts.saw((b, a), 250, [(7, 5, Some(true))].into_iter());
        tracts.saw((a, a), 250, [(7, 12, Some(false))].into_iter());
        assert_eq!(kind(&tracts), (true, 250));
        // A later look, both bare: bare since then, its count kept.
        tracts.saw((a, a), 300, [(7, 0, Some(false))].into_iter());
        assert_eq!(kind(&tracts), (false, 300));
        assert_eq!(tracts.held[&(1, 0)].kinds[0].count, 17);
        // A place of it never seen before, bare: nothing known there.
        tracts.saw(((11, 3), a), 350, [(7, 4, Some(false))].into_iter());
        assert_eq!(kind(&tracts), (false, 300));
        // Seen holding later: it holds again.
        tracts.saw((b, (20, 3)), 400, [(7, 5, Some(true))].into_iter());
        assert_eq!(kind(&tracts), (true, 400));
    }

    #[test]
    fn what_a_tract_says_is_half_as_sure_a_half_life_apart() {
        assert_eq!(sure_permille(0, 64), 1000);
        assert_eq!(sure_permille(64, 64), 500);
        assert_eq!(sure_permille(192, 64), 250);
        assert_eq!(sure_permille(1000, 0), 1000);
    }
}
