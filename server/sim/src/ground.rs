//! What the seed places on the ground, worked out once a chunk and held
//! (D37, D39): the trees, and the tiles their trunks block ([`Trunks`],
//! D32); the rock under the ground (`geology`, D42); the ground's fields
//! the flora reads, next. Derived state: never stored,
//! placed again from the map and the seed, so forgetting any of it
//! changes nothing but the time the next request takes (a cache only
//! memoises).
//!
//! One [`Ground`] a world, behind an `Arc`, shared by the simulation
//! thread and the network's threads (and the pool that will build chunks
//! beside them): a chunk's trees are placed **once** for every reader,
//! where each reader used to place them again (a chunk's plants read the
//! trees of the nine chunks around it: a view of 361 chunks placed about
//! 3,600 chunks' trees). Bounded ([`TREE_CACHE_CHUNKS`]), the least
//! recently used out first: the memory follows the chunks in use, never
//! the map's size nor the land visited.
//!
//! **The trees are placed once and kept** (D51, amended 25 November
//! 2026): an entry is keyed by the chunk alone. A chunk also has a
//! **version**, how many times men changed it
//! ([`crate::changes::ChunkChanges`], which the world keeps and stores),
//! set here as it moves ([`Ground::set_version`]) for the server's frames
//! to read; the trees used to be keyed by it too, so every item laid,
//! lifted or picked in a chunk placed its trees again (115,638 placings
//! for some 15,000 chunks over a vivarium run of 400 days), though no
//! change of men touched a tree then. The trees held are the seed's.
//! **Felling** (D57, amended 27 November 2026) lays a chunk's felled
//! trees over the seed's trees held here (a patch: some trees taken out,
//! never a new placing) and works that chunk's trunks and walkable
//! pieces out again ([`Ground::set_felled`]). The seed's trees stay held
//! beside the standing ones ([`Ground::seed_trees_in`]): the plants and
//! the bearers are placed from them, so nothing but the tree moves when
//! a tree falls, and what is kept on disk is the seed's alone.
//!
//! A `Ground` belongs to one world and one content: the trees it holds
//! were placed on that world's map with that content's kinds of tree.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use crate::content::Species;
use crate::crops::{Bearer, Bearers, PlantKey, Source};
use crate::geology::{Geology, Rock};
use crate::land::{Refused, Taken};
use crate::lru::{ChunkLru, Lru};
use crate::map::{
    CHUNK_SIZE, ChunkPos, FinePos, Footing, Map, PATH_REACH, Pos, STRAIGHT_COST, Terrain,
};
use crate::open_ground::OpenGround;
use crate::trees::{self, Tree, TreeKey};

/// How many times a chunk was changed by men: 0 while it is as the seed
/// made it.
pub type Version = u32;

/// Chunks whose trees are held at most. A view reaches [`PATH_REACH`]
/// tiles (nine chunks) each way, 19 × 19 chunks, and its plants read the
/// trees one chunk beyond: 21 × 21 = 441 chunks of trees a view; four
/// views' worth, as the plants' own cache holds (the view around a lone
/// player and the land just left, or a view each for a few players
/// apart). A chunk holds about 19 trees of 16 bytes on the game's valley
/// (55 % forest, 10 November 2026), 130 at most, 24 bytes each with
/// their key: about 0.8 MB, under 6 MB were every chunk the densest.
pub const TREE_CACHE_CHUNKS: usize = {
    let reach = (PATH_REACH.unsigned_abs() / CHUNK_SIZE) as usize;
    let with_rim = 2 * reach + 1 + 2;
    4 * with_rim * with_rim
};

/// The chunks whose tiles' heights a world holds ([`Ground::height_dm`]):
/// 2,048, each 2 KB, 4 MB at most (« réglé »).
const HEIGHTS_HELD: usize = 1 << 11;

/// A tile's height not read yet.
const UNREAD: i16 = i16::MIN;

/// A tile off the map ([`Map::elevation`] gave none).
const NO_HEIGHT: i16 = i16::MIN + 1;

/// The tiles of a chunk, side by side.
const CHUNK_TILES: usize = (crate::map::CHUNK_SIZE * crate::map::CHUNK_SIZE) as usize;

/// The placed trees of the chunks asked for lately, and each chunk's
/// version. See the module's doc.
#[derive(Debug)]
pub struct Ground {
    held: Mutex<Held>,
    /// The searches' answers lately, by tiles ([`Ways`]): a lock of their
    /// own, the brains' looks asking them as the walks do.
    ways: Mutex<Ways>,
    /// The chunks as the far sight reads them ([`crate::far::Summary`],
    /// lot 2 of « apprendre »): made once from the map, which does not
    /// change under them; a few bytes a chunk, the whole map at most.
    far: Mutex<BTreeMap<ChunkPos, Option<crate::far::Summary>>>,
    /// The ground's heights read lately, tile by tile (M2 of
    /// « apprendre », lot 2): a map made by a recipe works each out of its
    /// relief, and the same tiles are read again and again (where bodies
    /// stand, the plants and waters they weigh): by chunk, each tile
    /// worked out when first read.
    heights: Mutex<Lru<ChunkPos, Box<[i16; CHUNK_TILES]>>>,
}

/// What the one lock guards: both are looked up together, so that a
/// version bumped between the two is seen as a whole.
#[derive(Debug)]
struct Held {
    /// The trees of a chunk as the seed placed them, those still standing
    /// and the tiles their trunks block, the least recently used out
    /// first: by chunk alone (see the module's doc).
    trees: ChunkLru<Placed>,
    /// The trees of the seed men felled, by chunk
    /// ([`crate::changes::ChunkChanges`]'s `felled`, set as it changes):
    /// laid over the seed's trees whenever a chunk's are held. Grows with
    /// what men fell, never with the land.
    felled: BTreeMap<ChunkPos, BTreeSet<TreeKey>>,
    /// How many times a felling changed `felled`: walkable pieces worked
    /// out across one are not held.
    fellings: u64,
    /// The count of `fellings` when a tree last fell in a chunk: a way
    /// searched over chunks none of which changed since holds (lesson 6
    /// of the paths, [`Ways`]). Grows with what men fell, never with the
    /// land.
    felled_at: BTreeMap<ChunkPos, u64>,
    /// The ground of a chunk as a walk reads it ([`Foot`]), the least
    /// recently used out first: by chunk alone, as the trees.
    foots: ChunkLru<Arc<Foot>>,
    /// The walkable pieces of a chunk under a set of walkable terrains
    /// ([`Links`]), the least recently used out first: read from the
    /// map's terrain and the trunks, by chunk alone as the trees.
    links: Lru<(ChunkPos, u8), Arc<Links>>,
    /// The chunks changed by men, with how many times: absent means 0.
    /// Grows with what men change, never with the land visited; the
    /// versions of the world's chunk changes, set as they change, for
    /// the server's frames ([`Ground::version`]).
    versions: BTreeMap<ChunkPos, Version>,
    /// The rock under each tile of a chunk (`geology`), on a map that has
    /// it: never changed by men, so held by the chunk alone.
    rocks: ChunkLru<Arc<[Rock]>>,
    /// The trees and plants of a chunk bearing a crop (D45), placed from
    /// the map, the seed, the content and the seed's trees around: as the
    /// rocks, held by chunk alone. A felled tree stays among them and
    /// bears nothing (D57, amended 27 November 2026): what is left on a
    /// bearer is asked of the world, which knows the felled trees.
    bearers: ChunkLru<Arc<Bearers>>,
    /// How many times a chunk's bearers were placed into `bearers`, in
    /// all: what the placing cost, read by the vivarium's timing.
    bearers_placed: u64,
    /// How many times a chunk's trees were placed into `trees`, in all.
    trees_placed: u64,
    /// The things the ground itself drops in a chunk (dead wood, pebbles:
    /// [`crate::items::natural_spots`]), taken or not: drawn from the map,
    /// the seed and the content's spawn rules, so held by chunk alone. A
    /// body's hands read them near it at every turn (lesson 3, 7 December
    /// 2026: each tile around it was rolled again for each rule).
    naturals: ChunkLru<Arc<[crate::items::Spot]>>,
}

/// A chunk's trees as placed, those of them standing, with the tiles
/// their trunks block: made together, held together, forgotten together.
#[derive(Debug, Clone)]
struct Placed {
    /// As the seed placed them.
    seed: Arc<[Tree]>,
    /// Those still standing: the same list while none was felled.
    trees: Arc<[Tree]>,
    trunks: Arc<Trunks>,
}

