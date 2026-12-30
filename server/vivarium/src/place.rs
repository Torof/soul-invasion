//! Where one lies, measured (D70, step b of the campement, 3 December
//! 2026). The JSON's `place` block: an hour before each dawn, every
//! living body lying (a carried infant apart, with its carrier): the
//! distance to the nearest other sleeper, to the nearest of another
//! family, between partners (the observed pairs, lot 9 step 2) and between a mother and her small child; the
//! tiles holding more than one sleeper; and over the run the sleepers
//! woken by a neighbour and the bodies refused a taken place. Each
//! distance is straight, from tile to tile, in tenths of a metre; each is
//! summed over the whole run and over its last 16 journées. A measure: no
//! rule reads it, and nothing in it is a target (the real figures to
//! compare with are in the study, § b.5).

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::map::Pos;
use sim::{Body, BodyId, Event, World};

use crate::observed::Observed;

/// The journées of the run's end measured apart.
const LAST_DAYS: u64 = 16;

/// A child under this age (thousandths of a year) is a small child, for
/// the measure only.
const SMALL_CHILD_MILLI: u64 = 5_000;

/// Distances, in tenths of a metre, with the journée of each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Distances(Vec<(u64, u32)>);

impl Distances {
    fn push(&mut self, day: u64, dm: u32) {
        self.0.push((day, dm));
    }

    fn summary(&self, from: u64) -> Value {
        let mut v: Vec<u32> = self
            .0
            .iter()
            .filter(|(d, _)| *d >= from)
            .map(|&(_, x)| x)
            .collect();
        if v.is_empty() {
            return json!({ "n": 0 });
        }
        v.sort_unstable();
        let at = |q: usize| v[(v.len() - 1) * q / 100];
        let share = |most: u32| v.iter().filter(|&&x| x <= most).count() * 1000 / v.len();
        json!({
            "n": v.len(),
            "p25_dm": at(25),
            "median_dm": at(50),
            "p75_dm": at(75),
            "within_1m_permille": share(10),
            "within_2m_permille": share(20),
            "within_8m_permille": share(80),
        })
    }
}

/// The place probe ([`crate::Report::place`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlaceProbe {
    /// The last journée measured.
    last_day: u64,
    /// The sleepers counted, a body an hour before a dawn.
    sleepers: u64,
    /// The carried infants, lying with their carrier.
    carried: u64,
    nearest: Distances,
    other_family: Distances,
    partners: Distances,
    mother_child: Distances,
    /// Tile-dawns holding two sleepers or more, and the most on a tile.
    shared_tiles: u64,
    most_on_a_tile: u64,
    /// Sleepers woken by a neighbour, by distance in tiles (1, 2, more).
    woken: [u64; 3],
    /// Bodies refused a place another lay on.
    taken: u64,
    /// Each couple's nights both lying, by journée: the night's distance
    /// (the lower id first).
    couples: BTreeMap<(BodyId, BodyId), Vec<(u64, u32)>>,
}

/// The straight distance between two tiles, in tenths of a metre
/// (rounded down).
fn dm(a: Pos, b: Pos) -> u32 {
    let (dx, dy) = (u64::from(a.x.abs_diff(b.x)), u64::from(a.y.abs_diff(b.y)));
    u32::try_from(((dx * dx + dy * dy) * 100).isqrt()).unwrap_or(u32::MAX)
}

/// A body's family, for the measure: a child under sixteen is its
/// mother's (her own family), a body with a partner in the world
/// ([`Observed::partner`], the other of its latest observed pair; lot 9,
/// step 2) its couple's (the lower id), any other its own.
fn family(world: &World, observed: &Observed, b: &Body) -> BodyId {
    let head = if world.age_milli(b) < 16_000 {
        b.mother()
            .and_then(|m| world.body(m))
            .filter(|m| m.condition().vitality.points() > 0)
            .unwrap_or(b)
    } else {
        b
    };
    observed
        .partner(head.id())
        .filter(|s| world.body(*s).is_some())
        .map_or(head.id(), |s| s.min(head.id()))
}

