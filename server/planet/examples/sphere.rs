//! The tissue on the planet's grid (hybrid plan, step 2, 2 December
//! 2026): the scenes of imposed forces that check it, each alone.
//!
//!     cargo run --release -p planet --example sphere -- --out DIR
//!         [--scene imprint,rigid,cap,square,transport] [--no-png]
//!
//! - `imprint`: two halves of a disc of about 2,500 cells pulled apart at
//!   0, 22.5 and 45° from the grid's lines, on a flat sheet and on the
//!   planet across a cube edge: the band's angle to the pull and its width.
//! - `rigid`: the whole planet driven to turn at 50 mm a year: the links'
//!   loads, cube corners included.
//! - `cap`: a cap of 30° driven against the rest: where links yield, and
//!   how rigidly its inside turns.
//! - `square`: step 1's square scene, run by the square (A), by the grid's
//!   flat sheet with its rows wrapping and no turns (B: the port), by the
//!   grid's flat sheet with free north and south sides (C) and by a piece
//!   of the planet of the same 50 × 50 cells (D): ridge's birth and the
//!   block's speed.
//! - `transport`: the whole planet turning at 30 mm a year for 200 My,
//!   carrying a continent and stripes of floor age, each cell's drive the
//!   drag of its class at the time (`--drive-at-start`: the start's, as
//!   in step 2d).
//!
//! Each scene writes `bilan-<scene>.txt` and its pictures in `DIR`.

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
    reason = "a probe's drawing and counting: arithmetic over bounded pixels and cells"
)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use planet::tissue::globe::blocks::Hybrid;
use planet::tissue::globe::net::{GS, Net, Outer, W};
use planet::tissue::globe::par;
use planet::tissue::globe::{Globe, Scene, Trench};
use planet::tissue::{CELL_KM, DAMAGE_FULL, Drive, Mode, Setup, Tissue};
use planet::{Settings, Sphere};

#[path = "common/globe_draw.rs"]
mod globe_draw;
#[path = "common/png.rs"]
mod png;
#[path = "common/tissue_draw.rs"]
mod tissue_draw;

const RADIUS_KM: f64 = 6371.0;
const FACE: usize = 100;
/// Step 2b's solver instead of the stress–velocity Newton method (`--old-solver`).
static OLD_SOLVER: AtomicBool = AtomicBool::new(false);
/// The transport's drive recomputed at each step from the cells' classes
/// then (the rule since 2 December); `--drive-at-start` fixes it at the
/// start's, as step 2d did, for bit comparisons with step 2d's readouts.
static FOLLOW: AtomicBool = AtomicBool::new(true);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|k| args.get(k + 1).cloned())
    };
    let out = PathBuf::from(arg("--out").unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out).expect("the out folder");
    let pictures = !args.iter().any(|a| a == "--no-png");
    OLD_SOLVER.store(args.iter().any(|a| a == "--old-solver"), Ordering::Relaxed);
    if args.iter().any(|a| a == "--spawn-cost") {
        spawn_cost();
        return;
    }
    FOLLOW.store(
        !args.iter().any(|a| a == "--drive-at-start"),
        Ordering::Relaxed,
    );
    let scenes = arg("--scene").unwrap_or_else(|| "imprint,rigid,cap,square,transport".into());
    let s = Settings::default();
    // The imprint's pull, of the intact cut's strength.
    let load: f64 = arg("--load").map_or(0.0, |v| v.parse().expect("a number"));
    // Eight links a cell (the diagonals) where a scene allows it.
    let diag = args.iter().any(|a| a == "--diag");
    // The square's side, cells (its scene scaled to it).
    let side: usize = arg("--side").map_or(50, |v| v.parse().expect("a number"));
    // The imprint's disc radius, cells, and its pulls' angles, degrees.
    let radius: usize = arg("--radius").map_or(28, |v| v.parse().expect("a number"));
    let angles: Vec<(i32, String)> = arg("--angles")
        .unwrap_or_else(|| "0,22.5,45".into())
        .split(',')
        .map(|a| {
            (
                (a.parse::<f64>().expect("a number") * 10.0).round() as i32,
                a.to_string(),
            )
        })
        .collect();
    let angles: Vec<(i32, &str)> = angles.iter().map(|(t, a)| (*t, a.as_str())).collect();
    let tag = if diag { "-8liens" } else { "" };
    let mut whole: Option<Net> = None;
    let mut planet = || -> Net {
        whole
            .get_or_insert_with(|| {
                let clock = Instant::now();
                let net = Net::sphere(&Sphere::new());
                println!(
                    "# grid: {} cells, {} links, {:.1} s",
                    net.len(),
                    net.links.len(),
                    clock.elapsed().as_secs_f64()
                );
                net
            })
            .clone()
    };
    for scene in scenes.split(',') {
        let clock = Instant::now();
        let report = match scene {
            "imprint" => imprint(&out, &s, &planet(), pictures, load, diag, radius, &angles),
            "rigid" => rigid(&s, planet()),
            "cap" => cap(&out, &s, planet(), pictures, Rim::Hot),
            "cap-damaged" => cap(&out, &s, planet(), pictures, Rim::Damaged),
            "cap-intact" => cap(&out, &s, planet(), pictures, Rim::Intact),
            "cap-look" => {
                let r = cap(&out, &s, planet(), false, Rim::Hot);
                r.lines().next().unwrap_or("").to_string() + "\n"
            }
            "cap-cut" => {
                // The rim's band taken out: the cap and the rest apart.
                let whole = planet();
                let c = unit([2.0, 1.0, 3.0]);
                let (rim, cell) = (30.0_f64.to_radians(), CELL_KM as f64 / RADIUS_KM);
                let kept: Vec<usize> = (0..whole.len())
                    .filter(|&i| {
                        ((dot(f3(whole.x[i]), c).clamp(-1.0, 1.0).acos() - rim) / cell).abs() > 1.0
                    })
                    .collect();
                cap(
                    &out,
                    &s,
                    whole.piece(&kept, |_, _| Outer::Wall),
                    false,
                    Rim::Intact,
                )
            }
            "square" => square(&out, &s, &planet(), pictures, side),
            "square-look" => square_look(&s, &planet()),
            "transport" => transport(&out, &s, planet(), pictures),
            "bench" => {
                let my: i64 = arg("--my").map_or(200, |v| v.parse().expect("a number"));
                let seed: u64 = arg("--seed").map_or(1021, |v| v.parse().expect("a number"));
                bench(&out, &s, planet(), pictures, seed, my)
            }
            other => panic!("no scene {other}"),
        };
        let wall = clock.elapsed().as_secs_f64();
        let report = format!("{report}wall time: {wall:.1} s\n");
        println!("## {scene}\n{report}");
        let file = if scene == "imprint" {
            if load > 0.0 {
                format!("bilan-imprint-{load}.txt")
            } else if radius != 28 || angles.len() != 3 {
                let a: Vec<&str> = angles.iter().map(|a| a.1).collect();
                format!("bilan-imprint-r{radius}-{}.txt", a.join("-"))
            } else {
                "bilan-imprint.txt".into()
            }
        } else if scene == "transport" && !FOLLOW.load(Ordering::Relaxed) {
            "bilan-transport-drive-at-start.txt".into()
        } else if scene == "bench" {
            format!(
                "bilan-bench-{}.txt",
                arg("--seed").unwrap_or_else(|| "1021".into())
            )
        } else if scene == "square" && side != 50 {
            format!("bilan-square-{side}.txt")
        } else {
            format!("bilan-{scene}{tag}.txt")
        };
        std::fs::write(out.join(file), report).expect("a report");
    }
}

/// The process's processor time so far, user and system, s (Linux:
/// `/proc/self/stat`, in clock ticks of 10 ms); 0 elsewhere.
fn cpu_s() -> f64 {
    std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|t| {
            let rest = t.rsplit_once(')')?.1;
            let f: Vec<&str> = rest.split_whitespace().collect();
            let ticks = f.get(11)?.parse::<f64>().ok()? + f.get(12)?.parse::<f64>().ok()?;
            Some(ticks / 100.0)
        })
        .unwrap_or(0.0)
}

/// A fingerprint of the whole state (FNV-1a over every cell's velocity,
/// crust, age and damage and every link's mode and deformation): two runs
/// with the same are the same to the bit.
fn fingerprint(g: &Globe) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |x: i64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for i in 0..g.net.len() {
        let v = g.velocity(i);
        for x in [
            v[0], v[1], g.area[i], g.ocean[i], g.cont[i], g.agem[i], g.dmg[i],
        ] {
            eat(x);
        }
    }
    for l in 0..g.net.links.len() {
        eat(g.mode[l] as i64);
        eat(g.jump[l][0]);
        eat(g.jump[l][1]);
    }
    eat(g.t_kyr);
    h
}

// --- Small vector arithmetic in floats (the probe's readings only).

type F3 = [f64; 3];

fn f3(w: W) -> F3 {
    w.map(|v| v as f64 / GS as f64)
}
fn dot(a: F3, b: F3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: F3, b: F3) -> F3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn scale(a: F3, k: f64) -> F3 {
    a.map(|v| v * k)
}
fn add(a: F3, b: F3) -> F3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: F3, b: F3) -> F3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm(a: F3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: F3) -> F3 {
    scale(a, 1.0 / norm(a).max(1e-300))
}
fn to_w(a: F3) -> W {
    a.map(|v| (v * GS as f64).round() as i64)
}
/// Rotates `x` about unit `p` by `a` radians.
fn turn(x: F3, p: F3, a: f64) -> F3 {
    let (c, s) = (a.cos(), a.sin());
    add(
        add(scale(x, c), scale(cross(p, x), s)),
        scale(p, dot(p, x) * (1.0 - c)),
    )
}
/// Solves a 3 × 3 system.
fn solve3(m: [[f64; 3]; 3], b: F3) -> F3 {
    let det = |m: [[f64; 3]; 3]| dot(m[0], cross(m[1], m[2]));
    let d = det(m);
    let mut out = [0.0; 3];
    for k in 0..3 {
        let mut mk = m;
        for r in 0..3 {
            mk[r][k] = b[r];
        }
        out[k] = det(mk) / d;
    }
    out
}
/// The rotation (µm a year at one radius) that best fits the velocities
/// (µm a year, 3D) of cells at `x`.
fn fit_rotation(pts: &[(F3, F3)]) -> F3 {
    let mut m = [[0.0; 3]; 3];
    let mut b = [0.0; 3];
    for &(x, v) in pts {
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += if r == c { 1.0 } else { 0.0 } - x[r] * x[c];
            }
        }
        b = add(b, cross(x, v));
    }
    solve3(m, b)
}

