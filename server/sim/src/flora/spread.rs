//! The spread of the flora in foyers (D80): a kind is where it arrived,
//! and where it has had the time to go since.
//!
//! One law for every kind, from its sheet ([`Spread`]) and two figures
//! for all ([`Law`]):
//!
//! - a **founder** falls somewhere, and founds a foyer if its kind can
//!   live on the tile it fell on; else it founds nothing;
//! - a founder throws **daughters** by its kind's long jump, each founding
//!   a foyer where it falls, on the same condition;
//! - a foyer gains its kind's **step** each year and lasts a time: at any
//!   moment there are foyers of every age, so of every size;
//! - its **edge thins** along its kind's own seed shadow, stretched to the
//!   foyer's size: one chance in two at its radius, one in a hundred where
//!   the shadow's 99 % falls, nothing beyond;
//! - where the foyers of two kinds overlap, the **first come** holds the
//!   tile ([`first_come`]).
//!
//! Everything is drawn from the seed and a place on the world (D39):
//! founders on a hashed grid, a cell holding one or none; nothing stored,
//! the foyers of a region kept a while. Integers only (D24): the seed
//! shadow is a lognormal law read from a table of the normal law's tail
//! and a logarithm in fixed point.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "values bounded by the world size and the content ranges; values checked non-negative by the surrounding rule"
)]

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use super::{Family, Grouping, GrowsOn, Kind};
use crate::r#gen::hash;
use crate::r#gen::scatter::{key, purpose};
use crate::lru::Lru;

/// What holds for every kind's foyers (`content/flora.ron`, `foyers`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Law {
    /// How long a foyer lasts before the ground is taken back, in years.
    pub lasts_years: u32,
    /// The daughters a founder throws in that time.
    pub daughters: u32,
}

impl Default for Law {
    /// No foyers: every kind placed as before the law.
    fn default() -> Self {
        Self {
            lasts_years: 0,
            daughters: 0,
        }
    }
}

/// A kind's sheet: how it gains ground (`content/flora.ron`, `spread`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spread {
    /// What a foyer gains a year on the spot, in millimetres; 0 for a kind
    /// that does not spread on the spot (the foyer is the bush itself).
    pub step_mm: u32,
    /// Its seed shadow, the shape of a foyer's edge: where half of its
    /// seeds have fallen, and 99 % of them, in millimetres (unread when
    /// the step is 0).
    #[serde(default)]
    pub shadow_mm: (u32, u32),
    /// Its long jump, which founds a foyer elsewhere: where half of the
    /// jumps fall, and 99 % of them, in metres. `None`: anywhere (spores
    /// on the wind), no group around a founder.
    #[serde(default)]
    pub jump_m: Option<(u32, u32)>,
}

/// What is wrong with a sheet, if anything.
#[must_use]
pub fn check(spread: &Spread) -> Option<&'static str> {
    let ordered = |(half, most): (u32, u32)| half > 0 && half < most && most / half <= 64;
    if spread.step_mm > 0 && !ordered(spread.shadow_mm) {
        return Some("a seed shadow is half below 99 %, at most 64 times apart");
    }
    if spread.step_mm > 100_000 {
        return Some("a step is at most 100 m a year");
    }
    if spread
        .jump_m
        .is_some_and(|jump| !ordered(jump) || jump.1 > 5000)
    {
        return Some("a long jump is half below 99 %, at most 5 km");
    }
    None
}

