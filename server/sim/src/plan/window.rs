//! A window of the atlas at one metre: the relief look test (generator
//! version 3, the project lead's decision of 13 November 2026). Never the
//! default: a server reaches it only by `--world plan:<seed>`.
//!
//! A square of a [`Region`] is cut out and refined tile by tile:
//!
//! - **the height** (centimetres here, decimetres on the wire): the
//!   region's heights interpolated (Catmull-Rom, so the slope has no
//!   crease at a cell's border), plus small hills of a few metres
//!   (cubic lattice noise, three octaves), flattened on alluvium;
//! - **the water**: the continent's rivers along their natural courses
//!   (`course`, the region's own stems, whose levels settled on its
//!   ground and whose valleys it cut: the meanders carried down to the tile, their
//!   corners rounded, each bank walking on its own as the valley's do,
//!   tributaries joining at first contact, a ford across the river at
//!   every crossing the atlas finds dry-shod); the region's
//!   brooks from cell to receiver, each cell's line meandered and its
//!   corner at the receiver rounded (`course::meander_line`); its
//!   lakes, their shore drawn where
//!   the interpolated share of lake cells passes a half. Each water lies
//!   flat at its level, and the ground around it is drawn down to that
//!   level over a bank, so water always sits in the low ground;
//! - **forest or open ground**, from the region's biome, its border
//!   ragged by noise; the woods themselves are the valley's
//!   ([`crate::woods::Woods`]), allowed only inside the forest. The open
//!   ground is a meadow, its biome read tile by tile ([`Window::biome`])
//!   by the trees that stand alone and in groves on it
//!   ([`crate::open_ground`], 15 November 2026).
//!
//! Everything is worked out at the tile from the seed and a few small
//! grids of the window's cells (its own cells and a margin of two): any
//! chunk, in any order, gives the same tiles. Only the water is kept, as
//! the valley keeps it.
//!
//! Rough on purpose: it is made to judge how slopes read, not to last.

use std::collections::BTreeMap;

use super::course;
use super::region::{self, REGION_CELL_M, Water};
use super::vivarium::REGION_CELLS;
use super::{Biome, Continent, Region, isqrt, measure};
use crate::r#gen::scatter::{key, purpose, roll};
use crate::r#gen::{noise, unit};
use crate::map::{CHUNK_SIZE, Terrain, current_code};

/// The window's side in tiles: 6 km, 192 chunks.
pub const WINDOW_SIDE: u32 = 6144;

/// The seed whose window the look test opens on: an atlas seed with a
/// river, lakes, rolling hills of some 80 m and woods on about a third of
/// the ground (scouted on 13 November 2026 over seeds 1 to 10).
pub const LOOK_SEED: u64 = 7;

/// Cells of margin kept around the window, each way: Catmull-Rom reads
/// one cell past the cell a tile is in, and the brooks' points another.
const MARGIN: i64 = 2;

/// The region's cell side, in tiles (metres).
const CELL: i64 = REGION_CELL_M;

/// The small hills, `(lattice in metres, amplitude in cm either way)`:
/// low swells and knolls, so the ground between the region's 64 m cells
/// is never a smooth sheet. A metre or two at most: the region holds the
/// real relief, and stronger hills drew the same hummocks everywhere
/// over it (tried at 2.5 m, 80 cm and 25 cm on 13 November 2026).
const HILLS: [(i64, i64); 2] = [(128, 120), (40, 40)];

/// The hills' strength on alluvium, per mille: a flood plain is flat.
const HILLS_ON_ALLUVIUM: i64 = 300;

/// How far a brook's point strays from its cell's centre, in metres
/// either way: off the 64 m grid, so a brook does not run in straight
/// 45° steps.
const BROOK_JITTER_M: i64 = 16;
/// A brook's line from its cell's point to its receiver's meanders
/// (`course::meander_line`): this many halvings (64 m down to 8 m),
/// the first bending the line by this much of its length, least and
/// most, to either side (a brook meanders more than a river, D36). Then
/// each cell's piece, from the middle of its own line through its
/// receiver's point to the middle of the receiver's line, is rounded by
/// this many corner-cutting passes, so the right angles and the 45°
/// steps of the 64 m grid's drainage (the grassland and steppe sheets
/// of 15 November 2026) become bends. A piece is cut at the middle of
/// an innermost, straight piece of the line, so two cells' pieces meet
/// without a corner, and all of it is keyed by the cells, so any window
/// draws the same brook (D39: a cell's piece reads its receiver and its
/// receiver's receiver, two cells, the window's margin).
const BROOK_MEANDER_DEPTH: u32 = 3;
const BROOK_MEANDER_PER_MILLE: (i64, i64) = (120, 250);
const BROOK_SMOOTH: u32 = 2;

/// A brook's half-width, in millimetres: one or two tiles wide.
const BROOK_HALF_MM: i64 = 1_100;

/// The bank: over how many metres the ground is drawn down to a water's
/// level beside it. A brook's is short; a river's grows with its depth,
/// so a deep river's valley floor meets the region's slopes.
const BROOK_BANK_M: i64 = 20;
const RIVER_BANK_M: i64 = 24;
const RIVER_BANK_PER_DEPTH_M: i64 = 32;

/// The mean level of the waters pulling on a tile weighs each by the
/// inverse of its distance past its edge (mm), softened by this much so
/// a tile on the very edge divides by nothing: 10 cm, so that a second
/// water a few metres off weighs a few per cent there.
const PULL_SOFTEN_MM: i64 = 100;
const PULL_SCALE: i64 = 1_000_000;

/// A river whose mean depth is this or less is a ford all along, walked
/// through (cm): the atlas's dry-shod depth, the one its crossings are
/// found at ([`measure::passages`]).
const FORD_DEPTH_CM: i64 = measure::DRY_CM as i64;

/// Currents, in cm a second: a river where its section is the one its
/// flow gives (slower where its banks stand out, quicker where they stand
/// in), a brook; a ford,
/// spread thin over its stones, runs half as fast again (D36).
const RIVER_SPEED: i64 = 45;
const BROOK_SPEED: u16 = 25;
const FORD_SPEED_PER_MILLE: i64 = 1500;

/// How far the border between forest and open ground wanders, in metres
/// either way, so it does not draw the 64 m cells; a lake's shore, the
/// same.
const EDGE_SHIFT_M: i64 = 28;
const SHORE_SHIFT_M: i64 = 20;
/// The noises the wander is drawn from, in tiles: two octaves, the
/// first weighing twice the second (`Window::ragged`). A forest's border
/// may wander as fast as it likes; a lake's shore carries the ground
/// down to the lake's level, so its wander must never run back on
/// itself (over a tile a tile: `reach × (2 / first + 1 / second)` under
/// one), else the shore's slope folds into pits (five of 2 to 3 dm on a
/// shore 6 m above its lake at (390, 476) of seed 14, 15 November 2026;
/// the net's `Pits`).
const EDGE_WANDER_CELLS: (u32, u32) = (40, 11);
const SHORE_WANDER_CELLS: (u32, u32) = (120, 40);

/// The camp: on dry, gentle ground this many metres from a river (a
/// brook's head may be a few tiles long).
const CAMP_WATER_M: (i64, i64) = (8, 40);
/// The camp's ground rises at most this much (dm) to a neighbour.
const CAMP_FLAT_DM: i64 = 1;

/// The window's choice in its region: tried every this many cells.
const CHOICE_STEP: usize = 16;
/// A window wanted: woods over this share of it, in per cent, so the
/// ground shows between them.
const CHOICE_FOREST: (i64, i64) = (25, 65);
/// A cell is steep when it rises more than this to a neighbour (cm over
/// 64 m: 10 %).
const CHOICE_STEEP_CM: i32 = 640;

/// A smoothstep over 0..1000, per mille.
fn smooth(t: i64) -> i64 {
    let t = t.clamp(0, 1000);
    t * t * (3000 - 2 * t) / 1_000_000
}

/// Catmull-Rom weights at `t` in `0..f`, over `2 f³`.
fn weights(t: i64, f: i64) -> [i64; 4] {
    [
        -t * t * t + 2 * t * t * f - t * f * f,
        3 * t * t * t - 5 * t * t * f + 2 * f * f * f,
        -3 * t * t * t + 4 * t * t * f + t * f * f,
        t * t * t - t * t * f,
    ]
}

/// A lattice of `f` units a side read at `(u, v)` by Catmull-Rom: `at`
/// gives a node's value. Smooth, its slope continuous across the nodes.
fn cubic(at: impl Fn(i64, i64) -> i64, f: i64, u: i64, v: i64) -> i64 {
    let (i, j) = (u.div_euclid(f), v.div_euclid(f));
    let (wx, wy) = (weights(u.rem_euclid(f), f), weights(v.rem_euclid(f), f));
    let whole = 2 * f * f * f;
    let mut sum = 0;
    for (b, wyb) in wy.iter().enumerate() {
        let mut row = 0;
        for (a, wxa) in wx.iter().enumerate() {
            row += wxa * at(i - 1 + a as i64, j - 1 + b as i64);
        }
        sum += wyb * (row / whole);
    }
    sum / whole
}

/// A cell grid of `cells` a side read at cell `(i, j)` of the window (0
/// is the window's first cell), clamped to the margins.
fn cell_of<T: Copy>(grid: &[T], cells: i64, i: i64, j: i64) -> T {
    let c = |v: i64| (v + MARGIN).clamp(0, cells - 1);
    grid[usize::try_from(c(j) * cells + c(i)).expect("inside")]
}

/// The ground at tile `(x, y)` before the water, from the window's cell
/// grids (`cells` a side): the region's heights and the small hills (cm),
/// the hills keyed on the continent's tile (`origin`, the window's corner
/// in region cells) so two windows draw the same hills on the same ground.
fn ground_of(
    seed: u64,
    origin: (i64, i64),
    cells: i64,
    height: &[i32],
    hills: &[i32],
    x: i64,
    y: i64,
) -> i64 {
    let smooth_at = |grid: &[i32]| {
        cubic(
            |i, j| i64::from(cell_of(grid, cells, i, j)),
            CELL,
            x - CELL / 2,
            y - CELL / 2,
        )
    };
    let base = smooth_at(height);
    let strength = smooth_at(hills);
    let mut sum = 0;
    let (wx, wy) = (x + origin.0 * CELL, y + origin.1 * CELL);
    for (k, &(cell, amplitude)) in HILLS.iter().enumerate() {
        let s = roll(seed, purpose::PLAN_HILLS, &[k as u64]);
        let node = |i: i64, j: i64| i64::from(unit(&[s, key(i), key(j)])) - 500;
        sum += cubic(node, cell, wx, wy) * amplitude / 500;
    }
    let h = base + sum * strength.clamp(0, 1000) / 1000;
    // The small hills never dig under the sea's level on land, as the
    // region's detail never does (`Region::around`): a river's floor at
    // its mouth and a coastal flat lie at that level exactly, and a dip
    // of a decimetre there read as the sea drawn as land (the net's
    // `SeaAsLand`, 15 November 2026). The sea's own ground, under that
    // level, is left as it is: the window draws no sea yet.
    if base >= 0 { h.max(0) } else { h }
}