impl Placed {
    /// The seed's trees of `chunk` with `felled` taken out.
    fn new(chunk: ChunkPos, seed: Arc<[Tree]>, felled: Option<&BTreeSet<TreeKey>>) -> Self {
        let trees: Arc<[Tree]> = match felled {
            Some(felled) if seed.iter().any(|t| felled.contains(&t.key)) => seed
                .iter()
                .filter(|t| !felled.contains(&t.key))
                .copied()
                .collect(),
            _ => Arc::clone(&seed),
        };
        let trunks = Arc::new(Trunks::of(chunk, &trees));
        Self {
            seed,
            trees,
            trunks,
        }
    }
}

/// The tiles of a chunk an adult tree's trunk stands in, a bit a tile:
/// 32 rows of 32 bits, 128 bytes (D32, lightness plan F2). A body never
/// walks into such a tile: path searches go round it, a pulled segment
/// never crosses it, a straight walk steps round it. Derived from the
/// chunk's trees, never stored. Every placed tree is adult today; when
/// trees grow in stages, a seedling's or a young tree's does not block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trunks {
    rows: [u32; CHUNK_SIZE as usize],
}

impl Trunks {
    /// The tiles blocked by the trunks of `trees`, those of them standing
    /// in `chunk`.
    #[must_use]
    pub fn of(chunk: ChunkPos, trees: &[Tree]) -> Self {
        let mut rows = [0; CHUNK_SIZE as usize];
        let origin = chunk.origin();
        for tree in trees {
            let tile = tree.at.tile();
            if tile.chunk() != chunk {
                continue;
            }
            let (x, y) = (tile.x - origin.x, tile.y - origin.y);
            rows[usize::try_from(y).expect("in its chunk")] |= 1 << x;
        }
        Self { rows }
    }

    /// Does a trunk stand in `pos`, a tile of this bitmap's chunk?
    #[must_use]
    pub fn blocks(&self, pos: Pos) -> bool {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
        let (x, y) = (pos.x.rem_euclid(side), pos.y.rem_euclid(side));
        self.rows[usize::try_from(y).expect("non-negative")] >> x & 1 == 1
    }

    /// How many tiles are blocked.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.rows.iter().map(|r| r.count_ones()).sum()
    }
}

/// The ground of a chunk as a walk reads it (lesson 6 of the paths, 8
/// December 2026: reading a tile was a third of a search): a byte a
/// tile, its terrain's [`Terrain::rank`], with [`FOOT_TRUNK`] where an
/// adult tree's trunk stands, [`FOOT_OFF`] beyond the map's edge. Made
/// from the map's terrain and the chunk's [`Trunks`], held by the
/// [`Ground`] with them and made again when a tree falls in the chunk;
/// a cost rule reads it through a table ([`FootLookup`]). 1 KiB a chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foot {
    tiles: Box<[u8]>,
}

/// A [`Foot`]'s mark of a trunk, over the terrain's rank.
pub const FOOT_TRUNK: u8 = 8;
/// A [`Foot`]'s mark of a tile beyond the map's edge.
pub const FOOT_OFF: u8 = 16;
/// The codes a [`Foot`]'s byte may hold, all under this.
const FOOT_CODES: usize = 32;

impl Foot {
    /// The ground of `chunk` on `map`, with `trunks`.
    #[must_use]
    pub fn of(map: &Map, chunk: ChunkPos, trunks: &Trunks) -> Self {
        let side = CHUNK_SIZE as usize;
        let origin = chunk.origin();
        let mut tiles = vec![FOOT_OFF; side * side].into_boxed_slice();
        if let Some(terrains) = map.chunk(chunk) {
            for (i, terrain) in terrains.iter().enumerate() {
                let pos = Pos::new(
                    origin.x + i32::try_from(i % side).expect("in its chunk"),
                    origin.y + i32::try_from(i / side).expect("in its chunk"),
                );
                let on_map = u32::try_from(pos.x).is_ok_and(|x| x < map.width())
                    && u32::try_from(pos.y).is_ok_and(|y| y < map.height());
                if on_map {
                    let rank = u8::try_from(terrain.rank()).expect("six terrains");
                    tiles[i] = if trunks.blocks(pos) {
                        rank | FOOT_TRUNK
                    } else {
                        rank
                    };
                }
            }
        }
        Self { tiles }
    }

    /// The byte of `pos`, a tile of this chunk.
    #[must_use]
    pub fn at(&self, pos: Pos) -> u8 {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
        let (x, y) = (pos.x.rem_euclid(side), pos.y.rem_euclid(side));
        self.tiles[usize::try_from(y * side + x).expect("non-negative")]
    }
}

/// The ground read tile by tile for one walk's plan under one cost rule
/// ([`Ground::foot_at`]): each chunk's [`Foot`] taken from the
/// [`Ground`] once and kept for the lookup's life, its bytes read
/// through tables made of the rule. The same answers as the map's
/// terrain, the rule and the trunks read one by one
/// ([`crate::map::ByTerrain`]).
pub struct FootLookup<'a> {
    trunks: TrunkLookup<'a>,
    costs: [Option<u32>; FOOT_CODES],
    /// A bit a code: terrain a body may not walk / may.
    barred: u32,
    stands: u32,
    cheapest: u32,
    rule: WayRule,
    seen: RefCell<BTreeMap<ChunkPos, Arc<Foot>>>,
    /// The chunk read last: a search's tiles mostly follow one another
    /// within a chunk.
    last: RefCell<Option<(ChunkPos, Arc<Foot>)>>,
}

impl FootLookup<'_> {
    /// The byte of `pos` ([`Foot`]).
    #[must_use]
    pub fn code(&self, pos: Pos) -> u8 {
        let chunk = pos.chunk();
        if let Some((known, foot)) = &*self.last.borrow()
            && *known == chunk
        {
            return foot.at(pos);
        }
        let trunks = &self.trunks;
        if !trunks.map.has_chunk(chunk) {
            return FOOT_OFF;
        }
        let seen = self.seen.borrow().get(&chunk).map(Arc::clone);
        let foot = seen.unwrap_or_else(|| {
            let foot =
                trunks
                    .ground
                    .foot_in(trunks.map, trunks.species, trunks.open, trunks.seed, chunk);
            self.seen.borrow_mut().insert(chunk, Arc::clone(&foot));
            foot
        });
        let code = foot.at(pos);
        *self.last.borrow_mut() = Some((chunk, foot));
        code
    }

    /// The terrain's cost at `pos`, a trunk or not; `None` where it may
    /// not be walked or off the map.
    #[must_use]
    pub fn terrain_cost(&self, pos: Pos) -> Option<u32> {
        let code = self.code(pos);
        self.costs[usize::from(code & !FOOT_TRUNK)].filter(|_| code & FOOT_OFF == 0)
    }

    /// Does an adult tree's trunk stand in `pos`?
    #[must_use]
    pub fn blocks(&self, pos: Pos) -> bool {
        self.code(pos) & (FOOT_TRUNK | FOOT_OFF) == FOOT_TRUNK
    }

    /// [`TrunkLookup::may_join`].
    #[must_use]
    pub fn may_join(&self, from: Pos, to: Pos, reach: i32, mask: u8) -> bool {
        self.trunks.may_join(from, to, reach, mask)
    }

    /// The cost rule read, terrain by terrain ([`Terrain::ALL`]).
    #[must_use]
    pub fn rule(&self) -> &WayRule {
        &self.rule
    }
}

impl Footing for FootLookup<'_> {
    fn cost_at(&self, pos: Pos) -> Option<u32> {
        self.costs[usize::from(self.code(pos))]
    }

    fn barred(&self, pos: Pos) -> bool {
        self.barred >> self.code(pos) & 1 == 1
    }

    fn stands(&self, pos: Pos) -> bool {
        self.stands >> self.code(pos) & 1 == 1
    }

    fn cheapest(&self) -> u32 {
        self.cheapest
    }
}

/// A cost rule, terrain by terrain ([`Terrain::ALL`]): what a kept way
/// was searched under.
pub type WayRule = [Option<u32>; 6];