/// A whole, in millionths.
pub(super) const ONE: u64 = 1_000_000;
/// The normal law's upper tail in millionths, at 0, 1/8, 2/8... 4
/// standard deviations (a table of the law, as one of sines would be).
const TAIL: [u32; 33] = [
    500_000, 450_262, 401_294, 353_830, 308_538, 265_986, 226_627, 190_787, 158_655, 130_295,
    105_650, 84_566, 66_807, 52_081, 40_059, 30_396, 22_750, 16_793, 12_224, 8774, 6210, 4332,
    2980, 2020, 1350, 889, 577, 369, 233, 144, 88, 53, 32,
];
/// Where the normal law leaves 1 % above, in 65536ths (2.326348).
const Z99: i64 = 152_460;
/// The natural logarithm of 2, in 65536ths.
const LN2: u64 = 45_426;
/// Steps of a shadow's table in one radius.
const STEPS: u64 = 32;
/// Side of a region, in tiles: its foyers are worked out together and
/// kept a while.
const REGION: i64 = 512;
/// A founders' grid is as fine as keeps a cell's chance of a founder
/// under this (in millionths): one or none a cell then stands for the
/// chance draw of any number. A choice of the calculation, not of the law.
const MOST_A_CELL: u64 = 125_000;
/// Regions' founders and foyers kept, at most.
const KEPT: usize = 16_384;

/// The base-2 logarithm of `x`, both in 65536ths (`x` above 0): the
/// integer part from the leading bit, the rest bit by bit by squaring.
fn log2(x: u64) -> i64 {
    let top = i64::from(x.ilog2());
    let mut y = if top >= 16 {
        x >> (top - 16)
    } else {
        x << (16 - top)
    };
    let mut out = (top - 16) << 16;
    for bit in (0..16).rev() {
        y = (y * y) >> 16;
        if y >= 2 << 16 {
            y >>= 1;
            out += 1 << bit;
        }
    }
    out
}

/// The normal law's share above `z` (in 65536ths), in millionths.
fn tail(z: i64) -> u64 {
    let a = z.unsigned_abs();
    let above = if a >= 4 << 16 {
        0
    } else {
        let (i, part) = ((a >> 13) as usize, a & 0x1fff);
        let (here, next) = (u64::from(TAIL[i]), u64::from(TAIL[i + 1]));
        here - (here - next) * part / 0x2000
    };
    if z < 0 { ONE - above } else { above }
}

/// A seed shadow as a table: the share of seeds falling beyond each
/// distance, in millionths, by steps of a [`STEPS`]th of the distance half
/// of them reach, up to where 1 % is left (a lognormal law set by its
/// half and its 99 %).
#[derive(Debug, Clone)]
struct Shadow {
    /// The share beyond step `i`; the last is where 1 % is left.
    beyond: Vec<u32>,
    /// The table's sum over the disc, against a disc of the half's
    /// radius, in millionths: a foyer's mean ground for its radius.
    ground: u64,
}

impl Shadow {
    /// The shadow of half `half` and 99 % `most` (any unit, the same).
    fn new(half: u32, most: u32) -> Self {
        let ratio = log2((u64::from(most) << 16) / u64::from(half)).max(1);
        let last = STEPS * u64::from(most) / u64::from(half);
        let beyond: Vec<u32> = (0..=last)
            .map(|i| {
                if i == 0 {
                    return ONE as u32;
                }
                tail(Z99 * log2((i << 16) / STEPS) / ratio) as u32
            })
            .collect();
        // Ring by ring: the ring from step i to i + 1 is (2i + 1) wide.
        let ground = beyond
            .windows(2)
            .zip(0_u64..)
            .map(|(pair, i)| (2 * i + 1) * (u64::from(pair[0]) + u64::from(pair[1])) / 2)
            .sum::<u64>()
            / (STEPS * STEPS);
        Self { beyond, ground }
    }

    /// The chance left at `distance` from the heart of a foyer of radius
    /// `radius` (both above 0, the same unit), in millionths.
    fn at(&self, distance: u64, radius: u64) -> u64 {
        let t = distance * STEPS * 256 / radius;
        let (i, part) = ((t >> 8) as usize, t & 0xff);
        if i + 1 >= self.beyond.len() {
            return 0;
        }
        let (here, next) = (u64::from(self.beyond[i]), u64::from(self.beyond[i + 1]));
        here - (here - next) * part / 256
    }

