//! The tissue's grid as a graph of cells and links (step 2 of the hybrid
//! plan, 2 December 2026): the planet's 60,000 cells of equal area, each
//! linked to the four cells it shares a side with, across the cube's edges
//! too; or a flat sheet of square cells (the square of steps 0 and 1, the
//! cheap bench of every law), with or without its rows wrapping.
//!
//! Positions and directions are integer vectors scaled by [`GS`] (2³⁰):
//! the planet's radius is one [`GS`]; on the flat sheet a [`GS`] stands for
//! the same 6,371 km, so a link is as long in both. A link keeps its
//! geometry: the cells' separation `c`, and three unit vectors at its
//! middle, along it (`n`, a jump along it opens the link), across it
//! (`s`, a jump along it slides) and up (`u`): `n × s = u`.

use crate::math::{ONE, RADIUS_KM};
use crate::sphere::{CELLS, FACE, Sphere, equal_area_point};

/// The scale of positions and unit vectors: the planet's radius.
pub const GS: i64 = 1 << 30;

/// A vector scaled by [`GS`].
pub type W = [i64; 3];

/// `a · b`, scaled by [`GS`]².
pub(crate) fn wdot(a: W, b: W) -> i128 {
    (0..3).map(|k| i128::from(a[k]) * i128::from(b[k])).sum()
}

/// `a × b / GS`.
pub(crate) fn wcross(a: W, b: W) -> W {
    let c = |x: i64, y: i64, z: i64, w: i64| {
        ((i128::from(x) * i128::from(y) - i128::from(z) * i128::from(w)) / i128::from(GS)) as i64
    };
    [
        c(a[1], b[2], a[2], b[1]),
        c(a[2], b[0], a[0], b[2]),
        c(a[0], b[1], a[1], b[0]),
    ]
}

/// `|a|`.
pub(crate) fn wnorm(a: W) -> i64 {
    wdot(a, a).cast_unsigned().isqrt() as i64
}

/// `a` brought to length [`GS`].
pub(crate) fn wunit(a: W) -> W {
    let n = i128::from(wnorm(a).max(1));
    a.map(|v| (i128::from(v) * i128::from(GS) / n) as i64)
}

pub(crate) fn wsub(a: W, b: W) -> W {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn wadd(a: W, b: W) -> W {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// A [`ONE`]-scaled unit vector brought to [`GS`], its length exact to
/// the last unit.
fn from_one(v: [i64; 3]) -> W {
    wunit(v.map(|x| (i128::from(x) * i128::from(GS) / i128::from(ONE)) as i64))
}

/// The shape of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// The planet (or a piece of it): a rigid motion is a rotation about
    /// the centre, `V = Ω × x`.
    Sphere,
    /// A flat sheet: a rigid motion is a translation and a turn about the
    /// vertical, `V = t + σ u × x`.
    Plane,
}

/// What lies beyond a cell's side that has no neighbour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outer {
    /// A trench: what crosses it goes down, nothing comes out of it.
    Trench,
    /// A plate held still (the square's east edge): no matter crosses.
    Held,
    /// The sheet's free edge: no matter crosses.
    Wall,
}

/// A link between two cells.
#[derive(Debug, Clone, Copy)]
pub struct Link {
    /// Its cells, `i < j` (on the flat sheet, west to east or north to
    /// south).
    pub i: u32,
    /// See [`Link::i`].
    pub j: u32,
    /// `x_j − x_i` (on a wrapping sheet, through the seam).
    pub c: W,
    /// Unit vectors at the middle: along `c`, across it, up.
    pub n: W,
    /// See [`Link::n`].
    pub s: W,
    /// See [`Link::n`].
    pub u: W,
    /// The distance between the cells' centres, km.
    pub km: i64,
    /// The length of the side the cells share, km.
    pub face_km: i64,
    /// The side as a vector: on the sphere its chord `B − A`, turned so
    /// that a rotation moving matter from `i` to `j` has `Ω · flux > 0`
    /// (the exact flux of a rigid motion across a side); on the flat
    /// sheet, its normal times its length.
    pub flux: W,
    /// The cell behind `i` (away from `j`) and the cell beyond `j`, or
    /// `u32::MAX`: the slopes of the matter's flux.
    pub opp: [u32; 2],
    /// A diagonal link (cells sharing a corner, not a side): it carries
    /// force, never matter.
    pub diag: bool,
}

