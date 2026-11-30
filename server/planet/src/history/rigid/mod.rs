//! The rigid model of the plates (the lead's 30 November 2026: « Je veux
//! un système qui permette d'avoir une construction des plaques et du
//! monde géologique réel. S'il faut enlever la grille, on enlève la
//! grille »).
//!
//! A plate is a face of a network of lines (`net`): its edges are its
//! ridges, trenches, fronts and collisions, polylines on the sphere, and
//! nothing else says where it is. Each plate turns rigidly about its
//! Euler pole, and its pole and rate come from the forces on it
//! (`forces`): slab pull per km of slab, trench suction, ridge push, the
//! mantle's heat under continents, against the mantle's drag; fronts and
//! collisions couple plates and all are solved together. Each line moves
//! by its kind (`motion`): a ridge halfway between its plates, a trench
//! with the plate that rides along it and across it with its hinge,
//! which the slab rolls back. One rule then makes and unmakes crust:
//! where a plate overruns its old edge a dated triangle of new floor is
//! born in its frame (`content`); where a line enters a plate, that part
//! of it has left its face: floor has sunk, continental crust piles on
//! the plate across or is scraped onto it. Everything a plate carries is
//! written once in a frame that turns with it and never resampled.
//!
//! The grid is a sampler only (`sample`): which face a point lies in,
//! then the newest thing that face's plate carries there; for the
//! mantle's heat, the plates' areas and drag, and the layers the rest of
//! the generator reads (`record`).

use super::*;
use crate::longitude;

mod content;
mod events;
mod forces;
mod geo;
mod motion;
mod net;
mod record;
mod rift;
mod sample;
mod square;
mod start;
mod topo;

pub use self::record::{LINE_COLLISION, LINE_FRONT, LINE_RIDGE, LINE_TRENCH, LineShape};

pub(crate) const P_RIGID_OCEAN: u64 = 0x0c50_0201;

/// The plates move in ticks of this many million years, several to a
/// recorded step (decided by us: a fast plate then moves about a cell a
/// tick, so a junction or a line that meets another moves little at a
/// time).
pub(crate) const TICK_MY: i64 = 1;

/// The plates' history lasts this long, My (decided by us: plates since
/// some 3.6 billion years ago, the oldest ocean floor's traces), the last
/// `steps × step_my` of it recorded.
pub(crate) const HISTORY_MY: i64 = 3_600;
/// The mantle at the start is this much hotter than today's, K, and cools
/// this much a billion years (Herzberg et al. 2010: +200 to 250 K in the
/// Archean, 50 to 100 K a billion years).
pub(crate) const START_EXCESS_K: i64 = 200;
pub(crate) const COOLING_K_GY: i64 = 60;
/// The mantle's viscosity falls by e for each this many K (decided by us:
/// an activation energy of some 300 kJ/mol near 1600 K).
pub(crate) const VISCOUS_K: i64 = 70;
/// Each km of crust above today's takes this off a slab's weight, ‰
/// (decided by us: an old slab's pull is undone by some 25 km more crust).
pub(crate) const CRUST_LIFTS: i64 = 40;
/// A tick lasts as long as the fastest plate takes to go this far, km,
/// between a tenth of a million years and a million.
pub(crate) const TICK_KM: i64 = 100;

/// `1000 × e^(−k / per)`.
pub(crate) fn efold(k: i64, per: i64) -> i64 {
    let mut v: i64 = 1_000_000;
    for _ in 0..k.max(0) {
        v -= v / per.max(1);
    }
    v / 1000
}

/// New floor older than this, My, is laid on its frame's lattice (see
/// [`Carried::fossilize`]).
const FOSSIL_MY: i64 = 2;
pub(crate) use self::{content::*, geo::*, net::*, sample::*};

/// A plate of the rigid model.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plate {
    pub(crate) alive: bool,
    /// Its turn, µm a year about its pole (a vector along the pole).
    pub(crate) omega: V3,
    /// The turn it makes in this step.
    pub(crate) stage: M3,
    /// The frame its new floor is written in.
    pub(crate) home: u32,
    pub(crate) born: usize,
    /// Its area and its continents' at this step, km².
    pub(crate) km2: i64,
    pub(crate) cont_km2: i64,
    /// The step it died (a name is given again only long after).
    pub(crate) died: usize,
}

