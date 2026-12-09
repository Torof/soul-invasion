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

use crate::crops::Source;
use crate::ground::Version;
use crate::map::Pos;
use crate::trees::TreeKey;

/// The changes of one chunk. See the module's doc.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkChanges {
    /// How many times men changed the chunk.
    pub version: Version,
    /// The natural items taken off its ground, by their slot in the chunk
    /// ([`crate::items::slot_of`]): they do not come back.
    pub taken: BTreeSet<u16>,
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
    /// what bore it and the material, the crop's year and the grams
    /// taken. A crop of another year is whole again: what was picked last
    /// autumn does not lessen this one.
    pub picked: BTreeMap<(Source, String), Picked>,
}

impl ChunkChanges {
    /// Forgets the trees whose marks are healed by the journée `today`
    /// (D57, amended 28 November 2026): no more than this chunk's own
    /// marks are looked at. Whether any was forgotten.
    pub fn forget_healed(&mut self, today: u64) -> bool {
        let before = self.scars.len();
        self.scars.retain(|_, scar| scar.whole_day > today);
        self.scars.len() != before
    }

    /// Forgets what was picked of the crops of a year before `year` (keep
    /// what is read, 7 December 2026): a crop of another year is whole
    /// again, so such a pick is read as none (`picked`'s doc). Before, the
    /// picks of every year since the start were kept, the world's largest
    /// list (255,992 entries in 192 journées, seed 611).
    pub fn forget_picked_before(&mut self, year: u64) {
        self.picked.retain(|_, picked| picked.year >= year);
    }

    /// The bytes the picks take (the world by level of detail, lot 2, 9
    /// December 2026: counted by `--count-well`): each entry's key and
    /// value and its material's text; the map's nodes' slack is not
    /// counted.
    #[must_use]
    pub fn picked_bytes(&self) -> u64 {
        let slot = std::mem::size_of::<(Source, String)>() + std::mem::size_of::<Picked>();
        self.picked
            .keys()
            .map(|(_, gives)| u64::try_from(slot + gives.capacity()).unwrap_or(u64::MAX))
            .sum()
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

/// What men picked of one crop of one tree or plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picked {
    /// The year whose crop it was.
    pub year: u64,
    /// The grams taken from it.
    pub grams: u32,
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