    /// The distance beyond which the share `share` (millionths) falls,
    /// for a half at `half`: a draw of the law from a uniform one. The
    /// last hundredth falls where 99 % does, never beyond.
    fn reach(&self, share: u64, half: u64) -> u64 {
        let last = self.beyond.len() - 1;
        let i = self.beyond.partition_point(|b| u64::from(*b) >= share);
        if i > last {
            return half * last as u64 / STEPS;
        }
        // Between step i - 1 (at or above the share) and step i (below).
        let (above, below) = (u64::from(self.beyond[i - 1]), u64::from(self.beyond[i]));
        let part = (above - share) * 256 / (above - below).max(1);
        half * ((i as u64 - 1) * 256 + part) / (STEPS * 256)
    }
}

/// A foyer: its heart on the world, in millimetres, and its age in
/// thousandths of the time a foyer lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Foyer {
    /// Its heart, east.
    pub x: i64,
    /// Its heart, south.
    pub y: i64,
    /// Its age, in thousandths of a foyer's time.
    pub age: u16,
}

/// A founder that lives, and the daughters it threw (alive or not: read
/// where they fall when they are asked for).
#[derive(Debug, Clone)]
struct Founder {
    foyer: Foyer,
    daughters: Vec<Foyer>,
}

/// How a kind is placed under the law.
#[derive(Debug, Clone)]
enum Way {
    /// As before the law: no sheet, a band or a host holds it, or it
    /// fills its niche.
    Today,
    /// It does not spread on the spot: each founder and daughter that
    /// lives is a bush (a patch of its kind).
    Bush,
    /// Foyers that grow.
    Foyers {
        /// Its seed shadow.
        edge: Shadow,
        /// The share of its niche its foyers hold, in millionths: what
        /// its patches cover before the law.
        share: u64,
    },
}

/// A kind's foyers, ready to be drawn.
#[derive(Debug, Clone)]
struct Sheet {
    way: Way,
    /// Its long jump: the half in millimetres, and its shadow.
    jump: Option<(u64, Shadow)>,
    /// Daughters a founder throws.
    daughters: u32,
    /// Side of its founders' grid, in tiles, and a cell's chance of a
    /// founder, in millionths.
    cell: i64,
    chance: u64,
    /// The step, in millimetres a year, and a foyer's time in years.
    step_mm: u64,
    years: u64,
    /// How far around a foyer's heart it may hold ground, and how far
    /// from its founder a daughter may fall, in millimetres.
    reach_mm: i64,
    thrown_mm: i64,
}

/// The places that are a band along the water, not a ground of their own.
const BANDS: [&str; 3] = ["bank", "stream", "shallows"];