/// What a search's answer depends on besides the ground: its two ends,
/// how far from the first it may go, and how many tiles it may expand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WayKey {
    /// Where it starts.
    pub from: Pos,
    /// Where it goes.
    pub to: Pos,
    /// Tiles on each axis from `from` it stays within.
    pub reach: i32,
    /// Tiles it may expand.
    pub budget: u32,
}

/// A search's answer: the tile path (none found) and the tiles counted.
pub type WayAnswer = (Option<Vec<Pos>>, u32);

/// Who asks the kept ways, for the measure: a walk set off, a brain's
/// look, a carer's leash.
pub const WAY_ASKERS: usize = 3;

/// The searches' answers lately, by tiles (lesson 6 of the paths, 8
/// December 2026: « ne plus chercher deux fois »): a search is a pure
/// answer of its two tiles, its reach and budget, the cost rule and the
/// ground in its square, which changes only when a tree falls. The
/// brain's look at a way in its sight and the walk it orders then, a
/// body going back over the same hop, two bodies on the same one, read
/// the same answer back, the same work counted. An answer holds while no
/// tree fell in a chunk its square touches; the rule changed, all are
/// forgotten. Held in [`WAY_SLOTS`] slots, an answer in the slot of its
/// key, the last asked kept.
#[derive(Debug, Default)]
struct Ways {
    rule: WayRule,
    slots: Vec<Option<(WayKey, u64, WayAnswer)>>,
    /// By asker ([`WAY_ASKERS`]): asked, answered.
    asked: [[u64; 2]; WAY_ASKERS],
}

/// The slots of [`Ways`].
const WAY_SLOTS: usize = 16_384;

impl Ways {
    /// The slot of `key`: its fields mixed by multiplication, the high
    /// bits kept.
    fn slot(key: &WayKey) -> usize {
        let mut h: u64 = 0;
        for v in [
            key.from.x.cast_unsigned(),
            key.from.y.cast_unsigned(),
            key.to.x.cast_unsigned(),
            key.to.y.cast_unsigned(),
            key.reach.cast_unsigned(),
            key.budget,
        ] {
            h = (h ^ u64::from(v)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        usize::try_from(h >> 50).unwrap_or(0) % WAY_SLOTS
    }

    /// The answer kept for `key` and the count of fellings it was
    /// searched over.
    fn get(&self, key: &WayKey) -> Option<(u64, &WayAnswer)> {
        match self.slots.get(Self::slot(key)) {
            Some(Some((k, stamp, answer))) if k == key => Some((*stamp, answer)),
            _ => None,
        }
    }

    fn keep(&mut self, key: WayKey, fellings: u64, answer: WayAnswer) {
        if self.slots.is_empty() {
            self.slots.resize_with(WAY_SLOTS, || None);
        }
        let slot = Self::slot(&key);
        self.slots[slot] = Some((key, fellings, answer));
    }
}

/// Which terrains a body may walk under a cost rule: a bit per
/// [`Terrain::rank`], set when `cost` gives the terrain a cost.
#[must_use]
pub fn walkable_mask(cost: impl Fn(Terrain) -> Option<u32>) -> u8 {
    Terrain::ALL
        .iter()
        .filter(|t| cost(**t).is_some())
        .fold(0, |mask, t| mask | 1 << t.rank())
}

/// The walkable pieces of one chunk (D32, `foule/chemins.md` §2): a
/// label per tile, 0 where a body may not stand (terrain the rule does
/// not walk, a trunk, beyond the map's edge), the same label for two
/// tiles joined by walkable ground within the chunk. Four neighbours
/// make a piece: a diagonal step never cuts a corner, so it always has a
/// a straight way round, and the pieces are exactly what a path can join.
/// Derived from the chunk's terrain and trunks, never stored; 2 KB a
/// chunk, held by the [`Ground`] with the trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    labels: Box<[u16]>,
    /// How many pieces: the labels run 1 to `pieces`.
    pieces: u16,
}

impl Links {
    /// The pieces of `chunk` on `map`, walking the terrains of `mask`
    /// ([`walkable_mask`]) and never a tile of `trunks`.
    #[must_use]
    pub fn of(map: &Map, chunk: ChunkPos, mask: u8, trunks: &Trunks) -> Self {
        let side = CHUNK_SIZE as usize;
        let origin = chunk.origin();
        let mut open = vec![false; side * side];
        if let Some(tiles) = map.chunk(chunk) {
            for (i, terrain) in tiles.iter().enumerate() {
                let pos = Pos::new(
                    origin.x + i32::try_from(i % side).expect("in its chunk"),
                    origin.y + i32::try_from(i / side).expect("in its chunk"),
                );
                let on_map = u32::try_from(pos.x).is_ok_and(|x| x < map.width())
                    && u32::try_from(pos.y).is_ok_and(|y| y < map.height());
                open[i] = on_map && mask >> terrain.rank() & 1 == 1 && !trunks.blocks(pos);
            }
        }
        let mut labels = vec![0u16; side * side].into_boxed_slice();
        let mut pieces = 0u16;
        let mut stack = Vec::new();
        for start in 0..open.len() {
            if !open[start] || labels[start] != 0 {
                continue;
            }
            pieces += 1;
            labels[start] = pieces;
            stack.push(start);
            while let Some(i) = stack.pop() {
                let (x, y) = (i % side, i / side);
                let around = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < side).then(|| i + 1),
                    (y > 0).then(|| i - side),
                    (y + 1 < side).then(|| i + side),
                ];
                for j in around.into_iter().flatten() {
                    if open[j] && labels[j] == 0 {
                        labels[j] = pieces;
                        stack.push(j);
                    }
                }
            }
        }
        Self { labels, pieces }
    }

    /// The piece of a tile of this chunk, by its column and row within
    /// the chunk; 0 where a body may not stand.
    #[must_use]
    pub fn label(&self, x: usize, y: usize) -> u16 {
        self.labels[y * CHUNK_SIZE as usize + x]
    }

    /// The piece of `pos`, a tile of this chunk; 0 where a body may not
    /// stand.
    #[must_use]
    pub fn label_at(&self, pos: Pos) -> u16 {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
        let (x, y) = (pos.x.rem_euclid(side), pos.y.rem_euclid(side));
        self.label(
            usize::try_from(x).expect("non-negative"),
            usize::try_from(y).expect("non-negative"),
        )
    }

    /// How many pieces the chunk has.
    #[must_use]
    pub fn pieces(&self) -> u16 {
        self.pieces
    }
}

/// The trunks of the chunks one walk is planned over, looked up tile by
/// tile ([`Ground::trunks_at`]): each chunk's bitmap is taken from the
/// [`Ground`] once and kept for the lookup's life, which is one plan, the
/// world unchanged meanwhile.
pub struct TrunkLookup<'a> {
    ground: &'a Ground,
    map: &'a Map,
    species: &'a [Species],
    open: &'a OpenGround,
    seed: u64,
    seen: RefCell<BTreeMap<ChunkPos, Arc<Trunks>>>,
    /// The chunk looked up last: a search's tiles mostly follow one
    /// another within a chunk, and need no lookup in `seen`.
    last: RefCell<Option<(ChunkPos, Arc<Trunks>)>>,
}