/// A cell's side with no neighbour.
#[derive(Debug, Clone, Copy)]
pub struct Edge {
    /// The cell.
    pub cell: u32,
    /// The side as a vector, outward (as [`Link::flux`]).
    pub flux: W,
    /// The side's length, km.
    pub face_km: i64,
    /// What lies beyond.
    pub outer: Outer,
}

/// The grid: cells, links, sides without neighbours.
#[derive(Debug, Clone)]
pub struct Net {
    /// The shape.
    pub shape: Shape,
    /// Each cell's centre.
    pub x: Vec<W>,
    /// Each cell's tangent frame: east-like, then north-like (`e1 × e2`
    /// is up).
    pub e: Vec<[W; 2]>,
    /// Each cell's area, m².
    pub area_m2: Vec<i64>,
    /// The links.
    pub links: Vec<Link>,
    /// The links of each cell.
    pub at: Vec<Vec<u32>>,
    /// The sides with no neighbour.
    pub edges: Vec<Edge>,
    /// Each cell's place for the multigrid's boxes: face, column, row.
    pub key: Vec<(u8, u16, u16)>,
}

/// A cell's area on the planet, m².
pub const SPHERE_CELL_M2: i64 = {
    // 4 π R² / 60,000, R = 6,371 km.
    let r = RADIUS_KM as i128 * 1000;
    (4 * 3_141_592_653_589 * r * r / 1_000_000_000_000 / CELLS as i128) as i64
};

impl Net {
    /// The planet: six faces of [`FACE`]² cells of the same area
    /// ([`Sphere`]'s centres), each cell linked to the four it shares a
    /// side with. A cell's corners are those of the equal-area cube
    /// (Roşca and Plonka 2011); the cube's edges and corners are shared
    /// by the faces that meet there, so every side is found twice, once
    /// from each cell, and every cell has four neighbours. At the cube's
    /// eight corners, three cells meet instead of four.
    #[must_use]
    pub fn sphere(sphere: &Sphere) -> Self {
        let n = FACE;
        let nn = n as i64;
        // Corners: (face, a, b) for a, b in 0..=n, shared ones merged.
        let mut ids: Vec<u32> = vec![u32::MAX; 6 * (n + 1) * (n + 1)];
        let mut corner: Vec<W> = Vec::new();
        let mut raw: Vec<[i64; 3]> = Vec::new();
        let at = |f: usize, a: usize, b: usize| (f * (n + 1) + b) * (n + 1) + a;
        let mut rim: Vec<u32> = Vec::new();
        for f in 0..6 {
            for b in 0..=n {
                for a in 0..=n {
                    let p = equal_area_point(
                        f,
                        (2 * a as i64 - nn) * ONE / nn,
                        (2 * b as i64 - nn) * ONE / nn,
                    );
                    let on_rim = a == 0 || b == 0 || a == n || b == n;
                    let mut id = u32::MAX;
                    if on_rim {
                        for &r in &rim {
                            let q = raw[r as usize];
                            if (0..3).all(|k| (q[k] - p[k]).abs() <= 1000) {
                                id = r;
                                break;
                            }
                        }
                    }
                    if id == u32::MAX {
                        id = corner.len() as u32;
                        corner.push(from_one(p));
                        raw.push(p);
                        if on_rim {
                            rim.push(id);
                        }
                    }
                    ids[at(f, a, b)] = id;
                }
            }
        }
        let x: Vec<W> = sphere.centre.iter().map(|&c| from_one(c)).collect();
        // Each cell's four sides, by their corners.
        let mut sides: std::collections::HashMap<(u32, u32), Vec<u32>> =
            std::collections::HashMap::new();
        for c in 0..CELLS {
            let (f, i, j) = (c / (n * n), c % n, c / n % n);
            let k = |a: usize, b: usize| ids[at(f, a, b)];
            for (p, q) in [
                (k(i, j), k(i, j + 1)),
                (k(i + 1, j), k(i + 1, j + 1)),
                (k(i, j), k(i + 1, j)),
                (k(i, j + 1), k(i + 1, j + 1)),
            ] {
                sides
                    .entry((p.min(q), p.max(q)))
                    .or_default()
                    .push(c as u32);
            }
        }
        let mut pairs: Vec<(u32, u32, u32, u32)> = sides
            .into_iter()
            .map(|((p, q), cells)| {
                assert!(cells.len() == 2, "a side shared by {} cells", cells.len());
                (cells[0].min(cells[1]), cells[0].max(cells[1]), p, q)
            })
            .collect();
        pairs.sort_unstable();
        let e: Vec<[W; 2]> = (0..CELLS)
            .map(|c| {
                let r = crate::sphere::AXES[c / (n * n)][1];
                let r = from_one(r.map(|v| v * ONE));
                let xc = x[c];
                let d = wdot(r, xc) / i128::from(GS);
                let e1 = wunit(wsub(
                    r,
                    xc.map(|v| (i128::from(v) * d / i128::from(GS)) as i64),
                ));
                let e2 = wunit(wcross(xc, e1));
                [e1, e2]
            })
            .collect();
        let links: Vec<Link> = pairs
            .iter()
            .map(|&(i, j, p, q)| {
                let (xi, xj) = (x[i as usize], x[j as usize]);
                let (a, b) = (corner[p as usize], corner[q as usize]);
                let mut l = link_of(xi, xj, i, j, false);
                let mut f = wsub(b, a);
                if wdot(f, l.s) < 0 {
                    f = wsub(a, b);
                }
                l.flux = f;
                l.face_km = (i128::from(wnorm(f)) * i128::from(RADIUS_KM) / i128::from(GS)) as i64;
                l
            })
            .collect();
        let key = (0..CELLS)
            .map(|c| ((c / (n * n)) as u8, (c % n) as u16, (c / n % n) as u16))
            .collect();
        let mut net = Self {
            shape: Shape::Sphere,
            x,
            e,
            area_m2: vec![SPHERE_CELL_M2; CELLS],
            links,
            at: Vec::new(),
            edges: Vec::new(),
            key,
        };
        net.index();
        net
    }