impl Plate {
    const DEAD: Self = Self {
        alive: false,
        omega: [0; 3],
        stage: IDENTITY,
        home: 0,
        born: 0,
        km2: 0,
        cont_km2: 0,
        died: 0,
    };
}

/// What the start leaves to the rigid model: the supercontinent's
/// crust, its relief's grain, the mantle.
pub(crate) struct Base {
    pub(crate) field: Vec<i64>,
    pub(crate) crust_cut: i64,
    pub(crate) rough: Vec<i16>,
    pub(crate) broad: Vec<i16>,
    pub(crate) upwelling: V3,
    pub(crate) terranes: usize,
}

/// The planet while its rigid history runs.
pub(crate) struct Rigid<'a> {
    pub(crate) s: &'a Settings,
    pub(crate) sphere: &'a Sphere,
    pub(crate) rings: Vec<Vec<u32>>,
    pub(crate) net: Net,
    pub(crate) plates: Vec<Plate>,
    pub(crate) carried: Carried,
    pub(crate) index: Index,
    /// Each cell's plate at this step, and the neighbour pairs the lines
    /// did not separate consistently.
    pub(crate) plate: Vec<u8>,
    pub(crate) odd: u32,
    /// What each cell shows at this step.
    pub(crate) shown: Vec<Shown>,
    /// The cells whose plate carried nothing at their centre (filled from
    /// a neighbour): should be few.
    pub(crate) empty: Vec<bool>,
    pub(crate) class: Vec<u8>,
    pub(crate) age: Vec<i64>,
    /// The mantle.
    pub(crate) heat: Vec<i32>,
    pub(crate) deep: Vec<i32>,
    pub(crate) hotspots: Vec<V3>,
    pub(crate) base: Base,
    /// The forces of the last solve, each on its plate at its place
    /// (torques): what each side of a plate would do if it were cut.
    pub(crate) parts: Vec<(u8, V3, [i128; 3])>,
    pub(crate) t: usize,
    /// The clock since the start and the length of this tick, tenths of
    /// a million years.
    pub(crate) tick: u32,
    pub(crate) tick_my: i64,
    /// How long the whole history lasts, My.
    pub(crate) history_my: i64,
    pub(crate) log: Log,
    pub(crate) out: record::Out,
}

/// What happened, counted (the bilan reads it).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Log {
    /// Trenches born where a front gave way.
    pub trenches_born_front: u32,
    /// Trenches born inside a plate.
    pub trenches_born_inside: u32,
    /// Trenches that ran on along a front.
    pub trenches_lengthened: u32,
    /// Trenches that died of young floor.
    pub trenches_died_young: u32,
    /// Trenches that died, their slab gone.
    pub trenches_died_parted: u32,
    /// Ridges born from a front that opened.
    pub ridges_born: u32,
    /// Ridges that closed.
    pub ridges_died: u32,
    /// Ridges laid square to their parting.
    pub ridges_squared: u32,
    /// Plates torn in two.
    pub rifts: u32,
    /// Ticks whose lines crossed and were mended (see `topo`).
    pub mends: u32,
    /// Pairs of plates welded.
    pub welds: u32,
    /// Plates that vanished.
    pub plates_swallowed: u32,
    /// Trench runs that met crust and became collisions.
    pub collisions: u32,
    /// Slabs broken off by crust.
    pub slabs_broken: u32,
    /// Columns of crust scraped onto the plate across.
    pub accreted_cols: u32,
    /// Columns of crust piled on the crust across.
    pub piled_cols: u32,
    /// Neighbour pairs the lines labelled inconsistently, summed.
    pub odd_cells: u32,
    /// Cells whose plate carried nothing at their centre, summed.
    pub empty_cells: u32,
}