impl TrunkLookup<'_> {
    /// Does an adult tree's trunk stand in `pos`? Never outside the map.
    #[must_use]
    pub fn blocks(&self, pos: Pos) -> bool {
        let chunk = pos.chunk();
        if let Some((known, trunks)) = &*self.last.borrow()
            && *known == chunk
        {
            return trunks.blocks(pos);
        }
        if !self.map.has_chunk(chunk) {
            return false;
        }
        // The borrow of `seen` ends before it is borrowed to insert.
        let seen = self.seen.borrow().get(&chunk).map(Arc::clone);
        let trunks = seen.unwrap_or_else(|| {
            let trunks = self
                .ground
                .trunks_in(self.map, self.species, self.open, self.seed, chunk);
            self.seen.borrow_mut().insert(chunk, Arc::clone(&trunks));
            trunks
        });
        let blocks = trunks.blocks(pos);
        *self.last.borrow_mut() = Some((chunk, trunks));
        blocks
    }

    /// May a path join `from` to `to` within `reach` tiles of `from` on
    /// each axis, walking the terrains of `mask` ([`walkable_mask`]) and
    /// round these trunks? The pre-test of `foule/chemins.md` §2 (D32):
    /// the walkable pieces of the chunks the square touches
    /// ([`Links`]), joined wherever two pieces meet across a chunk's
    /// edge, whole chunks and all. "No" is sure: a path within the
    /// square is a path over those chunks, so none exists. "Maybe" costs
    /// the search as ever. `from` may stand on a trunk (a search leaves
    /// its first tile whatever it is): it joins through the tiles beside
    /// it. `to` is expected walkable, as the search checks first.
    #[must_use]
    pub fn may_join(&self, from: Pos, to: Pos, reach: i32, mask: u8) -> bool {
        let (Ok(width), Ok(height)) = (
            i32::try_from(self.map.width()),
            i32::try_from(self.map.height()),
        ) else {
            return true;
        };
        let reach = reach.saturating_abs();
        let square = Square {
            x0: from.x.saturating_sub(reach).max(0),
            y0: from.y.saturating_sub(reach).max(0),
            x1: from.x.saturating_add(reach).min(width - 1),
            y1: from.y.saturating_add(reach).min(height - 1),
        };
        if square.x0 > square.x1 || square.y0 > square.y1 {
            return true;
        }
        let links_of = |chunk: ChunkPos| {
            self.ground
                .links_in(self.map, self.species, self.open, self.seed, chunk, mask)
        };
        // Both in one chunk and one piece: joined, nothing to assemble.
        let goal = links_of(to.chunk());
        let goal_label = goal.label_at(to);
        if from.chunk() == to.chunk() && goal.label_at(from) == goal_label && goal_label != 0 {
            return true;
        }
        let mut joined = Joined::over(&square, links_of);
        let Some(goal) = joined.piece(to) else {
            return true;
        };
        // Where the search sets out from: its first tile, or the tiles
        // beside it when it stands on a trunk.
        let starts = [
            from,
            Pos::new(from.x + 1, from.y),
            Pos::new(from.x - 1, from.y),
            Pos::new(from.x, from.y + 1),
            Pos::new(from.x, from.y - 1),
        ];
        starts
            .into_iter()
            .any(|start| joined.piece(start) == Some(goal))
    }
}

/// The tiles a search may touch: a square clipped to the map.
struct Square {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

/// The pieces of the chunks a square touches, joined across the chunks'
/// edges: a union-find over them, one id a piece.
struct Joined {
    square: Square,
    corner: ChunkPos,
    cols: usize,
    links: Vec<Arc<Links>>,
    /// The first id of each chunk's pieces, and one past the last.
    first: Vec<usize>,
    parent: Vec<usize>,
}

impl Joined {
    /// The pieces of the chunks `square` touches, each chunk's by
    /// `links_of`, joined wherever two walkable tiles meet across an
    /// edge between two of those chunks.
    fn over(square: &Square, links_of: impl Fn(ChunkPos) -> Arc<Links>) -> Self {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
        let corner = ChunkPos::new(square.x0.div_euclid(side), square.y0.div_euclid(side));
        let cols = usize::try_from(square.x1.div_euclid(side) - corner.x + 1).expect("positive");
        let rows = usize::try_from(square.y1.div_euclid(side) - corner.y + 1).expect("positive");
        let links: Vec<Arc<Links>> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .map(|(r, c)| {
                links_of(ChunkPos::new(
                    corner.x + i32::try_from(c).expect("few"),
                    corner.y + i32::try_from(r).expect("few"),
                ))
            })
            .collect();
        let mut first = Vec::with_capacity(links.len() + 1);
        first.push(0usize);
        for l in &links {
            first.push(first.last().expect("one at least") + usize::from(l.pieces()));
        }
        let parent = (0..*first.last().expect("one at least")).collect();
        let mut joined = Self {
            square: Square { ..*square },
            corner,
            cols,
            links,
            first,
            parent,
        };
        let edge = CHUNK_SIZE as usize - 1;
        for r in 0..rows {
            for c in 0..cols {
                let slot = r * cols + c;
                if c + 1 < cols {
                    for k in 0..=edge {
                        let (a, b) = (
                            joined.links[slot].label(edge, k),
                            joined.links[slot + 1].label(0, k),
                        );
                        if a != 0 && b != 0 {
                            joined.join((slot, a), (slot + 1, b));
                        }
                    }
                }
                if r + 1 < rows {
                    for k in 0..=edge {
                        let (a, b) = (
                            joined.links[slot].label(k, edge),
                            joined.links[slot + cols].label(k, 0),
                        );
                        if a != 0 && b != 0 {
                            joined.join((slot, a), (slot + cols, b));
                        }
                    }
                }
            }
        }
        joined
    }

    /// The id of a chunk's piece.
    fn id(&self, (slot, label): (usize, u16)) -> usize {
        self.first[slot] + usize::from(label) - 1
    }