fn v3(g: &Globe, i: usize) -> F3 {
    g.velocity3(i).map(|v| v as f64)
}

fn x3(g: &Globe, i: usize) -> F3 {
    f3(g.net.x[i])
}

fn calm() -> Drive {
    Drive {
        pull: false,
        angle_deg: 0,
    }
}

fn save(path: &Path, frames: &[(usize, Vec<png::Rgb>)]) {
    let (w, h, img) = globe_draw::stack(frames);
    std::fs::write(path, png::png(w, h, &img)).expect("a picture");
}

/// Forces that balance the mantle's drag at velocities `target` (µm a
/// year, 3D, per cell).
fn drag_forces(g: &Globe, s: &Settings, target: &dyn Fn(usize) -> F3) -> Vec<[i64; 2]> {
    (0..g.net.len())
        .map(|i| {
            let t = target(i);
            let v = g.net.lower(i, t.map(|q| q.round() as i64));
            g.drag_force(s, i, v)
        })
        .collect()
}

/// Times of a run's steps, ms: (evaluations, sum), (block steps, sum).
#[derive(Default)]
struct Cost {
    eval: (usize, f64),
    rigid: (usize, f64),
}

impl Cost {
    fn add(&mut self, evaluated: bool, ms: f64) {
        let c = if evaluated {
            &mut self.eval
        } else {
            &mut self.rigid
        };
        c.0 += 1;
        c.1 += ms;
    }
    fn line(&self) -> String {
        let per = |c: (usize, f64)| if c.0 == 0 { 0.0 } else { c.1 / c.0 as f64 };
        let all = (self.eval.0 + self.rigid.0, self.eval.1 + self.rigid.1);
        format!(
            "cost: {} steps, {:.0} ms a step ({} evaluations at {:.0} ms, {} block steps at {:.0} ms)",
            all.0,
            per(all),
            self.eval.0,
            per(self.eval),
            self.rigid.0,
            per(self.rigid)
        )
    }
}

// --- The grid's imprint.

/// A band of yielding links in a plane: its angle to the line `along`
/// (degrees), its width (cells touched per cell of length), its length
/// (cells) and the links farther than 3 cells from its line.
struct Band {
    links: usize,
    thick: f64,
    thick_max: f64,
    angle: f64,
    width: f64,
    length: f64,
    stray: usize,
    /// The links farther than 3 cells from its line, by index in `pts`.
    strays: Vec<usize>,
}

/// The band of the links `l` at `pts` (cells, in the plane of `along`
/// and `across`), touching `cells` cells.
fn band(pts: &[[f64; 2]], cells: &[[f64; 2]]) -> Band {
    let n = pts.len() as f64;
    if pts.is_empty() {
        return Band {
            links: 0,
            thick: f64::NAN,
            thick_max: f64::NAN,
            angle: f64::NAN,
            width: f64::NAN,
            length: 0.0,
            stray: 0,
            strays: Vec::new(),
        };
    }
    let m = pts
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for p in pts {
        let (x, y) = (p[0] - m[0], p[1] - m[1]);
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
    }
    let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let (c, s) = (th.cos(), th.sin());
    let along: Vec<f64> = pts
        .iter()
        .map(|p| (p[0] - m[0]) * c + (p[1] - m[1]) * s)
        .collect();
    let off: Vec<f64> = pts
        .iter()
        .map(|p| -(p[0] - m[0]) * s + (p[1] - m[1]) * c)
        .collect();
    let lo = along.iter().copied().fold(f64::MAX, f64::min);
    let hi = along.iter().copied().fold(f64::MIN, f64::max);
    let length = hi - lo + 1.0;
    // Thickness: in slices one cell long along the band, the spread of
    // its touched cells' centres across it, plus one cell.
    let mut slices: Vec<(f64, f64)> =
        vec![(f64::MAX, f64::MIN); (length.ceil() as usize).max(1) + 2];
    for p in cells {
        let a = (p[0] - m[0]) * c + (p[1] - m[1]) * s;
        let o = -(p[0] - m[0]) * s + (p[1] - m[1]) * c;
        let k = ((a - lo + 0.5).floor().max(0.0) as usize).min(slices.len() - 1);
        slices[k] = (slices[k].0.min(o), slices[k].1.max(o));
    }
    let widths: Vec<f64> = slices
        .iter()
        .filter(|w| w.0 <= w.1)
        .map(|w| w.1 - w.0 + 1.0)
        .collect();
    let thick = widths.iter().sum::<f64>() / widths.len().max(1) as f64;
    let thick_max = widths.iter().copied().fold(0.0, f64::max);
    Band {
        links: pts.len(),
        thick,
        thick_max,
        angle: th.to_degrees(),
        width: cells.len() as f64 / length,
        length,
        stray: off.iter().filter(|o| o.abs() > 3.0).count(),
        strays: (0..off.len()).filter(|&k| off[k].abs() > 3.0).collect(),
    }
}

