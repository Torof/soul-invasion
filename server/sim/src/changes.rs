//! What men changed in a chunk (lightness plan D2, 11 November 2026;
//! D28): everything else in it is placed again from the map and the seed,
//! the same every time, and never stored. A chunk no man touched has no
//! changes at all, so what is kept grows with what men do, never with the
//! land.
//!
//! Each chunk's changes carry its **version**: how many times men changed
//! it. The world's checkpoint writes only the chunks whose version moved
//! since the last one, and a client will compare it (D4) to know whether
//! the chunk it holds is still the one the server has.
//!
//! Today the natural items taken off the ground, the crops picked, the
//! bark lifted off the trunks, the notches cut in them and the trees
//! felled (D57, amended 27 and 28 November 2026) are the changes the
//! simulation makes. The shape is ready for planted trees and
//! constructions: they are stored and read back, but nothing in the
//! simulation makes them yet.

use std::collections::{BTreeMap, BTreeSet};

use crate::crops::{PlantKey, Source};
use crate::ground::Version;
use crate::map::{CHUNK_SIZE, MM_PER_TILE, Pos};
use crate::trees::TreeKey;

/// The changes of one chunk. See the module's doc.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkChanges {
    /// How many times men changed the chunk.
    pub version: Version,
    /// The natural items taken off its ground, by their slot in the chunk
    /// ([`crate::items::slot_of`]), each with the journée it was taken:
    /// they do not come back, but by their rule's law (the dead wood,
    /// block 2, lot B1: [`crate::items::comes_back`]), and are then
    /// forgotten here.
    pub taken: BTreeMap<u16, u64>,
    /// The trees of the seed felled, by their placement cell: their
    /// stumps stand where they stood. A felled forest never grows back by
    /// itself.
    pub felled: BTreeSet<TreeKey>,
    /// The trees of the seed men lifted bark from or cut into, by their
    /// placement cell (D57, amended 27 and 28 November 2026): the marks
    /// as they were the journée they were last made, healing since. A
    /// tree whose notch has cut its trunk through falls, and is `felled`;
    /// a tree whose marks have healed is forgotten here
    /// ([`ChunkChanges::forget_healed`]): a tree among the others.
    pub scars: BTreeMap<TreeKey, Scar>,
    /// The trees men planted, by the placement cell they were planted on.
    pub planted: BTreeMap<TreeKey, Planted>,
    /// What men built in the chunk.
    pub built: Vec<Construction>,
    /// What men picked of the crops of its trees and plants (D45): by
    /// what bore it, the crop and the crop's year, the grams taken. A crop
    /// of another year is whole again: what was picked last autumn does
    /// not lessen this one. Held narrow and let go once its crop is off
    /// the plants ([`Picks`]).
    pub picked: Picks,
}

impl ChunkChanges {
    /// A key that moves whenever a natural item is taken or comes back:
    /// the marks' count and their slots and journées summed, each mark
    /// read as one number (what the fire's draw of the ground's own
    /// things is kept by, [`crate::burning`]).
    #[must_use]
    pub fn taken_key(&self) -> u64 {
        self.taken
            .iter()
            .fold(self.taken.len() as u64, |key, (&slot, &day)| {
                key.wrapping_add(u64::from(slot) | day << 16)
            })
    }

    /// Forgets the trees whose marks are healed by the journée `today`
    /// (D57, amended 28 November 2026): no more than this chunk's own
    /// marks are looked at. Whether any was forgotten.
    pub fn forget_healed(&mut self, today: u64) -> bool {
        let before = self.scars.len();
        self.scars.retain(|_, scar| scar.whole_day > today);
        self.scars.len() != before
    }
}

/// The marks men left on a standing tree's trunk (D57, amended 28
/// November 2026), as they were on the journée of the last one. They
/// heal with the journées gone since, worked out when the tree is looked
/// at or cut again ([`crate::World::trunk_now`]), never by a pass over
/// the trees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scar {
    /// The square millimetres of the trunk's section cut through, by
    /// whoever cut.
    pub notch_mm2: u32,
    /// The pieces of bark lifted off the trunk where the hands reach.
    pub barked: u32,
    /// The journée of the last mark.
    pub day: u64,
    /// The journée by which the notch is closed and the bark back, left
    /// alone: worked out when the mark was made, so that a healed tree
    /// is forgotten without its trunk being measured again.
    pub whole_day: u64,
}

