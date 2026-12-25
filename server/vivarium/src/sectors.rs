//! The grid of sectors measured (D75, lot 1 of the perception by
//! sectors, 25 December 2026): at each season's end, what the world's
//! grid ([`sim::sectors`]) says grows in a sample of sectors against the
//! same counted thing by thing, with what the grid did, what it holds and
//! what it cost. The two must be equal: any difference is a bug, told in
//! the block and on the standard error, never tolerated.
//!
//! - **The sample**: the sectors of the three sizes each living body
//!   stands in (the chunk of 32 tiles, the 128 and the 512 around it),
//!   each once: where men are is where the chunks' versions move.
//! - **The exact count**: each chunk of a sector read from the land as
//!   placed, one thing at a time: its standing trees by species, each of
//!   its placed plants by kind.
//!
//! It changes nothing in the run: the grid is read by no mind, and what
//! it counts is a pure function of the world.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use serde_json::{Value, json};
use sim::World;
use sim::map::ChunkPos;
use sim::sectors::{KindId, LEVELS, Sector, Tally};

/// The differences told one by one at most, a season.
const TOLD: usize = 5;

/// One measure taken at a season's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// The journées elapsed by then.
    pub day: u64,
    /// The sectors of the sample, by size (32, 128, 512 tiles).
    pub sampled: [u64; 3],
    /// The chunks of the sample on the map, each counted once.
    pub chunks: u64,
    /// The trees and plants growing in those chunks.
    pub things: u64,
    /// The most kinds a chunk of the sample holds, and a 512-tile sector.
    pub most_kinds: [u64; 2],
    /// The sectors of the sample whose counts differ from the exact
    /// count: 0, or a bug.
    pub differing: u64,
    /// The first of them, told.
    pub differences: Vec<String>,
    /// What the grid did since the run's start.
    pub tally: Tally,
    /// The sectors the grid holds counted, by size, and their bytes.
    pub held: ([u64; 3], u64),
    /// Placing the sample's land where it was not yet, reading the
    /// sample from the grid, counting it thing by thing: nanoseconds.
    pub nanos: [u64; 3],
}

/// The measures of a run, the first season's end first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SectorsProbe {
    /// The kinds the grid has registered.
    pub kinds: u64,
    /// Each measure taken.
    pub taken: Vec<Taken>,
}

/// What grows in `chunk`, read thing by thing, by registered kind.
fn exact(world: &World, chunk: ChunkPos) -> BTreeMap<KindId, u64> {
    let kinds = world.sector_grid().kinds();
    let mut tally = BTreeMap::new();
    if !world.map().has_chunk(chunk) {
        return tally;
    }
    let mut trees: BTreeMap<usize, u64> = BTreeMap::new();
    for tree in world.trees_in(chunk).iter() {
        *trees.entry(tree.species).or_insert(0) += 1;
    }
    for (species, n) in trees {
        let name = format!("tree/{}", world.tree_kind_name(species).unwrap_or("?"));
        if let Some(kind) = kinds.id_of(&name) {
            tally.insert(kind, n);
        }
    }
    let bearers = world.bearers_in(chunk);
    let mut plants: BTreeMap<&str, u64> = BTreeMap::new();
    for i in 0..bearers.len() {
        if matches!(bearers.source(i), sim::crops::Source::Plant(_)) {
            *plants.entry(bearers.kind(i)).or_insert(0) += 1;
        }
    }
    for (id, n) in plants {
        if let Some(kind) = kinds.id_of(&format!("plant/{id}")) {
            tally.insert(kind, n);
        }
    }
    tally
}

