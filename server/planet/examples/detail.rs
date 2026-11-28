//! The detail stage's pictures (first trial, 28 November 2026): windows
//! of a planet as the page draws it today and as the detail stage draws
//! it, and the whole planet. Nothing here enters the page or the game.
//!
//! ```text
//! cargo run --release -p planet --example detail -- 44 OUT_DIR JOB…
//! ```
//!
//! A job is `avant:NAME:LAT:LON:KM:PX` or `apres:NAME:LAT:LON:KM:PX` (a
//! square window of `KM` km and `PX` pixels centred at `LAT`, `LON` in
//! tenths of a degree, north up), or `planete:NAME:WIDTH` (the whole
//! planet, `lisse` in place of `planete` for the first stage alone);
//! `bords` in place of `apres` draws the plates' boundaries over the
//! window. `lignes:NAME:LAT:LON:KM` prints the plates' lines within
//! `KM` km of a point: the plates, and each side's cells by kind with
//! the motion there.
//! Each writes `NAME.png` and prints its figures.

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

use std::path::Path;
use std::time::Instant;

use planet::{Detail, Edge, ONE, Planet, RADIUS_KM, V3, km_between};

use png::{Rgb, png};

#[path = "common/png.rs"]
mod png;

#[path = "common/par.rs"]
mod par;

#[path = "common/palette.rs"]
mod palette;

use palette::{boundary_colour, hypsometric, mix};

/// Samples along a pixel's side on the page.
const PAGE_FINE: usize = 2;
/// Samples along a pixel's side for the detail stage: its relief goes
/// finer than a pixel, more samples keep it from showing as grain.
const DETAIL_FINE: usize = 4;
/// The distance between two samples on the page's map, m: its lit
/// slopes are kept for the same real slope.
const PAGE_SAMPLE_M: i64 = 9_800;
/// π in millionths.
const PI: i64 = 3_141_593;

/// A sample: height, m; how continental the crust is, per mille; land;
/// plate; cell.
#[derive(Clone, Copy)]
struct Sample {
    e: i32,
    continental: i32,
    land: bool,
    plate: u8,
    cell: u32,
}

/// The point `x` m east and `y` m north of `centre` (distances kept
/// from the centre: an azimuthal equidistant window).
fn window_point(centre: V3, x: i64, y: i64) -> V3 {
    let r = (x * x + y * y).isqrt();
    if r == 0 {
        return centre;
    }
    let east = planet::east_at(centre);
    let north = planet::north_at(centre, east);
    let angle = r * ONE / (RADIUS_KM * 1000);
    let (c, s) = (planet::cos(angle), planet::sin(angle));
    let mut p = [0_i64; 3];
    for a in 0..3 {
        let dir = (east[a] * x + north[a] * y) / r;
        p[a] = (centre[a] * c + dir * s) / ONE;
    }
    planet::normalize(p)
}

/// The direction of an equirectangular map's sample.
fn map_point(x: usize, y: usize, w: usize, h: usize) -> V3 {
    let lat = PI / 2 - (2 * y as i64 + 1) * PI / (2 * h as i64);
    let lon = -PI + (2 * x as i64 + 1) * PI / w as i64;
    let (cl, sl) = (planet::cos(lat), planet::sin(lat));
    [cl * planet::cos(lon) / ONE, cl * planet::sin(lon) / ONE, sl]
}

/// The planet as the page reads it today.
fn before(world: &Planet, p: V3) -> Sample {
    let (e, continental) = world.surface(p);
    let cell = world.sphere.cell_of(p);
    Sample {
        e,
        continental: if continental { 1000 } else { 0 },
        land: e > 0 || world.basin_at(p),
        plate: world.plate[cell],
        cell: cell as u32,
    }
}

fn after(g: planet::Ground) -> Sample {
    Sample {
        e: g.height,
        continental: g.continental,
        land: g.land,
        plate: g.plate,
        cell: g.cell,
    }
}

