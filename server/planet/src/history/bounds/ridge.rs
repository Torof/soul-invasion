//! The ridge: a line that remembers, with its transform faults (version
//! 24, the lead's 29 November: a boundary is a consequence, born, living
//! and dying for a named cause, never guessed again at each step).
//!
//! Until version 23 a ridge was no object: an edge was called a ridge at
//! each step wherever its two plates parted faster than 8 mm a year, and
//! a fault wherever they slid; any cell the grid left empty between two
//! plates was filled with new floor and given to the plate most of its
//! neighbours belonged to (a vote). 15.5 of the 23 ridges a planet saw
//! were born of an edge read again ("a fault became a ridge"), a fault
//! lived 2 steps in the median, and the steps of a ridge were drawn at
//! random by the detail stage.
//!
//! A ridge is now a line of **crests**, carried halfway between its two
//! plates (the floor is added as much on each side), each crest
//! standing for a length of the line:
//!
//! - **born for a cause** ([`RidgeBirth`]): the start's ocean plates
//!   parting along the edges they were drawn with; a rift that cut its
//!   plate, whose two sides part; two plates parting along an edge that
//!   was already a boundary between them (a fault the motion turned to
//!   open, a front or a dead trench pulled apart, a new pair after a
//!   third plate moved off), with what the edge was;
//! - **written once, in segments and steps**: where it is born the line
//!   is read along the parting, pulled taut first as a crack runs
//!   (`taut`, version 25: the grid's teeth are not the tear's); a
//!   segment runs square to the parting and keeps on while the line
//!   stays within a cell of it; where it leaves that band a step begins: a
//!   **transform fault**, along the parting, to the next segment. Each
//!   segment has its own name, for good, and each bit of floor born of
//!   it carries that name: the line between two segments' floors is a
//!   fracture zone, the transform's scar, carried with the floor;
//! - **new floor is born at its line**: a cell left empty between its
//!   two plates is the floor of the plate on whose side of the nearest
//!   segment it lies;
//! - **lengthens at its tips** where the same two plates part beyond;
//! - **dies for a cause**: where its plates close across it (it is no
//!   ridge any more), crest by crest where a trench has swallowed it,
//!   or where the plates' bookkeeping took its edge away (counted).
//!
//! A ridge that stops opening and does not close stays a ridge (a slow
//! or resting one): nothing makes it something else. A fault that no
//! ridge carries is still read at each step from the plates' motion, as
//! before: only the transform faults of ridges are objects so far.

use super::trench::{BREAK_KM, TEAR_ROOM_KM, ahead, chain, side_line, sides, taut};
use super::*;

/// The grid's view of a crest: the edge cell is a ridge's segment, or a
/// transform fault of a ridge.
pub(in crate::history) const SEGMENT: u8 = 1;
pub(in crate::history) const STEP: u8 = 2;
/// A crest finds its edge, or a side of the grid finds its crest, no
/// farther than this, km.
const NEAR_KM: i64 = 3 * CELL_KM / 2;
/// Crests along a transform fault, one every this, km, at least one.
const STEP_EVERY_KM: i64 = CELL_KM / 2;

/// Why a ridge was born.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RidgeBirth {
    /// The plates of the start part along the edges they were drawn
    /// with (the start is decided by us).
    Start,
    /// A rift cut its plate in two, and the two sides part.
    Rift,
    /// Two plates part along an edge that was a boundary between them
    /// already (what it was: [`RidgePoint::was`]).
    Parted,
}

/// A point of a ridge's line.
#[derive(Debug, Clone, Copy)]
pub(in crate::history) struct Crest {
    pub(in crate::history) ridge: u32,
    /// The two plates: `b` lies on the side `normal` points to.
    pub(in crate::history) a: u8,
    pub(in crate::history) b: u8,
    pub(in crate::history) pos: V3,
    pub(in crate::history) normal: V3,
    /// Its segment's name (a step: the segment it leaves).
    pub(in crate::history) seg: u32,
    /// Whether it stands on a transform fault, not on a segment.
    pub(in crate::history) step: bool,
}

/// What a ridge is, beyond its crests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::history) struct Ridge {
    pub(in crate::history) born_my: u16,
    pub(in crate::history) birth: RidgeBirth,
    /// What the edge was where it was born (`Kind as u8 + 1`, 0: none).
    pub(in crate::history) was: u8,
}

/// A crest as the history keeps it at a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RidgePoint {
    /// Its ridge's number.
    pub ridge: u32,
    /// Why that ridge was born.
    pub birth: RidgeBirth,
    /// When, millions of years before today.
    pub born_my: u16,
    /// What the edge was where it was born (`Kind as u8 + 1`, 0: none).
    pub was: u8,
    /// The plate on the side `normal` points away from.
    pub a: u8,
    /// The plate on the side `normal` points to.
    pub b: u8,
    /// Where it stands.
    pub at: V3,
    /// Square to the line, toward `b`.
    pub normal: V3,
    /// Its segment's name, for good.
    pub seg: u32,
    /// Whether it stands on a transform fault.
    pub step: bool,
}

