//! The hybrid's small test (model e, test 2, 1 December 2026): the first
//! test's scene (a slab pulling on the west edge of a square of linked
//! cells, a continent held on its east edge, the pull turning 45° toward
//! the south at 25 My and stopping at 40 My), run by the whole tissue
//! (test 1) and by the hybrid (blocks between evaluations, the tissue's law
//! every few My) side by side, step by step, with the same counts.
//!
//!     cargo run --release -p planet --example hybride -- --out DIR
//!         [--side 50] [--until 50] [--rest 0] [--mu 268] [--heal 100]
//!         [--every 1,2,5] [--no-tissue] [--pair 5] [--no-png]
//!
//! Each run writes its frames (as `tissu`), its contact sheet, its table
//! (`releves.txt`) and its checks (`bilan.txt`) in its own folder; the
//! comparison of each hybrid with the tissue goes to `comparaison.txt`,
//! and side-by-side frames (tissue | hybrid of `--pair` My) at 25, 35 and
//! 50 My to `cote-a-cote-XXXma.png`.
//!
//! The bench (`planet::tissue::bench`) reads every run at every step as
//! well: its `EARTH` lines every 5 My and its table against the Earth go
//! to `terre.txt`, and the checks it gives back (deforming area, the
//! ridge's birth, the weld, the ledgers, the block's speed, the flicker),
//! beside the probe's own, to `bilan.txt`.

#![allow(
    clippy::print_stdout,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::similar_names,
    clippy::needless_range_loop,
    clippy::many_single_char_names,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    reason = "a probe's drawing and counting: arithmetic over bounded pixels and cells"
)]

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use planet::Settings;
use planet::tissue::bench::{self, Nature, Reading};
use planet::tissue::hybrid::Hybrid;
use planet::tissue::{DAMAGE_FULL, Drive, Log, Mode, Setup, Tissue};

#[path = "common/png.rs"]
mod png;
use png::Rgb;
#[path = "common/tissue_draw.rs"]
mod tissue_draw;
use tissue_draw::{
    LinkId, close_to, contact, fill, frame, frame_size, profile, text, weak_links, yielding,
};

/// The scene's times, thousands of years.
const TURN_KYR: i64 = 25_000;
const STOP_KYR: i64 = 40_000;
const FRAME_KYR: i64 = 5_000;
/// The times of the side-by-side frames, thousands of years.
const PAIRS: [i64; 3] = [25_000, 35_000, 50_000];
/// A ridge is born when this share of the rows (‰) has an east link
/// opening within one cell of the same column, away from the trench (its
/// own link and the next), two steps running.
const BORN_ROWS: usize = 800;

/// A run: the whole tissue, or the hybrid.
enum Run {
    Tissue(Box<Tissue>),
    Hybrid(Box<Hybrid>),
}

/// A run and its counts.
struct Probe {
    name: String,
    every_kyr: i64,
    run: Run,
    dir: PathBuf,
    table: String,
    frames: Vec<(i64, Vec<Rgb>)>,
    /// Each step's yielding links (the trench's own east links left out).
    bands: Vec<HashSet<LinkId>>,
    /// Each step's mean velocity of columns 1 to 28 (the block), µm a year.
    block: Vec<(i64, i64)>,
    /// Each step's deforming cells, ‰.
    deform: Vec<usize>,
    prev: HashSet<LinkId>,
    weak_at_turn: HashSet<LinkId>,
    yield_at_turn: HashSet<LinkId>,
    profiles: Vec<(i64, String)>,
    worst_deform: f64,
    sum_deform: f64,
    active: u32,
    widest: usize,
    wide_steps: usize,
    jaccs: Vec<f64>,
    nears: Vec<f64>,
    reused: usize,
    after_turn: usize,
    new_cells: HashSet<usize>,
    born: Option<(i64, usize)>,
    /// Each step: the column whose window of three holds the most rows
    /// with an opening east link, and those rows.
    ridge: Vec<(usize, usize)>,
    width_sum: f64,
    width_n: u32,
    width_max: usize,
    weld: Vec<(i64, usize, usize, i64)>,
    welded_at: Option<i64>,
    max_err: i128,
    ms_eval: f64,
    n_eval: u32,
    ms_rigid: f64,
    n_rigid: u32,
    /// The bench's reading of the step before, and what it gives back:
    /// deforming area (ten-thousandths) summed over the pulled steps and
    /// their count, each step's ridge window (as `ridge`), the weld, the
    /// largest ledger error, the block's plate velocity at 25 and 39 My,
    /// the flicker (‰) of the pulled steps; its EARTH lines.
    reading: Option<Reading>,
    b_deform: i64,
    b_active: i64,
    b_ridge: Vec<(usize, usize)>,
    b_welded: Option<i64>,
    b_err: i128,
    b_block: Vec<(i64, i64, i64)>,
    b_flicker: Vec<i64>,
    earth: String,
}