impl Sheet {
    /// The sheet of `kind`, whose patch covers `patch_mm2`.
    fn of(kind: &Kind, patch_mm2: u64) -> Self {
        let today = Self {
            way: Way::Today,
            jump: None,
            daughters: 0,
            cell: REGION,
            chance: 0,
            step_mm: 0,
            years: 0,
            reach_mm: 0,
            thrown_mm: 0,
        };
        let law = kind.foyers;
        let Some(spread) = kind.spread else {
            return today;
        };
        // A band or a host holds it: founders are not yet counted by the
        // ground a kind can live on (the piece to come).
        if kind.family == Family::Tree
            || kind.on == GrowsOn::Trunk
            || kind.host.is_some()
            || kind.per_thousand == 0
            || law.lasts_years == 0
            || kind
                .habitats
                .iter()
                .all(|(place, weight)| *weight == 0 || BANDS.contains(&place.as_str()))
        {
            return today;
        }
        let jump = spread
            .jump_m
            .map(|(half, most)| (u64::from(half) * 1000, Shadow::new(half, most)));
        let thrown_mm = spread.jump_m.map_or(0, |(_, most)| i64::from(most) * 1000);
        let daughters = if jump.is_some() { law.daughters } else { 0 };
        let grid = |a_tile: u128| {
            // Founders a tile, in millionths of millionths; the cell
            // halved until one founder at most stands for the draw.
            let mut cell = REGION;
            loop {
                let chance = a_tile * (cell * cell) as u128 / u128::from(ONE);
                if chance <= u128::from(MOST_A_CELL) || cell == 1 {
                    return (cell, (chance as u64).min(ONE));
                }
                cell /= 2;
            }
        };
        if spread.step_mm == 0 {
            // The foyer is the bush: as many points as patches today.
            if jump.is_none() {
                return today;
            }
            let a_tile = u128::from(kind.per_thousand) * 1_000_000_000 / u128::from(1 + daughters);
            let (cell, chance) = grid(a_tile);
            return Self {
                way: Way::Bush,
                jump,
                daughters,
                cell,
                chance,
                reach_mm: 0,
                thrown_mm,
                ..today
            };
        }
        let full_mm = u64::from(spread.step_mm) * u64::from(law.lasts_years);
        // In a foyer's time it outruns its own long jump: its daughters
        // fall within it, the stand is one, and it fills its niche.
        if spread
            .jump_m
            .is_some_and(|(_, most)| full_mm >= u64::from(most) * 1000)
        {
            return today;
        }
        // A single plant holds its tile.
        let share = u64::from(kind.per_thousand) * patch_mm2.max(1_000_000) / 1000;
        if share >= ONE {
            // Its patches already cover its niche.
            return today;
        }
        let edge = Shadow::new(spread.shadow_mm.0, spread.shadow_mm.1);
        // Foyers overlap by chance: to hold a share s, their grounds sum
        // to -ln(1 - s).
        let depth = (-log2(65_536 - share * 65_536 / ONE)).max(0) as u64 * LN2 / 65_536;
        let depth = u128::from(depth) * u128::from(ONE) / 65_536;
        // The mean ground of a foyer at the end of its time, in mm²; a
        // foyer of a uniform age holds a third of it, so a founder and
        // its daughters (3 + daughters) thirds.
        let ground = 355 * u128::from(full_mm) * u128::from(full_mm) / 113
            * u128::from(edge.ground)
            / u128::from(ONE);
        let thirds = if jump.is_some() {
            u128::from(3 + daughters)
        } else {
            1
        };
        let a_tile = 3 * depth * 1_000_000_000_000 / (ground.max(1) * thirds);
        let (cell, chance) = grid(a_tile);
        let reach_mm = (full_mm * (edge.beyond.len() as u64 - 1) / STEPS) as i64;
        Self {
            way: Way::Foyers { edge, share },
            jump,
            daughters,
            cell,
            chance,
            step_mm: u64::from(spread.step_mm),
            years: u64::from(law.lasts_years),
            reach_mm,
            thrown_mm,
        }
    }
}

/// The foyers of a content's flora on a world, drawn when asked for and
/// kept a while: the same every time (D39), nothing stored.
#[derive(Debug)]
pub struct Foyers {
    sheets: Vec<Sheet>,
    founders: Kept<Founder>,
    living: Kept<Foyer>,
}

/// What is kept of the regions, by kind and region.
type Kept<T> = Mutex<Lru<(u16, i64, i64), Arc<[T]>>>;

/// Whether a kind (by its index) can live on a tile of the world.
pub(super) type Lives<'a> = &'a dyn Fn(usize, i64, i64) -> bool;

/// What a foyer kind's foyers make of a tile: see [`Foyers::holds`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Held {
    /// The chance the tile is in one of its foyers, in millionths.
    pub(super) chance: u64,
    /// Since when, in thousandths of a year (the earliest of its foyers;
    /// below 0 where only the thinning edge reaches).
    pub(super) since: i64,
}

