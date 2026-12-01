//! The hybrid: the second small test of model e (1 December 2026).
//!
//! The tissue's law decides, as in the first test: a link holds while its
//! force stays inside the ellipse of its strengths, yields beyond, is
//! damaged by its slip and heals ([`super::respond`]). What changes is how
//! often it is solved on every cell.
//!
//! - **Between evaluations** the plates move as rigid blocks. A plate is a
//!   cluster of cells joined by links that hold. Its motion is the tissue's
//!   own balance with the velocities taken constant over each plate
//!   (Galerkin's restriction of the same convex energy): each plate's drag,
//!   brakes and driving forces summed once, and only the links between
//!   plates weighed by the law. Two unknowns a plate instead of two a cell.
//! - **Every `every_kyr`**, an evaluation: the tissue's whole balance on
//!   every cell, started from the blocks' velocities, so the stress inside
//!   each plate is the law's. Its solver is preconditioned by a multigrid
//!   whose levels merge cells 2 × 2 but never across a link that yields,
//!   down to the plates themselves: the plates are its coarsest level.
//!   Where a band of links yields through a plate there, the plate splits:
//!   a boundary is born.
//! - **A boundary** between two plates is weighed by the law at every
//!   step: its links may hold (the plates move together) and yield again.
//!   The two plates weld, and move as one, once its links hold and their
//!   damage has healed under half ([`super::WEAK`]): the first test's
//!   plates. Its slip damages it at every step; links that yielded
//!   inside a plate at an evaluation (a band that does not cut it through)
//!   keep their mode and slip until the next one.
//!
//! On this flat sheet the plates are rigid in translation only: its rows
//! wrap north-south, and a plate that wraps cannot turn. On the sphere a
//! rigid motion is a rotation about a pole, three unknowns a plate.

use std::collections::HashMap;

use super::{
    CELL_KM2, Coeffs, Drive, FP, Log, Mode, SETTLED_UM, Tangents, Tissue, VS, WEAK, isqrt2,
    ratio_fp, respond,
};
use crate::history::Settings;

/// At most this many Newton steps of the plates' balance.
const RIGID_NEWTON_MAX: usize = 60;
/// The largest change of a plate's velocity in one Newton step, µm a year
/// × VS.
pub(super) const STEP_CAP: i64 = 100_000 * VS;

/// A union-find over cells.
struct Union(Vec<usize>);

impl Union {
    fn new(n: usize) -> Self {
        Self((0..n).collect())
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.0[x] != x {
            self.0[x] = self.0[self.0[x]];
            x = self.0[x];
        }
        x
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        let (lo, hi) = (a.min(b), a.max(b));
        self.0[hi] = lo;
    }
}

/// The clusters of a sheet `cols` wide (rows wrapping) whose links are
/// `joined(east, cell)`: each cell's cluster, numbered from 0 in the order
/// of their first cell, and their count.
pub fn clusters(
    cols: usize,
    rows: usize,
    joined: impl Fn(bool, usize) -> bool,
) -> (Vec<u32>, usize) {
    let n = cols * rows;
    let mut u = Union::new(n);
    for i in 0..n {
        if i % cols + 1 < cols && joined(true, i) {
            u.join(i, i + 1);
        }
        if rows > 1 && joined(false, i) {
            u.join(i, (i + cols) % n);
        }
    }
    let mut id = vec![u32::MAX; n];
    let mut out = vec![0_u32; n];
    let mut m = 0_u32;
    for i in 0..n {
        let r = u.find(i);
        if id[r] == u32::MAX {
            id[r] = m;
            m += 1;
        }
        out[i] = id[r];
    }
    (out, m as usize)
}

/// One level of the plates-aware multigrid: nodes (cells, or cells merged)
/// with their own 2 × 2 blocks (xx, yy, xy), the links between them, and
/// each node's box (column, row) and cluster of holding links.
struct GLevel {
    cell: Vec<[i64; 3]>,
    edges: Vec<(u32, u32, [i64; 3])>,
    diag: Vec<[i128; 4]>,
    key: Vec<(u32, u32, u32)>,
}

impl GLevel {
    fn new(
        cell: Vec<[i64; 3]>,
        edges: Vec<(u32, u32, [i64; 3])>,
        key: Vec<(u32, u32, u32)>,
    ) -> Self {
        let mut d = cell.clone();
        for &(a, b, t) in &edges {
            for m in 0..3 {
                d[a as usize][m] += t[m];
                d[b as usize][m] += t[m];
            }
        }
        let diag = d
            .iter()
            .map(|&[a, b, c]| {
                let (a, b, c) = (i128::from(a), i128::from(b), i128::from(c));
                [a, b, c, (a * b - c * c).max(1)]
            })
            .collect();
        Self {
            cell,
            edges,
            diag,
            key,
        }
    }