/// The history of the planet born from `seed`, by the rigid model.
pub fn run(seed: u64, s: &Settings, sphere: &Sphere, mosaic: &Mosaic) -> History {
    let mut w = start::begin(seed, s, sphere, mosaic);
    w.look();
    let window = s.steps as i64 * s.step_my;
    let total = std::env::var("RIGID_HISTORY_MY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(HISTORY_MY)
        .max(window);
    w.history_my = total;
    // Before the recorded window: the plates go on, nothing is kept.
    while i64::from(w.tick) < (total - window) * 10 {
        w.five_my();
        if std::env::var_os("RIGID_DEBUG").is_some() && w.tick.is_multiple_of(50) {
            w.debug();
        }
    }
    record::write(&mut w);
    for t in 1..=s.steps {
        w.t = t;
        w.five_my();
        record::write(&mut w);
        if std::env::var_os("RIGID_DEBUG").is_some() {
            w.debug();
        }
    }
    record::finish(w)
}

impl Rigid<'_> {
    /// Five million years: the mantle warms or cools under the crust,
    /// the plates move tick by tick, plates tear, old floor is laid on
    /// its lattice.
    fn five_my(&mut self) {
        forces::warm(self);
        let mut left = 50;
        while left > 0 {
            // A tick: the fastest plate moves about a cell.
            let fastest = (0..MAXP)
                .filter(|&p| self.plates[p].alive)
                .map(|p| norm(self.plates[p].omega))
                .max()
                .unwrap_or(0)
                .max(1);
            let d = (TICK_KM * 10_000 / fastest).clamp(1, 10).min(left);
            self.tick_my = d;
            self.tick += d as u32;
            left -= d;
            let t0 = std::time::Instant::now();
            self.advance();
            let t1 = std::time::Instant::now();
            self.see();
            if std::env::var_os("RIGID_TIME").is_some() {
                eprintln!(
                    "  tick d{d} fastest {} advance {} ms look {} ms empty {} lines {} plates {} cols {}",
                    fastest / 1000,
                    (t1 - t0).as_millis(),
                    t1.elapsed().as_millis(),
                    self.empty.iter().filter(|&&e| e).count(),
                    self.net.lines.len(),
                    self.plates.iter().filter(|p| p.alive).count(),
                    self.carried.cols.iter().filter(|c| c.alive).count()
                );
                let mut kinds = [[0_usize; 3]; 4];
                for l in &self.net.lines {
                    let k = l.kind as usize;
                    let km = l.km();
                    kinds[k][usize::from(km >= 100) + usize::from(km >= 1000)] += 1;
                }
                eprintln!(
                    "   lines by kind (<100, <1000, more km): {kinds:?} log {:?}",
                    (
                        self.log.rifts,
                        self.log.plates_swallowed,
                        self.log.ridges_squared,
                        self.log.mends
                    )
                );
            }
        }
        rift::rifts(self);
        let tick = self.tick;
        self.carried
            .fossilize(self.sphere, tick, (FOSSIL_MY * 10) as u32);
        self.look();
    }

    /// The mantle's heat above today's, K: it cools from
    /// [`START_EXCESS_K`] by [`COOLING_K_GY`].
    pub(crate) fn excess_k(&self) -> i64 {
        let gone_my = i64::from(self.tick) / 10;
        let left_my = (self.history_my - gone_my).max(0);
        // Counted back from the end of the history (today's mantle).
        (left_my * COOLING_K_GY / 1000).min(START_EXCESS_K)
    }

    /// The mantle's viscosity, ‰ of today's: an e-fold each
    /// [`VISCOUS_K`] of excess heat.
    pub(crate) fn viscosity(&self) -> i64 {
        efold(self.excess_k(), VISCOUS_K)
    }

    /// How much a slab's weight is left over its crust's buoyancy, ‰:
    /// a hotter mantle makes a thicker crust (7 km today, 20 at +200 K,
    /// Herzberg et al. 2010), and each km more of it takes [`CRUST_LIFTS`]
    /// ‰ off.
    pub(crate) fn buoyed(&self) -> i64 {
        let extra_km = 13 * self.excess_k() / 200;
        (1000 - extra_km * CRUST_LIFTS).max(0)
    }

    /// What the lithosphere holds, ‰ of today's: weaker over a hotter
    /// mantle (an e-fold each 2 × [`VISCOUS_K`]).
    pub(crate) fn strength(&self) -> i64 {
        efold(self.excess_k(), 2 * VISCOUS_K)
    }

    /// Where the plates are: each cell's plate, from the lines.
    pub(crate) fn relabel(&mut self) {
        self.index = Index::new(&self.net, self.sphere, &self.rings);
        let (plate, odd) = label(&self.net, self.sphere, &self.index);
        self.plate = plate;
        self.odd = odd;
    }

    /// Read the plates at this step: the cells' plates, what they show.
    pub(crate) fn look(&mut self) {
        self.relabel();
        self.see();
    }

    /// What the plates show, the lines as they were last labelled.
    pub(crate) fn see(&mut self) {
        self.carried.place(self.sphere, &self.rings);
        let t = self.tick;
        let now = i64::from(self.tick) / 10;
        let mut empty = 0;
        self.empty = vec![false; CELLS];
        self.shown = (0..CELLS)
            .map(|c| {
                let p = self.plate[c];
                if p == NONE {
                    Shown::Nothing
                } else {
                    self.carried.at(self.sphere, p, self.sphere.centre[c], t)
                }
            })
            .collect();
        // A hole in what the plate carries (a sliver between two
        // ribbons): the nearest neighbour of the same plate shows.
        for c in 0..CELLS {
            if !matches!(self.shown[c], Shown::Nothing) {
                continue;
            }
            empty += 1;
            self.empty[c] = true;
            let p = self.plate[c];
            if let Some(&(n, _)) = self.sphere.links[c].iter().find(|&&(n, _)| {
                self.plate[n as usize] == p && !matches!(self.shown[n as usize], Shown::Nothing)
            }) {
                self.shown[c] = self.shown[n as usize];
            }
        }
        self.log.empty_cells += empty;
        self.class = vec![OCEAN; CELLS];
        self.age = vec![0; CELLS];
        for c in 0..CELLS {
            match self.shown[c] {
                Shown::Col(i) => {
                    let col = &self.carried.cols[i];
                    self.class[c] = col.rock.class;
                    self.age[c] = if col.rock.class == OCEAN {
                        now - col.formed
                    } else {
                        0
                    };
                }
                Shown::Tri(_, age) => self.age[c] = age,
                Shown::Nothing => self.age[c] = 0,
            }
        }
        for p in &mut self.plates {
            p.km2 = 0;
            p.cont_km2 = 0;
        }
        for c in 0..CELLS {
            let p = self.plate[c];
            if p == NONE {
                continue;
            }
            let a = i64::from(self.sphere.area_km2[c]);
            self.plates[p as usize].km2 += a;
            if self.class[c] != OCEAN {
                self.plates[p as usize].cont_km2 += a;
            }
        }
    }

    /// One step: the forces, the events they cause, the motion.
    pub(crate) fn advance(&mut self) {
        let t = std::time::Instant::now();
        forces::solve(self);
        let a = t.elapsed().as_millis();
        events::before_motion(self);
        let b = t.elapsed().as_millis();
        motion::advance(self);
        let c = t.elapsed().as_millis();
        events::after_motion(self);
        if std::env::var_os("RIGID_TIME").is_some() {
            eprintln!(
                "   solve {a} before {} motion {} after {}",
                b - a,
                c - b,
                t.elapsed().as_millis() - c
            );
        }
    }

    /// The floor's age and crust class seen at a point on plate `p`.
    pub(crate) fn crust_at(&self, p: u8, x: V3) -> (u8, i64) {
        let now = i64::from(self.tick) / 10;
        match self.carried.at(self.sphere, p, x, self.tick) {
            Shown::Col(i) => {
                let col = &self.carried.cols[i];
                (
                    col.rock.class,
                    if col.rock.class == OCEAN {
                        now - col.formed
                    } else {
                        0
                    },
                )
            }
            Shown::Tri(_, age) => (OCEAN, age),
            Shown::Nothing => {
                let c = self.sphere.cell_of(x);
                (self.class[c], self.age[c])
            }
        }
    }

    /// One line of what the step did, for the work on the model.
    fn debug(&self) {
        let mut km = [0_i64; 4];
        let mut count = [0_usize; 4];
        for l in &self.net.lines {
            let k = l.kind as usize;
            km[k] += l.km();
            count[k] += 1;
        }
        let speeds: Vec<i64> = (0..MAXP)
            .filter(|&p| self.plates[p].alive)
            .map(|p| norm(self.plates[p].omega) / 1000)
            .collect();
        let areas: Vec<i64> = (0..MAXP)
            .filter(|&p| self.plates[p].alive)
            .map(|p| self.plates[p].km2 / 1_000_000)
            .collect();
        if std::env::var_os("X_EMPTY").is_some() {
            for c in (0..CELLS).filter(|&c| self.empty[c]).step_by(25) {
                let x = self.sphere.centre[c];
                let near = self
                    .net
                    .lines
                    .iter()
                    .map(|l| {
                        let d = l.v.iter().map(|v| arc_km(v.p, x)).min().unwrap_or(0);
                        (d, l.kind)
                    })
                    .min_by_key(|a| a.0);
                eprintln!(
                    "  empty {},{} plate {} near {:?}",
                    latitude(x),
                    longitude(x),
                    self.plate[c],
                    near
                );
            }
        }
        // Where the trenches open a basin behind them (the plate that
        // rides goes slower toward the slab than the hinge rolls back).
        let (mut open_km, mut all_km, mut open_sum) = (0_i64, 0_i64, 0_i64);
        for l in &self.net.lines {
            if l.kind != LineKind::Trench {
                continue;
            }
            for i in 0..l.v.len() - 1 {
                let x = l.v[i].p;
                let n = l.normal_at(i);
                let n = if l.sinks_left { n } else { scale(n, -ONE) };
                let vn = dot(velocity(self.plates[l.riding() as usize].omega, x), n);
                let back = motion::hinge_back(self, l, i, x, n);
                let km = arc_km(x, l.v[i + 1].p);
                all_km += km;
                if vn < back {
                    open_km += km;
                    open_sum += (back - vn) * km;
                }
            }
        }
        eprintln!(
            "  backarc: {} ‰ of trenches open, at {} mm/yr on average",
            open_km * 1000 / all_km.max(1),
            open_sum / open_km.max(1) / 1000
        );
        // Lines that cross each other (a broken network).
        let mut crossings = 0;
        let mut first: Option<(usize, usize, V3)> = None;
        for (k, l) in self.net.lines.iter().enumerate() {
            for i in 0..l.v.len() - 1 {
                let (a, b) = (l.v[i].p, l.v[i + 1].p);
                let c = self.sphere.cell_of(a);
                for &(k2, i2) in &self.index.at[c] {
                    let (k2, i2) = (k2 as usize, i2 as usize);
                    if (k2, i2) <= (k, i) {
                        continue;
                    }
                    let l2 = &self.net.lines[k2];
                    let (p, q) = (l2.v[i2].p, l2.v[i2 + 1].p);
                    if p == a || p == b || q == a || q == b {
                        continue;
                    }
                    if crosses(a, b, p, q) {
                        crossings += 1;
                        if first.is_none() {
                            first = Some((k, k2, a));
                        }
                    }
                }
            }
        }
        if let Some((k, k2, a)) = first {
            let (l, l2) = (&self.net.lines[k], &self.net.lines[k2]);
            eprintln!(
                "  crossing at {},{} (tenths of a degree): {:?} {}|{} and {:?} {}|{}",
                latitude(a),
                longitude(a),
                l.kind,
                l.left,
                l.right,
                l2.kind,
                l2.left,
                l2.right
            );
        }
        eprintln!(
            "t{} empty {} cross {crossings} lines R{}:{}km T{}:{}km F{}:{}km C{}:{}km odd {} tris {} cols {} speeds {:?} Mkm2 {:?}",
            self.t,
            self.empty.iter().filter(|&&e| e).count(),
            count[0],
            km[0],
            count[1],
            km[1],
            count[2],
            km[2],
            count[3],
            km[3],
            self.odd,
            self.carried.tris.len(),
            self.carried.cols.len(),
            speeds,
            areas
        );
    }

    /// A free plate name: never used, or dead for long.
    pub(crate) fn free_plate(&self) -> Option<u8> {
        (0..MAXP)
            .find(|&p| {
                !self.plates[p].alive && self.plates[p].born == 0 && self.plates[p].died == 0
            })
            .or_else(|| {
                (0..MAXP).find(|&p| {
                    !self.plates[p].alive
                        && self.plates[p].died > 0
                        && self.t > self.plates[p].died + 4
                })
            })
            .map(|p| p as u8)
    }
}
