//! The network of lines (the rigid model, 30 November 2026): the plates'
//! edges as polylines, each with a plate on its left and one on its
//! right, meeting at nodes. The plates are the faces the network cuts:
//! nothing else says where a plate is.

use super::*;

/// A segment of line longer than this is cut in two, km: a scale of the
/// drawing, not of the physics (the points are where the line's motion
/// is read).
pub(crate) const SEG_MAX_KM: i64 = 60;
/// A segment shorter than this is melted into its neighbour, km (a
/// staircase's corner is kept).
pub(crate) const SEG_MIN_KM: i64 = 10;

/// What a line is. It decides only how the line moves; what it does to
/// the plates (floor made, floor sunk, crust piled) follows from that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineKind {
    /// Two plates part: new floor is made on both sides. Moves halfway
    /// between its plates.
    Ridge,
    /// One plate sinks under the other. Moves with the plate that rides
    /// along the line, and across it with its hinge.
    Trench,
    /// Two plates touch and nothing sinks: a transform fault where they
    /// slide, a compressive front where they close. Moves halfway.
    Front,
    /// Continental crust came to a trench and could not sink. Moves with
    /// the plate that rides.
    Collision,
}

/// A point of a line and what the line keeps there.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Vx {
    pub(crate) p: V3,
    /// Ridge: a corner of its staircase (never melted).
    pub(crate) corner: bool,
    /// Ridge: the piece from this point to the next is a transform fault.
    pub(crate) transform: bool,
    /// Trench and collision: the slab hanging from the hinge here, km
    /// down its dip (0: none, or broken off).
    pub(crate) slab_km: i32,
    /// The age of the floor that went down here, millions of years (a
    /// running mean).
    pub(crate) slab_age: i32,
    /// Light crust gone down here, km² per km of line: past
    /// [`CRUST_FLOATS_KM2`] the slab breaks off.
    pub(crate) crust_in: i32,
    /// Front: the steps running its floor was pushed harder than it holds.
    pub(crate) pressed: u8,
    /// Front: the push across it at the last step, ‰ of what it holds.
    pub(crate) load: i32,
}

impl Vx {
    pub(crate) fn at(p: V3) -> Self {
        Self {
            p,
            corner: false,
            transform: false,
            slab_km: 0,
            slab_age: 0,
            crust_in: 0,
            pressed: 0,
            load: 0,
        }
    }

    /// A point between two, carrying their mean.
    pub(crate) fn between(a: &Self, b: &Self) -> Self {
        Self {
            p: mid(a.p, b.p),
            corner: false,
            transform: a.transform,
            slab_km: i32::midpoint(a.slab_km, b.slab_km),
            slab_age: i32::midpoint(a.slab_age, b.slab_age),
            crust_in: i32::midpoint(a.crust_in, b.crust_in),
            pressed: a.pressed.min(b.pressed),
            load: i32::midpoint(a.load, b.load),
        }
    }
}

/// A line of the network: from node `a` to node `b` through its points
/// (the first and the last are the nodes'), with the plate on its left
/// and the one on its right.
#[derive(Debug, Clone)]
pub(crate) struct Line {
    pub(crate) kind: LineKind,
    pub(crate) left: u8,
    pub(crate) right: u8,
    pub(crate) a: u32,
    pub(crate) b: u32,
    pub(crate) v: Vec<Vx>,
    /// Trench and collision: whether the plate on the left sinks. Fixed
    /// at the trench's birth.
    pub(crate) sinks_left: bool,
    /// The step it was born, and its name for good.
    pub(crate) born: usize,
    pub(crate) name: u32,
    /// Ridge: whether it has been laid square to its parting.
    pub(crate) squared: bool,
    /// Steps running it has been dying (a ridge closing, a trench
    /// parting).
    pub(crate) dying: u8,
}

impl Line {
    pub(crate) fn sinking(&self) -> u8 {
        if self.sinks_left {
            self.left
        } else {
            self.right
        }
    }