    /// `A p` into `h`.
    fn apply(&self, px: &[i64], py: &[i64], hx: &mut [i64], hy: &mut [i64]) {
        for i in 0..px.len() {
            let [a, b, c] = self.cell[i];
            hx[i] = a * px[i] + c * py[i];
            hy[i] = c * px[i] + b * py[i];
        }
        for &(i, j, [a, b, c]) in &self.edges {
            let (i, j) = (i as usize, j as usize);
            let (dx, dy) = (px[j] - px[i], py[j] - py[i]);
            let fx = a * dx + c * dy;
            let fy = c * dx + b * dy;
            hx[j] += fx;
            hy[j] += fy;
            hx[i] -= fx;
            hy[i] -= fy;
        }
    }

    /// Damped block-Jacobi sweeps on `A z = r`, from `z`.
    fn smooth(&self, rx: &[i64], ry: &[i64], zx: &mut [i64], zy: &mut [i64], sweeps: usize) {
        let n = rx.len();
        let (mut hx, mut hy) = (vec![0_i64; n], vec![0_i64; n]);
        for _ in 0..sweeps {
            self.apply(zx, zy, &mut hx, &mut hy);
            for i in 0..n {
                let [a, b, c, det] = self.diag[i];
                let (ex, ey) = (i128::from(rx[i] - hx[i]), i128::from(ry[i] - hy[i]));
                // ω = 2/3.
                zx[i] += ((b * ex - c * ey) * 2 / (3 * det)) as i64;
                zy[i] += ((a * ey - c * ex) * 2 / (3 * det)) as i64;
            }
        }
    }

    /// The level below: boxes twice as wide, a node for each box and
    /// cluster (the cells of a box on both sides of a yielding link stay
    /// apart), its blocks the sums of its nodes' and links' (Galerkin's
    /// operator for velocities constant over each merged node). None once
    /// a node is a whole cluster.
    fn coarse(&self) -> Option<(Self, Vec<u32>)> {
        let n = self.cell.len();
        let mut key = self.key.clone();
        loop {
            if key.iter().all(|&(bx, by, _)| bx == 0 && by == 0) {
                return None;
            }
            let mut ids: HashMap<(u32, u32, u32), u32> = HashMap::new();
            let mut keys = Vec::new();
            let mut up = Vec::with_capacity(n);
            for &(bx, by, g) in &key {
                let k = (bx / 2, by / 2, g);
                let next = keys.len() as u32;
                let id = *ids.entry(k).or_insert_with(|| {
                    keys.push(k);
                    next
                });
                up.push(id);
            }
            let m = keys.len();
            if m == n {
                // Nothing merged at this width: widen the boxes again.
                key = keys;
                continue;
            }
            let mut cell = vec![[0_i64; 3]; m];
            for i in 0..n {
                for k in 0..3 {
                    cell[up[i] as usize][k] += self.cell[i][k];
                }
            }
            let mut at: HashMap<(u32, u32), usize> = HashMap::new();
            let mut edges: Vec<(u32, u32, [i64; 3])> = Vec::new();
            for &(a, b, t) in &self.edges {
                let (a, b) = (up[a as usize], up[b as usize]);
                if a == b {
                    continue;
                }
                let (lo, hi) = (a.min(b), a.max(b));
                let e = *at.entry((lo, hi)).or_insert_with(|| {
                    edges.push((lo, hi, [0; 3]));
                    edges.len() - 1
                });
                for k in 0..3 {
                    edges[e].2[k] += t[k];
                }
            }
            return Some((Self::new(cell, edges, keys), up));
        }
    }
}

/// The plates-aware multigrid: levels from the cells down to the plates.
pub(super) struct Multigrid {
    levels: Vec<GLevel>,
    ups: Vec<Vec<u32>>,
}

impl Multigrid {
    /// From the tangent of the tissue's balance: the cells, their links,
    /// and the clusters of the links that hold at this point.
    pub(super) fn new(cols: usize, rows: usize, t: &Tangents) -> Self {
        let n = cols * rows;
        let (group, _) = clusters(
            cols,
            rows,
            |east, i| {
                if east { t.holds_x[i] } else { t.holds_y[i] }
            },
        );
        let mut edges = Vec::with_capacity(2 * n);
        for i in 0..n {
            if i % cols + 1 < cols {
                edges.push((i as u32, (i + 1) as u32, t.x[i]));
            }
            if rows > 1 {
                edges.push((i as u32, ((i + cols) % n) as u32, t.y[i]));
            }
        }
        let key = (0..n)
            .map(|i| ((i % cols) as u32, (i / cols) as u32, group[i]))
            .collect();
        Self::from_level(GLevel::new(t.cell.clone(), edges, key))
    }

