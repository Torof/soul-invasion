//! The trench: a line that remembers (version 22), born and dead for a
//! cause (version 23).
//!
//! Until version 21 a trench was read again at each step: which of two
//! floors sank was decided anew from the mean age of each plate's whole
//! floor (it turned over some 25 times a planet, mostly within 10 My),
//! and a slab pulled with all its weight from its first step, once for
//! each cell of the grid its edge crossed.
//!
//! A trench is now a set of **hinges**: points of the line where a plate
//! bends and goes down, each standing for a length of that line. A hinge
//! carries:
//!
//! - **its place and its way** (`pos`, `normal`: toward the plate that
//!   sinks), in the frame of the plate that rides over it: it turns with
//!   that plate, exactly, as a continent's piece does, and nothing draws
//!   it again;
//! - **its polarity**: which side sinks. Decided once, where it is born,
//!   by the floor there (ocean floor under a continent or an arc; of two
//!   floors the older one at that place), and carried: it is its way;
//! - **its slab**: the length that hangs, km, which grows by what goes
//!   down at each step up to the base of the upper mantle
//!   ([`SLAB_FULL_KM`]), the age of the floor that went down (its
//!   weight), and the light crust dragged down with it since two
//!   continents met there (which floats against it).
//!
//! **The hinges command, the grid watches.** The floor of the sinking
//! plate dies at the line: where it lies over the riding plate's floor,
//! and where it shows past the line through a hole of the riding
//! plate's sampling (`Trenches::behind`). The pull is read on the
//! hinges, by km of line and by the slab's length (`Trenches::read`):
//! a line askew through the grid, which crosses more cells than a
//! straight one, pulls no harder. The floor swallowed feeds the arc on
//! a line behind the hinge ([`ARC_BEHIND_KM`]). The grid's kinds are a
//! view of the hinges: the side that sinks ([`SINKS`], `Kind::Trench`)
//! and the side that rides ([`RIDES`], `Kind::Arc`, whatever its
//! crust: one kind of subduction, with a polarity).
//!
//! **Born and dead for a cause** (version 23; until then a hinge was
//! born wherever an edge closed at 2 mm a year on a floor that could
//! sink, with no resistance, and was tied to a side of the grid). A
//! hinge is born where a compressive front gave way ([`Birth::Front`]:
//! the forces pressed its two plates harder than its floor holds, two
//! steps running), where a margin gave way, or at the end of a trench
//! that runs on onto floor heavy enough to sink. It dies where its
//! plates are torn apart, where the floor that comes to it is too young
//! to carry its slab, where the light crust it drags breaks the slab
//! off, where crust that cannot sink jams it. **It stands on its line,
//! not on a side of the grid**: it lives while its edge passes within
//! half a cell of it along the line, two hinges on one side are one,
//! and a side inside a line takes the slab of the hinge beside it.
//! What the plates' bookkeeping still moves under a hinge is counted
//! ([`TrenchLog::loose`]).
//!
//! **One line for one front** (version 24, the lead's 29 November: « des
//! fosses qui poussent et qui se mélangent ensemble, c'est étrange »).
//! Until then a trench was born in pieces, one for each stretch the grid
//! cut its front in, ran on at its ends at no cost (1,207 hinges a
//! planet with no force looked at), had hinges put in every gap of its
//! line, and two pieces met (564 times a planet). Now:
//!
//! - a hinge belongs to a line: a trench's hinges are put in order along
//!   it ([`chain`]), and each stands for its share of the line's own
//!   length, not for the side of the grid it finds; a gap the grid
//!   leaves in the line is the line's, and nothing is added there;
//! - a front gives way where it has been forced to close by the slab a
//!   trench begins with ([`FORCED_KM`], Gurnis and others 2004; until
//!   then two steps running at any rate), and its floor must be torn as
//!   deep at each end no trench holds ([`gives_way`]): a short front
//!   pressed between stretches that slide holds;
//! - a front that gives way is born whole, one trench, its polarity
//!   decided once for all of it;
//! - a trench lengthens only at its tips, onto the front of its own two
//!   plates beyond, only where that front gave way (one end is torn
//!   already: a tip runs on more easily than a trench is born). Where
//!   the front reaches the tips of two trenches of the same plates and
//!   polarity they are one line from then on ([`TrenchLog::linked`]).
//!   A trench never runs on along the edge of a third plate: that edge
//!   is another front, with its own test.
//!
//! **The edge beside a trench is that trench's** (version 26). Two plates
//! have one edge. Where a trench stands on it, its slab takes their
//! closing: the floor that comes sinks there. Until then the grid's
//! sampling, which shows a few cells of one plate before the line or of
//! the other behind it, made a second edge of the same two plates
//! beside the line; it was a front, it resisted, it inherited the
//! closing its neighbours had piled up, and it gave way: a second trench
//! parallel to the first, a strip of plate between (43 % of the trenches
//! born in version 25 lay parallel to another, 100 to 450 km across). Now
//! the edge of two plates beside the stretch of line a hinge of theirs
//! stands for, within its domain across (as far as the two plates go in
//! a step and two cells: where it decides what sinks, [`Trenches::reach`])
//! is no front: it neither resists nor gives way
//! ([`TrenchLog::beside_km`]). Past a trench's tips the edge is a front
//! still, where the tear may run on. Two fronts of the same two plates
//! that give way at one step: the longer is born first, and the other,
//! beside it, is in its domain.

use super::ridge::Crest;
use super::*;

/// The base of the upper mantle, km: a slab pulls by the length of it
/// that hangs, up to this (below, the mantle carries it).
pub const SLAB_FULL_KM: i64 = 660;
/// The arc's line behind the hinge, km: where a slab dipping 45° is
/// deep enough to melt the mantle above it.
pub(in crate::history) const ARC_BEHIND_KM: i64 = 150;
/// The slab a trench born of a margin that gave way begins with, km:
/// the convergence it took to force it (`trenches::PRESSED_MOST`'s 100
/// to 150 km, Gurnis, Hall and Lavier 2004).
pub(in crate::history) const FORCED_KM: i64 = 125;
/// A hinge decides for the cells before and behind its stretch of line,
/// no farther along the line than this, km (the hinge found for a cell
/// is the nearest by the grid's steps, which may be the next one along).
const ALONG_KM: i64 = 2 * CELL_KM;
/// A hinge looks for its edge no farther than this many cells.
const SEEK_MOST: i64 = 12;
/// Two hinges of a trench further apart than this are not one line: the
/// line has a break between them (two cells: the sides of the grid along
/// an edge lie a cell apart at most, and one may be missed).
pub(in crate::history) const BREAK_KM: i64 = 2 * CELL_KM;

/// The grid's view of a hinge: the edge cell sinks, or rides.
pub(in crate::history) const SINKS: u8 = 1;
pub(in crate::history) const RIDES: u8 = 2;

/// Why a trench was born.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Birth {
    /// The old ocean around the supercontinent, sinking under its rim
    /// when the history begins.
    Rim,
    /// A compressive front gave way (version 23): two plates were
    /// pushed on each other harder than the floor between them holds,
    /// two steps running.
    Front,
    /// A passive margin gave way under the plates' push (version 17).
    Margin,
}

/// A point of a trench's line.
#[derive(Debug, Clone, Copy)]
pub(in crate::history) struct Hinge {
    /// Its trench.
    pub(in crate::history) trench: u32,
    /// The plate that rides, and the plate that sinks.
    pub(in crate::history) over: u8,
    pub(in crate::history) under: u8,
    pub(in crate::history) pos: V3,
    /// Along the surface, toward the plate that sinks.
    pub(in crate::history) normal: V3,
    /// The length of line it stands for, m.
    pub(in crate::history) m: i64,
    /// The length of slab that hangs, km.
    pub(in crate::history) slab_km: i64,
    /// The mean age of the floor that hangs, millions of years.
    pub(in crate::history) age_my: i64,
    /// The section of light crust dragged down, km² (for each km of
    /// line): it floats against the slab (`forces::CRUST_FLOATS_KM2`).
    pub(in crate::history) light_km2: i64,
    /// The floor swallowed here and not yet given to the arc, km².
    pub(in crate::history) fed_km2: i64,
}

impl Hinge {
    /// How far a point lies from the hinge, km: along its line, and
    /// across it (positive on the side that sinks).
    pub(in crate::history) fn offsets(&self, y: V3) -> (i64, i64) {
        let d = sub(y, self.pos);
        let along = cross(self.pos, self.normal);
        (
            dot(d, along) * RADIUS_KM / ONE,
            dot(d, self.normal) * RADIUS_KM / ONE,
        )
    }

    /// How hard its slab pulls, ‰ of a whole slab of full age, for a
    /// cell's length of line: the floor's weight by its age, by the
    /// length that hangs, less the light crust it drags.
    pub(in crate::history) fn pull(&self, full_my: i64) -> i64 {
        let whole =
            slab_weight(self.age_my, full_my) * self.slab_km.min(SLAB_FULL_KM) / SLAB_FULL_KM;
        (whole - 1000 * self.light_km2 / CRUST_FLOATS_KM2).max(0) * self.m / (CELL_KM * 1000)
    }

    /// `km` more of a floor of this age went down: the slab is longer,
    /// up to the base of the upper mantle (what went deeper is carried).
    pub(in crate::history) fn sink(&mut self, km: i64, age: i64) {
        let new = km.clamp(0, SLAB_FULL_KM);
        let old = self.slab_km.min(SLAB_FULL_KM - new);
        if old + new > 0 {
            self.age_my = (self.age_my * old + age * new) / (old + new);
        }
        self.slab_km = old + new;
    }
}

/// What a trench is, beyond its hinges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::history) struct Trench {
    pub(in crate::history) born_my: u16,
    pub(in crate::history) birth: Birth,
}

/// A hinge as the history keeps it at a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrenchPoint {
    /// Its trench's number.
    pub trench: u32,
    /// Why that trench was born.
    pub birth: Birth,
    /// When it was born, millions of years before today.
    pub born_my: u16,
    /// The plate that rides (the model's plate, not its group).
    pub over: u8,
    /// The plate that sinks.
    pub under: u8,
    /// Where it stands.
    pub at: V3,
    /// Along the surface, toward the plate that sinks.
    pub normal: V3,
    /// The length of line it stands for, km.
    pub km: u16,
    /// The length of slab that hangs under it, km.
    pub slab_km: u16,
    /// Its pull, ‰ of a whole slab of full age on a cell's length.
    pub pull: u16,
}