/// The ground `h` (cm) at point `p` (window mm) drawn down to the
/// waters of `stretches` within their banks: every water within its
/// bank pulls the ground to its own level, the nearest the most. The
/// pull is the strongest one's; the level a mean of the waters' weighted
/// by the inverse of each one's distance past its edge, so at a water's
/// edge the ground is that water's level alone, and between two waters
/// it runs straight from the one's level to the other's. One water
/// gives the bank's plain blend; two reaches of a mountain river a cell
/// apart and 20 m apart in level, or two brooks converging on a flank,
/// give a ramp between them with no step (15 November 2026; drawing
/// each bank in turn stepped at the higher edge, and weighting by the
/// cube of each pull with the laggards left out as the strongest neared
/// its edge dropped a water from the mean between two tiles: steps of
/// 1.8 to 4.4 m beside converging brooks in twelve windows of the net).
fn pulled<'a>(h: i64, p: (i64, i64), stretches: impl Iterator<Item = &'a Stretch>) -> i64 {
    let mut pulls: Vec<(i64, i64, i64)> = Vec::new();
    let mut strongest = 0;
    for s in stretches {
        let reach = s.widest() + s.bank;
        if p.0 < s.a.0.min(s.b.0) - reach
            || p.0 > s.a.0.max(s.b.0) + reach
            || p.1 < s.a.1.min(s.b.1) - reach
            || p.1 > s.a.1.max(s.b.1) + reach
        {
            continue;
        }
        let Probe { d, half, level, .. } = s.probe(p);
        if d < half + s.bank {
            let t = 1000 - smooth((d - half) * 1000 / s.bank);
            strongest = strongest.max(t);
            pulls.push((t, d - half, level));
        }
    }
    if strongest == 0 {
        return h;
    }
    let (mut weighted, mut weights) = (0_i64, 0_i64);
    for (t, past, level) in pulls {
        // The pull fades to nothing at the bank's edge, so a water
        // entering the bank adds nothing at first.
        let w = t * PULL_SCALE / (past + PULL_SOFTEN_MM);
        weighted += w * level;
        weights += w;
    }
    if weights == 0 {
        return h;
    }
    let level = weighted / weights;
    level + (h - level) * (1000 - strongest) / 1000
}

/// The river stretches of a cut by where they lie: each filed under the
/// squares of [`RiverIndex::SQUARE_MM`] its bank reaches (its widest
/// water and its bank either side), by its rank, ascending. Every read
/// gives what a scan of all the stretches gives, in the same order.
struct RiverIndex {
    /// The north-west corner of the squares (mm), and squares a side.
    corner: (i64, i64),
    wide: i64,
    high: i64,
    squares: Vec<Vec<u32>>,
}

impl RiverIndex {
    /// The side of a square (mm): four region cells.
    const SQUARE_MM: i64 = 4 * CELL * 1000;

    /// What a stretch's bank reaches: `(x0, y0, x1, y1)`, inclusive (mm).
    fn reach(s: &Stretch) -> (i64, i64, i64, i64) {
        let reach = s.widest() + s.bank;
        (
            s.a.0.min(s.b.0) - reach,
            s.a.1.min(s.b.1) - reach,
            s.a.0.max(s.b.0) + reach,
            s.a.1.max(s.b.1) + reach,
        )
    }

    fn new(stretches: &[Stretch]) -> Self {
        let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
        for s in stretches {
            let r = Self::reach(s);
            (x0, y0, x1, y1) = (x0.min(r.0), y0.min(r.1), x1.max(r.2), y1.max(r.3));
        }
        if stretches.is_empty() {
            (x0, y0, x1, y1) = (0, 0, 0, 0);
        }
        let corner = (
            x0.div_euclid(Self::SQUARE_MM) * Self::SQUARE_MM,
            y0.div_euclid(Self::SQUARE_MM) * Self::SQUARE_MM,
        );
        let wide = (x1 - corner.0).div_euclid(Self::SQUARE_MM) + 1;
        let high = (y1 - corner.1).div_euclid(Self::SQUARE_MM) + 1;
        let mut index = Self {
            corner,
            wide,
            high,
            squares: vec![Vec::new(); usize::try_from(wide * high).expect("small")],
        };
        for (k, s) in stretches.iter().enumerate() {
            let (x0, y0, x1, y1) = Self::reach(s);
            let ((i0, j0), (i1, j1)) = (index.square((x0, y0)), index.square((x1, y1)));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let at = index.at(i, j).expect("on the squares");
                    index.squares[at].push(u32::try_from(k).expect("few stretches"));
                }
            }
        }
        index
    }

    /// The square of point `p`, maybe off the squares.
    fn square(&self, p: (i64, i64)) -> (i64, i64) {
        (
            (p.0 - self.corner.0).div_euclid(Self::SQUARE_MM),
            (p.1 - self.corner.1).div_euclid(Self::SQUARE_MM),
        )
    }

    /// Square `(i, j)` by its index, if it is one.
    fn at(&self, i: i64, j: i64) -> Option<usize> {
        ((0..self.wide).contains(&i) && (0..self.high).contains(&j))
            .then(|| usize::try_from(j * self.wide + i).expect("small"))
    }

    /// The stretches whose bank may reach point `p`: every one that
    /// does, and others, by rank.
    fn reaching(&self, p: (i64, i64)) -> impl Iterator<Item = usize> + '_ {
        let (i, j) = self.square(p);
        self.at(i, j)
            .map_or(&[][..], |at| &self.squares[at][..])
            .iter()
            .map(|&k| k as usize)
    }

    /// The stretches whose bank may reach `lo..=hi` (mm): every one that
    /// does, and others, by rank, each once.
    fn over(&self, lo: (i64, i64), hi: (i64, i64)) -> Vec<usize> {
        let ((i0, j0), (i1, j1)) = (self.square(lo), self.square(hi));
        let mut found = Vec::new();
        for j in j0.max(0)..=j1.min(self.high - 1) {
            for i in i0.max(0)..=i1.min(self.wide - 1) {
                let at = self.at(i, j).expect("on the squares");
                found.extend(self.squares[at].iter().map(|&k| k as usize));
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The stretch of `stretches` (those indexed) nearest to `p`, the
    /// first by rank of the nearest: rings of squares around `p`'s,
    /// until no stretch beyond can come as near.
    fn nearest(&self, stretches: &[Stretch], p: (i64, i64)) -> Option<usize> {
        let (pi, pj) = self.square(p);
        let mut best: Option<(i64, usize)> = None;
        for ring in 0_i64.. {
            if ring > 0 {
                // The squares seen hold every stretch whose bank reaches
                // them; any other lies wholly past them, at least
                // `ring - 1` squares from `p`.
                let seen = ring - 1;
                if best.is_some_and(|(d, _)| d < seen * Self::SQUARE_MM) {
                    break;
                }
                if pi - seen <= 0
                    && pj - seen <= 0
                    && pi + seen >= self.wide - 1
                    && pj + seen >= self.high - 1
                {
                    break;
                }
            }
            let mut look = |i: i64, j: i64| {
                let Some(at) = self.at(i, j) else {
                    return;
                };
                for &k in &self.squares[at] {
                    let k = k as usize;
                    let d = stretches[k].probe(p).d;
                    if best.is_none_or(|(bd, bk)| (d, k) < (bd, bk)) {
                        best = Some((d, k));
                    }
                }
            };
            // The ring's squares on the index: its top and bottom rows
            // whole, its two ends on the rows between.
            for j in (pj - ring).max(0)..=(pj + ring).min(self.high - 1) {
                if (j - pj).abs() == ring {
                    for i in (pi - ring).max(0)..=(pi + ring).min(self.wide - 1) {
                        look(i, j);
                    }
                } else {
                    look(pi - ring, j);
                    look(pi + ring, j);
                }
            }
        }
        best.map(|(_, k)| k)
    }
}

/// What runs on a stretch of water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A river from the continent.
    River,
    /// A brook of the region's own drainage.
    Brook,
}

/// A straight stretch of running water, in millimetres from the
/// window's north-west corner, upstream end first. A river's is a few
/// metres long, one segment of its natural course ([`course`]); a
/// brook's runs from its cell to its receiver's.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    a: (i64, i64),
    b: (i64, i64),
    /// The water's level at each end (cm).
    level: (i64, i64),
    /// The half-width at `a` then at `b`, each on the left bank then the
    /// right bank of the current (mm): a river's banks walk each on its
    /// own, a brook's hold their lines.
    half: ((i64, i64), (i64, i64)),
    /// The width the flow gives the water at each end, before its banks
    /// walk (mm).
    width: (i64, i64),
    /// The mean depth the flow gives it at each end (cm; 0 on a brook).
    depth: (i64, i64),
    /// Its bank (mm).
    bank: i64,
    kind: Kind,
    /// On a ford's bar: half a metre deep right across.
    ford: bool,
    /// Its heading, as a current's (`map::current_code`).
    heading: u8,
}

/// What a stretch is at the point of it nearest to a tile.
#[derive(Debug, Clone, Copy)]
struct Probe {
    /// How far the tile is from the stretch's line (mm).
    d: i64,
    /// The half-width on the tile's side of the line (mm).
    half: i64,
    /// The water's level (cm).
    level: i64,
    /// Its depth, what the width leaves of the flow (cm): deeper where
    /// the banks stand in, shallower where they stand out, never under a
    /// metre on a river.
    depth: i64,
    /// Its current's speed (cm/s).
    speed: i64,
}

impl Stretch {
    /// The stretch probed from `p`: its distance, and what the water is
    /// at the nearest point.
    fn probe(&self, p: (i64, i64)) -> Probe {
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let len2 = dx * dx + dy * dy;
        let dot = (p.0 - self.a.0) * dx + (p.1 - self.a.1) * dy;
        let (num, den) = if len2 == 0 {
            (0, 1)
        } else {
            (dot.clamp(0, len2), len2)
        };
        let mix = |x: i64, y: i64| x + (y - x) * num / den;
        let (cx, cy) = (mix(self.a.0, self.b.0), mix(self.a.1, self.b.1));
        let d2 = (p.0 - cx).pow(2) + (p.1 - cy).pow(2);
        let d = i64::try_from(isqrt(u64::try_from(d2).expect("small"))).expect("small");
        // Which bank: the sign of the cross product of the stretch and
        // the way to the tile (seen from above with y downwards, the
        // current's left bank is where it is positive).
        let left = dx * (p.1 - self.a.1) - dy * (p.0 - self.a.0) > 0;
        let (ha, hb) = if left {
            (self.half.0.0, self.half.1.0)
        } else {
            (self.half.0.1, self.half.1.1)
        };
        let both = mix(self.half.0.0 + self.half.0.1, self.half.1.0 + self.half.1.1).max(1);
        let width = mix(self.width.0, self.width.1);
        let nominal = mix(self.depth.0, self.depth.1);
        let depth = (nominal * width / both).max(nominal.min(100));
        Probe {
            d,
            half: mix(ha, hb),
            level: mix(self.level.0, self.level.1),
            depth,
            speed: RIVER_SPEED * depth / nominal.max(1),
        }
    }