/// What happened to the ridges at a step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RidgeLog {
    /// Ridges born: of the start, of a rift, along an edge that was
    /// already a boundary.
    pub born: [u32; 3],
    /// Of those born along an edge: what it was (a fault, nothing read
    /// (a front, or a pair new to each other), a trench, a collision).
    pub born_was: [u32; 4],
    /// Crests added at a ridge's tip, its plates parting beyond.
    pub lengthened: u32,
    /// Ridges dead: their plates close across them.
    pub closed: u32,
    /// Crests lost where a trench swallowed them.
    pub swallowed: u32,
    /// Crests lost with no edge of their plates near them (the plates'
    /// bookkeeping moved it, or a third plate took the place).
    pub lost: u32,
    /// Cells of new floor given by the side of a ridge's line.
    pub by_line: u32,
    /// Cells of new floor with no ridge near: given by the vote of their
    /// neighbours (the rule that stood until version 23).
    pub by_vote: u32,
    /// Segments written at this step.
    pub segments: u32,
    /// Transform faults written at this step.
    pub steps: u32,
}

/// What a step's reading of the ridges needs of the world.
pub(in crate::history) struct RidgeView<'a> {
    pub(in crate::history) sphere: &'a Sphere,
    pub(in crate::history) plate: &'a [u8],
    pub(in crate::history) group: &'a [u8; MAXP],
    pub(in crate::history) omega: &'a [V3],
    pub(in crate::history) edge: &'a Facing,
    pub(in crate::history) alias: &'a [u8; MAXP],
    /// The trenches' view of the cells (`SINKS`, `RIDES`).
    pub(in crate::history) trench: &'a [u8],
    /// The kinds of the cells at the step before.
    pub(in crate::history) last_kind: &'a [u8],
    /// The pairs of plates a rift has cut apart (lower name first).
    pub(in crate::history) rifted: &'a [(u8, u8)],
    /// The plates move for the first time: the start's edges part.
    pub(in crate::history) first: bool,
    pub(in crate::history) now_my: u16,
}

/// The ridges of a planet.
#[derive(Default, Clone)]
pub(in crate::history) struct Ridges {
    pub(in crate::history) crests: Vec<Crest>,
    pub(in crate::history) known: Vec<Ridge>,
    pub(in crate::history) next_seg: u32,
    pub(in crate::history) log: RidgeLog,
    /// The cells of new floor no ridge was near to make at this step
    /// (they went by the vote): where plates have truly parted.
    pub(in crate::history) opened: Vec<bool>,
}

/// A side of the grid between two plates that part, with no crest.
struct Opening {
    c: usize,
    n: usize,
    at: V3,
    /// From `c` toward `n`.
    normal: V3,
    /// New floor opened beside it (or its plates part by a named cause).
    parted: bool,
}

/// How fast `b` moves away from `a` across a line at `x` whose normal
/// toward `b` is `n`, µm a year.
fn opening(omega: &[V3], a: u8, b: u8, x: V3, n: V3) -> i64 {
    dot(
        sub(cross(omega[b as usize], x), cross(omega[a as usize], x)),
        n,
    )
}

impl Ridges {
    /// The plates have turned: each crest halfway between its two plates
    /// (the floor is added as much on each side).
    pub(in crate::history) fn turn(&mut self, turn: &[M3]) {
        for c in &mut self.crests {
            let (ra, rb) = (&turn[c.a as usize], &turn[c.b as usize]);
            c.pos = normalize(add(apply(ra, c.pos), apply(rb, c.pos)));
            c.normal = normalize(tangent(
                c.pos,
                add(apply(ra, c.normal), apply(rb, c.normal)),
            ));
        }
    }

    /// A plate's name is gone (`World::free_names`): its crests pass to
    /// the plate that took it in, or go with it.
    pub(in crate::history) fn rename(&mut self, p: u8, heir: Option<u8>) {
        match heir {
            Some(heir) => {
                for c in &mut self.crests {
                    if c.a == p {
                        c.a = heir;
                    }
                    if c.b == p {
                        c.b = heir;
                    }
                }
                self.crests.retain(|c| c.a != c.b);
            }
            None => self.crests.retain(|c| c.a != p && c.b != p),
        }
    }

    /// The crests in each cell.
    pub(in crate::history) fn seats(&self, sphere: &Sphere) -> Vec<Vec<u32>> {
        let mut at = vec![Vec::new(); CELLS];
        for (k, c) in self.crests.iter().enumerate() {
            at[sphere.cell_of(c.pos)].push(k as u32);
        }
        at
    }