    fn from_level(first: GLevel) -> Self {
        let mut levels = vec![first];
        let mut ups = Vec::new();
        while let Some((c, up)) = levels[levels.len() - 1].coarse() {
            levels.push(c);
            ups.push(up);
        }
        Self { levels, ups }
    }

    /// The rounding's floor of a solve on the first level: each node's
    /// stiffness over one unit of velocity, squared and summed.
    pub(super) fn floor(&self) -> i128 {
        self.levels[0]
            .diag
            .iter()
            .map(|d| d[0].max(d[1]).pow(2))
            .sum()
    }

    /// A V-cycle from level `l`: smooth, correct from the level below,
    /// smooth.
    pub(super) fn vcycle(&self, l: usize, rx: &[i64], ry: &[i64]) -> (Vec<i64>, Vec<i64>) {
        let lv = &self.levels[l];
        let n = rx.len();
        let (mut zx, mut zy) = (vec![0_i64; n], vec![0_i64; n]);
        if l + 1 == self.levels.len() {
            lv.smooth(rx, ry, &mut zx, &mut zy, 40);
            return (zx, zy);
        }
        lv.smooth(rx, ry, &mut zx, &mut zy, 2);
        let (mut hx, mut hy) = (vec![0_i64; n], vec![0_i64; n]);
        lv.apply(&zx, &zy, &mut hx, &mut hy);
        let up = &self.ups[l];
        let m = self.levels[l + 1].cell.len();
        let (mut cx, mut cy) = (vec![0_i64; m], vec![0_i64; m]);
        for i in 0..n {
            cx[up[i] as usize] += rx[i] - hx[i];
            cy[up[i] as usize] += ry[i] - hy[i];
        }
        let (ex, ey) = self.vcycle(l + 1, &cx, &cy);
        for i in 0..n {
            zx[i] += ex[up[i] as usize];
            zy[i] += ey[up[i] as usize];
        }
        lv.smooth(rx, ry, &mut zx, &mut zy, 2);
        (zx, zy)
    }
}

/// Conjugate gradients on `A δ = r` for a level `a`, preconditioned by a
/// V-cycle of `mg`, in integers as the tissue's.
fn pcg(
    a: &GLevel,
    mg: &Multigrid,
    rx0: &[i64],
    ry0: &[i64],
    cap: usize,
) -> (Vec<i64>, Vec<i64>, usize) {
    let n = rx0.len();
    // The rounding's floor: each node's stiffness over one unit of
    // velocity (a plate held by the edge is some 250 links stiff).
    let floor = mg
        .floor()
        .max(a.diag.iter().map(|d| d[0].max(d[1]).pow(2)).sum());
    let dot = |a: &[i64], b: &[i64], c: &[i64], d: &[i64]| -> i128 {
        (0..n)
            .map(|i| i128::from(a[i]) * i128::from(b[i]) + i128::from(c[i]) * i128::from(d[i]))
            .sum()
    };
    let (mut dx, mut dy) = (vec![0_i64; n], vec![0_i64; n]);
    let (mut rx, mut ry) = (rx0.to_vec(), ry0.to_vec());
    let (mut px, mut py) = (vec![0_i64; n], vec![0_i64; n]);
    let (mut hx, mut hy) = (vec![0_i64; n], vec![0_i64; n]);
    // To 5 % of the start's residual, as the tissue's inexact Newton
    // steps, or the rounding.
    let tol = (dot(rx0, rx0, ry0, ry0) / 400).max(floor);
    let mut rz = 0_i128;
    for it in 0..cap {
        if it == 0 {
            (px, py) = mg.vcycle(0, &rx, &ry);
            rz = dot(&rx, &px, &ry, &py);
        } else if it % 50 == 0 {
            a.apply(&dx, &dy, &mut hx, &mut hy);
            for i in 0..n {
                rx[i] = rx0[i] - hx[i];
                ry[i] = ry0[i] - hy[i];
            }
        }
        if dot(&rx, &rx, &ry, &ry) <= tol || rz <= 0 {
            return (dx, dy, it);
        }
        a.apply(&px, &py, &mut hx, &mut hy);
        let php = dot(&px, &hx, &py, &hy);
        if php <= 0 {
            return (dx, dy, it);
        }
        let alpha = ratio_fp(rz, php);
        for i in 0..n {
            dx[i] += ((alpha * i128::from(px[i])) >> FP) as i64;
            dy[i] += ((alpha * i128::from(py[i])) >> FP) as i64;
            rx[i] -= ((alpha * i128::from(hx[i])) >> FP) as i64;
            ry[i] -= ((alpha * i128::from(hy[i])) >> FP) as i64;
        }
        let (zx, zy) = mg.vcycle(0, &rx, &ry);
        let rz1 = dot(&rx, &zx, &ry, &zy);
        let beta = ratio_fp(rz1, rz);
        for i in 0..n {
            px[i] = zx[i] + ((beta * i128::from(px[i])) >> FP) as i64;
            py[i] = zy[i] + ((beta * i128::from(py[i])) >> FP) as i64;
        }
        rz = rz1;
    }
    (dx, dy, cap)
}