    /// A flat sheet of `cols` × `rows` square cells of 92 km (west to
    /// east, north to south), its rows wrapping or not; its west side is
    /// a trench, its east side held, its north and south sides free.
    #[must_use]
    pub fn plane(cols: usize, rows: usize, wrap: bool) -> Self {
        let km = super::super::CELL_KM;
        let step = km * GS / RADIUS_KM;
        let n = cols * rows;
        let x: Vec<W> = (0..n)
            .map(|i| [(i % cols) as i64 * step, -((i / cols) as i64) * step, 0])
            .collect();
        let e = vec![[[GS, 0, 0], [0, GS, 0]]; n];
        let mut links = Vec::new();
        let mut edges = Vec::new();
        let face = |c: W| -> W { c };
        for i in 0..n {
            let (c, r) = (i % cols, i / cols);
            if c + 1 < cols {
                let mut l = link_of(x[i], x[i + 1], i as u32, (i + 1) as u32, true);
                l.flux = face(l.c);
                l.face_km = km;
                l.km = km;
                links.push(l);
            }
            if r + 1 < rows || (wrap && rows > 1) {
                let j = (i + cols) % n;
                let mut l = link_of(x[i], wadd(x[i], [0, -step, 0]), i as u32, j as u32, true);
                l.flux = face(l.c);
                l.face_km = km;
                l.km = km;
                links.push(l);
            }
            let mut side = |d: W, outer: Outer| {
                edges.push(Edge {
                    cell: i as u32,
                    flux: d,
                    face_km: km,
                    outer,
                });
            };
            if c == 0 {
                side([-step, 0, 0], Outer::Trench);
            }
            if c + 1 == cols {
                side([step, 0, 0], Outer::Held);
            }
            if !wrap && r == 0 {
                side([0, step, 0], Outer::Wall);
            }
            if !wrap && r + 1 == rows {
                side([0, -step, 0], Outer::Wall);
            }
        }
        let mut net = Self {
            shape: Shape::Plane,
            x,
            e,
            area_m2: vec![super::super::CELL_M2; n],
            links,
            at: Vec::new(),
            edges,
            key: (0..n)
                .map(|i| (0, (i % cols) as u16, (i / cols) as u16))
                .collect(),
        };
        net.index();
        net
    }