    /// The widest the stretch is, either side (mm).
    fn widest(&self) -> i64 {
        self.half
            .0
            .0
            .max(self.half.0.1)
            .max(self.half.1.0)
            .max(self.half.1.1)
    }
}

/// Each stretch filed under the chunks of a window `side` tiles a side
/// its bank reaches, chunk by chunk, row by row.
fn filed(stretches: &[Stretch], side: u32) -> Vec<Vec<u32>> {
    let chunks = i64::from(side / CHUNK_SIZE);
    let chunk_mm = i64::from(CHUNK_SIZE) * 1000;
    let mut by_chunk = vec![Vec::new(); usize::try_from(chunks * chunks).expect("small")];
    for (k, s) in stretches.iter().enumerate() {
        let reach = s.widest() + s.bank;
        let lo = |a: i64, b: i64| ((a.min(b) - reach).div_euclid(chunk_mm)).max(0);
        let hi = |a: i64, b: i64| ((a.max(b) + reach).div_euclid(chunk_mm)).min(chunks - 1);
        for cy in lo(s.a.1, s.b.1)..=hi(s.a.1, s.b.1) {
            for cx in lo(s.a.0, s.b.0)..=hi(s.a.0, s.b.0) {
                by_chunk[usize::try_from(cy * chunks + cx).expect("inside")]
                    .push(u32::try_from(k).expect("few stretches"));
            }
        }
    }
    by_chunk
}

/// The heading of a current running along `(dx, dy)`: the nearest of the
/// sixteen, `h` pointing along (sin(h × 22.5°), cos(h × 22.5°)).
fn heading(dx: i64, dy: i64) -> u8 {
    // sin(h × 22.5°) × 1000, h from 0 to 15.
    const SIN: [i64; 16] = [
        0, 383, 707, 924, 1000, 924, 707, 383, 0, -383, -707, -924, -1000, -924, -707, -383,
    ];
    let mut best = (i64::MIN, 0);
    for h in 0..16 {
        let along = dx * SIN[h] + dy * SIN[(h + 4) % 16];
        if along > best.0 {
            best = (along, h);
        }
    }
    u8::try_from(best.1).expect("below 16")
}

/// A point of a brook's line with its level: `(x, y, level)`, the
/// window's millimetres and centimetres.
type Levelled = (i64, i64, i64);

/// The length of a line from `a` to `b` (mm).
fn line_length(a: (i64, i64), b: (i64, i64)) -> i64 {
    i64::try_from(isqrt(
        u64::try_from((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)).expect("a square"),
    ))
    .expect("small")
}

/// One corner-cutting pass (Chaikin) over a line of points with their
/// levels: every segment keeps its quarter and three-quarter points,
/// the ends stay.
fn cut_corners_levelled(points: &[Levelled]) -> Vec<Levelled> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(2 * points.len());
    out.push(points[0]);
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let at = |num: i64| {
            (
                a.0 + (b.0 - a.0) * num / 4,
                a.1 + (b.1 - a.1) * num / 4,
                a.2 + (b.2 - a.2) * num / 4,
            )
        };
        out.push(at(1));
        out.push(at(3));
    }
    out.push(points[points.len() - 1]);
    out
}

/// What lies on a wet tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wet {
    /// A river (`Water` or `Ford`), a brook, or a lake (`Water`).
    pub terrain: Terrain,
    /// How deep, in half-metres.
    pub depth: u8,
    /// Where it runs (`map::current_code`), 0 for a lake.
    pub current: u16,
    /// Its level (cm).
    pub level: i64,
}

/// No lake on a cell.
const NO_LAKE: i32 = i32::MIN;

/// A window of the atlas at one metre (see the module).
#[derive(Debug, Clone)]
pub struct Window {
    seed: u64,
    side: u32,
    /// The window's north-west corner in absolute region cells.
    origin: (i64, i64),
    /// Cells a side of the grids below: the window's and the margins.
    cells: i64,
    /// Per cell: the ground (cm), the hills' strength (per mille), the
    /// biome, a lake's level ([`NO_LAKE`] where there is none).
    height: Vec<i32>,
    hills: Vec<i32>,
    biome: Vec<Biome>,
    lake: Vec<i32>,
    stretches: Vec<Stretch>,
    /// Per chunk of the window, row by row: the stretches whose bank
    /// reaches it.
    by_chunk: Vec<Vec<u32>>,
    camp: (u32, u32),
}

impl Window {
    /// The look test's window for `seed`: the atlas's continent and
    /// region ([`region::site`]), and the window of `side` tiles chosen
    /// in it ([`Window::choose`]).
    /// The continent is born, or read from the ones kept
    /// ([`super::born_within`]).
    pub fn atlas(seed: u64, side: u32) -> Self {
        super::kept::with_continent(seed, super::CONTINENT_SIDE, |continent| {
            let centre = region::site(continent);
            let region = Region::around(continent, centre, region::REGION_SIDE);
            let corner = Self::choose(&region, side);
            Self::cut(continent, &region, corner, side)
        })
    }

    /// The window of one continent cell of `continent`, 2 km a side
    /// ([`super::CELL_M`]): cut from the region of [`REGION_CELLS`]
    /// continent cells around `cell`, as the vivarium's zone is. The
    /// unit the continent is sampled by (`plan::net`, `windows_sheet`).
    ///
    /// # Panics
    ///
    /// When `cell` is not a cell of the continent.
    pub fn of_cell(continent: &Continent, cell: (i32, i32)) -> Self {
        assert!(
            continent.grid.inside(cell.0, cell.1),
            "a cell of the continent"
        );
        let per = usize::try_from(region::PER_CELL).expect("positive");
        let region = Region::around(continent, cell, REGION_CELLS * per);
        let corner = REGION_CELLS / 2 * per;
        let side = u32::try_from(super::CELL_M).expect("small");
        Self::cut(continent, &region, (corner, corner), side)
    }

    /// Where to cut a window of `side` tiles in `region`, in its cells:
    /// no sea, a river, woods over `CHOICE_FOREST` of it if any window
    /// has them, and the most steep ground then the steepest on average.
    pub fn choose(region: &Region, side: u32) -> (usize, usize) {
        let n = side as usize / usize::try_from(CELL).expect("small");
        let rs = region.grid.side;
        let m = usize::try_from(MARGIN).expect("small");
        assert!(n + 2 * m <= rs, "a window inside its region");
        let mut best: Option<(bool, i64, (usize, usize))> = None;
        let mut wy = m;
        while wy + n + m <= rs {
            let mut wx = m;
            while wx + n + m <= rs {
                let (mut sea, mut river, mut forest, mut steep, mut rise) = (0, 0, 0, 0_i64, 0_i64);
                for y in wy..wy + n {
                    for x in wx..wx + n {
                        let i = y * rs + x;
                        match region.water[i] {
                            Water::Sea => sea += 1,
                            Water::River => river += 1,
                            _ => {}
                        }
                        if region.biome[i].is_forest() {
                            forest += 1;
                        }
                        let up = (region.height[i + 1] - region.height[i])
                            .abs()
                            .max((region.height[i + rs] - region.height[i]).abs());
                        rise += i64::from(up);
                        if up > CHOICE_STEEP_CM {
                            steep += 1;
                        }
                    }
                }
                let cells = i64::try_from(n * n).expect("small");
                let share = forest * 100 / cells;
                if sea == 0 && river > 0 {
                    let wooded = (CHOICE_FOREST.0..=CHOICE_FOREST.1).contains(&share);
                    let score = steep + 2 * rise * 1000 / cells / (CELL * 100);
                    if best.is_none_or(|(w, s, _)| (wooded, score) > (w, s)) {
                        best = Some((wooded, score, (wx, wy)));
                    }
                }
                wx += CHOICE_STEP;
            }
            wy += CHOICE_STEP;
        }
        best.map_or(((rs - n) / 2, (rs - n) / 2), |(_, _, at)| at)
    }

    /// The window of `side` tiles (a multiple of 64) whose north-west
    /// corner is cell `corner` of `region`, cut from `continent`.
    pub fn cut(continent: &Continent, region: &Region, corner: (usize, usize), side: u32) -> Self {
        Self::cut_by(continent.seed, region, corner, side)
    }

