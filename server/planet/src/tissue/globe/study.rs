//! Step 2b's case of the evaluation's solver: a small cap of the planet
//! (576 cells) driven against the rest, its rim weak. Before step 2b the
//! evaluation stopped on it with the whole patch turning as one, far from
//! the balance; the tests here hold the repair. The study's readings:
//! `cargo test --release -p planet --lib study -- --ignored --nocapture`.
#![allow(clippy::cast_precision_loss, reason = "a study's readings, printed")]

use super::*;
use crate::sphere::{FACE, Sphere};
use crate::tissue::{DAMAGE_FULL, Drive};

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
fn unit(a: F3) -> F3 {
    let n = dot(a, a).sqrt();
    a.map(|v| v / n)
}

fn calm() -> Drive {
    Drive {
        pull: false,
        angle_deg: 0,
    }
}

/// A small cap: a patch of `2 half` × `2 half` cells at a face's middle,
/// a disc of `rim` cells' radius driven to turn at +50 mm a year about an
/// axis 45° off its centre, the rest at −50 (the sphere probe's scene,
/// shrunk); the rim's band damaged and hot when `weak`.
pub(crate) struct Case {
    pub(crate) g: Globe,
    pub(crate) target: Vec<[i64; 2]>,
    pub(crate) inside: Vec<bool>,
    pub(crate) off: Vec<f64>,
    pub(crate) across: Vec<bool>,
}

pub(crate) fn small_cap(half: usize, rim_cells: f64, weak: bool) -> Case {
    let s = Settings::default();
    let whole = Net::sphere(&Sphere::new());
    let c0 = FACE / 2 - half;
    let cells: Vec<usize> = (0..2 * half)
        .flat_map(|j| (0..2 * half).map(move |i| (c0 + j) * FACE + c0 + i))
        .collect();
    let net = whole.piece(&cells, |_, _| Outer::Wall);
    let mut g = Globe::new(net, Setup::default(), Scene::default(), &s);
    let n = g.net.len();
    let centre = unit(
        (0..n)
            .map(|i| f3(g.net.x[i]))
            .fold([0.0; 3], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]),
    );
    let side = unit(cross(centre, [0.0, 0.0, 1.0]));
    let axis = unit([
        centre[0] + side[0],
        centre[1] + side[1],
        centre[2] + side[2],
    ]);
    let cell = CELL_KM as f64 / 6371.0;
    let rim = rim_cells * cell;
    let angle = |x: F3| dot(x, centre).clamp(-1.0, 1.0).acos();
    let inside: Vec<bool> = (0..n).map(|i| angle(f3(g.net.x[i])) < rim).collect();
    let off: Vec<f64> = (0..n)
        .map(|i| (angle(f3(g.net.x[i])) - rim) / cell)
        .collect();
    let r = axis.map(|v| (v * 50_000.0 * VS as f64) as i64);
    let target: Vec<[i64; 2]> = (0..n)
        .map(|i| {
            let w = if inside[i] { r } else { r.map(|v| -v) };
            g.net.rigid(i, w)
        })
        .collect();
    if weak {
        for i in 0..n {
            if off[i].abs() <= 1.0 {
                g.set_damage(i, DAMAGE_FULL);
                g.set_age(i, 0);
            }
        }
    }
    let k0 = g.coeffs(&s, calm());
    g.scene.force = (0..n)
        .map(|i| {
            let (_, f, _) = own_terms(k0.drag0[i], k0.lin[i], g.v0, target[i][0], target[i][1]);
            [f[0] / VS, f[1] / VS]
        })
        .collect();
    let across: Vec<bool> = g
        .net
        .links
        .iter()
        .map(|k| inside[k.i as usize] != inside[k.j as usize])
        .collect();
    Case {
        g,
        target,
        inside,
        off,
        across,
    }
}

impl Case {
    /// The inside's mean velocity along its target, over the target's
    /// speed (1: the cap turns as asked; −1: with the rest), and the
    /// outside's.
    pub(crate) fn share(&self) -> (f64, f64) {
        let mut a = [0.0; 2];
        let mut b = [0.0; 2];
        for i in 0..self.g.net.len() {
            if self.off[i].abs() <= 2.0 {
                continue;
            }
            let (v, t) = (self.g.v[i], self.target[i]);
            let x = (v[0] as f64 * t[0] as f64 + v[1] as f64 * t[1] as f64)
                / (t[0] as f64 * t[0] as f64 + t[1] as f64 * t[1] as f64);
            let q = usize::from(!self.inside[i]);
            a[q] += x;
            b[q] += 1.0;
        }
        (a[0] / b[0], a[1] / b[1])
    }