    /// The piece of the planet made of `cells` (renumbered in that
    /// order); the sides toward the rest are edges of the kind `outer`
    /// gives each (by the kept cell and the cell beyond).
    #[must_use]
    pub fn piece(&self, cells: &[usize], outer: impl Fn(usize, usize) -> Outer) -> Self {
        let mut new = vec![u32::MAX; self.x.len()];
        for (k, &c) in cells.iter().enumerate() {
            new[c] = k as u32;
        }
        let mut links = Vec::new();
        let mut edges = Vec::new();
        for l in &self.links {
            let (a, b) = (new[l.i as usize], new[l.j as usize]);
            if l.diag && (a == u32::MAX || b == u32::MAX) {
                continue;
            }
            match (a != u32::MAX, b != u32::MAX) {
                (true, true) => {
                    let mut m = *l;
                    if a < b {
                        m.i = a;
                        m.j = b;
                    } else {
                        // Turned: its cells swap, so do `c`, `n` and the flux.
                        m.i = b;
                        m.j = a;
                        m.c = m.c.map(|v| -v);
                        m.n = m.n.map(|v| -v);
                        m.s = m.s.map(|v| -v);
                        m.flux = m.flux.map(|v| -v);
                    }
                    links.push(m);
                }
                (true, false) => edges.push(Edge {
                    cell: a,
                    flux: l.flux,
                    face_km: l.face_km,
                    outer: outer(l.i as usize, l.j as usize),
                }),
                (false, true) => edges.push(Edge {
                    cell: b,
                    flux: l.flux.map(|v| -v),
                    face_km: l.face_km,
                    outer: outer(l.j as usize, l.i as usize),
                }),
                (false, false) => {}
            }
        }
        links.sort_unstable_by_key(|l| (l.i, l.j));
        let mut net = Self {
            shape: self.shape,
            x: cells.iter().map(|&c| self.x[c]).collect(),
            e: cells.iter().map(|&c| self.e[c]).collect(),
            area_m2: cells.iter().map(|&c| self.area_m2[c]).collect(),
            links,
            at: Vec::new(),
            edges,
            key: cells.iter().map(|&c| self.key[c]).collect(),
        };
        net.index();
        net
    }

    /// The same grid with a link more between every two cells that share
    /// a corner but not a side (two side neighbours in common): eight
    /// links a cell, seven at the cube's corners. A diagonal link's face
    /// is its length over two (a side over √2): with it, the strength of
    /// a straight cut is the same along the grid's lines and at 45° to
    /// them, whatever the link's strengths (the cut's kinematic bound,
    /// Σ over the links it crosses of √(open² cos² + slide² sin²)); a
    /// fault across the grid is no longer stronger than one along it.
    /// Diagonals carry no matter (no flux).
    #[must_use]
    pub fn with_diagonals(mut self) -> Self {
        let n = self.len();
        let plane = self.shape == Shape::Plane;
        let mut found: std::collections::BTreeMap<(u32, u32), W> =
            std::collections::BTreeMap::new();
        let mut side = std::collections::HashSet::new();
        for l in &self.links {
            if !l.diag {
                side.insert((l.i.min(l.j), l.i.max(l.j)));
            }
        }
        for a in 0..n {
            // Each pair of a's side neighbours: (b, c from a to b).
            let near: Vec<(u32, W)> = self.at[a]
                .iter()
                .filter(|&&l| !self.links[l as usize].diag)
                .map(|&l| {
                    let (b, c) = self.across(l as usize, a);
                    (b as u32, c)
                })
                .collect();
            for (p, &(b, cb)) in near.iter().enumerate() {
                for &(d, cd) in &near[p + 1..] {
                    if b == d || side.contains(&(b.min(d), b.max(d))) {
                        continue;
                    }
                    // b and d share the side neighbour a: across a's corner
                    // when a second common neighbour exists, as the cell
                    // beyond a; the link from b to d is cd − cb.
                    let key = (b.min(d), b.max(d));
                    let c = if b < d { wsub(cd, cb) } else { wsub(cb, cd) };
                    found.entry(key).or_insert(c);
                }
            }
        }
        // Keep the pairs met twice (through two common neighbours).
        let mut count: std::collections::HashMap<(u32, u32), u32> =
            std::collections::HashMap::new();
        for a in 0..n {
            let near: Vec<u32> = self.at[a]
                .iter()
                .filter(|&&l| !self.links[l as usize].diag)
                .map(|&l| self.across(l as usize, a).0 as u32)
                .collect();
            for (p, &b) in near.iter().enumerate() {
                for &d in &near[p + 1..] {
                    *count.entry((b.min(d), b.max(d))).or_default() += 1;
                }
            }
        }
        for ((i, j), c) in found {
            if count.get(&(i, j)).copied().unwrap_or(0) < 2 || side.contains(&(i, j)) {
                continue;
            }
            let xi = self.x[i as usize];
            let xj = if plane {
                wadd(xi, c)
            } else {
                self.x[j as usize]
            };
            let mut l = link_of(xi, xj, i, j, plane);
            l.face_km = l.km / 2;
            l.diag = true;
            self.links.push(l);
        }
        self.links.sort_unstable_by_key(|l| (l.i, l.j));
        self.index();
        self
    }

