//! The sectors (D75, lot 1 of the perception by sectors, 25 December
//! 2026): **the map knows what it holds**, by sectors of three nested
//! sizes, so that a later lot can tell a body what is in its field
//! instead of each look reading the land thing by thing. The world's
//! side: no mind reads this yet, and none ever will but through the one
//! door a later lot adds (`sectors::Field`, made by the world alone; the
//! guard test below names it).
//!
//! - **The sizes** ([`Level`]): the chunk (32 tiles, what everything is
//!   already kept by), then 128 and 512 tiles, each four times the one
//!   below (« réglé »; the eye's law behind it is D75's: a thing four
//!   times farther shows four times smaller).
//! - **What a sector holds** ([`Counts`]): things by kind, as counts.
//!   Never a richness, never grams, never what bears now: whatever
//!   drifts with time is the count here times the law of time at the
//!   read, never a number kept (the lesson of 9 December 2026).
//! - **A kind enters by its registration** ([`Kind`], [`Kinds`]): its
//!   name, its tempo ([`Tempo`]: fixed, slow, fast) and its real size.
//!   In this lot only the fixed kinds « what grows » are filled: the
//!   standing trees of every species and the placed plants
//!   ([`World::sector_holds`]). Items lying, bodies, flames and beasts
//!   will register the same way, with no new structure.
//! - **Kept true without paying**: a chunk is counted at its first read
//!   and kept with the chunk's version
//!   ([`World::chunk_version`]); a later read compares the two and counts
//!   again only when the version moved. A wider sector is the pure sum of
//!   its sixteen children, kept with the count of the changes under it,
//!   which the world's step alone writes where it moves
//!   a chunk's version.
//! - **Deterministic** (D24): a sector's counts are a pure function of
//!   the world's state. The order of the reads, or a thread reading
//!   first, moves only when a count is worked out, never what it is; the
//!   tallies ([`Tally`]) are a measure no rule reads.
//! - **Never saved**: a world read back holds an empty grid, filled
//!   again as it is read.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::World;
use crate::content::Species;
use crate::flora;
use crate::ground::Version;
use crate::map::{CHUNK_SIZE, ChunkPos, Pos};

/// How many sectors a wider one holds, a side: four (« réglé »; the
/// map's 6 144 tiles are twelve of the widest).
pub const FAN: i32 = 4;

/// The sizes of sector, the smallest first.
pub const LEVELS: [Level; 3] = [Level::Chunk, Level::Wide, Level::Vast];

/// A size of sector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// A chunk: 32 tiles a side.
    Chunk,
    /// Sixteen chunks: 128 tiles a side.
    Wide,
    /// Sixteen of those: 512 tiles a side.
    Vast,
}

impl Level {
    /// Its place among the sizes, the smallest 0.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Chunk => 0,
            Self::Wide => 1,
            Self::Vast => 2,
        }
    }

    /// Its side, in chunks.
    #[must_use]
    pub const fn chunks(self) -> i32 {
        match self {
            Self::Chunk => 1,
            Self::Wide => FAN,
            Self::Vast => FAN * FAN,
        }
    }

    /// Its side, in tiles.
    #[must_use]
    pub const fn tiles(self) -> u32 {
        self.chunks().unsigned_abs() * CHUNK_SIZE
    }

    /// The size below, if any.
    #[must_use]
    pub const fn below(self) -> Option<Self> {
        match self {
            Self::Chunk => None,
            Self::Wide => Some(Self::Chunk),
            Self::Vast => Some(Self::Wide),
        }
    }
}

/// A sector: a size, and its column and row on the grid of that size
/// (sector (0, 0) holds chunk (0, 0)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sector {
    /// Its size.
    pub level: Level,
    /// Its column, growing east.
    pub x: i32,
    /// Its row, growing south.
    pub y: i32,
}

impl Sector {
    /// The sector of size `level` holding `chunk`.
    #[must_use]
    pub const fn of(level: Level, chunk: ChunkPos) -> Self {
        let side = level.chunks();
        Self {
            level,
            x: chunk.x.div_euclid(side),
            y: chunk.y.div_euclid(side),
        }
    }