    /// Links that yield (by the modes), and the farthest from the rim,
    /// cells.
    pub(crate) fn yielding(&self, mode: &[Mode]) -> (usize, f64) {
        let mut c = 0;
        let mut far: f64 = 0.0;
        for (l, k) in self.g.net.links.iter().enumerate() {
            if mode[l] != Mode::Holds {
                c += 1;
                let o = f64::midpoint(self.off[k.i as usize], self.off[k.j as usize]);
                far = far.max(o.abs());
            }
        }
        (c, far)
    }
}

/// The energy and the largest residual over its tolerance at `v`.
fn state(g: &Globe, k: &Coeffs, rows: &[Row], v: &[[i64; 2]]) -> (i128, f64) {
    let (e, gr) = g.eval(k, k.vref, rows, v, None);
    let worst = (0..v.len())
        .map(|i| {
            let tol = (g.net.area_m2[i] / 1_000_000 * 200 * VS) as f64;
            gr[i][0].abs().max(gr[i][1].abs()) as f64 / tol
        })
        .fold(0.0, f64::max);
    (e, worst)
}

/// The tangent at the cells' velocities, and the rows of the last pass
/// (the turns read through the links that hold).
fn tangent_here(g: &Globe, k: &Coeffs, mode: &[Mode]) -> (Tangents, Vec<Row>) {
    let (n, m) = (g.net.len(), g.net.links.len());
    let all = vec![true; m];
    let through: Vec<bool> = (0..m).map(|l| mode[l] == Mode::Holds).collect();
    let spins = g.spins(&through);
    let rows = g.rows(&spins, &all);
    let mut t = Tangents::new(n, m, false);
    t.picard = false;
    g.eval(k, k.vref, &rows, &g.v, Some(&mut t));
    (t, rows)
}

#[test]
fn a_small_cap_slides_on_its_weak_rim() {
    let s = Settings::default();
    let mut c = small_cap(12, 7.0, true);
    let k = c.g.coeffs(&s, calm());
    let mut log = Log::default();
    let (mode, _) = c.g.evaluate(&k, &mut log);
    let (ins, outs) = c.share();
    let (_, far) = c.yielding(&mode);
    // The cap turns the way it is driven, the rest too; the rim slides
    // and nothing yields farther than two cells from it.
    assert!(log.converged, "{log:?}");
    assert!(ins > 0.3 && outs > 0.7, "{ins} {outs}");
    assert!(far <= 2.0, "{far}");
    // The answer is a better balance than the driven motion itself.
    let (_, rows) = tangent_here(&c.g, &k, &mode);
    let (e1, _) = state(&c.g, &k, &rows, &c.g.v.clone());
    let (e2, _) = state(&c.g, &k, &rows, &c.target);
    assert!(e1 < e2, "{e1} {e2}");
}

#[test]
fn the_preconditioner_is_positive_where_the_rim_yields() {
    // At the balance of the weak rim, cells cut off from every holding
    // link are nodes of the coarse levels: their blocks must stay exact
    // (step 2b found them singular to rounding) and the smoothers must
    // converge, so that the V-cycle is a positive operator.
    let s = Settings::default();
    let mut c = small_cap(12, 7.0, true);
    let k = c.g.coeffs(&s, calm());
    let mut log = Log::default();
    let (mode, _) = c.g.evaluate(&k, &mut log);
    let (t, rows) = tangent_here(&c.g, &k, &mode);
    let pre = Fine::new(&c.g, &t, &rows);
    let n = c.g.net.len();
    for seed in 0..6_u64 {
        let r: Vec<[i64; 2]> = (0..n)
            .map(|i| {
                [0, 1].map(|a| {
                    (crate::hash(&[seed, i as u64, a]) % 2_000_001) as i64 * 1_000_000
                        - 1_000_000_000_000
                })
            })
            .collect();
        let z = pre.vcycle(&r);
        let rz: i128 = (0..n)
            .map(|i| {
                i128::from(r[i][0]) * i128::from(z[i][0])
                    + i128::from(r[i][1]) * i128::from(z[i][1])
            })
            .sum();
        assert!(rz > 0, "seed {seed}: {rz}");
    }
    assert!(
        pre.omega > 0 && pre.omega < 2 * levels::PPM,
        "{}",
        pre.omega
    );
}

