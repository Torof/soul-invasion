//! The page's atlas of a planet today (28 November 2026): the detail
//! stage drawn over the whole planet as a pyramid of 256-pixel tiles,
//! the other layers of the page beside it, the lines as lines, and what
//! the page reads under the mouse. `tools/atlas.py` runs it and packs
//! what it writes; nothing here enters the game.
//!
//! ```text
//! cargo run --release -p planet --example atlas -- SEED OUT_DIR TOP [LON0]
//! ```
//!
//! Level `z` of the pyramid is the planet at `512 << z` pixels across
//! (equirectangular, centred on longitude `LON0`, tenths of a degree,
//! 0 if not given); `TOP` is the deepest level
//! (3: 4,096 pixels, 9.8 km a pixel at the equator; 4: 8,192 pixels,
//! 4.9 km). Written under `OUT_DIR`:
//!
//! - `t/{layer}-{z}-{x}-{y}.png`: the tiles (a tile with nothing on it
//!   is not written);
//! - `d/{x}-{y}.bin`: per tile of the deepest level, the heights and the
//!   pieces of land ([`data_tile`]);
//! - `v.bin`: the lines ([`lines_file`]);
//! - `index.json`: which tiles exist, the pieces of land, the hotspots,
//!   the plates' motion, the figures.

#![allow(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::too_many_lines,
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    reason = "drawing code reads as arithmetic over bounded pixels"
)]

use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use planet::history::{self, Margin, NONE};
use planet::{Detail, Edge, ONE, OldKind, Planet, RADIUS_KM, V3};

use palette::{
    PLATE_COLOURS, boundary_colour, floor_colour, hypsometric, mix, orogeny_colour, piece_colour,
    silt_colour,
};
use png::{Rgb, Rgba, png, png_rgba};

#[path = "common/png.rs"]
mod png;

#[path = "common/par.rs"]
mod par;

#[path = "common/palette.rs"]
mod palette;

/// A tile's side, pixels.
const TILE: usize = 256;
/// Samples along a pixel's side at the deepest level (the detail's
/// relief goes finer than a pixel).
const FINE: usize = 4;
/// Pixel rows computed together (one more row of samples is read below
/// them, for the coast).
const STRIP: usize = 8;
/// The distance between two samples on the page's first map, m: the lit
/// slopes are kept for the same real slope (`examples/detail.rs`).
const PAGE_SAMPLE_M: i64 = 9_800;
/// The detail's slopes are several times steeper than the cells show:
/// its light is this much softer.
const LIGHT_SOFTER: i64 = 2;
/// Above the level the lead judged (4,096 pixels across), a level's
/// light is stronger by this much per level, per mille: seen from far
/// the real slopes are too gentle to show a range.
const LIGHT_FAR: i64 = 1_414;
/// π in millionths.
const PI: i64 = 3_141_593;
/// A height's step in the page's readout, m.
const HEIGHT_STEP: i64 = 5;

/// The colours of the plates' boundaries, in the order of the lines'
/// classes (collision, none since version 22, trench, ridge or rift,
/// transform). The second was the trench whose riding side is ocean
/// floor: a trench is one kind now, and its line carries teeth on the
/// side that rides (`teeth`).
const KINDS: [Rgb; 5] = [
    [200, 60, 230],
    [255, 150, 30],
    [235, 35, 35],
    [255, 230, 70],
    [60, 230, 120],
];

const RIDGE: Rgb = KINDS[3];
const FAULT: Rgb = KINDS[4];

/// What the samples of a pixel add up to.
#[derive(Clone, Copy, Default)]
struct Agg {
    /// The heights' sum, m.
    h: i32,
    /// The land samples' heights' sum, m.
    hl: i32,
    /// The colours' sum of the samples above the sea's level that are
    /// not on the coast's line.
    up: [u32; 3],
    /// The same below the sea's level.
    low: [u32; 3],
    n_land: u16,
    /// The samples on the coast's line.
    n_coast: u16,
    /// The samples on continental crust.
    n_cont: u16,
}

impl Agg {
    fn add(&mut self, o: &Self) {
        self.h += o.h;
        self.hl += o.hl;
        for c in 0..3 {
            self.up[c] += o.up[c];
            self.low[c] += o.low[c];
        }
        self.n_land += o.n_land;
        self.n_coast += o.n_coast;
        self.n_cont += o.n_cont;
    }
}

/// What the cells around a pixel's centre say of it, each value blended
/// or voted with the detail stage's own weights ([`Detail::weigh`]).
#[derive(Clone, Copy)]
struct Cellular {
    cell: u32,
    plate: u8,
    /// Its piece of continent ([`NONE`]: no continental cell near).
    piece: u8,
    old_plate: u8,
    /// 3: an old suture, 2: a failed rift, 1: another old boundary.
    old_rank: u8,
    /// The margins' colour ([`MARGINS`]), 0: none.
    margin: u8,
    /// The last mountain building, My ago ([`history::NEVER`]: none).
    orogeny: u16,
    /// The continental crust's age, My.
    age: u16,
    /// The ocean floor's age, My.
    floor: u16,
    /// The sediment, m (0: none).
    silt: u16,
}

