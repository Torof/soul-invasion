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

mod backarc;
mod content;
mod events;
mod forces;
mod geo;
mod motion;
mod net;
mod par;
mod probe;
mod record;
mod rift;
mod sample;
mod square;
mod start;
mod topo;

pub use self::record::{LINE_COLLISION, LINE_FRONT, LINE_RIDGE, LINE_TRENCH, LineShape};

/// The laws the tissue probe (`crate::tissue`, 1 December 2026) applies
/// per cell and per link, unchanged.
pub(crate) mod laws {
    pub(crate) use super::events::breaks_ticks;
    pub(crate) use super::forces::{
        BEND_AT_UM, BEND_SHARE, CONTINENT_BRITTLE_M, CONTINENT_KG, DIFFUSION_M, FAULT_FRICTION,
        FLAT_MY, OCEAN_KG, TOROIDAL_KM, brittle_m, drag_of, into_slab_km, melt_m, plate_m,
        range_kg_m, ridge_kg_m, shear_kg_m, slab_full, slab_kg_m, slab_net,
    };
    pub(crate) use super::motion::SLAB_DRAIN_UM;
    pub(crate) use super::{
        CONDUCTIVITY_MW, CRUST_HEAT_MW, CRUST_M, HISTORY_MY, MANTLE_K, MECHANICAL_C, ROOT_M,
        START_EXCESS_K, erf_micro, erfinv_micro, exp_milli, heat_gain_mk, mantle_kw, viscosity_of,
    };
}

pub(crate) const P_RIGID_OCEAN: u64 = 0x0c50_0201;

/// The plates move in ticks of this many million years, several to a
/// recorded step (decided by us: a fast plate then moves about a cell a
/// tick, so a junction or a line that meets another moves little at a
/// time).
pub(crate) const TICK_MY: i64 = 1;
/// The clock's grain: ticks a million years (a thousand years each).
pub(crate) const TICKS_MY: i64 = 1_000;

/// The plates' history lasts this long, My (decided by us: plates since
/// some 3.6 billion years ago, the oldest ocean floor's traces), the last
/// `steps × step_my` of it recorded.
pub(crate) const HISTORY_MY: i64 = 3_600;
/// The mantle at the start is this much hotter than today's, K
/// (Herzberg et al. 2010: +200 to 250 K in the Archean). From there it
/// cools or warms by its own heat budget ([`Rigid::cool`]).
pub(crate) const START_EXCESS_K: i64 = 200;
/// Today's mantle, K above the surface: a potential temperature of
/// 1,350 °C (`McKenzie` and Bickle 1988), and in kelvin.
pub(crate) const MANTLE_K: i64 = 1_350;
pub(crate) const MANTLE_ABS_K: i64 = 1_623;
/// The mantle's creep, Arrhenius: E / R, K (E = 300 kJ/mol, diffusion
/// creep of dry olivine, Karato and Wu 1993).
pub(crate) const ACTIVATION_K: i64 = 36_084;
/// The lithosphere is strong down to this isotherm, °C (`McKenzie`, Jackson
/// and Priestley 2005).
pub(crate) const MECHANICAL_C: i64 = 600;
/// The ocean's crust, m, over today's mantle, and m more for each K of
/// excess (melting under a ridge: 7 km today, some 20 km at +200 K,
/// `McKenzie` and Bickle 1988, Herzberg et al. 2010).
pub(crate) const CRUST_M: i64 = 7_000;
pub(crate) const CRUST_M_PER_K: i64 = 65;
/// The mantle's heat budget (Turcotte and Schubert 2014, ch. 4;
/// Jaupart et al. 2015): the whole silicate Earth's radioactive heat
/// today, kW, what the continents' crust holds of it, mW a m², the
/// core's heat into the mantle, kW, the mantle's heat capacity, kJ a K
/// (4.0 × 10²⁴ kg at 1,250 J/kg/K), the rock's conductivity, mW/m/K,
/// and the continents' root, m.
const BSE_KW: i64 = 20_000_000_000;
pub(crate) const CRUST_HEAT_MW: i64 = 33;
const CORE_KW: i64 = 10_000_000_000;
const MANTLE_KJ_K: i128 = 5_000_000_000_000_000_000_000_000;
pub(crate) const CONDUCTIVITY_MW: i64 = 3_300;
pub(crate) const ROOT_M: i64 = 200_000;
/// The heat sources (U-238, U-235, Th-232, K-40): share of today's heat,
/// ‰, and decay constant, a thousandth of a Gy⁻¹.
const ISOTOPES: [(i64, i64); 4] = [(377, 155), (17, 985), (414, 49), (192, 554)];
/// A tick lasts as long as the fastest plate takes to go this far, km,
/// between a tenth of a million years and a million.
pub(crate) const TICK_KM: i64 = 100;

