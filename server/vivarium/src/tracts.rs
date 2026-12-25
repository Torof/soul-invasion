//! The memory of tracts measured (D76, lot 2 of the perception, 25
//! December 2026): at each season's end, what each living mind keeps of
//! its land by tracts (`sim::brain`'s tracts: squares of eight places,
//! filled by what its eye reads, read by no choice yet).
//!
//! - **How many** tracts each holds, walked and only glimpsed, the bytes
//!   they take, and how sure they still are by the law of time.
//! - **What they stood for when seen**: the kilojoules on the plants of
//!   each tract at the noon of the journée it was last seen, untouched,
//!   from the land's food by cells ([`crate::land_food`]): a cell's
//!   kilojoules by the tract's share of its surface (an approximation,
//!   named: the rich woods are tighter than a cell). The world's truth,
//!   for the measure only: no mind is given it.
//! - **Stale**: the tracts whose cell bears nothing at the noon of the
//!   measure.
//! - **The share of the tribe's knowledge**: of the tracts any living of
//!   its tribe holds, those it holds.
//!
//! It changes nothing in the run: the minds are read, never written.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::{Brains, TractKey};
use sim::content::Content;
use sim::{BodyId, World};

use crate::land_food::{GRID_TILES, LandFood};

/// One mind's tracts at a season's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// Whose.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The bytes its tracts take.
    pub bytes: u64,
    /// Its tracts walked, and only glimpsed.
    pub tracts: [u64; 2],
    /// The trees and plants its eye read in them.
    pub plants: u64,
    /// How sure they still are, per mille, their mean.
    pub sure: u64,
    /// Of its tribe's tracts, those it holds, per mille.
    pub share: u64,
    /// The kilojoules they stood for when seen ([`TractsProbe::finish`]).
    pub seen_kj: u64,
    /// Those whose cell bears nothing at the measure's noon.
    pub stale: u64,
    /// Each tract and the journée it was last seen, from 0.
    seen: Vec<(TractKey, u64)>,
}

/// The measures of a run, the first season's end first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TractsProbe {
    /// The side of a tract, in tiles.
    pub side: u32,
    /// Each season's end: the journées elapsed, the tracts each tribe's
    /// living hold together, each mind.
    pub taken: Vec<(u64, [u64; 2], Vec<Held>)>,
}

impl TractsProbe {
    /// A season ended after `day` journées.
    pub fn season_ended(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        day: u64,
        tribe_of: impl Fn(BodyId) -> u8,
    ) {
        let squares = u32::try_from(sim::brain::TRACT_SQUARES).unwrap_or(1);
        self.side = content.needs.thought.place_tiles * squares;
        let mut known: [BTreeSet<TractKey>; 2] = [BTreeSet::new(), BTreeSet::new()];
        let mut minds = Vec::new();
        for (body, bytes, tracts) in brains.tracts_held(world, content) {
            let tribe = tribe_of(body);
            let n = u64::try_from(tracts.len()).unwrap_or(u64::MAX);
            let walked = u64::try_from(tracts.iter().filter(|t| t.walked).count()).unwrap_or(0);
            known[usize::from(tribe.min(1))].extend(tracts.iter().map(|t| t.key));
            minds.push(Held {
                body,
                tribe,
                bytes,
                tracts: [walked, n - walked],
                plants: tracts.iter().map(|t| t.plants).sum(),
                sure: tracts.iter().map(|t| t.sure).sum::<u64>() / n.max(1),
                share: 0,
                seen_kj: 0,
                stale: 0,
                seen: tracts.iter().map(|t| (t.key, t.seen_day)).collect(),
            });
        }
        let known = known.map(|k| u64::try_from(k.len()).unwrap_or(u64::MAX));
        for mind in &mut minds {
            let of = known[usize::from(mind.tribe.min(1))].max(1);
            mind.share = (mind.tracts[0] + mind.tracts[1]) * 1000 / of;
        }
        self.taken.push((day, known, minds));
    }

    /// After the run, with the land's food by cells: what each mind's
    /// tracts stood for when seen, and those stale at the measure.
    pub fn finish(&mut self, land: &LandFood) {
        let cells: BTreeMap<(u32, u32), usize> = land
            .grid_cells
            .iter()
            .enumerate()
            .map(|(i, &cell)| (cell, i))
            .collect();
        let Some(last) = land.grid_days.len().checked_sub(1) else {
            return;
        };
        let side = u64::from(self.side.max(1));
        let grid = u64::from(GRID_TILES);
        // The kilojoules of the cell of `key` at the noon of the journée
        // `day` (from 0), the last noon measured past the run's end.
        let cell_kj = |key: TractKey, day: u64| -> u64 {
            let at = |v: i32| u32::try_from(u64::try_from(v).unwrap_or(0) * side / grid).ok();
            let (Some(column), Some(row)) = (at(key.0), at(key.1)) else {
                return 0;
            };
            let noon = usize::try_from(day).unwrap_or(last).min(last);
            cells
                .get(&(column, row))
                .map_or(0, |&i| land.grid_days[noon][i])
        };
        for (day, _, minds) in &mut self.taken {
            for mind in minds {
                for &(key, seen) in &mind.seen {
                    mind.seen_kj += cell_kj(key, seen) * side * side / (grid * grid);
                    mind.stale += u64::from(cell_kj(key, day.saturating_sub(1)) == 0);
                }
            }
        }
    }

    /// Its block of the data file.
    #[must_use]
    pub fn json(&self) -> Value {
        // The median, the least and the most of a figure of the minds.
        let spread = |mut values: Vec<u64>| {
            values.sort_unstable();
            json!({
                "median": values.get(values.len() / 2).copied().unwrap_or(0),
                "least": values.first().copied().unwrap_or(0),
                "most": values.last().copied().unwrap_or(0),
            })
        };
        json!({
            "side_tiles": self.side,
            "seasons": self.taken.iter().map(|(day, known, minds)| {
                let of = |f: &dyn Fn(&Held) -> u64| spread(minds.iter().map(f).collect());
                let all = |m: &Held| m.tracts[0] + m.tracts[1];
                json!({
                    "day": day,
                    "minds": minds.len(),
                    "tribe_tracts": known,
                    "tracts": of(&all),
                    "walked": of(&|m| m.tracts[0]),
                    "glimpsed": of(&|m| m.tracts[1]),
                    "seen_mj": of(&|m| m.seen_kj / 1000),
                    "stale_permille": of(&|m| m.stale * 1000 / all(m).max(1)),
                    "tribe_share_permille": of(&|m| m.share),
                    "sure_permille": of(&|m| m.sure),
                    "bytes": of(&|m| m.bytes),
                    "people": minds.iter().map(|m| json!({
                        "body": m.body.0,
                        "tribe": m.tribe,
                        "walked": m.tracts[0],
                        "glimpsed": m.tracts[1],
                        "plants": m.plants,
                        "seen_mj": m.seen_kj / 1000,
                        "stale": m.stale,
                        "tribe_share_permille": m.share,
                        "sure_permille": m.sure,
                        "bytes": m.bytes,
                    })).collect::<Vec<_>>(),
                })
            }).collect::<Vec<_>>(),
        })
    }
}