    /// [`Window::cut`] keyed by `seed` alone: of the continent, the cut
    /// reads its seed and nothing else (checked on 6 December 2026), so a
    /// region made without a continent, from a recipe
    /// ([`super::recipe`]), is cut and refined the same way.
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    pub fn cut_by(seed: u64, region: &Region, corner: (usize, usize), side: u32) -> Self {
        assert!(
            side.is_multiple_of(CHUNK_SIZE) && i64::from(side) % CELL == 0,
            "a window of whole cells"
        );
        let n = i64::from(side) / CELL;
        let cells = n + 2 * MARGIN;
        let rs = i64::try_from(region.grid.side).expect("small");
        let (cx0, cy0) = (
            i64::try_from(corner.0).expect("small") - MARGIN,
            i64::try_from(corner.1).expect("small") - MARGIN,
        );
        assert!(
            cx0 >= 0 && cy0 >= 0 && cx0 + cells <= rs && cy0 + cells <= rs,
            "a window and its margin inside the region"
        );
        let per = i64::from(region::PER_CELL);
        let origin = (
            i64::from(region.origin.0) * per + cx0 + MARGIN,
            i64::from(region.origin.1) * per + cy0 + MARGIN,
        );
        let index = |x: i64, y: i64| usize::try_from((cy0 + y) * rs + cx0 + x).expect("inside");
        let total = usize::try_from(cells * cells).expect("small");
        let (mut height, mut hills, mut biome, mut lake) = (
            Vec::with_capacity(total),
            Vec::with_capacity(total),
            Vec::with_capacity(total),
            Vec::with_capacity(total),
        );
        for y in 0..cells {
            for x in 0..cells {
                let i = index(x, y);
                // A lake cell's ground is its surface: the hollow under
                // a lake is never seen, and read as ground it drew the
                // shore down under the lake's level (15 November 2026).
                height.push(if region.water[i] == Water::Lake {
                    region.surface[i]
                } else {
                    region.height[i]
                });
                hills.push(if region.alluvium[i] {
                    i32::try_from(HILLS_ON_ALLUVIUM).expect("small")
                } else {
                    1000
                });
                biome.push(region.biome[i]);
                lake.push(if region.water[i] == Water::Lake {
                    region.surface[i]
                } else {
                    NO_LAKE
                });
            }
        }
        // Absolute region cell → millimetres from the window's corner, at
        // the cell's centre.
        let mm = |g: (i64, i64)| {
            (
                (g.0 - origin.0) * CELL * 1000 + CELL * 500,
                (g.1 - origin.1) * CELL * 1000 + CELL * 500,
            )
        };

        // The rivers, along their natural courses, segment by segment.
        let mut stretches = Vec::new();
        let shift = (origin.0 * CELL * 1000, origin.1 * CELL * 1000);
        for stem in &region.stems {
            for pair in stem.nodes.windows(2) {
                let (u, v) = (pair[0], pair[1]);
                let (a, b) = (
                    (u.p.0 - shift.0, u.p.1 - shift.1),
                    (v.p.0 - shift.0, v.p.1 - shift.1),
                );
                let bank = (RIVER_BANK_M + RIVER_BANK_PER_DEPTH_M * u.depth / 100) * 1000;
                stretches.push(Stretch {
                    a,
                    b,
                    level: (u.level, v.level),
                    half: (u.half, v.half),
                    width: (u.width, v.width),
                    depth: (u.depth, v.depth),
                    bank,
                    kind: Kind::River,
                    ford: u.ford,
                    heading: heading(b.0 - a.0, b.1 - a.1),
                });
            }
        }
        let rivers = stretches.len();

        // The brooks, from cell to receiver.
        let brook_point = |gx: i64, gy: i64| {
            let jitter = |k: u64| {
                i64::try_from(roll(seed, purpose::PLAN_BROOK, &[key(gx), key(gy), k]) % 2001)
                    .expect("small")
                    * BROOK_JITTER_M
                    - 1000 * BROOK_JITTER_M
            };
            let c = mm((gx, gy));
            (c.0 + jitter(0), c.1 + jitter(1))
        };
        let rs_u = region.grid.side;
        let region_cell =
            |x: i64, y: i64| usize::try_from((cy0 + y) * rs + cx0 + x).expect("inside");
        let local = |i: usize| {
            (
                i64::try_from(i % rs_u).expect("small") - cx0,
                i64::try_from(i / rs_u).expect("small") - cy0,
            )
        };
        let is_brook = |x: i64, y: i64| {
            (0..cells).contains(&x)
                && (0..cells).contains(&y)
                && region.water[region_cell(x, y)] == Water::Brook
        };
        let river_stretches: Vec<Stretch> = stretches[..rivers].to_vec();
        // The region's rivers by where they lie: a brook reads only the
        // stretches near it (19 November 2026: each read scanned every
        // river stretch of the region, so the cut grew with the region
        // and the window's area together, 32 s for 8 km).
        let river_index = RiverIndex::new(&river_stretches);
        // The ground a brook runs on at a point (window mm): the window's,
        // drawn down to the rivers' banks (before 15 November 2026 the raw
        // ground: beside a river falling 15 %, a brook's source read the
        // ground 2.5 m under the river's surface and the brook ran into
        // the river that far under it, (396, 467) of seed 14).
        let ground_under = |p: (i64, i64)| -> i64 {
            pulled(
                ground_of(
                    seed,
                    origin,
                    cells,
                    &height,
                    &hills,
                    p.0.div_euclid(1000),
                    p.1.div_euclid(1000),
                ),
                p,
                river_index.reaching(p).map(|k| &river_stretches[k]),
            )
        };
        // Where a cell's water goes, by what its receiver is: the point
        // (window mm), or none on land or sea; a brook's point, a
        // river's point nearest to where the water comes `from` (before
        // 15 November 2026, nearest to the receiver's centre: a brook
        // beside a falling river's lower reach ran up along it to join
        // the higher one, 2 m under its surface, (396, 467) of seed
        // 14), a lake's centre; with the water's level there for a river
        // or a lake.
        let target_of = |r: usize, from: (i64, i64)| -> Option<((i64, i64), Option<i64>)> {
            let (lx, ly) = local(r);
            let (gx, gy) = (lx + origin.0 - MARGIN, ly + origin.1 - MARGIN);
            match region.water[r] {
                Water::Brook => Some((brook_point(gx, gy), None)),
                Water::River => {
                    let c = from;
                    let best = river_index.nearest(&river_stretches, c).map(|k| {
                        let s = &river_stretches[k];
                        let Probe { d, level, .. } = s.probe(c);
                        let (dx, dy) = (s.b.0 - s.a.0, s.b.1 - s.a.1);
                        let len2 = (dx * dx + dy * dy).max(1);
                        let t = ((c.0 - s.a.0) * dx + (c.1 - s.a.1) * dy).clamp(0, len2);
                        (d, (s.a.0 + dx * t / len2, s.a.1 + dy * t / len2), level)
                    });
                    Some(
                        best.map_or((c, Some(i64::from(region.surface[r]))), |(_, p, level)| {
                            (p, Some(level))
                        }),
                    )
                }
                Water::Lake => Some((mm((gx, gy)), Some(i64::from(region.surface[r])))),
                Water::Land | Water::Sea => None,
            }
        };
        // A cell's meandered line to its receiver, cut where it first
        // enters a river's water, with the river's level there (before
        // 15 November 2026 it ran on to the river's point, up to a cell
        // along the river, metres under its surface where the river
        // fell).
        let meander_of = |i: usize, from: (i64, i64), r: usize, to: (i64, i64)| {
            let (ax, ay) = (
                i64::try_from(i % rs_u).expect("small"),
                i64::try_from(i / rs_u).expect("small"),
            );
            let (bx, by) = (
                i64::try_from(r % rs_u).expect("small"),
                i64::try_from(r / rs_u).expect("small"),
            );
            let keys = [
                key(i64::from(region.origin.0) * per + ax),
                key(i64::from(region.origin.1) * per + ay),
                key(i64::from(region.origin.0) * per + bx),
                key(i64::from(region.origin.1) * per + by),
            ];
            let mut points = course::meander_line(
                seed,
                purpose::PLAN_BROOK,
                &keys,
                from,
                to,
                BROOK_MEANDER_DEPTH,
                BROOK_MEANDER_PER_MILLE,
            );
            // The first point of the line, walked a metre at a time,
            // within a river's water, and the river's level there: among
            // the river stretches near the line's span.
            let (lo, hi) = points.iter().fold(
                ((i64::MAX, i64::MAX), (i64::MIN, i64::MIN)),
                |(lo, hi), &(x, y)| ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))),
            );
            let near: Vec<&Stretch> = river_index
                .over(lo, hi)
                .into_iter()
                .map(|k| &river_stretches[k])
                .filter(|s| {
                    let w = s.widest();
                    s.a.0.max(s.b.0) + w >= lo.0
                        && s.a.0.min(s.b.0) - w <= hi.0
                        && s.a.1.max(s.b.1) + w >= lo.1
                        && s.a.1.min(s.b.1) - w <= hi.1
                })
                .collect();
            let river_at = |p: (i64, i64)| -> Option<(i64, i64)> {
                let mut hit: Option<(i64, i64)> = None;
                for s in &near {
                    let probe = s.probe(p);
                    if probe.d <= probe.half && hit.is_none_or(|(d, _)| probe.d < d) {
                        hit = Some((probe.d, probe.level));
                    }
                }
                hit
            };
            let mut river = None;
            'walk: for k in 1..points.len() {
                let (u, v) = (points[k - 1], points[k]);
                let steps = (line_length(u, v) / 1000).max(1);
                for n in 1..=steps {
                    let p = (u.0 + (v.0 - u.0) * n / steps, u.1 + (v.1 - u.1) * n / steps);
                    if let Some((_, level)) = river_at(p) {
                        points.truncate(k);
                        points.push(p);
                        river = Some(level);
                        break 'walk;
                    }
                }
            }
            // Three points at least: the cut below needs them.
            while points.len() < 3 {
                let (u, v) = (points[0], points[1]);
                points.insert(1, (i64::midpoint(u.0, v.0), i64::midpoint(u.1, v.1)));
            }
            (points, river)
        };
        // A brook runs on the ground the window draws, read at its own
        // point, not at its cell's centre (on a flank the ground falls
        // metres within a cell), and never rises: a point's level is the
        // lowest of its ground and of every brook point upstream of it
        // whose line reaches it (one cut short by a river lowers nothing
        // beyond the river), so two brooks meeting at a point meet at one
        // level (a window of the mountains stepped 3 m where they did
        // not, 15 November 2026).
        let mut brook_level = vec![i64::MAX; total];
        let mut reaches = vec![false; total];
        for y in 0..cells {
            for x in 0..cells {
                if !is_brook(x, y) {
                    continue;
                }
                let i = usize::try_from(y * cells + x).expect("small");
                let p = brook_point(origin.0 - MARGIN + x, origin.1 - MARGIN + y);
                brook_level[i] = ground_under(p);
                let r = region.receiver[region_cell(x, y)] as usize;
                if r != region_cell(x, y)
                    && let Some((to, _)) = target_of(r, p)
                {
                    reaches[i] = meander_of(region_cell(x, y), p, r, to).1.is_none();
                }
            }
        }
        loop {
            let mut changed = false;
            for y in 0..cells {
                for x in 0..cells {
                    if !is_brook(x, y) {
                        continue;
                    }
                    let (rx, ry) = local(region.receiver[region_cell(x, y)] as usize);
                    if (rx, ry) != (x, y) && is_brook(rx, ry) {
                        let (i, r) = (
                            usize::try_from(y * cells + x).expect("small"),
                            usize::try_from(ry * cells + rx).expect("small"),
                        );
                        if reaches[i] && brook_level[i] < brook_level[r] {
                            brook_level[r] = brook_level[i];
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let brook_level_at = |r: usize, fallback: i64| -> i64 {
            let (lx, ly) = local(r);
            if is_brook(lx, ly) {
                brook_level[usize::try_from(ly * cells + lx).expect("small")]
            } else {
                fallback
            }
        };
        // Where a cell's water goes: the point and the level at it. A
        // brook receiver past the margin has no settled level: its
        // ground, clamped to the margin, serves.
        let point_of = |r: usize, from: (i64, i64)| -> Option<((i64, i64), i64)> {
            let (p, level) = target_of(r, from)?;
            Some((
                p,
                level.unwrap_or_else(|| brook_level_at(r, ground_under(p))),
            ))
        };
        // A cell's meandered line to its receiver, each point with its
        // level: `(x, y, level)`, and whether it was cut short by a river.
        let line_of = |i: usize, from: ((i64, i64), i64), r: usize, to: ((i64, i64), i64)| {
            let (points, river) = meander_of(i, from.0, r, to.0);
            let last = points.len() - 1;
            // Into a river, the river's level where the line meets it,
            // even above the brook's own: a brook whose source lies
            // under the surface of the river it joins (a river falling
            // at its steepest keeps its surface over the region's ground
            // by up to half a cell's fall; the window's bank hides it)
            // rises to it over its last stretch. The one climb a brook
            // makes; the rivers in the air are the course's finding.
            let level_to = river.unwrap_or(to.1.min(from.1));
            // The level follows the ground under the line, never rising
            // and never under the receiver's level, which the last point
            // takes. Before 15 November 2026 it fell evenly along the
            // line: on a flank, the line's excursions across the slope
            // put the water up to 22 m under the ground or above it, and
            // the bank pulled the ground to it in walls ((629, 624) of
            // seed 14, 444 steps).
            let mut level = from.1;
            let line = points
                .iter()
                .enumerate()
                .map(|(k, &(x, y))| {
                    level = if k == last {
                        level_to
                    } else {
                        ground_under((x, y)).clamp(level_to.min(level), level)
                    };
                    (x, y, level)
                })
                .collect::<Vec<Levelled>>();
            (line, river.is_some())
        };
        // The cut of a line: the middle of the innermost piece after the
        // line's own midpoint, and the two halves either side of it.
        let cut = |line: &[Levelled]| -> (Vec<Levelled>, Vec<Levelled>) {
            let mid = line.len() / 2;
            let (a, b) = (line[mid], line[mid + 1]);
            let c = (
                i64::midpoint(a.0, b.0),
                i64::midpoint(a.1, b.1),
                i64::midpoint(a.2, b.2),
            );
            let mut head = line[..=mid].to_vec();
            head.push(c);
            let mut tail = vec![c];
            tail.extend_from_slice(&line[mid + 1..]);
            (head, tail)
        };
        let mut push_brook = |piece: &[Levelled]| {
            let mut piece = piece.to_vec();
            for _ in 0..BROOK_SMOOTH {
                piece = cut_corners_levelled(&piece);
            }
            for pair in piece.windows(2) {
                let (u, v) = (pair[0], pair[1]);
                if (u.0, u.1) == (v.0, v.1) {
                    continue;
                }
                stretches.push(Stretch {
                    a: (u.0, u.1),
                    b: (v.0, v.1),
                    level: (u.2, v.2),
                    half: (
                        (BROOK_HALF_MM, BROOK_HALF_MM),
                        (BROOK_HALF_MM, BROOK_HALF_MM),
                    ),
                    width: (2 * BROOK_HALF_MM, 2 * BROOK_HALF_MM),
                    depth: (0, 0),
                    bank: BROOK_BANK_M * 1000,
                    kind: Kind::Brook,
                    ford: false,
                    heading: heading(v.0 - u.0, v.1 - u.1),
                });
            }
        };
        for y in 0..cells {
            for x in 0..cells {
                let i = index(x, y);
                if region.water[i] != Water::Brook {
                    continue;
                }
                let r = region.receiver[i] as usize;
                if r == i {
                    continue;
                }
                let (gx, gy) = (origin.0 - MARGIN + x, origin.1 - MARGIN + y);
                let from = (
                    brook_point(gx, gy),
                    brook_level[usize::try_from(y * cells + x).expect("small")],
                );
                let Some(to) = point_of(r, from.0) else {
                    continue;
                };
                let (line, cut_short) = line_of(i, from, r, to);
                let (head, tail) = cut(&line);
                // A source's head: no brook drains into this cell.
                let (cx, cy) = region.grid.xy(i);
                let source = !super::NEIGHBOURS.iter().any(|&(dx, dy, _)| {
                    region.grid.inside(cx + dx, cy + dy) && {
                        let n = region.grid.index(cx + dx, cy + dy);
                        region.water[n] == Water::Brook && region.receiver[n] as usize == i
                    }
                });
                if source {
                    push_brook(&head);
                }
                // The piece: through the receiver's point and on to the
                // middle of the receiver's own line, where it is a brook
                // with a receiver of its own.
                let mut piece = tail;
                let rr = region.receiver[r] as usize;
                if !cut_short
                    && region.water[r] == Water::Brook
                    && rr != r
                    && let Some(beyond) = point_of(rr, to.0)
                {
                    let (next, _) = line_of(r, to, rr, beyond);
                    let (next_head, _) = cut(&next);
                    piece.extend_from_slice(&next_head[1..]);
                }
                push_brook(&piece);
            }
        }

        // Each stretch, filed under the chunks its bank reaches; the
        // region's river stretches reaching none are dropped.
        let chunks = i64::from(side / CHUNK_SIZE);
        let chunk_mm = i64::from(CHUNK_SIZE) * 1000;
        stretches.retain(|s| {
            let reach = s.widest() + s.bank;
            let lo = |a: i64, b: i64| ((a.min(b) - reach).div_euclid(chunk_mm)).max(0);
            let hi = |a: i64, b: i64| ((a.max(b) + reach).div_euclid(chunk_mm)).min(chunks - 1);
            s.kind == Kind::Brook
                || (lo(s.a.0, s.b.0) <= hi(s.a.0, s.b.0) && lo(s.a.1, s.b.1) <= hi(s.a.1, s.b.1))
        });
        let by_chunk = filed(&stretches, side);
        let mut window = Self {
            seed,
            side,
            origin,
            cells,
            height,
            hills,
            biome,
            lake,
            stretches,
            by_chunk,
            camp: (side / 2, side / 2),
        };
        window.camp = window.find_camp();
        window
    }

    /// Tiles a side.
    pub fn side(&self) -> u32 {
        self.side
    }

    /// The window's north-west corner, in absolute region cells.
    pub fn origin(&self) -> (i64, i64) {
        self.origin
    }

    /// The window's north-west corner in the continent's tiles: where
    /// the map cut from it lies on the world ([`crate::Map::origin`]).
    #[must_use]
    pub fn tile_origin(&self) -> (i32, i32) {
        (
            i32::try_from(self.origin.0 * CELL).expect("the continent fits in i32 tiles"),
            i32::try_from(self.origin.1 * CELL).expect("the continent fits in i32 tiles"),
        )
    }

    /// The continent's tile under the window's tile `(x, y)`: what the
    /// noises are keyed on, so two windows draw the same hills and
    /// borders on the same ground and different ones elsewhere.
    fn world(&self, x: i64, y: i64) -> (i64, i64) {
        (x + self.origin.0 * CELL, y + self.origin.1 * CELL)
    }

    /// The camp: dry, gentle ground near a river, the nearest such to the
    /// window's centre, unless set ([`Window::with_camp`]).
    pub fn camp(&self) -> (u32, u32) {
        self.camp
    }

    /// The same window with its camp at `at`, or at the nearest dry tile
    /// (no water, no lake's shore) when `at` is wet: the vivarium's camps
    /// are chosen on the atlas, by the cell, not found from the centre.
    ///
    /// # Panics
    ///
    /// When `at` is off the window.
    #[must_use]
    pub fn with_camp(mut self, at: (u32, u32)) -> Self {
        assert!(at.0 < self.side && at.1 < self.side, "a camp on the window");
        let side = i64::from(self.side);
        let (cx, cy) = (i64::from(at.0), i64::from(at.1));
        let dry = |x: i64, y: i64| {
            (1..side - 1).contains(&x)
                && (1..side - 1).contains(&y)
                && self.wet(x, y).is_none()
                && self.lake_at(x, y).0 == 0
        };
        let mut r = 0;
        while r < side {
            for dy in -r..=r {
                for dx in -r..=r {
                    if (dx.abs() == r || dy.abs() == r) && dry(cx + dx, cy + dy) {
                        self.camp = (
                            u32::try_from(cx + dx).expect("inside"),
                            u32::try_from(cy + dy).expect("inside"),
                        );
                        return self;
                    }
                }
            }
            r += 1;
        }
        self.camp = at;
        self
    }

    /// The rivers run on to the lakes they come into and leave, at the
    /// metre: a river's end in a lake's cell but short of its water, as
    /// the shore is drawn at the metre ([`Window::lake_at`], between the
    /// cells and ragged), runs on to the nearest of its water, falling to
    /// the lake's level (an outlet rising from it). A recipe's rivers end
    /// at the region's shore, a 64 m cell; before 8 December 2026 the
    /// gorge's river of C′ stopped 15 m short of the lake, a strip of dry
    /// land the tribes crossed by instead of the fords.
    #[must_use]
    pub(crate) fn with_rivers_at_their_lakes(mut self) -> Self {
        for (k, into) in self.river_ends_in_lakes() {
            let s = self.stretches[k];
            let e = if into { s.b } else { s.a };
            let Some((q, lake)) = self.nearest_lake_water(e) else {
                continue;
            };
            let pick = |v: (i64, i64)| if into { v.1 } else { v.0 };
            let half = if into { s.half.1 } else { s.half.0 };
            let level = pick(s.level);
            let (a, b, levels) = if into {
                (e, q, (level, level.min(lake)))
            } else {
                (q, e, (level.max(lake), level))
            };
            self.stretches.push(Stretch {
                a,
                b,
                level: levels,
                half: (half, half),
                width: (pick(s.width), pick(s.width)),
                depth: (pick(s.depth), pick(s.depth)),
                bank: s.bank,
                kind: Kind::River,
                ford: false,
                heading: heading(b.0 - a.0, b.1 - a.1),
            });
        }
        self.by_chunk = filed(&self.stretches, self.side);
        self
    }

    /// Checks every river coming into a lake or leaving one touches its
    /// water at the metre: a path of river's or lake's water, tile to
    /// tile by their sides, from its end to the lake.
    ///
    /// # Errors
    ///
    /// The river stopping short, with where.
    pub(crate) fn rivers_touch_their_lakes(&self) -> Result<(), String> {
        for (k, into) in self.river_ends_in_lakes() {
            let s = &self.stretches[k];
            let e = if into { s.b } else { s.a };
            let start = (e.0.div_euclid(1000), e.1.div_euclid(1000));
            let side = i64::from(self.side);
            let near = |t: (i64, i64)| {
                (t.0 - start.0).abs() <= 2 * CELL
                    && (t.1 - start.1).abs() <= 2 * CELL
                    && (0..side).contains(&t.0)
                    && (0..side).contains(&t.1)
            };
            let mut seen = std::collections::BTreeSet::from([start]);
            let mut todo = vec![start];
            let mut touches = false;
            while let Some(t) = todo.pop() {
                if self.lake_at(t.0, t.1).0 > 500 {
                    touches = true;
                    break;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (t.0 + dx, t.1 + dy);
                    if near(n)
                        && !seen.contains(&n)
                        && self
                            .wet(n.0, n.1)
                            .is_some_and(|w| matches!(w.terrain, Terrain::Water | Terrain::Ford))
                    {
                        seen.insert(n);
                        todo.push(n);
                    }
                }
            }
            if !touches {
                return Err(format!(
                    "the river {} the lake at ({}, {}) m stops short of its water",
                    if into { "coming into" } else { "leaving" },
                    start.0,
                    start.1
                ));
            }
        }
        Ok(())
    }

    /// The rivers' ends by a lake: `(stretch, into)`, the stretch's end
    /// (`b` where a river comes `into` a lake, else `a`) in a lake's cell
    /// or within reach of its water, no river stretch going on from it.
    fn river_ends_in_lakes(&self) -> Vec<(usize, bool)> {
        let rivers = || {
            self.stretches
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == Kind::River)
        };
        let starts: std::collections::BTreeSet<(i64, i64)> = rivers().map(|(_, s)| s.a).collect();
        let ends: std::collections::BTreeSet<(i64, i64)> = rivers().map(|(_, s)| s.b).collect();
        let by_lake = |p: (i64, i64)| {
            let (x, y) = (p.0.div_euclid(1000), p.1.div_euclid(1000));
            self.cell(&self.lake, x.div_euclid(CELL), y.div_euclid(CELL)) != NO_LAKE
                || self.lake_at(x, y).0 > 0
        };
        let mut found = Vec::new();
        for (k, s) in rivers() {
            if !starts.contains(&s.b) && by_lake(s.b) {
                found.push((k, true));
            }
            if !ends.contains(&s.a) && by_lake(s.a) {
                found.push((k, false));
            }
        }
        found
    }

    /// The lake's water nearest to `p` (window mm) within two cells, if
    /// `p`'s tile is not on it already: the middle of its tile (mm), and
    /// the lake's level there (cm).
    fn nearest_lake_water(&self, p: (i64, i64)) -> Option<((i64, i64), i64)> {
        let (x, y) = (p.0.div_euclid(1000), p.1.div_euclid(1000));
        if self.lake_at(x, y).0 > 500 {
            return None;
        }
        let mut best: Option<(i64, (i64, i64), i64)> = None;
        for dy in -2 * CELL..=2 * CELL {
            for dx in -2 * CELL..=2 * CELL {
                let d2 = dx * dx + dy * dy;
                if best.is_some_and(|b| b.0 <= d2) {
                    continue;
                }
                let (share, level) = self.lake_at(x + dx, y + dy);
                if share > 500 {
                    best = Some((d2, (x + dx, y + dy), level));
                }
            }
        }
        best.map(|(_, t, level)| ((t.0 * 1000 + 500, t.1 * 1000 + 500), level))
    }

    /// The value of a cell grid at cell `(i, j)` of the window (0 is the
    /// window's first cell), clamped to the margins.
    fn cell<T: Copy>(&self, grid: &[T], i: i64, j: i64) -> T {
        cell_of(grid, self.cells, i, j)
    }

    /// A cell grid read at tile `(x, y)` by Catmull-Rom between the cells'
    /// centres.
    fn smooth_at(value: impl Fn(i64, i64) -> i64, x: i64, y: i64) -> i64 {
        cubic(value, CELL, x - CELL / 2, y - CELL / 2)
    }

    /// The ground at tile `(x, y)` before the water: the region's and the
    /// small hills (cm).
    fn ground(&self, x: i64, y: i64) -> i64 {
        ground_of(
            self.seed,
            self.origin,
            self.cells,
            &self.height,
            &self.hills,
            x,
            y,
        )
    }

    /// The share of lake around tile `(x, y)`, per mille (above 500 is a
    /// lake), and the lowest level of the lakes it reads.
    fn lake_at(&self, x: i64, y: i64) -> (i64, i64) {
        let (x, y) = self.ragged(x, y, 2, SHORE_SHIFT_M, SHORE_WANDER_CELLS);
        let share = Self::smooth_at(
            |i, j| {
                if self.cell(&self.lake, i, j) == NO_LAKE {
                    0
                } else {
                    1000
                }
            },
            x,
            y,
        );
        if share <= 0 {
            return (0, 0);
        }
        let (i, j) = (
            (x - CELL / 2).div_euclid(CELL),
            (y - CELL / 2).div_euclid(CELL),
        );
        let mut level = i64::MAX;
        for b in -1..=2 {
            for a in -1..=2 {
                let l = self.cell(&self.lake, i + a, j + b);
                if l != NO_LAKE {
                    level = level.min(i64::from(l));
                }
            }
        }
        (share, level)
    }

    /// The stretches whose bank reaches tile `(x, y)`.
    fn stretches_near(&self, x: i64, y: i64) -> impl Iterator<Item = &Stretch> {
        let side = i64::from(CHUNK_SIZE);
        let chunks = i64::from(self.side / CHUNK_SIZE);
        let (cx, cy) = (x.div_euclid(side), y.div_euclid(side));
        let list: &[u32] = if (0..chunks).contains(&cx) && (0..chunks).contains(&cy) {
            &self.by_chunk[usize::try_from(cy * chunks + cx).expect("inside")]
        } else {
            &[]
        };
        list.iter().map(|&k| &self.stretches[k as usize])
    }

    /// The water on tile `(x, y)`, if any: a lake first, else the lowest
    /// of the stretches covering it for what it is (a ford, how deep,
    /// its current), at a level that is the mean of all the stretches
    /// covering it, each weighted by how far within its water the tile
    /// lies. The lowest alone gave a tile the level of a stretch half a
    /// width downstream (a steep river's stretches reach a tile through
    /// their ends): 1.9 m under the water beside it ((178, 659) of seed
    /// 14, 15 November 2026).
    pub fn wet(&self, x: i64, y: i64) -> Option<Wet> {
        let (share, level) = self.lake_at(x, y);
        if share > 500 {
            return Some(Wet {
                terrain: Terrain::Water,
                depth: 2,
                current: 0,
                level,
            });
        }
        let p = (x * 1000 + 500, y * 1000 + 500);
        let mut best: Option<Wet> = None;
        let (mut weighted, mut weights) = (0_i64, 0_i64);
        for s in self.stretches_near(x, y) {
            let probe = s.probe(p);
            if probe.d > probe.half {
                continue;
            }
            let w = probe.half - probe.d + 1;
            weighted += w * probe.level;
            weights += w;
            if best.is_some_and(|b| b.level <= probe.level) {
                continue;
            }
            let (terrain, depth, speed) = match s.kind {
                Kind::River if s.ford || probe.depth <= FORD_DEPTH_CM => {
                    (Terrain::Ford, 1, probe.speed * FORD_SPEED_PER_MILLE / 1000)
                }
                Kind::River => (
                    Terrain::Water,
                    u8::try_from((probe.depth / 50).clamp(2, 12)).expect("small"),
                    probe.speed,
                ),
                Kind::Brook => (Terrain::Brook, 1, i64::from(BROOK_SPEED)),
            };
            best = Some(Wet {
                terrain,
                depth,
                current: current_code(
                    s.heading,
                    u16::try_from(speed.clamp(1, 1000)).expect("small"),
                ),
                level: probe.level,
            });
        }
        if let Some(wet) = &mut best {
            wet.level = weighted / weights;
        }
        best
    }

    /// The height of tile `(x, y)`, in centimetres: a water's level on
    /// water; elsewhere the ground, drawn down to the waters beside it
    /// over their banks.
    pub fn height_cm(&self, x: i64, y: i64) -> i64 {
        if let Some(wet) = self.wet(x, y) {
            return wet.level;
        }
        let mut h = self.ground(x, y);
        let (share, level) = self.lake_at(x, y);
        if share > 0 {
            let w = smooth((500 - share) * 2);
            h = level + (h - level) * w / 1000;
        }
        pulled(
            h,
            (x * 1000 + 500, y * 1000 + 500),
            self.stretches_near(x, y),
        )
    }

    /// The height of tile `(x, y)` in decimetres, as the wire carries it.
    pub fn height_dm(&self, x: i64, y: i64) -> i16 {
        let dm = (self.height_cm(x, y) + 5).div_euclid(10);
        i16::try_from(dm.clamp(i64::from(i16::MIN), i64::from(i16::MAX))).expect("clamped")
    }

    /// Is tile `(x, y)` in a forest's biome? Its border with the open
    /// ground wanders `EDGE_SHIFT_M` either way.
    pub fn wooded(&self, x: i64, y: i64) -> bool {
        self.biome(x, y).is_forest()
    }

    /// The biome of tile `(x, y)`: its region cell's, the borders between
    /// cells wandering `EDGE_SHIFT_M` either way (the same wandering as
    /// the forest's border, so a forest's edge and its open ground's
    /// trees agree on where the forest ends).
    pub fn biome(&self, x: i64, y: i64) -> Biome {
        let (sx, sy) = self.ragged(x, y, 0, EDGE_SHIFT_M, EDGE_WANDER_CELLS);
        self.cell(&self.biome, sx.div_euclid(CELL), sy.div_euclid(CELL))
    }

    /// The river's widths over the window, for a look at how the banks
    /// walk: the narrowest and the widest width (mm) of a river stretch
    /// wholly inside the window and off any ford, and the widest over the
    /// narrowest within 500 m of each other along a river (per mille).
    #[cfg(test)]
    pub(crate) fn river_breadth(&self) -> (i64, i64, i64) {
        let inside = |p: (i64, i64)| {
            let side = i64::from(self.side) * 1000;
            (0..side).contains(&p.0) && (0..side).contains(&p.1)
        };
        let (mut least, mut most) = (i64::MAX, 0);
        // The widths along the rivers, each river's run of stretches in
        // order through the window: `(how far along, width)`; a ford's
        // stretches count for the way along, not for the widths.
        let mut runs: Vec<(i64, Vec<(i64, i64)>)> = Vec::new();
        let mut last_end = None;
        for s in &self.stretches {
            if s.kind != Kind::River {
                continue;
            }
            if inside(s.a) && inside(s.b) {
                let step = isqrt(
                    u64::try_from((s.b.0 - s.a.0).pow(2) + (s.b.1 - s.a.1).pow(2))
                        .expect("a square"),
                );
                if last_end != Some(s.a) {
                    runs.push((0, Vec::new()));
                }
                let (along, run) = runs.last_mut().expect("one");
                *along += i64::try_from(step).expect("small");
                if !s.ford {
                    let w = s.half.0.0 + s.half.0.1;
                    least = least.min(w);
                    most = most.max(w);
                    run.push((*along, w));
                }
                last_end = Some(s.b);
            }
        }
        let mut spread = 0;
        for (_, run) in &runs {
            for (i, &(from, _)) in run.iter().enumerate() {
                let (mut lo, mut hi) = (i64::MAX, 0);
                for &(at, w) in &run[i..] {
                    if at - from > 500_000 {
                        break;
                    }
                    lo = lo.min(w);
                    hi = hi.max(w);
                }
                if hi > 0 {
                    spread = spread.max(hi * 1000 / lo);
                }
            }
        }
        (least, most, spread)
    }

    /// Where the window's brooks end, in tiles: the downstream end of
    /// every brook stretch that no other brook stretch starts from (the
    /// mouth on a river or a lake, or where the chain stops), for the
    /// safety net to check that each lies in water or off the window.
    #[cfg(test)]
    pub(crate) fn brook_ends(&self) -> Vec<(i64, i64)> {
        let starts: std::collections::BTreeSet<(i64, i64)> = self
            .stretches
            .iter()
            .filter(|s| s.kind == Kind::Brook)
            .map(|s| s.a)
            .collect();
        self.stretches
            .iter()
            .filter(|s| s.kind == Kind::Brook && !starts.contains(&s.b))
            .map(|s| (s.b.0.div_euclid(1000), s.b.1.div_euclid(1000)))
            .collect()
    }

    /// The brook stretches, for the tests.
    #[cfg(test)]
    fn brook_stretches(&self) -> Vec<Stretch> {
        self.stretches
            .iter()
            .filter(|s| s.kind == Kind::Brook)
            .copied()
            .collect()
    }

    /// Tile `(x, y)` shifted up to `reach` metres either way by a noise
    /// of its own (`k`, two octaves of `cells` tiles), so a border read
    /// there wanders.
    fn ragged(&self, x: i64, y: i64, k: u64, reach: i64, cells: (u32, u32)) -> (i64, i64) {
        let (wx, wy) = self.world(x, y);
        let shift = |k: u64| {
            let s = roll(self.seed, purpose::PLAN_EDGE, &[k]);
            let (xi, yi) = (
                i32::try_from(wx).expect("the continent fits in i32 tiles"),
                i32::try_from(wy).expect("the continent fits in i32 tiles"),
            );
            let n = (i64::from(noise(s, cells.0, xi, yi)) - 500) * 2
                + i64::from(noise(s ^ 1, cells.1, xi, yi))
                - 500;
            n * reach / 1500
        };
        (x + shift(k), y + shift(k + 1))
    }

    /// Every wet tile, row by row: `(x, y, wet)`. The whole window at
    /// once, for the sheets and the tests: the map asks chunk by chunk
    /// (`Window::waters_of_chunk`).
    pub fn waters(&self) -> Vec<(u32, u32, Wet)> {
        let side = i64::from(self.side);
        let mut found: BTreeMap<(i64, i64), Wet> = BTreeMap::new();
        self.wet_candidates((0, 0, side, side), self.stretches.iter(), |x, y| {
            if !found.contains_key(&(y, x))
                && let Some(wet) = self.wet(x, y)
            {
                found.insert((y, x), wet);
            }
        });
        found
            .into_iter()
            .map(|((y, x), wet)| {
                (
                    u32::try_from(x).expect("inside"),
                    u32::try_from(y).expect("inside"),
                    wet,
                )
            })
            .collect()
    }

    /// The wet tiles of chunk `(cx, cy)` of the window, row by row: those
    /// of [`Window::waters`] lying in it, found from the stretches filed
    /// under the chunk and the lakes beside its cell alone, so the map
    /// makes its water chunk by chunk with no scan of the whole window
    /// (19 November 2026: the scan was 3 to 8 s of the vivarium's
    /// birth). Empty off the window.
    pub(crate) fn waters_of_chunk(&self, cx: u32, cy: u32) -> Vec<(u32, u32, Wet)> {
        let chunks = self.side / CHUNK_SIZE;
        if cx >= chunks || cy >= chunks {
            return Vec::new();
        }
        let (x0, y0) = (i64::from(cx * CHUNK_SIZE), i64::from(cy * CHUNK_SIZE));
        let side = i64::from(CHUNK_SIZE);
        let mut seen = [false; (CHUNK_SIZE * CHUNK_SIZE) as usize];
        let filed = &self.by_chunk[(cy * chunks + cx) as usize];
        self.wet_candidates(
            (x0, y0, x0 + side, y0 + side),
            filed.iter().map(|&k| &self.stretches[k as usize]),
            |x, y| {
                seen[usize::try_from((y - y0) * side + x - x0).expect("in the chunk")] = true;
            },
        );
        let mut found = Vec::new();
        for (k, _) in seen.iter().enumerate().filter(|(_, seen)| **seen) {
            let k = i64::try_from(k).expect("small");
            let (x, y) = (x0 + k % side, y0 + k / side);
            if let Some(wet) = self.wet(x, y) {
                found.push((
                    u32::try_from(x).expect("inside"),
                    u32::try_from(y).expect("inside"),
                    wet,
                ));
            }
        }
        found
    }

    /// The tiles of `x0..x1` × `y0..y1` (clipped to the window) that may
    /// be wet, each as `look(x, y)`, some more than once: within the water
    /// of one of `stretches`, or in a cell of a lake or beside one. Every
    /// wet tile is among them; [`Window::wet`] says which are.
    fn wet_candidates<'a>(
        &self,
        (x0, y0, x1, y1): (i64, i64, i64, i64),
        stretches: impl Iterator<Item = &'a Stretch>,
        mut look: impl FnMut(i64, i64),
    ) {
        let side = i64::from(self.side);
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(side), y1.min(side));
        for s in stretches {
            let widest = s.widest();
            let lo = |a: i64, b: i64| (a.min(b) - widest).div_euclid(1000);
            let hi = |a: i64, b: i64| (a.max(b) + widest).div_euclid(1000);
            for y in lo(s.a.1, s.b.1).max(y0)..=hi(s.a.1, s.b.1).min(y1 - 1) {
                for x in lo(s.a.0, s.b.0).max(x0)..=hi(s.a.0, s.b.0).min(x1 - 1) {
                    let probe = s.probe((x * 1000 + 500, y * 1000 + 500));
                    if probe.d <= probe.half {
                        look(x, y);
                    }
                }
            }
        }
        // The lakes: the tiles of their cells and the cells around.
        let n = self.cells - 2 * MARGIN;
        let (i0, i1) = (
            x0.div_euclid(CELL).max(-1),
            (x1 - 1).div_euclid(CELL).min(n),
        );
        let (j0, j1) = (
            y0.div_euclid(CELL).max(-1),
            (y1 - 1).div_euclid(CELL).min(n),
        );
        for j in j0..=j1 {
            for i in i0..=i1 {
                let near_lake = (-1..=1)
                    .any(|b| (-1..=1).any(|a| self.cell(&self.lake, i + a, j + b) != NO_LAKE));
                if !near_lake {
                    continue;
                }
                for y in (j * CELL).max(y0)..((j + 1) * CELL).min(y1) {
                    for x in (i * CELL).max(x0)..((i + 1) * CELL).min(x1) {
                        look(x, y);
                    }
                }
            }
        }
    }

    /// The camp: searched in growing squares from the window's centre,
    /// every 4 m, the first dry tile [`CAMP_WATER_M`] from a river whose
    /// ground is gentle around.
    fn find_camp(&self) -> (u32, u32) {
        let side = i64::from(self.side);
        let centre = side / 2;
        let fits = |x: i64, y: i64| {
            if x < 1 || y < 1 || x >= side - 1 || y >= side - 1 || self.wet(x, y).is_some() {
                return false;
            }
            if self.lake_at(x, y).0 > 0 {
                return false;
            }
            let p = (x * 1000 + 500, y * 1000 + 500);
            let near = self
                .stretches_near(x, y)
                .filter(|s| s.kind == Kind::River)
                .map(|s| {
                    let probe = s.probe(p);
                    probe.d - probe.half
                })
                .min()
                .unwrap_or(i64::MAX);
            if !(CAMP_WATER_M.0 * 1000..=CAMP_WATER_M.1 * 1000).contains(&near) {
                return false;
            }
            let h = i64::from(self.height_dm(x, y));
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(dx, dy)| {
                (i64::from(self.height_dm(x + dx, y + dy)) - h).abs() <= CAMP_FLAT_DM
            })
        };
        let mut r = 0;
        while r < centre {
            for dy in (-r..=r).step_by(4) {
                for dx in (-r..=r).step_by(4) {
                    if (dx.abs() == r || dy.abs() == r) && fits(centre + dx, centre + dy) {
                        return (
                            u32::try_from(centre + dx).expect("inside"),
                            u32::try_from(centre + dy).expect("inside"),
                        );
                    }
                }
            }
            r += 4;
        }
        (self.side / 2, self.side / 2)
    }
}

