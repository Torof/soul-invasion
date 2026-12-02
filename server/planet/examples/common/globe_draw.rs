//! The drawings of the tissue on a grid (`sphere`): the whole planet on
//! a map (longitude across, latitude down, equal angles), or a sheet of
//! `cols` × `rows` cells, each as the square's frame: three panels
//! (plates and yielding links, damage, the floor's age with the
//! continents).

#![allow(
    dead_code,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    reason = "a probe's drawing: arithmetic over bounded pixels and cells"
)]

use planet::tissue::globe::Globe;
use planet::tissue::{DAMAGE_FULL, Mode};
use planet::{Sphere, V3, from_lat_lon, latitude, longitude};

use super::png::Rgb;
use super::tissue_draw::{age_colour, fill, mix, plate_colour, text};

/// The map's cell under each pixel (`w` × `h`, longitude −180 to 180,
/// latitude 90 to −90).
pub fn map_cells(sphere: &Sphere, w: usize, h: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let lon = ((2 * x + 1) as i64 * 1800 / w as i64) - 1800;
            let lat = 900 - ((2 * y + 1) as i64 * 900 / h as i64);
            out.push(sphere.cell_of(from_lat_lon(lat, lon)));
        }
    }
    out
}

/// A direction's pixel on the map.
pub fn pixel(v: V3, w: usize, h: usize) -> (usize, usize) {
    let (lat, lon) = (latitude(v), longitude(v));
    let x = ((lon + 1800) * w as i64 / 3600).clamp(0, w as i64 - 1) as usize;
    let y = ((900 - lat) * h as i64 / 1800).clamp(0, h as i64 - 1) as usize;
    (x, y)
}

/// The three colours of a cell.
fn colours(g: &Globe, plates: &[u32], i: usize) -> [Rgb; 3] {
    let p = plate_colour(plates[i] as usize);
    let cont = g.cont_permil(i);
    let p = if g.continental(i) {
        mix(p, [250, 235, 190], 450)
    } else {
        p
    };
    let d = g.damage(i) * 1000 / DAMAGE_FULL;
    let dmg = mix([255, 255, 255], [120, 0, 30], d);
    let age = mix(
        age_colour(g.age_my(i)),
        [215, 190, 140],
        cont.clamp(0, 1000),
    );
    [p, dmg, age]
}

fn mode_colour(m: Mode) -> Option<Rgb> {
    match m {
        Mode::Holds => None,
        Mode::Opens => Some([220, 20, 20]),
        Mode::Slides => Some([10, 170, 60]),
        Mode::Closes => Some([30, 60, 230]),
    }
}

/// The whole planet: three maps `w` × `h` side by side, with a title.
pub fn planet_frame(
    g: &Globe,
    cells: &[usize],
    w: usize,
    h: usize,
    title: &str,
) -> (usize, Vec<Rgb>) {
    let gap = 8;
    let top = 24;
    let width = 3 * w + 2 * gap;
    let height = h + top;
    let mut img = vec![[255, 255, 255]; width * height];
    let (plates, _) = g.plates();
    for y in 0..h {
        for x in 0..w {
            let c = colours(g, &plates, cells[y * w + x]);
            for k in 0..3 {
                img[(top + y) * width + k * (w + gap) + x] = c[k];
            }
        }
    }
    // Yielding links: a dot at their middle on the first panel.
    for l in 0..g.net.links.len() {
        let Some(col) = mode_colour(g.mode[l]) else {
            continue;
        };
        let mid = planet::tissue::globe::net::middle(&g.net, l);
        let (x, y) = pixel(mid, w, h);
        fill(
            &mut img,
            width,
            x.saturating_sub(1),
            top + y.saturating_sub(1),
            2,
            2,
            col,
        );
    }
    text(&mut img, width, 4, 4, title, [0, 0, 0], 3);
    (width, img)
}

/// A sheet of `cols` × `rows` cells (cell `r × cols + c`), `px` pixels a
/// cell: three panels side by side, the yielding links drawn between
/// their cells, with a title.
pub fn sheet_frame(
    g: &Globe,
    pos: &dyn Fn(usize) -> (usize, usize),
    cols: usize,
    rows: usize,
    px: usize,
    title: &str,
) -> (usize, Vec<Rgb>) {
    let panel = cols * px;
    let top = 5 * px;
    let width = 3 * panel + 2 * px;
    let height = rows * px + top;
    let mut img = vec![[255, 255, 255]; width * height];
    let (plates, _) = g.plates();
    let n = g.net.len();
    for i in 0..n {
        let (c, r) = pos(i);
        if c >= cols || r >= rows {
            continue;
        }
        let col = colours(g, &plates, i);
        for k in 0..3 {
            fill(
                &mut img,
                width,
                k * (panel + px) + c * px,
                top + r * px,
                px,
                px,
                col[k],
            );
        }
    }
    for (l, k) in g.net.links.iter().enumerate() {
        let Some(col) = mode_colour(g.mode[l]) else {
            continue;
        };
        let ((ci, ri), (cj, rj)) = (pos(k.i as usize), pos(k.j as usize));
        if ci.max(cj) >= cols || ri.max(rj) >= rows {
            continue;
        }
        let (ca, ra, cb, rb) = if (ri, ci) <= (rj, cj) {
            (ci, ri, cj, rj)
        } else {
            (cj, rj, ci, ri)
        };
        if ra == rb && cb == ca + 1 {
            fill(
                &mut img,
                width,
                (ca + 1) * px - 1,
                top + ra * px,
                3,
                px,
                col,
            );
        } else if ca == cb && rb == ra + 1 {
            fill(
                &mut img,
                width,
                ca * px,
                top + (ra + 1) * px - 1,
                px,
                3,
                col,
            );
        }
    }
    text(&mut img, width, px, px, title, [0, 0, 0], 3);
    (width, img)
}

/// Frames stacked one under the other (same widths).
pub fn stack(frames: &[(usize, Vec<Rgb>)]) -> (usize, usize, Vec<Rgb>) {
    let w = frames.iter().map(|f| f.0).max().unwrap_or(1);
    let mut img = Vec::new();
    let mut h = 0;
    for (fw, f) in frames {
        let fh = f.len() / fw;
        for y in 0..fh {
            for x in 0..w {
                img.push(if x < *fw {
                    f[y * fw + x]
                } else {
                    [255, 255, 255]
                });
            }
        }
        h += fh;
    }
    (w, h, img)
}