impl Probe {
    fn tissue(&self) -> &Tissue {
        match &self.run {
            Run::Tissue(t) => t,
            Run::Hybrid(h) => &h.tissue,
        }
    }
}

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
    let with_tissue = !args.iter().any(|a| a == "--no-tissue");
    let side = num("--side", 50) as usize;
    let until = num("--until", 50) * 1000;
    let rest = num("--rest", 0) * 1000;
    let pair = num("--pair", 5) * 1000;
    let every: Vec<i64> = arg("--every")
        .unwrap_or_else(|| "1,2,5".into())
        .split(',')
        .map(|v| v.parse::<i64>().expect("My") * 1000)
        .collect();
    let px = (400 / side).clamp(1, 8);
    let s = Settings::default();
    // Step 1's laws by default (the coupled slab, the ductile layer, the
    // small viscous part); `--laws first` for the first test's, and each
    // one alone by `--coupled`, `--ductile` (0 or 1), `--viscous` (mm a
    // year, 0 for the first test's part).
    let base = if arg("--laws").as_deref() == Some("first") {
        Setup::first_test()
    } else {
        Setup::default()
    };
    let mut setup = Setup {
        cols: side,
        rows: side,
        mu_intact: num("--mu", 268),
        heal_my: num("--heal", 100),
        coupled: num("--coupled", i64::from(base.coupled)) == 1,
        ductile: num("--ductile", i64::from(base.ductile)) == 1,
        viscous_mm: num("--viscous", base.viscous_mm),
        ..base
    };
    setup.continent = [side * 32 / 50, side, side * 15 / 50, side * 35 / 50];
    if let Some(list) = arg("--widths") {
        let rows: Vec<usize> = list.split(',').map(|v| v.parse().expect("rows")).collect();
        let free = args.iter().any(|a| a == "--free");
        widths(&out, &s, setup, &rows, every_or(&every), free);
        return;
    }
    let n = side * side;
    let mut probes: Vec<Probe> = Vec::new();
    let mut add = |name: String, every_kyr: i64, run: Run| {
        let dir = out.join(&name);
        std::fs::create_dir_all(&dir).expect("the out folder");
        probes.push(Probe {
            name,
            every_kyr,
            run,
            dir,
            table: String::new(),
            frames: Vec::new(),
            bands: Vec::new(),
            block: Vec::new(),
            deform: Vec::new(),
            prev: HashSet::new(),
            weak_at_turn: HashSet::new(),
            yield_at_turn: HashSet::new(),
            profiles: Vec::new(),
            worst_deform: 0.0,
            sum_deform: 0.0,
            active: 0,
            widest: 0,
            wide_steps: 0,
            jaccs: Vec::new(),
            nears: Vec::new(),
            reused: 0,
            after_turn: 0,
            new_cells: HashSet::new(),
            born: None,
            ridge: Vec::new(),
            width_sum: 0.0,
            width_n: 0,
            width_max: 0,
            weld: Vec::new(),
            welded_at: None,
            max_err: 0,
            ms_eval: 0.0,
            n_eval: 0,
            ms_rigid: 0.0,
            n_rigid: 0,
            reading: None,
            b_deform: 0,
            b_active: 0,
            b_ridge: Vec::new(),
            b_welded: None,
            b_err: 0,
            b_block: Vec::new(),
            b_flicker: Vec::new(),
            earth: String::new(),
        });
    };
    if with_tissue {
        add(
            "essai-1-tissu".into(),
            0,
            Run::Tissue(Box::new(Tissue::new(setup, &s))),
        );
    }
    for &e in &every {
        add(
            format!("essai-2-hybride-{:02}ma", e / 1000),
            e,
            Run::Hybrid(Box::new(Hybrid::new(Tissue::new(setup, &s), e))),
        );
    }
    println!(
        "# side {side} cells {n} mu {}‰ damaged {}‰ heal {} My; coupled {} ductile {} viscous {} mm a year; runs: {}",
        setup.mu_intact,
        setup.mu_damaged,
        setup.heal_my,
        setup.coupled,
        setup.ductile,
        setup.viscous_mm,
        probes
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let head = "# t_My dt_kyr newton cg ms yielding open slide close deform% fast% widest wide_runs narrow% plates clusters vmax_mm jacc near% area_err ocean_err cont_err | eval moving boundary inner rigid_newton rigid_cg";
    for p in &mut probes {
        let _ = writeln!(p.table, "{head}");
        if pictures {
            let f = frame(p.tissue(), px);
            p.frames.push((0, f));
        }
    }
    let end = until + rest;
    let mut t_kyr = 0;
    while t_kyr < end {
        let next = ((t_kyr / FRAME_KYR) + 1) * FRAME_KYR;
        let drive = Drive {
            pull: t_kyr < STOP_KYR,
            angle_deg: if t_kyr < TURN_KYR { 0 } else { 45 },
        };
        let cap = (next - t_kyr).min(1000);
        for p in &mut probes {
            let clock = Instant::now();
            let (log, extra) = match &mut p.run {
                Run::Tissue(t) => (t.step(&s, drive, cap), None),
                Run::Hybrid(h) => {
                    let st = h.step(&s, drive, cap);
                    (st.log.clone(), Some(st))
                }
            };
            let ms = clock.elapsed().as_secs_f64() * 1000.0;
            let evaluated = extra.as_ref().is_none_or(|e| e.evaluated);
            if evaluated {
                p.ms_eval += ms;
                p.n_eval += 1;
            } else {
                p.ms_rigid += ms;
                p.n_rigid += 1;
            }
            let tail = extra.as_ref().map_or_else(String::new, |e| {
                format!(
                    " | {} {} {} {} {} {}",
                    u8::from(e.evaluated),
                    e.moving,
                    e.boundary,
                    e.inner,
                    e.rigid_newton,
                    e.rigid_cg
                )
            });
            count(p, &log, drive, side, ms, &tail, pictures, px, until);
        }
        t_kyr = probes[0].tissue().t_kyr;
        assert!(probes.iter().all(|p| p.tissue().t_kyr == t_kyr), "in step");
        if t_kyr % 1000 == 0 {
            let line: Vec<String> = probes
                .iter()
                .map(|p| {
                    let b = p.block.last().copied().unwrap_or((0, 0));
                    format!(
                        "{} {:.1}/{:.1} {}‰",
                        p.name,
                        b.0 as f64 / 1000.0,
                        b.1 as f64 / 1000.0,
                        p.deform.last().copied().unwrap_or(0)
                    )
                })
                .collect();
            println!("{:6.1} My  {}", t_kyr as f64 / 1000.0, line.join("  "));
        }
    }
    let mut comparison = String::new();
    for p in &mut probes {
        finish(p, side, pictures, px);
    }
    // Each hybrid against the tissue.
    if with_tissue {
        let (first, rest) = probes.split_at(1);
        let t1 = &first[0];
        for h in rest {
            compare(&mut comparison, t1, h, side, until);
        }
        if pictures {
            if let Some(h) = rest.iter().find(|h| h.every_kyr == pair) {
                for &tk in &PAIRS {
                    let a = t1.frames.iter().find(|f| f.0 == tk);
                    let b = h.frames.iter().find(|f| f.0 == tk);
                    if let (Some(a), Some(b)) = (a, b) {
                        let (w, hgt) = frame_size(side, px);
                        let gap = 6 * px;
                        let (cw, ch) = (2 * w + gap, hgt + 6 * px);
                        let mut img = vec![[255, 255, 255]; cw * ch];
                        for y in 0..hgt {
                            for x in 0..w {
                                img[(y + 6 * px) * cw + x] = a.1[y * w + x];
                                img[(y + 6 * px) * cw + w + gap + x] = b.1[y * w + x];
                            }
                        }
                        fill(&mut img, cw, w + gap / 2 - 1, 0, 2, ch, [0, 0, 0]);
                        text(
                            &mut img,
                            cw,
                            30 * px,
                            px,
                            "ESSAI 1 TISSU",
                            [0, 0, 0],
                            px.max(2) / 2 + 1,
                        );
                        text(
                            &mut img,
                            cw,
                            w + gap + 30 * px,
                            px,
                            &format!("ESSAI 2 HYBRIDE = {} MA", pair / 1000),
                            [0, 0, 0],
                            px.max(2) / 2 + 1,
                        );
                        std::fs::write(
                            out.join(format!("cote-a-cote-{:03}ma.png", tk / 1000)),
                            png::png(cw, ch, &img),
                        )
                        .expect("a pair");
                    }
                }
            }
        }
    }
    for p in &probes {
        let _ = writeln!(
            comparison,
            "cost {}: {:.1} ms a step on average; evaluations {} at {:.1} ms, blocks' steps {} at {:.1} ms; {} cells",
            p.name,
            (p.ms_eval + p.ms_rigid) / f64::from((p.n_eval + p.n_rigid).max(1)),
            p.n_eval,
            p.ms_eval / f64::from(p.n_eval.max(1)),
            p.n_rigid,
            p.ms_rigid / f64::from(p.n_rigid.max(1)),
            n
        );
    }
    print!("{comparison}");
    std::fs::write(out.join("comparaison.txt"), comparison).expect("the comparison");
}