impl Foyers {
    /// The foyers of the flora `kinds`.
    #[must_use]
    pub fn new(kinds: &[Kind]) -> Self {
        Self {
            sheets: kinds
                .iter()
                .map(|kind| Sheet::of(kind, patch_mm2(kind)))
                .collect(),
            founders: Mutex::new(Lru::new(KEPT)),
            living: Mutex::new(Lru::new(KEPT)),
        }
    }

    /// How kind `k` is placed: `"today"` (as before the law), `"bush"`
    /// (the foyer is the bush) or `"foyers"`.
    #[must_use]
    pub fn way(&self, k: usize) -> &'static str {
        match self.sheets[k].way {
            Way::Today => "today",
            Way::Bush => "bush",
            Way::Foyers { .. } => "foyers",
        }
    }

    /// Whether kind `k` is placed as before the law.
    pub(super) fn as_today(&self, k: usize) -> bool {
        matches!(self.sheets[k].way, Way::Today)
    }

    /// Whether kind `k`'s foyers are its bushes.
    pub(super) fn bushes(&self, k: usize) -> bool {
        matches!(self.sheets[k].way, Way::Bush)
    }

    /// The share of its niche kind `k`'s foyers hold, in millionths (a
    /// whole for a kind without growing foyers).
    pub(super) fn share(&self, k: usize) -> u64 {
        match self.sheets[k].way {
            Way::Foyers { share, .. } => share,
            _ => ONE,
        }
    }

    /// The radius of `foyer` of kind `k`, in millimetres: its step times
    /// its age, a newborn holding its tile.
    #[must_use]
    pub fn radius_mm(&self, k: usize, foyer: &Foyer) -> u64 {
        let sheet = &self.sheets[k];
        (sheet.step_mm * sheet.years * u64::from(foyer.age) / 1000).max(500)
    }

    /// How far around its heart `foyer` of kind `k` may hold ground, in
    /// millimetres: to where 1 % of its edge is left; a bush, its tile.
    fn reach_mm(&self, k: usize, foyer: &Foyer) -> i64 {
        match &self.sheets[k].way {
            Way::Foyers { edge, .. } => {
                (self.radius_mm(k, foyer) * (edge.beyond.len() as u64 - 1) / STEPS) as i64
            }
            _ => 0,
        }
    }

    /// The founders of kind `k` that live in region `(rx, ry)`, with the
    /// daughters they threw.
    fn founders(
        &self,
        k: usize,
        (rx, ry): (i64, i64),
        seed: u64,
        lives: Lives<'_>,
    ) -> Arc<[Founder]> {
        let at = (k as u16, rx, ry);
        if let Some(kept) = self.founders.lock().expect("no panic holding it").get(&at) {
            return Arc::clone(kept);
        }
        let sheet = &self.sheets[k];
        let (cell, kind) = (sheet.cell, k as u64);
        let side = cell * 1000;
        let mut out = Vec::new();
        for cy in ry * REGION / cell..(ry + 1) * REGION / cell {
            for cx in rx * REGION / cell..(rx + 1) * REGION / cell {
                let draw = |n: u64, what: u64| {
                    hash(&[
                        seed,
                        purpose::FLORA_FOUNDER,
                        kind,
                        key(cx),
                        key(cy),
                        n,
                        what,
                    ])
                };
                if draw(0, 0) % ONE >= sheet.chance {
                    continue;
                }
                let east = cx * side + (draw(0, 1) % side as u64) as i64;
                let south = cy * side + (draw(0, 2) % side as u64) as i64;
                if !lives(k, east.div_euclid(1000), south.div_euclid(1000)) {
                    continue;
                }
                // A founder with daughters is the oldest of its family;
                // alone (spores from anywhere), of any age.
                let age = if sheet.jump.is_some() {
                    1000
                } else {
                    (draw(0, 3) % 1000) as u16
                };
                let daughters = sheet.jump.as_ref().map_or_else(Vec::new, |(half, jump)| {
                    (1..=u64::from(sheet.daughters))
                        .map(|n| {
                            let far = jump.reach(draw(n, 0) % ONE, *half) as i64;
                            // A direction: a point drawn in a square, kept
                            // when in the disc, set to the jump's length.
                            let (dx, dy) = (1..)
                                .find_map(|turn| {
                                    let a = (draw(n, 2 * turn) % 2001) as i64 - 1000;
                                    let b = (draw(n, 2 * turn + 1) % 2001) as i64 - 1000;
                                    let long = ((a * a + b * b) as u64).isqrt() as i64;
                                    (10..=1000)
                                        .contains(&long)
                                        .then(|| (far * a / long, far * b / long))
                                })
                                .expect("a point falls in the disc");
                            Foyer {
                                x: east + dx,
                                y: south + dy,
                                age: (draw(n, 1) % 1000) as u16,
                            }
                        })
                        .collect()
                });
                out.push(Founder {
                    foyer: Foyer {
                        x: east,
                        y: south,
                        age,
                    },
                    daughters,
                });
            }
        }
        let out: Arc<[Founder]> = out.into();
        self.founders
            .lock()
            .expect("no panic holding it")
            .insert(at, Arc::clone(&out));
        out
    }

    /// The foyers of kind `k` whose heart lies in region `(rx, ry)`: its
    /// founders, and the daughters fallen there from the founders around
    /// that live where they fell.
    fn living(&self, k: usize, (rx, ry): (i64, i64), seed: u64, lives: Lives<'_>) -> Arc<[Foyer]> {
        let at = (k as u16, rx, ry);
        if let Some(kept) = self.living.lock().expect("no panic holding it").get(&at) {
            return Arc::clone(kept);
        }
        let side = REGION * 1000;
        let around = (self.sheets[k].thrown_mm + side - 1) / side;
        let mut out = Vec::new();
        for fy in ry - around..=ry + around {
            for fx in rx - around..=rx + around {
                for founder in self.founders(k, (fx, fy), seed, lives).iter() {
                    if (fx, fy) == (rx, ry) {
                        out.push(founder.foyer);
                    }
                    out.extend(founder.daughters.iter().copied().filter(|d| {
                        (d.x.div_euclid(side), d.y.div_euclid(side)) == (rx, ry)
                            && lives(k, d.x.div_euclid(1000), d.y.div_euclid(1000))
                    }));
                }
            }
        }
        let out: Arc<[Foyer]> = out.into();
        self.living
            .lock()
            .expect("no panic holding it")
            .insert(at, Arc::clone(&out));
        out
    }

    /// The foyers of kind `k` that may hold ground in the rectangle of
    /// the world from `lo` to `hi` (millimetres, both included): those
    /// whose heart lies within the kind's reach of it.
    pub(super) fn near(
        &self,
        k: usize,
        lo: (i64, i64),
        hi: (i64, i64),
        seed: u64,
        lives: Lives<'_>,
    ) -> Vec<Foyer> {
        let sheet = &self.sheets[k];
        if matches!(sheet.way, Way::Today) {
            return Vec::new();
        }
        let (side, reach) = (REGION * 1000, sheet.reach_mm);
        let mut out = Vec::new();
        for ry in (lo.1 - reach).div_euclid(side)..=(hi.1 + reach).div_euclid(side) {
            for rx in (lo.0 - reach).div_euclid(side)..=(hi.0 + reach).div_euclid(side) {
                out.extend(self.living(k, (rx, ry), seed, lives).iter().filter(|f| {
                    let r = self.reach_mm(k, f);
                    f.x + r >= lo.0 && f.x - r <= hi.0 && f.y + r >= lo.1 && f.y - r <= hi.1
                }));
            }
        }
        out
    }

    /// What `foyers` of kind `k` make of the point `(x, y)` of the world
    /// (millimetres): the chance it is in one of them, and since when.
    /// `None` where none reaches.
    pub(super) fn holds(&self, k: usize, foyers: &[Foyer], (x, y): (i64, i64)) -> Option<Held> {
        let sheet = &self.sheets[k];
        let Way::Foyers { edge, .. } = &sheet.way else {
            return None;
        };
        let (mut out, mut since) = (0, i64::MIN);
        for foyer in foyers {
            let radius = self.radius_mm(k, foyer);
            let (dx, dy) = (foyer.x - x, foyer.y - y);
            // Beyond the square around its reach: not worth the root.
            let most = self.reach_mm(k, foyer).unsigned_abs();
            if dx.unsigned_abs() > most || dy.unsigned_abs() > most {
                continue;
            }
            let distance = ((dx * dx + dy * dy) as u64).isqrt();
            let chance = edge.at(distance, radius);
            if chance == 0 {
                continue;
            }
            out = ONE - (ONE - out) * (ONE - chance) / ONE;
            let age = (sheet.years * u64::from(foyer.age)) as i64;
            since = since.max(age - (distance * 1000 / sheet.step_mm) as i64);
        }
        (out > 0).then_some(Held { chance: out, since })
    }
}