    /// The sector of size `level` holding the tile `pos`.
    #[must_use]
    pub fn at(level: Level, pos: Pos) -> Self {
        Self::of(level, pos.chunk())
    }

    /// Its first chunk, north-west.
    #[must_use]
    pub const fn corner(self) -> ChunkPos {
        let side = self.level.chunks();
        ChunkPos::new(self.x * side, self.y * side)
    }

    /// Its chunks, row by row.
    pub fn chunks(self) -> impl Iterator<Item = ChunkPos> {
        let (corner, side) = (self.corner(), self.level.chunks());
        (0..side)
            .flat_map(move |j| (0..side).map(move |i| ChunkPos::new(corner.x + i, corner.y + j)))
    }

    /// The sixteen sectors of the size below it holds, row by row; none
    /// under a chunk.
    pub fn children(self) -> impl Iterator<Item = Self> {
        let below = self.level.below();
        (0..FAN)
            .flat_map(move |j| (0..FAN).map(move |i| (i, j)))
            .filter_map(move |(i, j)| {
                Some(Self {
                    level: below?,
                    x: self.x * FAN + i,
                    y: self.y * FAN + j,
                })
            })
    }
}

/// How fast a kind of thing changes: what decides how the grid keeps its
/// counts true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tempo {
    /// Never by itself: counted at the first read, again only when men
    /// changed the chunk (what grows).
    Fixed,
    /// By an event: laid, taken (a later lot).
    Slow,
    /// As it crosses a chunk's edge: bodies, flames, beasts (a later
    /// lot).
    Fast,
}

/// A kind of thing the map holds, as it is registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kind {
    /// Its name: what it is and its content id (`tree/oak`,
    /// `plant/bramble`).
    pub name: String,
    /// How fast it changes.
    pub tempo: Tempo,
    /// Its real size, in centimetres (a content figure: a grown tree's or
    /// plant's height): how far a thing shows follows from it and the
    /// eye's acuity, by a later lot.
    pub size_cm: u32,
}

/// A registered kind's number: its place in the registry.
pub type KindId = u16;

/// The kinds registered, in the order they were.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kinds {
    list: Vec<Kind>,
    by_name: BTreeMap<String, KindId>,
}

impl Kinds {
    /// Registers `kind` and gives its number; a name registered before
    /// keeps the number it had.
    ///
    /// # Panics
    ///
    /// Past 65 536 kinds.
    pub fn register(&mut self, kind: Kind) -> KindId {
        if let Some(&id) = self.by_name.get(&kind.name) {
            return id;
        }
        let id = KindId::try_from(self.list.len()).expect("fewer than 65 536 kinds");
        self.by_name.insert(kind.name.clone(), id);
        self.list.push(kind);
        id
    }

    /// The kind numbered `id`.
    #[must_use]
    pub fn get(&self, id: KindId) -> Option<&Kind> {
        self.list.get(usize::from(id))
    }

    /// The number of the kind named `name`.
    #[must_use]
    pub fn id_of(&self, name: &str) -> Option<KindId> {
        self.by_name.get(name).copied()
    }

    /// How many kinds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// None registered?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

/// A content height in metres as whole centimetres.
fn cm_of(height_m: f32) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::float_arithmetic,
        reason = "a content figure checked 0.01 to 40 m, rounded to whole centimetres"
    )]
    let cm = (f64::from(height_m) * 100.0).round().max(0.0) as u32;
    cm
}

/// What a sector holds: how many of each kind, by kind's number, the
/// kinds it holds none of left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts(Box<[(KindId, u32)]>);

impl Counts {
    /// The counts in `tally`.
    fn from_tally(tally: &BTreeMap<KindId, u32>) -> Self {
        Self(
            tally
                .iter()
                .filter(|&(_, &n)| n > 0)
                .map(|(&kind, &n)| (kind, n))
                .collect(),
        )
    }