    /// The crests in a cell and in the two rings around it.
    fn around<'a>(
        sphere: &'a Sphere,
        seats: &'a [Vec<u32>],
        q: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        let mut cells = vec![q];
        for &(m, _) in &sphere.links[q] {
            cells.push(m as usize);
            cells.extend(sphere.links[m as usize].iter().map(|l| l.0 as usize));
        }
        cells.sort_unstable();
        cells.dedup();
        cells
            .into_iter()
            .flat_map(move |m| seats[m].iter().map(|&k| k as usize))
    }

    /// The plate whose new floor an empty cell `q` is, by the side of
    /// the nearest crest (a segment's, or a transform step's: version
    /// 25) of a ridge whose plates are both among `around` (the plates
    /// beside it), and the segment's name.
    pub(in crate::history) fn owner(
        &self,
        sphere: &Sphere,
        seats: &[Vec<u32>],
        q: usize,
        around: &[u8],
    ) -> Option<(u8, u32)> {
        let x = sphere.centre[q];
        let k = Self::around(sphere, seats, q)
            .filter(|&k| {
                let c = &self.crests[k];
                around.contains(&c.a) || around.contains(&c.b)
            })
            .min_by_key(|&k| (km_between(self.crests[k].pos, x), k))?;
        let c = &self.crests[k];
        let side = dot(sub(x, c.pos), c.normal);
        Some((if side > 0 { c.b } else { c.a }, c.seg))
    }

    /// Each ridge's crests in order along its line, cut where two
    /// neighbours lie more than [`BREAK_KM`] apart.
    fn stretches(&self) -> Vec<Vec<usize>> {
        let mut of: Vec<Vec<usize>> = vec![Vec::new(); self.known.len()];
        for (k, c) in self.crests.iter().enumerate() {
            of[c.ridge as usize].push(k);
        }
        let mut out = Vec::new();
        for ks in of.into_iter().filter(|ks| !ks.is_empty()) {
            let at: Vec<V3> = ks.iter().map(|&k| self.crests[k].pos).collect();
            let order = chain(&at);
            let mut run = vec![ks[order[0]]];
            for w in order.windows(2) {
                if km_between(at[w[0]], at[w[1]]) > BREAK_KM {
                    out.push(std::mem::take(&mut run));
                }
                run.push(ks[w[1]]);
            }
            out.push(run);
        }
        out
    }

    /// A tear line written as a ridge's crests (version 24): pulled taut
    /// (version 25), then read along the parting of its two plates, a
    /// segment square to it keeps on while the line stays within
    /// [`TEAR_ROOM_KM`] of it; beyond, a step (a
    /// transform fault, along the parting) leads to the next segment.
    /// `line`: the points in order; `from`: a crest the line runs on
    /// from (a tip), whose segment it continues while it can.
    fn write(
        &mut self,
        line: &[V3],
        (a, b): (u8, u8),
        omega: &[V3],
        ridge: u32,
        from: Option<Crest>,
    ) -> Vec<Crest> {
        let turn = sub(omega[b as usize], omega[a as usize]);
        // The way the plates part at a point: `b` moves along it.
        let way = |x: V3| {
            let w = cross(turn, x);
            if norm(w) == 0 {
                [0; 3]
            } else {
                normalize(tangent(x, w))
            }
        };
        // (Version 25: the line is the tear's, the shortest within the
        // floor that opened, not the grid's sides one by one: `taut`.)
        let pulled = taut(
            line,
            &vec![[0; 3]; line.len()],
            from.map(|f| f.pos),
            TEAR_ROOM_KM,
        );
        let mut pts: Vec<V3> = from.iter().map(|f| f.pos).collect();
        pts.extend(pulled.iter().map(|p| p.0));
        // How far along the parting each point lies from the first,
        // km: summed step by step, as the line runs.
        let mut off = vec![0_i64; pts.len()];
        for i in 1..pts.len() {
            let d = sub(pts[i], pts[i - 1]);
            off[i] = off[i - 1] + dot(d, way(pts[i - 1])) * RADIUS_KM / ONE;
        }
        // The segments: runs of points within the floor that opened
        // ([`TEAR_ROOM_KM`]: version 25; half a cell until then, read on
        // the grid's sides) of their first's place along the parting.
        let mut seg_of = vec![0_usize; pts.len()];
        let mut first = 0;
        let mut segs = 1;
        for i in 1..pts.len() {
            if (off[i] - off[first]).abs() > TEAR_ROOM_KM {
                first = i;
                segs += 1;
            }
            seg_of[i] = segs - 1;
        }
        // Each segment straight, at the mean of its points' places
        // along the parting (a segment run on from a tip stays on the
        // tip's line).
        let mut mean = vec![(0_i64, 0_i64); segs];
        for i in 0..pts.len() {
            mean[seg_of[i]].0 += off[i];
            mean[seg_of[i]].1 += 1;
        }
        let mut mean: Vec<i64> = mean.iter().map(|m| m.0 / m.1.max(1)).collect();
        if from.is_some() {
            mean[0] = 0;
        }
        let names: Vec<u32> = (0..segs)
            .map(|s| match from {
                Some(f) if s == 0 => f.seg,
                _ => {
                    self.next_seg += 1;
                    self.log.segments += 1;
                    self.next_seg - 1
                }
            })
            .collect();
        let mut out: Vec<Crest> = Vec::new();
        let skip = usize::from(from.is_some());
        for i in 0..pts.len() {
            let s = seg_of[i];
            let x = pts[i];
            if i > 0 && seg_of[i - 1] != s {
                // A step, from the segment before to this one, along
                // the parting, at the place the line left it.
                let start = step(pts[i - 1], way(pts[i - 1]), mean[s - 1] - off[i - 1]);
                let across = mean[s] - mean[s - 1];
                let n = (across.abs() / STEP_EVERY_KM).max(1);
                for j in 1..=n {
                    let at = step(start, way(start), across * j / (n + 1));
                    out.push(Crest {
                        ridge,
                        a,
                        b,
                        pos: at,
                        normal: [0; 3],
                        seg: names[s - 1],
                        step: true,
                    });
                }
                self.log.steps += 1;
            }
            if i < skip {
                continue;
            }
            let at = step(x, way(x), mean[s] - off[i]);
            out.push(Crest {
                ridge,
                a,
                b,
                pos: at,
                normal: way(at),
                seg: names[s],
                step: false,
            });
        }
        // A step's normal: square to its line (along the parting),
        // toward `b`, as the segments' are (on the line's own left,
        // turned as theirs).
        let left = |k: usize| {
            let (p, q) = (
                out[k.saturating_sub(1)].pos,
                out[(k + 1).min(out.len() - 1)].pos,
            );
            normalize(tangent(out[k].pos, cross(out[k].pos, sub(q, p))))
        };
        let turned: i64 = (0..out.len())
            .filter(|&k| !out[k].step && out.len() > 1)
            .map(|k| dot(left(k), out[k].normal).signum())
            .sum();
        let normals: Vec<Option<V3>> = (0..out.len())
            .map(|k| {
                out[k].step.then(|| {
                    let x = out[k].pos;
                    let w = way(x);
                    let across = if w == [0; 3] {
                        left(k)
                    } else {
                        normalize(cross(x, w))
                    };
                    let n = if dot(across, left(k)) < 0 {
                        across.map(|v| -v)
                    } else {
                        across
                    };
                    if turned < 0 { n.map(|v| -v) } else { n }
                })
            })
            .collect();
        for (c, n) in out.iter_mut().zip(normals) {
            if let Some(n) = n {
                c.normal = n;
            }
        }
        out
    }

    /// The ridges at a step: each crest finds its two plates on the
    /// grid, the ridges whose plates close across them die, ridges are
    /// born where two plates part along an edge no crest stands on, and
    /// lengthen at their tips. Gives the grid's view of them (each edge
    /// cell: 0, [`SEGMENT`] or [`STEP`]).
    pub(in crate::history) fn read(&mut self, w: &RidgeView) -> Vec<u8> {
        let sphere = w.sphere;
        self.log = RidgeLog {
            by_line: self.log.by_line,
            by_vote: self.log.by_vote,
            ..RidgeLog::default()
        };
        self.seat(w);
        self.close(w);
        self.bear(w);
        let mut role = vec![0_u8; CELLS];
        for c in &self.crests {
            let q = sphere.cell_of(c.pos);
            let mut mark = |m: usize| {
                let (p, o) = (w.plate[m], w.edge.other[m]);
                if o == NONE || !((p, o) == (c.a, c.b) || (p, o) == (c.b, c.a)) {
                    return;
                }
                if km_between(sphere.centre[m], c.pos) > NEAR_KM {
                    return;
                }
                if c.step {
                    if role[m] == 0 {
                        role[m] = STEP;
                    }
                } else {
                    role[m] = SEGMENT;
                }
            };
            mark(q);
            for &(m, _) in &sphere.links[q] {
                mark(m as usize);
            }
        }
        role
    }

    /// Each crest finds its edge: a side of the grid between its two
    /// plates (one of them at least as it knew them: a plate cut in two
    /// keeps its ridge) within [`NEAR_KM`]. With none it is lost: where
    /// a trench stands beside, the trench has swallowed it.
    fn seat(&mut self, w: &RidgeView) {
        let sphere = w.sphere;
        let mut kept = Vec::with_capacity(self.crests.len());
        for mut c in std::mem::take(&mut self.crests) {
            c.a = alias_of(w.alias, c.a);
            c.b = alias_of(w.alias, c.b);
            let q = sphere.cell_of(c.pos);
            let mut cells = vec![q];
            for &(m, _) in &sphere.links[q] {
                cells.push(m as usize);
                cells.extend(sphere.links[m as usize].iter().map(|l| l.0 as usize));
            }
            cells.sort_unstable();
            cells.dedup();
            let found = cells
                .iter()
                .flat_map(|&x| sides(sphere, x).map(move |n| (x, n)))
                .filter_map(|(x, n)| {
                    let (p, o) = (w.plate[x], w.plate[n]);
                    if p == o || w.group[p as usize] == w.group[o as usize] {
                        return None;
                    }
                    let at = normalize(add(sphere.centre[x], sphere.centre[n]));
                    let toward = dot(sub(sphere.centre[n], sphere.centre[x]), c.normal) > 0;
                    let (sa, sb) = if toward { (p, o) } else { (o, p) };
                    let fits = (sa == c.a || sb == c.b) && sa != c.b && sb != c.a;
                    let km = km_between(at, c.pos);
                    (fits && km <= NEAR_KM).then_some((km, sa, sb))
                })
                .min();
            if let Some((_, sa, sb)) = found {
                (c.a, c.b) = (sa, sb);
                kept.push(c);
            } else if cells.iter().any(|&x| w.trench[x] != 0) {
                self.log.swallowed += 1;
            } else {
                self.log.lost += 1;
            }
        }
        self.crests = kept;
    }

    /// A ridge whose plates close across it is no ridge any more: it
    /// dies, all of it (its edge is read again as a fault or a front).
    fn close(&mut self, w: &RidgeView) {
        let mut sum: Vec<(i64, i64)> = vec![(0, 0); self.known.len()];
        for c in self.crests.iter().filter(|c| !c.step) {
            let s = &mut sum[c.ridge as usize];
            s.0 += opening(w.omega, c.a, c.b, c.pos, c.normal);
            s.1 += 1;
        }
        let dead: Vec<bool> = sum
            .iter()
            .map(|&(o, n)| n > 0 && o / n <= -FORCE_LEAST_UM)
            .collect();
        self.log.closed += dead.iter().filter(|&&d| d).count() as u32;
        self.crests.retain(|c| !dead[c.ridge as usize]);
    }

    /// Ridges are born where two plates part along an edge no crest and
    /// no trench stands on (parting faster than the least motion the
    /// model reads, and more than they slide), and ridges lengthen at
    /// their tips where their own two plates part beyond.
    fn bear(&mut self, w: &RidgeView) {
        let sphere = w.sphere;
        let seats = self.seats(sphere);
        // The tips, each with the way its line runs out there (none for
        // a lone crest).
        let way_out = |k: usize, j: usize| {
            (k != j).then(|| {
                let x = self.crests[k].pos;
                normalize(tangent(x, sub(x, self.crests[j].pos)))
            })
        };
        let ends: Vec<(usize, Option<V3>)> = self
            .stretches()
            .iter()
            .flat_map(|r| {
                let last = r.len() - 1;
                [
                    (r[0], way_out(r[0], r[1.min(last)])),
                    (r[last], way_out(r[last], r[last.saturating_sub(1)])),
                ]
            })
            .collect();
        let tips: Vec<usize> = ends.iter().map(|e| e.0).collect();
        let mut tip = vec![false; self.crests.len()];
        for &k in &tips {
            tip[k] = true;
        }
        let mut open: Vec<Opening> = Vec::new();
        for c in 0..CELLS {
            let other = w.edge.other[c];
            if other == NONE || w.trench[c] != 0 {
                continue;
            }
            let mine = w.plate[c];
            for n in sides(sphere, c) {
                // (Each side once: from its lower cell, when both face
                // each other.)
                if w.plate[n] != other || w.trench[n] != 0 || (n < c && w.edge.other[n] == mine) {
                    continue;
                }
                let (at, normal, m) = side_line(sphere, w.plate, w.edge, c, n);
                if m < 1000 {
                    continue;
                }
                // A side is its ridge's within [`NEAR_KM`] of a crest,
                // and alongside it (not beyond a tip, where it runs
                // on) within [`BREAK_KM`]: the grid's edge wanders a
                // cell about the line.
                let held = Self::around(sphere, &seats, c).any(|k| {
                    let r = &self.crests[k];
                    let km = km_between(r.pos, at);
                    ((r.a, r.b) == (mine, other) || (r.a, r.b) == (other, mine))
                        && (km <= NEAR_KM || (km <= BREAK_KM && !tip[k]))
                });
                if held {
                    continue;
                }
                // A ridge is born where the plates have truly parted: new
                // floor opened at this side (the start's and a rift's
                // edges excepted: they part by their own cause).
                let gap = |x: usize| {
                    self.opened.get(x).copied().unwrap_or(false)
                        || sphere.links[x]
                            .iter()
                            .any(|l| self.opened.get(l.0 as usize).copied().unwrap_or(false))
                };
                let named = w.first || w.rifted.contains(&(mine.min(other), mine.max(other)));
                let parted = named || gap(c) || gap(n);
                let rel = sub(
                    cross(w.omega[other as usize], at),
                    cross(w.omega[mine as usize], at),
                );
                let parting = dot(rel, normal);
                let slide = norm(sub(rel, scale(normal, parting)));
                if parting >= FORCE_LEAST_UM && 2 * parting >= slide {
                    open.push(Opening {
                        c,
                        n,
                        at,
                        normal,
                        parted,
                    });
                }
            }
        }
        // The sides that touch, between the same two plates: one line.
        let key = |s: &Opening| {
            let (a, b) = (w.plate[s.c], w.plate[s.n]);
            (a.min(b), a.max(b))
        };
        let mut at_cell: std::collections::HashMap<usize, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, s) in open.iter().enumerate() {
            at_cell.entry(s.c).or_default().push(i);
            at_cell.entry(s.n).or_default().push(i);
        }
        let mut run = vec![usize::MAX; open.len()];
        let mut runs = 0;
        for i0 in 0..open.len() {
            if run[i0] != usize::MAX {
                continue;
            }
            run[i0] = runs;
            let mut todo = vec![i0];
            while let Some(i) = todo.pop() {
                for cell in [open[i].c, open[i].n] {
                    let near = std::iter::once(cell)
                        .chain(sphere.links[cell].iter().map(|l| l.0 as usize));
                    for m in near {
                        for &j in at_cell.get(&m).map_or(&[][..], Vec::as_slice) {
                            if run[j] == usize::MAX && key(&open[j]) == key(&open[i]) {
                                run[j] = runs;
                                todo.push(j);
                            }
                        }
                    }
                }
            }
            runs += 1;
        }
        for r in 0..runs {
            let members: Vec<&Opening> = (0..open.len())
                .filter(|&i| run[i] == r)
                .map(|i| &open[i])
                .collect();
            let (lo, hi) = key(members[0]);
            // `a` is the lower name: the normal toward the higher.
            let toward_hi = |s: &Opening| {
                if w.plate[s.n] == hi {
                    s.normal
                } else {
                    s.normal.map(|v| -v)
                }
            };
            let at: Vec<V3> = members.iter().map(|s| s.at).collect();
            // The edge of these two plates that this opening is part of,
            // as far as it runs unbroken (no trench on it): a ridge of
            // theirs with a tip on it runs on here, offset by a
            // transform where the opening lies aside its line.
            let mut reached = std::collections::HashSet::new();
            let mut todo: Vec<usize> = members.iter().flat_map(|s| [s.c, s.n]).collect();
            while let Some(x) = todo.pop() {
                if !reached.insert(x) {
                    continue;
                }
                for &(m, _) in &sphere.links[x] {
                    let m = m as usize;
                    let (p, o) = (w.plate[m], w.edge.other[m]);
                    if w.trench[m] == 0
                        && o != NONE
                        && (p.min(o), p.max(o)) == (lo, hi)
                        && !reached.contains(&m)
                    {
                        todo.push(m);
                    }
                }
            }
            let on_edge = |x: V3| {
                let q = sphere.cell_of(x);
                reached.contains(&q)
                    || sphere.links[q]
                        .iter()
                        .any(|l| reached.contains(&(l.0 as usize)))
            };
            let tip = ends
                .iter()
                .filter(|&&(k, out)| {
                    let c = &self.crests[k];
                    // (Version 25: a ridge runs on ahead of its tip,
                    // never back along its own line.)
                    let first = at
                        .iter()
                        .min_by_key(|&&x| km_between(x, c.pos))
                        .expect("a side");
                    (c.a.min(c.b), c.a.max(c.b)) == (lo, hi)
                        && ahead(c.pos, out, *first)
                        && (at.iter().any(|&x| km_between(x, c.pos) <= BREAK_KM) || on_edge(c.pos))
                })
                .map(|e| e.0)
                .min_by_key(|&k| {
                    let c = &self.crests[k];
                    (
                        at.iter()
                            .map(|&x| km_between(x, c.pos))
                            .min()
                            .unwrap_or(i64::MAX),
                        k,
                    )
                });
            let order = chain(&at);
            let mut line: Vec<V3> = order.iter().map(|&i| at[i]).collect();
            let (a, b, ridge, from) = if let Some(k) = tip {
                let f = self.crests[k];
                // From the end nearest the tip.
                if km_between(line[0], f.pos) > km_between(line[line.len() - 1], f.pos) {
                    line.reverse();
                }
                self.log.lengthened += line.len() as u32;
                (f.a, f.b, f.ridge, Some(f))
            } else if !members.iter().any(|s| s.parted) {
                continue;
            } else {
                let was = members
                    .iter()
                    .map(|s| w.last_kind[s.c])
                    .max_by_key(|&k| (members.iter().filter(|s| w.last_kind[s.c] == k).count(), k))
                    .unwrap_or(0);
                let birth = if w.rifted.contains(&(lo, hi)) {
                    RidgeBirth::Rift
                } else if w.first {
                    RidgeBirth::Start
                } else {
                    RidgeBirth::Parted
                };
                self.log.born[birth as usize] += 1;
                if birth == RidgeBirth::Parted {
                    let k = match Kind::of_code(was) {
                        Some(Kind::Transform) => 0,
                        Some(Kind::Trench | Kind::Arc) => 2,
                        Some(Kind::Collision) => 3,
                        _ => 1,
                    };
                    self.log.born_was[k] += 1;
                }
                self.known.push(Ridge {
                    born_my: w.now_my,
                    birth,
                    was,
                });
                (lo, hi, (self.known.len() - 1) as u32, None)
            };
            let mut new = self.write(&line, (a, b), w.omega, ridge, from);
            // (The normal of a segment's crest points along the
            // parting, toward `b`; checked against the edge's own.)
            if from.is_none()
                && let Some(c) = new.iter().find(|c| !c.step)
            {
                let k = members
                    .iter()
                    .min_by_key(|s| km_between(s.at, c.pos))
                    .expect("a side");
                let side = toward_hi(k);
                if dot(side, c.normal) < 0 {
                    // The plates' motion says the other way: `b` is
                    // the lower name.
                    for c in &mut new {
                        (c.a, c.b) = (c.b, c.a);
                        c.normal = c.normal.map(|v| -v);
                    }
                }
            }
            self.crests.extend(new);
        }
    }

    /// The crests as the history keeps them.
    pub(in crate::history) fn record(&self) -> Vec<RidgePoint> {
        self.crests
            .iter()
            .map(|c| {
                let of = self.known[c.ridge as usize];
                RidgePoint {
                    ridge: c.ridge,
                    birth: of.birth,
                    born_my: of.born_my,
                    was: of.was,
                    a: c.a,
                    b: c.b,
                    at: c.pos,
                    normal: c.normal,
                    seg: c.seg,
                    step: c.step,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::forces::facing;
    use super::*;

    /// Two plates on either side of the great circle x = 0; the second
    /// turns about the y axis: the edge opens where z > 0 and closes
    /// where z < 0 (`speed` mm a year at the equator, negative: the
    /// other way).
    struct Two {
        sphere: Sphere,
        plate: Vec<u8>,
        group: [u8; MAXP],
        omega: Vec<V3>,
        edge: Facing,
    }

    fn two(speed: i64) -> Two {
        let sphere = Sphere::new();
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let mut omega = vec![[0_i64; 3]; MAXP];
        omega[1] = [0, -speed * 1000, 0];
        let edge = facing(&sphere, &plate, |_, _| false);
        Two {
            sphere,
            plate,
            group: std::array::from_fn(|p| p as u8),
            omega,
            edge,
        }
    }

    fn read(r: &mut Ridges, t: &Two, rifted: &[(u8, u8)], first: bool) -> Vec<u8> {
        r.read(&RidgeView {
            sphere: &t.sphere,
            plate: &t.plate,
            group: &t.group,
            omega: &t.omega,
            edge: &t.edge,
            alias: &t.group,
            trench: &vec![0; CELLS],
            last_kind: &vec![3; CELLS],
            rifted,
            first,
            now_my: 100,
        })
    }

    /// Where the plates have truly parted: new floor beside every side
    /// of their edge.
    fn opened(t: &Two) -> Vec<bool> {
        (0..CELLS).map(|c| t.edge.other[c] != NONE).collect()
    }

    #[test]
    fn a_ridge_is_born_only_where_its_plates_part_by_a_cause() {
        let t = two(20);
        // Parting by the reading alone, with no gap and no cause: none.
        let mut r = Ridges::default();
        read(&mut r, &t, &[], false);
        assert!(r.crests.is_empty() && r.known.is_empty());
        // The start's edges, a rift's and a true gap each bear one, on
        // the opening half only.
        for (rifted, first, gap, birth) in [
            (&[][..], true, false, RidgeBirth::Start),
            (&[(0, 1)][..], false, false, RidgeBirth::Rift),
            (&[][..], false, true, RidgeBirth::Parted),
        ] {
            let mut r = Ridges::default();
            if gap {
                r.opened = opened(&t);
            }
            let role = read(&mut r, &t, rifted, first);
            assert_eq!(r.known.len(), 1, "{birth:?}");
            assert_eq!(r.known[0].birth, birth);
            assert!(!r.crests.is_empty());
            assert!(r.crests.iter().all(|c| c.pos[2] > -ONE / 10), "{birth:?}");
            assert!((0..CELLS).any(|c| role[c] == SEGMENT));
            if birth == RidgeBirth::Parted {
                // The edge was a fault before.
                assert_eq!(r.log.born_was, [1, 0, 0, 0]);
            }
        }
    }

    #[test]
    fn a_ridge_lives_on_as_one_object_and_its_names_hold() {
        let t = two(20);
        let mut r = Ridges::default();
        read(&mut r, &t, &[], true);
        let first: Vec<(V3, u32, bool)> = r.crests.iter().map(|c| (c.pos, c.seg, c.step)).collect();
        // Read again and again: no new ridge, no crest lost, every
        // segment and step keeps its name.
        for _ in 0..3 {
            r.opened = opened(&t);
            read(&mut r, &t, &[], false);
            assert_eq!(r.known.len(), 1);
            assert_eq!(r.log.lost + r.log.swallowed, 0);
            let now: Vec<(V3, u32, bool)> =
                r.crests.iter().map(|c| (c.pos, c.seg, c.step)).collect();
            assert_eq!(now, first);
        }
    }

    #[test]
    fn a_ridge_dies_when_its_plates_close_across_it() {
        let mut t = two(20);
        let mut r = Ridges::default();
        read(&mut r, &t, &[], true);
        assert!(!r.crests.is_empty());
        t.omega[1] = t.omega[1].map(|v| -v);
        read(&mut r, &t, &[], false);
        assert_eq!(r.log.closed, 1);
        assert!(r.crests.is_empty());
    }

    #[test]
    fn new_floor_goes_to_the_plate_on_its_side_of_the_ridge() {
        let t = two(20);
        let mut r = Ridges::default();
        read(&mut r, &t, &[], true);
        let seats = r.seats(&t.sphere);
        let (mut right, mut seen) = (0, 0);
        for c in 0..CELLS {
            let x = t.sphere.centre[c];
            if x[2] < ONE / 5 || x[0].abs() > ONE / 30 {
                continue;
            }
            if let Some((p, seg)) = r.owner(&t.sphere, &seats, c, &[0, 1]) {
                seen += 1;
                right += usize::from(p == t.plate[c] || x[0].abs() < ONE / 100);
                assert_ne!(seg, NO_SEG);
            }
        }
        assert!(seen > 20 && right == seen, "{right} of {seen}");
    }

    #[test]
    fn a_line_askew_to_the_parting_is_written_as_segments_and_transform_steps() {
        let t = two(20);
        let mut r = Ridges::default();
        // A line tilted 45° to the parting: the second plate turns about
        // y, so near z = 1 the plates part along x.
        let line: Vec<V3> = (-8..=8)
            .map(|k| normalize([k * ONE / 40, k * ONE / 40, ONE]))
            .collect();
        let out = r.write(&line, (0, 1), &t.omega, 0, None);
        let segs: std::collections::BTreeSet<u32> =
            out.iter().filter(|c| !c.step).map(|c| c.seg).collect();
        let steps = out.iter().filter(|c| c.step).count();
        assert!(
            segs.len() >= 3 && steps >= segs.len() - 1,
            "{} {steps}",
            segs.len()
        );
        // Each segment is square to the parting (its crests share a place
        // along it), each step lies along it.
        for &s in &segs {
            let along: Vec<i64> = out
                .iter()
                .filter(|c| !c.step && c.seg == s)
                .map(|c| c.pos[0] * RADIUS_KM / ONE)
                .collect();
            let (lo, hi) = (along.iter().min().unwrap(), along.iter().max().unwrap());
            assert!(hi - lo <= 10, "segment {s}: {lo}..{hi} km");
        }
        for c in out.iter().filter(|c| c.step) {
            // Its normal is across the parting (along y).
            assert!(c.normal[1].abs() > ONE * 9 / 10, "{:?}", c.normal);
        }
    }

    #[test]
    fn a_line_square_to_the_parting_is_one_straight_segment_whatever_the_grids_teeth() {
        let t = two(20);
        let mut r = Ridges::default();
        // Square to the parting (along y, the plates part along x near
        // z = 1), with the grid's teeth: half a cell to and fro along x.
        let line: Vec<V3> = (-8..=8)
            .map(|k| {
                let zig = if k % 2 == 0 { 40 } else { -40 };
                step(normalize([0, k * ONE / 40, ONE]), [ONE, 0, 0], zig)
            })
            .collect();
        let out = r.write(&line, (0, 1), &t.omega, 0, None);
        let segs: std::collections::BTreeSet<u32> =
            out.iter().filter(|c| !c.step).map(|c| c.seg).collect();
        assert_eq!(segs.len(), 1, "{segs:?}");
        assert!(out.iter().all(|c| !c.step));
        let along: Vec<i64> = out.iter().map(|c| c.pos[0] * RADIUS_KM / ONE).collect();
        let (lo, hi) = (along.iter().min().unwrap(), along.iter().max().unwrap());
        assert!(hi - lo <= 5, "{lo}..{hi} km");
    }
}
