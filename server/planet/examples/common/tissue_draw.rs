//! The drawings and counts shared by the tissue's probes (`tissu`,
//! `hybride`): a frame of three panels (plates and yielding links,
//! damage, the floor's age), the contact sheet, and the sets of links the
//! checks compare.

#![allow(
    dead_code,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::many_single_char_names,
    reason = "a probe's drawing and counting: arithmetic over bounded pixels and cells"
)]

use std::collections::HashSet;
use std::fmt::Write as _;

use planet::tissue::{DAMAGE_FULL, Mode, Tissue, WEAK};

use super::png::Rgb;

/// A yielding link: east (true) or south of a cell, its cell.
pub type LinkId = (bool, usize);

/// The links that yield now.
pub fn yielding(t: &Tissue) -> HashSet<LinkId> {
    let mut set = HashSet::new();
    for i in 0..t.mode_x.len() {
        if t.mode_x[i] != Mode::Holds {
            set.insert((true, i));
        }
        if t.mode_y[i] != Mode::Holds {
            set.insert((false, i));
        }
    }
    set
}

/// The mean velocity of some columns, in mm a year.
pub fn profile(t: &Tissue, side: usize) -> String {
    let mut out = String::new();
    for c in [0, 1, 2, 3, 5, 10, 20, 28, 30, 32, 34, 36, 40, 45, 49] {
        if c >= side {
            continue;
        }
        let (mut sx, mut sy) = (0i64, 0i64);
        for r in 0..side {
            let (vx, vy) = t.velocity(r * side + c);
            sx += vx;
            sy += vy;
        }
        let k = side as i64 * 1000;
        let _ = write!(
            out,
            " c{c} {:.1}/{:.1}",
            sx as f64 / k as f64,
            sy as f64 / k as f64
        );
    }
    out
}

/// The links whose damage passes [`WEAK`].
pub fn weak_links(t: &Tissue) -> HashSet<LinkId> {
    let side = t.setup.cols;
    let n = side * t.setup.rows;
    let mut set = HashSet::new();
    for i in 0..n {
        if i % side + 1 < side && t.link_damage(i, i + 1) >= WEAK {
            set.insert((true, i));
        }
        if t.link_damage(i, (i + side) % n) >= WEAK {
            set.insert((false, i));
        }
    }
    set
}

/// Whether a link of the same direction within one cell is in `set`.
pub fn close_to(l: &LinkId, set: &HashSet<LinkId>, side: usize) -> bool {
    let n = side * side;
    let (east, i) = *l;
    let (c, r) = ((i % side) as i64, (i / side) as i64);
    for dr in -1..=1_i64 {
        for dc in -1..=1_i64 {
            let cc = c + dc;
            if cc < 0 || cc >= side as i64 {
                continue;
            }
            let rr = (r + dr).rem_euclid(side as i64);
            let j = (rr * side as i64 + cc) as usize % n;
            if set.contains(&(east, j)) {
                return true;
            }
        }
    }
    false
}

pub fn frame_size(side: usize, px: usize) -> (usize, usize) {
    (3 * side * px + 2 * px, side * px + 5 * px)
}

/// A frame: the time, then three panels.
pub fn frame(t: &Tissue, px: usize) -> Vec<Rgb> {
    #[allow(
        non_snake_case,
        reason = "the pixels a cell, as the first probe's constant"
    )]
    let PX = px;
    let side = t.setup.cols;
    let (w, h) = frame_size(side, px);
    let mut img = vec![[255, 255, 255]; w * h];
    let top = 5 * PX;
    let panel = side * PX;
    let plates = t.plates();
    for i in 0..side * side {
        let (c, r) = (i % side, i / side);
        let p = plate_colour(plates[i]);
        let p = if t.continental(i) {
            mix(p, [250, 235, 190], 450)
        } else {
            p
        };
        let d = t.damage(i) * 1000 / DAMAGE_FULL;
        let dmg = mix([255, 255, 255], [120, 0, 30], d);
        let age = if t.continental(i) {
            [215, 190, 140]
        } else {
            age_colour(t.age_my(i))
        };
        for (k, col) in [p, dmg, age].into_iter().enumerate() {
            let x0 = k * (panel + PX);
            fill(&mut img, w, x0 + c * PX, top + r * PX, PX, PX, col);
        }
    }
    // Yielding links on the first panel.
    for i in 0..side * side {
        let (c, r) = (i % side, i / side);
        for east in [true, false] {
            let m = if east { t.mode_x[i] } else { t.mode_y[i] };
            let col = match m {
                Mode::Holds => continue,
                Mode::Opens => [220, 20, 20],
                Mode::Slides => [10, 170, 60],
                Mode::Closes => [30, 60, 230],
            };
            if east {
                fill(&mut img, w, (c + 1) * PX - 1, top + r * PX, 3, PX, col);
            } else if r + 1 < side {
                fill(&mut img, w, c * PX, top + (r + 1) * PX - 1, PX, 3, col);
            }
        }
    }
    // Velocities, every 5 cells, 1 px a mm a year.
    for r in (2..side).step_by(5) {
        for c in (2..side).step_by(5) {
            let (vx, vy) = t.velocity(r * side + c);
            let (x0, y0) = ((c * PX + PX / 2) as i64, (top + r * PX + PX / 2) as i64);
            let (x1, y1) = (x0 + vx / 1000, y0 + vy / 1000);
            line(&mut img, w, h, x0, y0, x1, y1, [0, 0, 0]);
            fill(
                &mut img,
                w,
                (x1 - 1).max(0) as usize,
                (y1 - 1).max(0) as usize,
                3,
                3,
                [0, 0, 0],
            );
        }
    }
    text(
        &mut img,
        w,
        PX,
        PX,
        &format!("{} MA", t.t_kyr / 1000),
        [0, 0, 0],
        3,
    );
    img
}