    /// The sum of `parts`.
    fn sum_of<'a>(parts: impl IntoIterator<Item = &'a Self>) -> Self {
        let mut tally = BTreeMap::new();
        for part in parts {
            for &(kind, n) in &*part.0 {
                let held: &mut u32 = tally.entry(kind).or_insert(0);
                *held = held.saturating_add(n);
            }
        }
        Self::from_tally(&tally)
    }

    /// How many of the kind `kind`.
    #[must_use]
    pub fn of(&self, kind: KindId) -> u32 {
        self.0
            .binary_search_by_key(&kind, |&(k, _)| k)
            .map_or(0, |i| self.0[i].1)
    }

    /// Each kind held with its count, by kind's number.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (KindId, u32)> + '_ {
        self.0.iter().copied()
    }

    /// How many kinds it holds some of.
    #[must_use]
    pub fn kinds(&self) -> usize {
        self.0.len()
    }

    /// The bytes it holds beside itself.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        size_of_val(&*self.0)
    }
}

/// What the grid did, by size of sector ([`Level::index`]): a measure, no
/// rule reads it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// The sectors asked for ([`World::sector_holds`]), those a wider one
    /// asked of itself left out.
    pub read: [u64; 3],
    /// The sectors counted for the first time.
    pub computed: [u64; 3],
    /// The sectors counted again: the version moved (a chunk), a change
    /// under it (a wider one).
    pub recomputed: [u64; 3],
}

/// A sector's counts as kept, with what they were counted at: a chunk's
/// version, or the changes under a wider sector.
type Kept<S> = (S, Arc<Counts>);

/// What the one lock guards.
#[derive(Debug, Clone, Default)]
struct Held {
    /// The chunks counted, each with the version it was counted at.
    chunks: BTreeMap<ChunkPos, Kept<Version>>,
    /// The wider sectors summed, by size (128 then 512), each with the
    /// changes under it when it was.
    wide: [BTreeMap<(i32, i32), Kept<u64>>; 2],
    /// What the grid did.
    tally: Tally,
}

/// The grid: the kinds registered, and the sectors counted so far.
#[derive(Debug, Default)]
pub struct Grid {
    /// The kinds registered.
    kinds: Kinds,
    /// Each species of tree's kind, in the content's order.
    trees: Vec<KindId>,
    /// Each kind of the flora's kind, by its content id.
    plants: BTreeMap<String, KindId>,
    /// How many times men changed a chunk under each wider sector, by
    /// size (128 then 512): written by the world's step alone, never by
    /// a read.
    moves: [BTreeMap<(i32, i32), u64>; 2],
    /// The sectors counted, filled as they are read.
    held: Mutex<Held>,
}

impl Clone for Grid {
    fn clone(&self) -> Self {
        Self {
            kinds: self.kinds.clone(),
            trees: self.trees.clone(),
            plants: self.plants.clone(),
            moves: self.moves.clone(),
            held: Mutex::new(self.lock().clone()),
        }
    }
}

impl Grid {
    /// An empty grid with what grows registered: each species of tree,
    /// then each kind of the flora, in the content's order, all fixed,
    /// each as tall as the content says.
    #[must_use]
    pub fn of_content(species: &[Species], flora: &[flora::Kind]) -> Self {
        let mut kinds = Kinds::default();
        let trees = species
            .iter()
            .map(|s| {
                kinds.register(Kind {
                    name: format!("tree/{}", s.id),
                    tempo: Tempo::Fixed,
                    size_cm: cm_of(s.height_m),
                })
            })
            .collect();
        let plants = flora
            .iter()
            .map(|k| {
                let id = kinds.register(Kind {
                    name: format!("plant/{}", k.id),
                    tempo: Tempo::Fixed,
                    size_cm: cm_of(k.height_m),
                });
                (k.id.clone(), id)
            })
            .collect();
        Self {
            kinds,
            trees,
            plants,
            ..Self::default()
        }
    }

    /// The kinds registered.
    #[must_use]
    pub fn kinds(&self) -> &Kinds {
        &self.kinds
    }

    /// What the grid did so far.
    #[must_use]
    pub fn tally(&self) -> Tally {
        self.lock().tally
    }