/// How far the trench tears from its plate: in each row, the columns
/// from the trench on that move faster than the row's column 5 by more
/// than a mm a year (the first test at μ = 0.1: columns 0 to 3).
fn tear(t: &Tissue, side: usize) -> String {
    let (mut rows, mut widest, mut cols) = (0, 0, [0_usize; 6]);
    for r in 0..side {
        let v5 = t.velocity(r * side + 5);
        let w = (0..5)
            .take_while(|&c| {
                let v = t.velocity(r * side + c);
                (v.0 - v5.0).abs().max((v.1 - v5.1).abs()) > 1000
            })
            .count();
        if w > 0 {
            rows += 1;
        }
        widest = widest.max(w);
        cols[w] += 1;
    }
    format!(
        " | trench torn from its plate in {rows} rows of {side}, at most {widest} columns (rows by torn columns 0..5: {cols:?})"
    )
}

/// The hybrid's interval for the width study: the first asked.
fn every_or(every: &[i64]) -> i64 {
    every.first().copied().unwrap_or(5_000)
}

/// The slab's width (Schellart et al. 2010: the sinking plate goes as
/// W^(2/3)): the scene with as many columns and each count of `rows`
/// (the slab as wide as the rows, its edges at their seam; the continent
/// the same share of them), run by the hybrid until the turn. With
/// `free`, Schellart's setting: no continent, the east edge free (the
/// plate's trailing edge a ridge that opens as it leaves). Each My:
/// the block's speed (the plate of the cell in column 1, row 0), its
/// trench's hinges. Then the block's mean speed from 10 to 25 My for
/// each width, and their ratios, to `largeurs.txt`.
fn widths(
    out: &std::path::Path,
    s: &Settings,
    base: Setup,
    rows: &[usize],
    every: i64,
    free: bool,
) {
    std::fs::create_dir_all(out).expect("the out folder");
    let mut text = String::new();
    let mut means = Vec::new();
    for &r in rows {
        let setup = Setup {
            rows: r,
            continent: if free {
                [0, 0, 0, 0]
            } else {
                [base.cols * 32 / 50, base.cols, r * 15 / 50, r * 35 / 50]
            },
            held_east: !free,
            ..base
        };
        let mut h = Hybrid::new(Tissue::new(setup, s), every);
        let _ = writeln!(
            text,
            "# {} columns, {r} rows: slab {} km wide; t_My block_mm vt_mm vt_abs_mm share‰ plates deform‰",
            base.cols,
            r as i64 * planet::tissue::CELL_KM
        );
        let (mut sum, mut k) = (0_i64, 0_i64);
        let clock = Instant::now();
        while h.t_kyr() < TURN_KYR {
            h.step(
                s,
                Drive {
                    pull: true,
                    angle_deg: 0,
                },
                1000,
            );
            let t = &h.tissue;
            let reading = bench::read(t, &bench::slab_cells(t, true), None);
            let block = reading
                .plate_of(t.plates()[1])
                .map_or(t.velocity(1).0, |p| p.vx);
            let (vt, abs, share) = reading.hinge.unwrap_or((0, 0, 0));
            let _ = writeln!(
                text,
                "{:5.1} {:7.2} {:7.2} {:7.2} {:5} {:3} {:4}",
                t.t_kyr as f64 / 1000.0,
                -block as f64 / 1000.0,
                vt as f64 / 1000.0,
                abs as f64 / 1000.0,
                share,
                reading.plates.len(),
                reading.deform / 10
            );
            if t.t_kyr > 10_000 {
                sum -= block;
                k += 1;
            }
        }
        let mean = sum / k.max(1);
        means.push((r, mean));
        let _ = writeln!(
            text,
            "# {r} rows: the block's mean speed from 10 to 25 My {:.2} mm a year ({:.1} s)",
            mean as f64 / 1000.0,
            clock.elapsed().as_secs_f64()
        );
        println!("{r} rows: block {:.2} mm a year", mean as f64 / 1000.0);
    }
    for w in means.windows(2) {
        let ratio = w[1].1 as f64 / w[0].1.max(1) as f64;
        let wr = w[1].0 as f64 / w[0].0 as f64;
        let line = format!(
            "ratio {} rows / {} rows: block {:.3}; Schellart et al. 2010, W^(2/3): {:.3} (within 20 %: {:.3} to {:.3})",
            w[1].0,
            w[0].0,
            ratio,
            wr.powf(2.0 / 3.0),
            wr.powf(2.0 / 3.0) * 0.8,
            wr.powf(2.0 / 3.0) * 1.2
        );
        println!("{line}");
        let _ = writeln!(text, "{line}");
    }
    let name = if free {
        "largeurs-libre.txt"
    } else {
        "largeurs.txt"
    };
    std::fs::write(out.join(name), text).expect("the widths");
}