#[cfg(test)]
mod tests {
    //! The windows are keyed on the continent (D39): two cells differ, and
    //! the same ground drawn through two windows holds the same things.
    //! Before 15 November 2026 every window held the same woods.

    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::content::Species;
    use crate::flora;
    use crate::geology::Geology;
    use crate::map::{ChunkPos, Map, Pos};
    use crate::open_ground::OpenGround;
    use crate::plan::net::{content, continent, sample, zone_map, zone_window};
    use crate::plan::{VIVARIUM_SEED, ZONE_2};
    use crate::trees;

    /// The trees of the chunks `chunks` of `map`: foot (mm) and kind.
    fn trees_of(
        map: &Map,
        species: &[Species],
        open: &OpenGround,
        chunks: impl Iterator<Item = (i32, i32)>,
    ) -> BTreeSet<(i32, i32, usize)> {
        let seed = VIVARIUM_SEED;
        chunks
            .flat_map(|(cx, cy)| trees::trees_in(map, species, open, seed, ChunkPos::new(cx, cy)))
            .map(|t| (t.at.x, t.at.y, t.species))
            .collect()
    }

    /// The chunks of the square from chunk `lo` to chunk `hi` excluded.
    fn block(lo: i32, hi: i32) -> impl Iterator<Item = (i32, i32)> {
        (lo..hi).flat_map(move |cy| (lo..hi).map(move |cx| (cx, cy)))
    }