    /// The sectors it holds counted, by size, and the bytes they take:
    /// each one's key, stamp and counts.
    #[must_use]
    pub fn held(&self) -> ([u64; 3], u64) {
        let held = self.lock();
        let len = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let chunk = size_of::<(ChunkPos, Kept<Version>)>() + size_of::<Counts>();
        let wide = size_of::<((i32, i32), Kept<u64>)>() + size_of::<Counts>();
        let mut bytes = 0;
        for (_, counts) in held.chunks.values() {
            bytes += chunk + counts.heap_bytes();
        }
        for (_, counts) in held.wide.iter().flat_map(BTreeMap::values) {
            bytes += wide + counts.heap_bytes();
        }
        for moves in &self.moves {
            bytes += moves.len() * size_of::<((i32, i32), u64)>();
        }
        (
            [
                len(held.chunks.len()),
                len(held.wide[0].len()),
                len(held.wide[1].len()),
            ],
            len(bytes),
        )
    }

    /// Men changed `chunk`: the wider sectors holding it are to be summed
    /// again at their next read. The world's step calls it wherever it
    /// moves a chunk's version; a read never does.
    pub(crate) fn moved(&mut self, chunk: ChunkPos) {
        for (moves, level) in self.moves.iter_mut().zip([Level::Wide, Level::Vast]) {
            let sector = Sector::of(level, chunk);
            *moves.entry((sector.x, sector.y)).or_insert(0) += 1;
        }
    }