    /// The root of a piece's set, the paths halved on the way.
    fn root(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    /// Joins two pieces' sets.
    fn join(&mut self, a: (usize, u16), b: (usize, u16)) {
        let (a, b) = (self.root(self.id(a)), self.root(self.id(b)));
        if a != b {
            self.parent[a.max(b)] = a.min(b);
        }
    }

    /// The set of the piece a tile of the square stands in, if a body may
    /// stand there.
    fn piece(&mut self, pos: Pos) -> Option<usize> {
        let s = &self.square;
        if !(s.x0..=s.x1).contains(&pos.x) || !(s.y0..=s.y1).contains(&pos.y) {
            return None;
        }
        let chunk = pos.chunk();
        let slot = usize::try_from(chunk.y - self.corner.y).expect("in the square") * self.cols
            + usize::try_from(chunk.x - self.corner.x).expect("in the square");
        let label = self.links[slot].label_at(pos);
        (label != 0)
            .then(|| self.id((slot, label)))
            .map(|id| self.root(id))
    }
}

impl Default for Ground {
    fn default() -> Self {
        Self::new(TREE_CACHE_CHUNKS)
    }
}

impl Ground {
    /// A ground holding the trees of at most `capacity` chunks.
    ///
    /// # Panics
    ///
    /// If `capacity` is 0.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            held: Mutex::new(Held {
                trees: Lru::new(capacity),
                felled: BTreeMap::new(),
                fellings: 0,
                felled_at: BTreeMap::new(),
                foots: Lru::new(capacity),
                links: Lru::new(capacity),
                versions: BTreeMap::new(),
                rocks: Lru::new(capacity),
                bearers: Lru::new(capacity),
                bearers_placed: 0,
                trees_placed: 0,
                naturals: Lru::new(capacity),
            }),
            ways: Mutex::new(Ways::default()),
            far: Mutex::new(BTreeMap::new()),
            heights: Mutex::new(Lru::new(HEIGHTS_HELD)),
        }
    }

    /// The ground's height at `pos`, in decimetres ([`Map::elevation`]),
    /// held a while.
    pub fn height_dm(&self, map: &Map, pos: Pos) -> Option<i16> {
        let mut held = self
            .heights
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let chunk = pos.chunk();
        let origin = chunk.origin();
        let side = i32::try_from(crate::map::CHUNK_SIZE).unwrap_or(32);
        let at = usize::try_from((pos.y - origin.y) * side + (pos.x - origin.x)).unwrap_or(0);
        let kept = |h: Option<i16>| h.map_or(NO_HEIGHT, |h| h.max(NO_HEIGHT + 1));
        if let Some(tiles) = held.get_mut(&chunk) {
            return match tiles[at] {
                UNREAD => {
                    let h = map.elevation(pos);
                    tiles[at] = kept(h);
                    h
                }
                NO_HEIGHT => None,
                h => Some(h),
            };
        }
        let mut tiles = Box::new([UNREAD; CHUNK_TILES]);
        let h = map.elevation(pos);
        tiles[at] = kept(h);
        held.insert(chunk, tiles);
        h
    }

    /// `chunk` as the far sight reads it ([`crate::far::summary`]), made
    /// once and held.
    pub fn far_summary(
        &self,
        map: &Map,
        chunk: ChunkPos,
        canopy_dm: i32,
    ) -> Option<crate::far::Summary> {
        let mut far = self
            .far
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *far.entry(chunk)
            .or_insert_with(|| crate::far::summary(map, chunk, canopy_dm))
    }

    /// A chunk's version: 0 while it is as the seed made it.
    #[must_use]
    pub fn version(&self, chunk: ChunkPos) -> Version {
        self.lock().versions.get(&chunk).copied().unwrap_or(0)
    }

    /// Notes that men changed `chunk` (an item taken or laid, a crop
    /// picked), now at `version`. Its trees are kept: no change of men
    /// touches a tree yet (see the module's doc).
    pub fn set_version(&self, chunk: ChunkPos, version: Version) {
        self.lock().versions.insert(chunk, version);
    }

    /// How many times the trees felled changed: the trunks, and the
    /// ways round them, are those of before while it holds.
    #[must_use]
    pub fn fellings(&self) -> u64 {
        self.lock().fellings
    }

    /// Sets the trees of the seed felled in `chunk` (D57, amended 27
    /// November 2026): as a tree falls, and as a world is loaded. A
    /// patch: the chunk's seed trees held stay, those felled are taken
    /// out of the standing ones, and its trunks and walkable pieces are
    /// worked out again; nothing is placed anew.
    pub fn set_felled(&self, chunk: ChunkPos, felled: &BTreeSet<TreeKey>) {
        let mut held = self.lock();
        if held.felled.get(&chunk).is_none_or(BTreeSet::is_empty) && felled.is_empty() {
            return;
        }
        if felled.is_empty() {
            held.felled.remove(&chunk);
        } else {
            held.felled.insert(chunk, felled.clone());
        }
        held.fellings += 1;
        let fellings = held.fellings;
        held.felled_at.insert(chunk, fellings);
        held.foots.remove(&chunk);
        if let Some(seed) = held.trees.get(&chunk).map(|p| Arc::clone(&p.seed)) {
            let placed = Placed::new(chunk, seed, held.felled.get(&chunk));
            held.trees.insert(chunk, placed);
        }
        let stale: Vec<(ChunkPos, u8)> = held
            .links
            .keys()
            .filter(|key| key.0 == chunk)
            .copied()
            .collect();
        for key in stale {
            held.links.remove(&key);
        }
    }

    /// The trees of `chunk` as the seed placed them, the felled ones
    /// too: what the plants and the bearers are placed from, so that a
    /// tree felled moves nothing else.
    #[must_use]
    pub fn seed_trees_in(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
    ) -> Arc<[Tree]> {
        self.placed(map, species, open, seed, chunk).seed
    }

    /// The trees standing in `chunk`: those held, or else placed now ([`trees::trees_in`]) and held, less those
    /// men felled ([`Ground::set_felled`]). The same trees
    /// either way; a hit copies nothing. Placed with the lock released:
    /// two readers missing the same chunk at once place the same trees,
    /// and the second only replaces the first.
    #[must_use]
    pub fn trees_in(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
    ) -> Arc<[Tree]> {
        self.placed(map, species, open, seed, chunk).trees
    }

    /// The tiles blocked by the trunks of `chunk`'s trees ([`Trunks`]):
    /// held with the trees, made when they are placed, and placed again
    /// with them.
    #[must_use]
    pub fn trunks_in(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
    ) -> Arc<Trunks> {
        self.placed(map, species, open, seed, chunk).trunks
    }

    /// The walkable pieces of `chunk` under the terrains of `mask` ([`Links`], [`walkable_mask`]): held, or else
    /// worked out now from the chunk's terrain and trunks, and held.
    #[must_use]
    pub fn links_in(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
        mask: u8,
    ) -> Arc<Links> {
        let key = (chunk, mask);
        let fellings = {
            let mut held = self.lock();
            if let Some(links) = held.links.get(&key) {
                return Arc::clone(links);
            }
            held.fellings
        };
        let trunks = self.trunks_in(map, species, open, seed, chunk);
        let links = Arc::new(Links::of(map, chunk, mask, &trunks));
        let mut held = self.lock();
        // A tree fell meanwhile: these may be of the trunks of before.
        if held.fellings == fellings {
            held.links.insert(key, Arc::clone(&links));
        }
        links
    }

    /// A lookup of the trunks tile by tile, for one walk's plan.
    #[must_use]
    pub fn trunks_at<'a>(
        &'a self,
        map: &'a Map,
        species: &'a [Species],
        open: &'a OpenGround,
        seed: u64,
    ) -> TrunkLookup<'a> {
        TrunkLookup {
            ground: self,
            map,
            species,
            open,
            seed,
            seen: RefCell::new(BTreeMap::new()),
            last: RefCell::new(None),
        }
    }

    /// The ground of `chunk` as a walk reads it ([`Foot`]): held, or else
    /// made now from the map's terrain and the chunk's trunks, and held.
    #[must_use]
    pub fn foot_in(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
    ) -> Arc<Foot> {
        let fellings = {
            let mut held = self.lock();
            if let Some(foot) = held.foots.get(&chunk) {
                return Arc::clone(foot);
            }
            held.fellings
        };
        let trunks = self.trunks_in(map, species, open, seed, chunk);
        let foot = Arc::new(Foot::of(map, chunk, &trunks));
        let mut held = self.lock();
        // A tree fell meanwhile: this may be of the trunks of before.
        if held.fellings == fellings {
            held.foots.insert(chunk, Arc::clone(&foot));
        }
        foot
    }

    /// A reading of the ground tile by tile for one walk's plan, under
    /// the cost rule `cost` ([`FootLookup`]): the chunks' [`Foot`]s.
    #[must_use]
    pub fn foot_at<'a>(
        &'a self,
        map: &'a Map,
        (species, open, seed): (&'a [Species], &'a OpenGround, u64),
        cost: impl Fn(Terrain) -> Option<u32>,
    ) -> FootLookup<'a> {
        let mut costs = [None; FOOT_CODES];
        let (mut barred, mut stands) = (0u32, 0u32);
        for terrain in Terrain::ALL {
            let walk = cost(terrain);
            let rank = u8::try_from(terrain.rank()).expect("six terrains");
            for code in [rank, rank | FOOT_TRUNK] {
                let bit = 1 << code;
                if walk.is_some() {
                    stands |= bit;
                } else {
                    barred |= bit;
                }
                if code & FOOT_TRUNK == 0 {
                    costs[usize::from(code)] = walk;
                }
            }
        }
        let cheapest = Terrain::ALL
            .iter()
            .filter_map(|t| cost(*t))
            .min()
            .unwrap_or(STRAIGHT_COST);
        FootLookup {
            trunks: self.trunks_at(map, species, open, seed),
            costs,
            barred,
            stands,
            cheapest,
            rule: Terrain::ALL.map(cost),
            seen: RefCell::new(BTreeMap::new()),
            last: RefCell::new(None),
        }
    }

    /// The answer kept of a search from `from` to `to` within `reach`
    /// tiles and `budget` tiles expanded under the cost rule `rule`
    /// (`Ways`), when no tree fell since in the chunks its square
    /// touches; `asker` counts who asked ([`Ground::ways_asked`]).
    #[must_use]
    pub fn way_kept(&self, key: WayKey, rule: &WayRule, asker: usize) -> Option<WayAnswer> {
        let mut ways = self.lock_ways();
        if let Some(asked) = ways.asked.get_mut(asker) {
            asked[0] += 1;
        }
        if ways.rule != *rule {
            return None;
        }
        let (stamp, answer) = ways.get(&key)?;
        let answer = answer.clone();
        drop(ways);
        if !self.unfelled_since(key, stamp) {
            return None;
        }
        if let Some(asked) = self.lock_ways().asked.get_mut(asker) {
            asked[1] += 1;
        }
        Some(answer)
    }

    /// Keeps `answer`, the search of `key` under `rule` over the ground
    /// of `fellings` (read before the search).
    pub fn keep_way(&self, key: WayKey, rule: &WayRule, fellings: u64, answer: WayAnswer) {
        let mut ways = self.lock_ways();
        if ways.rule != *rule {
            ways.rule = *rule;
            ways.slots.clear();
        }
        ways.keep(key, fellings, answer);
    }

    /// The searches asked of the kept answers and those answered, by
    /// asker: a measure for the vivarium (lesson 6 of the paths).
    #[must_use]
    pub fn ways_asked(&self) -> [[u64; 2]; WAY_ASKERS] {
        self.lock_ways().asked
    }

    /// Forgets the kept answers: the content changed.
    pub fn forget_ways(&self) {
        let mut ways = self.lock_ways();
        ways.slots.clear();
        ways.rule = [None; 6];
    }

    /// Whether no tree fell, since the count of fellings was `stamp`, in
    /// a chunk the square of `key` touches.
    fn unfelled_since(&self, key: WayKey, stamp: u64) -> bool {
        let held = self.lock();
        if held.fellings == stamp {
            return true;
        }
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk side");
        let reach = key.reach.saturating_abs();
        let span = |a: i32| {
            a.saturating_sub(reach).div_euclid(side)..=a.saturating_add(reach).div_euclid(side)
        };
        span(key.from.y).all(|cy| {
            span(key.from.x).all(|cx| {
                held.felled_at
                    .get(&ChunkPos::new(cx, cy))
                    .is_none_or(|&at| at <= stamp)
            })
        })
    }

    fn lock_ways(&self) -> std::sync::MutexGuard<'_, Ways> {
        // Every change here is one insert or a clearing.
        self.ways
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `chunk`'s trees and trunks: held, or else placed now and held.
    fn placed(
        &self,
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        seed: u64,
        chunk: ChunkPos,
    ) -> Placed {
        if let Some(placed) = self.lock().trees.get(&chunk).cloned() {
            return placed;
        }
        let seed_trees: Arc<[Tree]> = trees::trees_in(map, species, open, seed, chunk).into();
        let mut held = self.lock();
        let placed = Placed::new(chunk, seed_trees, held.felled.get(&chunk));
        held.trees.insert(chunk, placed.clone());
        held.trees_placed += 1;
        placed
    }

    /// The trees and plants of `chunk` bearing a crop: held, or else
    /// placed now by `place` and held. A gathering asks which plant it is
    /// at each start, and a meadow holds thousands.
    pub fn bearers_in(&self, chunk: ChunkPos, place: impl FnOnce() -> Bearers) -> Arc<Bearers> {
        if let Some(bearers) = self.lock().bearers.get(&chunk) {
            return Arc::clone(bearers);
        }
        let bearers = Arc::new(place());
        let mut held = self.lock();
        held.bearers.insert(chunk, Arc::clone(&bearers));
        held.bearers_placed += 1;
        bearers
    }

    /// How many times a chunk's bearers were placed, in all, by every
    /// thread: the chunks placed, plus the few two threads placed at once.
    #[must_use]
    pub fn bearers_placed(&self) -> u64 {
        self.lock().bearers_placed
    }

    /// Holds the trees, rocks and bearers of up to `chunks` chunks from
    /// now on, if that is more than it does ([`Lru::widen`]): the helpers
    /// placing ahead ([`crate::ahead`]) fill the caches with the land
    /// around the bodies, which on the vivarium's world exceeds the four
    /// views they were sized for, and a chunk's bearers read the trees of
    /// the nine chunks around it: forgotten, they would only be placed
    /// again, by the helper and by the simulation thread alike.
    pub fn widen(&self, chunks: usize) {
        let mut held = self.lock();
        held.trees.widen(chunks);
        held.links.widen(chunks);
        held.foots.widen(chunks);
        held.rocks.widen(chunks);
        held.bearers.widen(chunks);
        held.naturals.widen(chunks);
    }

    /// The things the ground drops in `chunk`, taken or not
    /// ([`crate::items::natural_spots`]), drawn now by `draw` if they are
    /// not held: drawn from the map, the seed and the content's spawn
    /// rules, so held by chunk alone (lesson 3, 7 December 2026).
    pub fn naturals_in(
        &self,
        chunk: ChunkPos,
        draw: impl FnOnce() -> Vec<crate::items::Spot>,
    ) -> Arc<[crate::items::Spot]> {
        if let Some(spots) = self.lock().naturals.get(&chunk) {
            return Arc::clone(spots);
        }
        let spots: Arc<[crate::items::Spot]> = draw().into();
        self.lock().naturals.insert(chunk, Arc::clone(&spots));
        spots
    }

    /// Lets go the things the ground drops, drawn under other spawn rules
    /// ([`World::take_content`](crate::World::take_content)).
    pub fn forget_naturals(&self) {
        let mut held = self.lock();
        let capacity = held.naturals.capacity();
        held.naturals = Lru::new(capacity);
    }

    /// Are `chunk`'s bearers held? Does not count as a use: a helper
    /// placing ahead asks before it places ([`crate::ahead`]).
    #[must_use]
    pub fn holds_bearers(&self, chunk: ChunkPos) -> bool {
        self.lock().bearers.contains(&chunk)
    }

    /// The rock under each tile of `chunk`, row by row
    /// ([`Geology::rocks_in`]): held, or else worked out now and held.
    /// `None` on a map without rock under its ground (made by the first
    /// generator, or filled) and for a chunk off the map.
    #[must_use]
    pub fn rocks_in(
        &self,
        map: &Map,
        geology: &Geology,
        seed: u64,
        chunk: ChunkPos,
    ) -> Option<Arc<[Rock]>> {
        if !map.has_geology() || !map.has_chunk(chunk) {
            return None;
        }
        if let Some(rocks) = self.lock().rocks.get(&chunk) {
            return Some(Arc::clone(rocks));
        }
        let rocks: Arc<[Rock]> = geology.rocks_in(seed, chunk, map.origin()).into();
        self.lock().rocks.insert(chunk, Arc::clone(&rocks));
        Some(rocks)
    }

    /// Are `chunk`'s trees held? Does not count as a use.
    #[must_use]
    pub fn holds_trees(&self, chunk: ChunkPos) -> bool {
        self.lock().trees.contains(&chunk)
    }

    /// How many chunks' trees are held.
    #[must_use]
    pub fn trees_held(&self) -> usize {
        self.lock().trees.len()
    }

    /// How many times a chunk's trees were placed, in all, by every
    /// thread (those taken from bytes not counted).
    #[must_use]
    pub fn trees_placed(&self) -> u64 {
        self.lock().trees_placed
    }

    /// The trees of the chunks held (as the seed placed them) and the
    /// bearers held, as bytes [`Ground::take_bytes`] reads back
    /// (D51, amended 25 November 2026): both are a pure function of the
    /// map, the seed and the content's kinds, so the vivarium keeps them
    /// on disk between runs of the same world and content, as it keeps
    /// its land. A magic and layout version, the bearers' kinds named
    /// once, each chunk's trees then each chunk's bearers in the order of
    /// their chunks, a checksum.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        use crate::land::{put_chunk, put_u32};
        let held = self.lock();
        let mut kinds: BTreeMap<&str, u16> = BTreeMap::new();
        for bearers in held.bearers.iter().map(|(_, b)| b) {
            for i in 0..bearers.len() {
                let next = u16::try_from(kinds.len()).expect("few kinds");
                kinds.entry(&**bearers.kind(i)).or_insert(next);
            }
        }
        let mut out = GROUND_MAGIC.to_vec();
        let mut names: Vec<(&str, u16)> = kinds.iter().map(|(k, i)| (*k, *i)).collect();
        names.sort_unstable_by_key(|&(_, i)| i);
        put_u32(&mut out, names.len());
        for (name, _) in names {
            put_u32(&mut out, name.len());
            out.extend_from_slice(name.as_bytes());
        }
        let seeded: Vec<(ChunkPos, &Placed)> = held
            .trees
            .iter()
            .map(|(chunk, placed)| (*chunk, placed))
            .collect();
        put_u32(&mut out, seeded.len());
        for (chunk, placed) in seeded {
            put_chunk(&mut out, chunk);
            put_u32(&mut out, placed.seed.len());
            for tree in placed.seed.iter() {
                out.extend_from_slice(&tree.at.x.to_le_bytes());
                out.extend_from_slice(&tree.at.y.to_le_bytes());
                let species = u16::try_from(tree.species).expect("few kinds of tree");
                out.extend_from_slice(&species.to_le_bytes());
                out.extend_from_slice(&tree.key.bits().to_le_bytes());
            }
        }
        put_u32(&mut out, held.bearers.len());
        for (&chunk, bearers) in held.bearers.iter() {
            put_chunk(&mut out, chunk);
            put_u32(&mut out, bearers.len());
            for i in 0..bearers.len() {
                let at = bearers.at(i);
                match bearers.source(i) {
                    Source::Tree(key) => {
                        out.push(0);
                        out.extend_from_slice(&key.bits().to_le_bytes());
                        out.extend_from_slice(&[0, 0]);
                    }
                    Source::Plant(key) => {
                        out.push(1);
                        out.extend_from_slice(&key.x_mm.to_le_bytes());
                        out.extend_from_slice(&key.y_mm.to_le_bytes());
                    }
                }
                out.extend_from_slice(&at.x.to_le_bytes());
                out.extend_from_slice(&at.y.to_le_bytes());
                out.extend_from_slice(&kinds[&**bearers.kind(i)].to_le_bytes());
            }
        }
        let sum = crate::land::checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        out
    }

    /// Takes the trees and bearers of `bytes` ([`Ground::to_bytes`] of a
    /// ground of the same map, seed and content, placed by the same code)
    /// not held yet, as if placed here, once every chunk held here is
    /// found the same as the bytes' (the check of D51, amended 25 November
    /// 2026: [`crate::ahead::Placing::take_ground_bytes`] places a few of
    /// them first). A tree's trunks are worked out again from its trees.
    ///
    /// # Errors
    ///
    /// Taking nothing: [`Refused::Unreadable`] for bytes damaged, of
    /// another layout, or naming a kind of tree beyond the `species`
    /// count; [`Refused::Differs`] when a chunk held here is not the
    /// bytes'.
    pub fn take_bytes(&self, bytes: &[u8], species: usize) -> Result<Taken<2>, Refused> {
        let read = read_ground(bytes, species).ok_or(Refused::Unreadable)?;
        self.take_read(read)
    }

    /// [`Ground::take_bytes`], the bytes read.
    pub(crate) fn take_read(&self, (trees, bearers): GroundRead) -> Result<Taken<2>, Refused> {
        let mut held = self.lock();
        let mut out = Taken {
            taken: [0; 2],
            kept: [trees.len(), bearers.len()],
            compared: 0,
        };
        for (chunk, trees) in &trees {
            if let Some(mine) = held.trees.get(chunk) {
                if *mine.seed != **trees {
                    return Err(Refused::Differs(*chunk));
                }
                out.compared += 1;
            }
        }
        for (chunk, bearers) in &bearers {
            if let Some(mine) = held.bearers.get(chunk) {
                if **mine != *bearers {
                    return Err(Refused::Differs(*chunk));
                }
                out.compared += 1;
            }
        }
        for (chunk, trees) in trees {
            if !held.trees.contains(&chunk) {
                let placed = Placed::new(chunk, trees.into(), held.felled.get(&chunk));
                held.trees.insert(chunk, placed);
                out.taken[0] += 1;
            }
        }
        for (chunk, bearers) in bearers {
            if !held.bearers.contains(&chunk) {
                held.bearers.insert(chunk, Arc::new(bearers));
                out.taken[1] += 1;
            }
        }
        Ok(out)
    }

    /// How many chunks of trees and of bearers are held now.
    #[must_use]
    pub fn ground_held(&self) -> [usize; 2] {
        let held = self.lock();
        [held.trees.len(), held.bearers.len()]
    }

    /// What grows with men's changes, never with the land visited: the
    /// trees felled and the chunks changed (a measure: the vivarium's
    /// inventory, [`crate::inventory`]). The rest is held by chunk, the
    /// least recently used out first.
    pub(crate) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        let held = self.lock();
        inv.add("world/ground_cache/felled", held.felled.len());
        inv.add("world/ground_cache/versions", held.versions.len());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        // A reader that panicked while holding the lock left nothing half
        // written: every change here is one insert.
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The first bytes of a ground kept as bytes ([`Ground::to_bytes`]), with
/// the layout's version.
const GROUND_MAGIC: &[u8; 8] = b"SOULGRD1";

