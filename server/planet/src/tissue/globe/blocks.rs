//! The hybrid on any grid: between evaluations each plate moves as a
//! rigid block, three unknowns (a rotation about the planet's centre, or
//! on the flat sheet a translation and a turn), the plates' own drag and
//! forces summed cell by cell (a rotating plate's cells move at different
//! speeds) and only the links between plates weighed by the law; every
//! `every_kyr`, an evaluation on every cell ([`Globe::evaluate`]). The
//! square's hybrid ([`super::super::hybrid`]) with rotations.

use super::levels::{B3, Inv, Key, Ladder, RLevel, pcg};
use super::net::GS;
use super::{Coeffs, Globe, Row, find, par};
use crate::history::Settings;
use crate::tissue::{Drive, Log, Mode, SETTLED_UM, VS, isqrt2, own_terms, respond};

/// At most this many Newton steps of the plates' balance.
const RIGID_NEWTON_MAX: usize = 60;

/// A link's row on the plates it reads: each plate's 2 × 3 block.
type Js = Vec<(u32, [[i128; 3]; 2])>;

/// The plates' balance of a step.
struct Plates<'a> {
    g: &'a Globe,
    k: &'a Coeffs,
    plate: &'a [u32],
    m: usize,
    basis: Vec<[[i64; 3]; 2]>,
    /// The links between plates: the link, and its row's 2 × 3 blocks on
    /// each plate it reads (× GS).
    links: Vec<(usize, Js)>,
    /// Each plate's place in the multigrid, its cells, and for a plate of
    /// one cell the direction its motion does not move it (its turn about
    /// itself), held at nothing by a small stiffness.
    at: Vec<Key>,
    cells: Vec<i64>,
    null: Vec<Option<[i128; 3]>>,
}

/// A plate's sums over its cells: a vector and a 3 × 3 block.
type Acc = ([i128; 3], B3);

/// `a += b` for [`Acc`].
fn add_acc(a: &mut Acc, b: &Acc) {
    for q in 0..3 {
        a.0[q] += b.0[q];
    }
    for q in 0..9 {
        a.1[q] += b.1[q];
    }
}

/// `Pᵀ x / GS` for a cell's prolongation `P` (2 × 3, × GS).
fn pt(p: &[[i64; 3]; 2], x: [i64; 2]) -> [i128; 3] {
    [0, 1, 2].map(|q| {
        (i128::from(p[0][q]) * i128::from(x[0]) + i128::from(p[1][q]) * i128::from(x[1]))
            / i128::from(GS)
    })
}

/// `P w / GS`.
fn pw(p: &[[i64; 3]; 2], w: [i128; 3]) -> [i64; 2] {
    [0, 1]
        .map(|a| ((0..3).map(|q| i128::from(p[a][q]) * w[q]).sum::<i128>() / i128::from(GS)) as i64)
}