/// The plates' balance, summed once a step: each plate's drag, its linear
/// terms (the slab's brakes on its trench cells, the weld to the held
/// edge), the forces on it, its cells; and the links between plates.
struct Plates<'a> {
    t: &'a Tissue,
    k: &'a Coeffs,
    drag: Vec<i64>,
    lin: Vec<i64>,
    force: Vec<[i64; 2]>,
    cells: Vec<i64>,
    /// Each plate's first cell (column, row): its place in the multigrid.
    at: Vec<(u32, u32)>,
    /// The links between two plates: the plate on each side, east or
    /// south, the link's cell.
    links: Vec<(u32, u32, bool, usize)>,
}

impl<'a> Plates<'a> {
    fn new(t: &'a Tissue, k: &'a Coeffs, plate: &[u32], m: usize) -> Self {
        let (cols, n) = (t.setup.cols, t.area.len());
        let mut p = Self {
            t,
            k,
            drag: vec![0; m],
            lin: vec![0; m],
            force: vec![[0; 2]; m],
            cells: vec![0; m],
            at: vec![(u32::MAX, 0); m],
            links: Vec::new(),
        };
        for i in 0..n {
            let q = plate[i] as usize;
            p.drag[q] += k.drag0[i];
            if i % cols == 0 {
                p.lin[q] += k.brake[i / cols];
            }
            if i % cols + 1 == cols && t.setup.held_east {
                p.lin[q] += t.k;
            }
            p.force[q][0] += k.bx[i];
            p.force[q][1] += k.by[i];
            p.cells[q] += 1;
            if p.at[q].0 == u32::MAX {
                p.at[q] = ((i % cols) as u32, (i / cols) as u32);
            }
            if i % cols + 1 < cols && plate[i] != plate[i + 1] {
                p.links.push((plate[i], plate[i + 1], true, i));
            }
            let j = t.south(i);
            if plate[i] != plate[j] {
                p.links.push((plate[i], plate[j], false, i));
            }
        }
        p
    }

    /// What is left unbalanced on each plate at velocities `v` (VS units),
    /// force × VS, and if asked the tangent (secant for Picard's steps) as
    /// a level of the multigrid.
    fn gradient(&self, v: &[[i64; 2]], tangent: Option<bool>) -> (Vec<[i64; 2]>, Option<GLevel>) {
        let m = v.len();
        let mut g = vec![[0_i64; 2]; m];
        let mut cell = vec![[0_i64; 3]; m];
        let (vs, v0) = (i128::from(VS), i128::from(self.t.v0.max(1)));
        for p in 0..m {
            // The tissue's own terms (the tissue's `own`), summed over the
            // plate: its cells share its velocity.
            let [x, y] = v[p];
            let (xi, yi) = (i128::from(x), i128::from(y));
            let sp = i128::from(isqrt2(x, y));
            let d = i128::from(self.drag[p]);
            let mm = d + d * sp / (vs * v0) + i128::from(self.lin[p]);
            g[p] = [
                (mm * xi) as i64 - self.force[p][0],
                (mm * yi) as i64 - self.force[p][1],
            ];
            let (mut hxx, mut hyy, mut hxy) = (mm, mm, 0_i128);
            if sp > 0 {
                let q = sp * vs * v0;
                hxx += d * xi * xi / q;
                hyy += d * yi * yi / q;
                hxy += d * xi * yi / q;
            }
            cell[p] = [hxx as i64, hyy as i64, hxy as i64];
        }
        let mut edges = Vec::with_capacity(self.links.len());
        let mut glue = Union::new(m);
        for &(a, b, east, i) in &self.links {
            let (a, b) = (a as usize, b as usize);
            let st = if east { &self.k.sx[i] } else { &self.k.sy[i] };
            let (dx, dy) = (v[b][0] - v[a][0], v[b][1] - v[a][1]);
            let (dn, ds) = if east { (dx, dy) } else { (dy, dx) };
            let r = respond(self.t.k, st, dn, ds, self.k.vref);
            let (fx, fy) = if east { (r.fo, r.fs) } else { (r.fs, r.fo) };
            g[b][0] += fx;
            g[b][1] += fy;
            g[a][0] -= fx;
            g[a][1] -= fy;
            if let Some(picard) = tangent {
                let [nn, ss, ns] = if picard { r.secant } else { r.t };
                let xy = if east { [nn, ss, ns] } else { [ss, nn, ns] };
                edges.push((a as u32, b as u32, xy));
                // Strong links (as stiff as an eighth of a holding one, a
                // link just past its strength included) glue the plates
                // of the coarse level: the strength of connection of
                // algebraic multigrids.
                if i128::from(xy[0]) + i128::from(xy[1]) >= i128::from(self.t.k / 8) {
                    glue.join(a, b);
                }
            }
        }
        // Its multigrid merges the plates joined by strong links at this
        // point, by boxes twice as wide at each level (a chain of small
        // plates, such as a damaged band's cells, is merged by halves).
        let level = tangent.map(|_| {
            let key = (0..m)
                .map(|p| (self.at[p].0, self.at[p].1, glue.find(p) as u32))
                .collect();
            GLevel::new(cell, edges, key)
        });
        (g, level)
    }

