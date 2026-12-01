//! The tissue's first small test (model e, 1 December 2026): a flat
//! square of linked cells, a slab pulling on its west edge, a continent
//! held on its east edge. The pull turns 45° toward the south at 25 My
//! and stops at 40 My. A line of numbers a step, a picture every 5 My,
//! a contact sheet, and the checks of the test at the end.
//!
//!     cargo run --release -p planet --example tissu -- --out DIR
//!         [--side 50] [--until 50] [--rest 0] [--mu 100] [--heal 100]
//!         [--no-png]
//!
//! Each picture, three panels: the plates (clusters of cells whose links
//! hold and are not weak; continents paler), the yielding links (red
//! opens, green slides, blue closes) and the velocities (black, 1 px a
//! mm a year); the damage (white to dark red); the floor's age (red young
//! to blue old, sand the continent).

#![allow(
    clippy::print_stdout,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    reason = "a probe's drawing and counting: arithmetic over bounded pixels and cells"
)]

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use planet::Settings;
use planet::tissue::{DAMAGE_FULL, Drive, Mode, Setup, Tissue, WEAK};

#[path = "common/png.rs"]
mod png;
use png::Rgb;

/// The scene's times, thousands of years.
const TURN_KYR: i64 = 25_000;
const STOP_KYR: i64 = 40_000;
const FRAME_KYR: i64 = 5_000;
/// Pixels a cell in a frame's panels, and in the contact sheet.
const PX: usize = 8;
const SHEET_PX: usize = 4;