/// Two halves of a disc of `net` (its cells within `radius` cells of
/// cell `centre`) pulled apart along `d` (3D unit, tangent at the
/// centre); returns the band's reading and a picture.
fn pull_apart(
    s: &Settings,
    net: &Net,
    centre: usize,
    d: F3,
    sphere: bool,
    title: &str,
    pictures: bool,
    load: f64,
    radius: f64,
) -> (Band, String, Option<(usize, Vec<png::Rgb>)>) {
    let mut g = Globe::new(net.clone(), Setup::default(), Scene::default(), s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    let n = g.net.len();
    let c = x3(&g, centre);
    let km = RADIUS_KM / CELL_KM as f64;
    // Each cell's place along the pull and across it, cells.
    let t = unit(cross(if sphere { c } else { [0.0, 0.0, 1.0] }, d));
    let place = |x: F3| -> [f64; 2] {
        let r = if sphere { x } else { sub(x, c) };
        [dot(r, t) * km, dot(r, d) * km]
    };
    let side: Vec<f64> = (0..n)
        .map(|i| {
            if place(x3(&g, i))[1] >= 0.0 {
                1.0
            } else {
                -1.0
            }
        })
        .collect();
    // The cut's strength: the kinematic bound of the straight cut through
    // the centre, across the pull: each link it crosses, intact, gives
    // √((open · n·d)² + (slide · s·d)²), the most it resists the two
    // halves parting along d.
    let mut cut = 0.0;
    for (l, k) in g.net.links.iter().enumerate() {
        if side[k.i as usize] * side[k.j as usize] > 0.0 {
            continue;
        }
        let st = g.link_strength(l);
        let (a, b) = (dot(f3(k.n), d), dot(f3(k.s), d));
        cut += ((st.open as f64 * a).powi(2) + (st.slide as f64 * b).powi(2)).sqrt();
    }
    let width_km = (0..n)
        .map(|i| place(x3(&g, i))[0].abs())
        .fold(0.0, f64::max)
        * 2.0
        * CELL_KM as f64;
    // Each half pulled by `load` times the cut's strength, spread on its
    // cells.
    let half = n as f64 / 2.0;
    // The forces of a pull of the whole cut's strength.
    let unit_force: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let x = x3(&g, i);
            let dir = if sphere {
                unit(sub(d, scale(x, dot(d, x))))
            } else {
                d
            };
            let f = scale(dir, cut / half * side[i]);
            let lo = g.net.lower(i, f.map(|q| q.round() as i64));
            [lo[0] as f64, lo[1] as f64]
        })
        .collect();
    let set = |g: &mut Globe, load: f64| {
        g.scene.force = unit_force
            .iter()
            .map(|f| f.map(|q| (q * load).round() as i64))
            .collect();
    };
    let drift = |load: f64| {
        let f1 = g.drag_force(s, centre, [10_000, 0])[0] as f64;
        load * cut / half / f1 * 10.0
    };
    let drift_1 = drift(1.0);
    // The seed: a round weak spot of radius 2 cells at the centre.
    for i in 0..n {
        let p = place(x3(&g, i));
        if p[0] * p[0] + p[1] * p[1] <= 4.0 {
            g.set_damage(i, DAMAGE_FULL);
        }
    }
    // A fixed pull (`load` > 0) for 3 My, or a pull growing from half the
    // cut's strength by 5 % a My until a band crosses most of the disc
    // (its yielding links reaching over 80 % of its width), then held
    // 2 My.
    let ramp = load <= 0.0;
    let across = width_km / CELL_KM as f64 * 0.8;
    let mut now = if ramp { 0.5 } else { load };
    let mut broke: Option<(i64, f64)> = None;
    set(&mut g, now);
    let mut h = Hybrid::new(g, 0);
    let mut cost = Cost::default();
    // Evaluations, and those whose balance was found.
    let (mut evals, mut found) = (0, 0);
    loop {
        let t = h.t_kyr();
        let done = match (ramp, broke) {
            (false, _) => t >= 3_000,
            (true, Some((tb, _))) => t >= tb + 2_000,
            (true, None) => t >= 30_000,
        };
        if done {
            break;
        }
        if ramp && broke.is_none() {
            now = (0.5 + 0.05 * t as f64 / 1000.0).min(2.0);
            set(&mut h.globe, now);
        }
        let clock = Instant::now();
        let st = h.step(s, calm(), 250);
        cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
        if st.evaluated {
            evals += 1;
            found += usize::from(st.log.converged);
        }
        // Across: the yielding links reach over 80 % of the disc's width
        // along the cut (their count would not do: a band crosses more
        // links a cell with the diagonals).
        let reach = {
            let g = &h.globe;
            let along: Vec<f64> = g
                .net
                .links
                .iter()
                .enumerate()
                .filter(|&(l, _)| g.mode[l] != Mode::Holds)
                .map(|(_, k)| {
                    let (a, b) = (place(x3(g, k.i as usize)), place(x3(g, k.j as usize)));
                    f64::midpoint(a[0], b[0])
                })
                .collect();
            let lo = along.iter().copied().fold(f64::MAX, f64::min);
            let hi = along.iter().copied().fold(f64::MIN, f64::max);
            if along.is_empty() { 0.0 } else { hi - lo }
        };
        if ramp && broke.is_none() && reach >= across && st.log.yielding > 0 {
            broke = Some((h.t_kyr(), now));
        }
    }
    let load = now;
    let per = load * cut / half;
    let drift = drift_1 * load;
    let g = &h.globe;
    let mut pts = Vec::new();
    let mut touched = vec![false; n];
    let mut kinds = [0_usize; 3];
    for (l, k) in g.net.links.iter().enumerate() {
        if g.mode[l] == Mode::Holds {
            continue;
        }
        match g.mode[l] {
            Mode::Opens => kinds[0] += 1,
            Mode::Slides => kinds[1] += 1,
            _ => kinds[2] += 1,
        }
        let (a, b) = (place(x3(g, k.i as usize)), place(x3(g, k.j as usize)));
        pts.push([f64::midpoint(a[0], b[0]), f64::midpoint(a[1], b[1])]);
        touched[k.i as usize] = true;
        touched[k.j as usize] = true;
    }
    let cells: Vec<[f64; 2]> = (0..n)
        .filter(|&i| touched[i])
        .map(|i| place(x3(g, i)))
        .collect();
    let b = band(&pts, &cells);
    // The middle only, away from the disc's free edge: the links and cells
    // within half the radius of the centre along the cut.
    let half_r = radius / 2.0;
    let mid_pts: Vec<[f64; 2]> = pts
        .iter()
        .copied()
        .filter(|p| p[0].abs() <= half_r)
        .collect();
    let mid_cells: Vec<[f64; 2]> = cells
        .iter()
        .copied()
        .filter(|p| p[0].abs() <= half_r)
        .collect();
    let bm = band(&mid_pts, &mid_cells);
    let stray_u: Vec<f64> = b.strays.iter().map(|&k| pts[k][0].abs()).collect();
    let stray_mid = stray_u.iter().filter(|&&u| u <= half_r).count();
    let nearest = stray_u.iter().copied().fold(f64::MAX, f64::min);
    // A cube corner inside the disc, where it lies (along the cut, along
    // the pull), cells.
    let corners: Vec<String> = if sphere {
        let mut v = Vec::new();
        for a in [-1.0, 1.0] {
            for b2 in [-1.0, 1.0] {
                for c2 in [-1.0, 1.0] {
                    let k = unit([a, b2, c2]);
                    if dot(k, c) > (radius * CELL_KM as f64 / RADIUS_KM).cos() {
                        let p = place(k);
                        v.push(format!("({:+.1}, {:+.1})", p[0], p[1]));
                    }
                }
            }
        }
        v
    } else {
        Vec::new()
    };
    let middle = format!(
        "; the middle (along the cut within {half_r:.0} cells of the centre, the disc's edge at {radius:.0}): {} links, band at {:+.1}°, \
         {:.2} cells thick ({:.1} at most), {} links farther than 3 cells from the whole band's line; \
         the other {} such links nearer the edge{}{}",
        bm.links,
        bm.angle,
        bm.thick,
        bm.thick_max,
        stray_mid,
        b.stray - stray_mid,
        if b.stray > 0 {
            format!(", the nearest to the centre at {nearest:.1} cells along the cut")
        } else {
            String::new()
        },
        if corners.is_empty() {
            String::new()
        } else {
            format!("; a cube corner in the disc at {}", corners.join(", "))
        }
    );
    let line = format!(
        "{title}: {n} cells, pull {per:.3e} a cell ({load:.2} of the cut's strength{}; alone it drifts at ~{drift:.0} mm a year); \
         at {} My: {} links yield ({} open, {} slide, {} close), band at {:+.1}° from perpendicular to the pull, \
         {:.2} cells thick ({:.1} at most; {:.2} cells touched a cell of length), length {:.1} cells, {} links farther than 3 cells; \
         balance found in {found} evaluations of {evals}{middle}; {}",
        broke.map_or_else(String::new, |(t, _)| format!(
            ", the band across at {:.2} My",
            t as f64 / 1000.0
        )),
        h.t_kyr() / 1000,
        b.links,
        kinds[0],
        kinds[1],
        kinds[2],
        b.angle,
        b.thick,
        b.thick_max,
        b.width,
        b.length,
        b.stray,
        cost.line()
    );
    let pic = pictures.then(|| {
        let pos = |i: usize| -> (usize, usize) {
            let p = place(x3(g, i));
            // The picture's axes: the grid's own (east along e1 of the
            // centre), so the band's slant shows.
            let (ca, sa) = (
                dot(d, f3(g.net.e[centre][0])),
                dot(d, f3(g.net.e[centre][1])),
            );
            let (u, v) = (p[0], p[1]);
            // Back from (along the cut, along the pull) to (e1, e2).
            let e1 = -u * sa + v * ca;
            let e2 = u * ca + v * sa;
            let col = (e1 + radius + 3.0).round();
            let row = (radius + 3.0 - e2).round();
            if col < 0.0 || row < 0.0 {
                (usize::MAX, usize::MAX)
            } else {
                (col as usize, row as usize)
            }
        };
        let size = (2.0 * radius) as usize + 6;
        globe_draw::sheet_frame(
            g,
            &pos,
            size,
            size,
            if radius > 40.0 { 3 } else { 6 },
            title,
        )
    });
    (b, line, pic)
}

fn imprint(
    out: &Path,
    s: &Settings,
    planet: &Net,
    pictures: bool,
    load: f64,
    diag: bool,
    radius: usize,
    angles: &[(i32, &str)],
) -> String {
    let mut rep = String::new();
    let mut frames = Vec::new();
    let mut pass = true;
    // The flat sheet: a disc of radius 28 cells in a sheet of 60 × 60
    // (any radius: the sheet 4 cells wider than the disc).
    let side = 2 * radius + 4;
    let sheet = if diag {
        Net::plane(side, side, false).with_diagonals()
    } else {
        Net::plane(side, side, false)
    };
    let with = if diag {
        planet.clone().with_diagonals()
    } else {
        planet.clone()
    };
    let planet = &with;
    let tag = if diag { "-8liens" } else { "" };
    let mid = side as f64 / 2.0 - 0.5;
    let rf = radius as f64;
    let disc: Vec<usize> = (0..side * side)
        .filter(|&i| {
            let (c, r) = ((i % side) as f64 - mid, (i / side) as f64 - mid);
            c * c + r * r < rf * rf
        })
        .collect();
    let flat = sheet.piece(&disc, |_, _| Outer::Wall);
    let near = |net: &Net, p: F3| -> usize {
        (0..net.len())
            .min_by(|&a, &b| {
                norm(sub(f3(net.x[a]), p))
                    .partial_cmp(&norm(sub(f3(net.x[b]), p)))
                    .unwrap()
            })
            .unwrap()
    };
    let step = CELL_KM as f64 / RADIUS_KM;
    let corner = (side / 2 - 1) as f64;
    let flat_centre = near(&flat, [corner * step, -corner * step, 0.0]);
    // The planet: a disc of the same radius about a point of the cube
    // edge between two faces.
    let edge = unit([1.0, 1.0, 0.15]);
    let pc = near(planet, edge);
    let c = f3(planet.x[pc]);
    let rad = rf * step;
    let cells: Vec<usize> = (0..planet.len())
        .filter(|&i| dot(f3(planet.x[i]), c) > rad.cos())
        .collect();
    let globe_piece = planet.piece(&cells, |_, _| Outer::Wall);
    let globe_centre = near(&globe_piece, c);
    for (net, centre, sphere, name) in [
        (&flat, flat_centre, false, "flat sheet"),
        (
            &globe_piece,
            globe_centre,
            true,
            "planet, across a cube edge",
        ),
    ] {
        for &(tenths, label) in angles {
            let a = f64::from(tenths) / 10.0_f64;
            let a = a.to_radians();
            let [e1, e2] = net.e[centre].map(f3);
            let d = unit(add(scale(e1, a.cos()), scale(e2, a.sin())));
            let title = format!("{name}, pull at {label} deg");
            let (b, line, pic) = pull_apart(s, net, centre, d, sphere, &title, pictures, load, rf);
            let ok = b.links > 0 && b.angle.abs() <= 10.0 && b.thick <= 2.0 && b.stray == 0;
            pass &= ok;
            let _ = writeln!(rep, "{line}  -> {}", if ok { "pass" } else { "FAIL" });
            if let Some(p) = pic {
                frames.push(p);
            }
        }
    }
    let _ = writeln!(
        rep,
        "imprint check (band within 10° of perpendicular to the pull, at most 2 cells wide, no stray link): {}",
        if pass { "pass" } else { "FAIL" }
    );
    if pictures {
        save(
            &out.join(if load > 0.0 {
                format!("empreinte-{load}{tag}.png")
            } else if radius != 28 {
                format!("empreinte-r{radius}{tag}.png")
            } else {
                format!("empreinte{tag}.png")
            }),
            &frames,
        );
    }
    rep
}

// --- The rigid rotation and the cap.

/// The cells next to a cube corner.
fn corner_cells(net: &Net) -> Vec<bool> {
    net.key
        .iter()
        .map(|&(_, i, j)| {
            let e = |v: u16| v == 0 || usize::from(v) == FACE - 1;
            e(i) && e(j)
        })
        .collect()
}