    /// The links of each cell, and each link's cells behind and beyond.
    fn index(&mut self) {
        let n = self.x.len();
        self.at = vec![Vec::new(); n];
        for (k, l) in self.links.iter().enumerate() {
            self.at[l.i as usize].push(k as u32);
            self.at[l.j as usize].push(k as u32);
        }
        for k in 0..self.links.len() {
            let l = self.links[k];
            // Behind i: its neighbour most opposite to j; beyond j: its
            // neighbour most opposite to i (directions by the links' `c`,
            // so the seam of a wrapping sheet is crossed).
            let behind = |me: u32, toward: W| -> u32 {
                let mut best = (i128::MAX, u32::MAX);
                for &m in &self.at[me as usize] {
                    if m as usize == k || self.links[m as usize].diag {
                        continue;
                    }
                    let o = &self.links[m as usize];
                    let (other, d) = if o.i == me {
                        (o.j, o.c)
                    } else {
                        (o.i, o.c.map(|v| -v))
                    };
                    let along = wdot(d, toward);
                    if along < best.0 && along < 0 {
                        best = (along, other);
                    }
                }
                best.1
            };
            self.links[k].opp = [behind(l.i, l.c), behind(l.j, l.c.map(|v| -v))];
        }
    }

    /// The other cell of link `l` seen from `me`, and `c` from `me` to it.
    #[must_use]
    pub fn across(&self, l: usize, me: usize) -> (usize, W) {
        let k = &self.links[l];
        if k.i as usize == me {
            (k.j as usize, k.c)
        } else {
            (k.i as usize, k.c.map(|v| -v))
        }
    }

    /// The outward unit normal of a side with no neighbour, in 3D.
    #[must_use]
    pub fn outward(&self, e: &Edge) -> W {
        match self.shape {
            Shape::Sphere => wunit(wcross(e.flux, self.x[e.cell as usize])),
            Shape::Plane => wunit(e.flux),
        }
    }

    /// The cells.
    #[must_use]
    pub fn len(&self) -> usize {
        self.x.len()
    }

    /// Whether there are no cells.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }

    /// A tangent vector of cell `i` in 3D, from its frame's two components.
    #[must_use]
    pub fn lift(&self, i: usize, v: [i64; 2]) -> W {
        let [e1, e2] = self.e[i];
        let f = |k: usize| {
            ((i128::from(e1[k]) * i128::from(v[0]) + i128::from(e2[k]) * i128::from(v[1]))
                / i128::from(GS)) as i64
        };
        [f(0), f(1), f(2)]
    }

    /// A 3D vector's two components in cell `i`'s frame.
    #[must_use]
    pub fn lower(&self, i: usize, w: W) -> [i64; 2] {
        let [e1, e2] = self.e[i];
        [
            (wdot(e1, w) / i128::from(GS)) as i64,
            (wdot(e2, w) / i128::from(GS)) as i64,
        ]
    }

    /// The velocity of cell `i` under the rigid motion `r` (a rotation
    /// `Ω` on the sphere, scaled as a velocity at one radius; a
    /// translation and a turn `(tx, ty, σ)` on the flat sheet), in its
    /// frame.
    #[must_use]
    pub fn rigid(&self, i: usize, r: [i64; 3]) -> [i64; 2] {
        match self.shape {
            Shape::Sphere => self.lower(i, wcross(r, self.x[i])),
            Shape::Plane => {
                let x = self.x[i];
                let t = [
                    r[0] - (i128::from(r[2]) * i128::from(x[1]) / i128::from(GS)) as i64,
                    r[1] + (i128::from(r[2]) * i128::from(x[0]) / i128::from(GS)) as i64,
                    0,
                ];
                self.lower(i, t)
            }
        }
    }
}