/// A yielding link: east (true) or south of a cell, its cell.
type LinkId = (bool, usize);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|k| args.get(k + 1).cloned())
    };
    let num = |name: &str, d: i64| arg(name).map_or(d, |v| v.parse().expect("a number"));
    let out = PathBuf::from(arg("--out").unwrap_or_else(|| ".".into()));
    let pictures = !args.iter().any(|a| a == "--no-png");
    let side = num("--side", 50) as usize;
    let until = num("--until", 50) * 1000;
    let rest = num("--rest", 0) * 1000;
    let s = Settings::default();
    let mut setup = Setup {
        cols: side,
        rows: side,
        mu_intact: num("--mu", 100),
        heal_my: num("--heal", 100),
        ..Setup::default()
    };
    // The continent: the east third, the middle two fifths of the rows.
    setup.continent = [side * 32 / 50, side, side * 15 / 50, side * 35 / 50];
    std::fs::create_dir_all(&out).expect("the out folder");
    let mut t = Tissue::new(setup, &s);
    let n = side * side;
    println!(
        "# side {side} cells {n} mu {}‰ damaged {}‰ heal {} My stiffness {} (units/µm a year)",
        setup.mu_intact,
        setup.mu_damaged,
        setup.heal_my,
        t.stiffness()
    );
    println!(
        "# t_My dt_kyr newton cg ms yielding open slide close deform% fast% widest wide_runs narrow% plates clusters vmax_mm jacc near% area_err ocean_err cont_err"
    );
    let mut table = String::new();
    let mut frames: Vec<(i64, Vec<Rgb>)> = Vec::new();
    let mut prev: HashSet<LinkId> = HashSet::new();
    let mut weak_at_turn: HashSet<LinkId> = HashSet::new();
    let mut profiles: Vec<(i64, String)> = Vec::new();
    let mut yield_at_turn: HashSet<LinkId> = HashSet::new();
    // The checks' tallies.
    let mut worst_deform = 0.0_f64;
    let mut sum_deform = 0.0_f64;
    let mut active_steps = 0;
    let mut widest = 0;
    let mut wide_runs_steps = 0;
    let mut jaccs: Vec<f64> = Vec::new();
    let mut nears: Vec<f64> = Vec::new();
    let (mut reused, mut after_turn) = (0_usize, 0_usize);
    let mut new_bands_cells: HashSet<usize> = HashSet::new();
    let mut ms_total = 0.0_f64;
    let mut steps = 0;
    let mut max_err = 0_i128;
    let mut born_open: HashSet<usize> = HashSet::new();
    let mut born_slide = 0_usize;
    let mut weld: Vec<(i64, usize, usize, i64)> = Vec::new();
    if pictures {
        frames.push((0, frame(&t)));
    }
    let end = until + rest;
    while t.t_kyr < end {
        let next = ((t.t_kyr / FRAME_KYR) + 1) * FRAME_KYR;
        let drive = Drive {
            pull: t.t_kyr < STOP_KYR,
            angle_deg: if t.t_kyr < TURN_KYR { 0 } else { 45 },
        };
        let clock = Instant::now();
        let log = t.step(&s, drive, (next - t.t_kyr).min(1000));
        let ms = clock.elapsed().as_secs_f64() * 1000.0;
        ms_total += ms;
        steps += 1;
        let now = yielding(&t);
        let (mut open, mut slide, mut close) = (0, 0, 0);
        for &(east, i) in &now {
            match if east { t.mode_x[i] } else { t.mode_y[i] } {
                Mode::Opens => {
                    open += 1;
                    if east && i % side > 0 {
                        born_open.insert(i % side);
                    }
                }
                Mode::Slides => slide += 1,
                Mode::Closes => close += 1,
                Mode::Holds => {}
            }
        }
        born_slide = born_slide.max(slide);
        let inter = now.intersection(&prev).count();
        let union = now.union(&prev).count();
        let jacc = if union == 0 {
            1.0
        } else {
            inter as f64 / union as f64
        };
        let near = if now.is_empty() {
            1.0
        } else {
            now.iter().filter(|l| close_to(l, &prev, side)).count() as f64 / now.len() as f64
        };
        let deform = log.deforming as f64 * 100.0 / n as f64;
        if drive.pull {
            active_steps += 1;
            sum_deform += deform;
            worst_deform = worst_deform.max(deform);
            widest = widest.max(log.widest);
            if log.wide_runs > 0 {
                wide_runs_steps += 1;
            }
            // Flicker is read where the forces stand still: not the first
            // step after a change of the forces.
            if !prev.is_empty() && log.t_kyr != TURN_KYR + log.dt_kyr {
                jaccs.push(jacc);
                nears.push(near);
            }
        }
        if t.t_kyr > TURN_KYR && drive.pull {
            for l in &now {
                after_turn += 1;
                if close_to(l, &weak_at_turn, side) || close_to(l, &yield_at_turn, side) {
                    reused += 1;
                } else {
                    new_bands_cells.insert(l.1);
                }
            }
        }
        if t.t_kyr == TURN_KYR || t.t_kyr == STOP_KYR - log.dt_kyr {
            profiles.push((t.t_kyr, profile(&t, side)));
        }
        if t.t_kyr == TURN_KYR {
            weak_at_turn = weak_links(&t);
            yield_at_turn.clone_from(&now);
        }
        if t.t_kyr >= STOP_KYR {
            let weak = weak_links(&t).len();
            let dmax = (0..n).map(|i| t.damage(i)).max().unwrap_or(0);
            weld.push((t.t_kyr, log.plates, weak, dmax));
        }
        max_err = max_err
            .max(log.area_err.abs())
            .max(log.ocean_err.abs())
            .max(log.cont_err.abs());
        let narrow = if log.yielding == 0 {
            100.0
        } else {
            log.narrow_links as f64 * 100.0 / log.yielding as f64
        };
        let line = format!(
            "{:6.2} {:5} {:3} {:5} {:7.1} {:5} {:4} {:4} {:4} {:6.2} {:6.2} {:3} {:3} {:6.1} {:3} {:4} {:6.1} {:5.2} {:6.1} {} {} {}",
            t.t_kyr as f64 / 1000.0,
            log.dt_kyr,
            log.picard,
            log.cg,
            ms,
            log.yielding,
            open,
            slide,
            close,
            deform,
            log.fast as f64 * 100.0 / n as f64,
            log.widest,
            log.wide_runs,
            narrow,
            log.plates,
            log.clusters,
            log.vmax as f64 / 1000.0,
            jacc,
            near * 100.0,
            log.area_err,
            log.ocean_err,
            log.cont_err
        );
        println!("{line}");
        let _ = writeln!(table, "{line}");
        prev = now;
        if pictures && t.t_kyr % FRAME_KYR == 0 && (t.t_kyr <= until || t.t_kyr % 10_000 == 0) {
            let img = frame(&t);
            let (w, h) = frame_size(side);
            std::fs::write(
                out.join(format!("tissu-{:03}ma.png", t.t_kyr / 1000)),
                png::png(w, h, &img),
            )
            .expect("a frame");
            frames.push((t.t_kyr, img));
        }
    }
    if pictures {
        let (w, h) = frame_size(side);
        std::fs::write(out.join("tissu-000ma.png"), png::png(w, h, &frames[0].1)).expect("a frame");
        let (sw, sh, sheet) = contact(&frames, side);
        std::fs::write(out.join("planche.png"), png::png(sw, sh, &sheet)).expect("the sheet");
    }
    // The checks.
    let mut rep = String::new();
    for (tk, p) in &profiles {
        let _ = writeln!(
            rep,
            "speed at {} My, mm a year by column (mean of the rows, east-west / north-south): {p}",
            tk / 1000
        );
    }
    let mean = |v: &[f64]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    let min = |v: &[f64]| v.iter().copied().fold(1.0_f64, f64::min);
    let _ = writeln!(
        rep,
        "steps {steps}, {:.1} ms a step on average ({side}×{side} = {n} cells)",
        ms_total / f64::from(steps.max(1))
    );
    let _ = writeln!(
        rep,
        "blocks: deforming cells {:.1}% on average, {:.1}% at worst, while pulled ({active_steps} steps)",
        sum_deform / f64::from(active_steps.max(1)),
        worst_deform
    );
    let _ = writeln!(
        rep,
        "bands: widest run of side-by-side yielding links {widest}; steps with a run wider than 3: {wide_runs_steps}"
    );
    let mut cols: Vec<usize> = born_open.into_iter().collect();
    cols.sort_unstable();
    let _ = writeln!(
        rep,
        "born: columns where an east link opened, away from the trench's own column: {cols:?}; most sliding links at once {born_slide}"
    );
    let _ = writeln!(
        rep,
        "flicker: yielding links kept from one step to the next (Jaccard) mean {:.2}, worst {:.2}; within one cell mean {:.0}%, worst {:.0}%",
        mean(&jaccs),
        min(&jaccs),
        mean(&nears) * 100.0,
        min(&nears) * 100.0
    );
    let _ = writeln!(
        rep,
        "memory: after the turn, {reused} of {after_turn} yielding link-steps ({:.0}%) on the weak or yielding links of 25 My (within one cell); cells of new bands {}",
        if after_turn == 0 {
            0.0
        } else {
            reused as f64 * 100.0 / after_turn as f64
        },
        new_bands_cells.len()
    );
    for (k, (tk, plates, weak, dmax)) in weld.iter().enumerate() {
        if k == 0 || tk % 10_000 == 0 || k + 1 == weld.len() {
            let _ = writeln!(
                rep,
                "welding: at {} My, {plates} plates, {weak} weak links, the most damaged cell {:.2}",
                tk / 1000,
                *dmax as f64 / DAMAGE_FULL as f64
            );
        }
    }
    let _ = writeln!(rep, "conservation: largest ledger error {max_err}");
    print!("{rep}");
    std::fs::write(out.join("releves.txt"), table).expect("the table");
    std::fs::write(out.join("bilan.txt"), rep).expect("the summary");
}