/// The ground a patch of `kind` covers, in mm²: its group's disc.
fn patch_mm2(kind: &Kind) -> u64 {
    let radius = match kind.grouping {
        Grouping::Single => 0,
        Grouping::Clump(r) | Grouping::Carpet(r) | Grouping::Ring(r) => super::millimetres(r),
    };
    355 * radius * radius / 113
}

/// Shares a tile between the foyer kinds present on it (each with the
/// chance its foyers hold the tile and since when, [`Held`]): the first
/// come keeps it, the next takes what is left. Leaves each kind's share
/// of the tile in its `chance`.
pub(super) fn first_come(present: &mut [(usize, Held)]) {
    present.sort_by_key(|(k, held)| (std::cmp::Reverse(held.since), *k));
    let mut left = ONE;
    for (_, held) in present {
        let whole = held.chance;
        held.chance = whole * left / ONE;
        left = left * (ONE - whole) / ONE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_is_one_in_two_at_the_radius_and_one_in_a_hundred_at_its_end() {
        // Thrown seed: half within 1 m, 99 % within 5 m.
        let shadow = Shadow::new(1000, 5000);
        assert_eq!(shadow.at(0, 100), ONE);
        assert!((499_000..=501_000).contains(&shadow.at(100, 100)));
        // The card's figures: 16 % at two radii, 1 % at five.
        assert!((150_000..=170_000).contains(&shadow.at(200, 100)));
        assert!((9000..=12_000).contains(&shadow.at(499, 100)));
        assert_eq!(shadow.at(501, 100), 0);
        // A draw of the law: the middle one at the half, never beyond 99 %.
        assert!((990..=1010).contains(&shadow.reach(500_000, 1000)));
        assert_eq!(shadow.reach(5, 1000), 5000);
        assert!(shadow.reach(900_000, 1000) < shadow.reach(100_000, 1000));
        // Its ground against the plain disc: the thin edge more than
        // makes up for the thinned heart.
        assert!(
            (1_500_000..=2_700_000).contains(&shadow.ground),
            "{}",
            shadow.ground
        );
    }

    #[test]
    fn the_logarithm_is_exact_on_powers_of_two() {
        assert_eq!(log2(1 << 16), 0);
        assert_eq!(log2(8 << 16), 3 << 16);
        assert_eq!(log2(1 << 15), -(1 << 16));
        assert!((log2(5 << 16) - 152_170).abs() <= 2);
    }

    #[test]
    fn the_first_come_keeps_the_tile() {
        let held = |chance, since| Held { chance, since };
        let mut present = [(3, held(500_000, 10)), (1, held(400_000, 80))];
        first_come(&mut present);
        assert_eq!(present[0], (1, held(400_000, 80)));
        assert_eq!(present[1], (3, held(300_000, 10)));
    }
}