/// The page's picture of a field of samples (`fine_layers`): the height's
/// colour, the shelf paler, the slopes lit from the north-west, the
/// coast dark. `sample_m` is the distance between samples (0: the page's
/// own light, a rise between samples whatever their distance); `wrap`
/// joins the left and right edges.
fn picture(
    s: &[Sample],
    (fw, fh, fine): (usize, usize, usize),
    sample_m: i64,
    wrap: bool,
) -> Vec<Rgb> {
    let (w, h) = (fw / fine, fh / fine);
    // The detail's light reads the pixels' mean heights.
    let mean: Vec<i64> = if sample_m > 0 {
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                (0..fine * fine)
                    .map(|k| i64::from(s[(y * fine + k / fine) * fw + x * fine + k % fine].e))
                    .sum::<i64>()
                    / (fine * fine) as i64
            })
            .collect()
    } else {
        Vec::new()
    };
    let soft = |i: usize| {
        let (x, y) = (i % fw / fine, i / fw / fine);
        let at = |dx: i64, dy: i64| {
            let xx = if wrap {
                (x as i64 + dx).rem_euclid(w as i64)
            } else {
                (x as i64 + dx).clamp(0, w as i64 - 1)
            };
            mean[(y as i64 + dy).clamp(0, h as i64 - 1) as usize * w + xx as usize]
        };
        let rise = (at(1, 0) - at(-1, 0)) + (at(0, 1) - at(0, -1));
        rise * PAGE_SAMPLE_M / (sample_m * fine as i64) / LIGHT_SOFTER
    };
    let right = |i: usize| {
        if wrap {
            (i / fw) * fw + (i % fw + 1) % fw
        } else if i % fw + 1 < fw {
            i + 1
        } else {
            i
        }
    };
    let left = |i: usize| {
        if wrap {
            (i / fw) * fw + (i % fw + fw - 1) % fw
        } else if !i.is_multiple_of(fw) {
            i - 1
        } else {
            i
        }
    };
    let down = |i: usize| (i + fw).min(fw * fh - 1);
    let up = |i: usize| if i >= fw { i - fw } else { i };
    let lit = |i: usize| {
        let e = |j: usize| i64::from(s[j].e);
        let rise = if sample_m > 0 {
            soft(i)
        } else {
            (e(right(i)) - e(left(i))) + (e(down(i)) - e(up(i)))
        };
        let strength = if s[i].e > 0 { 4 } else { 8 };
        1000 + (rise / strength).clamp(-350, 350)
    };
    let mut px = vec![[0_u8; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0_u32; 3];
            for k in 0..fine * fine {
                let i = (y * fine + k / fine) * fw + x * fine + k % fine;
                let Sample {
                    e,
                    continental,
                    land,
                    ..
                } = s[i];
                let mut col = hypsometric(i64::from(e));
                if land && e <= 0 {
                    col = mix([196, 184, 140], [128, 116, 92], i64::from(-e).min(1000));
                } else if e <= 0 {
                    col = mix(col, [150, 190, 210], 350 * i64::from(continental) / 1000);
                }
                let light = lit(i);
                col = col.map(|v| (i64::from(v) * light / 1000).clamp(0, 255) as u8);
                if land != s[right(i)].land || land != s[down(i)].land {
                    col = [25, 25, 25];
                }
                for c in 0..3 {
                    sum[c] += u32::from(col[c]);
                }
            }
            let n = (fine * fine) as u32;
            px[y * w + x] = sum.map(|v| (v / n) as u8);
        }
    }
    px
}

/// The detail's slopes are several times steeper than the page's cells
/// show: its light is this much softer, so a range is not all black and
/// white.
const LIGHT_SOFTER: i64 = 2;

/// How much a boundary's line weighs for the share of a pixel it covers,
/// per mille.
const LINE_WEIGHT: i64 = 2_500;

/// The palette's colours of a ridge and of a transform fault.
const RIDGE: Rgb = [255, 230, 70];
const FAULT: Rgb = [60, 230, 120];

/// The plates' boundaries over a picture, thin: a sample whose plate
/// differs from the next one's is on the line, a pixel takes the line's
/// colour by the share of its samples on it.
fn boundaries(
    world: &Planet,
    detail: &Detail,
    s: &[Sample],
    (fw, fh, fine): (usize, usize, usize),
    point: &(dyn Fn(usize, usize) -> V3 + Sync),
    px: &mut [Rgb],
) {
    let (w, h) = (fw / fine, fh / fine);
    // The page's colours: the two cells' own boundaries; where the
    // smooth line runs through cells that are not on a boundary, their
    // plate's nearest one.
    let near = |c: u32| -> Option<Edge> {
        let (_, src) = world.near[c as usize];
        (src != u32::MAX)
            .then(|| world.edge[src as usize])
            .flatten()
    };
    // (Only what a cell's edge does against the plate across this very
    // line: at a junction a cell faces one plate, and its kind says
    // nothing of its line with a third.)
    let colour = |a: &Sample, b: &Sample| {
        // The edge of plate `me` against plate `across` at a cell or
        // within two cells of it (the drawn line stands off the
        // grid's by a cell or so).
        let facing = |cell: u32, me: u8, across: u8| -> Option<Edge> {
            let sphere = &world.sphere;
            let is = |c: usize| world.edge[c].filter(|e| world.plate[c] == me && e.other == across);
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
            facing(a.cell, a.plate, b.plate),
            facing(b.cell, b.plate, a.plate),
        );
        if ea.is_some() || eb.is_some() {
            boundary_colour(ea, eb)
        } else {
            boundary_colour(near(a.cell), near(b.cell))
        }
    };
    // A sample beside the line is on a transform fault if the end of
    // its ridge's step is within a sample or two.
    let look = (km_between(point(fw / 2, fh / 2), point(fw / 2 + 1, fh / 2)) * 2).max(2);
    let mut on: Vec<Option<Rgb>> = vec![None; fw * fh];
    for i in 0..fw * fh {
        for j in [(i / fw) * fw + (i % fw + 1) % fw, (i + fw).min(fw * fh - 1)] {
            if s[i].plate != s[j].plate {
                let mut col = colour(&s[i], &s[j]);
                // A ridge's steps: the pieces of the line that run
                // along the motion are its transform faults.
                if col == RIDGE && detail.on_transform(point(i % fw, i / fw), look) {
                    col = FAULT;
                }
                on[i] = Some(col);
                on[j] = Some(col);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut n) = ([0_i64; 3], 0_i64);
            for k in 0..fine * fine {
                if let Some(c) = on[(y * fine + k / fine) * fw + x * fine + k % fine] {
                    for a in 0..3 {
                        sum[a] += i64::from(c[a]);
                    }
                    n += 1;
                }
            }
            if n > 0 {
                let line = sum.map(|v| (v / n) as u8);
                let share = (n * 1000 / (fine * fine) as i64 * LINE_WEIGHT / 1000).min(1000);
                px[y * w + x] = mix(px[y * w + x], line, share);
            }
        }
    }
}