#[test]
#[ignore = "a study, run by hand"]
fn study_small_cap() {
    let s = Settings::default();
    for weak in [true, false] {
        let mut c = small_cap(12, 7.0, weak);
        let m = c.g.net.links.len();
        let k = c.g.coeffs(&s, calm());
        let mut log = Log::default();
        let (mode, _) = c.g.evaluate(&k, &mut log);
        let (y, far) = c.yielding(&mode);
        let (ins, outs) = c.share();
        let print = crate::hash(
            &c.g.v
                .iter()
                .flatten()
                .map(|&a| a as u64)
                .collect::<Vec<_>>(),
        );
        let (_, rows) = tangent_here(&c.g, &k, &mode);
        let (e1, r1) = state(&c.g, &k, &rows, &c.g.v.clone());
        let (e2, _) = state(&c.g, &k, &rows, &c.target);
        println!(
            "weak rim {weak}: newton {} cg {} converged {}; inside {ins:.3} of its target, outside {outs:.3}; \
             {y} links yield, farthest {far:.1} cells; E {e1:.5e} (residual {r1:.1} × tol) against E(target) {e2:.5e}; \
             velocities' hash {print:016x}",
            log.picard, log.cg, log.converged
        );
        // The turns read through every link but those across the rim.
        let through: Vec<bool> = (0..m).map(|l| !c.across[l]).collect();
        let spins = c.g.spins(&through);
        let rows = c.g.rows(&spins, &vec![true; m]);
        let mut c2 = small_cap(12, 7.0, weak);
        let mut log = Log::default();
        c2.g.balance(&k, &rows, &mut log);
        let (ins, outs) = c2.share();
        let (e3, _) = state(&c2.g, &k, &rows, &c2.g.v.clone());
        println!(
            "  turns not read across the rim: newton {} cg {}; inside {ins:.3}, outside {outs:.3}; E {e3:.5e}",
            log.picard, log.cg
        );
    }
}

#[test]
#[ignore = "a study, run by hand"]
fn study_vcycle_symmetry() {
    let s = Settings::default();
    for weak in [false, true] {
        let mut c = small_cap(12, 7.0, weak);
        let k = c.g.coeffs(&s, calm());
        let mut log = Log::default();
        let (mode, _) = c.g.evaluate(&k, &mut log);
        let (t, rows) = tangent_here(&c.g, &k, &mode);
        let pre = Fine::new(&c.g, &t, &rows);
        let n = c.g.net.len();
        let vec = |seed: u64| -> Vec<[i64; 2]> {
            (0..n)
                .map(|i| {
                    [0, 1]
                        .map(|a| (crate::hash(&[seed, i as u64, a]) % 2_000_001) as i64 - 1_000_000)
                })
                .collect()
        };
        let dot = |a: &[[i64; 2]], b: &[[i64; 2]]| -> f64 {
            (0..n)
                .map(|i| a[i][0] as f64 * b[i][0] as f64 + a[i][1] as f64 * b[i][1] as f64)
                .sum()
        };
        let (a, b) = (vec(1), vec(2));
        let (ma, mb) = (pre.vcycle(&a), pre.vcycle(&b));
        let ab: Vec<[i64; 2]> = (0..n)
            .map(|i| [a[i][0] + b[i][0], a[i][1] + b[i][1]])
            .collect();
        let mab = pre.vcycle(&ab);
        let lin = (0..n)
            .map(|i| {
                ((mab[i][0] - ma[i][0] - mb[i][0]).abs())
                    .max((mab[i][1] - ma[i][1] - mb[i][1]).abs())
            })
            .max()
            .unwrap();
        let big = ma.iter().flatten().map(|v| v.abs()).max().unwrap();
        let (x, y) = (dot(&a, &mb), dot(&b, &ma));
        // And the operator itself.
        let (ha, hb) = (Globe::hess(&t, &rows, &a), Globe::hess(&t, &rows, &b));
        let (hx, hy) = (dot(&a, &hb), dot(&b, &ha));
        println!(
            "weak {weak}: a·Mb {x:.6e} b·Ma {y:.6e} (asymmetry {:.2e}); linearity {lin} of {big}; a·Hb {hx:.6e} b·Ha {hy:.6e} (asymmetry {:.2e}); omega {}",
            (x - y).abs() / x.abs(),
            (hx - hy).abs() / hx.abs(),
            pre.omega
        );
    }
}

#[test]
#[ignore = "a study, run by hand"]
fn study_continuation() {
    // Step 2c: the balance by continuation on `vref` (three tenfolds
    // under first) against Newton's method at once, on the weak rim.
    let s = Settings::default();
    for decades in [0, 3] {
        let mut c = small_cap(12, 7.0, true);
        let m = c.g.net.links.len();
        let k = c.g.coeffs(&s, calm());
        let through: Vec<bool> = (0..m).map(|l| c.g.joined(l)).collect();
        let spins = c.g.spins(&through);
        let rows = c.g.rows(&spins, &vec![true; m]);
        let mut log = Log::default();
        let stages = c.g.continued(&k, &rows, &mut log, decades);
        let (ins, outs) = c.share();
        let (e, r) = state(&c.g, &k, &rows, &c.g.v.clone());
        println!(
            "{decades} tenfolds under: stages (vref µm a year, newton, converged) {stages:?}; \
             cg {}; inside {ins:.3}, outside {outs:.3}; E {e:.5e} (residual {r:.1} × tol)",
            log.cg
        );
    }
}