    /// The plates' velocities: the tissue's balance restricted to
    /// velocities constant over each plate, by the tissue's own scheme
    /// (Picard's steps, then Newton's, a line search on the energy's
    /// slope), from `v`. Its Newton and conjugate-gradient steps.
    fn solve(&self, mut v: Vec<[i64; 2]>) -> (Vec<[i64; 2]>, usize, usize) {
        let m = v.len();
        let tol: Vec<i64> = self
            .cells
            .iter()
            .map(|&c| c * CELL_KM2 * 200 * VS)
            .collect();
        let (mut newton, mut cgs) = (0, 0);
        let mut full = 0;
        for it in 0..RIGID_NEWTON_MAX {
            newton = it + 1;
            let full_before = full;
            let (g, level) = self.gradient(&v, Some(full < 2));
            if (0..m).all(|p| g[p][0].abs().max(g[p][1].abs()) <= tol[p]) {
                break;
            }
            let level = level.expect("asked");
            let mg = Multigrid::from_level(GLevel::new(
                level.cell.clone(),
                level.edges.clone(),
                level.key.clone(),
            ));
            let rx: Vec<i64> = g.iter().map(|g| -g[0]).collect();
            let ry: Vec<i64> = g.iter().map(|g| -g[1]).collect();
            let (mut dx, mut dy, its) = pcg(&level, &mg, &rx, &ry, 400);
            cgs += its;
            let along = |g: &[[i64; 2]], dx: &[i64], dy: &[i64]| -> i128 {
                (0..m)
                    .map(|p| {
                        i128::from(g[p][0]) * i128::from(dx[p])
                            + i128::from(g[p][1]) * i128::from(dy[p])
                    })
                    .sum()
            };
            if along(&g, &dx, &dy) >= 0 {
                // The solve failed: fall back on each plate's own block.
                (dx, dy) = mg.vcycle(0, &rx, &ry);
                if along(&g, &dx, &dy) >= 0 {
                    break;
                }
            }
            // A trust region: no plate's velocity changes by more than
            // 100 mm a year in one step (plates move at most a few tens; the
            // law's numbers overflow past some 270 mm a year of slip).
            let big = (0..m)
                .map(|p| dx[p].abs().max(dy[p].abs()))
                .max()
                .unwrap_or(0);
            if big > STEP_CAP {
                for p in 0..m {
                    dx[p] = (i128::from(dx[p]) * i128::from(STEP_CAP) / i128::from(big)) as i64;
                    dy[p] = (i128::from(dy[p]) * i128::from(STEP_CAP) / i128::from(big)) as i64;
                }
            }
            let (mut lo, mut hi) = (0_i64, 1024_i64);
            let mut tv = v.clone();
            let at = |a: i64, tv: &mut Vec<[i64; 2]>| -> i128 {
                for p in 0..m {
                    tv[p] = [v[p][0] + dx[p] * a / 1024, v[p][1] + dy[p] * a / 1024];
                }
                let (g1, _) = self.gradient(tv, None);
                along(&g1, &dx, &dy)
            };
            if at(hi, &mut tv) > 0 {
                for _ in 0..10 {
                    let mid = i64::midpoint(lo, hi);
                    if at(mid, &mut tv) > 0 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                at(lo.max(1), &mut tv);
            }
            full = if hi == 1024 && lo == 0 { full + 1 } else { 0 };
            let moved = (0..m)
                .map(|p| (tv[p][0] - v[p][0]).abs().max((tv[p][1] - v[p][1]).abs()))
                .max()
                .unwrap_or(0);
            v = tv;
            // As the tissue's: with step 1's viscous part, only a Newton
            // step settles it.
            let picard = full_before < 2 && self.t.setup.viscous_mm > 0;
            if moved <= SETTLED_UM * VS && !picard {
                break;
            }
        }
        (v, newton, cgs)
    }
}

/// The numbers of a hybrid step, beyond the tissue's.
#[derive(Debug, Clone, Default)]
pub struct Step {
    /// The tissue's numbers (at an evaluation, its Newton and
    /// conjugate-gradient steps are the whole balance's).
    pub log: Log,
    /// Whether the stress was evaluated on every cell at this step.
    pub evaluated: bool,
    /// Plates moving as blocks after the step (clusters of holding links),
    /// and links between them.
    pub moving: usize,
    /// See [`Step::moving`].
    pub boundary: usize,
    /// Links yielding inside a plate (a band that does not cut it),
    /// carried from the last evaluation.
    pub inner: usize,
    /// The plates' balance: Newton and conjugate-gradient steps.
    pub rigid_newton: usize,
    /// See [`Step::rigid_newton`].
    pub rigid_cg: usize,
}

/// The tissue, moved by blocks and evaluated every `every_kyr`.
#[derive(Debug, Clone)]
pub struct Hybrid {
    /// The cells, their links and ledgers, as in the first test.
    pub tissue: Tissue,
    /// Thousands of years between two evaluations.
    pub every_kyr: i64,
    next_kyr: i64,
    /// The links that yielded inside a plate at the last evaluation: their
    /// mode and slip, µm a year (east and south links of each cell).
    inner_x: Vec<(Mode, i64)>,
    inner_y: Vec<(Mode, i64)>,
}

impl Hybrid {
    /// A sheet evaluated at once, then every `every_kyr`.
    pub fn new(tissue: Tissue, every_kyr: i64) -> Self {
        let n = tissue.area.len();
        Self {
            tissue,
            every_kyr: every_kyr.max(1),
            next_kyr: 0,
            inner_x: vec![(Mode::Holds, 0); n],
            inner_y: vec![(Mode::Holds, 0); n],
        }
    }