fn rigid(s: &Settings, planet: Net) -> String {
    let mut rep = String::new();
    let mut g = Globe::new(planet, Setup::default(), Scene::default(), s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    let pole = unit([3.0, -5.0, 7.0]);
    let um = 50_000.0;
    let omega = scale(pole, um);
    let target = |g: &Globe, i: usize| cross(omega, x3(g, i));
    g.scene.force = {
        let gg = &g;
        drag_forces(gg, s, &|i| target(gg, i))
    };
    let corner = corner_cells(&g.net);
    let mut h = Hybrid::new(g, 5_000);
    let mut cost = Cost::default();
    let mut pass = true;
    let mut read = |h: &Hybrid, rep: &mut String, what: &str| {
        let g = &h.globe;
        let loads = g.loads(s, calm());
        let (mut worst, mut worst_corner) = (0, 0);
        for (l, k) in g.net.links.iter().enumerate() {
            worst = worst.max(loads[l]);
            if corner[k.i as usize] || corner[k.j as usize] {
                worst_corner = worst_corner.max(loads[l]);
            }
        }
        let yielding = g.mode.iter().filter(|&&m| m != Mode::Holds).count();
        let err = (0..g.net.len())
            .map(|i| norm(sub(v3(g, i), target(g, i))))
            .fold(0.0, f64::max);
        let ok = yielding == 0 && worst < 10;
        pass &= ok;
        let _ = writeln!(
            rep,
            "{what}: {yielding} links yield; largest load {worst}‰ of strength ({worst_corner}‰ at the cube corners); \
             largest velocity error {:.3} mm a year of 50 -> {}",
            err / 1000.0,
            if ok { "pass" } else { "FAIL" }
        );
    };
    let clock = Instant::now();
    let was = par::shared();
    let st = h.step(s, calm(), 1000);
    cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
    shared_line("first evaluation", was, clock);
    read(&h, &mut rep, "first evaluation, from rest");
    while h.t_kyr() < 5_000 {
        let clock = Instant::now();
        let was = par::shared();
        let st = h.step(s, calm(), 1000);
        cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
        shared_line("blocks step", was, clock);
    }
    let clock = Instant::now();
    let was = par::shared();
    let st = h.step(s, calm(), 1000);
    cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
    shared_line("evaluation at 5 My", was, clock);
    read(&h, &mut rep, "evaluation at 5 My (after 5 block steps)");
    let _ = writeln!(
        rep,
        "rigid rotation check (0 yielding link, load under 10‰ everywhere): {}\n{}",
        if pass { "pass" } else { "FAIL" },
        cost.line()
    );
    rep
}

/// The bench of step 4 (the hybrid plan): the rigid model's start of
/// `seed` posed on the tissue, run `my` My under today's mantle, read
/// every 5 My against the plan's table: trenches (closing slab links, a
/// crossing each), plates (all, and of 10 cells or more), ridges and
/// collisions (yielding links' sides: a band two links wide counts
/// twice), slabs broken and plates torn (STEP), welds (old plates of 20
/// cells or more whose cells mostly went to a plate another such old
/// plate also went to), the floor's mean age and the share older than
/// 180 My, the area error.
fn bench(out: &Path, s: &Settings, planet: Net, pictures: bool, seed: u64, my: i64) -> String {
    let mut rep = String::new();
    let start = planet::history::start_plates(seed, s, &Sphere::new());
    let mut g = Globe::from_start(planet, &start, Setup::default(), s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    let _ = writeln!(
        rep,
        "seed {seed}: {} start plates, {} start trench lines, {} slabs laid",
        start
            .plate
            .iter()
            .filter(|&&p| p != u8::MAX)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        start.trenches.len(),
        g.slabs.len()
    );
    let pull = Drive {
        pull: true,
        angle_deg: 0,
    };
    let map = globe_draw::map_cells(&Sphere::new(), 720, 360);
    let mut frames = Vec::new();
    let mut h = Hybrid::new(g, 5_000);
    let (mut broken, mut steps, mut born, mut welds, mut evals) = (0, 0, 0, 0, 0);
    let mut was: Option<Vec<u32>> = None;
    let clock = Instant::now();
    let read = |g: &Globe| -> (String, Vec<u32>) {
        let n = g.net.len();
        let (labels, _) = g.plates();
        let mut size = std::collections::BTreeMap::<u32, usize>::new();
        for &p in &labels {
            *size.entry(p).or_default() += 1;
        }
        let big = size.values().filter(|&&c| c >= 10).count();
        let side = |f: &dyn Fn(usize) -> bool| -> i64 {
            (0..g.net.links.len())
                .filter(|&l| !g.net.links[l].diag && f(l))
                .map(|l| g.net.links[l].face_km)
                .sum()
        };
        let trench: i64 = g
            .slabs
            .iter()
            .filter(|sl| g.mode[sl.link as usize] == Mode::Closes)
            .map(|sl| sl.km)
            .sum();
        let slabs_km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
        let ridge = side(&|l| g.mode[l] == Mode::Opens);
        let collision = side(&|l| g.mode[l] == Mode::Closes && !g.on_slab[l]);
        let fault = side(&|l| g.mode[l] == Mode::Slides);
        let sea: Vec<usize> = (0..n).filter(|&i| !g.continental(i)).collect();
        let sea_area: i128 = sea.iter().map(|&i| i128::from(g.area[i])).sum();
        let agem: i128 = sea.iter().map(|&i| i128::from(g.agem[i])).sum();
        let old: i128 = sea
            .iter()
            .filter(|&&i| g.age_my(i) > 180)
            .map(|&i| i128::from(g.area[i]))
            .sum();
        let land = n - sea.len();
        let speed = (0..n)
            .map(|i| {
                let v = g.velocity(i);
                i128::from(v[0]).pow(2) + i128::from(v[1]).pow(2)
            })
            .map(|q| (q as f64).sqrt())
            .sum::<f64>()
            / n as f64
            / 1000.0;
        let thick = (0..n)
            .filter(|&i| g.continental(i))
            .map(|i| g.cont[i] / g.area[i].max(1))
            .max()
            .unwrap_or(0);
        (
            format!(
                "plates {big} of 10+ cells ({} in all), mean speed {speed:.1} mm/yr, trenches {trench} km (slabs {slabs_km} km), ridges {ridge} km, faults {fault} km, collisions {collision} km, floor {} My mean, {}‰ over 180 My, continental cells {land}, thickest crust {} km, area error {}, mantle +{} K",
                size.len(),
                agem / sea_area.max(1) / 1000,
                old * 1000 / sea_area.max(1),
                thick / 1000,
                g.area_error(),
                g.excess_k()
            ),
            labels,
        )
    };
    let (line, labels) = read(&h.globe);
    let _ = writeln!(rep, "  0 My: {line}");
    was = was.or(Some(labels));
    if pictures {
        frames.push(globe_draw::planet_frame(
            &h.globe,
            &map,
            720,
            360,
            &format!("seed {seed}, 0 My"),
        ));
    }
    let mut next_read = 5_000;
    // A frame at the first reading past each 50 My.
    let mut next_frame = 50_000;
    while h.t_kyr() < my * 1000 {
        let st = h.step(s, pull, 1000);
        let g = &h.globe;
        broken += g.trenches.broken;
        steps += g.trenches.steps;
        born += g.trenches.born;
        evals += usize::from(st.evaluated);
        if st.evaluated && h.t_kyr() >= next_read {
            next_read = h.t_kyr() / 5_000 * 5_000 + 5_000;
            let (line, labels) = read(g);
            // Welds: old plates (20+ cells) by where most of their cells went.
            if let Some(old) = &was {
                let mut count =
                    std::collections::BTreeMap::<u32, std::collections::BTreeMap<u32, usize>>::new(
                    );
                for (i, &o) in old.iter().enumerate() {
                    *count.entry(o).or_default().entry(labels[i]).or_default() += 1;
                }
                let mut into = std::collections::BTreeMap::<u32, usize>::new();
                for to in count.values() {
                    if to.values().sum::<usize>() >= 20 {
                        let (&best, _) = to.iter().max_by_key(|e| *e.1).expect("cells");
                        *into.entry(best).or_default() += 1;
                    }
                }
                welds += into.values().map(|&k| k.saturating_sub(1)).sum::<usize>();
            }
            was = Some(labels);
            let _ = writeln!(
                rep,
                "{:>3} My: {line}, broken {broken}, STEP {steps}, born {born}, welds {welds}, evaluations {evals}, {:.0} s",
                h.t_kyr() / 1000,
                clock.elapsed().as_secs_f64()
            );
            println!(
                "seed {seed} {} My: {line}, broken {broken}, welds {welds}",
                h.t_kyr() / 1000
            );
            if h.t_kyr() < 10_000 || (h.t_kyr() >= 50_000 && h.t_kyr() < 55_000) {
                let _ = write!(rep, "{}", plate_table(g, s, pull));
            }
            if pictures && h.t_kyr() >= next_frame {
                next_frame += 50_000;
                frames.push(globe_draw::planet_frame(
                    g,
                    &map,
                    720,
                    360,
                    &format!("seed {seed}, {} My", h.t_kyr() / 1000),
                ));
            }
        }
    }
    if pictures {
        save(&out.join(format!("bench-{seed}.png")), &frames);
    }
    rep
}

/// The bench's plates of 100+ cells: their size, floor age, the trench
/// they sink at (as the sinking plate) and ride over, how far their slabs
/// hang, the collisions on their rim and their speed: what drives each
/// and what holds it.
/// How much of the torque `d` the torque `b` holds, ‰ (its projection).
fn share(d: &[f64; 3], b: &[f64; 3]) -> f64 {
    let dd = d.iter().map(|c| c * c).sum::<f64>();
    (d[0] * b[0] + d[1] * b[1] + d[2] * b[2]) * 1000.0 / dd.max(1e-9)
}

fn plate_table(g: &Globe, s: &Settings, drive: Drive) -> String {
    let n = g.net.len();
    let (labels, np) = g.plates();
    // Each plate's torques: what drives it, what its cells' own brakes
    // hold at its motion; the links carry the rest.
    let own = g.own_forces(s, drive);
    let by_kind = g.link_forces_by_kind(s, drive);
    let mut t_drive = vec![[0_f64; 3]; np];
    let mut t_brake = vec![[0_f64; 3]; np];
    // What the links hold, by what they do: locked below their strength,
    // or yielding and opening (ridges), sliding (transforms), closing off a
    // slab (collisions) or over one; then the yielding ones too slow to
    // count as moving, again.
    let mut t_kind = vec![[[0_f64; 3]; 6]; np];
    for i in 0..n {
        let p = labels[i] as usize;
        let x = g.net.x[i].map(|c| c as f64 / GS as f64);
        let (tk, rest) = (
            &mut t_kind[p],
            [(own[i].0, &mut t_drive[p]), (own[i].1, &mut t_brake[p])],
        );
        let parts = rest
            .into_iter()
            .chain(by_kind[i].iter().copied().zip(tk.iter_mut()));
        for (f, t) in parts {
            let w = g.net.lift(i, f).map(|c| c as f64);
            let c = [
                x[1] * w[2] - x[2] * w[1],
                x[2] * w[0] - x[0] * w[2],
                x[0] * w[1] - x[1] * w[0],
            ];
            for q in 0..3 {
                t[q] += c[q];
            }
        }
    }
    let mut cells = vec![0_i64; np];
    let mut age = vec![0_i64; np];
    let mut speed = vec![0_f64; np];
    for i in 0..n {
        let p = labels[i] as usize;
        cells[p] += 1;
        age[p] += g.age_my(i);
        let v = g.velocity(i);
        speed[p] += ((i128::from(v[0]).pow(2) + i128::from(v[1]).pow(2)) as f64).sqrt() / 1000.0;
    }
    let (mut under, mut over, mut down) = (vec![0_i64; np], vec![0_i64; np], vec![0_i64; np]);
    let (mut torque, mut torque_abs) = (vec![[0_f64; 3]; np], vec![0_f64; np]);
    for sl in &g.slabs {
        if g.mode[sl.link as usize] != Mode::Closes {
            continue;
        }
        let u = labels[sl.under as usize] as usize;
        under[u] += sl.km;
        // The torque of its pull on the sinking plate, as a unit pull per
        // km: x × the dip, toward the trench.
        let x = g.net.x[sl.under as usize].map(|c| c as f64 / GS as f64);
        let d = sl.dip.map(|c| c as f64 / GS as f64);
        let t = [
            x[1] * d[2] - x[2] * d[1],
            x[2] * d[0] - x[0] * d[2],
            x[0] * d[1] - x[1] * d[0],
        ];
        let km = sl.km as f64;
        for q in 0..3 {
            torque[u][q] += t[q] * km;
        }
        torque_abs[u] += (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt() * km;
        down[u] += sl.down_m / 1000 * sl.km;
        over[labels[sl.over as usize] as usize] += sl.km;
    }
    let mut collide = vec![0_i64; np];
    for (l, k) in g.net.links.iter().enumerate() {
        if k.diag || g.on_slab[l] || g.mode[l] != Mode::Closes {
            continue;
        }
        for c in [k.i, k.j] {
            collide[labels[c as usize] as usize] += k.face_km;
        }
    }
    let mut out = String::from(
        "    plate  cells  floor My  sinks at km  slab down km  rides over km  collisions km  speed mm/yr  pulls kept ‰  own brakes / drive ‰  held by links ‰: locked  ridges  transforms  collisions  slabs  (of which creeping)\n",
    );
    for p in 0..np {
        if cells[p] < 100 {
            continue;
        }
        let _ = writeln!(
            out,
            "    {p:>5}  {:>5}  {:>8}  {:>11}  {:>12}  {:>13}  {:>13}  {:>11.1}  {:>12.0}  {:>20.0}  {:>22.0}  {:>6.0}  {:>10.0}  {:>10.0}  {:>5.0}  {:>6.0}",
            cells[p],
            age[p] / cells[p],
            under[p],
            down[p] / under[p].max(1),
            over[p],
            collide[p],
            speed[p] / cells[p] as f64,
            torque[p].iter().map(|c| c * c).sum::<f64>().sqrt() * 1000.0 / torque_abs[p].max(1e-9),
            {
                let (d, b) = (t_drive[p], t_brake[p]);
                let dd = d.iter().map(|c| c * c).sum::<f64>();
                (d[0] * b[0] + d[1] * b[1] + d[2] * b[2]) * 1000.0 / dd.max(1e-9)
            },
            share(&t_drive[p], &t_kind[p][0]),
            share(&t_drive[p], &t_kind[p][1]),
            share(&t_drive[p], &t_kind[p][2]),
            share(&t_drive[p], &t_kind[p][3]),
            share(&t_drive[p], &t_kind[p][4]),
            share(&t_drive[p], &t_kind[p][5]),
        );
    }
    out
}

/// The rim of the cap: intact (80 My floor), damaged, or damaged and hot.
#[derive(Clone, Copy, PartialEq)]
enum Rim {
    Intact,
    Damaged,
    Hot,
}

fn cap(out: &Path, s: &Settings, planet: Net, pictures: bool, ring: Rim) -> String {
    let mut rep = String::new();
    let mut g = Globe::new(planet, Setup::default(), Scene::default(), s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    let n = g.net.len();
    let centre = unit([2.0, 1.0, 3.0]);
    let rim = 30.0_f64.to_radians();
    // The cap turns about an axis 45° from its centre, at 50 mm a year at
    // that axis's equator; the rest turns the other way.
    let side = unit(cross(centre, [0.0, 0.0, 1.0]));
    let axis = unit(add(centre, side));
    let omega = scale(axis, 50_000.0);
    let angle = |x: F3| dot(x, centre).clamp(-1.0, 1.0).acos();
    let inside: Vec<bool> = (0..n).map(|i| angle(x3(&g, i)) < rim).collect();
    g.scene.force = {
        let gg = &g;
        drag_forces(gg, s, &|i| {
            let w = if inside[i] { omega } else { scale(omega, -1.0) };
            cross(w, x3(gg, i))
        })
    };
    let cell = CELL_KM as f64 / RADIUS_KM;
    // The rim laid weak: a band of cells within one cell of it, fully
    // damaged and of floor just made (hot: no ductile layer to speak of).
    // An intact ring of 80 My floor holds the cap to the rest, and so
    // does a damaged one, its ductile layer intact: both runs turned the
    // whole planet nearly as one.
    if ring != Rim::Intact {
        for i in 0..n {
            if ((angle(x3(&g, i)) - rim) / cell).abs() <= 1.0 {
                g.set_damage(i, DAMAGE_FULL);
                if ring == Rim::Hot {
                    g.set_age(i, 0);
                }
            }
        }
    }
    // The torques about the axis: what the cap's forces give, and the
    // most the links across the rim can hold (sliding at their strength
    // at no slip, each at its lever).
    let lever = |x: F3| cross(axis, x);
    let drive = {
        let mut drive = 0.0;
        for i in 0..n {
            if inside[i] {
                let f = g.scene.force[i];
                let f3d = f3(g.net.lift(i, f)).map(|v| v * GS as f64);
                drive += dot(f3d, unit(lever(x3(&g, i)))) * norm(lever(x3(&g, i)));
            }
        }
        let (mut hold, mut hold_mid) = (0.0, 0.0);
        for (l, k) in g.net.links.iter().enumerate() {
            let (a, b) = (angle(x3(&g, k.i as usize)), angle(x3(&g, k.j as usize)));
            let mid = unit(add(x3(&g, k.i as usize), x3(&g, k.j as usize)));
            let st = g.link_strength(l);
            let arm = norm(lever(mid));
            if (a < rim) != (b < rim) {
                hold += st.slide as f64 * arm;
            }
            if (a < rim - cell) != (b < rim - cell) {
                hold_mid += st.slide as f64 * arm;
            }
        }
        let _ = writeln!(
            rep,
            "torques about the axis (forces' units × radius): the cap's forces {drive:.3e}; the links across the rim can hold {hold:.3e} (across a circle one cell inside, intact: {hold_mid:.3e})"
        );
        drive
    };
    let mut h = Hybrid::new(g, 0);
    let mut cost = Cost::default();
    let mut frames = Vec::new();
    let map = globe_draw::map_cells(&Sphere::new(), 720, 360);
    let mut readings = Vec::new();
    let until = if n < 60_000 || !pictures { 500 } else { 5_000 };
    while h.t_kyr() < until {
        let clock = Instant::now();
        let st = h.step(s, calm(), 500);
        println!("# cap state fingerprint {:016x}", fingerprint(&h.globe));
        println!(
            "# cap step: {} newton ({} cut under half), {} cg, converged {}, {} yielding, {:.1} s",
            st.log.picard,
            st.log.cut,
            st.log.cg,
            st.log.converged,
            st.log.yielding,
            clock.elapsed().as_secs_f64()
        );
        cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
        let g = &h.globe;
        // Where the links yield: distance of their middle to the rim, cells.
        let mut far = 0;
        let mut yielding = 0;
        let mut touched = vec![false; n];
        let mut widest: f64 = 0.0;
        for (l, k) in g.net.links.iter().enumerate() {
            if g.mode[l] == Mode::Holds {
                continue;
            }
            yielding += 1;
            let mid = unit(add(x3(g, k.i as usize), x3(g, k.j as usize)));
            let off = (angle(mid) - rim) / cell;
            widest = widest.max(off.abs());
            if off.abs() > 2.0 {
                far += 1;
            }
            touched[k.i as usize] = true;
            touched[k.j as usize] = true;
        }
        let ring = 2.0 * std::f64::consts::PI * rim.sin() / cell;
        let width = touched.iter().filter(|&&t| t).count() as f64 / ring;
        // The inside, two cells from the rim: its fitted rotation and each
        // cell's error against it, % of the speed at its equator.
        let pts: Vec<(F3, F3)> = (0..n)
            .filter(|&i| angle(x3(g, i)) < rim - 2.0 * cell)
            .map(|i| (x3(g, i), v3(g, i)))
            .collect();
        let w = fit_rotation(&pts);
        let worst = pts
            .iter()
            .map(|&(x, v)| norm(sub(v, cross(w, x))) / norm(w) * 100.0)
            .fold(0.0, f64::max);
        let outside: Vec<(F3, F3)> = (0..n)
            .filter(|&i| angle(x3(g, i)) > rim + 2.0 * cell)
            .map(|i| (x3(g, i), v3(g, i)))
            .collect();
        let wo = fit_rotation(&outside);
        readings.push(format!(
            "{:5.2} My: {yielding} links yield, {far} farther than 2 cells from the rim (farthest {widest:.1} cells), \
             band {width:.2} cells wide; inside turns at {:.1} mm a year (asked {:.1}), axis {:.2}° off, worst cell {worst:.2} %; \
             outside {:.1} mm a year (asked −{:.1})",
            h.t_kyr() as f64 / 1000.0,
            norm(w) / 1000.0,
            norm(omega) / 1000.0,
            dot(unit(w), axis).clamp(-1.0, 1.0).acos().to_degrees(),
            dot(wo, axis) / 1000.0,
            norm(omega) / 1000.0,
        ));
        if pictures && (h.t_kyr() == 500 || h.t_kyr() == 5_000) {
            frames.push(globe_draw::planet_frame(
                g,
                &map,
                720,
                360,
                &format!("cap {} My", h.t_kyr() as f64 / 1000.0),
            ));
        }
    }
    for r in &readings {
        let _ = writeln!(rep, "{r}");
    }
    let _ = writeln!(
        rep,
        "{}",
        hold_at_slip(&h.globe, s, &inside, axis, rim, drive)
    );
    let _ = writeln!(rep, "{}", cost.line());
    if pictures {
        save(
            &out.join(if ring == Rim::Hot {
                "calotte.png"
            } else if ring == Rim::Damaged {
                "calotte-endommagee.png"
            } else {
                "calotte-intacte.png"
            }),
            &frames,
        );
    }
    rep
}

/// What the rim holds at the slip it reached (step 2d's second reading):
/// about the cap's axis, the cap's forces, its own drag at its velocity,
/// and across circles at whole cells from the rim, what the links crossing
/// each hold at no slip, at the slip they reach, and carry.
fn hold_at_slip(
    g: &Globe,
    s: &Settings,
    inside: &[bool],
    axis: F3,
    rim: f64,
    drive: f64,
) -> String {
    let mut rep = String::new();
    let n = g.net.len();
    let lever = |x: F3| cross(axis, x);
    let torque = |i: usize, f: [i64; 2]| -> f64 {
        let f3d = f3(g.net.lift(i, f)).map(|v| v * GS as f64);
        dot(f3d, lever(x3(g, i)))
    };
    // The drag on the cap's cells at their velocities (against the motion).
    let mut drag = 0.0;
    for i in 0..n {
        if inside[i] {
            drag -= torque(i, g.drag_force(s, i, g.velocity(i)));
        }
    }
    let angle = |x: F3| dot(x, unit([2.0, 1.0, 3.0])).clamp(-1.0, 1.0).acos();
    let cell = CELL_KM as f64 / RADIUS_KM;
    let forces = g.link_forces(s, calm());
    let _ = writeln!(
        rep,
        "the rim at the slip it reached, torques about the axis: the cap's forces {drive:.3e}; the cap's drag at its velocity {drag:+.3e}"
    );
    for k in -3..=3 {
        let r = rim + f64::from(k) * cell;
        let (mut at0, mut at_slip, mut carried, mut slip, mut count) = (0.0, 0.0, 0.0, 0.0, 0);
        let (mut duct0, mut duct) = (0.0, 0.0);
        // Split: the yielding links by what they do; the torque carried
        // across the link (its normal part) and along it; and what the
        // links' yield ellipse holds along each one's own deformation.
        let mut kinds = [0_usize; 3];
        let (mut by_n, mut by_s, mut ellipse) = (0.0, 0.0, 0.0);
        for (l, lk) in g.net.links.iter().enumerate() {
            let (a, b) = (angle(x3(g, lk.i as usize)), angle(x3(g, lk.j as usize)));
            if (a < r) == (b < r) {
                continue;
            }
            let mid = unit(add(x3(g, lk.i as usize), x3(g, lk.j as usize)));
            let arm = norm(lever(mid));
            let v = g.link_slip(l);
            let (s0, sv) = (g.link_strength(l), g.link_strength_at(l, v));
            at0 += s0.slide as f64 * arm;
            at_slip += sv.slide as f64 * arm;
            duct0 += s0.slide as f64;
            duct += sv.slide as f64;
            // The force on the cap's side: along n and s, from i to j.
            let f = add(
                scale(f3(lk.n), forces[l][0] as f64),
                scale(f3(lk.s), forces[l][1] as f64),
            );
            let sign = if a < r { 1.0 } else { -1.0 };
            carried += sign * dot(f, lever(mid));
            by_n += sign * forces[l][0] as f64 * dot(f3(lk.n), lever(mid));
            by_s += sign * forces[l][1] as f64 * dot(f3(lk.s), lever(mid));
            match g.mode[l] {
                Mode::Opens => kinds[0] += 1,
                Mode::Slides => kinds[1] += 1,
                Mode::Closes => kinds[2] += 1,
                Mode::Holds => {}
            }
            let [dn, ds] = g.jump[l].map(|x| x as f64);
            let so = if dn > 0.0 { sv.open } else { sv.close } as f64;
            let ss = sv.slide as f64;
            let h = (so * dn).hypot(ss * ds);
            if h > 0.0 {
                let fy = add(
                    scale(f3(lk.n), so * so * dn / h),
                    scale(f3(lk.s), ss * ss * ds / h),
                );
                ellipse += sign * dot(fy, lever(mid));
            }
            slip += v as f64;
            count += 1;
        }
        let _ = writeln!(
            rep,
            "  circle {k:+} cells from the rim: {count} links, mean slip {:.1} mm a year; hold at no slip {at0:.3e}, at the slip reached {at_slip:.3e} (× {:.3}); they carry {carried:+.3e} ({by_n:+.3e} across the links, {by_s:+.3e} along them); {} open, {} slide, {} close; their strength along their own deformation holds {ellipse:+.3e}",
            slip / f64::from(count.max(1)) / 1000.0,
            duct / duct0.max(1.0),
            kinds[0],
            kinds[1],
            kinds[2],
        );
    }
    rep
}

// --- The square on the planet.

/// A run of the square's scene.
enum Sq {
    Square(Box<planet::tissue::hybrid::Hybrid>),
    Grid(Box<Hybrid>, Vec<(usize, usize)>),
}

/// Each step: (time kyr, ridge column, rows, block east, block south mm a
/// year, yielding).
type Rec = (i64, usize, usize, f64, f64, usize);

/// The square's laws on a side of `side` cells, its continent scaled
/// with it (the 50 × 50 scene's columns 32–50, rows 15–35).
fn square_setup(side: usize) -> Setup {
    Setup {
        cols: side,
        rows: side,
        continent: [side * 32 / 50, side, side * 15 / 50, side * 35 / 50],
        ..Setup::default()
    }
}

fn square_scene(
    s: &Settings,
    net: Net,
    pos: Vec<(usize, usize)>,
    turns: bool,
    side: usize,
) -> (Globe, Vec<(usize, usize)>) {
    let setup = square_setup(side);
    let (cols, rows) = (side, side);
    let n = net.len();
    let mut at = vec![usize::MAX; cols * rows];
    for (i, &(c, r)) in pos.iter().enumerate() {
        at[r * cols + c] = i;
    }
    // The trench: each west edge, its distances to the slab's two ends.
    let mut trench = Vec::new();
    let mut west: Vec<(usize, usize)> = net
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.outer == Outer::Trench)
        .map(|(k, e)| (pos[e.cell as usize].1, k))
        .collect();
    west.sort_unstable();
    let total: i64 = west.iter().map(|&(_, k)| net.edges[k].face_km).sum();
    let mut before = 0;
    for &(r, k) in &west {
        let e = &net.edges[k];
        let i = e.cell as usize;
        let km = e.face_km;
        let d = before + km / 2;
        before += km;
        let into = f3(net.outward(e));
        let lo = net.lower(i, to_w(into));
        let len = ((lo[0] as f64).powi(2) + (lo[1] as f64).powi(2)).sqrt();
        let into2 = [lo[0] as f64 / len, lo[1] as f64 / len];
        // Toward the south: the next row's cell (or away from the last).
        let south = if r + 1 < rows {
            sub(f3(net.x[at[(r + 1) * cols]]), f3(net.x[i]))
        } else {
            sub(f3(net.x[i]), f3(net.x[at[(r - 1) * cols]]))
        };
        let so = net.lower(i, to_w(unit(south)));
        let mut turn = [-into2[1], into2[0]];
        if turn[0] * so[0] as f64 + turn[1] * (so[1] as f64) < 0.0 {
            turn = [into2[1], -into2[0]];
        }
        let ppm = |v: f64| (v * 1e6).round() as i64;
        trench.push(Trench {
            cell: i as u32,
            km,
            edges_km: [d, total - d],
            into: into2.map(ppm),
            turn: turn.map(ppm),
            hang: None,
            rider: None,
        });
    }
    let scene = Scene {
        force: Vec::new(),
        trench,
        push: false,
    };
    let mut g = Globe::new(net, setup, scene, s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    g.turns = turns;
    let [c0, c1, r0, r1] = setup.continent;
    for i in 0..n {
        let (c, r) = pos[i];
        if (c0..c1).contains(&c) && (r0..r1).contains(&r) {
            g.set_continent(i);
        }
    }
    g.start_ledger();
    (g, pos)
}

fn run_square(
    s: &Settings,
    mut run: Sq,
    name: &str,
    side: usize,
) -> (Vec<Rec>, Cost, Option<Globe>, Sq) {
    let mut recs = Vec::new();
    let mut cost = Cost::default();
    let mut at25 = None;
    // The grid's east links and directions (east, south) per cell.
    let (east_link, dirs, cell_at) = match &run {
        Sq::Grid(h, pos) => {
            let g = &h.globe;
            let mut at = vec![usize::MAX; side * side];
            for (i, &(c, r)) in pos.iter().enumerate() {
                at[r * side + c] = i;
            }
            let mut east = vec![usize::MAX; side * side];
            for (l, k) in g.net.links.iter().enumerate() {
                let (a, b) = (pos[k.i as usize], pos[k.j as usize]);
                if a.1 == b.1 && b.0 == a.0 + 1 {
                    east[a.1 * side + a.0] = l;
                } else if a.1 == b.1 && a.0 == b.0 + 1 {
                    east[b.1 * side + b.0] = l;
                }
            }
            let dirs: Vec<(F3, F3)> = (0..g.net.len())
                .map(|i| {
                    let (c, r) = pos[i];
                    let x = x3(g, i);
                    let e = if c + 1 < side {
                        sub(x3(g, at[r * side + c + 1]), x)
                    } else {
                        sub(x, x3(g, at[r * side + c - 1]))
                    };
                    let so = if r + 1 < side {
                        sub(x3(g, at[(r + 1) * side + c]), x)
                    } else {
                        sub(x, x3(g, at[(r - 1) * side + c]))
                    };
                    (unit(e), unit(so))
                })
                .collect();
            (east, dirs, at)
        }
        Sq::Square(_) => (Vec::new(), Vec::new(), Vec::new()),
    };
    let mut t_kyr = 0;
    while t_kyr < 50_000 {
        let next = ((t_kyr / 5_000) + 1) * 5_000;
        let drive = Drive {
            pull: t_kyr < 40_000,
            angle_deg: if t_kyr < 25_000 { 0 } else { 45 },
        };
        let cap = (next - t_kyr).min(1000);
        let clock = Instant::now();
        let (evaluated, yielding) = match &mut run {
            Sq::Square(h) => {
                let st = h.step(s, drive, cap);
                (st.evaluated, st.log.yielding)
            }
            Sq::Grid(h, _) => {
                let st = h.step(s, drive, cap);
                (st.evaluated, st.log.yielding)
            }
        };
        cost.add(evaluated, clock.elapsed().as_secs_f64() * 1000.0);
        let opens = |c: usize, r: usize| -> bool {
            match &run {
                Sq::Square(h) => h.tissue.mode_x[r * side + c] == Mode::Opens,
                Sq::Grid(h, _) => {
                    let l = east_link[r * side + c];
                    l != usize::MAX && h.globe.mode[l] == Mode::Opens
                }
            }
        };
        let mut window = vec![0_usize; side];
        for r in 0..side {
            let o = |c: usize| c < side - 1 && opens(c, r);
            for c in 3..side - 1 {
                if o(c - 1) || o(c) || o(c + 1) {
                    window[c] += 1;
                }
            }
        }
        let best = (0..side).max_by_key(|&c| (window[c], c)).unwrap_or(0);
        let (mut be, mut bs) = (0.0, 0.0);
        let mut k = 0.0;
        for r in 0..side {
            for c in 1..=side * 28 / 50 {
                let (e, so) = match &run {
                    Sq::Square(h) => {
                        let v = h.tissue.velocity(r * side + c);
                        (v.0 as f64, v.1 as f64)
                    }
                    Sq::Grid(h, _) => {
                        let i = cell_at[r * side + c];
                        let v = v3(&h.globe, i);
                        (dot(v, dirs[i].0), dot(v, dirs[i].1))
                    }
                };
                be += e;
                bs += so;
                k += 1.0;
            }
        }
        t_kyr = match &run {
            Sq::Square(h) => h.tissue.t_kyr,
            Sq::Grid(h, _) => h.t_kyr(),
        };
        recs.push((
            t_kyr,
            best,
            window[best],
            be / k / 1000.0,
            bs / k / 1000.0,
            yielding,
        ));
        if let (25_000, Sq::Grid(h, _)) = (t_kyr, &run) {
            at25 = Some(h.globe.clone());
        }
    }
    println!("# square {name}: {}", cost.line());
    (recs, cost, at25, run)
}

fn born(recs: &[Rec], side: usize) -> Option<(i64, usize)> {
    let rows = side * 4 / 5;
    (0..recs.len().saturating_sub(1))
        .find(|&k| {
            recs[k].2 >= rows && recs[k + 1].2 >= rows && recs[k].1.abs_diff(recs[k + 1].1) <= 1
        })
        .map(|k| (recs[k].0, recs[k].1))
}

fn at(recs: &[Rec], t: i64) -> Rec {
    *recs.iter().find(|r| r.0 == t).expect("a step at that time")
}

fn square(out: &Path, s: &Settings, planet: &Net, pictures: bool, side: usize) -> String {
    let mut rep = String::new();
    let grid_pos: Vec<(usize, usize)> = (0..side * side).map(|i| (i % side, i / side)).collect();
    // A: the square itself.
    let setup = square_setup(side);
    let a = Sq::Square(Box::new(planet::tissue::hybrid::Hybrid::new(
        Tissue::new(setup, s),
        5_000,
    )));
    // B: the grid's flat sheet, rows wrapping, no turns (the port).
    let (gb, pb) = square_scene(
        s,
        Net::plane(side, side, true),
        grid_pos.clone(),
        false,
        side,
    );
    // C: the grid's flat sheet, free north and south sides.
    let (gc, pc) = square_scene(
        s,
        Net::plane(side, side, false),
        grid_pos.clone(),
        true,
        side,
    );
    // D: a piece of the planet of side × side cells in the middle of a
    // face.
    let cells: Vec<usize> = (0..side * side)
        .map(|k| {
            let (c, r) = (k % side, k / side);
            (FACE / 2 + side / 2 - 1 - r) * FACE + FACE / 2 - side / 2 + c
        })
        .collect();
    let key = |id: usize| (id % FACE, id / FACE);
    let piece = planet.piece(&cells, |kept, beyond| {
        let ((ki, kj), (bi, bj)) = (key(kept), key(beyond));
        if kj == bj && bi + 1 == ki {
            Outer::Trench
        } else if kj == bj && bi == ki + 1 {
            Outer::Held
        } else {
            Outer::Wall
        }
    });
    let (gd, pd) = square_scene(s, piece, grid_pos.clone(), true, side);
    let runs = [
        ("A square", a),
        (
            "B grid flat, rows wrap, no turns",
            Sq::Grid(Box::new(Hybrid::new(gb, 5_000)), pb),
        ),
        (
            "C grid flat, free sides",
            Sq::Grid(Box::new(Hybrid::new(gc, 5_000)), pc),
        ),
        (
            "D planet piece",
            Sq::Grid(Box::new(Hybrid::new(gd, 5_000)), pd),
        ),
    ];
    let mut results = Vec::new();
    let mut frames = Vec::new();
    for (name, run) in runs {
        let (recs, cost, g25, _) = run_square(s, run, name, side);
        let b = born(&recs, side);
        let r25 = at(&recs, 25_000);
        let r39 = at(&recs, 39_000);
        let _ = writeln!(
            rep,
            "{name}: ridge born {:?} (kyr, column); at 25 My ridge column {} ({} rows), block {:+.2} / {:+.2} mm a year (east / south); \
             at 39 My block {:+.2} / {:+.2}; {}",
            b,
            r25.1,
            r25.2,
            r25.3,
            r25.4,
            r39.3,
            r39.4,
            cost.line()
        );
        if let (true, Some(g)) = (pictures, &g25) {
            let pos = |i: usize| grid_pos[i];
            frames.push(globe_draw::sheet_frame(
                g,
                &pos,
                side,
                side,
                8,
                &format!("{name}, 25 My"),
            ));
        }
        results.push((b, r25, r39));
    }
    let cmp = |x: usize, y: usize, what: &str, rep: &mut String| {
        let ((bx, x25, _), (by, y25, _)) = (results[x], results[y]);
        let birth = match (bx, by) {
            (Some(p), Some(q)) => (p.0 - q.0).abs() <= 1_000 && p.1.abs_diff(q.1) <= 1,
            _ => false,
        };
        let speed = (x25.3 - y25.3).abs() <= 0.05 * x25.3.abs().max(y25.3.abs());
        let _ = writeln!(
            rep,
            "{what}: birth {:?} vs {:?} -> {}; block at 25 My {:+.2} vs {:+.2} ({:+.1} %) -> {}",
            bx,
            by,
            if birth { "pass" } else { "FAIL" },
            x25.3,
            y25.3,
            (y25.3 - x25.3) / x25.3.abs().max(1e-9) * 100.0,
            if speed { "pass" } else { "FAIL" }
        );
    };
    cmp(0, 1, "port (A square vs B grid flat)", &mut rep);
    cmp(2, 3, "square on the planet (C flat vs D planet)", &mut rep);
    cmp(0, 3, "for the record (A square vs D planet)", &mut rep);
    if pictures {
        let file = if side == 50 {
            "carre-sur-la-sphere-25ma.png".to_string()
        } else {
            format!("carre-sur-la-sphere-{side}-25ma.png")
        };
        save(&out.join(file), &frames);
    }
    rep
}

// --- The transport.

fn transport(out: &Path, s: &Settings, planet: Net, pictures: bool) -> String {
    let mut rep = String::new();
    let mut g = Globe::new(planet, Setup::default(), Scene::default(), s);
    g.primal_dual = !OLD_SOLVER.load(Ordering::Relaxed);
    let n = g.net.len();
    // The rotation's pole and a frame on its equator.
    let pole = unit([1.0, 2.0, 6.0]);
    let a = unit(cross(pole, [1.0, 0.0, 0.0]));
    let b = cross(pole, a);
    let um = 30_000.0;
    let omega = scale(pole, um);
    let lat = |x: F3| dot(x, pole).clamp(-1.0, 1.0).asin();
    let lon = |x: F3| dot(x, b).atan2(dot(x, a));
    let continent =
        |x: F3| lat(x).abs() <= 12.0_f64.to_radians() && lon(x).abs() <= 20.0_f64.to_radians();
    // Stripes of floor age along the motion, 300 km wide at the
    // rotation's equator, 10 My apart, 0 to 150 My.
    let stripe_rad = 300.0 / RADIUS_KM;
    let stripe = |x: F3| ((lon(x) + std::f64::consts::PI) / stripe_rad).floor();
    let age_of = |k: f64| 10.0 * (k.rem_euclid(16.0));
    for i in 0..n {
        let x = x3(&g, i);
        if continent(x) {
            g.set_continent(i);
        }
        g.set_age(i, age_of(stripe(x)) as i64);
    }
    g.start_ledger();
    g.scene.force = {
        let gg = &g;
        drag_forces(gg, s, &|i| cross(omega, x3(gg, i)))
    };
    let cont0: f64 = (0..n)
        .filter(|&i| g.continental(i))
        .map(|i| g.net.area_m2[i] as f64)
        .sum();
    let sphere_m2: f64 = g.net.area_m2.iter().map(|&v| v as f64).sum();
    let map = globe_draw::map_cells(&Sphere::new(), 720, 360);
    let mut frames = Vec::new();
    if pictures {
        frames.push(globe_draw::planet_frame(
            &g,
            &map,
            720,
            360,
            "transport 0 My",
        ));
    }
    let mut h = Hybrid::new(g, 5_000);
    let mut cost = Cost::default();
    let mut worst_err: i128 = 0;
    let mut lines = Vec::new();
    while h.t_kyr() < 200_000 {
        if FOLLOW.load(Ordering::Relaxed) {
            // The drive follows the continent: each cell's force the drag
            // of its class now at the rotation asked.
            let g = &h.globe;
            let f = drag_forces(g, s, &|i| cross(omega, x3(g, i)));
            h.globe.scene.force = f;
        }
        let clock = Instant::now();
        let cpu0 = cpu_s();
        let st = h.step(s, calm(), 1000);
        cost.add(st.evaluated, clock.elapsed().as_secs_f64() * 1000.0);
        if st.evaluated {
            // Each evaluation's work (why its cost rises over the run).
            println!(
                "# eval {} My: {} newton ({} cut), {} cg ({} solves at their noise, {} at their cap), converged {}, start {}‰ of tolerance, {} yielding, {} plates, {} clusters, vmax {} um/yr, {:.0} ms, cpu {:.1} s",
                h.t_kyr() / 1000,
                st.log.picard,
                st.log.cut,
                st.log.cg,
                st.log.cg_noise,
                st.log.cg_cap,
                st.log.converged,
                st.log.residual0,
                st.log.yielding,
                st.log.plates,
                st.log.clusters,
                st.log.vmax,
                clock.elapsed().as_secs_f64() * 1000.0,
                cpu_s() - cpu0
            );
        }
        worst_err = worst_err
            .max(st.log.area_err.abs())
            .max(st.log.ocean_err.abs())
            .max(st.log.cont_err.abs());
        let t = h.t_kyr();
        if t % 10_000 == 0 {
            println!("# transport {} My: {}", t / 1000, cost.line());
        }
        if t % 50_000 == 0 {
            let g = &h.globe;
            let turned = um * t as f64 / 1e6 / RADIUS_KM;
            // The continent against the first one turned exactly.
            let (mut wrong, mut now) = (0.0, 0.0);
            for i in 0..n {
                let x = x3(g, i);
                let back = turn(x, pole, -turned);
                let want = continent(back);
                let have = g.continental(i);
                if have != want {
                    wrong += g.net.area_m2[i] as f64;
                }
                if have {
                    now += g.net.area_m2[i] as f64;
                }
            }
            // The stripes: cells a third of a stripe from both its sides,
            // within 30° of the rotation's equator.
            let (mut checked, mut off, mut worst) = (0, 0, 0.0_f64);
            for i in 0..n {
                let back = turn(x3(g, i), pole, -turned);
                if lat(back).abs() > 30.0_f64.to_radians() || continent(back) {
                    continue;
                }
                let u = (lon(back) + std::f64::consts::PI) / stripe_rad;
                let f = u - u.floor();
                if !(1.0 / 3.0..=2.0 / 3.0).contains(&f) {
                    continue;
                }
                let want = age_of(u.floor()) + t as f64 / 1000.0;
                let have = g.agem[i] as f64 / g.area[i] as f64 / 1000.0;
                let d = (have - want).abs();
                worst = worst.max(d);
                checked += 1;
                if d > 2.5 {
                    off += 1;
                }
            }
            let l = &g.ledger;
            println!(
                "# transport {} My: state fingerprint {:016x}",
                t / 1000,
                fingerprint(g)
            );
            lines.push(format!(
                "{:3} My: turned {:.0} km; continent {:.4} of its first area, {:.2} % of it on the wrong side of the coast; \
                 stripes: {off} of {checked} middle cells more than 2.5 My off (worst {worst:.2} My); \
                 area made {:.2e}, lost to closing {:.2e} of the sphere; ledger error {worst_err}",
                t / 1000,
                turned * RADIUS_KM,
                now / cont0,
                wrong / cont0 * 100.0,
                l.area_new as f64 / sphere_m2,
                l.area_short as f64 / sphere_m2,
            ));
            if pictures {
                frames.push(globe_draw::planet_frame(
                    g,
                    &map,
                    720,
                    360,
                    &format!("transport {} My", t / 1000),
                ));
            }
        }
    }
    for l in &lines {
        let _ = writeln!(rep, "{l}");
    }
    let _ = writeln!(rep, "{}", cost.line());
    if pictures {
        let keep: Vec<_> = frames
            .into_iter()
            .enumerate()
            .filter(|(k, _)| *k != 3)
            .map(|(_, f)| f)
            .collect();
        save(&out.join("transport.png"), &keep);
    }
    rep
}

/// The square's scene laid on the flat sheet (C) and on the planet (D),
/// at the start: what differs between them, column by column.
fn square_look(s: &Settings, planet: &Net) -> String {
    let side = 50;
    let grid_pos: Vec<(usize, usize)> = (0..side * side).map(|i| (i % side, i / side)).collect();
    let (gc, _) = square_scene(
        s,
        Net::plane(side, side, false),
        grid_pos.clone(),
        true,
        side,
    );
    let cells: Vec<usize> = (0..side * side)
        .map(|k| (74 - k / side) * FACE + 25 + k % side)
        .collect();
    let key = |id: usize| (id % FACE, id / FACE);
    let piece = planet.piece(&cells, |kept, beyond| {
        let ((ki, kj), (bi, bj)) = (key(kept), key(beyond));
        if kj == bj && bi + 1 == ki {
            Outer::Trench
        } else if kj == bj && bi == ki + 1 {
            Outer::Held
        } else {
            Outer::Wall
        }
    });
    let (gd, _) = square_scene(s, piece, grid_pos.clone(), true, side);
    let mut rep = String::new();
    for (name, g) in [("C flat", &gc), ("D planet", &gd)] {
        let held = g
            .net
            .edges
            .iter()
            .filter(|e| e.outer == Outer::Held)
            .count();
        let trench: i64 = g.scene.trench.iter().map(|t| t.km).sum();
        let (pull, brake) = g.slab(s, 92);
        let _ = writeln!(
            rep,
            "{name}: {} cells, {} links, {} held edges, trench {} km in {} cells, slab of 92 km pulls {pull} brakes {brake}; area of a cell {} km²",
            g.net.len(),
            g.net.links.len(),
            held,
            trench,
            g.scene.trench.len(),
            g.net.area_m2[0] / 1_000_000
        );
        // Each column's east links (row 25): their length, face, strength.
        let mut cols = String::new();
        for c in [0, 1, 10, 25, 31, 32, 33, 40, 47, 48] {
            let i = 25 * side + c;
            let l = g.net.at[i]
                .iter()
                .map(|&l| l as usize)
                .find(|&l| {
                    let k = &g.net.links[l];
                    let o = if k.i as usize == i { k.j } else { k.i } as usize;
                    o == i + 1
                })
                .expect("an east link");
            let k = &g.net.links[l];
            let st = g.link_strength(l);
            let _ = write!(
                cols,
                " c{c}: {}/{} km, open {:.3e} slide {:.3e};",
                k.km, k.face_km, st.open as f64, st.slide as f64
            );
        }
        let _ = writeln!(rep, "  row 25 east links:{cols}");
        // The trench's pulls: their angles to the row's east-west line.
        let t0 = &g.scene.trench[0];
        let t25 = &g.scene.trench[25];
        let t49 = &g.scene.trench[49];
        let _ = writeln!(
            rep,
            "  trench into (ppm, cell frame) rows 0/25/49: {:?} {:?} {:?}; edges km {:?} {:?}",
            t0.into, t25.into, t49.into, t0.edges_km, t25.edges_km
        );
    }
    rep
}

/// What the shared loops of one step did: how many, the threads they
/// started, and the share of the step's time spent inside them (the rest
/// ran on one thread).
fn shared_line(what: &str, was: par::Shared, clock: Instant) {
    let ms = clock.elapsed().as_secs_f64() * 1000.0;
    let now = par::shared();
    let inside = (now.inside_ns - was.inside_ns) as f64 / 1e6;
    println!(
        "# shared {what}: {} loops, {} threads started, {} nested, {inside:.0} ms inside of {ms:.0} ms ({:.1} % one-thread)",
        now.loops - was.loops,
        now.spawned - was.spawned,
        now.nested - was.nested,
        100.0 * (ms - inside) / ms,
    );
}

/// What starting and joining threads costs, as the shared loops do it
/// (`--spawn-cost`): `reps` scopes of `t - 1` threads doing nothing.
fn spawn_cost() {
    for t in [2_usize, 4, 8, 12] {
        let reps = 2000_u32;
        let clock = Instant::now();
        for _ in 0..reps {
            std::thread::scope(|scope| {
                let handles: Vec<_> = (1..t)
                    .map(|_| scope.spawn(|| std::hint::black_box(0)))
                    .collect();
                for h in handles {
                    let _ = h.join();
                }
            });
        }
        let us = clock.elapsed().as_secs_f64() * 1e6 / f64::from(reps);
        println!(
            "# spawn cost: {t} threads, {us:.1} us a loop ({:.1} us a thread)",
            us / (t - 1) as f64
        );
    }
}
