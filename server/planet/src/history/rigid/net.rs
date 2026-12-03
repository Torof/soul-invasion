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
/// Points this close, in units of the unit sphere at [`ONE`] (some 20 m),
/// are one point where lines cross.
pub(crate) const SNAP: i64 = 3;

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
    /// Continental crust came to a trench and holds its slab up: nothing
    /// sinks, the slab necks and breaks off, and the line becomes a
    /// suture (a front). Moves with the plate that rides.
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
    /// Light crust that came to the hinge here, its cross-section, km²
    /// per km of line: its buoyancy holds the slab up
    /// ([`forces::held_net`]).
    pub(crate) crust_in: i32,
    /// Front: how long its floor has been pushed harder than it holds,
    /// ticks.
    pub(crate) pressed: u32,
    /// Front: the push across it at the last step, ‰ of what it holds.
    pub(crate) load: i32,
    /// Collision: how long its slab has been held up by the crust it
    /// swallowed, ticks (it necks, then breaks off).
    pub(crate) held: u32,
    /// Trench: how long the arc behind it has been pulled apart (positive)
    /// or pushed together (negative) harder than it holds, ticks
    /// ([`super::backarc`]).
    pub(crate) strained: i32,
    /// Trench and collision: ticks since its slab broke off here (0: it
    /// has not); a tear's tip while young ([`super::tear`]).
    pub(crate) torn: u32,
    /// Ticks the tear has been running toward this point.
    pub(crate) tear: u32,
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
            held: 0,
            strained: 0,
            torn: 0,
            tear: 0,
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
            held: a.held.max(b.held),
            strained: if a.strained.signum() == b.strained.signum() {
                if a.strained.abs() <= b.strained.abs() {
                    a.strained
                } else {
                    b.strained
                }
            } else {
                0
            },
            torn: if a.torn > 0 && b.torn > 0 {
                a.torn.min(b.torn)
            } else {
                0
            },
            tear: a.tear.min(b.tear),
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
    /// The pole of the parting it was last laid square to.
    pub(crate) pole: V3,
    /// How long it has been dying, ticks (a ridge closing, a trench
    /// parting).
    pub(crate) dying: u32,
    /// Front: a suture, what is left of a collision whose slab broke off.
    pub(crate) sutured: bool,
    /// Suture: how long its plates have neither closed nor parted across
    /// it, ticks.
    pub(crate) still: u32,
    /// A back-arc, the line through an arc that parts a fore-arc
    /// microplate from the plate behind it ([`super::backarc`]): its
    /// microplate (the plate that rides the trench in front of it), else
    /// [`NONE`]. It holds what an arc's hot lithosphere holds, and its
    /// microplate welds back once it is quiet; the line is a back-arc no
    /// more once that plate is gone (welded, swallowed).
    pub(crate) fore: u8,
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

    /// Whether it is a back-arc.
    pub(crate) fn backarc(&self) -> bool {
        self.fore != NONE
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
            pole: [0; 3],
            dying: 0,
            sutured: false,
            still: 0,
            fore: NONE,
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
                if a.fore == NONE {
                    a.fore = b.fore;
                }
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
        // Every segment sits in each bin its box touches, so a long one
        // is never missed; a pair is tried once, in the first bin the two
        // share.
        const BIN: i64 = ONE / 50;
        let mut segs: Vec<(usize, usize, [i64; 3])> = Vec::new();
        let mut bins: std::collections::HashMap<(i64, i64, i64), Vec<u32>> =
            std::collections::HashMap::default();
        for (k, l) in self.lines.iter().enumerate() {
            for i in 0..l.v.len() - 1 {
                let (a, b) = (l.v[i].p, l.v[i + 1].p);
                let lo: [i64; 3] = std::array::from_fn(|d| a[d].min(b[d]).div_euclid(BIN));
                let hi: [i64; 3] = std::array::from_fn(|d| a[d].max(b[d]).div_euclid(BIN));
                let s = segs.len() as u32;
                segs.push((k, i, lo));
                for x in lo[0]..=hi[0] {
                    for y in lo[1]..=hi[1] {
                        for z in lo[2]..=hi[2] {
                            bins.entry((x, y, z)).or_default().push(s);
                        }
                    }
                }
            }
        }
        let keys: Vec<&(i64, i64, i64)> = bins.keys().collect();
        let found = super::par::runs(keys.len(), |r| {
            let mut out = Vec::new();
            for key in &keys[r] {
                let there = &bins[*key];
                for (n, &s1) in there.iter().enumerate() {
                    for &s2 in &there[n + 1..] {
                        let (sa, sb) = (&segs[s1 as usize], &segs[s2 as usize]);
                        let first = (
                            sa.2[0].max(sb.2[0]),
                            sa.2[1].max(sb.2[1]),
                            sa.2[2].max(sb.2[2]),
                        );
                        if first != **key {
                            continue;
                        }
                        let ((k, i), (k2, i2)) = if (sa.0, sa.1) < (sb.0, sb.1) {
                            ((sa.0, sa.1), (sb.0, sb.1))
                        } else {
                            ((sb.0, sb.1), (sa.0, sa.1))
                        };
                        if k2 == k && i2 <= i + 1 {
                            continue;
                        }
                        let (a, b) = (self.lines[k].v[i].p, self.lines[k].v[i + 1].p);
                        let l2 = &self.lines[k2];
                        let (p, q) = (l2.v[i2].p, l2.v[i2 + 1].p);
                        if p == a || p == b || q == a || q == b {
                            continue;
                        }
                        if crosses(a, b, p, q) {
                            out.push(Cross {
                                k,
                                i,
                                t: crossing_fine(a, b, p, q),
                                k2,
                                i2,
                                t2: crossing_fine(p, q, a, b),
                                x: {
                                    // A crossing a few metres from a
                                    // segment's end is at that end: no
                                    // sliver of no width.
                                    let x = crossing_point(a, b, p, q);
                                    let near = |e: V3| (0..3).all(|d| (e[d] - x[d]).abs() <= SNAP);
                                    [a, b, p, q].into_iter().find(|&e| near(e)).unwrap_or(x)
                                },
                            });
                        }
                    }
                }
            }
            out
        });
        let mut out: Vec<Cross> = found.into_iter().flatten().collect();
        out.sort_unstable_by_key(|c| (c.k, c.i, c.k2, c.i2));
        out
    }

    /// Give plate `from`'s lines to plate `to`.
    pub(crate) fn rename(&mut self, from: u8, to: u8) {
        for l in &mut self.lines {
            if l.fore == from {
                l.fore = NONE;
            }
            if l.left == from {
                l.left = to;
            }
            if l.right == from {
                l.right = to;
            }
        }
    }
}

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