impl PlaceProbe {
    /// A tick: the wakings and the places refused; an hour before dawn,
    /// the sleepers.
    pub fn tick(&mut self, world: &World, observed: &Observed, events: &[Event]) {
        for e in events {
            match e {
                Event::WokenBy { tiles, .. } => {
                    let i = usize::try_from(*tiles).unwrap_or(3).clamp(1, 3) - 1;
                    self.woken[i] += 1;
                }
                Event::PlaceTaken { .. } => self.taken += 1,
                _ => {}
            }
        }
        let per_day = world.calendar().ticks_per_day();
        if world.tick().0 % per_day != per_day - per_day / 24 {
            return;
        }
        let day = world.time().day;
        self.last_day = day;
        let lying: Vec<&Body> = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0 && b.is_lying())
            .collect();
        let mut on_tile: BTreeMap<Pos, u64> = BTreeMap::new();
        let free: Vec<&Body> = lying
            .iter()
            .copied()
            .filter(|b| b.carried_by().is_none())
            .collect();
        self.carried += u64::try_from(
            world
                .bodies()
                .iter()
                .filter(|b| b.carried_by().is_some() && b.condition().vitality.points() > 0)
                .count(),
        )
        .unwrap_or(0);
        let families: Vec<BodyId> = free.iter().map(|b| family(world, observed, b)).collect();
        for (i, b) in free.iter().enumerate() {
            self.sleepers += 1;
            *on_tile.entry(b.pos()).or_default() += 1;
            let mut near = None::<u32>;
            let mut other = None::<u32>;
            for (j, o) in free.iter().enumerate() {
                if i == j {
                    continue;
                }
                let d = dm(b.pos(), o.pos());
                near = Some(near.map_or(d, |n| n.min(d)));
                if families[i] != families[j] {
                    other = Some(other.map_or(d, |n| n.min(d)));
                }
            }
            if let Some(d) = near {
                self.nearest.push(day, d);
            }
            if let Some(d) = other {
                self.other_family.push(day, d);
            }
            // Each couple once: by its lower id, or by the one who holds
            // the other its partner when the other holds another.
            if let Some(s) = observed
                .partner(b.id())
                .and_then(|s| free.iter().find(|o| o.id() == s))
                && (b.id() < s.id() || observed.partner(s.id()) != Some(b.id()))
            {
                let d = dm(b.pos(), s.pos());
                self.partners.push(day, d);
                self.couples
                    .entry((b.id().min(s.id()), b.id().max(s.id())))
                    .or_default()
                    .push((day, d));
            }
            if world.age_milli(b) < SMALL_CHILD_MILLI
                && let Some(m) = b.mother().and_then(|m| free.iter().find(|o| o.id() == m))
            {
                self.mother_child.push(day, dm(b.pos(), m.pos()));
            }
        }
        for &n in on_tile.values() {
            if n >= 2 {
                self.shared_tiles += 1;
            }
            self.most_on_a_tile = self.most_on_a_tile.max(n);
        }
    }

    /// The JSON block.
    #[must_use]
    pub fn json(&self) -> Value {
        let from = self.last_day.saturating_sub(LAST_DAYS - 1);
        let both = |d: &Distances| json!({ "run": d.summary(0), "last_16": d.summary(from) });
        json!({
            "sleepers": self.sleepers,
            "carried": self.carried,
            "nearest_sleeper": both(&self.nearest),
            "nearest_other_family": both(&self.other_family),
            "partners": both(&self.partners),
            "mother_small_child": both(&self.mother_child),
            "shared_tiles": self.shared_tiles,
            "most_on_a_tile": self.most_on_a_tile,
            "woken_by_neighbour": {
                "one_tile": self.woken[0],
                "two_tiles": self.woken[1],
                "farther": self.woken[2],
            },
            "place_taken": self.taken,
            "couples_last_16": self.couples_json(from),
        })
    }

    /// The couples over the last 16 journées, each with at least four
    /// nights both lying: by its share of nights within 2 m, together
    /// (half or more), apart (under a tenth), the rest between.
    fn couples_json(&self, from: u64) -> Value {
        let mut shares = Vec::new();
        for nights in self.couples.values() {
            let last: Vec<u32> = nights
                .iter()
                .filter(|(d, _)| *d >= from)
                .map(|&(_, x)| x)
                .collect();
            if last.len() >= 4 {
                let near = last.iter().filter(|&&x| x <= 20).count();
                shares.push(near * 1000 / last.len());
            }
        }
        shares.sort_unstable();
        json!({
            "couples": shares.len(),
            "together": shares.iter().filter(|&&s| s >= 500).count(),
            "between": shares.iter().filter(|&&s| (100..500).contains(&s)).count(),
            "apart": shares.iter().filter(|&&s| s < 100).count(),
            "within_2m_permille_by_couple": shares,
        })
    }
}