/// What happened to the trenches at a step: births and deaths, each by
/// its cause or by the rule that still stands in for one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrenchLog {
    /// Trenches born of a compressive front that gave way.
    pub born_front: u32,
    /// The compressive fronts at this step, km of edge: where two
    /// plates are pressed on each other and nothing sinks.
    pub fronts_km: u32,
    /// The edge of two plates the grid shows beside the line of a
    /// trench of theirs, km (version 26): the same edge, no front of its
    /// own (its slab takes their closing there).
    pub beside_km: u32,
    /// Edge between two plates within a crest's reach of a ridge of
    /// theirs, km (version 26): the ridge's edge, no front of its own.
    pub ridge_km: u32,
    /// Hinges lost: the floor at the hinge is too young and thin to
    /// carry the slab (a ridge has come to the trench).
    pub young: u32,
    /// Trenches born of a margin that gave way.
    pub born_margin: u32,
    /// Hinges added at the tip of a trench, where the front of its two
    /// plates beyond it gave way (version 24: until then a trench ran on
    /// along its edge at no cost, with no force looked at).
    pub ran_on: u32,
    /// Hinges set again on an edge the plates' bookkeeping had moved
    /// (until version 25: a hinge is not moved by the bookkeeping any
    /// more, it is lost, so this stays 0).
    pub jumped: u32,
    /// Hinges lost: their plates parted.
    pub parted: u32,
    /// Hinges lost: no edge of their plates near them any more (the two
    /// are one plate, or another plate took the place).
    pub lost: u32,
    /// Hinges lost: crust that cannot sink stands on the side that sank,
    /// before ocean floor.
    pub jammed: u32,
    /// Hinges lost: the light crust dragged down broke the slab off.
    pub broke: u32,
    /// Hinges lost: two stood for the same stretch of line.
    pub doubled: u32,
    /// What a hinge with no edge under it (`jumped` or `lost`) stands
    /// in: its two plates move as one; the plate that rides alone
    /// (crust was added before it, or the other plate is gone there);
    /// the plate that sank alone (cells of the riding plate were
    /// given to it); a third plate; its own two plates still, their
    /// edge farther than it looks or turned another way.
    pub loose: [u32; 5],
    /// Two trenches of the same two plates and the same polarity whose
    /// tips the same front's giving way reached: they are one line from
    /// then on, under the older's name (version 24).
    pub linked: u32,
}

/// For each cell, the hinge that decides there: the nearest of a pair
/// of plates, and the nearest of each plate that sinks.
#[derive(Default)]
pub(in crate::history) struct Reach {
    pair: Vec<((u8, u8), Vec<u32>)>,
    under: Vec<(u8, Vec<u32>)>,
    any: Vec<u32>,
}

impl Reach {
    /// The hinge between these two plates that decides at cell `q`.
    pub(in crate::history) fn of_pair(&self, a: u8, b: u8, q: usize) -> Option<usize> {
        let key = (a.min(b), a.max(b));
        let field = &self.pair.iter().find(|f| f.0 == key)?.1;
        (field[q] != u32::MAX).then(|| field[q] as usize)
    }

    /// The nearest hinge of all, if one decides at cell `q`.
    pub(in crate::history) fn of_any(&self, q: usize) -> Option<usize> {
        self.any
            .get(q)
            .filter(|&&k| k != u32::MAX)
            .map(|&k| k as usize)
    }

    /// The hinge under which plate `p` sinks that decides at cell `q`.
    pub(in crate::history) fn of_under(&self, p: u8, q: usize) -> Option<usize> {
        let field = &self.under.iter().find(|f| f.0 == p)?.1;
        (field[q] != u32::MAX).then(|| field[q] as usize)
    }
}

/// For each pair of plates (lower name first), its hinges and how far
/// across its line each takes the two plates' closing (`Trenches::domain`).
type Domain = std::collections::HashMap<(u8, u8), Vec<(usize, i64)>>;

/// What a step's reading of the trenches needs of the world.
pub(in crate::history) struct View<'a> {
    pub(in crate::history) sphere: &'a Sphere,
    pub(in crate::history) plate: &'a [u8],
    pub(in crate::history) group: &'a [u8; MAXP],
    pub(in crate::history) rock: &'a [Rock],
    pub(in crate::history) omega: &'a [V3],
    pub(in crate::history) edge: &'a Facing,
    pub(in crate::history) alias: &'a [u8; MAXP],
    /// The mantle's heat under each cell (what a floor holds).
    pub(in crate::history) heat: &'a [i32],
    /// The pairs of plates whose compressive front the forces have
    /// overwhelmed at this step and the one before: it gives way.
    pub(in crate::history) gives: &'a [(u8, u8)],
    pub(in crate::history) now_my: u16,
    pub(in crate::history) full_my: i64,
    pub(in crate::history) step_my: i64,
    /// The ridges' crests as they stand (version 26).
    pub(in crate::history) crests: &'a [Crest],
}

/// A side of the grid between two plates where a hinge may be born.
struct Side {
    /// The cell this side, the cell across.
    c: usize,
    n: usize,
    at: V3,
    /// The edge's normal there, from `c` toward `n`.
    normal: V3,
    m: i64,
    /// Whether `c`'s plate must sink (`Some(true)`), must ride, or
    /// either may (two ocean floors).
    sinks: Option<bool>,
    /// How far the front has been forced to close there, km.
    forced: i64,
}

/// The trenches of a planet.
#[derive(Default, Clone)]
pub(in crate::history) struct Trenches {
    pub(in crate::history) hinges: Vec<Hinge>,
    pub(in crate::history) known: Vec<Trench>,
    /// Floor that sank where no trench stood yet, at this step: where,
    /// under which plate, of which plate, km².
    pub(in crate::history) unfed: Vec<(V3, u8, u8, i64)>,
    /// What the step's reading saw.
    pub(in crate::history) log: TrenchLog,
    /// The compressive fronts as they stand on the grid's cells: how
    /// far the forces have made the plates close against each since it
    /// was first overwhelmed, km, and the two plates (lower name first).
    pub(in crate::history) forced: Vec<(i64, u8, u8)>,
}

/// The cells that share a side with cell `c` (four of its up to eight
/// neighbours; the others touch it by a corner): on its face of the
/// cube those of its row and of its column, and across an edge of the
/// cube the nearest ones of the other faces. (Not "the nearest four":
/// the cells have the same area, not the same shape, and near a corner
/// of the cube a cell's diagonal neighbour is nearer than its side
/// neighbour.)
pub(in crate::history) fn sides(sphere: &Sphere, c: usize) -> impl Iterator<Item = usize> + '_ {
    const FACE: usize = crate::sphere::FACE;
    let place = |x: usize| (x / (FACE * FACE), x % FACE, x / FACE % FACE);
    let (f, i, j) = place(c);
    let inside = move |x: usize| {
        let (g, a, b) = place(x);
        (g == f).then(|| a.abs_diff(i) + b.abs_diff(j))
    };
    let on_face = sphere.links[c]
        .iter()
        .filter(|l| inside(l.0 as usize) == Some(1))
        .count();
    let mut across: Vec<(u32, u32)> = sphere.links[c]
        .iter()
        .filter(|l| inside(l.0 as usize).is_none())
        .map(|l| (l.1, l.0))
        .collect();
    across.sort_unstable();
    across.truncate(4_usize.saturating_sub(on_face));
    sphere.links[c]
        .iter()
        .map(|l| l.0 as usize)
        .filter(move |&x| inside(x) == Some(1) || across.iter().any(|a| a.1 as usize == x))
}

/// The points of a line in their order along it: from one of its ends
/// (the point farthest from the first), each point put in where it
/// lengthens the line least. A line's points carry no order of their
/// own: it is the line's shape, and the same at each step (they move
/// rigidly).
pub(in crate::history) fn chain(at: &[V3]) -> Vec<usize> {
    let n = at.len();
    if n < 3 {
        return (0..n).collect();
    }
    let d = |i: usize, j: usize| km_between(at[i], at[j]);
    let end = (0..n)
        .max_by_key(|&i| (d(i, 0), std::cmp::Reverse(i)))
        .expect("points");
    let mut rest: Vec<usize> = (0..n).filter(|&i| i != end).collect();
    rest.sort_by_key(|&i| (d(i, end), i));
    let mut out = vec![end];
    for i in rest {
        let last = out[out.len() - 1];
        let mut best = (d(i, out[0]), 0);
        if d(last, i) < best.0 {
            best = (d(last, i), out.len());
        }
        for j in 1..out.len() {
            let cost = d(out[j - 1], i) + d(i, out[j]) - d(out[j - 1], out[j]);
            if cost < best.0 {
                best = (cost, j);
            }
        }
        out.insert(best.1, i);
    }
    out
}

/// How far the floor that gave way, or opened, lies on either side of
/// the grid's sides that it gave way at, km (version 25): the cells on
/// both sides of a side, a cell from its middle.
pub(in crate::history) const TEAR_ROOM_KM: i64 = CELL_KM;

/// The line a tear takes (version 25, the lead's 29 November: « il faut
/// le régler au début »). Until then a line was laid on the grid's sides
/// where it was born and where it lengthened, and copied the plates'
/// outline cell by cell: a coast's bays, a plate's tongues, a corner it
/// turned around. A tear through a plate is a crack: it costs work by
/// its length, and runs straight through rock that holds the same,
/// turning only where the floor that gave way turns. So the line is the
/// shortest that stays within the floor that gave way ([`TEAR_ROOM_KM`]
/// of the sides, `line` in order along it): straight pieces of great
/// circle, bent only where that floor bends. Each point of `line` is
/// brought onto its piece; with it, the line's own normal there (the
/// pole of its piece, on the side of the one in `normals`). `anchor`: a
/// tip the line runs on from, which stays where it is (not among the
/// points returned).
pub(in crate::history) fn taut(
    line: &[V3],
    normals: &[V3],
    anchor: Option<V3>,
    room_km: i64,
) -> Vec<(V3, V3)> {
    let mut pts: Vec<V3> = anchor.into_iter().collect();
    let skip = pts.len();
    pts.extend_from_slice(line);
    let n = pts.len();
    if n < 2 {
        return line.iter().copied().zip(normals.iter().copied()).collect();
    }
    // How far a point lies from the great circle through two others, km.
    let off = |a: V3, b: V3, p: V3| {
        let pole = normalize(cross(a, b));
        if pole == [0; 3] {
            km_between(a, p)
        } else {
            dot(p, pole).abs() * RADIUS_KM / ONE
        }
    };
    // The knots: from each, the farthest point a straight piece reaches
    // with every point between within the room.
    let mut piece = vec![0_usize; n];
    let mut knots = vec![0_usize];
    let mut i = 0;
    while i + 1 < n {
        let mut j = i + 1;
        for k in i + 2..n {
            if (i + 1..k).all(|m| off(pts[i], pts[k], pts[m]) <= room_km) {
                j = k;
            } else {
                break;
            }
        }
        for p in &mut piece[i + 1..=j] {
            *p = knots.len() - 1;
        }
        knots.push(j);
        i = j;
    }
    (skip..n)
        .map(|k| {
            let (a, b) = (pts[knots[piece[k]]], pts[knots[piece[k] + 1]]);
            let pole = normalize(cross(a, b));
            let given = normals[k - skip];
            if pole == [0; 3] {
                return (pts[k], given);
            }
            let at = normalize(sub(pts[k], scale(pole, dot(pts[k], pole))));
            let normal = normalize(tangent(at, pole));
            let normal = if dot(normal, given) < 0 {
                normal.map(|v| -v)
            } else {
                normal
            };
            (at, normal)
        })
        .collect()
}