    /// The plates moving as blocks: the cells joined by links that hold
    /// and are not weak (the first test's plates). A weak boundary whose
    /// links hold for a while stays a boundary, weighed by the law at
    /// every step: it may yield again before it heals; it welds once
    /// healed.
    fn plates(&self) -> (Vec<u32>, usize) {
        let t = &self.tissue;
        clusters(t.setup.cols, t.setup.rows, |east, i| {
            let (mode, j) = if east {
                (t.mode_x[i], i + 1)
            } else {
                (t.mode_y[i], t.south(i))
            };
            mode == Mode::Holds && t.link_damage(i, j) < WEAK
        })
    }

    /// One step: an evaluation when it is due, else the blocks' motion;
    /// then the links' modes and damage, the matter's flux and the healing
    /// as in the tissue ([`Tissue::step`]).
    pub fn step(&mut self, s: &Settings, drive: Drive, dt_cap_kyr: i64) -> Step {
        let (cols, rows) = (self.tissue.setup.cols, self.tissue.setup.rows);
        let n = cols * rows;
        let mut out = Step::default();
        let mut k = self.tissue.coeffs(s, drive);
        let evaluate = self.tissue.t_kyr >= self.next_kyr;
        // The plates of the step: the cells joined by links that held at
        // the last step and are not weak (the map's plates, as the first
        // test's). A weak link that holds stays a boundary, weighed by the
        // law at every step: it may yield again before it heals.
        let (plate, m) = self.plates();
        let t = &mut self.tissue;
        if evaluate {
            out.evaluated = true;
            self.next_kyr = t.t_kyr + self.every_kyr;
            t.balance(&mut k, &mut out.log, true);
        } else {
            let mut warm = vec![[0_i64; 2]; m];
            let mut count = vec![0_i64; m];
            for i in 0..n {
                let p = plate[i] as usize;
                warm[p][0] += t.vx[i];
                warm[p][1] += t.vy[i];
                count[p] += 1;
            }
            for p in 0..m {
                warm[p] = [warm[p][0] / count[p], warm[p][1] / count[p]];
            }
            let plates = Plates::new(t, &k, &plate, m);
            let (v, newton, cg) = plates.solve(warm);
            out.rigid_newton = newton;
            out.rigid_cg = cg;
            for i in 0..n {
                let p = plate[i] as usize;
                t.vx[i] = v[p][0];
                t.vy[i] = v[p][1];
            }
        }
        t.hinges(&k);
        let mut log = std::mem::take(&mut out.log);
        let dt = t.dt_for(dt_cap_kyr, &mut log);
        let mut inc = vec![0_i64; n];
        let mut mode_x = vec![Mode::Holds; n];
        let mut mode_y = vec![Mode::Holds; n];
        for i in 0..n {
            for east in [true, false] {
                if east && i % cols + 1 == cols {
                    continue;
                }
                let (j, st) = if east {
                    (i + 1, &k.sx[i])
                } else {
                    (t.south(i), &k.sy[i])
                };
                let (mode, slip) = if evaluate || plate[i] != plate[j] {
                    t.classify(st, east, i, j)
                } else if east {
                    self.inner_x[i]
                } else {
                    self.inner_y[i]
                };
                if mode != Mode::Holds {
                    log.yielding += 1;
                    let d = t.damage_of(slip, dt);
                    inc[i] = inc[i].max(d);
                    inc[j] = inc[j].max(d);
                }
                if east {
                    mode_x[i] = mode;
                    if evaluate {
                        self.inner_x[i] = (mode, slip);
                    }
                } else {
                    mode_y[i] = mode;
                    if evaluate {
                        self.inner_y[i] = (mode, slip);
                    }
                }
            }
        }
        t.settle(mode_x, mode_y, &inc, dt, &mut log);
        out.log = log;
        // The plates of the next step; what yields between two of them is
        // a boundary, weighed at every step, and only what yields inside
        // one is carried to the next evaluation.
        let (after, moving) = self.plates();
        let t = &self.tissue;
        for i in 0..n {
            for east in [true, false] {
                if east && i % cols + 1 == cols {
                    continue;
                }
                let j = if east { i + 1 } else { t.south(i) };
                let yields = (if east { t.mode_x[i] } else { t.mode_y[i] }) != Mode::Holds;
                if after[i] != after[j] {
                    out.boundary += 1;
                    if evaluate {
                        if east {
                            self.inner_x[i] = (Mode::Holds, 0);
                        } else {
                            self.inner_y[i] = (Mode::Holds, 0);
                        }
                    }
                } else if yields {
                    out.inner += 1;
                }
            }
        }
        out.moving = moving;
        out
    }