/// A link's middle as a [`ONE`]-scaled direction (its up vector; on
/// the flat sheet, the middle of its cells' places).
#[must_use]
pub fn middle(net: &Net, l: usize) -> [i64; 3] {
    let k = &net.links[l];
    match net.shape {
        Shape::Sphere => {
            k.u.map(|v| (i128::from(v) * i128::from(ONE) / i128::from(GS)) as i64)
        }
        Shape::Plane => {
            let (a, b) = (net.x[k.i as usize], net.x[k.j as usize]);
            [0, 1, 2].map(|q| i64::midpoint(a[q], b[q]))
        }
    }
}

/// A link's geometry from its cells' centres.
fn link_of(xi: W, xj: W, i: u32, j: u32, plane: bool) -> Link {
    let c = wsub(xj, xi);
    // Up: the sheet's normal, or the sphere's at the link's middle.
    let u = if plane {
        [0, 0, GS]
    } else {
        wunit(wadd(xi, xj))
    };
    let cu = wdot(c, u) / i128::from(GS);
    let n = wunit(wsub(
        c,
        u.map(|v| (i128::from(v) * cu / i128::from(GS)) as i64),
    ));
    let s = wcross(u, n);
    Link {
        i,
        j,
        c,
        n,
        s,
        u,
        km: (i128::from(wnorm(c)) * i128::from(RADIUS_KM) / i128::from(GS)) as i64,
        face_km: 0,
        flux: [0; 3],
        opp: [u32::MAX; 2],
        diag: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_its_diagonals_a_cell_has_eight_links() {
        let net = Net::sphere(&Sphere::new()).with_diagonals();
        // A diagonal for each corner where four cells meet (60,002 corners,
        // 8 of them where three meet), two at each.
        assert_eq!(net.links.len(), 2 * CELLS + 2 * (CELLS + 2 - 8));
        let seven = net.at.iter().filter(|a| a.len() == 7).count();
        assert_eq!(seven, 24);
        assert!(net.at.iter().all(|a| a.len() == 7 || a.len() == 8));
        for l in net.links.iter().filter(|l| l.diag) {
            assert_eq!(l.flux, [0; 3]);
            assert!((100..=170).contains(&l.km), "{}", l.km);
        }
        // On a wrapping sheet, across the seam too.
        let sheet = Net::plane(6, 5, true).with_diagonals();
        assert!(sheet.at.iter().all(|a| a.len() == 8 || a.len() == 5));
    }

    #[test]
    fn every_cell_of_the_planet_has_four_neighbours() {
        let net = Net::sphere(&Sphere::new());
        assert_eq!(net.links.len(), 2 * CELLS);
        assert!(net.at.iter().all(|a| a.len() == 4));
        assert!(net.edges.is_empty());
        // The sides of each cell close: the flux of any rigid motion out
        // of a cell is nothing, exactly.
        for c in 0..CELLS {
            let mut sum = [0_i64; 3];
            for &l in &net.at[c] {
                let k = &net.links[l as usize];
                let f = if k.i as usize == c {
                    k.flux
                } else {
                    k.flux.map(|v| -v)
                };
                sum = wadd(sum, f);
            }
            assert_eq!(sum, [0; 3], "cell {c}");
        }
        // Three cells meet at each of the cube's 8 corners: 8 triangles
        // of mutual neighbours.
        let near = |a: usize, b: usize| net.at[a].iter().any(|&l| net.across(l as usize, a).0 == b);
        let mut triangles = 0;
        for l in &net.links {
            let (a, b) = (l.i as usize, l.j as usize);
            for &m in &net.at[a] {
                let (c, _) = net.across(m as usize, a);
                if c > b && near(b, c) {
                    triangles += 1;
                }
            }
        }
        assert_eq!(triangles, 8);
        // Links of 70 to 120 km, sides of 60 to 120 km.
        let (lo, hi) = net
            .links
            .iter()
            .fold((i64::MAX, 0), |(a, b), l| (a.min(l.km), b.max(l.km)));
        assert!(lo >= 70 && hi <= 120, "{lo} {hi}");
        assert!(
            net.links
                .iter()
                .all(|l| l.opp.iter().all(|&o| o != u32::MAX))
        );
    }

    #[test]
    fn a_wrapping_sheet_is_a_torus_of_links() {
        let net = Net::plane(5, 4, true);
        assert_eq!(net.links.len(), 4 * 4 + 5 * 4);
        let net = Net::plane(5, 4, false);
        assert_eq!(net.links.len(), 4 * 4 + 5 * 3);
        assert_eq!(net.edges.len(), 4 + 4 + 5 + 5);
    }
}