/// Whether a point lies ahead of a line's tip (version 25): a tear runs
/// on ahead of its tip, within 45° of the way its line runs out there
/// (`out`), never back along its own line, beside it, nor round the
/// corner of a plate. With no way known (a lone point), anywhere.
pub(in crate::history) fn ahead(tip: V3, out: Option<V3>, x: V3) -> bool {
    out.is_none_or(|o| {
        let to = sub(x, tip);
        let along = dot(to, o);
        along > 0 && along >= norm(sub(to, scale(o, along)))
    })
}

/// Lays hinges along the tear they were born of ([`taut`]): in their
/// order along the line, run by run where the line breaks
/// ([`BREAK_KM`]); a run that starts beside `anchor` (a tip the trench
/// runs on from) runs on from it.
fn lay_taut(new: &mut [Hinge], anchor: Option<V3>) {
    let at: Vec<V3> = new.iter().map(|h| h.pos).collect();
    let mut order = chain(&at);
    if let Some(a) = anchor
        && order.len() > 1
        && km_between(at[order[0]], a) > km_between(at[order[order.len() - 1]], a)
    {
        order.reverse();
    }
    let mut runs: Vec<Vec<usize>> = vec![Vec::new()];
    for (i, &k) in order.iter().enumerate() {
        if i > 0 && km_between(at[order[i - 1]], at[k]) > BREAK_KM {
            runs.push(Vec::new());
        }
        runs.last_mut().expect("a run").push(k);
    }
    for (r, run) in runs.iter().enumerate() {
        let line: Vec<V3> = run.iter().map(|&k| new[k].pos).collect();
        let normals: Vec<V3> = run.iter().map(|&k| new[k].normal).collect();
        let from = anchor.filter(|&a| r == 0 && km_between(a, line[0]) <= BREAK_KM);
        for (&k, (pos, normal)) in run.iter().zip(taut(&line, &normals, from, TEAR_ROOM_KM)) {
            new[k].pos = pos;
            new[k].normal = normal;
        }
    }
}

/// Whether a compressive front `length` km long, forced to close by
/// `forced` km, gives way, with `free` of its two ends held by no trench
/// of its two plates (version 24). To sink, its floor must be forced
/// down by the slab a trench begins with ([`FORCED_KM`]) all along it,
/// and torn as deep at each free end: the same rock, which holds as
/// much there. The work it takes grows with its length and its tears;
/// the plates' forcing, with its length only.
pub(in crate::history) fn gives_way(forced: i64, length: i64, free: i64) -> bool {
    let length = length.max(1);
    forced * length >= FORCED_KM * (length + free * FORCED_KM)
}

/// The cell at `km` from a point along a way.
fn cell_at(sphere: &Sphere, x: V3, way: V3, km: i64) -> usize {
    sphere.cell_of(step(x, way, km))
}

/// The side between cell `c` and its neighbour `n` of another plate, as
/// a piece of the edge between the two plates: its middle, the edge's
/// normal there from `c` toward `n` (read along the edge,
/// `forces::facing`), and the length of edge it stands for, m. A side
/// askew to the edge stands for less than its own length: the sum over
/// the sides of an edge is the edge's length, however the grid cuts it.
/// Whether a piece of edge between plates `a` and `b` at `at` is a
/// ridge's (version 26): a crest of a ridge of these two plates stands
/// within [`RIDGE_EDGE_KM`] of it.
fn ridge_edge(sphere: &Sphere, w: &View, crest_at: &[Vec<u32>], (a, b): (u8, u8), at: V3) -> bool {
    let q = sphere.cell_of(at);
    std::iter::once(q)
        .chain(sphere.links[q].iter().map(|l| l.0 as usize))
        .flat_map(|m| crest_at[m].iter())
        .map(|&k| &w.crests[k as usize])
        .any(|r| {
            let (ra, rb) = (alias_of(w.alias, r.a), alias_of(w.alias, r.b));
            (ra.min(rb), ra.max(rb)) == (a.min(b), a.max(b))
                && km_between(r.pos, at) <= RIDGE_EDGE_KM
        })
}

/// How far from a crest the edge of its two plates is its ridge's, km:
/// a cell and a half, the reach a crest has on its edge.
const RIDGE_EDGE_KM: i64 = 3 * CELL_KM / 2;

pub(in crate::history) fn side_line(
    sphere: &Sphere,
    plate: &[u8],
    edge: &Facing,
    c: usize,
    n: usize,
) -> (V3, V3, i64) {
    let at = normalize(add(sphere.centre[c], sphere.centre[n]));
    let across = normalize(tangent(at, sub(sphere.centre[n], sphere.centre[c])));
    let mut read = if edge.other[c] == plate[n] {
        edge.normal[c]
    } else {
        across
    };
    if edge.other[n] == plate[c] {
        read = sub(read, edge.normal[n]);
    }
    let mut normal = normalize(tangent(at, read));
    if dot(normal, across) <= 0 {
        normal = across;
    }
    // The side itself runs as the grid's other lines do there: from
    // one to the other of the two cells that touch `c` by its other
    // sides (not `n`, nor the one opposite), half of that. What it
    // stands for is its length along the edge.
    let mut others: Vec<(i64, usize)> = sides(sphere, c)
        .filter(|&x| x != n)
        .map(|x| (km_between(sphere.centre[x], sphere.centre[n]), x))
        .collect();
    others.sort_unstable();
    let side = match others[..] {
        [(_, p), (_, q), _] => sub(sphere.centre[p], sphere.centre[q]),
        _ => [0; 3],
    };
    let along = cross(at, normal);
    (
        at,
        normal,
        dot(side, along).abs() * RADIUS_KM / (2 * ONE / 1000),
    )
}

impl Trenches {
    /// A new trench.
    fn begin(&mut self, born_my: u16, birth: Birth) -> u32 {
        self.known.push(Trench { born_my, birth });
        (self.known.len() - 1) as u32
    }

    /// The hinges in each cell.
    fn seats(&self, sphere: &Sphere) -> Vec<Vec<u32>> {
        let mut at = vec![Vec::new(); CELLS];
        for (k, h) in self.hinges.iter().enumerate() {
            at[sphere.cell_of(h.pos)].push(k as u32);
        }
        at
    }

    /// The hinges in a cell, around it and around those.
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

    /// The trenches at the start: the old ocean sinks under the
    /// supercontinent's rim, and has for long (a whole slab hangs).
    pub(in crate::history) fn rim(
        sphere: &Sphere,
        plate: &[u8],
        rock: &[Rock],
        now_my: u16,
    ) -> Self {
        let mut out = Self::default();
        let edge = facing(sphere, plate, |_, _| false);
        let mut of_pair: Vec<((u8, u8), u32)> = Vec::new();
        for c in 0..CELLS {
            if rock[c].class != OCEAN {
                continue;
            }
            for n in sides(sphere, c) {
                if rock[n].class != CONTINENT || plate[n] == plate[c] {
                    continue;
                }
                let (at, normal, m) = side_line(sphere, plate, &edge, c, n);
                let key = (plate[n], plate[c]);
                let trench = if let Some(f) = of_pair.iter().find(|f| f.0 == key) {
                    f.1
                } else {
                    let id = out.begin(now_my, Birth::Rim);
                    of_pair.push((key, id));
                    id
                };
                out.hinges.push(Hinge {
                    trench,
                    over: plate[n],
                    under: plate[c],
                    pos: at,
                    normal: normal.map(|v| -v),
                    m,
                    slab_km: SLAB_FULL_KM,
                    age_my: i64::from(rock[c].born_my.saturating_sub(now_my)),
                    light_km2: 0,
                    fed_km2: 0,
                });
            }
        }
        out
    }

    /// A margin gave way (`trenches::margins_give_way`): the floor
    /// `torn`, now a plate of its own, begins to sink under the shore it
    /// was part of.
    pub(in crate::history) fn give_way(
        &mut self,
        sphere: &Sphere,
        plate: &[u8],
        rock: &[Rock],
        torn: &[usize],
        now_my: u16,
    ) {
        let edge = facing(sphere, plate, |_, _| false);
        let trench = self.begin(now_my, Birth::Margin);
        self.log.born_margin += 1;
        let mut new = Vec::new();
        for &c in torn {
            for n in sides(sphere, c) {
                if rock[n].class == OCEAN || plate[n] == plate[c] {
                    continue;
                }
                let (at, normal, m) = side_line(sphere, plate, &edge, c, n);
                new.push(Hinge {
                    trench,
                    over: plate[n],
                    under: plate[c],
                    pos: at,
                    normal: normal.map(|v| -v),
                    m,
                    slab_km: FORCED_KM,
                    age_my: i64::from(rock[c].born_my.saturating_sub(now_my)),
                    light_km2: 0,
                    fed_km2: 0,
                });
            }
        }
        // (Its line is the tear through the floor at the foot of the
        // margin, not the coast cell by cell: version 25.)
        lay_taut(&mut new, None);
        self.hinges.extend(new);
    }