/// The mantle's viscosity when it is `excess_k` hotter than today's, ‰
/// of today's (Arrhenius: e^(E/R (1/T − 1/T₀))).
pub(crate) fn viscosity_of(excess_k: i64) -> i64 {
    exp_milli(-ACTIVATION_K * excess_k * 1000 / (MANTLE_ABS_K * (MANTLE_ABS_K + excess_k)).max(1))
}

/// The mantle's heat budget, kW, when it is `excess_k` hotter than
/// today's and `before_my` before today: what decays in it, what the
/// core gives, what leaves through the ocean's floor (a half-space
/// cooling at its age, q = kΔT / √(πκt)) and through the continents'
/// roots. `cells`: each cell's area, km², and its floor's age, My (none
/// for a continent).
pub(crate) fn mantle_kw(
    excess_k: i64,
    before_my: i64,
    cells: impl Iterator<Item = (i64, Option<i64>)>,
) -> [i64; 4] {
    let dt = MANTLE_K + excess_k;
    let decay: i64 = ISOTOPES
        .iter()
        .map(|&(share, lambda)| share * exp_milli(lambda * before_my / 1000) / 1000)
        .sum();
    let (mut ocean_kw, mut land_kw, mut land_km2) = (0_i64, 0_i64, 0_i64);
    let one_my = |a: i64| (a.max(0) * 1_000_000).isqrt();
    for (area, floor) in cells {
        if let Some(a) = floor {
            // A cell of age a holds floor of a to a + 1 My: the mean of
            // 1/√t over it, 2 (√(a+1) − √a), with √(πκ · 1 My) = 9,957 m.
            let ds = one_my(a + 1) - one_my(a);
            ocean_kw += area * (2 * CONDUCTIVITY_MW * dt / 1000 * ds / 9_957);
        } else {
            land_kw += area * CONDUCTIVITY_MW * dt / ROOT_M;
            land_km2 += area;
        }
    }
    let heat_kw = (BSE_KW - CRUST_HEAT_MW * land_km2) / 1000 * decay;
    [heat_kw, CORE_KW, ocean_kw, land_kw]
}

/// What a net heat flow into the mantle, kW, does to its temperature
/// over `dt_kyr` thousand years, mK (kW × s / (kJ a K) → K, × 1000).
pub(crate) fn heat_gain_mk(net_kw: i128, dt_kyr: i64) -> i64 {
    (net_kw * i128::from(dt_kyr) * 31_560_000_000_000_000 / i128::from(TICKS_MY) / MANTLE_KJ_K)
        as i64
}

/// `1000 × e^(x / 1000)`, |x| up to 30,000: halved until small, a
/// Taylor series, squared back.
pub(crate) fn exp_milli(x: i64) -> i64 {
    let one: i128 = 1_000_000_000;
    let mut y = i128::from(x.clamp(-30_000, 30_000)) * 1_000_000;
    let mut halvings = 0;
    while y.abs() > one / 16 {
        y /= 2;
        halvings += 1;
    }
    let (mut term, mut sum) = (one, one);
    for k in 1..7 {
        term = term * y / one / k;
        sum += term;
    }
    for _ in 0..halvings {
        sum = sum * sum / one;
    }
    (sum / 1_000_000) as i64
}