    pub(crate) fn riding(&self) -> u8 {
        if self.sinks_left {
            self.right
        } else {
            self.left
        }
    }

    pub(crate) fn km(&self) -> i64 {
        self.v.windows(2).map(|w| arc_km(w[0].p, w[1].p)).sum()
    }

    /// The unit normal at point `i`, toward the left.
    pub(crate) fn normal_at(&self, i: usize) -> V3 {
        let n = self.v.len();
        let (a, b) = if i == 0 {
            (self.v[0].p, self.v[1].p)
        } else if i + 1 >= n {
            (self.v[n - 2].p, self.v[n - 1].p)
        } else {
            (self.v[i - 1].p, self.v[i + 1].p)
        };
        left_normal(a, b)
    }

    pub(crate) fn has(&self, p: u8) -> bool {
        self.left == p || self.right == p
    }
}

/// A node: where lines meet.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Node {
    pub(crate) p: V3,
    pub(crate) alive: bool,
}

/// The network.
#[derive(Debug, Clone, Default)]
pub(crate) struct Net {
    pub(crate) nodes: Vec<Node>,
    pub(crate) lines: Vec<Line>,
    pub(crate) next_name: u32,
}

impl Net {
    pub(crate) fn node(&mut self, p: V3) -> u32 {
        self.nodes.push(Node { p, alive: true });
        self.nodes.len() as u32 - 1
    }

    pub(crate) fn add(
        &mut self,
        kind: LineKind,
        (left, right): (u8, u8),
        (a, b): (u32, u32),
        v: Vec<Vx>,
        born: usize,
    ) -> usize {
        self.next_name += 1;
        self.lines.push(Line {
            kind,
            left,
            right,
            a,
            b,
            v,
            sinks_left: false,
            born,
            name: self.next_name,
            squared: false,
            dying: 0,
        });
        self.lines.len() - 1
    }

    /// The lines at each node, and at which end (true: its first point).
    pub(crate) fn star(&self) -> Vec<Vec<(usize, bool)>> {
        let mut star = vec![Vec::new(); self.nodes.len()];
        for (k, l) in self.lines.iter().enumerate() {
            star[l.a as usize].push((k, true));
            star[l.b as usize].push((k, false));
        }
        star
    }

    /// Cut every segment longer than [`SEG_MAX_KM`], melt points closer
    /// than [`SEG_MIN_KM`] (not a staircase's corner, never an end).
    pub(crate) fn thin(&mut self) {
        for l in &mut self.lines {
            let mut out: Vec<Vx> = Vec::with_capacity(l.v.len() + 4);
            out.push(l.v[0]);
            for i in 1..l.v.len() {
                let last = *out.last().expect("one point");
                let here = l.v[i];
                let km = arc_km(last.p, here.p);
                let is_end = i + 1 == l.v.len();
                if km < SEG_MIN_KM && !here.corner && !is_end {
                    continue;
                }
                if km < SEG_MIN_KM && is_end && out.len() > 1 && !last.corner {
                    out.pop();
                }
                let pieces = (km + SEG_MAX_KM - 1) / SEG_MAX_KM;
                let from = *out.last().expect("one point");
                for k in 1..pieces {
                    let mut m = Vx::between(&from, &here);
                    m.p = along(from.p, here.p, k * 1000 / pieces);
                    m.transform = from.transform;
                    out.push(m);
                }
                out.push(here);
            }
            if out.len() < 2 {
                out = vec![l.v[0], *l.v.last().expect("two points")];
            }
            l.v = out;
        }
    }

    /// Remove the lines with one plate on both sides (a plate welded or
    /// absorbed), and the lines left with an end nowhere.
    pub(crate) fn prune(&mut self) {
        loop {
            let before = self.lines.len();
            self.lines.retain(|l| l.left != l.right);
            let star = self.star();
            self.lines.retain(|l| {
                star[l.a as usize].len() > 1 && star[l.b as usize].len() > 1 || l.a == l.b
            });
            if self.lines.len() == before {
                break;
            }
        }
        let star = self.star();
        for (k, n) in self.nodes.iter_mut().enumerate() {
            n.alive = !star[k].is_empty();
        }
    }