    /// The plates have turned: each hinge with the plate that rides
    /// over it, exactly.
    pub(in crate::history) fn turn(&mut self, turn: &[M3]) {
        for h in &mut self.hinges {
            let by = &turn[h.over as usize];
            h.pos = normalize(apply(by, h.pos));
            h.normal = normalize(tangent(h.pos, apply(by, h.normal)));
        }
    }

    /// A plate's name is gone (`World::free_names`): its hinges pass to
    /// the plate that took it in, or go with it.
    pub(in crate::history) fn rename(&mut self, p: u8, heir: Option<u8>) {
        match heir {
            Some(heir) => {
                for h in &mut self.hinges {
                    if h.over == p {
                        h.over = heir;
                    }
                    if h.under == p {
                        h.under = heir;
                    }
                }
            }
            None => self.hinges.retain(|h| h.over != p && h.under != p),
        }
    }

    /// Where each hinge decides, for the step that begins: as far as its
    /// two plates go in a step, and two cells more.
    pub(in crate::history) fn reach(&self, sphere: &Sphere, omega: &[V3], step_my: i64) -> Reach {
        // (Key, the hinges' cells, how far they decide.)
        type Sources<K> = Vec<(K, Vec<(usize, u32)>, i64)>;
        let mut pair: Sources<(u8, u8)> = Vec::new();
        let mut under: Sources<u8> = Vec::new();
        for (k, h) in self.hinges.iter().enumerate() {
            let far = (norm(cross(omega[h.over as usize], h.pos))
                + norm(cross(omega[h.under as usize], h.pos)))
                * step_my
                / 1000
                + 2 * CELL_KM;
            let source = (sphere.cell_of(h.pos), k as u32);
            let key = (h.over.min(h.under), h.over.max(h.under));
            let at = pair.iter().position(|f| f.0 == key).unwrap_or_else(|| {
                pair.push((key, Vec::new(), 0));
                pair.len() - 1
            });
            pair[at].1.push(source);
            pair[at].2 = pair[at].2.max(far);
            let at = under
                .iter()
                .position(|f| f.0 == h.under)
                .unwrap_or_else(|| {
                    under.push((h.under, Vec::new(), 0));
                    under.len() - 1
                });
            under[at].1.push(source);
            under[at].2 = under[at].2.max(far);
        }
        let field =
            |sources: &[(usize, u32)], far: i64| sphere.spread(sources, |_, _| true, far as u32).1;
        let all: Vec<(usize, u32)> = pair.iter().flat_map(|f| f.1.iter().copied()).collect();
        let most = pair.iter().map(|f| f.2).max().unwrap_or(0);
        Reach {
            pair: pair.iter().map(|f| (f.0, field(&f.1, f.2))).collect(),
            under: under.iter().map(|f| (f.0, field(&f.1, f.2))).collect(),
            any: field(&all, most),
        }
    }

    /// The plate an empty cell belongs to by a trench's line (a hole of
    /// the floor's sampling beside a trench): the plate that rides,
    /// behind the line as far as it has come; the plate that sinks,
    /// before it. No floor is born at a trench.
    pub(in crate::history) fn owner(
        &self,
        reach: &Reach,
        sphere: &Sphere,
        (q, was): (usize, u8),
        moved: &[V3],
        step_my: i64,
    ) -> Option<u8> {
        let h = &self.hinges[reach.of_any(q)?];
        let (along, across) = h.offsets(sphere.centre[q]);
        let come = norm(cross(moved[h.over as usize], h.pos)) * step_my / 1000 + CELL_KM;
        if along.abs() > ALONG_KM {
            None
        } else if across < 0 {
            (was == h.over || -across <= come).then_some(h.over)
        } else {
            (across <= 3 * CELL_KM / 2).then_some(h.under)
        }
    }

    /// The hinge past whose line the floor of plate `p` in cell `q` has
    /// sunk, if any: the cell lies behind the line (more than half a
    /// cell, within a cell of the hinge along the line), where the
    /// riding plate's floor was at the step before or has come since
    /// (`was`: the cell's plate before the turn; `moved`: the turns).
    /// A sinking plate's floor does not show through a hole of the
    /// sampling of the plate that rides over it.
    pub(in crate::history) fn behind(
        &self,
        reach: &Reach,
        sphere: &Sphere,
        (q, p, was): (usize, u8, u8),
        moved: &[V3],
        step_my: i64,
    ) -> Option<usize> {
        let k = reach.of_under(p, q)?;
        let h = &self.hinges[k];
        let (along, across) = h.offsets(sphere.centre[q]);
        let come = norm(cross(moved[h.over as usize], h.pos)) * step_my / 1000 + CELL_KM;
        (across < 0 && along.abs() <= ALONG_KM && (was == h.over || -across <= come)).then_some(k)
    }

    /// Which of the plates whose floors lie in cell `q` shows there.
    /// Between two of them a trench decides (the nearest hinge of the
    /// two): behind its line the plate that rides, before it the plate
    /// that sinks (the cell is its side of the line: a bit of the
    /// riding plate's floor that the grid's sampling puts before the
    /// line is not drawn there). Where no trench stands yet, `first`
    /// says which of the two sinks (`first(a, b)`: `a` under `b`).
    pub(in crate::history) fn rides(
        &self,
        reach: &Reach,
        (q, at): (usize, V3),
        plates: &[u8],
        first: impl Fn(u8, u8) -> bool,
    ) -> u8 {
        let sinks = |a: u8, b: u8| match reach.of_pair(a, b, q) {
            Some(k) => {
                let h = &self.hinges[k];
                (h.under == a) == (h.offsets(at).1 < 0)
            }
            None => first(a, b),
        };
        *plates
            .iter()
            .max_by_key(|&&a| {
                (
                    plates.iter().filter(|&&b| b != a && sinks(b, a)).count(),
                    std::cmp::Reverse(a),
                )
            })
            .expect("a plate")
    }

    /// A bit of floor of plate `hidden` lies in cell `q` under the
    /// floor of plate `shown`. Where it has sunk (it is the plate that
    /// sinks at the trench that decides there, or no trench stands yet):
    /// true, and `km2` more for that trench's arc, or kept for the
    /// trench about to be born. A bit of the riding plate hidden before
    /// its own trench's line has not sunk.
    pub(in crate::history) fn swallow(
        &mut self,
        reach: &Reach,
        (q, at): (usize, V3),
        (shown, hidden): (u8, u8),
        km2: i64,
    ) -> bool {
        match reach.of_pair(shown, hidden, q) {
            Some(k) if self.hinges[k].under == hidden => self.hinges[k].fed_km2 += km2,
            Some(_) => return false,
            None => self.unfed.push((at, shown, hidden, km2)),
        }
        true
    }

    /// The trenches at a step (`forces::look`): each hinge finds its two
    /// plates on the grid, its slab grows by what went down (`grow`:
    /// the plates have turned since the last reading), the hinges whose
    /// cause is gone die, hinges are born on the edges that close with
    /// none. Gives the grid's view of them (each edge cell: 0,
    /// [`SINKS`] or [`RIDES`]) and their forces: the slabs' pull on the
    /// plates that sink and their suction on the plates that ride.
    pub(in crate::history) fn read(
        &mut self,
        w: &View,
        grow: bool,
    ) -> (Vec<u8>, Vec<Spot>, Vec<Spot>, Vec<FrontSide>) {
        let sphere = w.sphere;
        self.log = TrenchLog {
            born_margin: self.log.born_margin,
            ..TrenchLog::default()
        };
        let loose = self.seat(w, grow);
        self.thin(sphere);
        let fronts = self.bear(w, &loose, grow);
        self.feed_new();
        let mut role = vec![0_u8; CELLS];
        let mut slab = Vec::new();
        let mut suction = Vec::new();
        for h in &self.hinges {
            let pull = h.pull(w.full_my);
            if pull > 0 {
                let down = cell_at(sphere, h.pos, h.normal, CELL_KM / 2);
                let up = cell_at(sphere, h.pos, h.normal, -CELL_KM / 2);
                slab.push((down, h.under, h.normal.map(|v| -v), pull));
                suction.push((up, h.over, h.normal, pull));
            }
            let q = sphere.cell_of(h.pos);
            let mut mark = |c: usize| {
                if w.edge.other[c] == NONE {
                    return;
                }
                let (along, across) = h.offsets(sphere.centre[c]);
                if along.abs() > h.m / 2000 + CELL_KM / 2 || across.abs() > 3 * CELL_KM / 2 {
                    return;
                }
                if w.plate[c] == h.under && w.edge.other[c] == h.over {
                    role[c] = SINKS;
                } else if w.plate[c] == h.over && w.edge.other[c] == h.under && role[c] == 0 {
                    role[c] = RIDES;
                }
            };
            mark(q);
            for &(m, _) in &sphere.links[q] {
                mark(m as usize);
                for &(k, _) in &sphere.links[m as usize] {
                    mark(k as usize);
                }
            }
        }
        (role, slab, suction, fronts)
    }