/// `10⁶ × erf(x / 10⁶)`, its series (x up to 3).
pub(crate) fn erf_micro(x: i64) -> i64 {
    let one: i128 = 1_000_000_000_000;
    let x = i128::from(x.clamp(0, 3_000_000)) * 1_000_000;
    let x2 = x * x / one;
    let (mut power, mut sum) = (x, 0_i128);
    let mut n: i128 = 0;
    while power.abs() > 0 && n < 80 {
        sum += power / (2 * n + 1);
        n += 1;
        power = -power * x2 / one / n;
    }
    // 2 / √π = 1.128379167.
    (sum * 1_128_379_167 / 1_000_000_000 / 1_000_000) as i64
}

/// `10⁶ × erf⁻¹(y / 10⁶)`, by halving.
pub(crate) fn erfinv_micro(y: i64) -> i64 {
    let (mut lo, mut hi) = (0_i64, 3_000_000_i64);
    while hi - lo > 1 {
        let m = i64::midpoint(lo, hi);
        if erf_micro(m) < y {
            lo = m;
        } else {
            hi = m;
        }
    }
    lo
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
    /// The clock since the start and the length of this tick, thousandths of
    /// a million years.
    pub(crate) tick: u32,
    pub(crate) tick_my: i64,
    /// How long before today the history starts, My (the planet's clock).
    pub(crate) history_my: i64,
    /// How long after the start the recorded window ends, My.
    pub(crate) end_my: i64,
    /// The mantle's heat above today's, mK, and its last budget, kW
    /// (radioactive, from the core, out through the ocean's floor, out
    /// through the continents).
    pub(crate) excess_mk: i64,
    pub(crate) heat_flow: [i64; 4],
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
    /// Collision lines whose slab broke off (held up by the crust it
    /// swallowed, then necked).
    pub slabs_broken: u32,
    /// Sutures that gave way to a new trench.
    pub sutures_subducted: u32,
    /// Sutures that opened into a ridge.
    pub sutures_rifted: u32,
    /// Columns of crust scraped onto the plate across.
    pub accreted_cols: u32,
    /// Columns of crust piled on the crust across.
    pub piled_cols: u32,
    /// Neighbour pairs the lines labelled inconsistently, summed.
    pub odd_cells: u32,
    /// Cells whose plate carried nothing at their centre, summed.
    pub empty_cells: u32,
    /// Gaps filled with new floor (a part each plate took).
    pub gaps_filled: u32,
    /// Ridges born across a gap, where its two plates part.
    pub ridges_born_in_gaps: u32,
    /// Plates parted behind their arc, pulled apart: back-arc ridges
    /// opened.
    pub backarcs_opened: u32,
    /// Plates parted behind their arc, pushed together: back-arc fronts
    /// that shorten.
    pub backarcs_shortened: u32,
    /// Fore-arc microplates welded back to the plate behind.
    pub backarc_welds: u32,
    /// Back-arc lines turned from ridge to front or back.
    pub backarc_flips: u32,
}

/// The rigid model's start as the tissue takes it (the hybrid plan's
/// working start): each cell's plate (`u8::MAX` for none), its floor's
/// age, My, and the trenches' plates, sinking then riding.
#[derive(Debug, Clone)]
pub struct StartPlates {
    /// Each cell's plate.
    pub plate: Vec<u8>,
    /// Each cell's floor's age, My.
    pub age_my: Vec<i64>,
    /// The trenches' plates: (sinking, riding).
    pub trenches: Vec<(u8, u8)>,
}

/// The rigid model's start of the planet born from `seed`, for the
/// tissue.
#[must_use]
pub fn start_plates(seed: u64, s: &Settings, sphere: &Sphere) -> StartPlates {
    let (_, mosaic) = Mosaic::draw(seed, sphere);
    let mut w = start::begin(seed, s, sphere, &mosaic);
    w.look();
    let trenches = w
        .net
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Trench)
        .map(|l| (l.sinking(), l.riding()))
        .collect();
    StartPlates {
        plate: w.plate.clone(),
        age_my: w.age.clone(),
        trenches,
    }
}