impl<'a> Plates<'a> {
    fn new(g: &'a Globe, k: &'a Coeffs, plate: &'a [u32], m: usize, rows: &[Row]) -> Self {
        let n = g.net.len();
        let basis: Vec<[[i64; 3]; 2]> = par::map(n, |i| g.rigid_basis(i));
        let mut at = vec![(0_u8, u32::MAX, 0_u32, 0_u32); m];
        let mut cells = vec![0_i64; m];
        let mut first = vec![usize::MAX; m];
        for i in 0..n {
            let p = plate[i] as usize;
            cells[p] += 1;
            if first[p] == usize::MAX {
                first[p] = i;
                let (f, a, b) = g.net.key[i];
                at[p] = (f, u32::from(a), u32::from(b), p as u32);
            }
        }
        let null = (0..m)
            .map(|p| {
                if cells[p] != 1 {
                    return None;
                }
                let b = basis[first[p]];
                // The direction both rows of P miss: their cross product.
                let (r, s) = (b[0].map(i128::from), b[1].map(i128::from));
                let c = [
                    r[1] * s[2] - r[2] * s[1],
                    r[2] * s[0] - r[0] * s[2],
                    r[0] * s[1] - r[1] * s[0],
                ];
                let big = c.iter().map(|v| v.abs()).max().unwrap_or(1).max(1);
                Some(c.map(|v| v * i128::from(GS) / big))
            })
            .collect();
        let (_, parts) = par::each(
            g.net.links.len(),
            || (),
            |(), range| {
                let mut links = Vec::new();
                for l in range {
                    let kk = &g.net.links[l];
                    if plate[kk.i as usize] == plate[kk.j as usize] {
                        continue;
                    }
                    let mut js: Vec<(u32, [[i128; 3]; 2])> = Vec::new();
                    for (c, [rn, rs]) in rows[l].blocks() {
                        let p = basis[c as usize];
                        let mut j = [[0_i128; 3]; 2];
                        for q in 0..3 {
                            j[0][q] = (i128::from(rn[0]) * i128::from(p[0][q])
                                + i128::from(rn[1]) * i128::from(p[1][q]))
                                >> super::FX;
                            j[1][q] = (i128::from(rs[0]) * i128::from(p[0][q])
                                + i128::from(rs[1]) * i128::from(p[1][q]))
                                >> super::FX;
                        }
                        let a = plate[c as usize];
                        match js.iter_mut().find(|x| x.0 == a) {
                            Some(x) => {
                                for r in 0..2 {
                                    for q in 0..3 {
                                        x.1[r][q] += j[r][q];
                                    }
                                }
                            }
                            None => js.push((a, j)),
                        }
                    }
                    links.push((l, js));
                }
                links
            },
        );
        let links: Vec<(usize, Js)> = parts.into_iter().flatten().collect();
        Self {
            g,
            k,
            plate,
            m,
            basis,
            links,
            at,
            cells,
            null,
        }
    }

    /// A link's deformation at the plates' motions `w` (VS units).
    fn jump(js: &[(u32, [[i128; 3]; 2])], w: &[[i128; 3]]) -> (i64, i64) {
        let mut d = [0_i128; 2];
        for (p, j) in js {
            let o = w[*p as usize];
            for r in 0..2 {
                d[r] += (0..3).map(|q| j[r][q] * o[q]).sum::<i128>();
            }
        }
        (
            (d[0] / i128::from(GS)) as i64,
            (d[1] / i128::from(GS)) as i64,
        )
    }