/// The margins' colours, by [`Cellular::margin`].
const MARGINS: [Rgba; 8] = [
    [0, 0, 0, 0],
    [60, 20, 30, 200],
    [255, 150, 40, 170],
    [180, 70, 230, 170],
    [255, 225, 60, 110],
    [235, 35, 35, 255],
    [90, 220, 120, 255],
    [180, 70, 230, 255],
];

/// Weights gathered per value: the heaviest wins, the smallest value
/// when two weigh the same.
#[derive(Default)]
struct Votes {
    seen: Vec<(u8, i64)>,
}

impl Votes {
    fn add(&mut self, value: u8, w: i64) {
        if let Some(v) = self.seen.iter_mut().find(|v| v.0 == value) {
            v.1 += w;
        } else {
            self.seen.push((value, w));
        }
    }

    fn best(&self, none: u8) -> u8 {
        self.seen
            .iter()
            .max_by_key(|v| (v.1, std::cmp::Reverse(v.0)))
            .map_or(none, |v| v.0)
    }
}

/// An equirectangular map of the planet.
#[derive(Clone, Copy)]
struct Map {
    w: usize,
    h: usize,
    /// The longitude at its middle, millionths of a radian.
    lon0: i64,
}

impl Map {
    /// The direction of a pixel's centre.
    fn point(&self, x: usize, y: usize) -> V3 {
        let lat = PI / 2 - (2 * y as i64 + 1) * PI / (2 * self.h as i64);
        let lon = self.lon0 - PI + (2 * x as i64 + 1) * PI / self.w as i64;
        let (cl, sl) = (planet::cos(lat), planet::sin(lat));
        [cl * planet::cos(lon) / ONE, cl * planet::sin(lon) / ONE, sl]
    }

    /// The same map with `k` samples along each pixel's side.
    fn finer(&self, k: usize) -> Self {
        Self {
            w: self.w * k,
            h: self.h * k,
            lon0: self.lon0,
        }
    }
}

fn cellular(world: &Planet, detail: &Detail, p: V3) -> Cellular {
    let h = &world.history;
    let last = h.margin.len() - 1;
    let silt_last = h.last();
    let (mut piece, mut old, mut margin) = (Votes::default(), Votes::default(), Votes::default());
    let (mut ws, mut wc, mut wo, mut wsilt) = (0_i64, 0_i64, 0_i64, 0_i64);
    let (mut age, mut floor, mut orogeny, mut silt) = (0_i64, 0_i64, 0_i64, 0_i64);
    let cell = detail.weigh(p, |n, w| {
        ws += w;
        if world.continental[n] && h.piece[n] != NONE {
            wc += w;
            piece.add(h.piece[n], w);
            old.add(world.old_plate[n], w);
            let flags = h.margins[n];
            let mut code = if flags & history::LIP != 0 {
                1
            } else if flags & history::ACCRETED != 0 {
                2
            } else if flags & history::SUTURE != 0 {
                3
            } else {
                u8::from(flags & history::RIFT != 0) * 4
            };
            match h.margin[last][n] {
                k if k == Margin::Active as u8 => code = 5,
                k if k == Margin::Passive as u8 => code = 6,
                k if k == Margin::Suture as u8 => code = 7,
                _ => {}
            }
            margin.add(code, w);
            age += w * i64::from(h.age_my[n]);
            if h.orogeny_my[n] != history::NEVER {
                wo += w;
                orogeny += w * i64::from(h.orogeny_my[n]);
            }
        } else {
            floor += w * i64::from(h.age_my[n]);
        }
        if h.silt_at[silt_last][n] > 0 {
            wsilt += w;
            silt += w * i64::from(h.silt_at[silt_last][n]);
        }
    });
    Cellular {
        cell: cell as u32,
        // The plates' line as the detail stage draws it (a trench's
        // axis off its coast, a ridge in steps).
        plate: detail.plate_at(p),
        piece: piece.best(NONE),
        old_plate: old.best(0),
        old_rank: match world.old_edge[cell] {
            Some(OldKind::Suture) => 3,
            Some(OldKind::FailedRift) => 2,
            _ => 1,
        },
        margin: margin.best(0),
        orogeny: if wo > 0 && wo * 2 >= wc {
            (orogeny / wo) as u16
        } else {
            history::NEVER
        },
        age: (age / wc.max(1)) as u16,
        floor: (floor / (ws - wc).max(1)) as u16,
        silt: if wsilt * 2 >= ws.max(1) {
            (silt / wsilt.max(1)).max(1) as u16
        } else {
            0
        },
    }
}