    /// Join two lines meeting at a node with nothing else there, when they
    /// are the same kind between the same plates (a trench that ran on, a
    /// front again whole).
    pub(crate) fn join(&mut self) {
        loop {
            let star = self.star();
            let mut done = true;
            for (n, at) in star.iter().enumerate() {
                if at.len() != 2 {
                    continue;
                }
                let (i, j) = (at[0].0, at[1].0);
                if i == j {
                    continue;
                }
                let (li, lj) = (&self.lines[i], &self.lines[j]);
                if li.kind != lj.kind {
                    continue;
                }
                // Orient both so that i ends at n and j starts at n.
                let mut a = li.clone();
                let mut b = lj.clone();
                if a.b as usize != n {
                    reverse(&mut a);
                }
                if b.a as usize != n {
                    reverse(&mut b);
                }
                if a.left != b.left || a.right != b.right {
                    continue;
                }
                if matches!(a.kind, LineKind::Trench | LineKind::Collision)
                    && a.sinks_left != b.sinks_left
                {
                    continue;
                }
                a.v.extend_from_slice(&b.v[1..]);
                a.b = b.b;
                a.born = a.born.min(b.born);
                a.squared &= b.squared;
                self.lines[i] = a;
                self.lines.swap_remove(j);
                self.nodes[n].alive = false;
                done = false;
                break;
            }
            if done {
                break;
            }
        }
    }

    /// Cut line `k` at its point `i` (not an end): a node there, two lines.
    /// Returns the node and the index of the second line.
    pub(crate) fn split(&mut self, k: usize, i: usize) -> (u32, usize) {
        let p = self.lines[k].v[i].p;
        let node = self.node(p);
        let mut second = self.lines[k].clone();
        second.v = self.lines[k].v[i..].to_vec();
        second.a = node;
        self.next_name += 1;
        second.name = self.next_name;
        self.lines[k].v.truncate(i + 1);
        self.lines[k].b = node;
        self.lines.push(second);
        (node, self.lines.len() - 1)
    }

    /// Melt lines shorter than [`SEG_MIN_KM`]: their two nodes become one.
    pub(crate) fn melt_short(&mut self) {
        while let Some(k) = self
            .lines
            .iter()
            .position(|l| l.a != l.b && l.km() < SEG_MIN_KM)
        {
            let (a, b) = (self.lines[k].a, self.lines[k].b);
            let p = mid(self.nodes[a as usize].p, self.nodes[b as usize].p);
            self.lines.swap_remove(k);
            self.nodes[a as usize].p = p;
            self.nodes[b as usize].alive = false;
            for l in &mut self.lines {
                if l.a == b {
                    l.a = a;
                }
                if l.b == b {
                    l.b = a;
                }
                if l.a == a {
                    l.v[0].p = p;
                }
                if l.b == a {
                    let n = l.v.len();
                    l.v[n - 1].p = p;
                }
            }
        }
        self.lines.retain(|l| l.a != l.b || l.km() > 3 * SEG_MIN_KM);
    }

