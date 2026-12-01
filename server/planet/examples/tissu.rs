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
use planet::tissue::{DAMAGE_FULL, Drive, Mode, Setup, Tissue};

#[path = "common/png.rs"]
mod png;
use png::Rgb;
#[path = "common/tissue_draw.rs"]
mod tissue_draw;
use tissue_draw::{LinkId, close_to, contact, frame, frame_size, profile, weak_links, yielding};

/// The scene's times, thousands of years.
const TURN_KYR: i64 = 25_000;
const STOP_KYR: i64 = 40_000;
const FRAME_KYR: i64 = 5_000;
/// Pixels a cell in a frame's panels (half in the contact sheet).
const PX: usize = 8;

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
        frames.push((0, frame(&t, PX)));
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
            let img = frame(&t, PX);
            let (w, h) = frame_size(side, PX);
            std::fs::write(
                out.join(format!("tissu-{:03}ma.png", t.t_kyr / 1000)),
                png::png(w, h, &img),
            )
            .expect("a frame");
            frames.push((t.t_kyr, img));
        }
    }
    if pictures {
        let (w, h) = frame_size(side, PX);
        std::fs::write(out.join("tissu-000ma.png"), png::png(w, h, &frames[0].1)).expect("a frame");
        let (sw, sh, sheet) = contact(&frames, side, PX);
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