/// A step's counts for a run.
fn count(
    p: &mut Probe,
    log: &Log,
    drive: Drive,
    side: usize,
    ms: f64,
    tail: &str,
    pictures: bool,
    px: usize,
    until: i64,
) {
    let n = side * side;
    let t = match &p.run {
        Run::Tissue(t) => t.as_ref(),
        Run::Hybrid(h) => &h.tissue,
    };
    let now = yielding(t);
    let (mut open, mut slide, mut close) = (0, 0, 0);
    for &(east, i) in &now {
        match if east { t.mode_x[i] } else { t.mode_y[i] } {
            Mode::Opens => open += 1,
            Mode::Slides => slide += 1,
            Mode::Closes => close += 1,
            Mode::Holds => {}
        }
    }
    let band: HashSet<LinkId> = now
        .iter()
        .copied()
        .filter(|&(east, i)| !(east && i % side == 0))
        .collect();
    // Per row: the east links yielding away from the trench's own link,
    // and the rows with one opening in each window of three columns from
    // the third on.
    let mut window = vec![0_usize; side];
    for r in 0..side {
        let w = (1..side - 1)
            .filter(|&c| t.mode_x[r * side + c] != Mode::Holds)
            .count();
        let opens = |c: usize| c < side - 1 && t.mode_x[r * side + c] == Mode::Opens;
        for c in 3..side - 1 {
            if opens(c - 1) || opens(c) || opens(c + 1) {
                window[c] += 1;
            }
        }
        if drive.pull && w > 0 {
            p.width_sum += w as f64;
            p.width_n += 1;
            p.width_max = p.width_max.max(w);
        }
    }
    let best = (0..side).max_by_key(|&c| (window[c], c)).unwrap_or(0);
    p.ridge.push((best, window[best]));
    let inter = now.intersection(&p.prev).count();
    let union = now.union(&p.prev).count();
    let jacc = if union == 0 {
        1.0
    } else {
        inter as f64 / union as f64
    };
    let near = if now.is_empty() {
        1.0
    } else {
        now.iter().filter(|l| close_to(l, &p.prev, side)).count() as f64 / now.len() as f64
    };
    let deform = log.deforming as f64 * 100.0 / n as f64;
    if drive.pull {
        p.active += 1;
        p.sum_deform += deform;
        p.worst_deform = p.worst_deform.max(deform);
        p.widest = p.widest.max(log.widest);
        if log.wide_runs > 0 {
            p.wide_steps += 1;
        }
        if !p.prev.is_empty() && log.t_kyr != TURN_KYR + log.dt_kyr {
            p.jaccs.push(jacc);
            p.nears.push(near);
        }
    }
    if t.t_kyr > TURN_KYR && drive.pull {
        for l in &now {
            p.after_turn += 1;
            if close_to(l, &p.weak_at_turn, side) || close_to(l, &p.yield_at_turn, side) {
                p.reused += 1;
            } else {
                p.new_cells.insert(l.1);
            }
        }
    }
    if t.t_kyr == TURN_KYR || t.t_kyr == STOP_KYR - log.dt_kyr {
        p.profiles
            .push((t.t_kyr, format!("{}{}", profile(t, side), tear(t, side))));
    }
    if t.t_kyr == TURN_KYR {
        p.weak_at_turn = weak_links(t);
        p.yield_at_turn.clone_from(&now);
    }
    // Plates of at least 25 cells on the map (holding links, not weak).
    let map_plates = {
        let mut size = vec![0_usize; n];
        for q in t.plates() {
            size[q] += 1;
        }
        size.iter().filter(|&&c| c >= 25).count()
    };
    if t.t_kyr >= STOP_KYR {
        let weak = weak_links(t).len();
        let dmax = (0..n).map(|i| t.damage(i)).max().unwrap_or(0);
        p.weld.push((t.t_kyr, map_plates, weak, dmax));
        if p.welded_at.is_none() && map_plates <= 1 {
            p.welded_at = Some(t.t_kyr);
        }
    }
    p.max_err = p
        .max_err
        .max(log.area_err.abs())
        .max(log.ocean_err.abs())
        .max(log.cont_err.abs());
    let (mut bx, mut by) = (0_i64, 0_i64);
    for r in 0..side {
        for c in 1..=(side * 28 / 50) {
            let v = t.velocity(r * side + c);
            bx += v.0;
            by += v.1;
        }
    }
    let k = (side * (side * 28 / 50)) as i64;
    p.block.push((bx / k, by / k));
    p.deform.push(log.deforming * 1000 / n);
    p.bands.push(band);
    let narrow = if log.yielding == 0 {
        100.0
    } else {
        log.narrow_links as f64 * 100.0 / log.yielding as f64
    };
    let line = format!(
        "{:6.2} {:5} {:3} {:5} {:7.1} {:5} {:4} {:4} {:4} {:6.2} {:6.2} {:3} {:3} {:6.1} {:3} {:4} {:6.1} {:5.2} {:6.1} {} {} {}{tail}",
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
        map_plates,
        log.clusters,
        log.vmax as f64 / 1000.0,
        jacc,
        near * 100.0,
        log.area_err,
        log.ocean_err,
        log.cont_err
    );
    let _ = writeln!(p.table, "{line}");
    p.prev = now;
    // The bench's reading of the same state, and its checks.
    let r = bench::read(t, &bench::slab_cells(t, drive.pull), p.reading.as_ref());
    let mut b_window = vec![0_usize; side];
    for row in 0..side {
        let opens = |c: usize| {
            c < side - 1
                && r.links
                    .binary_search_by_key(&(row * side + c, 0), |&((east, i), _)| {
                        (i, usize::from(!east))
                    })
                    .is_ok_and(|k| r.links[k].1 == Nature::Ridge)
        };
        for c in 3..side - 1 {
            if opens(c - 1) || opens(c) || opens(c + 1) {
                b_window[c] += 1;
            }
        }
    }
    let best = (0..side).max_by_key(|&c| (b_window[c], c)).unwrap_or(0);
    p.b_ridge.push((best, b_window[best]));
    if drive.pull {
        p.b_deform += r.deform;
        p.b_active += 1;
        // As the probe's: none against an empty step, none at the turn.
        let was = p.reading.as_ref().is_some_and(|b| !b.links.is_empty());
        if let Some(f) = r.flicker {
            if was && log.t_kyr != TURN_KYR + log.dt_kyr {
                p.b_flicker.push(f);
            }
        }
    }
    if t.t_kyr >= STOP_KYR && p.b_welded.is_none() && r.plates.len() <= 1 {
        p.b_welded = Some(t.t_kyr);
    }
    p.b_err = p
        .b_err
        .max(r.area_err.abs())
        .max(r.ocean_err.abs())
        .max(r.cont_err.abs());
    if t.t_kyr == TURN_KYR || t.t_kyr == STOP_KYR - log.dt_kyr {
        let root = t.plates()[1];
        if let Some(q) = r.plate_of(root) {
            p.b_block.push((t.t_kyr, q.vx, q.vy));
        }
    }
    if t.t_kyr % FRAME_KYR == 0 {
        let _ = writeln!(p.earth, "{}", r.line());
    }
    p.reading = Some(r);
    if pictures && t.t_kyr % FRAME_KYR == 0 && (t.t_kyr <= until || t.t_kyr % 10_000 == 0) {
        let img = frame(t, px);
        let (w, h) = frame_size(side, px);
        std::fs::write(
            p.dir.join(format!("tissu-{:03}ma.png", t.t_kyr / 1000)),
            png::png(w, h, &img),
        )
        .expect("a frame");
        p.frames.push((t.t_kyr, img));
    }
}