/// A tree men planted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planted {
    /// Its kind: the content's id of the species (`oak`), so a change in
    /// the order of the content's kinds changes nothing.
    pub species: String,
    /// How far it has grown.
    pub stage: Stage,
    /// The game day it was planted.
    pub day: u64,
}

/// How far a planted tree has grown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Just out of the ground.
    Seedling,
    /// A young tree.
    Young,
    /// Half grown.
    Medium,
    /// Grown.
    Adult,
}

impl Stage {
    /// Every stage, from the first.
    pub const ALL: [Self; 4] = [Self::Seedling, Self::Young, Self::Medium, Self::Adult];
}

/// Something men built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Construction {
    /// Its kind: a content id.
    pub kind: String,
    /// The tile it stands on, in the chunk.
    pub at: Pos,
    /// The game day it was built.
    pub day: u64,
}

/// What men picked in one chunk (D45), held narrow (the world by level of
/// detail, lot 2, 9 December 2026): by crop and year, each tree or plant
/// as a number and its grams, 8 bytes a pick where a map's entry took
/// some 96 (its key held the material's text). A crop is named by its
/// pick number ([`crate::crops::pick_number`]): the first crop of the
/// content giving its material, which is the crop's own place in the
/// content when no two kinds bear the same material, as today.
///
/// A tree or plant has one pick a crop at most, of one year, as when a
/// map keyed by them held the picks: a pick of another year replaces it.
/// A crop's picks are read only in the year whose crop is on the plants
/// now, so the world lets a year's picks go as soon as its crop is off
/// them ([`Picks::retain`]), at the next journée's start: before, they were
/// kept a cycle more. Nothing read changes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picks {
    /// By pick number, then year.
    groups: Vec<PickGroup>,
}

/// The picks of one crop in one year, in a chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PickGroup {
    /// The crop's pick number.
    crop: u32,
    /// The year whose crop it was.
    year: u64,
    /// Each tree or plant picked ([`pack`]) and the grams taken from it,
    /// by the first; room for them alone.
    picks: Vec<(u32, u32)>,
}

/// The bit telling a plant's number from a tree's ([`pack`]).
const PLANT: u32 = 1 << 31;

// A plant's place in its chunk, in millimetres, takes 15 bits an axis.
const _: () = assert!(CHUNK_SIZE as u64 * MM_PER_TILE as u64 <= 1 << 15);

/// A tree or plant as a number, in [`Source`]'s order: a tree, its key's
/// bits; a plant, [`PLANT`] and its place in the chunk, east then south,
/// 15 bits each. `None` for a plant standing outside any chunk, which
/// nobody can pick ([`PlantKey::of`]).
fn pack(source: Source) -> Option<u32> {
    match source {
        Source::Tree(key) => Some(u32::from(key.bits())),
        Source::Plant(PlantKey { x_mm, y_mm }) => (x_mm < 1 << 15 && y_mm < 1 << 15)
            .then(|| PLANT | u32::from(x_mm) << 15 | u32::from(y_mm)),
    }
}

/// The tree or plant [`pack`] numbered `at`.
fn unpack(at: u32) -> Source {
    if at & PLANT == 0 {
        Source::Tree(
            crate::trees::TreeKey::from_bits(u16::try_from(at).expect("a tree's bits"))
                .expect("a tree's bits"),
        )
    } else {
        Source::Plant(PlantKey {
            x_mm: u16::try_from(at >> 15 & 0x7fff).expect("15 bits"),
            y_mm: u16::try_from(at & 0x7fff).expect("15 bits"),
        })
    }
}

impl Picks {
    /// Whether nothing is picked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// The trees and plants picked, a crop and a year each.
    #[must_use]
    pub fn len(&self) -> usize {
        self.groups.iter().map(|g| g.picks.len()).sum()
    }

    /// The grams picked of the crop numbered `crop` ([`crate::crops::pick_number`])
    /// in its year `year` off `source`; 0 when none.
    #[must_use]
    pub fn taken(&self, source: Source, crop: u32, year: u64) -> u32 {
        let (Some(at), Ok(g)) = (pack(source), self.find(crop, year)) else {
            return 0;
        };
        let picks = &self.groups[g].picks;
        picks
            .binary_search_by_key(&at, |&(a, _)| a)
            .map_or(0, |i| picks[i].1)
    }