    /// Every crossing between two lines' segments (not at a shared
    /// point), found through a coarse grid of the segments' midpoints.
    pub(crate) fn crossings(&self) -> Vec<Cross> {
        const BIN: i64 = ONE / 50;
        let key = |x: V3| {
            (
                x[0].div_euclid(BIN),
                x[1].div_euclid(BIN),
                x[2].div_euclid(BIN),
            )
        };
        let mut bins: std::collections::HashMap<(i64, i64, i64), Vec<(u32, u32)>> =
            std::collections::HashMap::default();
        for (k, l) in self.lines.iter().enumerate() {
            for i in 0..l.v.len() - 1 {
                bins.entry(key(mid(l.v[i].p, l.v[i + 1].p)))
                    .or_default()
                    .push((k as u32, i as u32));
            }
        }
        let mut out = Vec::new();
        for (k, l) in self.lines.iter().enumerate() {
            for i in 0..l.v.len() - 1 {
                let (a, b) = (l.v[i].p, l.v[i + 1].p);
                let (x, y, z) = key(mid(a, b));
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            let Some(there) = bins.get(&(x + dx, y + dy, z + dz)) else {
                                continue;
                            };
                            for &(k2, i2) in there {
                                let (k2, i2) = (k2 as usize, i2 as usize);
                                if (k2, i2) <= (k, i) || (k2 == k && i2 <= i + 1) {
                                    continue;
                                }
                                let l2 = &self.lines[k2];
                                let (p, q) = (l2.v[i2].p, l2.v[i2 + 1].p);
                                if p == a || p == b || q == a || q == b {
                                    continue;
                                }
                                if crosses(a, b, p, q) {
                                    let t = crossing_at(a, b, p, q);
                                    out.push(Cross {
                                        k,
                                        i,
                                        t,
                                        k2,
                                        i2,
                                        t2: crossing_at(p, q, a, b),
                                        x: along(a, b, t),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Lines that cross after a step mend, as the plates' rigid motions
    /// say: two lines from one node that cross near it (the wedge of
    /// plate between them turned inside out) meet at their crossing, the
    /// node moved there; two lines that cross twice with a plate between
    /// them (a strip of plate gone, a ridge come to a trench) leave the
    /// stronger line between the two plates now beside each other, the
    /// other's piece beyond it gone. Returns the crossings left.
    pub(crate) fn untangle(&mut self) -> usize {
        let mut left = 0;
        for _ in 0..40 {
            let all = self.crossings();
            left = all.len();
            if all.is_empty() {
                break;
            }
            if !self.mend_one(&all) {
                break;
            }
        }
        left
    }

    fn mend_one(&mut self, all: &[Cross]) -> bool {
        // A line across itself: the loop is cut out.
        if let Some(c) = all.iter().find(|c| c.k == c.k2) {
            let l = &mut self.lines[c.k];
            let (i, i2) = (c.i.min(c.i2), c.i.max(c.i2));
            let mut x = Vx::between(&l.v[i], &l.v[i + 1]);
            x.p = c.x;
            let mut v = l.v[..=i].to_vec();
            v.push(x);
            v.extend_from_slice(&l.v[i2 + 1..]);
            l.v = v;
            return true;
        }
        // Two lines from one node across each other: the lens between the
        // node and the crossing nearest it closes.
        for c in all {
            let (l, l2) = (&self.lines[c.k], &self.lines[c.k2]);
            let shared = [l.a, l.b].into_iter().filter(|&x| x == l2.a || x == l2.b);
            let Some(node) = shared.min_by_key(|&nd| arc_km(self.nodes[nd as usize].p, c.x)) else {
                continue;
            };
            let at = self.nodes[node as usize].p;
            let nearer = all
                .iter()
                .any(|d| d.k == c.k && d.k2 == c.k2 && arc_km(at, d.x) < arc_km(at, c.x));
            if nearer {
                continue;
            }
            // Near the node (a junction that moved apart from where its
            // lines now meet): the node moves to their crossing.
            if arc_km(at, c.x) <= NODE_SLIDE_KM {
                let x = c.x;
                cut_to(&mut self.lines[c.k], node, c.i, x);
                cut_to(&mut self.lines[c.k2], node, c.i2, x);
                self.nodes[node as usize].p = x;
                for l in &mut self.lines {
                    if l.a == node {
                        l.v[0].p = x;
                    }
                    if l.b == node {
                        let m = l.v.len();
                        l.v[m - 1].p = x;
                    }
                }
                return true;
            }
            let end = |l: &Line| {
                if l.a == node {
                    (0, 0)
                } else {
                    (l.v.len() - 2, 1000)
                }
            };
            let ((i, t), (i2, t2)) = (end(l), end(l2));
            let c0 = Cross {
                k: c.k,
                i,
                t,
                k2: c.k2,
                i2,
                t2,
                x: at,
            };
            if self.pinch(&c0, c, Some(node)) {
                return true;
            }
        }
        // Two crossings of the same two lines: a lens.
        for c in all {
            let mut pair: Vec<&Cross> = all.iter().filter(|d| d.k == c.k && d.k2 == c.k2).collect();
            if pair.len() < 2 {
                continue;
            }
            pair.sort_by_key(|d| (d.i, d.t));
            if self.pinch(pair[0], pair[1], None) {
                return true;
            }
        }
        false
    }

    /// The lens between two crossings `c1`, `c2` of the same two lines
    /// closes (see [`Net::untangle`]).
    fn pinch(&mut self, c1: &Cross, c2: &Cross, node: Option<u32>) -> bool {
        let (k, k2) = (c1.k, c1.k2);
        let (l, l2) = (self.lines[k].clone(), self.lines[k2].clone());
        let (l, l2) = (&l, &l2);
        let shared: Vec<u8> = [l.left, l.right]
            .into_iter()
            .filter(|&p| p == l2.left || p == l2.right)
            .collect();
        if shared.len() != 1 {
            return false;
        }
        let p = shared[0];
        if std::env::var_os("RIGID_DEBUG").is_some() {
            eprintln!(
                "  pinch {:?} {:?} at {},{} and {},{}",
                l.kind,
                l2.kind,
                latitude(c1.x),
                longitude(c1.x),
                latitude(c2.x),
                longitude(c2.x)
            );
            eprintln!(
                "   l {}|{} {}-{} n{} c1 {:?} c2 {:?}; l2 {}|{} {}-{} n{} c1 {} {} c2 {} {} node {:?}",
                l.left,
                l.right,
                l.a,
                l.b,
                l.v.len(),
                (c1.i, c1.t),
                (c2.i, c2.t),
                l2.left,
                l2.right,
                l2.a,
                l2.b,
                l2.v.len(),
                c1.i2,
                c1.t2,
                c2.i2,
                c2.t2,
                node
            );
        }
        let rank = |l: &Line| match l.kind {
            LineKind::Trench => 3,
            LineKind::Collision => 2,
            LineKind::Front => 1,
            LineKind::Ridge => 0,
        };
        let k_wins = (rank(l), std::cmp::Reverse(l.name)) >= (rank(l2), std::cmp::Reverse(l2.name));
        let n1 = node.unwrap_or_else(|| self.node(c1.x));
        let n2 = self.node(c2.x);
        // Each line cut at the two crossings: its first, middle, last.
        let cuts = |line: &Line, at: [(usize, i64, u32); 2]| -> [Line; 3] {
            let mut at = at;
            at.sort_by_key(|a| (a.0, a.1));
            let piece = |from: Option<(usize, u32)>, to: Option<(usize, u32)>| {
                let mut out = line.clone();
                let mut v = Vec::new();
                let start = match from {
                    Some((i, nd)) => {
                        let mut e = Vx::at(self.nodes[nd as usize].p);
                        e.transform = line.v[i].transform;
                        e.slab_km = line.v[i].slab_km;
                        e.slab_age = line.v[i].slab_age;
                        v.push(e);
                        out.a = nd;
                        i + 1
                    }
                    None => 0,
                };
                let end = match to {
                    Some((i, _)) => i + 1,
                    None => line.v.len(),
                };
                v.extend_from_slice(&line.v[start..end.max(start)]);
                if let Some((i, nd)) = to {
                    let mut e = Vx::at(self.nodes[nd as usize].p);
                    e.slab_km = line.v[i].slab_km;
                    e.slab_age = line.v[i].slab_age;
                    v.push(e);
                    out.b = nd;
                }
                out.v = v;
                out
            };
            [
                piece(None, Some((at[0].0, at[0].2))),
                piece(Some((at[0].0, at[0].2)), Some((at[1].0, at[1].2))),
                piece(Some((at[1].0, at[1].2)), None),
            ]
        };
        let [a1, am, a2] = cuts(l, [(c1.i, c1.t, n1), (c2.i, c2.t, n2)]);
        let [b1, bm, b2] = cuts(l2, [(c1.i2, c1.t2, n1), (c2.i2, c2.t2, n2)]);
        let (mut keep, other, rest) = if k_wins {
            (am, &bm, [a1, a2, b1, b2])
        } else {
            (bm, &am, [b1, b2, a1, a2])
        };
        // The kept piece now parts the two plates beside the lost one.
        let q = if other.left == p {
            other.right
        } else {
            other.left
        };
        if keep.left == p {
            keep.left = q;
        } else {
            keep.right = q;
        }
        let mut new_lines: Vec<Line> = Vec::new();
        for (idx, line) in self.lines.iter().enumerate() {
            if idx != k && idx != k2 {
                new_lines.push(line.clone());
            }
        }
        for piece in rest.iter().chain(std::iter::once(&keep)) {
            if std::env::var_os("RIGID_DEBUG").is_some() {
                eprintln!(
                    "   piece {:?} {}|{} {}-{} n{} km{}",
                    piece.kind,
                    piece.left,
                    piece.right,
                    piece.a,
                    piece.b,
                    piece.v.len(),
                    piece.km()
                );
            }
        }
        for mut piece in rest.into_iter().chain(std::iter::once(keep)) {
            if piece.v.len() < 2 || piece.left == piece.right || piece.km() == 0 {
                continue;
            }
            self.next_name += 1;
            piece.name = self.next_name;
            new_lines.push(piece);
        }
        self.lines = new_lines;
        self.prune();
        true
    }

    /// Give plate `from`'s lines to plate `to`.
    pub(crate) fn rename(&mut self, from: u8, to: u8) {
        for l in &mut self.lines {
            if l.left == from {
                l.left = to;
            }
            if l.right == from {
                l.right = to;
            }
        }
    }
}

/// A junction whose lines cross this near it moves to where they cross,
/// km (a step's motion of a junction).
const NODE_SLIDE_KM: i64 = 400;

/// Two lines' segments that cross: line `k`'s segment `i` at `t` ‰ of
/// it, line `k2`'s `i2` at `t2`, at `x`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cross {
    pub(crate) k: usize,
    pub(crate) i: usize,
    pub(crate) t: i64,
    pub(crate) k2: usize,
    pub(crate) i2: usize,
    pub(crate) t2: i64,
    pub(crate) x: V3,
}

/// Line `l` cut at the crossing on its segment `i` (point `x`), keeping
/// the part away from `node`, which now ends at `x`.
fn cut_to(l: &mut Line, node: u32, i: usize, x: V3) {
    let mut end = Vx::at(x);
    if l.a == node {
        end.transform = l.v[i].transform;
        let mut v = vec![end];
        v.extend_from_slice(&l.v[i + 1..]);
        l.v = v;
    } else {
        let mut v = l.v[..=i].to_vec();
        v.push(end);
        l.v = v;
    }
}

/// A line turned end for end: its sides swap.
pub(crate) fn reverse(l: &mut Line) {
    l.v.reverse();
    // The transform flag belongs to the piece after a point: shift it.
    let n = l.v.len();
    let flags: Vec<bool> = l.v.iter().map(|x| x.transform).collect();
    for i in 0..n {
        l.v[i].transform = if i + 1 < n { flags[i + 1] } else { false };
    }
    std::mem::swap(&mut l.a, &mut l.b);
    std::mem::swap(&mut l.left, &mut l.right);
    l.sinks_left = !l.sinks_left;
}