fn since(from: Instant) -> u64 {
    u64::try_from(from.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

impl SectorsProbe {
    /// A season ended at journée `day`: the sample read from the grid and
    /// counted thing by thing.
    pub fn season_ended(&mut self, world: &World, day: u64) {
        let len = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        self.kinds = len(world.sector_grid().kinds().len());
        let sample: BTreeSet<Sector> = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0)
            .flat_map(|b| LEVELS.map(|level| Sector::at(level, b.pos())))
            .collect();
        let chunks: BTreeSet<ChunkPos> = sample
            .iter()
            .flat_map(|s| s.chunks())
            .filter(|&c| world.map().has_chunk(c))
            .collect();
        // The land placed first, so that the grid's own cost is read
        // apart from the placing it reuses.
        let from = Instant::now();
        for &chunk in &chunks {
            let _ = (world.trees_in(chunk), world.bearers_in(chunk));
        }
        let placing = since(from);
        let from = Instant::now();
        let grid: Vec<_> = sample.iter().map(|&s| world.sector_holds(s)).collect();
        let reading = since(from);
        let from = Instant::now();
        let by_chunk: BTreeMap<ChunkPos, BTreeMap<KindId, u64>> =
            chunks.iter().map(|&c| (c, exact(world, c))).collect();
        let mut taken = Taken {
            day,
            sampled: [0; 3],
            chunks: len(chunks.len()),
            things: by_chunk.values().flat_map(BTreeMap::values).sum(),
            most_kinds: [0; 2],
            differing: 0,
            differences: Vec::new(),
            tally: Tally::default(),
            held: ([0; 3], 0),
            nanos: [0; 3],
        };
        for (&sector, held) in sample.iter().zip(&grid) {
            let mut counted: BTreeMap<KindId, u64> = BTreeMap::new();
            for chunk in sector.chunks() {
                for (&kind, &n) in by_chunk.get(&chunk).into_iter().flatten() {
                    *counted.entry(kind).or_insert(0) += n;
                }
            }
            let said: BTreeMap<KindId, u64> = held.iter().map(|(k, n)| (k, u64::from(n))).collect();
            let level = sector.level.index();
            taken.sampled[level] += 1;
            if level != 1 {
                let most = &mut taken.most_kinds[level / 2];
                *most = (*most).max(len(counted.len()));
            }
            if said != counted {
                taken.differing += 1;
                if taken.differences.len() < TOLD {
                    taken.differences.push(format!(
                        "{sector:?}: the grid {said:?}, the exact count {counted:?}"
                    ));
                }
            }
        }
        taken.nanos = [placing, reading, since(from)];
        taken.tally = world.sector_grid().tally();
        taken.held = world.sector_grid().held();
        if taken.differing > 0 {
            eprintln!(
                "BUG, sectors at journée {day}: {} of {} sectors differ from the exact count: {:?}",
                taken.differing,
                sample.len(),
                taken.differences
            );
        }
        self.taken.push(taken);
    }

    /// The `sectors` block: the kinds registered, and each season's
    /// measure.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::float_arithmetic,
        reason = "a measure in seconds for the reader, never the simulation"
    )]
    pub fn json(&self) -> Value {
        let s = |ns: u64| ns as f64 / 1e9;
        json!({
            "sides_tiles": LEVELS.map(sim::sectors::Level::tiles),
            "kinds": self.kinds,
            "differing": self.taken.iter().map(|t| t.differing).sum::<u64>(),
            "seasons": self.taken.iter().map(|t| json!({
                "day": t.day,
                "sampled": t.sampled,
                "chunks": t.chunks,
                "things": t.things,
                "most_kinds": {"chunk": t.most_kinds[0], "vast": t.most_kinds[1]},
                "differing": t.differing,
                "differences": t.differences,
                "read": t.tally.read,
                "computed": t.tally.computed,
                "recomputed": t.tally.recomputed,
                "held": t.held.0,
                "bytes": t.held.1,
                "seconds": {
                    "placing": s(t.nanos[0]),
                    "grid": s(t.nanos[1]),
                    "exact": s(t.nanos[2]),
                },
            })).collect::<Vec<_>>(),
        })
    }
}