    /// Counts `grams` more picked of the crop numbered `crop` in its year
    /// `year` off `source`.
    pub fn add(&mut self, source: Source, crop: u32, year: u64, grams: u32) {
        self.with(source, crop, year, |taken| *taken += grams);
    }

    /// Sets what was picked of the crop numbered `crop` in its year
    /// `year` off `source` to `grams`, as read back from storage.
    pub fn set(&mut self, source: Source, crop: u32, year: u64, grams: u32) {
        self.with(source, crop, year, |taken| *taken = grams);
    }

    /// Changes, as `change` does, the grams picked of the crop numbered
    /// `crop` in `year` off `source`, from 0 if none was.
    fn with(&mut self, source: Source, crop: u32, year: u64, change: impl FnOnce(&mut u32)) {
        let Some(at) = pack(source) else {
            debug_assert!(false, "a plant picked stands in its chunk");
            return;
        };
        // One pick a tree or plant and crop, as when a map keyed by them
        // held the picks: a pick of another year of the crop is replaced,
        // read as none from now on.
        let before = self.groups.len();
        self.groups.retain_mut(|g| {
            if g.crop == crop
                && g.year != year
                && let Ok(i) = g.picks.binary_search_by_key(&at, |&(a, _)| a)
            {
                g.picks.remove(i);
                g.picks.shrink_to_fit();
            }
            !g.picks.is_empty()
        });
        if self.groups.len() != before {
            self.groups.shrink_to_fit();
        }
        let g = self.find(crop, year).unwrap_or_else(|g| {
            // Room for it alone, as for a pick.
            self.groups.reserve_exact(1);
            self.groups.insert(
                g,
                PickGroup {
                    crop,
                    year,
                    picks: Vec::new(),
                },
            );
            g
        });
        let picks = &mut self.groups[g].picks;
        let i = picks
            .binary_search_by_key(&at, |&(a, _)| a)
            .unwrap_or_else(|i| {
                // Room for it alone: a chunk's picks are kept narrow.
                picks.reserve_exact(1);
                picks.insert(i, (at, 0));
                i
            });
        change(&mut picks[i].1);
    }

    /// Where the picks of the crop numbered `crop` in `year` are among
    /// the groups, or where they would go.
    fn find(&self, crop: u32, year: u64) -> Result<usize, usize> {
        self.groups
            .binary_search_by_key(&(crop, year), |g| (g.crop, g.year))
    }

    /// Keeps only the picks of the crops and years `keep` says yes to,
    /// with the crop's pick number and its year: whether any was let go.
    pub fn retain(&mut self, mut keep: impl FnMut(u32, u64) -> bool) -> bool {
        let before = self.groups.len();
        self.groups.retain(|g| keep(g.crop, g.year));
        // A chunk whose crops are all gone holds no room for them.
        self.groups.shrink_to_fit();
        self.groups.len() != before
    }

    /// Whether `keep` says no to the picks of some crop and year: what
    /// [`Picks::retain`] would let go.
    pub fn any_gone(&self, mut keep: impl FnMut(u32, u64) -> bool) -> bool {
        self.groups.iter().any(|g| !keep(g.crop, g.year))
    }

    /// Every pick: what bore it, the crop's pick number, the year and the
    /// grams, by crop and year, then by what bore it. A tree or plant has
    /// one pick a crop at most ([`Picks::add`]).
    pub fn iter(&self) -> impl Iterator<Item = (Source, u32, u64, u32)> + '_ {
        self.groups.iter().flat_map(|g| {
            g.picks
                .iter()
                .map(move |&(at, grams)| (unpack(at), g.crop, g.year, grams))
        })
    }

    /// The bytes the picks take: the groups' room and each group's
    /// (counted by `--count-well`).
    #[must_use]
    pub fn heap_bytes(&self) -> u64 {
        let groups = self.groups.capacity() * std::mem::size_of::<PickGroup>();
        let picks: usize = self
            .groups
            .iter()
            .map(|g| g.picks.capacity() * std::mem::size_of::<(u32, u32)>())
            .sum();
        u64::try_from(groups + picks).unwrap_or(u64::MAX)
    }
}