    #[test]
    fn two_cells_of_the_continent_hold_different_woods() {
        let c = continent();
        let (species, open) = content();
        // The vivarium's cell and the next sampled cell in a forest biome.
        let cells = sample(c);
        let a = cells[0];
        let b = *cells
            .iter()
            .find(|&&cell| cell != a && c.biome[c.grid.index(cell.0, cell.1)].is_forest())
            .expect("a second forest cell");
        // The vivarium's cell is the shared one.
        assert_eq!(a, ZONE_2.cell);
        let mb = Map::on_window(Window::of_cell(c, b), c.seed);
        let maps = [zone_map(), &mb];
        // The density of trees, tile by tile over the whole window: the
        // same drawing would agree everywhere.
        let side = i32::try_from(maps[0].width()).expect("small");
        let mut same = 0_u64;
        for y in 0..side {
            for x in 0..side {
                let p = Pos::new(x, y);
                same += u64::from(maps[0].trees(p) == maps[1].trees(p));
            }
        }
        let share = same * 1000 / u64::try_from(side * side).expect("positive");
        assert!(
            share < 900,
            "{share} per mille of the tiles hold the same density"
        );
        // The trees of the heart of each window, foot by foot.
        let [ta, tb] = maps
            .iter()
            .map(|m| trees_of(m, &species, &open, block(24, 40)))
            .collect::<Vec<_>>()
            .try_into()
            .expect("two");
        assert!(
            ta.len() > 200 && tb.len() > 200,
            "{} and {} trees",
            ta.len(),
            tb.len()
        );
        let common = ta.intersection(&tb).count();
        assert!(
            common * 10 < ta.len().min(tb.len()),
            "{common} trees of {} and {} stand at the same foot in cells {a:?} and {b:?}",
            ta.len(),
            tb.len()
        );
    }