    /// The changes under the wider sector `at` so far.
    fn moves(&self, at: Sector) -> u64 {
        at.level
            .index()
            .checked_sub(1)
            .and_then(|i| self.moves[i].get(&(at.x, at.y)).copied())
            .unwrap_or(0)
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        // Every change under the lock is one insert or one count.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl World {
    /// The grid of sectors: its kinds, its tallies, what it holds.
    #[must_use]
    pub fn sector_grid(&self) -> &Grid {
        &self.sectors
    }

    /// What the sector `at` holds, by kind: counted at its first read and
    /// kept, counted again only when men changed a chunk of it since (see
    /// the module's doc). In this lot, what grows there: its standing
    /// trees and its placed plants. The same counts whatever was read
    /// before, by whichever thread.
    #[must_use]
    pub fn sector_holds(&self, at: Sector) -> Arc<Counts> {
        self.sectors.lock().tally.read[at.level.index()] += 1;
        self.sector_counts(at)
    }

    /// [`World::sector_holds`], not told as a read.
    fn sector_counts(&self, at: Sector) -> Arc<Counts> {
        let level = at.level.index();
        if at.level == Level::Chunk {
            let chunk = ChunkPos::new(at.x, at.y);
            let version = self.chunk_version(chunk);
            let kept = self.sectors.lock().chunks.get(&chunk).cloned();
            if let Some((_, counts)) = kept.as_ref().filter(|kept| kept.0 == version) {
                return Arc::clone(counts);
            }
            let counts = Arc::new(self.grows_in(chunk));
            let mut held = self.sectors.lock();
            if kept.is_some() {
                held.tally.recomputed[level] += 1;
            } else {
                held.tally.computed[level] += 1;
            }
            held.chunks.insert(chunk, (version, Arc::clone(&counts)));
            return counts;
        }
        let moves = self.sectors.moves(at);
        let key = (at.x, at.y);
        let kept = self.sectors.lock().wide[level - 1].get(&key).cloned();
        if let Some((_, counts)) = kept.as_ref().filter(|kept| kept.0 == moves) {
            return Arc::clone(counts);
        }
        // The pure sum of its children, each read as any sector is.
        let parts: Vec<Arc<Counts>> = at
            .children()
            .map(|child| self.sector_counts(child))
            .collect();
        let counts = Arc::new(Counts::sum_of(parts.iter().map(AsRef::as_ref)));
        let mut held = self.sectors.lock();
        if kept.is_some() {
            held.tally.recomputed[level] += 1;
        } else {
            held.tally.computed[level] += 1;
        }
        held.wide[level - 1].insert(key, (moves, Arc::clone(&counts)));
        counts
    }

    /// What grows in `chunk`, counted now: its trees standing
    /// ([`World::trees_in`], the felled ones gone) by species, and its
    /// placed plants ([`World::bearers_in`]) by kind. Nothing off the
    /// map.
    fn grows_in(&self, chunk: ChunkPos) -> Counts {
        let mut tally = BTreeMap::new();
        if !self.map.has_chunk(chunk) {
            return Counts::default();
        }
        for tree in self.trees_in(chunk).iter() {
            if let Some(&kind) = self.sectors.trees.get(tree.species) {
                *tally.entry(kind).or_insert(0) += 1;
            }
        }
        for (name, plants) in self.bearers_in(chunk).plants_by_kind() {
            if let Some(&kind) = self.sectors.plants.get(&**name) {
                *tally.entry(kind).or_insert(0) += plants;
            }
        }
        Counts::from_tally(&tally)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files of the brain: `brain.rs` and everything under `brain/`.
    fn brain_sources() -> Vec<(String, String)> {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src.join("brain.rs")];
        let mut dirs = vec![src.join("brain")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("the brain's folder") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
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
    fn no_line_of_the_brain_reads_the_sectors_but_through_the_one_door() {
        // D75's guard (the critique's risk 1: a summary of the whole map,
        // cheap and at hand, is what the brain's code read on the sly in
        // November). The brain names nothing of the grid: no sector, no
        // reader of it. The one door, which lot 2 opens, is the field the
        // world alone makes for one body at one instant: a brain's line
        // may name that type, and nothing else of this module.
        let door = concat!("sectors", "::Field");
        let sources = brain_sources();
        assert!(sources.len() > 10, "the brain's files are read");
        for (file, source) in sources {
            let code = source.split("\n#[cfg(test)]\nmod tests").next().unwrap();
            for (n, line) in code.lines().enumerate() {
                let rest = line.replace(door, "").to_lowercase();
                assert!(
                    !rest.contains("sector"),
                    "{file}:{}: the brain reads the sectors: {line}",
                    n + 1
                );
            }
        }
    }

    /// What grows in `chunk`, read thing by thing: its standing trees
    /// and each of its placed plants, by registered kind.
    fn exact(world: &World, chunk: ChunkPos) -> BTreeMap<KindId, u32> {
        let kinds = world.sector_grid().kinds();
        let mut tally = BTreeMap::new();
        for tree in world.trees_in(chunk).iter() {
            let name = format!("tree/{}", world.tree_kind_name(tree.species).unwrap());
            *tally.entry(kinds.id_of(&name).unwrap()).or_insert(0) += 1;
        }
        let bearers = world.bearers_in(chunk);
        for i in 0..bearers.len() {
            if matches!(bearers.source(i), crate::crops::Source::Plant(_)) {
                let name = format!("plant/{}", bearers.kind(i));
                *tally.entry(kinds.id_of(&name).unwrap()).or_insert(0) += 1;
            }
        }
        tally
    }

    /// The small valley with the repository's trees, flora and crops.
    fn valley() -> World {
        let content = crate::crops::tests::content();
        World::with_valley(
            crate::time::Calendar::new(10, 1_000_000).unwrap(),
            &content,
            768,
        )
    }

    #[test]
    fn the_grid_holds_what_grows_counted_once_and_again_only_when_men_change_a_chunk() {
        // The lot's laws together, on the small valley.
        let mut world = valley();
        let vast = Sector::of(Level::Vast, ChunkPos::new(0, 0));
        // A wider sector is the sum of what grows in each of its chunks,
        // read thing by thing; trees and plants both grow there.
        let sum = |world: &World| {
            let mut all = BTreeMap::new();
            for chunk in vast.chunks().filter(|&c| world.map().has_chunk(c)) {
                for (kind, n) in exact(world, chunk) {
                    *all.entry(kind).or_insert(0) += n;
                }
            }
            Counts::from_tally(&all)
        };
        let before = world.sector_holds(vast);
        assert_eq!(*before, sum(&world));
        let kinds = world.sector_grid().kinds();
        let named = |prefix: &str| {
            before
                .iter()
                .filter(|&(k, _)| kinds.get(k).unwrap().name.starts_with(prefix))
                .count()
        };
        assert!(named("tree/") > 0 && named("plant/") > 0, "{before:?}");
        assert!(
            kinds
                .get(0)
                .is_some_and(|k| k.tempo == Tempo::Fixed && k.size_cm > 0)
        );
        // Counted once: its 16 children and their chunks on the map.
        let first = world.sector_grid().tally();
        assert_eq!(
            (first.read, first.computed[1], first.computed[2]),
            ([0, 0, 1], 16, 1)
        );
        assert_eq!(first.recomputed, [0; 3]);
        // Read again, nothing is counted again.
        assert_eq!(world.sector_holds(vast), before);
        let again = world.sector_grid().tally();
        assert_eq!((again.computed, again.recomputed), (first.computed, [0; 3]));
        // A tree felled: its chunk is counted again at its next read, and
        // the sectors holding it summed again, one tree fewer.
        let (chunk, tree) = vast
            .chunks()
            .find_map(|c| Some((c, *world.trees_in(c).first()?)))
            .expect("a tree in the valley");
        let species = kinds.id_of(&format!(
            "tree/{}",
            world.tree_kind_name(tree.species).unwrap()
        ));
        let species = species.unwrap();
        let mut changes = crate::changes::ChunkChanges {
            version: 1,
            ..Default::default()
        };
        changes.felled.insert(tree.key);
        world.restore_changes(chunk, changes);
        let after = world.sector_holds(vast);
        assert_eq!(after.of(species), before.of(species) - 1);
        assert_eq!(*after, sum(&world));
        let felled = world.sector_grid().tally();
        assert_eq!(felled.recomputed, [1, 1, 1]);
        assert_eq!(felled.computed, first.computed);
        // The same counts whatever was read first: a world that reads the
        // chunk before the wide sectors, and a copy of this one.
        let mut other = valley();
        let mut changes = crate::changes::ChunkChanges {
            version: 1,
            ..Default::default()
        };
        changes.felled.insert(tree.key);
        other.restore_changes(chunk, changes);
        let small = other.sector_holds(Sector::of(Level::Chunk, chunk));
        assert_eq!(small, world.sector_holds(Sector::of(Level::Chunk, chunk)));
        assert_eq!(other.sector_holds(vast), after);
        assert_eq!(world.clone().sector_holds(vast), after);
        // Off the map, nothing.
        let off = Sector::of(Level::Chunk, ChunkPos::new(-5, -5));
        assert_eq!(world.sector_holds(off).kinds(), 0);
    }

    #[test]
    fn a_wider_sector_holds_its_sixteen_children_and_a_chunk_is_in_one_of_each_size() {
        let vast = Sector::of(Level::Vast, ChunkPos::new(-1, 17));
        assert_eq!((vast.x, vast.y), (-1, 1));
        assert_eq!(vast.chunks().count(), 256);
        assert!(vast.chunks().all(|c| Sector::of(Level::Vast, c) == vast));
        let children: Vec<Sector> = vast.children().collect();
        assert_eq!(children.len(), 16);
        assert!(children.iter().all(|c| c.level == Level::Wide));
        assert!(
            children
                .iter()
                .all(|c| Sector::of(Level::Vast, c.corner()) == vast)
        );
        assert_eq!(
            Sector::of(Level::Chunk, ChunkPos::new(3, 4))
                .children()
                .count(),
            0
        );
        assert_eq!(
            LEVELS.map(Level::tiles),
            [32, 128, 512],
            "the three sizes, each four times the one below"
        );
    }

    #[test]
    fn counts_sum_by_kind_and_a_kind_registered_twice_keeps_its_number() {
        let mut kinds = Kinds::default();
        let kind = |name: &str| Kind {
            name: name.to_owned(),
            tempo: Tempo::Fixed,
            size_cm: 100,
        };
        let (oak, fern) = (
            kinds.register(kind("tree/oak")),
            kinds.register(kind("plant/fern")),
        );
        assert_eq!(kinds.register(kind("tree/oak")), oak);
        assert_eq!((kinds.len(), kinds.id_of("plant/fern")), (2, Some(fern)));
        let a = Counts::from_tally(&BTreeMap::from([(oak, 2), (fern, 0)]));
        let b = Counts::from_tally(&BTreeMap::from([(oak, 3), (fern, 7)]));
        let sum = Counts::sum_of([&a, &b]);
        assert_eq!((a.kinds(), sum.of(oak), sum.of(fern)), (1, 5, 7));
    }
}