    /// What is left unbalanced on each plate at motions `w`, and if asked
    /// the tangent (secant for Picard's steps) as a level of rigid
    /// motions.
    fn gradient(&self, w: &[[i128; 3]], tangent: Option<bool>) -> (Vec<[i128; 3]>, Option<RLevel>) {
        let (g, k, m) = (self.g, self.k, self.m);
        // The cells' own terms on their plates, chunk by chunk on the
        // threads (integer sums).
        let own = par::scatter(m, g.net.len(), add_acc, |acc: &mut [Acc], range| {
            for i in range {
                let p = self.plate[i] as usize;
                let b = &self.basis[i];
                let v = pw(b, w[p]);
                let (_, f, h) = own_terms(k.drag0[i], k.lin[i], g.v0, v[0], v[1]);
                let r = pt(b, [f[0] - k.b[i][0], f[1] - k.b[i][1]]);
                let (grad, diag) = &mut acc[p];
                for q in 0..3 {
                    grad[q] += r[q];
                }
                if tangent.is_some() {
                    let [a, bb, c] = h.map(i128::from);
                    for r in 0..3 {
                        let (p0, p1) = (i128::from(b[0][r]), i128::from(b[1][r]));
                        let x = (p0 * a + p1 * c) / i128::from(GS);
                        let y = (p0 * c + p1 * bb) / i128::from(GS);
                        for s in 0..3 {
                            diag[r * 3 + s] += (x * i128::from(b[0][s]) + y * i128::from(b[1][s]))
                                / i128::from(GS);
                        }
                    }
                }
            }
        });
        let mut grad: Vec<[i128; 3]> = own.iter().map(|a| a.0).collect();
        let mut diag: Vec<B3> = own.iter().map(|a| a.1).collect();
        // A lone cell's turn about itself: a small stiffness holds it at
        // nothing (its motion does not see it).
        for p in 0..m {
            if let Some(nv) = self.null[p] {
                let s = i128::from(k.drag0.iter().copied().max().unwrap_or(1)) >> 4;
                let along = (0..3).map(|q| nv[q] * w[p][q]).sum::<i128>() / i128::from(GS);
                for q in 0..3 {
                    grad[p][q] += s * along * nv[q] / i128::from(GS);
                    for r in 0..3 {
                        diag[p][q * 3 + r] += s * nv[q] / i128::from(GS) * nv[r] / i128::from(GS);
                    }
                }
            }
        }
        let mut off: Vec<(u32, u32, B3)> = Vec::new();
        let mut glue: Vec<usize> = (0..m).collect();
        let mut at: par::FxMap<(u32, u32), usize> = par::FxMap::default();
        for (l, js) in &self.links {
            let (dn, ds) = Self::jump(js, w);
            let r = respond(k.kl[*l], &k.st[*l], dn, ds, k.vref);
            for (p, j) in js {
                for q in 0..3 {
                    grad[*p as usize][q] +=
                        (j[0][q] * i128::from(r.fo) + j[1][q] * i128::from(r.fs)) / i128::from(GS);
                }
            }
            if let Some(picard) = tangent {
                let [tn, ts, tc] = (if picard { r.secant } else { r.t }).map(i128::from);
                for x in 0..js.len() {
                    for y in x..js.len() {
                        let ((a, ja), (b, jb)) = (js[x], js[y]);
                        let mut blk = [0_i128; 9];
                        for rr in 0..3 {
                            let xx = (ja[0][rr] * tn + ja[1][rr] * tc) / i128::from(GS);
                            let yy = (ja[0][rr] * tc + ja[1][rr] * ts) / i128::from(GS);
                            for s in 0..3 {
                                blk[rr * 3 + s] = (xx * jb[0][s] + yy * jb[1][s]) / i128::from(GS);
                            }
                        }
                        if a == b {
                            for rr in 0..3 {
                                for s in 0..3 {
                                    diag[a as usize][rr * 3 + s] += if x == y {
                                        blk[rr * 3 + s]
                                    } else {
                                        blk[rr * 3 + s] + blk[s * 3 + rr]
                                    };
                                }
                            }
                        } else {
                            let (lo, hi, bb) = if a < b {
                                (a, b, blk)
                            } else {
                                (b, a, super::levels::transpose(&blk))
                            };
                            let e = *at.entry((lo, hi)).or_insert_with(|| {
                                off.push((lo, hi, [0; 9]));
                                off.len() - 1
                            });
                            for q in 0..9 {
                                off[e].2[q] += bb[q];
                            }
                        }
                    }
                }
                // Strong links (an eighth of a holding one) glue the
                // plates of the coarse level, as the square's.
                if tn + ts >= i128::from(g.k / 8) && js.len() >= 2 {
                    let (a, b) = (
                        find(&mut glue, js[0].0 as usize),
                        find(&mut glue, js[1].0 as usize),
                    );
                    glue[a.max(b)] = a.min(b);
                }
            }
        }
        let level = tangent.map(|_| {
            let key = (0..m)
                .map(|p| {
                    let (f, a, b, _) = self.at[p];
                    (f, a, b, find(&mut glue, p) as u32)
                })
                .collect();
            RLevel::new(diag, off, key)
        });
        (grad, level)
    }