/// A strip of [`STRIP`] pixel rows of the deepest level, from row `y0`.
fn strip(world: &Planet, detail: &Detail, y0: usize, map: Map) -> (Vec<Agg>, Vec<Cellular>) {
    let w = map.w;
    let fine = map.finer(FINE);
    let (fw, fh) = (fine.w, fine.h);
    let rows = STRIP * FINE + 1;
    let mut s = Vec::with_capacity(rows * fw);
    for r in 0..rows {
        let y = (y0 * FINE + r).min(fh - 1);
        for x in 0..fw {
            s.push(detail.at(fine.point(x, y)));
        }
    }
    let mut aggs = vec![Agg::default(); STRIP * w];
    for r in 0..STRIP * FINE {
        for x in 0..fw {
            let g = s[r * fw + x];
            let right = s[r * fw + (x + 1) % fw];
            let down = s[(r + 1) * fw + x];
            let a = &mut aggs[(r / FINE) * w + x / FINE];
            a.h += g.height;
            a.n_land += u16::from(g.land);
            a.n_cont += u16::from(g.continental >= 500);
            if g.land {
                a.hl += g.height;
            }
            if g.land != right.land || g.land != down.land {
                a.n_coast += 1;
                continue;
            }
            let e = i64::from(g.height);
            let mut col = hypsometric(e);
            if g.land && e <= 0 {
                // A hollow the ocean does not reach: land below the
                // sea's level, darker the deeper.
                col = mix([196, 184, 140], [128, 116, 92], (-e).min(1000));
            } else if e <= 0 {
                col = mix(col, [150, 190, 210], 350 * i64::from(g.continental) / 1000);
            }
            let sum = if e > 0 { &mut a.up } else { &mut a.low };
            for c in 0..3 {
                sum[c] += u32::from(col[c]);
            }
        }
    }
    let mut cells = Vec::with_capacity(STRIP * w);
    for y in y0..y0 + STRIP {
        for x in 0..w {
            cells.push(cellular(world, detail, map.point(x, y)));
        }
    }
    (aggs, cells)
}

/// A level from the one below it: each pixel the sum of its four.
fn coarser(a: &[Agg], w: usize, h: usize) -> Vec<Agg> {
    let (cw, ch) = (w / 2, h / 2);
    let mut out = vec![Agg::default(); cw * ch];
    for y in 0..h {
        for x in 0..w {
            out[(y / 2) * cw + x / 2].add(&a[y * w + x]);
        }
    }
    out
}

/// The relief's picture of a level, `below` levels above the deepest:
/// the heights' colours, the slopes lit from the north-west, the coast
/// a dark line a quarter of a pixel wide at every level.
fn relief(a: &[Agg], w: usize, h: usize, below: usize, level: usize) -> Vec<Rgb> {
    let side = (FINE << below) as i64;
    let n = side * side;
    let pixel_m = 2 * PI * RADIUS_KM * 1000 / ONE / w as i64;
    // Per mille of a rise between two pixels.
    let mut gain = PAGE_SAMPLE_M * 1000 / pixel_m / LIGHT_SOFTER;
    for _ in level..3 {
        gain = gain * LIGHT_FAR / 1000;
    }
    let mean = |x: i64, y: i64| {
        let x = x.rem_euclid(w as i64) as usize;
        let y = y.clamp(0, h as i64 - 1) as usize;
        i64::from(a[y * w + x].h) / n
    };
    let rows: Vec<usize> = (0..h).collect();
    par::par_map(&rows, par::threads(), |&y| {
        (0..w)
            .map(|x| {
                let p = &a[y * w + x];
                let (xi, yi) = (x as i64, y as i64);
                let rise =
                    (mean(xi + 1, yi) - mean(xi - 1, yi)) + (mean(xi, yi + 1) - mean(xi, yi - 1));
                let rise = rise * gain / 1000;
                let up = 1000 + (rise / 4).clamp(-350, 350);
                let low = 1000 + (rise / 8).clamp(-350, 350);
                let plain = (n - i64::from(p.n_coast)).max(1);
                let coast = (i64::from(p.n_coast) << below).min(n) * 1000 / n;
                let mut col = [0_u8; 3];
                for c in 0..3 {
                    let v = (i64::from(p.up[c]) * up + i64::from(p.low[c]) * low) / 1000 / plain;
                    col[c] = v.clamp(0, 255) as u8;
                }
                mix(col, [25, 25, 25], coast)
            })
            .collect::<Vec<Rgb>>()
    })
    .concat()
}

/// A layer's picture one level coarser: each pixel the mean of its
/// four, the colours weighed by their opacity.
fn half(px: &[Rgba], w: usize, h: usize) -> Vec<Rgba> {
    let (cw, ch) = (w / 2, h / 2);
    let mut out = vec![[0_u8; 4]; cw * ch];
    for y in 0..ch {
        for x in 0..cw {
            let (mut sum, mut alpha) = ([0_u32; 3], 0_u32);
            for k in 0..4 {
                let p = px[(2 * y + k / 2) * w + 2 * x + k % 2];
                let a = u32::from(p[3]);
                alpha += a;
                for c in 0..3 {
                    sum[c] += u32::from(p[c]) * a;
                }
            }
            if alpha > 0 {
                let c = sum.map(|v| ((v + alpha / 2) / alpha) as u8);
                out[y * cw + x] = [c[0], c[1], c[2], ((alpha + 2) / 4) as u8];
            }
        }
    }
    out
}