    /// Each hinge finds its two plates on the grid, a cell either side
    /// of its line, and lives or dies.
    fn seat(&mut self, w: &View, grow: bool) -> Vec<Hinge> {
        let sphere = w.sphere;
        let solid =
            |r: &Rock| r.class == CONTINENT || r.class == TERRANE && r.margins & ACCRETED != 0;
        let mut kept: Vec<Hinge> = Vec::with_capacity(self.hinges.len());
        let mut seated: Vec<(usize, usize, i64, usize)> = Vec::new();
        let mut loose = Vec::new();
        for mut h in std::mem::take(&mut self.hinges) {
            h.over = alias_of(w.alias, h.over);
            h.under = alias_of(w.alias, h.under);
            let x = h.pos;
            // Its edge: the nearest side of the grid it holds (as a
            // side is held, `bear`) between a cell of the plate that
            // rides, behind, and a cell of the plate that sinks, before
            // (one of the two at least as it knew them: a plate cut in
            // two keeps its trench). Where the plates' bookkeeping has
            // moved the edge away (a block docked before it, new crust
            // built out, a part of a plate given to its neighbour), the
            // hinge is loose: `bear` sets it again on the sides of the
            // edge as it now lies.
            let mut cells = vec![sphere.cell_of(x)];
            for &(m, _) in &sphere.links[cells[0]] {
                cells.push(m as usize);
                cells.extend(sphere.links[m as usize].iter().map(|l| l.0 as usize));
            }
            cells.sort_unstable();
            cells.dedup();
            let held = cells
                .iter()
                .flat_map(|&c| sides(sphere, c).map(move |n| (c, n)))
                .filter(|&(c, n)| {
                    let (o, u) = (w.plate[c], w.plate[n]);
                    o != u
                        && w.group[o as usize] != w.group[u as usize]
                        && (o == h.over || u == h.under)
                        && o != h.under
                        && u != h.over
                        && dot(sub(sphere.centre[n], sphere.centre[c]), h.normal) > 0
                })
                .filter_map(|(c, n)| {
                    let at = normalize(add(sphere.centre[c], sphere.centre[n]));
                    let (along, across) = h.offsets(at);
                    // (Along the line as far as half a cell: the grid
                    // cuts a moving edge otherwise at each step, and
                    // the line is where it was whatever sides it has.)
                    (along.abs() <= (h.m / 2000).max(CELL_KM / 2) + CELL_KM / 4
                        && across.abs() <= 3 * CELL_KM / 2)
                        .then_some((along.abs() + across.abs(), c, n))
                })
                .min();
            let Some((off, up, down)) = held else {
                let here: Vec<u8> = cells.iter().map(|&c| w.plate[c]).collect();
                let (over, under) = (here.contains(&h.over), here.contains(&h.under));
                let why = if w.group[h.over as usize] == w.group[h.under as usize] {
                    0
                } else if over && under {
                    4
                } else if over {
                    1
                } else if under {
                    2
                } else {
                    3
                };
                self.log.loose[why] += 1;
                loose.push(h);
                continue;
            };
            (h.over, h.under) = (w.plate[up], w.plate[down]);
            // Crust that cannot sink stands where the floor sank, before
            // ocean floor: it will ride over that floor, and nothing
            // sinks this way any more.
            if solid(&w.rock[down]) && w.rock[up].class == OCEAN {
                self.log.jammed += 1;
                continue;
            }
            let closing = -dot(
                sub(
                    cross(w.omega[h.under as usize], h.pos),
                    cross(w.omega[h.over as usize], h.pos),
                ),
                h.normal,
            );
            if closing <= -FORCE_LEAST_UM {
                self.log.parted += 1;
                continue;
            }
            // The floor at the hinge is too young and thin to carry the
            // slab: it breaks (a ridge has come to the trench).
            // (Read on the oldest floor of the plate that sinks within
            // two cells before the line: a hole of the floor's
            // sampling beside a trench is filled with new floor.)
            let coming = [1, 3, 5]
                .iter()
                .map(|&k| cell_at(sphere, h.pos, h.normal, k * CELL_KM / 2))
                .chain(std::iter::once(down))
                .filter(|&c| w.plate[c] == h.under && w.rock[c].class == OCEAN)
                .map(|c| i64::from(w.rock[c].born_my.saturating_sub(w.now_my)))
                .max();
            if coming.is_some_and(|age| age < SLAB_YOUNG_MY) && h.slab_km > 0 {
                self.log.young += 1;
                continue;
            }
            if grow {
                let sunk = closing.max(0) * w.step_my / 1000;
                let r = &w.rock[down];
                if r.class == OCEAN {
                    h.sink(sunk, i64::from(r.born_my.saturating_sub(w.now_my)));
                } else if w.rock[up].class != OCEAN {
                    // Two continents have met: the slab hangs from the
                    // edge of the one that followed its floor down, and
                    // drags its crust (version 18).
                    h.light_km2 += sunk * i64::from(r.thick) / 10;
                }
            }
            if h.light_km2 > 0
                && slab_weight(h.age_my, w.full_my) * h.slab_km.min(SLAB_FULL_KM) / SLAB_FULL_KM
                    <= 1000 * h.light_km2 / CRUST_FLOATS_KM2
            {
                self.log.broke += 1;
                continue;
            }
            seated.push((up, down, off, kept.len()));
            kept.push(h);
        }
        // Two hinges of two trenches on one side of the grid: the same
        // stretch of edge claimed twice (an edge moved onto another by
        // the plates' bookkeeping); the nearer stays. Two hinges of one
        // trench may find the same side: they stand for two stretches
        // of its line, which is finer than the grid.
        seated.sort_unstable();
        let mut gone = vec![false; kept.len()];
        for pair in seated.windows(2) {
            let (first, next) = (pair[0].3, pair[1].3);
            if (pair[0].0, pair[0].1) == (pair[1].0, pair[1].1)
                && kept[first].trench != kept[next].trench
                && !gone[first]
            {
                kept[first].slab_km = kept[first].slab_km.max(kept[next].slab_km);
                kept[first].fed_km2 += kept[next].fed_km2;
                gone[next] = true;
                self.log.doubled += 1;
            }
        }
        let mut k = 0;
        kept.retain(|_| {
            k += 1;
            !gone[k - 1]
        });
        self.hinges = kept;
        loose
    }

    /// Two hinges of the same plates on the same stretch of line (their
    /// edge was moved onto one place) are one: the first stays.
    fn thin(&mut self, sphere: &Sphere) {
        let seats = self.seats(sphere);
        let mut gone = vec![false; self.hinges.len()];
        for k in 0..self.hinges.len() {
            let h = self.hinges[k];
            let twin = Self::around(sphere, &seats, sphere.cell_of(h.pos)).any(|j| {
                let o = &self.hinges[j];
                let (along, across) = o.offsets(h.pos);
                j < k
                    && !gone[j]
                    && (o.over, o.under) == (h.over, h.under)
                    && along.abs() < o.m / 4000
                    && across.abs() < CELL_KM / 2
            });
            if twin {
                gone[k] = true;
                self.log.doubled += 1;
            }
        }
        let mut k = 0;
        self.hinges.retain(|_| {
            k += 1;
            !gone[k - 1]
        });
    }