    /// The plates' motions: the tissue's balance restricted to rigid
    /// motions of each plate, from `w`. Its Newton and conjugate-gradient
    /// steps.
    fn solve(&self, mut w: Vec<[i128; 3]>) -> (Vec<[i128; 3]>, usize, usize) {
        /// The line search's unit step, in its fixed point.
        const ONE: i64 = 1 << 20;
        let m = self.m;
        let g = self.g;
        let tol: Vec<i128> = self
            .cells
            .iter()
            .map(|&c| i128::from(c) * 8_464 * 200 * i128::from(VS))
            .collect();
        let (mut newton, mut cgs, mut full) = (0, 0, 0);
        let along = |gr: &[[i128; 3]], d: &[[i128; 3]]| -> i128 {
            (0..m)
                .map(|p| (0..3).map(|q| (gr[p][q] >> 16) * d[p][q]).sum::<i128>())
                .sum()
        };
        // Picard's (Kačanov's) secant steps first, Newton's after two full
        // ones; a Newton step cut to less than half goes back to Picard's.
        // Only Newton's decrement says the balance is found (as the
        // evaluation's, [`Globe::balance`]).
        let mut use_newton = false;
        for it in 0..RIGID_NEWTON_MAX {
            newton = it + 1;
            let picard = !use_newton && full < 2 && g.setup.viscous_mm > 0;
            let (gr, level) = self.gradient(&w, Some(picard));
            if (0..m).all(|p| gr[p].iter().all(|x| x.abs() <= tol[p])) {
                break;
            }
            let level = level.expect("asked");
            let mg = Ladder::new(level);
            // The step solved in a finer fixed point than the motions
            // (as the evaluation's): the residual raised by 2^sh to some
            // 2^60, the step back in 2^-sh quanta.
            let top = gr
                .iter()
                .flatten()
                .map(|x| x.unsigned_abs())
                .max()
                .unwrap_or(0);
            let sh = 60_u32.saturating_sub(128 - top.leading_zeros()).min(30);
            let r: Vec<[i128; 3]> = gr.iter().map(|x| x.map(|v| -v << sh)).collect();
            let (mut d, its) = pcg(&mg, &r, 50_000, 400);
            cgs += its;
            if along(&gr, &d) >= 0 {
                d = mg.vcycle(0, &r);
                if along(&gr, &d) >= 0 {
                    break;
                }
            }
            let s0 = along(&gr, &d) >> sh;
            // The Newton decrement against every cell off by a quarter of
            // [`SETTLED_UM`] against its own drag (Boyd and Vandenberghe
            // 2004, § 9.5.1), in `along`'s scale (2^-16).
            let enough = par::total(g.net.len(), |i| {
                let p = self.plate[i] as usize;
                let v = pw(&self.basis[i], w[p]);
                let (_, _, h) = own_terms(self.k.drag0[i], self.k.lin[i], g.v0, v[0], v[1]);
                i128::from(h[0].max(h[1])).max(1) * i128::from(SETTLED_UM * VS / 4).pow(2) / 2
            }) >> 16;
            if -s0 <= 2 * enough {
                if !picard {
                    break;
                }
                use_newton = true;
            }
            // The step along d to a slope a tenth of the start's (strong
            // Wolfe, c₂ = 0.1; Nocedal and Wright 2006, § 3.1): bracketed,
            // then regula falsi (Illinois), each guess a sixteenth of the
            // bracket from its ends; no cap, no forced step.
            let mut tw = w.clone();
            let slope = |a: i64, tw: &mut Vec<[i128; 3]>| -> i128 {
                for p in 0..m {
                    for q in 0..3 {
                        tw[p][q] = w[p][q] + ((d[p][q] * i128::from(a)) >> (20 + sh));
                    }
                }
                let (g1, _) = self.gradient(tw, None);
                along(&g1, &d) >> sh
            };
            let flat = |x: i128| x.abs() <= s0.abs() / 10;
            let (mut lo, mut s_lo, mut hi, mut s_hi) = (0_i64, s0, 0_i64, 0_i128);
            let s1 = slope(ONE, &mut tw);
            if s1 <= 0 {
                (lo, s_lo) = (ONE, s1);
                let mut a = 2 * ONE;
                while !flat(s_lo) && a <= 64 * ONE {
                    let sa = slope(a, &mut tw);
                    if sa <= 0 {
                        (lo, s_lo) = (a, sa);
                        a *= 2;
                    } else {
                        (hi, s_hi) = (a, sa);
                        break;
                    }
                }
            } else {
                (hi, s_hi) = (ONE, s1);
                let mut a = ONE / 2;
                while a > 0 {
                    let sa = slope(a, &mut tw);
                    if sa <= 0 {
                        (lo, s_lo) = (a, sa);
                        break;
                    }
                    (hi, s_hi) = (a, sa);
                    a /= 2;
                }
            }
            let (mut cuts, mut kept) = (0, 0_i32);
            while hi > 0 && !flat(s_lo) && cuts < 8 {
                let span = hi - lo;
                if span < 2 {
                    break;
                }
                let guess = i128::from(lo) + i128::from(span) * (-s_lo) / (s_hi - s_lo).max(1);
                let a = (guess as i64).clamp(lo + (span / 16).max(1), hi - (span / 16).max(1));
                let sa = slope(a, &mut tw);
                if sa <= 0 {
                    (lo, s_lo) = (a, sa);
                    kept = if kept > 0 { kept + 1 } else { 1 };
                    if kept >= 2 {
                        s_hi /= 2;
                    }
                } else {
                    (hi, s_hi) = (a, sa);
                    kept = if kept < 0 { kept - 1 } else { -1 };
                    if kept <= -2 {
                        s_lo /= 2;
                    }
                }
                cuts += 1;
            }
            if lo == 0 {
                break;
            }
            for p in 0..m {
                for q in 0..3 {
                    tw[p][q] = w[p][q] + ((d[p][q] * i128::from(lo)) >> (20 + sh));
                }
            }
            full = if lo >= ONE { full + 1 } else { 0 };
            if !picard && lo < ONE / 2 {
                use_newton = false;
            }
            w = tw;
        }
        (w, newton, cgs)
    }