#[test]
fn the_dual_tangent_is_picards_at_zero_and_newtons_at_the_force() {
    // A yielding link of the small cap's rim: with its force carried as
    // zero, the stress–velocity tangent is Picard's secant; with the
    // force of its velocities, Newton's own tangent (to rounding).
    let s = Settings::default();
    let mut c = small_cap(12, 7.0, true);
    let k = c.g.coeffs(&s, calm());
    let mut log = Log::default();
    let (mode, _) = c.g.evaluate(&k, &mut log);
    let (_, rows) = tangent_here(&c.g, &k, &mode);
    let mut seen = 0;
    for (l, row) in rows.iter().enumerate() {
        let (dn, ds) = row.at(&c.g.v);
        let r = respond(k.kl[l], &k.st[l], dn, ds, k.vref);
        if !r.yields {
            assert!(dual_tangent(k.kl[l], &k.st[l], dn, ds, k.vref, [r.fo, r.fs]).is_none());
            continue;
        }
        seen += 1;
        let zero = dual_tangent(k.kl[l], &k.st[l], dn, ds, k.vref, [0, 0]).unwrap();
        assert_eq!(zero, r.secant, "link {l}");
        let at = dual_tangent(k.kl[l], &k.st[l], dn, ds, k.vref, [r.fo, r.fs]).unwrap();
        let scale = r.t[0].abs().max(r.t[1].abs()).max(1);
        for e in 0..3 {
            assert!(
                (at[e] - r.t[e]).abs() <= 2 + scale / 1000,
                "link {l}: {at:?} against {:?}",
                r.t
            );
        }
        // Positive whatever the force carried (|a| ≤ 1).
        let wild = dual_tangent(
            k.kl[l],
            &k.st[l],
            dn,
            ds,
            k.vref,
            [-r.fs.saturating_mul(50), r.fo.saturating_mul(70)],
        )
        .unwrap()
        .map(i128::from);
        assert!(wild[0] > 0 && wild[1] > 0, "{wild:?}");
        assert!(wild[0] * wild[1] >= wild[2] * wild[2], "{wild:?}");
    }
    assert!(seen > 20, "{seen}");
}

#[test]
#[ignore = "a study, run by hand"]
fn study_primal_dual() {
    // Step 2d: the stress–velocity Newton method against step 2b's, on
    // the small cap, weak rim and intact.
    let s = Settings::default();
    for weak in [true, false] {
        for pd in [false, true] {
            let mut c = small_cap(12, 7.0, weak);
            c.g.primal_dual = pd;
            let m = c.g.net.links.len();
            let k = c.g.coeffs(&s, calm());
            let clock = std::time::Instant::now();
            let mut log = Log::default();
            let (mode, _) = c.g.evaluate(&k, &mut log);
            let ms = clock.elapsed().as_secs_f64() * 1000.0;
            let (y, far) = c.yielding(&mode);
            let (ins, outs) = c.share();
            let (_, rows) = tangent_here(&c.g, &k, &mode);
            let (e, r) = state(&c.g, &k, &rows, &c.g.v.clone());
            // One balance on fixed rows, the turns read through every link
            // but those across the rim (one pass: the Newton steps alone).
            let through: Vec<bool> = (0..m).map(|l| !c.across[l]).collect();
            let mut c2 = small_cap(12, 7.0, weak);
            c2.g.primal_dual = pd;
            let spins = c2.g.spins(&through);
            let rows2 = c2.g.rows(&spins, &vec![true; m]);
            let mut log2 = Log::default();
            c2.g.balance(&k, &rows2, &mut log2);
            let (ins2, _) = c2.share();
            println!(
                "weak {weak} {}: evaluation newton {} (cut {}) cg {} converged {} {ms:.0} ms; inside {ins:.4} outside {outs:.4}; \
                 {y} links yield, farthest {far:.1}; E {e:.6e} residual {r:.2} × tol | one balance: newton {} cut {} cg {} converged {} inside {ins2:.4}",
                if pd { "primal-dual" } else { "2b" },
                log.picard,
                log.cut,
                log.cg,
                log.converged,
                log2.picard,
                log2.cut,
                log2.cg,
                log2.converged
            );
        }
    }
}