/// A picture's tiles written as `t/{name}-{z}-{x}-{y}.png`; which were
/// written, row by row (`1`) or not (`0`: nothing on them).
fn tiles(dir: &Path, name: &str, z: usize, px: &[Rgba], w: usize, opaque: bool) -> String {
    let h = px.len() / w;
    let (tw, th) = (w / TILE, h / TILE);
    let all: Vec<usize> = (0..tw * th).collect();
    let written = par::par_map(&all, par::threads(), |&t| {
        let (tx, ty) = (t % tw, t / tw);
        let mut tile = Vec::with_capacity(TILE * TILE);
        for y in 0..TILE {
            let from = (ty * TILE + y) * w + tx * TILE;
            tile.extend_from_slice(&px[from..from + TILE]);
        }
        if tile.iter().all(|p| p[3] == 0) {
            return false;
        }
        let file = if opaque {
            let rgb: Vec<Rgb> = tile.iter().map(|p| [p[0], p[1], p[2]]).collect();
            png(TILE, TILE, &rgb)
        } else {
            png_rgba(TILE, TILE, &tile)
        };
        std::fs::write(dir.join(format!("t/{name}-{z}-{tx}-{ty}.png")), file).expect("a tile");
        true
    });
    written.iter().map(|&b| if b { '1' } else { '0' }).collect()
}

/// A layer's whole pyramid from its picture at the deepest level; the
/// tiles written per level, as the index lists them.
fn pyramid(
    dir: &Path,
    name: &str,
    top: usize,
    mut px: Vec<Rgba>,
    mut w: usize,
    opaque: bool,
) -> String {
    let mut levels = vec![String::new(); top + 1];
    for z in (0..=top).rev() {
        levels[z] = tiles(dir, name, z, &px, w, opaque);
        if z > 0 {
            px = half(&px, w, px.len() / w);
            w /= 2;
        }
    }
    let list: Vec<String> = levels.iter().map(|l| format!("\"{l}\"")).collect();
    format!("\"{name}\":[{}]", list.join(","))
}

/// Lines between the pixels of a map that `differ`: for each class of
/// line, its segments `[x0, y0, x1, y1]` in half pixels (a pixel's
/// centre is at `2x + 1`, `2y + 1`). A line crosses the middle of each
/// side between two pixels that differ; in a square of four pixels two
/// crossings are joined, three or more each go to the square's centre.
fn lines(
    w: usize,
    h: usize,
    classes: usize,
    differ: impl Fn(usize, usize) -> Option<u8>,
) -> Vec<Vec<[u16; 4]>> {
    let mut out = vec![Vec::new(); classes];
    for j in 0..h - 1 {
        for i in 0..w {
            let (p00, p10) = (j * w + i, j * w + (i + 1) % w);
            let (p01, p11) = (p00 + w, p10 + w);
            let (x, y) = ((2 * i + 2) as u16, (2 * j + 2) as u16);
            let crossings = [
                (differ(p00, p10), [x, y - 1]),
                (differ(p01, p11), [x, y + 1]),
                (differ(p00, p01), [x - 1, y]),
                (differ(p10, p11), [x + 1, y]),
            ];
            let found: Vec<(u8, [u16; 2])> = crossings
                .iter()
                .filter_map(|&(class, at)| class.map(|c| (c, at)))
                .collect();
            if found.len() == 2 {
                let class = found[0].0.max(found[1].0);
                out[class as usize].push([
                    found[0].1[0],
                    found[0].1[1],
                    found[1].1[0],
                    found[1].1[1],
                ]);
            } else {
                for &(class, at) in &found {
                    out[class as usize].push([at[0], at[1], x, y]);
                }
            }
        }
    }
    out
}

/// The teeth of the trenches' line: for each side between two pixels
/// the trench runs through (`rides`: whether the first of the two is on
/// the plate that rides, `None` where no trench runs or its polarity is
/// not known), the side's middle and the centre of the riding pixel, in
/// half pixels as [`lines`]. The page draws a tooth at some of them,
/// by its zoom.
fn teeth(w: usize, h: usize, rides: impl Fn(usize, usize) -> Option<bool>) -> Vec<[u16; 4]> {
    let mut out = Vec::new();
    for j in 0..h - 1 {
        for i in 0..w - 1 {
            let p = j * w + i;
            let (x, y) = ((2 * i + 1) as u16, (2 * j + 1) as u16);
            if let Some(first) = rides(p, p + 1) {
                out.push([x + 1, y, if first { x } else { x + 2 }, y]);
            }
            if let Some(first) = rides(p, p + w) {
                out.push([x, y + 1, x, if first { y } else { y + 2 }]);
            }
        }
    }
    out
}