    /// Each plate's rigid motion nearest its cells' velocities (least
    /// squares).
    fn fit(&self) -> Vec<[i128; 3]> {
        let acc = par::scatter(
            self.m,
            self.g.net.len(),
            add_acc,
            |acc: &mut [Acc], range| {
                for i in range {
                    let p = self.plate[i] as usize;
                    let b = &self.basis[i];
                    let r = pt(b, self.g.v[i]);
                    let (rhs, mm) = &mut acc[p];
                    for q in 0..3 {
                        rhs[q] += r[q];
                        for s in 0..3 {
                            mm[q * 3 + s] += (i128::from(b[0][q]) * i128::from(b[0][s])
                                + i128::from(b[1][q]) * i128::from(b[1][s]))
                                / i128::from(GS);
                        }
                    }
                }
            },
        );
        acc.iter()
            .map(|(rhs, mm)| Inv::new(mm).solve(rhs.map(|v| v * i128::from(GS))))
            .collect()
    }
}

/// The numbers of a hybrid step, beyond the tissue's.
#[derive(Debug, Clone, Default)]
pub struct Step {
    /// The tissue's numbers.
    pub log: Log,
    /// Whether the stress was evaluated on every cell at this step.
    pub evaluated: bool,
    /// Plates after the step, links between them, links yielding inside
    /// a plate (carried from the last evaluation).
    pub moving: usize,
    /// See [`Step::moving`].
    pub boundary: usize,
    /// See [`Step::moving`].
    pub inner: usize,
    /// The plates' balance: Newton and conjugate-gradient steps.
    pub rigid_newton: usize,
    /// See [`Step::rigid_newton`].
    pub rigid_cg: usize,
}

/// The tissue on a grid, moved by blocks and evaluated every `every_kyr`
/// (0: at every step, the whole tissue).
#[derive(Debug, Clone)]
pub struct Hybrid {
    /// The cells, links and ledgers.
    pub globe: Globe,
    /// Thousands of years between two evaluations.
    pub every_kyr: i64,
    next_kyr: i64,
    /// The links that yielded inside a plate at the last evaluation: their
    /// mode and deformation.
    inner: Vec<(Mode, [i64; 2])>,
    /// Each plate's motion at the last block step (for the readouts).
    pub omega: Vec<[i64; 3]>,
}