    /// The time, thousands of years.
    pub fn t_kyr(&self) -> i64 {
        self.tissue.t_kyr
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CELL_M2, Setup};
    use super::*;

    fn sheet(cols: usize, rows: usize) -> Setup {
        Setup {
            cols,
            rows,
            continent: [0, 0, 0, 0],
            noise: 0,
            mu_intact: 268,
            ..Setup::first_test()
        }
    }

    const PULL: Drive = Drive {
        pull: true,
        angle_deg: 0,
    };
    const STILL: Drive = Drive {
        pull: false,
        angle_deg: 0,
    };

    /// The map's plates of at least a column's cells (the band's damaged
    /// cells are plates of their own until they heal).
    fn big(h: &Hybrid) -> usize {
        let n = h.tissue.area.len();
        let mut size = vec![0; n];
        for p in h.tissue.plates() {
            size[p] += 1;
        }
        size.iter().filter(|&&c| c >= h.tissue.setup.rows).count()
    }

    /// Where a band yields through a plate, the plate splits along it: a
    /// sheet with a weak column of cells (both its links weak), evaluated,
    /// moves as two blocks from the next step, west and east of the band
    /// (whose damaged cells move on their own); the blocks keep the
    /// tissue's velocities.
    #[test]
    fn a_band_through_a_plate_splits_it() {
        let s = Settings::default();
        let mut t = Tissue::new(sheet(9, 4), &s);
        // Strong everywhere, but the links between columns 4 and 5.
        for i in 0..36 {
            t.noise[i] = if i % 9 == 4 { 400 } else { 4_000 };
        }
        let mut whole = t.clone();
        let mut h = Hybrid::new(t, 5_000);
        let first = h.step(&s, PULL, 1000);
        whole.step(&s, PULL, 1000);
        assert!(first.evaluated);
        assert_eq!((big(&h), first.log.yielding), (2, 8), "{first:?}");
        assert!(first.moving > 2 && first.boundary >= 8, "{first:?}");
        for r in 0..4 {
            assert_ne!(h.tissue.mode_x[r * 9 + 3], Mode::Holds);
            assert_ne!(h.tissue.mode_x[r * 9 + 4], Mode::Holds);
            assert_eq!(h.tissue.mode_x[r * 9 + 2], Mode::Holds);
            assert_eq!(h.tissue.mode_x[r * 9 + 5], Mode::Holds);
        }
        let second = h.step(&s, PULL, 1000);
        whole.step(&s, PULL, 1000);
        assert!(!second.evaluated);
        assert_eq!((big(&h), second.log.yielding), (2, 8), "{second:?}");
        // The west block moves as one, as the whole tissue's cells do
        // within 3 % (the tissue's blocks stretch a little and drag a
        // little more for it).
        let v0 = h.tissue.velocity(0).0;
        assert!(v0 < -1_000, "{v0}");
        assert!((0..3).all(|c| (h.tissue.velocity(9 + c).0 - v0).abs() <= 1));
        let w0 = whole.velocity(0).0;
        assert!((v0 - w0).abs() * 100 < -3 * w0, "{v0} {w0}");
        // The east block is held by the edge.
        assert!(h.tissue.velocity(8).0.abs() < 50);
    }