/// The contact sheet: each frame's first two panels, small, four a row.
pub fn contact(frames: &[(i64, Vec<Rgb>)], side: usize, px: usize) -> (usize, usize, Vec<Rgb>) {
    #[allow(
        non_snake_case,
        reason = "the pixels a cell, as the first probe's constant"
    )]
    let (PX, SHEET_PX) = (px, (px / 2).max(1));
    let (fw, _) = frame_size(side, px);
    let scale = PX / SHEET_PX;
    let cell_w = 2 * side * SHEET_PX + SHEET_PX;
    let cell_h = side * SHEET_PX + 6 * SHEET_PX;
    let per_row = 4;
    let rows = frames.len().div_ceil(per_row);
    let (w, h) = (per_row * (cell_w + 4 * SHEET_PX), rows * cell_h);
    let mut img = vec![[255, 255, 255]; w * h];
    for (k, (tk, f)) in frames.iter().enumerate() {
        let (ox, oy) = (
            (k % per_row) * (cell_w + 4 * SHEET_PX),
            (k / per_row) * cell_h,
        );
        let top = 5 * PX;
        for y in 0..side * SHEET_PX {
            for x in 0..cell_w {
                let sx = x * scale;
                let sy = top + y * scale;
                if sx < fw {
                    img[(oy + 5 * SHEET_PX + y) * w + ox + x] = f[sy * fw + sx];
                }
            }
        }
        text(
            &mut img,
            w,
            ox + SHEET_PX,
            oy + SHEET_PX / 2,
            &format!("{} MA", tk / 1000),
            [0, 0, 0],
            2,
        );
    }
    (w, h, img)
}

pub fn fill(img: &mut [Rgb], w: usize, x: usize, y: usize, dx: usize, dy: usize, c: Rgb) {
    let h = img.len() / w;
    for yy in y..(y + dy).min(h) {
        for xx in x..(x + dx).min(w) {
            img[yy * w + xx] = c;
        }
    }
}

pub fn line(img: &mut [Rgb], w: usize, h: usize, x0: i64, y0: i64, x1: i64, y1: i64, c: Rgb) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for k in 0..=steps {
        let x = x0 + (x1 - x0) * k / steps;
        let y = y0 + (y1 - y0) * k / steps;
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            img[y as usize * w + x as usize] = c;
        }
    }
}

pub fn mix(a: Rgb, b: Rgb, t: i64) -> Rgb {
    let t = t.clamp(0, 1000);
    let m = |x: u8, y: u8| ((i64::from(x) * (1000 - t) + i64::from(y) * t) / 1000) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

pub fn plate_colour(root: usize) -> Rgb {
    const COLOURS: [Rgb; 10] = [
        [120, 160, 210],
        [230, 170, 90],
        [150, 200, 130],
        [200, 140, 200],
        [240, 220, 120],
        [120, 200, 200],
        [210, 120, 120],
        [170, 170, 120],
        [140, 140, 220],
        [200, 200, 200],
    ];
    let h = (root as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 60;
    COLOURS[h as usize % COLOURS.len()]
}

pub fn age_colour(age: i64) -> Rgb {
    const STOPS: [(i64, Rgb); 5] = [
        (0, [200, 30, 40]),
        (10, [245, 140, 40]),
        (30, [245, 225, 80]),
        (60, [110, 200, 110]),
        (130, [70, 140, 220]),
    ];
    for k in 0..STOPS.len() - 1 {
        let ((a, ca), (b, cb)) = (STOPS[k], STOPS[k + 1]);
        if age <= b {
            return mix(ca, cb, (age - a).max(0) * 1000 / (b - a));
        }
    }
    STOPS[STOPS.len() - 1].1
}

/// A 3 × 5 font for the time's label.
pub fn text(img: &mut [Rgb], w: usize, x: usize, y: usize, s: &str, c: Rgb, scale: usize) {
    let glyph = |ch: char| -> [u8; 5] {
        match ch {
            '0' => [7, 5, 5, 5, 7],
            '1' => [2, 6, 2, 2, 7],
            '2' => [7, 1, 7, 4, 7],
            '3' => [7, 1, 7, 1, 7],
            '4' => [5, 5, 7, 1, 1],
            '5' | 'S' => [7, 4, 7, 1, 7],
            '6' => [7, 4, 7, 5, 7],
            '7' => [7, 1, 1, 1, 1],
            '8' => [7, 5, 7, 5, 7],
            '9' => [7, 5, 7, 1, 7],
            'M' => [5, 7, 7, 5, 5],
            'A' => [2, 5, 7, 5, 5],
            'B' => [6, 5, 6, 5, 6],
            'D' => [6, 5, 5, 5, 6],
            'E' => [7, 4, 6, 4, 7],
            'H' => [5, 5, 7, 5, 5],
            'I' => [7, 2, 2, 2, 7],
            'L' => [4, 4, 4, 4, 7],
            'R' => [6, 5, 6, 5, 5],
            'T' => [7, 2, 2, 2, 2],
            'U' => [5, 5, 5, 5, 7],
            'Y' => [5, 5, 2, 2, 2],
            '=' => [0, 7, 0, 7, 0],
            _ => [0; 5],
        }
    };
    for (k, ch) in s.chars().enumerate() {
        let g = glyph(ch);
        for (row, bits) in g.iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    fill(
                        img,
                        w,
                        x + (k * 4 + col) * scale,
                        y + row * scale,
                        scale,
                        scale,
                        c,
                    );
                }
            }
        }
    }
}