impl Hybrid {
    /// A grid evaluated at once, then every `every_kyr`.
    #[must_use]
    pub fn new(globe: Globe, every_kyr: i64) -> Self {
        let m = globe.net.links.len();
        Self {
            globe,
            every_kyr: every_kyr.max(0),
            next_kyr: 0,
            inner: vec![(Mode::Holds, [0; 2]); m],
            omega: Vec::new(),
        }
    }

    /// One step: an evaluation when it is due, else the blocks' motion;
    /// then the links' modes and damage, the matter's flux and the healing.
    pub fn step(&mut self, s: &Settings, drive: Drive, dt_cap_kyr: i64) -> Step {
        let n = self.globe.net.len();
        let m = self.globe.net.links.len();
        let mut out = Step::default();
        let k = self.globe.coeffs(s, drive);
        // A trench that moved a cell asks for the balance at once: its
        // interface is a new link, which the plates of the last balance
        // do not know (step 4).
        let evaluate = self.globe.t_kyr >= self.next_kyr || self.globe.trenches.hopped > 0;
        let (plate, np) = self.globe.plates();
        let g = &mut self.globe;
        let (mode, jump) = if evaluate {
            out.evaluated = true;
            self.next_kyr = g.t_kyr + self.every_kyr.max(1);
            g.evaluate(&k, &mut out.log)
        } else {
            let through: Vec<bool> = (0..m).map(|l| g.joined(l)).collect();
            let spins = g.spins(&through);
            let between: Vec<bool> = g
                .net
                .links
                .iter()
                .map(|kk| plate[kk.i as usize] != plate[kk.j as usize])
                .collect();
            let rows = g.rows(&spins, &between);
            let w = {
                let plates = Plates::new(g, &k, &plate, np, &rows);
                let warm = plates.fit();
                let (w, newton, cg) = plates.solve(warm);
                out.rigid_newton = newton;
                out.rigid_cg = cg;
                w
            };
            let basis: Vec<[[i64; 3]; 2]> = par::map(n, |i| g.rigid_basis(i));
            par::for_each(&mut g.v, |i, v| *v = pw(&basis[i], w[plate[i] as usize]));
            self.omega = w.iter().map(|x| x.map(|v| v as i64)).collect();
            let (mut mode, mut jump) = g.modes(&k, &rows, &between);
            for l in 0..m {
                if !between[l] && !through[l] {
                    (mode[l], jump[l]) = self.inner[l];
                }
            }
            (mode, jump)
        };
        g.hinges(&k);
        let mut log = std::mem::take(&mut out.log);
        let dt = g.dt_for(dt_cap_kyr, &mut log);
        let mut inc = vec![0_i64; n];
        for (l, kk) in g.net.links.iter().enumerate() {
            // A slab's interface is weak as a slab's, not by its cells'
            // damage: its slip damages neither plate (step 4).
            if mode[l] != Mode::Holds && !g.on_slab[l] {
                let slip = isqrt2(jump[l][0], jump[l][1]) / VS;
                let d = g.damage_of(slip, dt);
                let (i, j) = (kk.i as usize, kk.j as usize);
                inc[i] = inc[i].max(d);
                inc[j] = inc[j].max(d);
            }
        }
        if evaluate {
            for l in 0..m {
                self.inner[l] = (mode[l], jump[l]);
            }
        }
        g.settle(mode, jump, &inc, dt, &mut log);
        out.log = log;
        let (after, moving) = g.plates();
        for (l, kk) in g.net.links.iter().enumerate() {
            let (i, j) = (kk.i as usize, kk.j as usize);
            if after[i] != after[j] {
                out.boundary += 1;
                if evaluate {
                    self.inner[l] = (Mode::Holds, [0; 2]);
                }
            } else if g.mode[l] != Mode::Holds {
                out.inner += 1;
            }
        }
        out.moving = moving;
        out
    }

    /// The time, thousands of years.
    #[must_use]
    pub fn t_kyr(&self) -> i64 {
        self.globe.t_kyr
    }
}