    /// Where a boundary's links hold again (the plates move together),
    /// it stays a boundary while it is weak; once its damage has healed
    /// under half, the two plates weld and move as one.
    #[test]
    fn a_boundary_that_holds_and_heals_welds() {
        let s = Settings::default();
        let mut t = Tissue::new(sheet(9, 4), &s);
        for i in 0..36 {
            t.noise[i] = if i % 9 == 4 { 400 } else { 4_000 };
        }
        let mut h = Hybrid::new(t, 1_000_000);
        for _ in 0..3 {
            h.step(&s, PULL, 1000);
        }
        assert!(h.tissue.damage(4) > WEAK, "{}", h.tissue.damage(4));
        assert_eq!(big(&h), 2);
        // The pull stops: the blocks stop, the boundary's links hold, but
        // it stays a boundary (it is weak).
        let still = h.step(&s, STILL, 1000);
        assert_eq!(still.log.yielding, 0, "{still:?}");
        assert!(still.moving >= 3 && still.boundary >= 8, "{still:?}");
        // Healing by e in 100 My: under half in about 70 My at most; the
        // blocks weld when the map does.
        let (mut welded, mut one) = (None, None);
        for k in 0..120 {
            let st = h.step(&s, STILL, 1000);
            if welded.is_none() && big(&h) == 1 {
                welded = Some(k);
            }
            if one.is_none() && st.moving == 1 {
                one = Some(k);
            }
        }
        let k = welded.expect("welded");
        assert!((20..=80).contains(&k), "{k}");
        assert_eq!(one, Some(k));
        assert!(h.tissue.damage(4) < WEAK && h.tissue.damage(4) > 0);
    }

    /// The blocks' balance is the tissue's: on a sheet that splits at its
    /// trench only, the hybrid's blocks move as the tissue's cells do, but
    /// for the stretch of the block held by the edge (a tenth of a mm a
    /// year from end to end) that a rigid block leaves out.
    #[test]
    fn the_blocks_move_as_the_tissue() {
        let s = Settings::default();
        let mut a = Tissue::new(sheet(8, 3), &s);
        for i in 0..24 {
            a.noise[i] = if i % 8 == 0 { 1_000 } else { 3_000 };
        }
        let mut b = Hybrid::new(a.clone(), 1_000_000);
        for _ in 0..4 {
            a.step(&s, PULL, 1000);
            b.step(&s, PULL, 1000);
        }
        for i in 0..24 {
            let (x, y) = (a.velocity(i), b.tissue.velocity(i));
            let tol = if i % 8 == 0 { 40 } else { 120 };
            assert!(
                (x.0 - y.0).abs() <= tol && (x.1 - y.1).abs() <= tol,
                "{i} {x:?} {y:?}"
            );
        }
    }

    /// Matter is kept to the unit through evaluations and blocks.
    #[test]
    fn the_hybrid_keeps_matter() {
        let s = Settings::default();
        let t = Tissue::new(
            Setup {
                cols: 12,
                rows: 8,
                continent: [8, 12, 2, 6],
                mu_intact: 268,
                ..Setup::default()
            },
            &s,
        );
        let mut h = Hybrid::new(t, 3_000);
        let mut evaluated = 0;
        for k in 0..14 {
            let st = h.step(
                &s,
                Drive {
                    pull: k < 10,
                    angle_deg: if k < 5 { 0 } else { 45 },
                },
                1000,
            );
            evaluated += usize::from(st.evaluated);
            let l = &st.log;
            assert_eq!((l.area_err, l.ocean_err, l.cont_err), (0, 0, 0), "{l:?}");
        }
        assert_eq!(evaluated, 5);
        let l = &h.tissue.ledger;
        assert!(l.area_out > 0 && l.area_new > 0);
        assert!(h.tissue.area.iter().all(|&a| a == CELL_M2));
    }
}