/// The links that yield now.
fn yielding(t: &Tissue) -> HashSet<LinkId> {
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
fn profile(t: &Tissue, side: usize) -> String {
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
fn weak_links(t: &Tissue) -> HashSet<LinkId> {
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
fn close_to(l: &LinkId, set: &HashSet<LinkId>, side: usize) -> bool {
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

fn frame_size(side: usize) -> (usize, usize) {
    (3 * side * PX + 2 * PX, side * PX + 5 * PX)
}

/// A frame: the time, then three panels.
fn frame(t: &Tissue) -> Vec<Rgb> {
    let side = t.setup.cols;
    let (w, h) = frame_size(side);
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
fn contact(frames: &[(i64, Vec<Rgb>)], side: usize) -> (usize, usize, Vec<Rgb>) {
    let (fw, _) = frame_size(side);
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

fn fill(img: &mut [Rgb], w: usize, x: usize, y: usize, dx: usize, dy: usize, c: Rgb) {
    let h = img.len() / w;
    for yy in y..(y + dy).min(h) {
        for xx in x..(x + dx).min(w) {
            img[yy * w + xx] = c;
        }
    }
}

fn line(img: &mut [Rgb], w: usize, h: usize, x0: i64, y0: i64, x1: i64, y1: i64, c: Rgb) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for k in 0..=steps {
        let x = x0 + (x1 - x0) * k / steps;
        let y = y0 + (y1 - y0) * k / steps;
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            img[y as usize * w + x as usize] = c;
        }
    }
}

fn mix(a: Rgb, b: Rgb, t: i64) -> Rgb {
    let t = t.clamp(0, 1000);
    let m = |x: u8, y: u8| ((i64::from(x) * (1000 - t) + i64::from(y) * t) / 1000) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

fn plate_colour(root: usize) -> Rgb {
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

fn age_colour(age: i64) -> Rgb {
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
fn text(img: &mut [Rgb], w: usize, x: usize, y: usize, s: &str, c: Rgb, scale: usize) {
    let glyph = |ch: char| -> [u8; 5] {
        match ch {
            '0' => [7, 5, 5, 5, 7],
            '1' => [2, 6, 2, 2, 7],
            '2' => [7, 1, 7, 4, 7],
            '3' => [7, 1, 7, 1, 7],
            '4' => [5, 5, 7, 1, 1],
            '5' => [7, 4, 7, 1, 7],
            '6' => [7, 4, 7, 5, 7],
            '7' => [7, 1, 1, 1, 1],
            '8' => [7, 5, 7, 5, 7],
            '9' => [7, 5, 7, 1, 7],
            'M' => [5, 7, 7, 5, 5],
            'A' => [2, 5, 7, 5, 5],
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