/// Chunks of trees and of bearers read from bytes.
pub(crate) type GroundRead = (Vec<(ChunkPos, Vec<Tree>)>, Vec<(ChunkPos, Bearers)>);

/// The trees and bearers of `bytes`, read whole, or `None`.
pub(crate) fn read_ground(bytes: &[u8], species: usize) -> Option<GroundRead> {
    use crate::land::{Reader, checksum};
    let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(8)?)?;
    if checksum(body) != u64::from_le_bytes(sum.try_into().ok()?) {
        return None;
    }
    let mut r = Reader(body);
    if r.take(GROUND_MAGIC.len())? != GROUND_MAGIC {
        return None;
    }
    let mut kinds: Vec<Arc<str>> = Vec::new();
    for _ in 0..r.count(4)? {
        let n = usize::try_from(r.u32()?).ok()?;
        kinds.push(Arc::from(std::str::from_utf8(r.take(n)?).ok()?));
    }
    let mut trees = Vec::new();
    for _ in 0..r.count(12)? {
        let chunk = r.chunk()?;
        let mut these = Vec::new();
        for _ in 0..r.count(12)? {
            let at = FinePos::new(r.i32()?, r.i32()?);
            let kind = usize::from(r.u16()?);
            let key = TreeKey::from_bits(r.u16()?)?;
            if kind >= species {
                return None;
            }
            these.push(Tree {
                at,
                species: kind,
                key,
            });
        }
        trees.push((chunk, these));
    }
    let mut bearers = Vec::new();
    for _ in 0..r.count(12)? {
        let chunk = r.chunk()?;
        let mut these = Vec::new();
        for _ in 0..r.count(15)? {
            let source = match (r.u8()?, r.u16()?, r.u16()?) {
                (0, bits, 0) => Source::Tree(TreeKey::from_bits(bits)?),
                (1, x_mm, y_mm) => Source::Plant(PlantKey { x_mm, y_mm }),
                _ => return None,
            };
            let at = FinePos::new(r.i32()?, r.i32()?);
            let kind = Arc::clone(kinds.get(usize::from(r.u16()?))?);
            these.push(Bearer { source, at, kind });
        }
        // Held narrow: its trees, then its plants each at its key, as
        // the world places them; bytes not so made are refused.
        bearers.push((chunk, Bearers::of_list(chunk, these)?));
    }
    r.0.is_empty().then_some((trees, bearers))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;

    /// The kinds of tree of the repository's `content/species.ron`.
    const SPECIES: &str = include_str!("../../../content/species.ron");

    /// The open biomes' trees: the valley has no biome, so the
    /// placeholders will do.
    fn open() -> OpenGround {
        OpenGround::default()
    }

    /// A small valley with the repository's kinds of tree.
    fn valley() -> (Map, Vec<Species>) {
        let species: Vec<Species> = ron::from_str(SPECIES).expect("species.ron parses");
        assert!(!species.is_empty(), "the content has trees");
        (Map::valley(256, 256, 3), species)
    }

    /// The chunks of a small valley that hold trees, a dozen of them.
    fn wooded(map: &Map, species: &[Species]) -> Vec<ChunkPos> {
        let side = i32::try_from(map.width() / CHUNK_SIZE).expect("small");
        let chunks: Vec<ChunkPos> = (0..side)
            .flat_map(|y| (0..side).map(move |x| ChunkPos::new(x, y)))
            .filter(|&chunk| !trees::trees_in(map, species, &open(), SEED, chunk).is_empty())
            .take(12)
            .collect();
        assert_eq!(chunks.len(), 12, "a wooded valley");
        chunks
    }

    /// The valley's seed.
    const SEED: u64 = 3;

    #[test]
    fn a_hit_gives_the_same_trees_as_a_fresh_placing_and_copies_nothing() {
        let (map, species) = valley();
        let ground = Ground::default();
        let chunks = wooded(&map, &species);
        for &chunk in &chunks {
            let fresh = trees::trees_in(&map, &species, &open(), SEED, chunk);
            assert!(!ground.holds_trees(chunk));
            let placed = ground.trees_in(&map, &species, &open(), SEED, chunk);
            assert_eq!(&*placed, &fresh[..], "a miss places the trees");
            assert!(ground.holds_trees(chunk));
            let again = ground.trees_in(&map, &species, &open(), SEED, chunk);
            assert!(Arc::ptr_eq(&placed, &again), "a hit shares the same trees");
        }
        assert_eq!(ground.trees_held(), chunks.len());
    }

    #[test]
    fn the_bound_forgets_the_least_recently_asked_and_forgetting_changes_nothing() {
        let (map, species) = valley();
        let ground = Ground::new(4);
        let chunks = wooded(&map, &species);
        let first: Vec<Arc<[Tree]>> = chunks
            .iter()
            .map(|&chunk| {
                let trees = ground.trees_in(&map, &species, &open(), SEED, chunk);
                assert!(ground.trees_held() <= 4, "bounded");
                trees
            })
            .collect();
        assert!(!ground.holds_trees(chunks[0]), "the first was forgotten");
        assert!(ground.holds_trees(chunks[11]), "the last is held");
        // Asked again in the same order, each chunk has been forgotten
        // (each placing drops the next to be asked): placed again, the
        // same trees in another allocation. Asked once more at once, held.
        for (&chunk, trees) in chunks.iter().zip(&first) {
            assert!(!ground.holds_trees(chunk), "forgotten");
            let again = ground.trees_in(&map, &species, &open(), SEED, chunk);
            assert_eq!(again, *trees, "{chunk:?} placed again, the same");
            assert!(!Arc::ptr_eq(&again, trees), "placed anew");
            assert!(Arc::ptr_eq(
                &ground.trees_in(&map, &species, &open(), SEED, chunk),
                &again
            ));
        }
    }

    #[test]
    fn a_change_bumps_the_version_and_keeps_the_trees_placed() {
        let (map, species) = valley();
        let ground = Ground::default();
        let chunk = wooded(&map, &species)[0];
        assert_eq!(ground.version(chunk), 0);
        let before = ground.trees_in(&map, &species, &open(), SEED, chunk);
        let links = ground.links_in(&map, &species, &open(), SEED, chunk, 1);
        assert_eq!(ground.trees_placed(), 1);
        // An item laid, lifted or picked: the version moves, the trees,
        // trunks and walkable pieces stay as placed (D51, amended 25
        // November 2026): such a change touches no tree.
        ground.set_version(chunk, 1);
        assert_eq!(ground.version(chunk), 1);
        assert!(ground.holds_trees(chunk), "kept across the change");
        let after = ground.trees_in(&map, &species, &open(), SEED, chunk);
        assert!(Arc::ptr_eq(&before, &after), "not placed again");
        assert!(Arc::ptr_eq(
            &links,
            &ground.links_in(&map, &species, &open(), SEED, chunk, 1)
        ));
        assert_eq!(ground.trees_placed(), 1, "placed once");
        assert_eq!(ground.trees_held(), 1, "one entry a chunk");
        ground.set_version(chunk, 2);
        assert_eq!(ground.version(chunk), 2);
        // Another chunk keeps its own version.
        let other = ChunkPos::new(chunk.x + 1, chunk.y);
        assert_eq!(ground.version(other), 0);
    }

    #[test]
    fn a_felled_tree_is_taken_out_of_the_trees_held_never_placed_anew() {
        let (map, species) = valley();
        let chunk = wooded(&map, &species)[0];
        let ground = Ground::default();
        let before = ground.trees_in(&map, &species, &open(), SEED, chunk);
        let bytes = ground.to_bytes();
        let tree = *before
            .iter()
            .find(|t| t.at.tile().chunk() == chunk)
            .expect("a trunk in the chunk");
        // The tile of a tree standing alone on it, to see it freed.
        let alone = before
            .iter()
            .filter(|t| t.at.tile() == tree.at.tile())
            .count()
            == 1;
        let links = ground.links_in(&map, &species, &open(), SEED, chunk, 1);
        assert!(
            ground
                .trunks_in(&map, &species, &open(), SEED, chunk)
                .blocks(tree.at.tile())
        );
        // It falls: a patch over the trees held.
        let felled: BTreeSet<TreeKey> = [tree.key].into();
        ground.set_felled(chunk, &felled);
        let after = ground.trees_in(&map, &species, &open(), SEED, chunk);
        assert_eq!(after.len(), before.len() - 1);
        assert!(after.iter().all(|t| t.key != tree.key));
        assert!(before.iter().filter(|t| t.key != tree.key).eq(after.iter()));
        assert_eq!(ground.trees_placed(), 1, "never a new placing");
        // Its trunk blocks its tile no more, and the walkable pieces are
        // worked out again.
        let trunks = ground.trunks_in(&map, &species, &open(), SEED, chunk);
        assert_eq!(trunks.blocks(tree.at.tile()), !alone);
        assert_eq!(*trunks, Trunks::of(chunk, &after));
        let again = ground.links_in(&map, &species, &open(), SEED, chunk, 1);
        assert!(!Arc::ptr_eq(&links, &again), "worked out again");
        // The seed's trees stay, for the plants and the bearers, and are
        // what is kept on disk.
        let seed = ground.seed_trees_in(&map, &species, &open(), SEED, chunk);
        assert!(Arc::ptr_eq(&seed, &before));
        assert_eq!(ground.to_bytes(), bytes);
        // Forgotten and placed again, the chunk still lacks it.
        let small = Ground::new(1);
        small.set_felled(chunk, &felled);
        let other = wooded(&map, &species)[1];
        for _ in 0..2 {
            let trees = small.trees_in(&map, &species, &open(), SEED, chunk);
            assert_eq!(*trees, *after);
            let _ = small.trees_in(&map, &species, &open(), SEED, other);
            assert!(!small.holds_trees(chunk));
        }
        // Trees taken from bytes are the seed's, the felled laid over.
        let fresh = Ground::default();
        fresh.set_felled(chunk, &felled);
        fresh
            .take_bytes(&bytes, species.len())
            .expect("the seed's trees");
        assert_eq!(
            *fresh.trees_in(&map, &species, &open(), SEED, chunk),
            *after
        );
        assert_eq!(fresh.trees_placed(), 0);
        // No tree felled any more (a world loaded anew): all stand.
        ground.set_felled(chunk, &BTreeSet::new());
        assert_eq!(
            *ground.trees_in(&map, &species, &open(), SEED, chunk),
            *before
        );
    }

    #[test]
    fn the_bound_is_four_views_with_their_rim() {
        assert_eq!(TREE_CACHE_CHUNKS, 4 * 21 * 21);
        let empty = Map::filled(64, 64, Terrain::Grass);
        let ground = Ground::default();
        let (_, species) = valley();
        let none = ground.trees_in(&empty, &species, &open(), SEED, ChunkPos::new(0, 0));
        assert!(none.is_empty(), "no woods, no trees");
        assert!(
            ground.holds_trees(ChunkPos::new(0, 0)),
            "an empty chunk is held too"
        );
    }
    #[test]
    fn the_trunks_are_the_tiles_of_the_trees_and_survive_eviction() {
        let (map, species) = valley();
        let ground = Ground::new(4);
        let chunks = wooded(&map, &species);
        let first: Vec<Arc<Trunks>> = chunks
            .iter()
            .map(|&chunk| {
                let trunks = ground.trunks_in(&map, &species, &open(), SEED, chunk);
                let trees = trees::trees_in(&map, &species, &open(), SEED, chunk);
                let tiles: std::collections::BTreeSet<Pos> =
                    trees.iter().map(|t| t.at.tile()).collect();
                let origin = chunk.origin();
                let side = i32::try_from(CHUNK_SIZE).expect("small");
                for y in origin.y..origin.y + side {
                    for x in origin.x..origin.x + side {
                        let p = Pos::new(x, y);
                        assert_eq!(trunks.blocks(p), tiles.contains(&p), "{p:?}");
                    }
                }
                assert_eq!(trunks.count() as usize, tiles.len());
                assert!(trunks.count() > 0, "a wooded chunk");
                trunks
            })
            .collect();
        assert_eq!(std::mem::size_of::<Trunks>(), 128, "a bit a tile");
        // The first chunks were forgotten with their trees: made again,
        // the same.
        assert!(!ground.holds_trees(chunks[0]));
        for (&chunk, trunks) in chunks.iter().zip(&first) {
            let again = ground.trunks_in(&map, &species, &open(), SEED, chunk);
            assert_eq!(*again, **trunks);
            assert!(ground.holds_trees(chunk), "held with the trees");
        }
        // A changed chunk keeps its trunks with its trees.
        let chunk = chunks[11];
        let before = ground.trunks_in(&map, &species, &open(), SEED, chunk);
        ground.set_version(chunk, 1);
        let after = ground.trunks_in(&map, &species, &open(), SEED, chunk);
        assert!(Arc::ptr_eq(&before, &after), "kept, nothing felled yet");
        // A lookup reads the same bits, and nothing off the map.
        let open = open();
        let lookup = ground.trunks_at(&map, &species, &open, SEED);
        let origin = chunk.origin();
        for y in origin.y..origin.y + 32 {
            for x in origin.x..origin.x + 32 {
                let p = Pos::new(x, y);
                assert_eq!(lookup.blocks(p), after.blocks(p));
            }
        }
        assert!(!lookup.blocks(Pos::new(-1, 5)));
    }
}