    /// Each trench's hinges in order along its line ([`chain`]), cut
    /// where two neighbours lie more than [`BREAK_KM`] apart: the
    /// stretches of each line, each from tip to tip.
    pub(in crate::history) fn stretches(&self) -> Vec<Vec<usize>> {
        let mut of: Vec<Vec<usize>> = vec![Vec::new(); self.known.len()];
        for (k, h) in self.hinges.iter().enumerate() {
            of[h.trench as usize].push(k);
        }
        let mut out = Vec::new();
        for ks in of.into_iter().filter(|ks| !ks.is_empty()) {
            let at: Vec<V3> = ks.iter().map(|&k| self.hinges[k].pos).collect();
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

    /// The length of line each hinge stands for (version 24: the line's
    /// own, not the side of the grid it finds): half the way to each of
    /// its neighbours along its stretch (read along the line), a tip as
    /// far beyond itself as toward its neighbour, a hinge alone a cell.
    fn measure(&mut self) {
        for run in self.stretches() {
            for (i, &k) in run.iter().enumerate() {
                // (Along the line only: two hinges side by side across
                // it, where the grid cut the edge a cell aside, stand
                // for no more line than one.)
                let h = &self.hinges[k];
                let along = cross(h.pos, h.normal);
                let gap = |j: usize| {
                    dot(sub(self.hinges[run[j]].pos, h.pos), along).abs() * RADIUS_KM / ONE
                };
                let before = (i > 0).then(|| gap(i - 1));
                let after = (i + 1 < run.len()).then(|| gap(i + 1));
                let km = match (before, after) {
                    (Some(a), Some(b)) => i64::midpoint(a, b),
                    (Some(a), None) | (None, Some(a)) => a,
                    (None, None) => CELL_KM,
                };
                self.hinges[k].m = (km * 1000).max(1000);
            }
        }
    }

    /// For each pair of plates, its trenches' hinges, each with how far
    /// across its line it takes the two plates' closing: as far as they
    /// go in a step, and two cells more (the reach where a hinge decides
    /// what sinks, [`Trenches::reach`]).
    fn domain(&self, w: &View, from: usize) -> Domain {
        let mut out: Domain = std::collections::HashMap::new();
        for (k, h) in self.hinges.iter().enumerate().skip(from) {
            let far = (norm(cross(w.omega[h.over as usize], h.pos))
                + norm(cross(w.omega[h.under as usize], h.pos)))
                * w.step_my
                / 1000
                + 2 * CELL_KM;
            out.entry((h.over.min(h.under), h.over.max(h.under)))
                .or_default()
                .push((k, far));
        }
        out
    }

    /// Whether a piece of edge between plates `a` and `b` at `at` is
    /// the edge of a trench of the same two plates, shown by the grid
    /// aside of its line (version 26): beside the stretch of line a hinge
    /// stands for, within the hinge's domain across it, whichever way it
    /// faces (an island of one plate's cells across the line has both).
    /// Two plates have one edge: where a trench stands on it, its slab
    /// takes their closing, and nothing there is a front of its own.
    /// Past a trench's tip the edge is a front still, where the tear may
    /// run on.
    fn beside(&self, domain: &Domain, (a, b): (u8, u8), at: V3) -> bool {
        domain.get(&(a.min(b), a.max(b))).is_some_and(|hs| {
            hs.iter().any(|&(k, far)| {
                let h = &self.hinges[k];
                let (along, across) = h.offsets(at);
                along.abs() <= h.m / 2000 + CELL_KM / 2 && across.abs() <= far
            })
        })
    }

    /// Hinges are born on the sides of the grid between two plates where
    /// no hinge stands, only where the compressive front of those two
    /// plates has given way (`born`); a hinge whose edge the plates'
    /// bookkeeping moved is lost, not set again on that outline
    /// (version 25), counted with the others lost. Every other side between
    /// two plates with no hinge is a compressive front: its forces are
    /// read (`forces::drive_from`).
    fn bear(&mut self, w: &View, loose: &[Hinge], grow: bool) -> Vec<FrontSide> {
        let sphere = w.sphere;
        let mut fronts: Vec<FrontSide> = Vec::new();
        let mut forced = vec![(0_i64, NONE, NONE); CELLS];
        let gives = |a: u8, b: u8| w.gives.contains(&(a.min(b), a.max(b)));
        let hold = |c: usize| holds(w.heat[c], &w.rock[c], w.now_my, w.full_my);
        let seats = self.seats(sphere);
        let domain = self.domain(w, 0);
        let mut crest_at: Vec<Vec<u32>> = vec![Vec::new(); CELLS];
        for (k, r) in w.crests.iter().enumerate() {
            crest_at[sphere.cell_of(r.pos)].push(k as u32);
        }
        let mut fresh: Vec<Side> = Vec::new();
        for c in 0..CELLS {
            let other = w.edge.other[c];
            if other == NONE {
                continue;
            }
            let mine = w.plate[c];
            for n in sides(sphere, c) {
                if w.plate[n] != other || (w.edge.other[n] == mine && n < c) {
                    continue;
                }
                let (at, normal, m) = side_line(sphere, w.plate, w.edge, c, n);
                if m < 1000 {
                    continue;
                }
                let pair = |h: &Hinge| {
                    (h.over, h.under) == (mine, other) || (h.over, h.under) == (other, mine)
                };
                let held = Self::around(sphere, &seats, c).any(|k| {
                    let h = &self.hinges[k];
                    let (along, across) = h.offsets(at);
                    pair(h)
                        && along.abs() <= h.m / 2000 + CELL_KM / 4
                        && across.abs() <= 3 * CELL_KM / 2
                });
                let (mine_cont, theirs_cont) = (w.rock[c].class != OCEAN, w.rock[n].class != OCEAN);
                if held || mine_cont && theirs_cont {
                    continue;
                }
                // The edge of a ridge of these two plates, within a
                // crest's reach of it (version 26): it opens there, or
                // slides along its transform faults, and the grid's
                // outline wanders a cell about its line. Two plates have
                // one edge, and where a ridge stands on it nothing there
                // is a front of its own; the ridge dies when its plates
                // close across it, and its edge is a front from then on.
                if ridge_edge(sphere, w, &crest_at, (mine, other), at) {
                    self.log.ridge_km += (m / 1000) as u32;
                    continue;
                }
                // The same edge as a trench of these two plates, which
                // the grid shows a few cells aside of its line: that
                // trench's slab takes the two plates' closing there. No
                // front: it neither resists nor gives way (version 26).
                if self.beside(&domain, (mine, other), at) {
                    self.log.beside_km += (m / 1000) as u32;
                    continue;
                }
                let rel = sub(
                    cross(w.omega[mine as usize], at),
                    cross(w.omega[other as usize], at),
                );
                let closing = dot(rel, normal);
                let slide = norm(sub(rel, scale(normal, closing)));
                // No trench here: a compressive front wherever the
                // forces press the two plates on each other
                // (`forces::drive_from` reads it). It holds what the
                // weaker of its two sides holds.
                fronts.push((c, mine, other, normal, hold(c).min(hold(n))));
                if closing > 0 && 2 * closing >= slide {
                    self.log.fronts_km += (m / 1000) as u32;
                }
                // Overwhelmed, the front is forced to close: once it has
                // closed by the slab a trench begins with, it gives way
                // (Gurnis, Hall and Lavier 2004: 100 to 150 km of
                // convergence before a slab sinks of itself). Until
                // version 23 two steps running, whatever the rate.
                if !grow || !gives(mine, other) || closing < FORCE_LEAST_UM {
                    continue;
                }
                let key = (mine.min(other), mine.max(other));
                let before = [c, n]
                    .into_iter()
                    .flat_map(|x| {
                        std::iter::once(x).chain(sphere.links[x].iter().map(|l| l.0 as usize))
                    })
                    .filter_map(|x| self.forced.get(x))
                    .filter(|f| (f.1, f.2) == key)
                    .map(|f| f.0)
                    .max()
                    .unwrap_or(0);
                let now = before + closing * w.step_my / 1000;
                for x in [c, n] {
                    if forced[x].0 < now {
                        forced[x] = (now, key.0, key.1);
                    }
                }
                {
                    fresh.push(Side {
                        c,
                        n,
                        at,
                        normal,
                        m,
                        forced: now,
                        sinks: if mine_cont {
                            Some(false)
                        } else if theirs_cont {
                            Some(true)
                        } else {
                            None
                        },
                    });
                }
            }
        }
        // (Version 25: a hinge whose edge the plates' bookkeeping moved
        // is not laid again on the edge where it now lies: a line is
        // not drawn again on the grid's outline. It is lost.)
        self.log.lost += loose.len() as u32;
        if grow {
            self.forced = forced;
        }
        self.measure();
        self.born(w, &fresh);
        fronts
    }

    /// A front that gave way (version 24: one line for one front, not a
    /// trench for each stretch the grid cuts it in). The sides of a
    /// pair of plates pressed on each other, where their front gave way,
    /// that touch are one front, and one trench is born of it whole:
    /// its hinges on the sides where the plates close (however askew)
    /// and the floor is heavy enough to sink, its polarity decided
    /// once for all of it (ocean floor sinks under a continent or an
    /// arc; of two floors, where a trench of these two plates ends
    /// beside it the same plate as there, the tear running on; else
    /// where this step's floor has already sunk one way there that way,
    /// else the older on the mean along the front).
    ///
    /// **A trench lengthens only at its tips, only where the front
    /// beyond gave way**: a front that gives way beside the tip of a
    /// trench of the same two plates and the same polarity is that
    /// trench's line, run on (`TrenchLog::ran_on`). Where it reaches the
    /// tips of two such trenches the two are one line from then on
    /// (`TrenchLog::linked`): the same plate sinks under the same plate
    /// along one edge, torn through between them. No hinge is added
    /// where no front gave way, nor between a trench's plate and a
    /// third plate (a trench never branches sideways).
    fn born(&mut self, w: &View, fresh: &[Side]) {
        let sphere = w.sphere;
        let mut at_cell: std::collections::HashMap<usize, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, s) in fresh.iter().enumerate() {
            at_cell.entry(s.c).or_default().push(i);
            at_cell.entry(s.n).or_default().push(i);
        }
        let key = |s: &Side| {
            let (a, b) = (w.plate[s.c], w.plate[s.n]);
            (a.min(b), a.max(b))
        };
        let mut run = vec![usize::MAX; fresh.len()];
        let mut runs = 0;
        for i0 in 0..fresh.len() {
            if run[i0] != usize::MAX {
                continue;
            }
            run[i0] = runs;
            let mut todo = vec![i0];
            while let Some(i) = todo.pop() {
                for cell in [fresh[i].c, fresh[i].n] {
                    let near = std::iter::once(cell)
                        .chain(sphere.links[cell].iter().map(|l| l.0 as usize));
                    for m in near {
                        for &j in at_cell.get(&m).map_or(&[][..], Vec::as_slice) {
                            if run[j] == usize::MAX && key(&fresh[j]) == key(&fresh[i]) {
                                run[j] = runs;
                                todo.push(j);
                            }
                        }
                    }
                }
            }
            runs += 1;
        }
        // The tips of the trenches as they stand, each with the way its
        // line runs out there (none for a lone hinge).
        let way_out = |k: usize, j: usize| {
            (k != j).then(|| {
                let x = self.hinges[k].pos;
                normalize(tangent(x, sub(x, self.hinges[j].pos)))
            })
        };
        let tips: Vec<(usize, Option<V3>)> = self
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
        // The longest front gives way first: a front of the same two
        // plates beside the trench it bore is in that trench's domain
        // (`beside`), the slab born there takes their closing.
        let mut order: Vec<(i64, usize)> = (0..runs)
            .map(|r| {
                let km: i64 = (0..fresh.len())
                    .filter(|&i| run[i] == r)
                    .map(|i| fresh[i].m)
                    .sum();
                (-km, r)
            })
            .collect();
        order.sort_unstable();
        let first_born = self.hinges.len();
        for (_, r) in order {
            let born_here = self.domain(w, first_born);
            let members: Vec<&Side> = (0..fresh.len())
                .filter(|&i| run[i] == r)
                .map(|i| &fresh[i])
                .filter(|s| !self.beside(&born_here, (w.plate[s.c], w.plate[s.n]), s.at))
                .collect();
            if members.is_empty() {
                continue;
            }
            let (lo, hi) = key(members[0]);
            // The trenches of these two plates whose tip this front
            // touches, and how many of its sides touch each.
            let mut touched: Vec<(u32, u8, usize, V3)> = Vec::new();
            let mut ends_held = 0_i64;
            for &(k, out) in &tips {
                let h = &self.hinges[k];
                if (h.over.min(h.under), h.over.max(h.under)) != (lo, hi) {
                    continue;
                }
                let near = members
                    .iter()
                    .filter(|s| km_between(s.at, h.pos) <= BREAK_KM)
                    .count();
                // (Version 25: a tear runs on ahead of its tip, never
                // back along its own line nor round the corner of a
                // plate: a front that lies behind the tip is a front of
                // its own.)
                let first = members
                    .iter()
                    .min_by_key(|s| km_between(s.at, h.pos))
                    .expect("a side");
                if near == 0 || !ahead(h.pos, out, first.at) {
                    continue;
                }
                ends_held += 1;
                match touched.iter_mut().find(|t| t.0 == h.trench) {
                    Some(t) => t.2 += near,
                    None => touched.push((h.trench, h.under, near, h.pos)),
                }
            }
            // To sink, the front's floor must be torn too at each of its
            // ends that no trench of these two plates holds, as deep as
            // the slab it forces down, and that rock holds as much as the
            // front's own: it gives way once forced by that slab for its
            // length and for each free end's tear (a short front pressed
            // between stretches that slide holds; a trench's tip runs on
            // more easily than a trench is born).
            let length = members.iter().map(|s| s.m / 1000).sum::<i64>();
            let forced = members.iter().map(|s| s.forced).sum::<i64>() / members.len() as i64;
            if !gives_way(forced, length, 2 - ends_held.min(2)) {
                continue;
            }
            // Its polarity, once: what its crust forces where it does
            // (the majority), else the trench it runs on, else the floor.
            let forced: i64 = members
                .iter()
                .filter_map(|s| {
                    let lo_sinks = s.sinks? == (w.plate[s.c] == lo);
                    Some(if lo_sinks { 1 } else { -1 })
                })
                .sum();
            let lo_sinks = if members.iter().any(|s| s.sinks.is_some()) && forced != 0 {
                forced > 0
            } else if let Some(t) = touched.iter().max_by_key(|t| (t.2, std::cmp::Reverse(t.0))) {
                t.1 == lo
            } else {
                let already: i64 = self
                    .unfed
                    .iter()
                    .filter(|u| (u.1.min(u.2), u.1.max(u.2)) == (lo, hi))
                    .filter(|u| members.iter().any(|s| km_between(s.at, u.0) <= 3 * CELL_KM))
                    .map(|u| if u.2 == lo { u.3 } else { -u.3 })
                    .sum();
                let mut ages = [(0_i64, 0_i64); 2];
                for s in members.iter().filter(|s| s.sinks.is_none()) {
                    for cell in [s.c, s.n] {
                        let side = usize::from(w.plate[cell] == hi);
                        ages[side].0 += i64::from(w.rock[cell].born_my.saturating_sub(w.now_my));
                        ages[side].1 += 1;
                    }
                }
                let mean = |k: usize| ages[k].0 * 1000 / ages[k].1.max(1);
                if already == 0 {
                    mean(0) > mean(1)
                } else {
                    already > 0
                }
            };
            let under = if lo_sinks { lo } else { hi };
            let mut new: Vec<Hinge> = Vec::new();
            for s in &members {
                let mine = w.plate[s.c];
                let mine_sinks = mine == under;
                if s.sinks.is_some_and(|f| f != mine_sinks) {
                    continue;
                }
                let down = if mine_sinks { s.c } else { s.n };
                // The floor must be heavy enough to sink (as at a
                // margin that gives way).
                let age = i64::from(w.rock[down].born_my.saturating_sub(w.now_my));
                if slab_weight(age, w.full_my) == 0 {
                    continue;
                }
                new.push(Hinge {
                    trench: u32::MAX,
                    over: w.plate[if mine_sinks { s.n } else { s.c }],
                    under,
                    pos: s.at,
                    normal: if mine_sinks {
                        s.normal.map(|v| -v)
                    } else {
                        s.normal
                    },
                    m: s.m,
                    slab_km: FORCED_KM,
                    age_my: age,
                    light_km2: 0,
                    fed_km2: 0,
                });
            }
            if new.is_empty() {
                continue;
            }
            // The trenches of the same polarity it runs on: the oldest
            // keeps its name, the others join it.
            let mut on: Vec<u32> = touched
                .iter()
                .filter(|t| t.1 == under)
                .map(|t| t.0)
                .collect();
            on.sort_unstable();
            // Its line: the tear through the floor that gave way, run
            // on from the tip it lengthens (version 25).
            let anchor = on
                .first()
                .and_then(|&f| touched.iter().find(|t| t.0 == f))
                .map(|t| t.3);
            lay_taut(&mut new, anchor);
            let trench = if let Some(&first) = on.first() {
                self.log.ran_on += new.len() as u32;
                for &other in &on[1..] {
                    for h in &mut self.hinges {
                        if h.trench == other {
                            h.trench = first;
                        }
                    }
                    self.log.linked += 1;
                }
                first
            } else {
                self.log.born_front += 1;
                self.known.push(Trench {
                    born_my: w.now_my,
                    birth: Birth::Front,
                });
                (self.known.len() - 1) as u32
            };
            for mut h in new {
                h.trench = trench;
                self.hinges.push(h);
            }
        }
        self.measure();
    }

    /// The floor that sank at this step where no trench stood yet feeds
    /// the arc of the trench born there since, if it sank that way.
    fn feed_new(&mut self) {
        for (at, over, under, km2) in std::mem::take(&mut self.unfed) {
            let near = (0..self.hinges.len())
                .filter(|&k| (self.hinges[k].over, self.hinges[k].under) == (over, under))
                .map(|k| (km_between(self.hinges[k].pos, at), k))
                .min();
            if let Some((km, k)) = near
                && km <= SEEK_MOST * CELL_KM
            {
                self.hinges[k].fed_km2 += km2;
            }
        }
    }

    /// The hinges as the history keeps them.
    pub(in crate::history) fn record(&self, full_my: i64) -> Vec<TrenchPoint> {
        self.hinges
            .iter()
            .map(|h| {
                let of = self.known[h.trench as usize];
                TrenchPoint {
                    trench: h.trench,
                    birth: of.birth,
                    born_my: of.born_my,
                    over: h.over,
                    under: h.under,
                    at: h.pos,
                    normal: h.normal,
                    km: (h.m / 1000) as u16,
                    slab_km: h.slab_km as u16,
                    pull: h.pull(full_my).min(i64::from(u16::MAX)) as u16,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hinge with a slab of this length, of old floor.
    fn hinge(slab_km: i64) -> Hinge {
        Hinge {
            trench: 0,
            over: 0,
            under: 1,
            pos: [ONE, 0, 0],
            normal: [0, ONE, 0],
            m: CELL_KM * 1000,
            slab_km,
            age_my: 120,
            light_km2: 0,
            fed_km2: 0,
        }
    }

    #[test]
    fn a_slab_pulls_more_as_it_lengthens_down_to_the_base_of_the_upper_mantle() {
        let full_my = 100;
        let pulls: Vec<i64> = [0, 110, 330, 550, 660, 1500]
            .iter()
            .map(|&km| hinge(km).pull(full_my))
            .collect();
        assert_eq!(pulls[0], 0, "no slab, no pull");
        assert!(pulls.windows(2).take(4).all(|w| w[0] < w[1]), "{pulls:?}");
        assert_eq!(pulls[2] * 2, pulls[4], "half a slab pulls half: {pulls:?}");
        assert_eq!(pulls[4], pulls[5], "deeper than 660 km is carried");
        // What goes down lengthens it, and no further than the base.
        let mut h = hinge(0);
        h.sink(200, 80);
        assert_eq!((h.slab_km, h.age_my), (200, 80));
        h.sink(200, 40);
        assert_eq!((h.slab_km, h.age_my), (400, 60));
        h.sink(5000, 40);
        assert_eq!((h.slab_km, h.age_my), (SLAB_FULL_KM, 40));
        // The light crust it drags takes from the pull.
        let mut dragged = hinge(SLAB_FULL_KM);
        dragged.light_km2 = CRUST_FLOATS_KM2 / 2;
        assert!(dragged.pull(full_my) < pulls[4]);
    }

    /// A continent on one side of a great circle, ocean floor on the
    /// other: the trench around it, and its whole pull.
    fn ring(sphere: &Sphere, pole: V3) -> (i64, i64) {
        let pole = normalize(pole);
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(dot(sphere.centre[c], pole) < 0))
            .collect();
        let rock: Vec<Rock> = plate
            .iter()
            .map(|&p| Rock::plain(if p == 0 { CONTINENT } else { OCEAN }, 70))
            .collect();
        let trenches = Trenches::rim(sphere, &plate, &rock, 0);
        assert!(trenches.hinges.iter().all(|h| (h.over, h.under) == (0, 1)));
        (
            trenches.hinges.iter().map(|h| h.m).sum::<i64>() / 1000,
            trenches
                .hinges
                .iter()
                .map(|h| Hinge { age_my: 120, ..*h }.pull(100))
                .sum(),
        )
    }

    #[test]
    fn a_trench_pulls_by_its_length_however_the_grid_cuts_it() {
        let sphere = Sphere::new();
        // Along the grid's lines (a face's middle), then askew: on the
        // grid the second is a staircase of half as many cells again.
        let (straight_km, straight) = ring(&sphere, [0, 0, ONE]);
        let around = 2 * 314_159 * RADIUS_KM / 100_000;
        for pole in [[0, ONE, ONE], [300_000, 500_000, ONE], [ONE, ONE, ONE]] {
            let (km, pull) = ring(&sphere, pole);
            assert!(
                (km - around).abs() * 100 <= around * 3,
                "{pole:?}: {km} km of trench for a great circle of {around}"
            );
            assert!(
                (pull - straight).abs() * 100 <= straight * 3,
                "{pole:?}: pull {pull}, straight {straight}"
            );
        }
        assert!(
            (straight_km - around).abs() * 100 <= around * 3,
            "{straight_km} km for {around}"
        );
    }

    /// Two plates of old ocean floor, each half the sphere, the second
    /// closing on the first at 20 mm a year around `(0, -1, 0)`: the
    /// trenches read at two steps with these fronts overwhelmed.
    fn closing(gives: &[(u8, u8)], floor_my: u16) -> (Trenches, Vec<FrontSide>) {
        let sphere = Sphere::new();
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let mut rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
        for (c, r) in rock.iter_mut().enumerate() {
            // The second plate's floor is the older.
            r.born_my = floor_my + 20 * u16::from(plate[c]);
        }
        let group: [u8; MAXP] = std::array::from_fn(|p| p as u8);
        let mut omega = vec![[0_i64; 3]; MAXP];
        omega[1] = [0, 0, 20_000];
        let edge = facing(&sphere, &plate, |_, _| false);
        let mut trenches = Trenches::default();
        // Two steps: at 20 mm a year a front is forced 100 km a step,
        // and gives way once forced by the slab a trench begins with.
        let mut fronts = Vec::new();
        for _ in 0..2 {
            (.., fronts) = trenches.read(
                &View {
                    sphere: &sphere,
                    plate: &plate,
                    group: &group,
                    rock: &rock,
                    omega: &omega,
                    edge: &edge,
                    alias: &group,
                    heat: &vec![0; CELLS],
                    gives,
                    now_my: 0,
                    full_my: 80,
                    step_my: 5,
                    crests: &[],
                },
                true,
            );
        }
        (trenches, fronts)
    }

    #[test]
    fn no_trench_is_born_where_plates_close_until_their_front_gives_way() {
        // Two plates close at 20 mm a year: until version 22 a trench
        // was born at once. Now their edge is a front, and holds.
        let (held, fronts) = closing(&[], 150);
        assert_eq!(held.hinges.len(), 0);
        assert_eq!(held.log.born_front, 0);
        assert!(fronts.len() > 300, "{}", fronts.len());
        assert!(fronts.iter().all(|f| f.4 > 0));
        assert!(held.log.fronts_km > 5_000, "{}", held.log.fronts_km);
        // The front has given way: a trench is born where they close,
        // the older floor sinks, with the slab the push forced down.
        let (born, _) = closing(&[(0, 1)], 150);
        assert!(born.log.born_front >= 1);
        assert!(born.hinges.len() > 100, "{}", born.hinges.len());
        assert!(born.hinges.iter().all(|h| (h.over, h.under) == (0, 1)));
        assert!(born.hinges.iter().all(|h| h.slab_km == FORCED_KM));
        assert!(born.known.iter().all(|t| t.birth == Birth::Front));
        // One front, one trench (until version 23, one for each stretch
        // the grid cut it in).
        assert_eq!(born.known.len(), 1);
        assert_eq!(born.log.born_front, 1);
        // Nowhere where they part (the far side of the sphere).
        assert!(born.hinges.iter().all(|h| h.pos[1] < 0));
        // A floor too young to sink does not: the front gives way
        // onto nothing.
        let (young, _) = closing(&[(0, 1)], 5);
        assert!(young.hinges.iter().all(|h| h.under == 1));
        let (younger, _) = closing(&[(0, 1)], 0);
        assert!(younger.hinges.iter().all(|h| h.under == 1));
    }

    #[test]
    fn the_edge_beside_a_trench_of_the_same_plates_is_no_front_of_its_own() {
        // A trench is born where two plates close (as above)...
        let sphere = Sphere::new();
        let (mut trenches, _) = closing(&[(0, 1)], 150);
        assert_eq!(trenches.known.len(), 1);
        // ...and the grid then shows a strip of the riding plate's
        // floor 100 to 190 km before its line: a second edge of the
        // same two plates, parallel to the first (version 25 bore a
        // second trench on it, and a strip of plate between the two).
        let x = |c: usize| sphere.centre[c][0];
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(x(c) < 0 && !(-30_000..-15_000).contains(&x(c))))
            .collect();
        let mut rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
        for (c, r) in rock.iter_mut().enumerate() {
            r.born_my = 150 + 20 * u16::from(plate[c]);
        }
        let group: [u8; MAXP] = std::array::from_fn(|p| p as u8);
        let mut omega = vec![[0_i64; 3]; MAXP];
        omega[1] = [0, 0, 20_000];
        let edge = facing(&sphere, &plate, |_, _| false);
        let mut fronts = Vec::new();
        for _ in 0..2 {
            (.., fronts) = trenches.read(
                &View {
                    sphere: &sphere,
                    plate: &plate,
                    group: &group,
                    rock: &rock,
                    omega: &omega,
                    edge: &edge,
                    alias: &group,
                    heat: &vec![0; CELLS],
                    gives: &[(0, 1)],
                    now_my: 0,
                    full_my: 80,
                    step_my: 5,
                    crests: &[],
                },
                true,
            );
        }
        // The trench's slab takes the two plates' closing there: the
        // strip's edges neither resist nor give way.
        let closing_strip = |c: usize| x(c) < -10_000 && sphere.centre[c][1] < -300_000;
        assert!(fronts.iter().all(|f| !closing_strip(f.0)));
        assert!(trenches.log.beside_km > 1_000, "{}", trenches.log.beside_km);
        assert_eq!(trenches.known.len(), 1);
        assert!(trenches.hinges.iter().all(|h| h.trench == 0));
    }

    #[test]
    fn the_edge_of_a_ridge_of_the_same_plates_is_no_front() {
        // Two plates close along their edge (as above), but a ridge of
        // theirs stands on it (its crests on the edge): the edge is the
        // ridge's, and neither resists nor gives way (version 26; until
        // then a trench was born on the ridge).
        let sphere = Sphere::new();
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let mut rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
        for (c, r) in rock.iter_mut().enumerate() {
            r.born_my = 150 + 20 * u16::from(plate[c]);
        }
        let group: [u8; MAXP] = std::array::from_fn(|p| p as u8);
        let mut omega = vec![[0_i64; 3]; MAXP];
        omega[1] = [0, 0, 20_000];
        let edge = facing(&sphere, &plate, |_, _| false);
        let crests: Vec<Crest> = (0..CELLS)
            .filter(|&c| plate[c] == 0 && sides(&sphere, c).any(|n| plate[n] == 1))
            .map(|c| Crest {
                ridge: 0,
                a: 0,
                b: 1,
                pos: sphere.centre[c],
                normal: [-ONE, 0, 0],
                seg: 0,
                step: false,
            })
            .collect();
        let mut trenches = Trenches::default();
        let mut fronts = Vec::new();
        for _ in 0..2 {
            (.., fronts) = trenches.read(
                &View {
                    sphere: &sphere,
                    plate: &plate,
                    group: &group,
                    rock: &rock,
                    omega: &omega,
                    edge: &edge,
                    alias: &group,
                    heat: &vec![0; CELLS],
                    gives: &[(0, 1)],
                    now_my: 0,
                    full_my: 80,
                    step_my: 5,
                    crests: &crests,
                },
                true,
            );
        }
        assert!(fronts.is_empty(), "{}", fronts.len());
        assert_eq!(trenches.log.born_front, 0);
        assert!(trenches.hinges.is_empty());
        assert!(trenches.log.ridge_km > 5_000, "{}", trenches.log.ridge_km);
    }

    #[test]
    fn a_trench_dies_where_the_floor_that_comes_is_too_young_to_carry_its_slab() {
        // A trench born on old floor lives at the next reading...
        let sphere = Sphere::new();
        let (mut trenches, _) = closing(&[(0, 1)], 150);
        let alive = trenches.hinges.len();
        assert!(alive > 100);
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let group: [u8; MAXP] = std::array::from_fn(|p| p as u8);
        let mut omega = vec![[0_i64; 3]; MAXP];
        omega[1] = [0, 0, 20_000];
        let edge = facing(&sphere, &plate, |_, _| false);
        let read = |trenches: &mut Trenches, floor_my: u16| {
            let mut rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
            for r in &mut rock {
                r.born_my = floor_my;
            }
            trenches.read(
                &View {
                    sphere: &sphere,
                    plate: &plate,
                    group: &group,
                    rock: &rock,
                    omega: &omega,
                    edge: &edge,
                    alias: &group,
                    heat: &vec![0; CELLS],
                    gives: &[],
                    now_my: 0,
                    full_my: 80,
                    step_my: 5,
                    crests: &[],
                },
                true,
            );
        };
        read(&mut trenches, 150);
        assert_eq!(trenches.log.young, 0);
        assert!(
            trenches.hinges.len() * 10 >= alive * 9,
            "{}",
            trenches.hinges.len()
        );
        // ... and dies once the floor at its hinge is a ridge's.
        read(&mut trenches, 3);
        assert!(
            trenches.log.young as usize * 10 >= alive * 9,
            "{}",
            trenches.log.young
        );
        assert!(
            trenches.hinges.len() * 10 <= alive,
            "{}",
            trenches.hinges.len()
        );
    }

    #[test]
    fn a_short_front_holds_where_a_long_one_gives_way_and_a_tip_runs_on_more_easily() {
        // A front of a cell's length, torn at both its ends, holds a
        // forcing that a front of 2,000 km gives way under.
        assert!(gives_way(160, 2_000, 2));
        assert!(!gives_way(160, CELL_KM, 2));
        // It gives way under more: its tears' work, spread on its length.
        assert!(gives_way(
            FORCED_KM * (CELL_KM + 2 * FORCED_KM) / CELL_KM + 1,
            CELL_KM,
            2
        ));
        // At a trench's tip one end is torn already: less is needed.
        let need = |free| {
            (1..2_000)
                .find(|&f| gives_way(f, CELL_KM, free))
                .expect("some")
        };
        assert!(
            need(0) < need(1) && need(1) < need(2),
            "{} {} {}",
            need(0),
            need(1),
            need(2)
        );
        assert_eq!(need(0), FORCED_KM);
    }

    #[test]
    fn a_line_is_put_in_order_whatever_the_order_its_points_come_in() {
        // Points along an arc of a great circle, shuffled.
        let at: Vec<V3> = (0..40_i64)
            .map(|k| {
                let a = (k * 37 % 40) * 20_000;
                normalize([cos(a), sin(a), 0])
            })
            .collect();
        let order = chain(&at);
        assert_eq!(order.len(), at.len());
        let along: Vec<i64> = order.iter().map(|&i| (i as i64 * 37) % 40).collect();
        let up = along.windows(2).all(|w| w[1] == w[0] + 1);
        let down = along.windows(2).all(|w| w[1] + 1 == w[0]);
        assert!(up || down, "{along:?}");
    }

    #[test]
    fn a_tear_runs_straight_through_the_floor_that_gave_way() {
        // The grid's sides along an edge askew to it: a staircase, half a
        // cell either side of a straight line.
        let teeth: Vec<V3> = (0..24)
            .map(|k| {
                let zig = if k % 2 == 0 { 40 } else { -40 };
                step(step([ONE, 0, 0], [0, ONE, 0], k * 80), [0, 0, ONE], zig)
            })
            .collect();
        let normals = vec![[0, 0, ONE]; teeth.len()];
        let line = taut(&teeth, &normals, None, TEAR_ROOM_KM);
        // One straight piece: every point on the great circle through the
        // two ends, its normal the piece's own, on the side given.
        let pole = normalize(cross(line[0].0, line[line.len() - 1].0));
        for (at, normal) in &line {
            assert!(dot(*at, pole).abs() * RADIUS_KM / ONE <= 2, "{at:?}");
            assert!(normal[2] > ONE * 99 / 100, "{normal:?}");
        }
        // A bend wider than the floor that gave way is kept: two pieces.
        let bent: Vec<V3> = (0..24)
            .map(|k| {
                let up = if k < 12 { 0 } else { (k - 11) * 80 };
                step(
                    step([ONE, 0, 0], [0, ONE, 0], k.min(12) * 80),
                    [0, 0, ONE],
                    up,
                )
            })
            .collect();
        let line = taut(&bent, &normals, None, TEAR_ROOM_KM);
        let pole = normalize(cross(line[0].0, line[line.len() - 1].0));
        let most = line
            .iter()
            .map(|p| dot(p.0, pole).abs() * RADIUS_KM / ONE)
            .max()
            .unwrap();
        assert!(most > 200, "{most} km");
    }

    #[test]
    fn a_trench_runs_on_ahead_of_its_tip_never_round_a_corner() {
        let tip = [ONE, 0, 0];
        let out = Some([0, ONE, 0]);
        let at = |east: i64, north: i64| step(step(tip, [0, ONE, 0], east), [0, 0, ONE], north);
        assert!(ahead(tip, out, at(100, 30)));
        assert!(ahead(tip, out, at(100, -90)));
        // Beside the tip, behind it, round the corner: no.
        assert!(!ahead(tip, out, at(30, 100)));
        assert!(!ahead(tip, out, at(-100, 0)));
        assert!(!ahead(tip, out, at(0, 100)));
        // A lone hinge has no way: anywhere.
        assert!(ahead(tip, None, at(-100, 0)));
    }

    #[test]
    fn a_cell_has_four_sides() {
        let sphere = Sphere::new();
        for c in 0..CELLS {
            assert_eq!(sides(&sphere, c).count(), 4, "cell {c}");
            assert!(
                sides(&sphere, c).all(|n| sides(&sphere, n).any(|b| b == c)),
                "cell {c}"
            );
        }
    }
}