/// The lines' file: the number of sets (u32), then per set its name
/// (a byte of length, the bytes), its class (a byte), the number of its
/// segments (u32) and the segments (four u16 each). Little-endian.
fn lines_file(sets: &[(&str, Vec<Vec<[u16; 4]>>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let count: usize = sets.iter().map(|s| s.1.len()).sum();
    out.extend_from_slice(&(count as u32).to_le_bytes());
    for (name, classes) in sets {
        for (class, segments) in classes.iter().enumerate() {
            out.push(name.len() as u8);
            out.extend_from_slice(name.as_bytes());
            out.push(class as u8);
            out.extend_from_slice(&(segments.len() as u32).to_le_bytes());
            for s in segments {
                for v in s {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
    }
    out
}

/// The pieces of land of a map: each pixel's piece (0: sea; a pixel is
/// land when half its samples are), pixels joined by their sides, the
/// map's left and right edges joined. Per piece (from 1): its area,
/// thousandths of a km², the sum of its pixels' directions, and its
/// first pixel.
fn pieces(a: &[Agg], map: Map) -> (Vec<u32>, Vec<(i64, V3, usize)>) {
    let (w, h) = (map.w, map.h);
    let n = (FINE * FINE) as i64;
    let land = |i: usize| i64::from(a[i].n_land) * 2 >= n;
    let pixel_m = 2 * PI * RADIUS_KM * 1000 / ONE / w as i64;
    let mut label = vec![0_u32; w * h];
    let mut found: Vec<(i64, V3, usize)> = vec![(0, [0; 3], 0)];
    for start in 0..w * h {
        if label[start] != 0 || !land(start) {
            continue;
        }
        let id = found.len() as u32;
        label[start] = id;
        let (mut stack, mut area, mut sum) = (vec![start], 0_i64, [0_i64; 3]);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            let p = map.point(x, y);
            // A pixel's area shrinks with the cosine of its latitude
            // (`p[2]` is the sine).
            let cos = (ONE * ONE - p[2] * p[2]).max(0).isqrt();
            let px = pixel_m * pixel_m / 1000 * cos / ONE;
            area += px * i64::from(a[i].n_land) / n;
            for c in 0..3 {
                sum[c] += p[c] / 1000;
            }
            let mut go = |j: usize| {
                if label[j] == 0 && land(j) {
                    label[j] = id;
                    stack.push(j);
                }
            };
            go(y * w + (x + 1) % w);
            go(y * w + (x + w - 1) % w);
            if y > 0 {
                go(i - w);
            }
            if y + 1 < h {
                go(i + w);
            }
        }
        found.push((area, sum, start));
    }
    (label, found)
}

/// A tile of the page's readout: the number of pieces of land on it
/// (u16), each one's area in km² (u32), then per pixel its height in
/// steps of [`HEIGHT_STEP`] m as the difference with the pixel on its
/// left (the first of a row: with the one above), the low bytes of all
/// then the high bytes, then per pixel its piece's rank in the tile's
/// list from 1 (0: sea), a byte each when the tile has fewer than 255
/// pieces, else two. Little-endian.
fn data_tile(
    a: &[Agg],
    label: &[u32],
    areas: &[i64],
    w: usize,
    (tx, ty): (usize, usize),
) -> Vec<u8> {
    let n = (FINE * FINE) as i64;
    let mut here: Vec<u32> = Vec::new();
    let mut rank = Vec::with_capacity(TILE * TILE);
    let mut q = Vec::with_capacity(TILE * TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let i = (ty * TILE + y) * w + tx * TILE + x;
            let p = &a[i];
            let l = label[i];
            rank.push(if l == 0 {
                0
            } else if let Some(k) = here.iter().position(|&v| v == l) {
                k + 1
            } else {
                here.push(l);
                here.len()
            });
            // The mean height of the pixel's land if it is land, of its
            // sea if it is sea.
            let (sum, count) = if l == 0 {
                (i64::from(p.h - p.hl), n - i64::from(p.n_land))
            } else {
                (i64::from(p.hl), i64::from(p.n_land))
            };
            let m = sum / count.max(1);
            q.push((m + HEIGHT_STEP / 2).div_euclid(HEIGHT_STEP) as i16);
        }
    }
    let mut out = Vec::with_capacity(2 + here.len() * 4 + TILE * TILE * 4);
    out.extend_from_slice(&(here.len() as u16).to_le_bytes());
    for &l in &here {
        out.extend_from_slice(&((areas[l as usize] / 1000) as u32).to_le_bytes());
    }
    let mut delta = Vec::with_capacity(TILE * TILE);
    for k in 0..TILE * TILE {
        let before = if k % TILE > 0 {
            q[k - 1]
        } else if k >= TILE {
            q[k - TILE]
        } else {
            0
        };
        delta.push(q[k].wrapping_sub(before));
    }
    out.extend(delta.iter().map(|d| d.to_le_bytes()[0]));
    out.extend(delta.iter().map(|d| d.to_le_bytes()[1]));
    if here.len() < 255 {
        out.extend(rank.iter().map(|&r| r as u8));
    } else {
        for &r in &rank {
            out.extend_from_slice(&(r as u16).to_le_bytes());
        }
    }
    out
}

/// A point as `longitude,latitude`, hundredths of a degree.
fn lon_lat(p: V3) -> String {
    let lat = (p[2] as f64 / ONE as f64)
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    let lon = (p[1] as f64).atan2(p[0] as f64).to_degrees();
    format!(
        "{},{}",
        (lon * 100.0).round() as i64,
        (lat * 100.0).round() as i64
    )
}

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = given.first().and_then(|a| a.parse().ok()).expect("a seed");
    let out = Path::new(given.get(1).expect("an output folder"));
    let top: usize = given.get(2).and_then(|a| a.parse().ok()).expect("a level");
    assert!((2..=4).contains(&top), "the deepest level is 2, 3 or 4");
    // The longitude at the map's middle, tenths of a degree (the page's
    // history is centred on it).
    let lon0: i64 = given.get(3).map_or(0, |a| a.parse().expect("a longitude"));
    std::fs::create_dir_all(out.join("t")).expect("the tiles' folder");
    std::fs::create_dir_all(out.join("d")).expect("the data's folder");
    let threads = par::threads();
    let start = Instant::now();
    let world = Planet::new(seed);
    let born = start.elapsed().as_secs_f64();
    let detail = Detail::new(&world);
    let (w, h) = (512_usize << top, 256_usize << top);
    let map = Map {
        w,
        h,
        lon0: lon0 * PI / 1800,
    };

    // The samples, strip by strip.
    let start = Instant::now();
    let strips: Vec<usize> = (0..h / STRIP).collect();
    let (mut aggs, mut cells) = (Vec::with_capacity(w * h), Vec::with_capacity(w * h));
    for group in strips.chunks(64) {
        for (a, c) in par::par_map(group, threads, |&s| strip(&world, &detail, s * STRIP, map)) {
            aggs.extend(a);
            cells.extend(c);
        }
    }
    let sampled = start.elapsed().as_secs_f64();
    println!(
        "seed {seed}: planet born in {born:.1} s, {} samples in {sampled:.1} s on {threads} threads",
        w * h * FINE * FINE
    );

    // The relief, level by level.
    let start = Instant::now();
    let mut index = Vec::new();
    {
        let mut levels = vec![String::new(); top + 1];
        let (mut a, mut lw) = (aggs.clone(), w);
        for z in (0..=top).rev() {
            let px: Vec<Rgba> = relief(&a, lw, lw / 2, top - z, z)
                .iter()
                .map(|c| [c[0], c[1], c[2], 255])
                .collect();
            levels[z] = tiles(out, "relief", z, &px, lw, true);
            if z > 0 {
                a = coarser(&a, lw, lw / 2);
                lw /= 2;
            }
        }
        let list: Vec<String> = levels.iter().map(|l| format!("\"{l}\"")).collect();
        index.push(format!("\"relief\":[{}]", list.join(",")));
    }

    // A plate's colour is its name in the history (version 23; until
    // then its rank by area, which two plates swap as one outgrows the
    // other: the same plate changed colour through the history).
    let mut named = [0_usize; planet::history::MAXP];
    for c in 0..planet::CELLS {
        named[world.plate[c] as usize] = world.history.plate[world.history.last()][c] as usize;
    }
    // The layers read in the cells, smooth: the continental ones stop
    // where the detail's crust does, the ocean floor's where it begins.
    let full = (FINE * FINE) as u32;
    let layer = |colour: &dyn Fn(usize) -> Rgba| -> Vec<Rgba> { (0..w * h).map(colour).collect() };
    let on_crust = |i: usize, c: Rgb, alpha: u32| -> Rgba {
        let a = alpha * u32::from(aggs[i].n_cont) / full;
        if a == 0 || cells[i].piece == NONE {
            [0; 4]
        } else {
            [c[0], c[1], c[2], a as u8]
        }
    };
    index.push(pyramid(
        out,
        "plaques",
        top,
        layer(&|i| {
            let c = PLATE_COLOURS[named[cells[i].plate as usize] % 16];
            [c[0], c[1], c[2], 255]
        }),
        w,
        true,
    ));
    index.push(pyramid(
        out,
        "croute",
        top,
        layer(&|i| {
            let a = 150 * u32::from(aggs[i].n_cont) / full;
            if a == 0 {
                [0; 4]
            } else {
                [240, 200, 110, a as u8]
            }
        }),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "fragments",
        top,
        layer(&|i| on_crust(i, piece_colour(cells[i].piece), 255)),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "marges",
        top,
        layer(&|i| {
            let m = MARGINS[cells[i].margin as usize];
            on_crust(i, [m[0], m[1], m[2]], u32::from(m[3]))
        }),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "montagnes",
        top,
        layer(&|i| {
            if cells[i].orogeny == history::NEVER {
                [0; 4]
            } else {
                on_crust(i, orogeny_colour(i64::from(cells[i].orogeny)), 220)
            }
        }),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "age",
        top,
        layer(&|i| {
            let t = (i64::from(cells[i].age) * 1000 / 3000).min(1000);
            on_crust(i, mix([255, 245, 200], [90, 45, 20], t), 230)
        }),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "fond",
        top,
        layer(&|i| {
            let a = 255 * (full - u32::from(aggs[i].n_cont)) / full;
            if a == 0 {
                [0; 4]
            } else {
                let c = floor_colour(i64::from(cells[i].floor));
                [c[0], c[1], c[2], a as u8]
            }
        }),
        w,
        false,
    ));
    index.push(pyramid(
        out,
        "sediments",
        top,
        layer(&|i| {
            if cells[i].silt == 0 {
                [0; 4]
            } else {
                let c = silt_colour(i64::from(cells[i].silt));
                [c[0], c[1], c[2], 255]
            }
        }),
        w,
        false,
    ));
    let drawn = start.elapsed().as_secs_f64();

    // The lines.
    let start = Instant::now();
    let near = |c: u32| -> Option<Edge> {
        let (_, src) = world.near[c as usize];
        (src != u32::MAX)
            .then(|| world.edge[src as usize])
            .flatten()
    };
    let crust = |i: usize| u32::from(aggs[i].n_cont) * 2 >= full && cells[i].piece != NONE;
    // A pixel beside a ridge's line is on a transform if the end of the
    // ridge's step is within two pixels.
    let look = (planet::km_between(map.point(0, h / 2), map.point(1, h / 2)) * 2).max(2);
    // The class of the plates' line between two pixels, and on a trench
    // whether the first pixel is on the plate that rides.
    let between = |a: usize, b: usize| -> Option<(u8, Option<bool>)> {
        {
            {
                if cells[a].plate == cells[b].plate {
                    return None;
                }
                // The page's colours: the two cells' own boundaries;
                // where the smooth line runs through cells that are not
                // on a boundary, their plate's nearest one.
                // Only what a cell's edge does against the plate across
                // this very line: a cell at a junction faces one plate,
                // and its kind says nothing of its line with a third.
                let (ca, cb) = (cells[a].cell, cells[b].cell);
                // The edge of plate `me` against plate `across` at a cell or
                // within two cells of it (the drawn line stands off the
                // grid's by a cell or so).
                let facing = |cell: u32, me: u8, across: u8| -> Option<Edge> {
                    let sphere = &world.sphere;
                    let is = |c: usize| {
                        world.edge[c].filter(|e| world.plate[c] == me && e.other == across)
                    };
                    is(cell as usize).or_else(|| {
                        sphere.links[cell as usize].iter().find_map(|&(n, _)| {
                            is(n as usize).or_else(|| {
                                sphere.links[n as usize]
                                    .iter()
                                    .find_map(|&(m, _)| is(m as usize))
                            })
                        })
                    })
                };
                let (ea, eb) = (
                    facing(ca, cells[a].plate, cells[b].plate),
                    facing(cb, cells[b].plate, cells[a].plate),
                );
                let col = if ea.is_some() || eb.is_some() {
                    boundary_colour(ea, eb)
                } else {
                    boundary_colour(near(ca), near(cb))
                };
                // A ridge's steps: the pieces along the motion are its
                // transform faults.
                let col = if col == RIDGE && detail.on_transform(map.point(a % w, a / w), look) {
                    FAULT
                } else {
                    col
                };
                let rides = match (ea.map(|e| e.kind), eb.map(|e| e.kind)) {
                    (Some(planet::Kind::Arc), _) | (_, Some(planet::Kind::Trench)) => Some(true),
                    (Some(planet::Kind::Trench), _) | (_, Some(planet::Kind::Arc)) => Some(false),
                    _ => None,
                };
                KINDS
                    .iter()
                    .position(|&k| k == col)
                    .map(|k| (k as u8, rides.filter(|_| k == 2)))
            }
        }
    };
    let sets = [
        (
            "frontieres",
            lines(w, h, 5, |a, b| between(a, b).map(|k| k.0)),
        ),
        (
            "dents",
            vec![teeth(w, h, |a, b| between(a, b).and_then(|k| k.1))],
        ),
        (
            "anciennes",
            lines(w, h, 4, |a, b| {
                (crust(a) && crust(b) && cells[a].old_plate != cells[b].old_plate)
                    .then(|| cells[a].old_rank.max(cells[b].old_rank))
            }),
        ),
        (
            "fragments",
            lines(w, h, 1, |a, b| {
                (crust(a) && crust(b) && cells[a].piece != cells[b].piece).then_some(0)
            }),
        ),
        (
            "croute",
            lines(w, h, 1, |a, b| (crust(a) != crust(b)).then_some(0)),
        ),
    ];
    let segments: Vec<String> = sets
        .iter()
        .map(|(name, classes)| format!("{name} {}", classes.iter().map(Vec::len).sum::<usize>()))
        .collect();
    std::fs::write(out.join("v.bin"), lines_file(&sets)).expect("the lines");

    // The pieces of land and the readout's tiles.
    let (label, found) = pieces(&aggs, map);
    let areas: Vec<i64> = found.iter().map(|f| f.0).collect();
    let all: Vec<usize> = (0..(w / TILE) * (h / TILE)).collect();
    par::par_map(&all, threads, |&t| {
        let (tx, ty) = (t % (w / TILE), t / (w / TILE));
        std::fs::write(
            out.join(format!("d/{tx}-{ty}.bin")),
            data_tile(&aggs, &label, &areas, w, (tx, ty)),
        )
        .expect("a tile of data");
    });
    // Each piece: its middle, its area, and how far its farthest pixel
    // is from its middle.
    let middles: Vec<V3> = found.iter().map(|f| planet::normalize(f.1)).collect();
    let mut least = vec![ONE; found.len()];
    for (i, &l) in label.iter().enumerate() {
        if l != 0 {
            let d = planet::dot(middles[l as usize], map.point(i % w, i / w));
            least[l as usize] = least[l as usize].min(d);
        }
    }
    let mut order: Vec<usize> = (1..found.len()).collect();
    order.sort_by_key(|&k| std::cmp::Reverse(found[k].0));
    let lands: Vec<String> = order
        .iter()
        .map(|&k| {
            let reach = (least[k] as f64 / ONE as f64).clamp(-1.0, 1.0).acos() * RADIUS_KM as f64;
            // A piece that wraps a pole has no middle of its own: its
            // first pixel stands for it.
            let at = if found[k].1 == [0; 3] {
                map.point(found[k].2 % w, found[k].2 / w)
            } else {
                middles[k]
            };
            format!(
                "[{},{},{}]",
                lon_lat(at),
                (found[k].0 / 1000).max(1),
                reach.round() as i64
            )
        })
        .collect();

    // Hotspots, their chains, the plates' motion.
    let mut plumes = Vec::new();
    let mut chains = Vec::new();
    for hot in &world.hotspots {
        plumes.push(format!("[{}]", lon_lat(hot.at)));
        for &(x, age) in &hot.track {
            chains.push(format!("[{},{age}]", lon_lat(x)));
        }
    }
    let mut arrows = Vec::new();
    for lat in (-75..=75).step_by(15) {
        for lon in (-172..=172).step_by(15) {
            let p = planet::from_lat_lon(lat * 10, lon * 10);
            let k = world.plates.plate_at(p);
            let v = world.plates.velocity(k, p);
            let rate = v.iter().map(|&a| a * a).sum::<i64>().isqrt();
            if rate >= 3 {
                let q = planet::step(p, planet::normalize(v), rate * 22);
                arrows.push(format!("[{},{}]", lon_lat(p), lon_lat(q)));
            }
        }
    }

    let n = (FINE * FINE) as i64;
    let land_px = aggs.iter().filter(|a| i64::from(a.n_land) * 2 >= n).count();
    let highest = aggs
        .iter()
        .filter(|a| a.n_land > 0)
        .map(|a| a.hl / i32::from(a.n_land))
        .max()
        .unwrap_or(0);
    let class = |lo: i64, hi: i64| {
        areas
            .iter()
            .skip(1)
            .filter(|&&a| a / 1000 >= lo && a / 1000 < hi)
            .count()
    };
    let mut json = String::new();
    write!(
        json,
        "{{\"seed\":{seed},\"top\":{top},\"lon0\":{lon0},\"tuiles\":{{{}}},\"terres\":[{}],\"panaches\":[{}],\"chaines\":[{}],\"fleches\":[{}],\"chiffres\":{{\"terres\":{},\"terre_km2\":{},\"plus_haut_m\":{highest},\"secondes\":{:.0}}}}}",
        index.join(","),
        lands.join(","),
        plumes.join(","),
        chains.join(","),
        arrows.join(","),
        found.len() - 1,
        areas.iter().sum::<i64>() / 1000,
        born + sampled + drawn + start.elapsed().as_secs_f64(),
    )
    .expect("a string");
    std::fs::write(out.join("index.json"), json).expect("the index");
    println!(
        "seed {seed}: level {top} ({w} x {h}), layers drawn in {drawn:.1} s, lines and data in {:.1} s; lines: {}; pieces of land {} ({} pixels of land): under 100 km2 {}, to 1,000 {}, to 10,000 {}, to 100,000 {}, to 1 M {}, larger {}; highest pixel {highest} m",
        start.elapsed().as_secs_f64(),
        segments.join(", "),
        found.len() - 1,
        land_px,
        class(0, 100),
        class(100, 1_000),
        class(1_000, 10_000),
        class(10_000, 100_000),
        class(100_000, 1_000_000),
        class(1_000_000, i64::MAX),
    );
}