/// The history of the planet born from `seed`, by the rigid model.
pub fn run(seed: u64, s: &Settings, sphere: &Sphere, mosaic: &Mosaic) -> History {
    let mut w = start::begin(seed, s, sphere, mosaic);
    w.look();
    let window = s.steps as i64 * s.step_my;
    // The planet's clock does not depend on how much of it is recorded: its
    // history starts `history_my` before today (the radioactive heat
    // follows that date), and a planet at a given age is the same whether
    // the run stops there or later. Measured (2 December 2026): the start
    // was put at the window's length before today, so a 60 My run and a
    // 200 My run made different planets from their first tick. A probe
    // (`RIGID_HISTORY_MY`) sets the start's date and records from the
    // start on.
    let probe_start = std::env::var("RIGID_HISTORY_MY")
        .ok()
        .and_then(|v| v.parse::<i64>().ok());
    let total = probe_start.unwrap_or(HISTORY_MY);
    w.history_my = total;
    let before_window = if probe_start.is_some() {
        0
    } else {
        (total - window).max(0)
    };
    w.end_my = before_window + window;
    // A probe's override of the start's mantle (measuring speeds at a
    // given heat).
    if let Some(k) = std::env::var("RIGID_EXCESS_K")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
    {
        w.excess_mk = k * 1000;
    }
    // Before the recorded window: the plates go on, nothing is kept.
    while i64::from(w.tick) < before_window * TICKS_MY {
        w.five_my();
        if std::env::var_os("RIGID_DEBUG").is_some() && w.tick.is_multiple_of(5 * TICKS_MY as u32) {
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
        let mut left = 5 * TICKS_MY;
        while left > 0 {
            let mut ck = std::time::Instant::now();
            // A tick: the fastest ground moves about a cell.
            let fastest = self.fastest_um().max(1);
            let d = (TICK_KM * 1000 * TICKS_MY / fastest)
                .clamp(1, TICKS_MY)
                .min(left);
            self.tick_my = d;
            self.tick += d as u32;
            probe::fastest(self);
            probe::with(|t| t.tick_ka.push(d));
            left -= d;
            let before: Option<Vec<u8>> =
                std::env::var_os("RIGID_PIECES").map(|_| self.plate.clone());
            let birth: Option<(Vec<u8>, Vec<bool>)> = std::env::var_os("RIGID_HOLEBIRTH")
                .map(|_| (self.plate.clone(), self.empty.clone()));
            let mends0 = self.log.mends;
            let labels = probe::on().then(|| self.plate.clone());
            let t0 = std::time::Instant::now();
            probe::clock(13, &mut ck);
            self.advance();
            ck = std::time::Instant::now();
            if let Some(b) = &labels {
                probe::splits(self, b);
            }
            probe::dump(self);
            if let Some(b) = before {
                self.probe_pieces(&b);
            }
            let t1 = std::time::Instant::now();
            probe::clock(13, &mut ck);
            self.see();
            ck = std::time::Instant::now();
            if let Some((plate, empty)) = birth {
                let new: Vec<usize> = (0..CELLS).filter(|&c| self.empty[c] && !empty[c]).collect();
                let moved = new.iter().filter(|&&c| self.plate[c] != plate[c]).count();
                if !new.is_empty() {
                    let mut pairs: Vec<(u8, u8, bool)> = new
                        .iter()
                        .map(|&c| {
                            let was = plate[c];
                            let alive = was != NONE && self.plates[was as usize].alive;
                            (was, self.plate[c], alive)
                        })
                        .collect();
                    pairs.sort_unstable();
                    let mut runs: Vec<((u8, u8, bool), usize)> = Vec::new();
                    for q in pairs {
                        match runs.last_mut() {
                            Some((r, n)) if *r == q => *n += 1,
                            _ => runs.push((q, 1)),
                        }
                    }
                    eprintln!(
                        "born {} relabelled {moved} (was, now, was-alive) {runs:?} mends this tick {}",
                        new.len(),
                        self.log.mends - mends0
                    );
                    self.probe_holes(&new, "born");
                }
            }
            self.cool();
            probe::clock(10, &mut ck);
            super::RIGID_LINES.store(self.net.lines.len(), std::sync::atomic::Ordering::Relaxed);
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
                let wide = (60 * ONE / RADIUS_KM).pow(2);
                eprintln!(
                    "   tris {} wide {} widest km {}",
                    self.carried.tris.len(),
                    self.carried.cap.iter().filter(|c| c.1 > wide).count(),
                    self.carried
                        .cap
                        .iter()
                        .map(|c| c.1.isqrt() * RADIUS_KM / ONE)
                        .max()
                        .unwrap_or(0)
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
        if std::env::var_os("RIGID_LINES_WHY").is_some() {
            let star = self.net.star();
            let mut deg = [0_usize; 6];
            let mut why = [0_usize; 4];
            let mut kp = [[0_usize; 4]; 4];
            let mut kp_short = 0;
            for at in &star {
                deg[at.len().min(5)] += 1;
                if at.len() == 2 {
                    let (a, b) = (&self.net.lines[at[0].0], &self.net.lines[at[1].0]);
                    let same_pair = (a.left, a.right) == (b.left, b.right)
                        || (a.left, a.right) == (b.right, b.left);
                    why[if at[0].0 == at[1].0 {
                        0
                    } else if a.kind != b.kind {
                        let (x, y) = (a.kind as usize, b.kind as usize);
                        kp[x.min(y)][x.max(y)] += 1;
                        if a.km() < 300 || b.km() < 300 {
                            kp_short += 1;
                        }
                        1
                    } else if !same_pair {
                        2
                    } else {
                        3
                    }] += 1;
                }
            }
            let mut pairs: Vec<(u8, u8)> = self
                .net
                .lines
                .iter()
                .map(|l| (l.left.min(l.right), l.left.max(l.right)))
                .collect();
            pairs.sort_unstable();
            pairs.dedup();
            let small: usize = self
                .net
                .lines
                .iter()
                .filter(|l| {
                    let ends = [l.a as usize, l.b as usize];
                    l.km() < 100 && ends.iter().any(|&e| star[e].len() == 1)
                })
                .count();
            // The plates' pieces on the grid: connected cells of a plate.
            let mut seen = vec![false; CELLS];
            let (mut pieces, mut small_pieces, mut small_cells) = (0, 0, 0);
            let mut empty_in_small = 0;
            let mut biggest = vec![0_usize; MAXP];
            let mut sizes: Vec<(u8, usize)> = Vec::new();
            for c0 in 0..CELLS {
                if seen[c0] || self.plate[c0] == NONE {
                    continue;
                }
                let p = self.plate[c0];
                let mut todo = vec![c0];
                seen[c0] = true;
                let mut size = 0;
                let mut members = Vec::new();
                while let Some(c) = todo.pop() {
                    size += 1;
                    members.push(c);
                    for &(n, _) in &self.sphere.links[c] {
                        let n = n as usize;
                        if !seen[n] && self.plate[n] == p {
                            seen[n] = true;
                            todo.push(n);
                        }
                    }
                }
                pieces += 1;
                if size < 50 {
                    small_pieces += 1;
                    small_cells += size;
                    empty_in_small += members.iter().filter(|&&c| self.empty[c]).count();
                } else {
                    biggest[p as usize] = biggest[p as usize].max(size);
                    sizes.push((p, size));
                }
            }
            eprintln!(
                "pieces {pieces} under-50-cells {small_pieces} ({small_cells} cells, {empty_in_small} empty of {}) second-big-pieces {:?} plates {}",
                self.empty.iter().filter(|&&e| e).count(),
                sizes
                    .iter()
                    .filter(|(p, z)| *z < biggest[*p as usize])
                    .map(|x| x.1)
                    .collect::<Vec<_>>(),
                self.plates.iter().filter(|p| p.alive).count()
            );
            eprintln!(
                "why my {} lines {} pairs {} deg(0..5+) {deg:?} deg2(loop,kind,pair,other) {why:?} short-dangling {small} kindpairs {kp:?} one<300km {kp_short}",
                i64::from(self.tick) / TICKS_MY,
                self.net.lines.len(),
                pairs.len()
            );
        }
        if std::env::var_os("RIGID_HOLES").is_some() {
            let all: Vec<usize> = (0..CELLS).filter(|&c| self.empty[c]).collect();
            self.probe_holes(&all, "holes");
        }
        if std::env::var_os("RIGID_HEAT").is_some() {
            // The ground's own speed, mm a year: the mean over the
            // planet's area, the fastest anywhere.
            let (mut sum, mut area) = (0_i64, 0_i64);
            for c in (0..CELLS).filter(|&c| self.plate[c] != NONE) {
                let o = self.plates[self.plate[c] as usize].omega;
                let a = i64::from(self.sphere.area_km2[c]);
                sum += norm(velocity(o, self.sphere.centre[c])) / 1000 * a;
                area += a;
            }
            let top = self.fastest_um() / 1000;
            let h = self.heat_flow.map(|kw| kw / 1_000_000_000);
            eprintln!(
                "heat my {} excess {} visc {} strength {} crust {} speed mean {} top {} lines {} empty {} tw {h:?}",
                i64::from(self.tick) / TICKS_MY,
                self.excess_mk / 1000,
                self.viscosity(),
                self.strength(),
                self.crust_m(),
                sum / area.max(1),
                top,
                self.net.lines.len(),
                self.empty.iter().filter(|&&e| e).count(),
            );
        }
        let m = probe::mark(&self.net);
        let q0 = probe::rough(&self.net);
        let v0 = probe::land_km3(self);
        let mut ck = std::time::Instant::now();
        rift::rifts(self);
        probe::clock(11, &mut ck);
        backarc::backarcs(self);
        ck = std::time::Instant::now();
        let v1 = probe::land_km3(self);
        let q1 = probe::rough(&self.net);
        probe::with(|t| {
            t.rough_phase[5] += q1.0 - q0.0;
            t.sharp_phase[5] += i64::from(q1.1) - i64::from(q0.1);
        });
        probe::phase(3, m, &self.net);
        probe::report(self);
        probe::clock(19, &mut ck);
        let tick = self.tick;
        self.carried
            .fossilize(self.sphere, tick, (FOSSIL_MY * TICKS_MY) as u32);
        probe::clock(12, &mut ck);
        let v2 = probe::land_km3(self);
        probe::with(|t| {
            t.land_phase[3] += v1 - v0;
            t.land_phase[4] += v2 - v1;
        });
        self.relabel();
        probe::clock(13, &mut ck);
        self.see();
        probe::clock_report(i64::from(self.tick) / TICKS_MY);
    }

    /// A probe: where the empty cells lie, by the nearest line point's
    /// kind (a node counts as a junction), its distance, and for a
    /// trench the side (the rider's or the sinking plate's).
    fn probe_holes(&self, cells: &[usize], tag: &str) {
        let star = self.net.star();
        let mut pts: Vec<(V3, usize, V3, bool)> = Vec::new();
        for (k, l) in self.net.lines.iter().enumerate() {
            for (i, v) in l.v.iter().enumerate() {
                let end = (i == 0 && star[l.a as usize].len() >= 3)
                    || (i + 1 == l.v.len() && star[l.b as usize].len() >= 3);
                let n = l.normal_at(i);
                let to_rider = if l.sinks_left { scale(n, -ONE) } else { n };
                pts.push((
                    v.p,
                    if end { 4 } else { l.kind as usize },
                    to_rider,
                    k == usize::MAX,
                ));
            }
        }
        // [kind 0..3, junction 4][distance <100, <300, more][side: rider, sinking]
        let mut h = [[[0_usize; 2]; 3]; 5];
        for &c in cells {
            let x = self.sphere.centre[c];
            let Some(&(p, kind, rider, _)) = pts.iter().min_by_key(|q| km_between(q.0, x)) else {
                continue;
            };
            let d = km_between(p, x);
            let side = usize::from(dot(sub(x, p), rider) < 0);
            h[kind][usize::from(d >= 100) + usize::from(d >= 300)][side] += 1;
        }
        eprintln!(
            "{tag} my {} by nearest (ridge,trench,front,collision,junction)[<100,<300,more km][rider side, sinking side] {h:?}",
            i64::from(self.tick) / TICKS_MY
        );
    }

    /// A probe: the plates' pieces on the grid that are not their
    /// plate's largest, each with what its cells were labelled a tick
    /// before and the plates around it.
    fn probe_pieces(&self, before: &[u8]) {
        let mut seen = vec![false; CELLS];
        let mut pieces: Vec<(u8, Vec<usize>)> = Vec::new();
        for c0 in 0..CELLS {
            if seen[c0] || self.plate[c0] == NONE {
                continue;
            }
            let p = self.plate[c0];
            let mut todo = vec![c0];
            seen[c0] = true;
            let mut members = Vec::new();
            while let Some(c) = todo.pop() {
                members.push(c);
                for &(n, _) in &self.sphere.links[c] {
                    let n = n as usize;
                    if !seen[n] && self.plate[n] == p {
                        seen[n] = true;
                        todo.push(n);
                    }
                }
            }
            pieces.push((p, members));
        }
        let mut biggest = [0_usize; MAXP];
        for (p, m) in &pieces {
            biggest[*p as usize] = biggest[*p as usize].max(m.len());
        }
        for (p, m) in &pieces {
            if m.len() == biggest[*p as usize] {
                continue;
            }
            let was_me = m.iter().filter(|&&c| before[c] == *p).count();
            let mut around: Vec<u8> = m
                .iter()
                .flat_map(|&c| {
                    self.sphere.links[c]
                        .iter()
                        .map(|&(n, _)| self.plate[n as usize])
                })
                .filter(|q| q != p)
                .collect();
            around.sort_unstable();
            around.dedup();
            let empty = m.iter().filter(|&&c| self.empty[c]).count();
            let kinds: Vec<(u8, usize)> = self
                .net
                .lines
                .iter()
                .filter(|l| {
                    (l.left == *p && around.contains(&l.right))
                        || (l.right == *p && around.contains(&l.left))
                })
                .map(|l| (l.kind as u8, l.km() as usize))
                .collect();
            eprintln!(
                "piece my {} plate {p} cells {} was-mine {was_me} empty {empty} around {around:?} kinds {kinds:?} lines {}",
                i64::from(self.tick) / TICKS_MY,
                m.len(),
                self.net.lines.len()
            );
        }
    }

    /// The fastest ground, µm a year: a plate's point moves as fast as it
    /// lies far from the plate's pole (|ω × x|), so a small plate that
    /// turns quickly about its own middle moves slowly. Read on every cell
    /// and on every line's points, the plates' edges (a plate thinner than
    /// a cell has only those).
    pub(crate) fn fastest_um(&self) -> i64 {
        let speed = |p: u8, x: V3| {
            if p == NONE || !self.plates[p as usize].alive {
                0
            } else {
                norm(velocity(self.plates[p as usize].omega, x))
            }
        };
        let cells = (0..CELLS)
            .map(|c| speed(self.plate[c], self.sphere.centre[c]))
            .max()
            .unwrap_or(0);
        // A trench's points go with its riding plate, the other lines'
        // with one of their plates or halfway between.
        let lines = self
            .net
            .lines
            .iter()
            .flat_map(|l| {
                l.v.iter()
                    .map(move |v| speed(l.left, v.p).max(speed(l.right, v.p)))
            })
            .max()
            .unwrap_or(0);
        cells.max(lines)
    }

    /// How long before the recorded window's end this tick is, My (what
    /// the record's dates count from); before the window, too (it read the
    /// window's first step there).
    pub(crate) fn record_ago(&self) -> u16 {
        (self.end_my - i64::from(self.tick) / TICKS_MY).clamp(0, i64::from(u16::MAX)) as u16
    }

    /// The mantle's heat above today's, K.
    pub(crate) fn excess_k(&self) -> i64 {
        self.excess_mk / 1000
    }

    /// The mantle's viscosity, ‰ of today's (Arrhenius:
    /// e^(E/R (1/T − 1/T₀))).
    pub(crate) fn viscosity(&self) -> i64 {
        viscosity_of(self.excess_k())
    }

    /// What the lithosphere holds, ‰ of today's: as deep as its
    /// [`MECHANICAL_C`] isotherm lies in floor of the same age (the
    /// half-space: z = 2 √(κt) erf⁻¹(T / ΔT)).
    pub(crate) fn strength(&self) -> i64 {
        let deep = |dt: i64| erfinv_micro(MECHANICAL_C * 1_000_000 / dt.max(MECHANICAL_C + 1));
        deep(MANTLE_K + self.excess_k()) * 1000 / deep(MANTLE_K).max(1)
    }

    /// One tick of the mantle's heat budget: what decays in it and what
    /// the core gives, less what leaves through the ocean's floor (a
    /// half-space cooling at its age, q = kΔT / √(πκt)) and through the
    /// continents' roots.
    pub(crate) fn cool(&mut self) {
        let before_my = (self.history_my - i64::from(self.tick) / TICKS_MY).max(0);
        let cells = (0..CELLS)
            .filter(|&c| self.plate[c] != NONE && !self.empty[c])
            .map(|c| {
                let area = i64::from(self.sphere.area_km2[c]);
                (area, (self.class[c] == OCEAN).then_some(self.age[c]))
            });
        let flow = mantle_kw(self.excess_k(), before_my, cells);
        let [heat_kw, core_kw, ocean_kw, land_kw] = flow;
        let net = i128::from(heat_kw + core_kw - ocean_kw - land_kw);
        self.excess_mk += heat_gain_mk(net, self.tick_my);
        self.heat_flow = flow;
    }

    /// The ocean's crust over the mantle as it is, m.
    pub(crate) fn crust_m(&self) -> i64 {
        (CRUST_M + CRUST_M_PER_K * self.excess_k()).max(0)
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
        let mut ck = std::time::Instant::now();
        self.carried.place(self.sphere, &self.rings);
        probe::clock(8, &mut ck);
        let t = self.tick;
        let now = i64::from(self.tick) / TICKS_MY;
        let mut empty = 0;
        self.empty = vec![false; CELLS];
        let (plate, carried, sphere) = (&self.plate, &self.carried, self.sphere);
        self.shown = par::map(CELLS, |c| {
            let p = plate[c];
            if p == NONE {
                Shown::Nothing
            } else {
                carried.at(sphere, p, sphere.centre[c], t)
            }
        });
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
        probe::clock(9, &mut ck);
    }

    /// One step: the forces, the events they cause, the motion.
    pub(crate) fn advance(&mut self) {
        let t = std::time::Instant::now();
        let mut ck = t;
        forces::solve(self);
        probe::clock(0, &mut ck);
        let a = t.elapsed().as_millis();
        probe::with(|t| t.reshaped.clear());
        let m = probe::mark(&self.net);
        let e0 = probe::sharp(&self.net);
        let q0 = probe::rough(&self.net);
        let v0 = probe::land_km3(self);
        events::before_motion(self);
        let v1 = probe::land_km3(self);
        let q1 = probe::rough(&self.net);
        if probe::on() {
            let x = self.net.crossings().len() as u32;
            probe::with(|t| t.cross_before += x);
            if x == 0 {
                probe::phase(0, m, &self.net);
            }
        }
        let m = probe::mark(&self.net);
        let e1 = probe::sharp(&self.net);
        let b = t.elapsed().as_millis();
        probe::clock(1, &mut ck);
        motion::advance(self);
        probe::phase(1, m, &self.net);
        let c = t.elapsed().as_millis();
        let m = probe::mark(&self.net);
        let e2 = probe::sharp(&self.net);
        let q2 = probe::rough(&self.net);
        let v2 = probe::land_km3(self);
        events::after_motion(self);
        let v3 = probe::land_km3(self);
        probe::with(|t| {
            t.land_phase[0] += v1 - v0;
            t.land_phase[1] += v2 - v1;
            t.land_phase[2] += v3 - v2;
        });
        let q3 = probe::rough(&self.net);
        probe::with(|t| {
            t.rough_phase[0] += q1.0 - q0.0;
            t.rough_phase[4] += q3.0 - q2.0;
            t.sharp_phase[0] += i64::from(q1.1) - i64::from(q0.1);
            t.sharp_phase[4] += i64::from(q3.1) - i64::from(q2.1);
        });
        probe::phase(2, m, &self.net);
        let e3 = probe::sharp(&self.net);
        probe::with(|t| t.bends_events += e1 - e0 + e3 - e2);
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
        let now = i64::from(self.tick) / TICKS_MY;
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