/// A run's checks, as the first test's, and its files.
fn finish(p: &mut Probe, side: usize, pictures: bool, px: usize) {
    let n = side * side;
    if pictures {
        let (w, h) = frame_size(side, px);
        std::fs::write(
            p.dir.join("tissu-000ma.png"),
            png::png(w, h, &p.frames[0].1),
        )
        .expect("a frame");
        let (sw, sh, sheet) = contact(&p.frames, side, px);
        std::fs::write(p.dir.join("planche.png"), png::png(sw, sh, &sheet)).expect("the sheet");
    }
    let mut rep = String::new();
    for (tk, prof) in &p.profiles {
        let _ = writeln!(
            rep,
            "speed at {} My, mm a year by column (mean of the rows, east-west / north-south): {prof}",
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
    let steps = p.n_eval + p.n_rigid;
    let wide = |rows: usize| rows * 1000 >= BORN_ROWS * side;
    p.born = (0..p.ridge.len().saturating_sub(1))
        .find(|&k| {
            let ((c0, r0), (c1, r1)) = (p.ridge[k], p.ridge[k + 1]);
            wide(r0) && wide(r1) && c0.abs_diff(c1) <= 1
        })
        .map(|k| ((k as i64 + 1) * 1000, p.ridge[k].0));
    for tk in [2_000, 10_000, 25_000, 35_000, 40_000] {
        if let Some(&(c, rows)) = p.ridge.get((tk / 1000 - 1) as usize) {
            let _ = writeln!(
                rep,
                "ridge at {} My: column {c} (links {c}|{} and the next on each side), {rows} rows of {side} with one opening",
                tk / 1000,
                c + 1
            );
        }
    }
    let _ = writeln!(
        rep,
        "steps {steps}, {:.1} ms a step on average ({side}×{side} = {n} cells): {} evaluations at {:.1} ms, {} blocks' steps at {:.1} ms",
        (p.ms_eval + p.ms_rigid) / f64::from(steps.max(1)),
        p.n_eval,
        p.ms_eval / f64::from(p.n_eval.max(1)),
        p.n_rigid,
        p.ms_rigid / f64::from(p.n_rigid.max(1))
    );
    let _ = writeln!(
        rep,
        "blocks: deforming cells {:.1}% on average, {:.1}% at worst, while pulled ({} steps)",
        p.sum_deform / f64::from(p.active.max(1)),
        p.worst_deform,
        p.active
    );
    let _ = writeln!(
        rep,
        "bands: widest run of side-by-side yielding links {}; steps with a run wider than 3: {}; east links yielding per row away from the trench {:.2} on average, {} at most",
        p.widest,
        p.wide_steps,
        p.width_sum / f64::from(p.width_n.max(1)),
        p.width_max
    );
    match p.born {
        Some((tk, c)) => {
            let _ = writeln!(
                rep,
                "ridge born: at {:.0} My, column {c} (at least 80 % of the rows with an east link opening within one cell, away from the trench, two steps running)",
                tk as f64 / 1000.0
            );
        }
        None => {
            let _ = writeln!(rep, "ridge born: never");
        }
    }
    let _ = writeln!(
        rep,
        "flicker: yielding links kept from one step to the next (Jaccard) mean {:.2}, worst {:.2}; within one cell mean {:.0}%, worst {:.0}%",
        mean(&p.jaccs),
        min(&p.jaccs),
        mean(&p.nears) * 100.0,
        min(&p.nears) * 100.0
    );
    let _ = writeln!(
        rep,
        "memory: after the turn, {} of {} yielding link-steps ({:.0}%) on the weak or yielding links of 25 My (within one cell); cells of new bands {}",
        p.reused,
        p.after_turn,
        if p.after_turn == 0 {
            0.0
        } else {
            p.reused as f64 * 100.0 / p.after_turn as f64
        },
        p.new_cells.len()
    );
    for (k, (tk, plates, weak, dmax)) in p.weld.iter().enumerate() {
        if k == 0 || tk % 10_000 == 0 || k + 1 == p.weld.len() {
            let _ = writeln!(
                rep,
                "welding: at {} My, {plates} plates, {weak} weak links, the most damaged cell {:.2}",
                tk / 1000,
                *dmax as f64 / DAMAGE_FULL as f64
            );
        }
    }
    if let Some(tk) = p.welded_at {
        let _ = writeln!(rep, "welded: one plate on the map from {} My", tk / 1000);
    }
    let _ = writeln!(rep, "conservation: largest ledger error {}", p.max_err);
    // What the bench gives back, beside the probe's own counts.
    let b_born = (0..p.b_ridge.len().saturating_sub(1))
        .find(|&k| {
            let ((c0, r0), (c1, r1)) = (p.b_ridge[k], p.b_ridge[k + 1]);
            wide(r0) && wide(r1) && c0.abs_diff(c1) <= 1
        })
        .map(|k| ((k as i64 + 1) * 1000, p.b_ridge[k].0));
    let b_deform = p.b_deform as f64 / 100.0 / p.b_active.max(1) as f64;
    let probe_deform = p.sum_deform / f64::from(p.active.max(1));
    let b_flicker = if p.b_flicker.is_empty() {
        0.0
    } else {
        p.b_flicker.iter().sum::<i64>() as f64 / 1000.0 / p.b_flicker.len() as f64
    };
    let same = |a: bool| if a { "same" } else { "DIFFERENT" };
    let _ = writeln!(
        rep,
        "bench: deforming cells {b_deform:.1}% on average while pulled ({})",
        same(format!("{b_deform:.1}") == format!("{probe_deform:.1}"))
    );
    let _ = writeln!(
        rep,
        "bench: ridge born {:?} (kyr, column) ({})",
        b_born,
        same(b_born == p.born)
    );
    let _ = writeln!(
        rep,
        "bench: welded {:?} kyr ({})",
        p.b_welded,
        same(p.b_welded == p.welded_at)
    );
    let _ = writeln!(
        rep,
        "bench: largest ledger error {} ({})",
        p.b_err,
        same(p.b_err == p.max_err)
    );
    for &(tk, vx, vy) in &p.b_block {
        let _ = writeln!(
            rep,
            "bench: the block's plate (cell of column 1, row 0) at {} My, {:.1}/{:.1} mm a year",
            tk / 1000,
            vx as f64 / 1000.0,
            vy as f64 / 1000.0
        );
    }
    let _ = writeln!(
        rep,
        "bench: flicker (Jaccard) mean {b_flicker:.2} ({})",
        same(format!("{b_flicker:.2}") == format!("{:.2}", mean(&p.jaccs)))
    );
    if let Some(r) = &p.reading {
        let _ = writeln!(p.earth, "\n{}", r.against_earth());
    }
    std::fs::write(p.dir.join("terre.txt"), &p.earth).expect("the Earth lines");
    println!("== {}\n{rep}", p.name);
    std::fs::write(p.dir.join("releves.txt"), &p.table).expect("the table");
    std::fs::write(p.dir.join("bilan.txt"), rep).expect("the summary");
}

/// A hybrid against the tissue, step by step.
fn compare(out: &mut String, a: &Probe, b: &Probe, side: usize, until: i64) {
    let _ = writeln!(out, "== {} against {}", b.name, a.name);
    let (mut worst_ab, mut worst_ba) = (1.0_f64, 1.0_f64);
    let (mut sum_ab, mut sum_ba, mut steps) = (0.0, 0.0, 0);
    let mut worst_at = 0;
    let mut vdiff_worst = 0_i64;
    let mut vdiff_at = 0;
    let mut ddiff_worst = 0_i64;
    let mut lines = String::new();
    for k in 0..a.bands.len().min(b.bands.len()) {
        let tk = (k as i64 + 1) * 1000;
        if tk > until {
            break;
        }
        let share = |x: &HashSet<LinkId>, y: &HashSet<LinkId>| -> f64 {
            if x.is_empty() {
                1.0
            } else {
                x.iter().filter(|l| close_to(l, y, side)).count() as f64 / x.len() as f64
            }
        };
        let ab = share(&a.bands[k], &b.bands[k]);
        let ba = share(&b.bands[k], &a.bands[k]);
        if k > 0 {
            sum_ab += ab;
            sum_ba += ba;
            steps += 1;
            if ab.min(ba) < worst_ab.min(worst_ba) {
                worst_at = tk;
            }
            worst_ab = worst_ab.min(ab);
            worst_ba = worst_ba.min(ba);
        }
        let (va, vb) = (a.block[k], b.block[k]);
        let dv = (va.0 - vb.0).abs().max((va.1 - vb.1).abs());
        if dv > vdiff_worst {
            vdiff_worst = dv;
            vdiff_at = tk;
        }
        ddiff_worst = ddiff_worst.max((a.deform[k] as i64 - b.deform[k] as i64).abs());
        let _ = writeln!(
            lines,
            "  {:3} My  band in common within one cell {:5.1}% / {:5.1}%  links {:4} / {:4}  block {:6.2}/{:6.2} vs {:6.2}/{:6.2} mm a year  deforming {:5.1}% vs {:5.1}%",
            tk / 1000,
            ab * 100.0,
            ba * 100.0,
            a.bands[k].len(),
            b.bands[k].len(),
            va.0 as f64 / 1000.0,
            va.1 as f64 / 1000.0,
            vb.0 as f64 / 1000.0,
            vb.1 as f64 / 1000.0,
            a.deform[k] as f64 / 10.0,
            b.deform[k] as f64 / 10.0
        );
    }
    let _ = writeln!(
        out,
        "band: the tissue's yielding links with one of the hybrid's within one cell, {:.1}% on average, {:.1}% at worst; the hybrid's with one of the tissue's, {:.1}% on average, {:.1}% at worst (worst at {} My; the first step left out)",
        sum_ab * 100.0 / f64::from(steps.max(1)),
        worst_ab * 100.0,
        sum_ba * 100.0 / f64::from(steps.max(1)),
        worst_ba * 100.0,
        worst_at / 1000
    );
    let _ = writeln!(
        out,
        "ridge born: tissue {:?}, hybrid {:?} (time kyr, column)",
        a.born, b.born
    );
    let _ = writeln!(
        out,
        "block (columns 1–28): largest difference {:.2} mm a year at {} My; deforming cells: largest difference {:.1}%",
        vdiff_worst as f64 / 1000.0,
        vdiff_at / 1000,
        ddiff_worst as f64 / 10.0
    );
    let _ = writeln!(
        out,
        "welded: tissue {:?}, hybrid {:?} (kyr)",
        a.welded_at, b.welded_at
    );
    out.push_str(&lines);
}