/// The figures of a field of samples, each standing for `km2_1000`
/// thousandths of a km²: land share, highest point, and the pieces of
/// land (each a connected set of land samples).
fn figures(name: &str, s: &[Sample], fw: usize, fh: usize, km2_1000: i64) {
    let land = s.iter().filter(|x| x.land).count();
    let top = s.iter().map(|x| x.e).max().unwrap_or(0);
    let mut seen = vec![false; fw * fh];
    let mut sizes: Vec<i64> = Vec::new();
    for start in 0..fw * fh {
        if seen[start] || !s[start].land {
            continue;
        }
        seen[start] = true;
        let (mut stack, mut n) = (vec![start], 0_i64);
        while let Some(i) = stack.pop() {
            n += 1;
            let (x, y) = (i % fw, i / fw);
            let mut go = |j: usize| {
                if !seen[j] && s[j].land {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            if x > 0 {
                go(i - 1);
            }
            if x + 1 < fw {
                go(i + 1);
            }
            if y > 0 {
                go(i - fw);
            }
            if y + 1 < fh {
                go(i + fw);
            }
        }
        sizes.push(n * km2_1000 / 1000);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let mut sea: Vec<i32> = s.iter().filter(|x| !x.land).map(|x| x.e).collect();
    sea.sort_unstable();
    if !sea.is_empty() {
        let q = |k: usize| sea[(sea.len() - 1) * k / 20];
        println!(
            "{name}: the sea's depth, m: deepest {}, 5 % {}, quarter {}, half {}, three quarters {}, 95 % {}",
            q(0),
            q(1),
            q(5),
            q(10),
            q(15),
            q(19)
        );
    }
    let class = |lo: i64, hi: i64| sizes.iter().skip(1).filter(|&&k| k >= lo && k < hi).count();
    println!(
        "{name}: land {:.2} % of the window, highest {top} m, pieces of land {} (largest {} km2); the others: under 100 km2 {}, 100 to 1,000 {}, 1,000 to 10,000 {}, 10,000 and more {}; the ten next largest km2 {:?}",
        land as f64 * 100.0 / (fw * fh) as f64,
        sizes.len(),
        sizes.first().copied().unwrap_or(0),
        class(0, 100),
        class(100, 1_000),
        class(1_000, 10_000),
        class(10_000, i64::MAX),
        sizes.iter().skip(1).take(10).collect::<Vec<_>>(),
    );
}

/// The plates' lines within `km` of a point, for the reader: each
/// plate's size and crust, then for each side of each pair of plates
/// the boundary cells by kind, with how fast the side closes on the
/// other (negative: parts) and slides, mm a year, as the cells' own
/// normals read them.
fn lines_of(world: &Planet, centre: V3, km: i64) {
    let sphere = &world.sphere;
    let n = world.plates.plates.len();
    let mut area = vec![0_i64; n];
    let mut land = vec![0_i64; n];
    for c in 0..planet::CELLS {
        area[world.plate[c] as usize] += i64::from(sphere.area_km2[c]);
        land[world.plate[c] as usize] +=
            i64::from(world.continental[c]) * i64::from(sphere.area_km2[c]);
    }
    let mut rows: std::collections::BTreeMap<(u8, u8, String), (i64, i64, i64)> =
        std::collections::BTreeMap::new();
    for c in 0..planet::CELLS {
        let Some(e) = world.edge[c] else { continue };
        if km_between(sphere.centre[c], centre) > km {
            continue;
        }
        let (closing, slide) = world.plates.motion(
            world.plate[c] as usize,
            e.other as usize,
            sphere.centre[c],
            e.normal,
        );
        let row = rows
            .entry((world.plate[c], e.other, format!("{:?}", e.kind)))
            .or_default();
        row.0 += 1;
        row.1 += closing;
        row.2 += slide;
    }
    let mut seen: Vec<u8> = rows.keys().flat_map(|k| [k.0, k.1]).collect();
    seen.sort_unstable();
    seen.dedup();
    for p in seen {
        let k = p as usize;
        println!(
            "plate {p}: {} k km2, {} % continental crust",
            area[k] / 1000,
            land[k] * 100 / area[k].max(1)
        );
    }
    for ((a, b, kind), (cells, closing, slide)) in rows {
        println!(
            "plate {a} against {b}: {cells} cells {kind}, closing {} mm a year, sliding {}",
            closing / cells,
            slide / cells
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|a| a.parse().ok()).expect("a seed");
    let out = Path::new(args.get(1).expect("an output folder"));
    std::fs::create_dir_all(out).expect("the output folder");
    let threads = par::threads();
    let start = Instant::now();
    let world = Planet::new(seed);
    println!("planet born in {:.1} s", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let detail = Detail::new(&world);
    println!("detail prepared in {:.2} s", start.elapsed().as_secs_f64());
    for job in &args[2..] {
        let part: Vec<&str> = job.split(':').collect();
        let (kind, name) = (part[0], part[1]);
        let num = |k: usize| -> i64 { part[k].parse().expect("a number") };
        let start = Instant::now();
        if kind == "lignes" {
            lines_of(&world, planet::from_lat_lon(num(2), num(3)), num(4));
            continue;
        }
        let (px, w, h) = if part.len() == 3 {
            let w = num(2) as usize;
            let fine = DETAIL_FINE;
            let (fw, fh) = (w * fine, w * fine / 2);
            let rows: Vec<usize> = (0..fh).collect();
            let s: Vec<Sample> = par::par_map(&rows, threads, |&y| {
                (0..fw)
                    .map(|x| {
                        let p = map_point(x, y, fw, fh);
                        after(if kind == "lisse" {
                            detail.smooth(p)
                        } else {
                            detail.at(p)
                        })
                    })
                    .collect::<Vec<Sample>>()
            })
            .concat();
            println!(
                "{name}: {} samples computed in {:.1} s on {threads} threads",
                fw * fh,
                start.elapsed().as_secs_f64()
            );
            let sample_m = 2 * PI * RADIUS_KM * 1000 / ONE / fw as i64;
            let mut px = picture(&s, (fw, fh, fine), sample_m, true);
            boundaries(
                &world,
                &detail,
                &s,
                (fw, fh, fine),
                &|x, y| map_point(x, y, fw, fh),
                &mut px,
            );
            (px, w, w / 2)
        } else {
            let centre = planet::from_lat_lon(num(2), num(3));
            let (km, side) = (num(4), num(5) as usize);
            let fine = if kind == "avant" {
                PAGE_FINE
            } else {
                DETAIL_FINE
            };
            let f = side * fine;
            let sample_m = km * 1000 / f as i64;
            let rows: Vec<usize> = (0..f).collect();
            let s: Vec<Sample> = par::par_map(&rows, threads, |&y| {
                (0..f)
                    .map(|x| {
                        let at = |k: usize| (2 * k as i64 + 1 - f as i64) * km * 500 / f as i64;
                        let p = window_point(centre, at(x), -at(y));
                        match kind {
                            "avant" => before(&world, p),
                            "lisse" => after(detail.smooth(p)),
                            _ => after(detail.at(p)),
                        }
                    })
                    .collect::<Vec<Sample>>()
            })
            .concat();
            println!(
                "{name}: {} samples computed in {:.2} s on {threads} threads",
                f * f,
                start.elapsed().as_secs_f64()
            );
            figures(name, &s, f, f, sample_m * sample_m / 1000);
            let light = if kind == "avant" { 0 } else { sample_m };
            let mut px = picture(&s, (f, f, fine), light, false);
            if kind == "bords" {
                let at = |k: usize| (2 * k as i64 + 1 - f as i64) * km * 500 / f as i64;
                boundaries(
                    &world,
                    &detail,
                    &s,
                    (f, f, fine),
                    &|x, y| window_point(centre, at(x), -at(y)),
                    &mut px,
                );
            }
            (px, side, side)
        };
        let file = png(w, h, &px);
        println!("{name}: {w} x {h}, {} kB", file.len() / 1000);
        std::fs::write(out.join(format!("{name}.png")), file).expect("a picture");
    }
}