    /// The brooks of the vivarium's cell meander and run downhill: each
    /// piece of a brook follows the piece before without a corner (no
    /// turn over 60°) and without climbing, no reach of a brook stays
    /// within a metre of a chord over 64 m (the region's cell: before
    /// 15 November 2026 a brook ran straight from cell centre to cell
    /// centre, in 45° diagonals and right angles), and the pieces are a
    /// few metres long at most.
    /// A lake's shore wanders without running back on itself: along
    /// either axis, the point a tile reads its lake share at never moves
    /// back from one tile to the next (`SHORE_WANDER_CELLS`; it may stall
    /// a tile where the wander crosses a whole metre). Before
    /// 15 November 2026 it wandered as fast as the forest's border and
    /// folded, and the shore's slope held pits of 2 to 3 dm ((390, 476)
    /// of seed 14).
    /// The river index gives what a scan of every stretch gives: the
    /// stretches whose bank reaches a point or a box among its own, and
    /// the same nearest, the first by rank on a tie; near the stretches,
    /// far from them and off the index.
    #[test]
    fn the_river_index_reads_as_a_scan_of_every_stretch() {
        let mut state = 7_u64;
        let mut next = |n: i64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i64::try_from((state >> 33) % u64::try_from(n).expect("positive")).expect("small")
        };
        let area = 20_000_000;
        let mut stretches = Vec::new();
        for k in 0..3000 {
            // Rivers in runs of short stretches, and a few long ones.
            let a = (next(area), next(area));
            let reach = if k % 50 == 0 { 400_000 } else { 30_000 };
            let b = (a.0 + next(2 * reach) - reach, a.1 + next(2 * reach) - reach);
            let half = (next(60_000), next(60_000));
            stretches.push(Stretch {
                a,
                b,
                level: (0, 0),
                half: (half, (half.1, half.0)),
                width: (half.0 + half.1, half.0 + half.1),
                depth: (100, 100),
                bank: next(40_000),
                kind: Kind::River,
                ford: false,
                heading: 0,
            });
        }
        // Two stretches the same: a tie on the nearest.
        stretches.push(stretches[10]);
        let index = RiverIndex::new(&stretches);
        for _ in 0..4000 {
            let p = (next(2 * area) - area / 2, next(2 * area) - area / 2);
            let reaching: Vec<usize> = index.reaching(p).collect();
            assert!(reaching.is_sorted());
            for (k, s) in stretches.iter().enumerate() {
                let (x0, y0, x1, y1) = RiverIndex::reach(s);
                if (x0..=x1).contains(&p.0) && (y0..=y1).contains(&p.1) {
                    assert!(reaching.contains(&k), "{k} reaches {p:?}");
                }
            }
            let scan =
                stretches
                    .iter()
                    .enumerate()
                    .fold(None, |best: Option<(i64, usize)>, (k, s)| {
                        let d = s.probe(p).d;
                        if best.is_none_or(|(bd, _)| d < bd) {
                            Some((d, k))
                        } else {
                            best
                        }
                    });
            assert_eq!(index.nearest(&stretches, p), scan.map(|(_, k)| k), "{p:?}");
            let hi = (p.0 + next(300_000), p.1 + next(300_000));
            let over = index.over(p, hi);
            assert!(over.is_sorted() && over.windows(2).all(|w| w[0] != w[1]));
            for (k, s) in stretches.iter().enumerate() {
                let w = s.widest();
                if s.a.0.max(s.b.0) + w >= p.0
                    && s.a.0.min(s.b.0) - w <= hi.0
                    && s.a.1.max(s.b.1) + w >= p.1
                    && s.a.1.min(s.b.1) - w <= hi.1
                {
                    assert!(over.contains(&k), "{k} over {p:?}..{hi:?}");
                }
            }
        }
        // The tie: the first of the two is the nearest at its own end.
        assert_eq!(index.nearest(&stretches, stretches[10].a), Some(10));
        assert_eq!(RiverIndex::new(&[]).nearest(&[], (5, 5)), None);
    }

    #[test]
    fn the_lake_shore_never_runs_back_on_itself() {
        let w = zone_window();
        let side = i64::from(w.side());
        let (mut back, mut folds) = (0, 0);
        for y in (0..side - 1).step_by(7) {
            for x in (0..side - 1).step_by(7) {
                let shore = |x, y| w.ragged(x, y, 2, SHORE_SHIFT_M, SHORE_WANDER_CELLS);
                let (here, east, south) = (shore(x, y), shore(x + 1, y), shore(x, y + 1));
                back += i32::from(east.0 < here.0) + i32::from(south.1 < here.1);
                // The forest's border may wander as fast as it likes.
                let edge = |x, y| w.ragged(x, y, 0, EDGE_SHIFT_M, EDGE_WANDER_CELLS);
                folds += i32::from(edge(x + 1, y).0 < edge(x, y).0);
            }
        }
        eprintln!("the forest's border runs back on {folds} sampled tiles, the shore on {back}");
        assert_eq!(back, 0, "{back} sampled tiles where the shore runs back");
    }

    #[test]
    fn the_brooks_meander_and_never_climb() {
        let window = zone_window();
        let brooks = window.brook_stretches();
        assert!(brooks.len() > 100, "{} brook stretches", brooks.len());
        let next: BTreeMap<(i64, i64), usize> =
            brooks.iter().enumerate().map(|(k, s)| (s.a, k)).collect();
        let length = |s: &Stretch| line_length(s.a, s.b);
        let (mut joined, mut longest_straight) = (0, 0);
        for s in &brooks {
            assert!(s.level.0 >= s.level.1, "a brook climbs: {s:?}");
            assert!(length(s) <= 8_000, "a piece of {} mm", length(s));
            let Some(&k) = next.get(&s.b) else {
                continue;
            };
            let t = &brooks[k];
            joined += 1;
            assert_eq!(
                s.level.1, t.level.0,
                "a brook climbs or drops at a join: {s:?} then {t:?}"
            );
            let (u, v) = (
                (s.b.0 - s.a.0, s.b.1 - s.a.1),
                (t.b.0 - t.a.0, t.b.1 - t.a.1),
            );
            let dot = u.0 * v.0 + u.1 * v.1;
            let (uu, vv) = (u.0 * u.0 + u.1 * u.1, v.0 * v.0 + v.1 * v.1);
            // cos ≥ 0.5 ⇔ dot ≥ 0 and 4 dot² ≥ uu vv.
            assert!(
                dot >= 0 && 4 * dot * dot >= uu * vv,
                "a brook turns over 60° at {:?}",
                s.b
            );
            // The chord from this piece's start along the chain: how far
            // it stays within a metre.
            let (mut end, mut chain) = (k, 0);
            let mut points = vec![s.a, s.b];
            loop {
                points.push(brooks[end].b);
                let (a, b) = (points[0], points[points.len() - 1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let off = |p: (i64, i64)| {
                    ((dx * (p.1 - a.1) - dy * (p.0 - a.0)) / line_length(a, b).max(1)).abs()
                };
                if points.iter().any(|&p| off(p) > 1000) {
                    break;
                }
                longest_straight = longest_straight.max(line_length(a, b));
                chain += 1;
                match next.get(&brooks[end].b) {
                    Some(&k) if chain < 200 => end = k,
                    _ => break,
                }
            }
        }
        assert!(joined > 100, "{joined} pieces follow another");
        assert!(
            longest_straight <= 64_000,
            "a brook runs straight for {} m",
            longest_straight / 1000
        );
    }

    #[test]
    fn the_same_ground_through_two_windows_holds_the_same_things() {
        let c = continent();
        let (species, open) = content();
        let kinds = flora::parse(include_str!("../../../../content/flora.ron")).expect("flora.ron");
        let geology: Geology =
            ron::from_str(include_str!("../../../../content/geology.ron")).expect("geology.ron");
        let per = usize::try_from(region::PER_CELL).expect("positive");
        let region = Region::around(c, ZONE_2.cell, REGION_CELLS * per);
        let corner = REGION_CELLS / 2 * per;
        let side = u32::try_from(super::super::CELL_M).expect("small");
        // Window B is window A moved by `shift` region cells south-east.
        let shift = 4_usize;
        let a = Window::cut(c, &region, (corner, corner), side);
        let b = Window::cut(c, &region, (corner + shift, corner + shift), side);
        let cells = i64::try_from(shift).expect("small");
        assert_eq!(b.origin(), (a.origin().0 + cells, a.origin().1 + cells));
        // The same move in tiles.
        let step = i32::try_from(cells * CELL).expect("small");
        // Window A is the vivarium's cell's own: its map is the shared one.
        assert_eq!(a.origin(), zone_window().origin());
        let (ma, mb) = (zone_map(), &Map::on_window(b, c.seed));
        // A block of 8 × 8 chunks in A, far from both windows' edges (the
        // forest's depth looks 55 tiles) and from both camps (the camp
        // clearing is each window's own).
        let (lo, hi) = (16, 24);
        let chunks = i32::try_from(CHUNK_SIZE).expect("small");
        let tiles = (
            lo * chunks..hi * chunks,
            (lo * chunks - step)..(hi * chunks - step),
        );
        for (map, range) in [(ma, &tiles.0), (mb, &tiles.1)] {
            let camp = map.camp();
            assert!(
                !(range.start - 32..range.end + 32).contains(&camp.x)
                    || !(range.start - 32..range.end + 32).contains(&camp.y),
                "the camp {camp:?} lies by the compared block"
            );
        }
        let mut forest = 0;
        for y in tiles.0.clone() {
            for x in tiles.0.clone() {
                let (pa, pb) = (Pos::new(x, y), Pos::new(x - step, y - step));
                let read = |m: &Map, p: Pos| {
                    (
                        m.get(p),
                        m.trees(p),
                        m.habitat(p),
                        m.depth(p),
                        m.elevation(p),
                        m.biome(p),
                    )
                };
                assert_eq!(read(ma, pa), read(mb, pb), "tile {pa:?} of A, {pb:?} of B");
                forest += i32::from(ma.trees(pa) > 0);
            }
        }
        assert!(forest > 1000, "{forest} wooded tiles compared");
        let ta = trees_of(ma, &species, &open, block(lo, hi));
        let tb: BTreeSet<_> = trees_of(
            mb,
            &species,
            &open,
            block(lo - step / chunks, hi - step / chunks),
        )
        .into_iter()
        .map(|(x, y, k)| (x + step * 1000, y + step * 1000, k))
        .collect();
        assert!(ta.len() > 200, "{} trees", ta.len());
        assert_eq!(ta, tb, "the trees of the block");
        // One chunk's plants and rocks too.
        let (ca, cb) = (
            ChunkPos::new(lo, lo),
            ChunkPos::new(lo - step / chunks, lo - step / chunks),
        );
        let at = |m: &Map, chunk: ChunkPos| trees::trees_in(m, &species, &open, c.seed, chunk);
        let (fa, fb) = (at(ma, ca), at(mb, cb));
        let feet = |list: &[trees::Tree]| -> Vec<flora::TreeAt<'_>> {
            list.iter()
                .map(|t| flora::TreeAt {
                    at: t.at,
                    species: &species[t.species].id,
                })
                .collect()
        };
        let plants = |m: &Map,
                      chunk: ChunkPos,
                      list: &[trees::Tree],
                      dx: i32|
         -> BTreeSet<(i32, i32, u16)> {
            flora::plants_in(m, &kinds, &feet(list), c.seed, chunk)
                .into_iter()
                .map(|p| (p.at.x + dx, p.at.y + dx, p.kind))
                .collect()
        };
        let (pa, pb) = (plants(ma, ca, &fa, 0), plants(mb, cb, &fb, step * 1000));
        assert!(pa.len() > 20, "{} plants", pa.len());
        assert_eq!(pa, pb, "the plants of the chunk");
        assert_eq!(
            geology.rocks_in(c.seed, ca, ma.origin()),
            geology.rocks_in(c.seed, cb, mb.origin()),
            "the rocks of the chunk"
        );
    }

    /// A recipe's rivers touch their lakes' water at the metre: cut as
    /// the region lays them, the gorge's river of C′ stopped short of its
    /// lake (8 December 2026) and the check refuses it; run on, it reaches
    /// the water, on C′'s map and on its sisters.
    #[test]
    fn a_recipes_rivers_touch_their_lakes() {
        let recipe =
            crate::plan::Recipe::parse(include_str!("../../../../content/maps/c-prime.ron"))
                .expect("a recipe");
        let region = recipe.region(1).expect("the waters hold");
        let cut = Window::cut_by(1, &region, (2, 2), recipe.side());
        let why = cut
            .rivers_touch_their_lakes()
            .expect_err("short of the lake");
        assert!(why.contains("coming into"), "{why}");
        cut.with_rivers_at_their_lakes()
            .rivers_touch_their_lakes()
            .expect("at the water");
        // The sisters' outlets run elsewhere, away from C′'s fords.
        let mut sisters = recipe.clone();
        sisters.fords.clear();
        for seed in 2..=8 {
            sisters
                .window(seed)
                .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
    }
}
