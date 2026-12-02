//! The tissue on the planet (step 2 of the hybrid plan, 2 December 2026):
//! the square's law on any grid of linked cells ([`net::Net`]), the
//! planet's 60,000 cells first.
//!
//! What the sphere adds to the square:
//!
//! - **A link blind to rigid rotation.** On a sphere every rigid motion
//!   is a rotation `Ω × x`, and two neighbours of a rotating plate slide
//!   past each other by `|c| Ω · u` (the rotation's part about the local
//!   vertical times the link's length): up to 1.6 mm a year for a plate
//!   turning 1° a My, which a holding link (25 times its strength per
//!   0.7 mm a year) would never carry. A link measures the deformation:
//!   its velocity jump less the turn the two cells share. Each cell's
//!   turn about the vertical is read on its neighbours across the links
//!   that held at the step before (the least-squares turn of a rigid
//!   motion through them: exact for any rigid motion), so a fault, whose
//!   links yield, never lends its slip to the turn of the cells beside it.
//!   The measure stays linear in the velocities: the energy stays convex,
//!   its minimum unique. A cell with one such neighbour takes that
//!   neighbour's turn; a cell with none, no turn.
//! - **Plates turn about a pole**: between evaluations each plate moves
//!   as a block with three unknowns (`Ω`; on the flat sheet a
//!   translation and a turn), and the evaluation's multigrid has these
//!   rigid motions as its coarse levels, down to whole plates
//!   ([`levels`]).
//! - **Matter flows across each side**: the flux of a side is the side's
//!   chord against the two cells' rotations, exact for any rigid motion
//!   (a rotation carries nothing out of a cell), upwind with a limited
//!   slope, every side at once.
//!
//! Integers only (D24). A probe: not plugged into the planet's history
//! (the provisional recorder, [`record`], writes its layers).

use std::collections::HashMap;

use super::{
    CELL_KM, DAMAGE_FULL, DEFORMING_UM, Drive, FP, Laws, Ledger, Log, MOVING_UM, Memo, Mode,
    NEWTON_MAX, SETTLED_UM, Setup, SlabRow, Strength, VS, WEAK, ZONE_KM, dual_tangent, isqrt2,
    minmod, own_terms, ratio_fp, respond, strength_of,
};
use crate::history::rigid_laws::{
    BEND_AT_UM, BEND_SHARE, CRUST_M, FLAT_MY, MANTLE_K, MECHANICAL_C, SLAB_DRAIN_UM, TOROIDAL_KM,
    drag_of, erfinv_micro, heat_gain_mk, into_slab_km, mantle_kw, melt_m, plate_m, range_kg_m,
    ridge_kg_m, slab_full, slab_kg_m, viscosity_of,
};
use crate::history::{CONTINENT, CONTINENT_THICK, OCEAN, SLAB_FULL_KM, Settings};
use crate::math::RADIUS_KM;

pub mod blocks;
pub(crate) mod levels;
pub mod net;
pub mod par;
pub mod record;
pub mod subduction;

use levels::{B3, Ladder, RLevel};
use net::{GS, Net, Outer, Shape, W, wcross, wdot, wnorm};

/// Fixed point of the links' rows.
const FX: u32 = 32;
/// The evaluation's continuation starts with the yielding links' `vref`
/// this many tenfolds under the law's ([`Globe::continued`]). None: step
/// 2c tried three (1 mm a year first) and it did not converge where the
/// rim yields (the damaged cap 0 steps in 10, the hot cap 4 in 10 against
/// 3) at 6.4 to 6.8 times the cost; the last stage, started from the balance a
/// tenfold under, still took 18 to 40 Newton steps.
const CONTINUATION_DECADES: u32 = 0;
/// A cell is continental when its continental crust is at least half a
/// continent's thickness, m.
const CONTINENT_HALF_M: i64 = CONTINENT_THICK as i64 * 50;
/// A µm a year in m/s × 10²⁷, and gravity × the m in a km (the square's).
const UM_YEAR_MS_E27: i128 = 31_688_087_814_029;
const G_M_KM: i128 = 9_810;

/// A cell of the trench: where a slab hangs.
#[derive(Debug, Clone, Copy)]
pub struct Trench {
    /// The cell.
    pub cell: u32,
    /// Km of trench it holds.
    pub km: i64,
    /// Its distance to the slab's nearer and farther edges, km.
    pub edges_km: [i64; 2],
    /// The pull's direction at angle 0 (into the trench), and the
    /// direction it turns toward, unit vectors of the cell's frame, ppm.
    pub into: [i64; 2],
    /// See [`Trench::into`].
    pub turn: [i64; 2],
    /// Its own slab (step 4): the floor's age, My, the length gone
    /// down, km, and the section of light crust pushed in, m²; none for a
    /// slab laid by a scene (the settings' age, a whole slab, no crust).
    pub hang: Option<[i64; 3]>,
    /// The overriding cell of a slab of its own (step 4): its trench goes
    /// with it, so the slab's weight reaches the plates whole and its
    /// brakes act on them (step 5); none for a scene's slab (the square's
    /// coupled hinge).
    pub rider: Option<u32>,
}

/// The mantle under the tissue (step 5, 2 December 2026): how much
/// hotter than today's it is, mK, and how long before today the tissue's
/// time 0 lies, My. With `cools`, its heat budget runs at every step, as
/// the rigid model's (`Rigid::cool`). By default today's mantle, which
/// does not change.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mantle {
    /// Its heat over today's mantle, mK.
    pub excess_mk: i64,
    /// How long before today the tissue's time 0 lies, My.
    pub start_before_my: i64,
    /// Whether its heat budget runs.
    pub cools: bool,
}

/// What is laid on the grid: forces imposed on cells, the trench.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    /// Forces on each cell, forces' units, in its frame (empty: none).
    pub force: Vec<[i64; 2]>,
    /// The trench's cells.
    pub trench: Vec<Trench>,
    /// Whether the ridge's push acts (the gradient of the floor's age).
    pub push: bool,
}

/// The tissue on a grid.
#[derive(Debug, Clone)]
pub struct Globe {
    /// The grid.
    pub net: Net,
    /// The laws (its `cols`, `rows`, `continent` and `held_east` unused).
    pub setup: Setup,
    /// What is laid on it.
    pub scene: Scene,
    /// Whether cells and plates turn about the vertical (off: the
    /// square's links, which see a turn as a slip, and plates that only
    /// translate; the port's check against the square).
    pub turns: bool,
    /// The evaluation's balance by the stress–velocity (primal–dual)
    /// Newton method (step 2d, [`dual_tangent`]); off, step 2b's Newton
    /// with its blended tangent (kept for the comparison).
    pub primal_dual: bool,
    /// Each cell's sheet area, m², ocean crust and continental crust, m³,
    /// age × area, thousands of years × m², damage × area.
    pub area: Vec<i64>,
    /// See [`Globe::area`].
    pub ocean: Vec<i64>,
    /// See [`Globe::area`].
    pub cont: Vec<i64>,
    /// See [`Globe::area`].
    pub agem: Vec<i64>,
    /// See [`Globe::area`].
    pub dmg: Vec<i64>,
    noise: Vec<i64>,
    /// Each cell's velocity, µm a year × [`VS`], in its frame.
    pub(crate) v: Vec<[i64; 2]>,
    /// What each link does.
    pub mode: Vec<Mode>,
    /// Each link's deformation at the end of the step (opening, sliding),
    /// µm a year.
    pub jump: Vec<[i64; 2]>,
    /// Time, thousands of years.
    pub t_kyr: i64,
    /// The ledgers, as the square's.
    pub ledger: Ledger,
    /// Each trench cell's hinge velocity, µm a year, in its frame.
    pub hinge: Vec<[i64; 2]>,
    /// Trenches born from the tissue (step 4): off, only a scene's.
    pub subduction: bool,
    /// The slabs (step 4).
    pub slabs: Vec<subduction::Slab>,
    /// What the last step did at the trenches.
    pub trenches: subduction::Trenches,
    /// What waits at a trench to take a cell's place, as it goes down or
    /// away (area, ocean crust, continental crust, age, damage, as
    /// [`Globe::area`]).
    pub wait: Vec<[i64; 5]>,
    /// The links a slab sits on: the plates' interface, a fault as weak
    /// as a fully damaged one.
    pub on_slab: Vec<bool>,
    /// The tears running along the slabs from where one broke off.
    pub tears: Vec<subduction::Tear>,
    /// The mantle under the tissue: its heat and its budget.
    pub mantle: Mantle,
    held: Vec<bool>,
    /// The mantle's viscosity, ‰ of today's, and the excess, K, that it
    /// and the strengths (`erfinv`, `columns`) were last read at.
    visc: i64,
    heat_k: i64,
    columns: super::ductile::Columns,
    k: i64,
    full: i64,
    whole: i64,
    erfinv: i64,
    v0: i64,
}

/// The forces of a step.
pub(crate) struct Coeffs {
    pub(crate) b: Vec<[i64; 2]>,
    pub(crate) drag0: Vec<i64>,
    pub(crate) lin: Vec<i64>,
    pub(crate) vref: i64,
    pub(crate) st: Vec<Strength>,
    pub(crate) kl: Vec<i64>,
    pub(crate) slab: Vec<SlabRow>,
}

/// A link's row: the cells its opening and its slide read, with their
/// coefficients (× 2^[`FX`], on the cell's two components).
#[derive(Debug, Clone, Default)]
pub(crate) struct Row {
    pub(crate) dn: Vec<(u32, [i64; 2])>,
    pub(crate) ds: Vec<(u32, [i64; 2])>,
}

impl Row {
    /// The opening and the slide at velocities `v`.
    pub(crate) fn at(&self, v: &[[i64; 2]]) -> (i64, i64) {
        let f = |r: &[(u32, [i64; 2])]| -> i64 {
            let s: i128 = r
                .iter()
                .map(|&(k, c)| {
                    let w = v[k as usize];
                    i128::from(c[0]) * i128::from(w[0]) + i128::from(c[1]) * i128::from(w[1])
                })
                .sum();
            (s >> FX) as i64
        };
        (f(&self.dn), f(&self.ds))
    }

    /// Adds the force `(fo, fs)` (force × VS) to each cell it reads.
    pub(crate) fn scatter(&self, fo: i64, fs: i64, g: &mut [[i64; 2]]) {
        for &(k, c) in &self.dn {
            for a in 0..2 {
                g[k as usize][a] += ((i128::from(c[a]) * i128::from(fo)) >> FX) as i64;
            }
        }
        for &(k, c) in &self.ds {
            for a in 0..2 {
                g[k as usize][a] += ((i128::from(c[a]) * i128::from(fs)) >> FX) as i64;
            }
        }
    }

    /// The cells it reads, with their 2 × 2 blocks (rows: opening, slide).
    pub(crate) fn blocks(&self) -> Vec<(u32, [[i64; 2]; 2])> {
        let mut out: Vec<(u32, [[i64; 2]; 2])> = Vec::with_capacity(self.ds.len());
        for &(k, c) in &self.dn {
            out.push((k, [c, [0, 0]]));
        }
        for &(k, c) in &self.ds {
            match out.iter_mut().find(|o| o.0 == k) {
                Some(o) => o.1[1] = c,
                None => out.push((k, [[0, 0], c])),
            }
        }
        out
    }
}

/// The tangents at a point of the balance.
pub(crate) struct Tangents {
    pub(crate) picard: bool,
    /// Not Picard's: the share of the tangent in the links' matrices,
    /// ppm, the rest the secant's (a damped Newton's; `PPM` is Newton's).
    pub(crate) blend: i64,
    pub(crate) cell: Vec<[i64; 3]>,
    pub(crate) link: Vec<[i64; 3]>,
    pub(crate) holds: Vec<bool>,
    /// The stress–velocity Newton method's ([`dual_tangent`]): its links'
    /// forces carried as unknowns (`dual`, force × VS), set to the forces
    /// at the current velocities first when `reset` (Newton's own tangent
    /// then); and the links' forces at the current velocities (`force`).
    /// Off (`pd` false): `picard` and `blend` rule.
    pub(crate) pd: bool,
    /// See [`Tangents::pd`].
    pub(crate) reset: bool,
    /// See [`Tangents::pd`].
    pub(crate) dual: Vec<[i64; 2]>,
    /// See [`Tangents::pd`].
    pub(crate) force: Vec<[i64; 2]>,
}

impl Tangents {
    /// Room for `n` cells and `m` links, Picard's (or, `pd`, the
    /// stress–velocity Newton's with its forces at zero: Picard's too).
    pub(crate) fn new(n: usize, m: usize, pd: bool) -> Self {
        Self {
            picard: true,
            blend: PPM_64,
            cell: vec![[0; 3]; n],
            link: vec![[0; 3]; m],
            holds: vec![false; m],
            pd,
            reset: false,
            dual: if pd { vec![[0; 2]; m] } else { Vec::new() },
            force: if pd { vec![[0; 2]; m] } else { Vec::new() },
        }
    }
}

/// A list of coefficients on cells (a cell's turn, a row).
type List = Vec<(u32, [i64; 2])>;

/// `a += b`, nine by nine (a coarse block).
fn add9(a: &mut B3, b: &B3) {
    for k in 0..9 {
        a[k] += b[k];
    }
}

/// The root of `x` in a union-find, its path halved.
pub(crate) fn find(up: &mut [usize], mut x: usize) -> usize {
    while up[x] != x {
        up[x] = up[up[x]];
        x = up[x];
    }
    x
}

/// A coefficient list: adds `w × c` for each entry into `out`.
fn add_scaled(out: &mut Vec<(u32, [i64; 2])>, list: &[(u32, [i64; 2])], num: i128, den: i128) {
    for &(k, c) in list {
        let add = [
            (i128::from(c[0]) * num / den) as i64,
            (i128::from(c[1]) * num / den) as i64,
        ];
        match out.iter_mut().find(|o| o.0 == k) {
            Some(o) => {
                o.1[0] += add[0];
                o.1[1] += add[1];
            }
            None => out.push((k, add)),
        }
    }
}

impl Globe {
    /// A grid of floor `setup.floor_my` old, at rest.
    #[must_use]
    pub fn new(net: Net, setup: Setup, scene: Scene, s: &Settings) -> Self {
        let n = net.len();
        let held = {
            let mut h = vec![false; n];
            for e in &net.edges {
                if e.outer == Outer::Held {
                    h[e.cell as usize] = true;
                }
            }
            h
        };
        let erfinv = erfinv_micro(MECHANICAL_C * 1_000_000 / MANTLE_K);
        let full = slab_full(s);
        let whole = slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0);
        let m = net.links.len();
        let mut g = Self {
            area: net.area_m2.clone(),
            ocean: net.area_m2.iter().map(|&a| a * CRUST_M).collect(),
            cont: vec![0; n],
            agem: net
                .area_m2
                .iter()
                .map(|&a| setup.floor_my * 1000 * a)
                .collect(),
            dmg: vec![0; n],
            noise: (0..n)
                .map(|i| {
                    let h = crate::hash(&[setup.seed, 0x7155_0e00, i as u64]);
                    1000 - setup.noise + (h % (2 * setup.noise as u64 + 1)) as i64
                })
                .collect(),
            v: vec![[0; 2]; n],
            mode: vec![Mode::Holds; m],
            jump: vec![[0; 2]; m],
            t_kyr: 0,
            ledger: Ledger::default(),
            hinge: Vec::new(),
            subduction: false,
            slabs: Vec::new(),
            trenches: subduction::Trenches::default(),
            wait: vec![[0; 5]; n],
            on_slab: vec![false; m],
            tears: Vec::new(),
            held,
            mantle: Mantle::default(),
            visc: 1000,
            heat_k: 0,
            columns: super::ductile::Columns::new(erfinv, MANTLE_K),
            k: 0,
            full,
            whole,
            erfinv,
            v0: s.mantle_drag_mm * 1000,
            net,
            setup,
            scene,
            turns: true,
            primal_dual: true,
        };
        g.k = (i128::from(setup.stiff) * UM_YEAR_MS_E27 * i128::from(full)
            / (i128::from(whole) * G_M_KM)) as i64;
        g.start_ledger();
        g
    }

    /// The ledgers' totals at the start (after the crust is laid).
    pub fn start_ledger(&mut self) {
        let sum = |v: &[i64]| -> i128 { v.iter().map(|&a| i128::from(a)).sum() };
        self.ledger.area0 = sum(&self.area);
        self.ledger.ocean0 = sum(&self.ocean);
        self.ledger.cont0 = sum(&self.cont);
    }

    /// Holds the cells `held` marks still (a scene's plate held, like the
    /// square's east edge), and frees the others.
    pub fn set_held(&mut self, held: Vec<bool>) {
        assert_eq!(held.len(), self.net.len(), "a flag a cell");
        self.held = held;
    }

    /// Makes cell `i` continental (a continent's thickness of crust).
    pub fn set_continent(&mut self, i: usize) {
        self.cont[i] = i64::from(CONTINENT_THICK) * 100 * self.area[i];
        self.ocean[i] = 0;
    }

    /// Sets cell `i`'s age, My.
    pub fn set_age(&mut self, i: usize, my: i64) {
        self.agem[i] = my * 1000 * self.area[i];
    }

    /// Damages every link of cell `i` fully (a weak zone laid at the start).
    pub fn set_damage(&mut self, i: usize, d: i64) {
        self.dmg[i] = d.min(DAMAGE_FULL) * self.area[i];
    }

    /// A holding link's stiffness, forces' units per µm a year.
    #[must_use]
    pub fn stiffness(&self) -> i64 {
        self.k
    }

    /// A link's strength now, at no slip (its brittle layer and its
    /// ductile layer at the rate's floor).
    #[must_use]
    pub fn link_strength(&self, l: usize) -> Strength {
        self.strength(l, 0, None)
    }

    /// A link's slip as the next step weighs its strength: the length of
    /// its cells' velocity difference, µm a year.
    #[must_use]
    pub fn link_slip(&self, l: usize) -> i64 {
        let k = &self.net.links[l];
        wnorm(net::wsub(
            self.velocity3(k.j as usize),
            self.velocity3(k.i as usize),
        ))
    }

    /// A link's strength at a slip of `slip_um` µm a year (its ductile
    /// layer at that rate).
    #[must_use]
    pub fn link_strength_at(&self, l: usize, slip_um: i64) -> Strength {
        self.strength(l, slip_um, None)
    }

    /// Each link's force at the cells' velocities, forces' units: across
    /// it (along its `n`, positive opens) and along it (its `s`), with
    /// the strengths the next step would give it.
    #[must_use]
    pub fn link_forces(&self, s: &Settings, drive: Drive) -> Vec<[i64; 2]> {
        let m = self.net.links.len();
        let k = self.coeffs(s, drive);
        let through: Vec<bool> = (0..m).map(|l| self.joined(l)).collect();
        let spins = self.spins(&through);
        let rows = self.rows(&spins, &vec![true; m]);
        (0..m)
            .map(|l| {
                let (dn, ds) = rows[l].at(&self.v);
                let r = respond(k.kl[l], &k.st[l], dn, ds, k.vref);
                [r.fo / VS, r.fs / VS]
            })
            .collect()
    }

    /// What the links carry on each cell at the cells' velocities,
    /// forces' units, split by what each link does: holds below its
    /// strength, or yields and opens, slides, closes off a slab, closes
    /// over one (by the direction of its slip, however slow); the sixth,
    /// the yielding links slipping too slowly to count as moving, again
    /// (a part of the four before). A reading for benches; the same signs
    /// as [`Globe::own_forces`]' brakes.
    #[must_use]
    pub fn link_forces_by_kind(&self, s: &Settings, drive: Drive) -> Vec<[[i64; 2]; 6]> {
        let n = self.net.len();
        let m = self.net.links.len();
        let k = self.coeffs(s, drive);
        let through: Vec<bool> = (0..m).map(|l| self.joined(l)).collect();
        let spins = self.spins(&through);
        let rows = self.rows(&spins, &vec![true; m]);
        let mut kinds: Vec<Vec<[i64; 2]>> = vec![vec![[0; 2]; n]; 6];
        for (l, row) in rows.iter().enumerate() {
            let (dn, ds) = row.at(&self.v);
            let r = respond(k.kl[l], &k.st[l], dn, ds, k.vref);
            let kind = if !r.yields {
                0
            } else if dn.abs() * 1000 <= ds.abs() * 364 {
                2
            } else if dn > 0 {
                1
            } else if self.on_slab[l] {
                4
            } else {
                3
            };
            row.scatter(r.fo, r.fs, &mut kinds[kind]);
            if r.yields && isqrt2(dn, ds) / VS < MOVING_UM {
                row.scatter(r.fo, r.fs, &mut kinds[5]);
            }
        }
        (0..n)
            .map(|i| std::array::from_fn(|q| [kinds[q][i][0] / VS, kinds[q][i][1] / VS]))
            .collect()
    }

    /// The mantle's drag on cell `i` moving at `v` (µm a year, its
    /// frame), forces' units: what a force must be to drive it so.
    #[must_use]
    pub fn drag_force(&self, s: &Settings, i: usize, v: [i64; 2]) -> [i64; 2] {
        let class = if self.continental(i) {
            CONTINENT
        } else {
            OCEAN
        };
        let d0 = (i128::from(self.net.area_m2[i]) * i128::from(drag_of(s, class)) / 1_000_000_000
            * i128::from(self.visc)
            / 1000) as i64;
        let (_, f, _) = own_terms(d0, 0, self.v0, v[0] * VS, v[1] * VS);
        [f[0] / VS, f[1] / VS]
    }

    /// Each link's load: where its force stands against its strength
    /// (the ellipse of [`respond`]: 1,000 at the strength), ‰, at the
    /// cells' velocities, the turns read through the links that join.
    #[must_use]
    pub fn loads(&self, s: &Settings, drive: Drive) -> Vec<i64> {
        let m = self.net.links.len();
        let k = self.coeffs(s, drive);
        let through: Vec<bool> = (0..m).map(|l| self.joined(l)).collect();
        let spins = self.spins(&through);
        let rows = self.rows(&spins, &vec![true; m]);
        (0..m)
            .map(|l| {
                let (dn, ds) = rows[l].at(&self.v);
                let r = respond(k.kl[l], &k.st[l], dn, ds, k.vref);
                let so = if dn > 0 { k.st[l].open } else { k.st[l].close };
                let (a, b) = (
                    i128::from(r.fo) * 1000 / (i128::from(so) * i128::from(VS)).max(1),
                    i128::from(r.fs) * 1000 / (i128::from(k.st[l].slide) * i128::from(VS)).max(1),
                );
                (a * a + b * b).cast_unsigned().isqrt() as i64
            })
            .collect()
    }

    /// A cell's velocity, µm a year, in its frame.
    #[must_use]
    pub fn velocity(&self, i: usize) -> [i64; 2] {
        [self.v[i][0] / VS, self.v[i][1] / VS]
    }

    /// A cell's velocity in 3D, µm a year (scaled by nothing: a tangent
    /// vector whose length is the speed).
    #[must_use]
    pub fn velocity3(&self, i: usize) -> W {
        self.net.lift(i, self.velocity(i))
    }

    /// Each cell's own forces at this state, forces' units: what drives
    /// it (pushes, pulls, imposed forces) and what its own brakes hold at
    /// its velocity (the mantle's drag, its slab's and its plate's edge
    /// brakes). What its links carry is the rest (a reading for benches).
    #[must_use]
    pub fn own_forces(&self, s: &Settings, drive: Drive) -> Vec<([i64; 2], [i64; 2])> {
        let k = self.coeffs(s, drive);
        (0..self.net.len())
            .map(|i| {
                let v = self.v[i];
                let (_, f, _) = own_terms(k.drag0[i], k.lin[i], self.v0, v[0], v[1]);
                ([k.b[i][0] / VS, k.b[i][1] / VS], [f[0] / VS, f[1] / VS])
            })
            .collect()
    }

    /// Sets every cell's velocity to a rigid motion `r` (as
    /// [`Net::rigid`], µm a year × VS at one radius).
    pub fn set_rigid(&mut self, r: [i64; 3]) {
        for i in 0..self.net.len() {
            self.v[i] = self.net.rigid(i, r);
        }
    }

    /// A cell's age, My, damage (of [`DAMAGE_FULL`]) and whether it is
    /// continental.
    #[must_use]
    pub fn age_my(&self, i: usize) -> i64 {
        self.agem[i] / self.area[i].max(1) / 1000
    }

    /// See [`Globe::age_my`].
    #[must_use]
    pub fn damage(&self, i: usize) -> i64 {
        self.dmg[i] / self.area[i].max(1)
    }

    /// How much hotter than today's the mantle is, K.
    #[must_use]
    pub fn excess_k(&self) -> i64 {
        self.mantle.excess_mk / 1000
    }

    /// The mantle under the tissue: its viscosity and the lithosphere's
    /// strengths follow it (the rigid model's laws: Arrhenius for the
    /// viscosity, the mechanical isotherm for the brittle depth, the
    /// half-space under the mantle's temperature for the creep).
    pub fn set_mantle(&mut self, mantle: Mantle) {
        self.mantle = mantle;
        self.read_mantle();
    }

    /// The viscosity and the strengths at the mantle's heat, read again
    /// when it changed by a kelvin.
    fn read_mantle(&mut self) {
        let x_k = self.excess_k();
        self.heat_k = x_k;
        self.visc = viscosity_of(x_k);
        self.erfinv =
            erfinv_micro(MECHANICAL_C * 1_000_000 / (MANTLE_K + x_k).max(MECHANICAL_C + 1));
        self.columns = super::ductile::Columns::new(self.erfinv, MANTLE_K + x_k);
    }

    /// One step of the mantle's heat budget over `dt` thousand years:
    /// what decays in it and what the core gives, less what leaves
    /// through the floor at its age and through the continents' roots
    /// (the rigid model's `cool`).
    fn cool(&mut self, dt: i64) {
        if !self.mantle.cools {
            return;
        }
        let before_my = (self.mantle.start_before_my - self.t_kyr / 1000).max(0);
        let cells = (0..self.net.len()).map(|i| {
            let km2 = self.area[i] / 1_000_000;
            (km2, (!self.continental(i)).then(|| self.age_my(i)))
        });
        let [heat, core, ocean, land] = mantle_kw(self.excess_k(), before_my, cells);
        self.mantle.excess_mk += heat_gain_mk(i128::from(heat + core - ocean - land), dt);
        if self.excess_k() != self.heat_k {
            self.read_mantle();
        }
    }

    /// See [`Globe::age_my`].
    #[must_use]
    pub fn continental(&self, i: usize) -> bool {
        self.cont[i] / self.area[i].max(1) >= CONTINENT_HALF_M
    }

    /// A cell's continental crust, ‰ of a continent's thickness.
    #[must_use]
    pub fn cont_permil(&self, i: usize) -> i64 {
        self.cont[i] * 10 / (i64::from(CONTINENT_THICK) * self.area[i].max(1))
    }

    /// The damage of a link: its cells' mean.
    #[must_use]
    pub fn link_damage(&self, l: usize) -> i64 {
        if self.on_slab[l] {
            return DAMAGE_FULL;
        }
        let k = &self.net.links[l];
        i64::midpoint(self.damage(k.i as usize), self.damage(k.j as usize))
    }

    /// Whether a link joins its cells into one plate: it held at the last
    /// step and is not weak.
    #[must_use]
    pub fn joined(&self, l: usize) -> bool {
        self.mode[l] == Mode::Holds && self.link_damage(l) < WEAK
    }

    fn laws(&self) -> Laws<'_> {
        Laws {
            columns: &self.columns,
            full: self.full,
            whole: self.whole,
            erfinv: self.erfinv,
        }
    }

    /// A link's strength at a slip of `slip_um` µm a year.
    pub(crate) fn strength(&self, l: usize, slip_um: i64, memo: Option<&mut Memo>) -> Strength {
        let k = &self.net.links[l];
        let (i, j) = (k.i as usize, k.j as usize);
        if self.on_slab[l] {
            // A slab's interface: the megathrust, not the plates' columns
            // (step 4).
            let f = (i128::from(subduction::megathrust_kg_m())
                * i128::from(self.full)
                * i128::from(k.face_km)
                / i128::from(self.whole)
                * i128::from(self.noise[i] + self.noise[j])
                / 2000) as i64;
            let mut st = strength_of(
                &self.laws(),
                &self.setup,
                [
                    (self.continental(i), self.age_my(i)),
                    (self.continental(j), self.age_my(j)),
                ],
                self.link_damage(l),
                self.noise[i] + self.noise[j],
                slip_um,
                memo,
                k.face_km,
            );
            st.close = f;
            st.slide = f;
            return st;
        }
        let wall = |c: usize| (self.continental(c), self.age_my(c));
        strength_of(
            &self.laws(),
            &self.setup,
            [wall(i), wall(j)],
            self.link_damage(l),
            self.noise[i] + self.noise[j],
            slip_um,
            memo,
            k.face_km,
        )
    }

    /// What link `l` holds against sliding undamaged, at its slip: the
    /// plate a slab must tear across where it was never broken (a STEP,
    /// step 4; the damage is the cells', and a suture's would weaken the
    /// tear's way too).
    pub(crate) fn intact_slide(&self, l: usize) -> i64 {
        let k = &self.net.links[l];
        let (i, j) = (k.i as usize, k.j as usize);
        let wall = |c: usize| (self.continental(c), self.age_my(c));
        strength_of(
            &self.laws(),
            &self.setup,
            [wall(i), wall(j)],
            0,
            self.noise[i] + self.noise[j],
            self.link_slip(l),
            None,
            k.face_km,
        )
        .slide
    }

    /// The push of a cell's range per km of side, forces' units × 92
    /// (as [`Globe::push`]): the excess weight of its crust thickened past
    /// a continent's, ½ ρc (1 − ρc/ρm) (H² − H₀²) (Molnar and Lyon-Caen
    /// 1988; the rigid model's `range_kg_m`). Nothing for floor or a crust
    /// no thicker than a continent's.
    fn range(&self, i: usize) -> i64 {
        if !self.continental(i) {
            return 0;
        }
        let h = self.cont[i] / self.area[i].max(1);
        (i128::from(range_kg_m(h)) * i128::from(self.full) * i128::from(CELL_KM)
            / i128::from(self.whole)) as i64
    }

    /// The ridge's push of a cell per km of side, forces' units × 92
    /// (the square's per link).
    fn push(&self, i: usize) -> i64 {
        let age = if self.continental(i) {
            FLAT_MY
        } else {
            self.age_my(i)
        };
        (i128::from(ridge_kg_m(age, self.excess_k())) * i128::from(self.full) * i128::from(CELL_KM)
            / i128::from(self.whole)) as i64
    }

    /// The slab's pull on `km` of trench, forces' units, and its brakes
    /// (Stokes and bending), forces' units per µm a year: the square's
    /// ([`super::Tissue::slab`]) for a side `km` long.
    #[must_use]
    pub fn slab(&self, s: &Settings, km: i64) -> (i64, i64) {
        self.slab_of(s, km, None)
    }

    /// [`Globe::slab`] for a slab of its own (`hang`: the floor's age,
    /// My, and the length gone down, km), or the settings' whole slab.
    fn slab_of(&self, s: &Settings, km: i64, hang: Option<[i64; 3]>) -> (i64, i64) {
        let [age, down, light] = hang.unwrap_or([s.slab_age_my, SLAB_FULL_KM, 0]);
        let full = i128::from(self.full);
        let x_k = self.excess_k();
        let pull = full * i128::from(subduction::held_net(self.whole, age, down, light, x_k))
            / 1000
            * i128::from(km);
        // Its sinking's drag: Stokes, as the length that hangs (the rigid
        // model's `slab_brakes`; a whole slab sinks free at
        // `SLAB_DRAIN_UM`) and the mantle's viscosity; step 5, 2 December.
        let k_slab = full * i128::from(km) / i128::from(SLAB_DRAIN_UM)
            * i128::from(down.clamp(0, SLAB_FULL_KM))
            / i128::from(SLAB_FULL_KM)
            * i128::from(self.visc)
            / 1000;
        let h = i128::from(plate_m(age).max(melt_m(x_k)));
        let h0 = i128::from(plate_m(s.slab_age_my).max(1));
        let k_bend = full * i128::from(BEND_SHARE) / 1000 * h * h / h0 * h / h0 / h0
            * i128::from(km)
            / i128::from(BEND_AT_UM);
        (pull as i64, (k_slab + k_bend) as i64)
    }

    /// Each trench cell's slab at `angle_deg`: its pull, its sinking's
    /// brakes and its hinge's (the square's, [`super::Tissue::slab_rows`]).
    pub(crate) fn slab_rows(&self, s: &Settings, angle_deg: i64) -> Vec<SlabRow> {
        let (cos, sin) = super::angle(angle_deg);
        self.scene
            .trench
            .iter()
            .map(|t| {
                let (pull, sink) = self.slab_of(s, t.km, t.hang);
                // The hinge's brake: the mantle around the slab's edges,
                // as the slab's own drag (the length that hangs).
                let down = t.hang.map_or(SLAB_FULL_KM, |h| h[1]);
                let k_stokes = i128::from(self.full) * i128::from(t.km) / i128::from(SLAB_DRAIN_UM)
                    * i128::from(down.clamp(0, SLAB_FULL_KM))
                    / i128::from(SLAB_FULL_KM)
                    * i128::from(self.visc)
                    / 1000;
                let dir = [0, 1].map(|a| {
                    (i128::from(t.into[a]) * i128::from(cos)
                        + i128::from(t.turn[a]) * i128::from(sin))
                        / 1_000_000
                });
                SlabRow {
                    pull: dir.map(|d| (i128::from(pull) * d / 1_000_000) as i64),
                    sink,
                    hinge: (k_stokes * i128::from(into_slab_km(t.edges_km[0], t.edges_km[1]))
                        / i128::from(TOROIDAL_KM)) as i64,
                }
            })
            .collect()
    }

    /// The links' strengths and the forces of this state and drive.
    pub(crate) fn coeffs(&self, s: &Settings, drive: Drive) -> Coeffs {
        let net = &self.net;
        let (n, m) = (net.len(), net.links.len());
        // Each thread keeps its own memo of the ductile layers summed (a
        // cache: the strengths are the same with it or without).
        let (_, parts) = par::each(m, HashMap::new, |memo, range| {
            range
                .map(|l| {
                    let k = &net.links[l];
                    let d = net::wsub(self.velocity3(k.j as usize), self.velocity3(k.i as usize));
                    let slip = wnorm(d);
                    self.strength(l, slip, Some(memo))
                })
                .collect::<Vec<Strength>>()
        });
        let st: Vec<Strength> = parts.into_iter().flatten().collect();
        let kl: Vec<i64> = par::map(m, |l| {
            let k = &net.links[l];
            (i128::from(self.k) * i128::from(k.face_km) / i128::from(k.km.max(1))) as i64
        });
        let mut b = vec![[0_i64; 2]; n];
        if !self.scene.force.is_empty() {
            for i in 0..n {
                b[i] = [self.scene.force[i][0] * VS, self.scene.force[i][1] * VS];
            }
        }
        if self.scene.push {
            let push: Vec<i64> = (0..n).map(|i| self.push(i)).collect();
            for k in &net.links {
                let (i, j) = (k.i as usize, k.j as usize);
                let f = i128::from(push[j] - push[i]) * i128::from(k.face_km) / i128::from(CELL_KM)
                    * i128::from(VS);
                let (fj, fi) = (net.lower(j, k.n), net.lower(i, k.n));
                for a in 0..2 {
                    b[j][a] += (f * i128::from(fj[a]) / i128::from(GS)) as i64;
                    b[i][a] -= (f * i128::from(fi[a]) / i128::from(GS)) as i64;
                }
            }
        }
        if self.subduction {
            // A range pushes its two sides apart (step 4): the weight of
            // the crust thickened past a continent's, per km of side, in
            // the push's units.
            let range: Vec<i64> = (0..n).map(|i| self.range(i)).collect();
            for k in &net.links {
                let (i, j) = (k.i as usize, k.j as usize);
                if range[i] == range[j] {
                    continue;
                }
                let f = i128::from(range[j] - range[i]) * i128::from(k.face_km)
                    / i128::from(CELL_KM)
                    * i128::from(VS);
                let (fj, fi) = (net.lower(j, k.n), net.lower(i, k.n));
                for a in 0..2 {
                    b[j][a] += (f * i128::from(fj[a]) / i128::from(GS)) as i64;
                    b[i][a] -= (f * i128::from(fi[a]) / i128::from(GS)) as i64;
                }
            }
        }
        let mut lin = vec![0_i64; n];
        for i in 0..n {
            if self.held[i] {
                lin[i] += self.k;
            }
        }
        let slab = if drive.pull {
            self.slab_rows(s, drive.angle_deg)
        } else {
            Vec::new()
        };
        // The brake of the mantle around a slab's edges acts on its
        // rider's plate as a whole (the rigid model's `k_tor`, on the
        // riding plate): shared by the plate's cells.
        let riders = self.scene.trench.iter().any(|t| t.rider.is_some());
        let (label, _) = if riders {
            self.plates()
        } else {
            (Vec::new(), 0)
        };
        let mut edge_brake: HashMap<u32, i64> = HashMap::new();
        for (t, sr) in self.scene.trench.iter().zip(&slab) {
            let i = t.cell as usize;
            if let Some(o) = t.rider {
                // The trench goes with its rider: the slab sinks only as
                // the plates close, its weight passed to them whole
                // (Conrad and Lithgow-Bertelloni 2002; the rigid model's
                // decision 2 of 2 December), its sinking's and bending's
                // brakes on the dipping cell, the brake of the mantle
                // around its edges on the rider's plate. Simplification
                // named: the brakes between the plates are read on the
                // dipping cell's motion over the mantle (exact while the
                // rider holds still), the edges' on the rider's every way.
                b[i][0] += sr.pull[0] * VS;
                b[i][1] += sr.pull[1] * VS;
                lin[i] += sr.sink;
                *edge_brake.entry(label[o as usize]).or_default() += sr.hinge;
                continue;
            }
            let (kk, kh) = (i128::from(sr.sink), i128::from(sr.hinge));
            let share = |x: i64| -> i64 {
                if self.setup.coupled {
                    (i128::from(x) * kh / (kk + kh).max(1)) as i64
                } else {
                    x
                }
            };
            b[i][0] += share(sr.pull[0]) * VS;
            b[i][1] += share(sr.pull[1]) * VS;
            lin[i] += share(sr.sink);
        }
        if !edge_brake.is_empty() {
            let mut size: HashMap<u32, i64> = HashMap::new();
            for &p in &label {
                *size.entry(p).or_default() += 1;
            }
            for i in 0..n {
                if let Some(&k) = edge_brake.get(&label[i]) {
                    lin[i] += k / size[&label[i]];
                }
            }
        }
        let drag0: Vec<i64> = (0..n)
            .map(|i| {
                let class = if self.continental(i) {
                    CONTINENT
                } else {
                    OCEAN
                };
                (i128::from(net.area_m2[i]) * i128::from(drag_of(s, class)) / 1_000_000_000
                    * i128::from(self.visc)
                    / 1000) as i64
            })
            .collect();
        Coeffs {
            b,
            drag0,
            lin,
            vref: self.setup.viscous_mm * 1000,
            st,
            kl,
            slab,
        }
    }

    /// Each trench cell's hinge velocity at the cells' velocities.
    pub(crate) fn hinges(&mut self, k: &Coeffs) {
        self.hinge = self
            .scene
            .trench
            .iter()
            .zip(&k.slab)
            .map(|(t, sr)| {
                if let Some(o) = t.rider {
                    let v = self.v[o as usize];
                    return [v[0] / VS, v[1] / VS];
                }
                if !self.setup.coupled {
                    return [0, 0];
                }
                let i = t.cell as usize;
                let kk = i128::from(sr.sink);
                let all = (kk + i128::from(sr.hinge)).max(1);
                let v = self.v[i];
                [0, 1].map(|a| {
                    ((kk * i128::from(v[a]) / i128::from(VS) - i128::from(sr.pull[a])) / all) as i64
                })
            })
            .collect();
    }

    /// Each cell's turn about the vertical as coefficients on the cells'
    /// velocities (× 2^[`FX`]; the turn in velocity units at one radius),
    /// read on its neighbours across the links `through` lets through.
    pub(crate) fn spins(&self, through: &[bool]) -> Vec<Vec<(u32, [i64; 2])>> {
        let net = &self.net;
        let n = net.len();
        if !self.turns {
            return vec![Vec::new(); n];
        }
        let near: Vec<Vec<(usize, W)>> = par::map(n, |i| {
            net.at[i]
                .iter()
                .filter(|&&l| through[l as usize])
                .map(|&l| net.across(l as usize, i))
                .collect()
        });
        let up = [0, 0, GS];
        let fit = |i: usize| -> Vec<(u32, [i64; 2])> {
            let xi = net.x[i];
            let mut gs: Vec<(usize, W, W)> = Vec::new();
            for &(k, c) in &near[i] {
                match net.shape {
                    Shape::Sphere => {
                        let xk = net.x[k];
                        let g = wcross(xi, xk);
                        let r = wcross(wcross(xk, g), xi);
                        gs.push((k, g, r));
                    }
                    Shape::Plane => {
                        let g = wcross(up, c);
                        gs.push((k, g, g));
                    }
                }
            }
            let den: i128 = gs.iter().map(|&(_, g, _)| wdot(g, g)).sum::<i128>().max(1);
            let coef = |w: W| -> W {
                w.map(|v| (i128::from(v) * i128::from(GS) * (1_i128 << FX) / den) as i64)
            };
            let mut out: Vec<(u32, [i64; 2])> = Vec::new();
            let mut own = [0_i64; 3];
            for &(k, g, r) in &gs {
                let a = coef(g);
                out.push((k as u32, net.lower(k, a)));
                let b = coef(r);
                for q in 0..3 {
                    own[q] -= b[q];
                }
            }
            out.push((i as u32, net.lower(i, own)));
            out
        };
        let mut sp: Vec<Vec<(u32, [i64; 2])>> = par::map(n, |i| {
            if near[i].is_empty() {
                Vec::new()
            } else {
                fit(i)
            }
        });
        // A cell with one neighbour through takes its neighbour's turn
        // (the same rigid motion), if that one has more to read (a turn
        // of the pass above: that one has two or more).
        let taken: Vec<Option<List>> = par::map(n, |i| {
            if near[i].len() != 1 {
                return None;
            }
            let (k, _) = near[i][0];
            if near[k].len() < 2 {
                return None;
            }
            let mut out = Vec::new();
            match net.shape {
                Shape::Sphere => {
                    // Ω_k · x_i = V_k · (x_i × x_k) + σ_k (x_k · x_i).
                    let (xi, xk) = (net.x[i], net.x[k]);
                    let w = wcross(xi, xk)
                        .map(|v| (i128::from(v) * (1_i128 << FX) / i128::from(GS)) as i64);
                    out.push((k as u32, net.lower(k, w)));
                    add_scaled(
                        &mut out,
                        &sp[k],
                        wdot(xk, xi),
                        i128::from(GS) * i128::from(GS),
                    );
                }
                Shape::Plane => add_scaled(&mut out, &sp[k], 1, 1),
            }
            Some(out)
        });
        for (i, t) in taken.into_iter().enumerate() {
            if let Some(out) = t {
                sp[i] = out;
            }
        }
        sp
    }

    /// The links' rows: the opening and the slide less the turn the two
    /// cells share, `|c| (Ω_i · u + Ω_j · u) / 2`, `Ω_m · u` the cell's
    /// rotation about the link's vertical (on the sphere its turn and its
    /// own velocity's rotation, `(x × V) · u + σ x · u`; on the flat
    /// sheet its turn). Only for the links `which` asks.
    pub(crate) fn rows(&self, spins: &[Vec<(u32, [i64; 2])>], which: &[bool]) -> Vec<Row> {
        let net = &self.net;
        par::map(net.links.len(), |l| {
            let k = &net.links[l];
            if !which[l] {
                return Row::default();
            }
            let (i, j) = (k.i as usize, k.j as usize);
            let lift =
                |cell: usize, w: W| -> [i64; 2] { net.lower(cell, w).map(|v| v << (FX - 30)) };
            let dn = vec![
                (i as u32, lift(i, k.n.map(|v| -v))),
                (j as u32, lift(j, k.n)),
            ];
            let mut ds = vec![
                (i as u32, lift(i, k.s.map(|v| -v))),
                (j as u32, lift(j, k.s)),
            ];
            if self.turns {
                let c = i128::from(wnorm(k.c));
                for m in [i, j] {
                    match net.shape {
                        Shape::Sphere => {
                            // −|c|/2 × (u × x_m) · V_m.
                            let w = wcross(k.u, net.x[m]).map(|v| {
                                (-c * i128::from(v) * (1_i128 << FX)
                                    / (2 * i128::from(GS) * i128::from(GS)))
                                    as i64
                            });
                            add_scaled(&mut ds, &[(m as u32, net.lower(m, w))], 1, 1);
                            let xu = wdot(net.x[m], k.u) / i128::from(GS);
                            add_scaled(
                                &mut ds,
                                &spins[m],
                                -c * xu,
                                2 * i128::from(GS) * i128::from(GS),
                            );
                        }
                        Shape::Plane => {
                            add_scaled(&mut ds, &spins[m], -c, 2 * i128::from(GS));
                        }
                    }
                }
            }
            Row { dn, ds }
        })
    }

    /// The whole balance at velocities `v`: its energy, its gradient
    /// (force × VS left unbalanced), and if asked, the tangents.
    pub(crate) fn eval(
        &self,
        k: &Coeffs,
        vref: i64,
        rows: &[Row],
        v: &[[i64; 2]],
        tan: Option<&mut Tangents>,
    ) -> (i128, Vec<[i64; 2]>) {
        let n = v.len();
        // Each cell's own terms, then each link's, chunk by chunk on the
        // threads, each scattering its links' forces into a vector of its
        // own ([`par`]); the tangents written back in the links' order.
        let own: Vec<(i128, [i64; 2], [i64; 3])> = par::map(n, |i| {
            let (e, f, h) = own_terms(k.drag0[i], k.lin[i], self.v0, v[i][0], v[i][1]);
            (
                e - i128::from(k.b[i][0]) * i128::from(v[i][0])
                    - i128::from(k.b[i][1]) * i128::from(v[i][1]),
                [f[0] - k.b[i][0], f[1] - k.b[i][1]],
                h,
            )
        });
        let read = tan.as_deref();
        let (bufs, parts) = par::each(
            rows.len(),
            || vec![[0_i64; 2]; n],
            |g, range| {
                let mut energy = 0_i128;
                let mut out = Vec::with_capacity(if read.is_some() { range.len() } else { 0 });
                for l in range {
                    let row = &rows[l];
                    let (dn, ds) = row.at(v);
                    let r = respond(k.kl[l], &k.st[l], dn, ds, vref);
                    energy += r.energy;
                    row.scatter(r.fo, r.fs, g);
                    if let Some(t) = read {
                        let link = if t.pd {
                            let dual = if t.reset { [r.fo, r.fs] } else { t.dual[l] };
                            dual_tangent(k.kl[l], &k.st[l], dn, ds, vref, dual).unwrap_or(r.t)
                        } else if t.picard {
                            r.secant
                        } else if t.blend >= PPM_64 {
                            r.t
                        } else {
                            let mix = |a: i64, b: i64| {
                                a + ((i128::from(b) - i128::from(a)) * i128::from(t.blend)
                                    / i128::from(PPM_64)) as i64
                            };
                            [
                                mix(r.secant[0], r.t[0]),
                                mix(r.secant[1], r.t[1]),
                                mix(r.secant[2], r.t[2]),
                            ]
                        };
                        out.push((link, [r.fo, r.fs], !r.yields));
                    }
                }
                (energy, out)
            },
        );
        let mut energy = 0_i128;
        for o in &own {
            energy += o.0;
        }
        for p in &parts {
            energy += p.0;
        }
        let mut g: Vec<[i64; 2]> = own.iter().map(|o| o.1).collect();
        par::for_each(&mut g, |i, x| {
            for b in &bufs {
                x[0] += b[i][0];
                x[1] += b[i][1];
            }
        });
        if let Some(t) = tan {
            for (i, o) in own.iter().enumerate() {
                t.cell[i] = o.2;
            }
            let mut l = 0;
            for (_, out) in parts {
                for (link, force, holds) in out {
                    t.link[l] = link;
                    if t.pd {
                        if t.reset {
                            t.dual[l] = force;
                        }
                        t.force[l] = force;
                    }
                    t.holds[l] = holds;
                    l += 1;
                }
            }
        }
        (energy, g)
    }

    /// `H p`: the cells' own blocks, then the links' (as [`Globe::eval`],
    /// chunk by chunk on the threads).
    pub(crate) fn hess(t: &Tangents, rows: &[Row], p: &[[i64; 2]]) -> Vec<[i64; 2]> {
        let n = p.len();
        let (bufs, _) = par::each(
            rows.len(),
            || vec![[0_i64; 2]; n],
            |h, range| {
                for l in range {
                    let row = &rows[l];
                    let (dn, ds) = row.at(p);
                    let [a, b, c] = t.link[l];
                    let fo =
                        (i128::from(a) * i128::from(dn) + i128::from(c) * i128::from(ds)) as i64;
                    let fs =
                        (i128::from(c) * i128::from(dn) + i128::from(b) * i128::from(ds)) as i64;
                    row.scatter(fo, fs, h);
                }
            },
        );
        let mut h = vec![[0_i64; 2]; n];
        par::for_each(&mut h, |i, x| {
            let [a, b, c] = t.cell[i];
            *x = [a * p[i][0] + c * p[i][1], c * p[i][0] + b * p[i][1]];
            for bf in &bufs {
                x[0] += bf[i][0];
                x[1] += bf[i][1];
            }
        });
        h
    }

    /// The prolongation of a rigid motion to cell `i` (2 × 3, × [`GS`]):
    /// its velocity under each unit rotation (or translation and turn).
    pub(crate) fn rigid_basis(&self, i: usize) -> [[i64; 3]; 2] {
        let mut p = [[0_i64; 3]; 2];
        for a in 0..3 {
            if a == 2 && !self.turns {
                continue;
            }
            let mut r = [0_i64; 3];
            r[a] = GS;
            let v = self.net.rigid(i, r);
            p[0][a] = v[0];
            p[1][a] = v[1];
        }
        p
    }

    /// The step's length: `cap` thousand years, or as long as the fastest
    /// cell takes to cross half a cell.
    pub(crate) fn dt_for(&self, cap: i64, log: &mut Log) -> i64 {
        let vmax = self
            .v
            .iter()
            .map(|w| isqrt2(w[0], w[1]) / VS)
            .max()
            .unwrap_or(0);
        let mut dt = cap;
        if vmax > 0 {
            dt = dt.min((46_000_000_000 / vmax / 1000).max(1));
        }
        log.vmax = vmax;
        dt
    }

    /// What link `l` does at the deformation `(dn, ds)` (VS units), and
    /// its slip, µm a year.
    pub(crate) fn classify(&self, st: &Strength, kl: i64, dn: i64, ds: i64) -> (Mode, i64) {
        let slip = isqrt2(dn, ds) / VS;
        let vref = self.setup.viscous_mm * 1000;
        let mode = if !respond(kl, st, dn, ds, vref).yields || slip < MOVING_UM {
            Mode::Holds
        } else if dn.abs() * 1000 <= ds.abs() * 364 {
            Mode::Slides
        } else if dn > 0 {
            Mode::Opens
        } else {
            Mode::Closes
        };
        (mode, slip)
    }

    /// The damage a link slipping `slip` µm a year leaves over `dt`.
    pub(crate) fn damage_of(&self, slip: i64, dt: i64) -> i64 {
        let strain = slip * dt / ZONE_KM;
        strain * DAMAGE_FULL / (self.setup.strain_full * 1000)
    }

    /// Each cell's plate: the cells joined by links that hold and are not
    /// weak, numbered from 0 in the order of their first cell; and their
    /// count.
    #[must_use]
    pub fn plates(&self) -> (Vec<u32>, usize) {
        let n = self.net.len();
        let mut up: Vec<usize> = (0..n).collect();
        let find = |up: &mut Vec<usize>, mut x: usize| {
            while up[x] != x {
                up[x] = up[up[x]];
                x = up[x];
            }
            x
        };
        for (l, k) in self.net.links.iter().enumerate() {
            if self.joined(l) {
                let (a, b) = (find(&mut up, k.i as usize), find(&mut up, k.j as usize));
                let (lo, hi) = (a.min(b), a.max(b));
                up[hi] = lo;
            }
        }
        let mut id = vec![u32::MAX; n];
        let mut out = vec![0_u32; n];
        let mut m = 0_u32;
        for i in 0..n {
            let r = find(&mut up, i);
            if id[r] == u32::MAX {
                id[r] = m;
                m += 1;
            }
            out[i] = id[r];
        }
        (out, m as usize)
    }

    /// The end of a step: the links' modes and deformations and the damage
    /// they left, the counts, then the matter's flux, the ages, the
    /// healing and the ledgers.
    pub(crate) fn settle(
        &mut self,
        mode: Vec<Mode>,
        jump: Vec<[i64; 2]>,
        inc: &[i64],
        dt: i64,
        log: &mut Log,
    ) {
        let n = self.net.len();
        self.mode = mode;
        self.jump = jump;
        for i in 0..n {
            if inc[i] > 0 {
                let d = (self.damage(i) + inc[i]).min(DAMAGE_FULL);
                self.dmg[i] = d * self.area[i];
            }
        }
        self.measure(log);
        if self.subduction {
            self.trenches = self.follow_slabs();
        }
        self.advect(dt);
        self.flow_crust(dt);
        if self.subduction {
            self.trenches.hopped = self.hop_slabs();
            let (broken, steps) = self.break_slabs(dt);
            self.trenches.broken = broken;
            self.trenches.steps = steps;
        }
        let heal = self.setup.heal_my * 1000;
        for i in 0..n {
            self.agem[i] += self.area[i] * dt;
            self.dmg[i] =
                (i128::from(self.dmg[i]) * i128::from(heal - dt).max(0) / i128::from(heal)) as i64;
        }
        self.cool(dt);
        self.t_kyr += dt;
        log.t_kyr = self.t_kyr;
        log.dt_kyr = dt;
        let l = &self.ledger;
        let sum = |v: &[i64]| -> i128 { v.iter().map(|&a| i128::from(a)).sum() };
        let waits = |f: usize| -> i128 { self.wait.iter().map(|w| i128::from(w[f])).sum() };
        log.area_err =
            sum(&self.area) + waits(0) + l.area_out + l.area_short - l.area_new - l.area0;
        log.ocean_err = sum(&self.ocean) + waits(1) + l.ocean_out - l.ocean_new - l.ocean0;
        log.cont_err = sum(&self.cont) + waits(2) + l.cont_out - l.cont0;
    }

    /// The counts of a step.
    fn measure(&self, log: &mut Log) {
        let n = self.net.len();
        let mut touched = vec![false; n];
        let mut fast = vec![false; n];
        for (l, k) in self.net.links.iter().enumerate() {
            let (i, j) = (k.i as usize, k.j as usize);
            if self.mode[l] != Mode::Holds {
                touched[i] = true;
                touched[j] = true;
                log.yielding += 1;
            }
            let [a, b] = self.jump[l];
            if isqrt2(a, b) / VS * CELL_KM > DEFORMING_UM * k.km {
                fast[i] = true;
                fast[j] = true;
            }
        }
        log.deforming = touched.iter().filter(|&&b| b).count();
        log.fast = fast.iter().filter(|&&b| b).count();
        let (id, m) = self.plates();
        let mut size = vec![0_usize; m];
        for &p in &id {
            size[p as usize] += 1;
        }
        log.plates = size.iter().filter(|&&s| s >= 25).count();
        log.clusters = m;
    }

    /// Each cell's whole rotation (a rotation at one radius on the
    /// sphere; the translation and turn on the flat sheet), µm a year ×
    /// VS, at the cells' velocities: its velocity's rotation and its turn
    /// read on its neighbours.
    pub(crate) fn rotations(&self, spins: &[Vec<(u32, [i64; 2])>]) -> Vec<W> {
        let net = &self.net;
        par::map(net.len(), |i| {
            let sigma: i128 = spins[i]
                .iter()
                .map(|&(k, c)| {
                    let w = self.v[k as usize];
                    i128::from(c[0]) * i128::from(w[0]) + i128::from(c[1]) * i128::from(w[1])
                })
                .sum::<i128>()
                >> FX;
            let vi = net.lift(i, self.v[i]);
            match net.shape {
                Shape::Sphere => {
                    let h = wcross(net.x[i], vi);
                    let x = net.x[i];
                    [0, 1, 2].map(|q| h[q] + (sigma * i128::from(x[q]) / i128::from(GS)) as i64)
                }
                Shape::Plane => [vi[0], vi[1], sigma as i64],
            }
        })
    }

    /// The matter's flux over `dt` thousand years: each side's swept area
    /// from its two cells' rotations (exact for a rigid motion), the
    /// upwind cell's density with a limited slope, every side at once
    /// (each cell's outflow capped by what it holds); then new floor where
    /// the sheet opened and thickening where it closed.
    fn advect(&mut self, dt: i64) {
        let net = &self.net;
        let n = net.len();
        let through: Vec<bool> = (0..net.links.len()).map(|l| self.joined(l)).collect();
        let spins = self.spins(&through);
        let rot = self.rotations(&spins);
        // Each cell's motion as the flux reads it.
        let omega: Vec<W> = match net.shape {
            Shape::Sphere => rot.clone(),
            Shape::Plane => (0..n).map(|c| net.lift(c, self.v[c])).collect(),
        };
        // A closing trench's side moves with its overriding cell (step 4).
        let mut over_of = vec![u32::MAX; net.links.len()];
        for s in &self.slabs {
            if self.mode[s.link as usize] == Mode::Closes {
                over_of[s.link as usize] = s.over;
            }
        }
        // Swept area of a side, m², positive from i to j (or outward).
        let swept = |o: W, f: W| -> i64 {
            (wdot(o, f) * i128::from(RADIUS_KM) * i128::from(dt)
                / (i128::from(GS) * i128::from(VS))) as i64
        };
        let side = |a: usize, b: usize, f: W| -> W {
            match net.shape {
                Shape::Sphere => [0, 1, 2].map(|q| i64::midpoint(rot[a][q], rot[b][q])),
                Shape::Plane => {
                    let (va, vb) = (net.lift(a, self.v[a]), net.lift(b, self.v[b]));
                    let _ = f;
                    [0, 1, 2].map(|q| i64::midpoint(va[q], vb[q]))
                }
            }
        };
        let fields: [&Vec<i64>; 4] = [&self.ocean, &self.cont, &self.agem, &self.dmg];
        let dens = |fi: usize, c: usize| -> i64 {
            ((i128::from(fields[fi][c]) << 10) / i128::from(self.area[c].max(1))) as i64
        };
        // (from, to or MAX for down the trench, area, fields), in the
        // links' order.
        let (_, parts) = par::each(
            net.links.len(),
            || (),
            |(), range| {
                let mut flux: Vec<(u32, u32, i64, [i64; 4])> = Vec::with_capacity(range.len());
                for l in range {
                    let k = &net.links[l];
                    let (i, j) = (k.i as usize, k.j as usize);
                    let o = over_of[l];
                    let sw = if o == u32::MAX {
                        swept(side(i, j, k.flux), k.flux)
                    } else {
                        swept(omega[o as usize], k.flux)
                    };
                    if sw == 0 {
                        continue;
                    }
                    let (from, to, behind) = if sw > 0 {
                        (i, j, k.opp[0])
                    } else {
                        (j, i, k.opp[1])
                    };
                    let a = self.area[from];
                    let area = (i128::from(sw.abs()) * i128::from(a)
                        / i128::from(net.area_m2[from])) as i64;
                    let courant = i128::from(sw.abs()) * 1_000_000 / i128::from(net.area_m2[from]);
                    let mut q = [0_i64; 4];
                    for (fi, field) in fields.iter().enumerate() {
                        let here = dens(fi, from);
                        let slope = if behind == u32::MAX {
                            0
                        } else {
                            minmod(here - dens(fi, behind as usize), dens(fi, to) - here)
                        };
                        let half = (i128::from(slope) * (1_000_000 - courant) / 2_000_000) as i64;
                        let face = here + half;
                        let amount = ((i128::from(area) * i128::from(face.max(0))) >> 10) as i64;
                        q[fi] = amount.min(field[from]);
                    }
                    // Across a trench, what moves waits to take the other
                    // cell's place.
                    let to = if o == u32::MAX { to } else { to | WAITS };
                    flux.push((from as u32, to as u32, area, q));
                }
                flux
            },
        );
        let mut flux: Vec<(u32, u32, i64, [i64; 4])> = parts.into_iter().flatten().collect();
        for e in &net.edges {
            if e.outer != Outer::Trench {
                continue;
            }
            let c = e.cell as usize;
            let o = match net.shape {
                Shape::Sphere => rot[c],
                Shape::Plane => net.lift(c, self.v[c]),
            };
            let sw = swept(o, e.flux);
            if sw <= 0 {
                continue; // nothing comes in across the trench
            }
            let a = self.area[c];
            let area = (i128::from(sw) * i128::from(a) / i128::from(net.area_m2[c])) as i64;
            let mut q = [0_i64; 4];
            for (fi, field) in fields.iter().enumerate() {
                q[fi] = ((i128::from(area) * i128::from(dens(fi, c).max(0))) >> 10) as i64;
                q[fi] = q[fi].min(field[c]);
            }
            flux.push((c as u32, u32::MAX, area, q));
        }
        // What the closing trenches push down from their dipping cells:
        // the floor, never the continental crust.
        let first_down = flux.len();
        let mut down_of = Vec::new();
        let mut light_in = Vec::new();
        for (a, s) in self.slabs.iter().enumerate() {
            if self.mode[s.link as usize] != Mode::Closes {
                continue;
            }
            let u = s.under as usize;
            let sw = self.pushed_down(s, &omega, dt);
            if sw == 0 {
                continue;
            }
            // The floor packed against the trench goes down at the
            // convergence's rate, however little of the cell is left; the
            // cell's continental crust (the area it would cover at a
            // continent's thickness) stays, and what the convergence
            // brings beyond the floor pushes it into the trench.
            let area = sw.min(self.floor_m2(u));
            light_in.push(sw - area);
            let mut q = [0_i64; 4];
            for fi in [0, 2, 3] {
                q[fi] = (((i128::from(area) * i128::from(dens(fi, u).max(0))) >> 10) as i64)
                    .min(fields[fi][u]);
            }
            flux.push((u as u32, u32::MAX, area, q));
            down_of.push(a);
        }
        // Each cell's outflow capped by what it holds (area and fields).
        let mut out = vec![[0_i64; 5]; n];
        for &(from, _, area, q) in &flux {
            let o = &mut out[from as usize];
            o[0] += area;
            for fi in 0..4 {
                o[fi + 1] += q[fi];
            }
        }
        let have = |c: usize, fi: usize| -> i64 {
            if fi == 0 {
                self.area[c]
            } else {
                fields[fi - 1][c]
            }
        };
        for (from, _, area, q) in &mut flux {
            let c = *from as usize;
            let cap = |x: &mut i64, fi: usize| {
                let (tot, h) = (out[c][fi], have(c, fi));
                if tot > h && tot > 0 {
                    *x = (i128::from(*x) * i128::from(h) / i128::from(tot)) as i64;
                }
            };
            cap(area, 0);
            for fi in 0..4 {
                cap(&mut q[fi], fi + 1);
            }
        }
        let mut down_m2 = 0_i64;
        for ((&a, &(from, _, area, _)), &rest) in
            down_of.iter().zip(&flux[first_down..]).zip(&light_in)
        {
            let s = &mut self.slabs[a];
            let u = from as usize;
            // m² over the trench's m: m gone down, m of crust pushed in.
            let per_m = |x: i64| (i128::from(x) / i128::from((s.km * 1000).max(1))) as i64;
            let dm = per_m(area);
            s.down_m += dm;
            s.age_mm += self.agem[u] / self.area[u].max(1) / 1000 * dm;
            let light = self.cont[u] / self.area[u].max(1) * per_m(rest);
            if light > 0 && s.contact_kyr.is_none() {
                s.contact_kyr = Some(self.t_kyr);
            }
            s.light_mm += light;
            down_m2 += area;
        }
        self.trenches.down_m2 = down_m2;
        for (from, to, area, q) in flux {
            let ci = from as usize;
            self.area[ci] -= area;
            self.ocean[ci] -= q[0];
            self.cont[ci] -= q[1];
            self.agem[ci] -= q[2];
            self.dmg[ci] -= q[3];
            if to == u32::MAX {
                self.ledger.area_out += i128::from(area);
                self.ledger.ocean_out += i128::from(q[0]);
                self.ledger.cont_out += i128::from(q[1]);
            } else if to & (WAITS as u32) != 0 {
                let w = &mut self.wait[(to & !(WAITS as u32)) as usize];
                w[0] += area;
                for fi in 0..4 {
                    w[fi + 1] += q[fi];
                }
            } else {
                let cj = to as usize;
                self.area[cj] += area;
                self.ocean[cj] += q[0];
                self.cont[cj] += q[1];
                self.agem[cj] += q[2];
                self.dmg[cj] += q[3];
            }
        }
        for i in 0..n {
            let (a, full) = (self.area[i] + self.wait[i][0], self.net.area_m2[i]);
            if a < full {
                let d = full - a;
                self.ocean[i] += d * CRUST_M;
                self.ledger.area_new += i128::from(d);
                self.ledger.ocean_new += i128::from(d) * i128::from(CRUST_M);
                self.area[i] += d;
            } else if a > full {
                let (own, keep) = (self.area[i], full - self.wait[i][0]);
                // (A cell all taken by what waits has nothing of its own
                // to shorten: its trench moves on at the hop.)
                if own > keep && own > 0 {
                    self.ledger.area_short += i128::from(own - keep.max(0));
                    let rescale =
                        |v: i64| (i128::from(v) * i128::from(keep.max(0)) / i128::from(own)) as i64;
                    self.agem[i] = rescale(self.agem[i]);
                    self.dmg[i] = rescale(self.dmg[i]);
                    self.area[i] = keep.max(0);
                }
            }
        }
    }
}

impl Globe {
    /// The lower crust's flow over `dt` thousand years
    /// ([`super::channel`]): across each side between two continental
    /// cells, the flux down the difference of their crusts' weight, from
    /// the thicker to the thinner, all sides at once from the crust at the
    /// step's start; never through the two cells of a closing trench. A side moves no more than would level its two cells,
    /// shared among either cell's sides (the explicit step's stability:
    /// a flow faster than the step levels the crust within it).
    fn flow_crust(&mut self, dt: i64) {
        let net = &self.net;
        let n = net.len();
        // The two cells of a closing trench are the trench's, not columns:
        // the floor sinking under the one is a wall to the channel, and the
        // other, the fore-arc over the slab's cold nose, is cold (its heat
        // flow the lowest of any margin); the trench carries their crust.
        let mut cont: Vec<bool> = (0..n).map(|i| self.continental(i)).collect();
        for sl in &self.slabs {
            if self.mode[sl.link as usize] == Mode::Closes {
                cont[sl.under as usize] = false;
                cont[sl.over as usize] = false;
            }
        }
        let mut sides = vec![0_i64; n];
        for k in &net.links {
            if !k.diag && cont[k.i as usize] && cont[k.j as usize] {
                sides[k.i as usize] += 1;
                sides[k.j as usize] += 1;
            }
        }
        let h: Vec<i64> = (0..n).map(|i| self.cont[i] / self.area[i].max(1)).collect();
        let mut table = super::channel::Table::new(MANTLE_K + self.excess_k());
        let mut moves: Vec<(usize, usize, i64)> = Vec::new();
        for k in &net.links {
            let (a, b) = (k.i as usize, k.j as usize);
            if k.diag || !cont[a] || !cont[b] || h[a] == h[b] {
                continue;
            }
            let (from, to) = if h[a] > h[b] { (a, b) } else { (b, a) };
            let q = table.flux_mm2(h[from], h[to], k.km);
            if q == 0 {
                continue;
            }
            // m³: thousandths of m² a year × the side's km × the thousands
            // of years: × 1000 × 1000 / 1000.
            let v = i128::from(q) * i128::from(k.face_km) * i128::from(dt) * 1000;
            let (af, at) = (i128::from(self.area[from]), i128::from(self.area[to]));
            let level = i128::from(h[from] - h[to]) * af * at
                / (af + at).max(1)
                / i128::from(sides[from].max(sides[to]).max(1));
            moves.push((from, to, v.min(level) as i64));
        }
        for (from, to, v) in moves {
            self.cont[from] -= v;
            self.cont[to] += v;
        }
    }
}

// --- The balance of an evaluation: Newton's method on every cell, its
// steps solved by conjugate gradients preconditioned by a multigrid whose
// coarse levels are rigid motions.

/// How a conjugate-gradient solve ended: its tolerance met, at its
/// rounding's noise (the best iterate returned), on a direction of no
/// curvature, or at its cap of steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CgEnd {
    Met,
    Noise,
    Flat,
    Cap,
}

/// A flux's destination marked as waiting at that cell's trench.
const WAITS: usize = 1 << 31;

/// Conjugate-gradient steps between two readings of the true residual.
const CG_CHECK: usize = 10;
/// [`PPM`] as an `i64`.
const PPM_64: i64 = 1_000_000;

/// The multigrid of an evaluation: the cells (two unknowns each, damped
/// block-Jacobi on their own 2 × 2 blocks of the whole tangent), then the
/// rigid motions of boxes of cells within each cluster of holding links,
/// down to the plates.
pub(crate) struct Fine<'a> {
    t: &'a Tangents,
    rows: &'a [Row],
    diag: Vec<[i128; 4]>,
    basis: Vec<[[i64; 3]; 2]>,
    agg: Vec<u32>,
    ladder: Ladder,
    /// The smoother's damping, ppm.
    omega: i128,
}

impl<'a> Fine<'a> {
    pub(crate) fn new(g: &'a Globe, t: &'a Tangents, rows: &'a [Row]) -> Self {
        let n = g.net.len();
        // The whole tangent's 2 × 2 diagonal blocks.
        let blocks: Vec<Vec<(u32, [[i64; 2]; 2])>> = par::map(rows.len(), |l| rows[l].blocks());
        let mut d = par::scatter(n, rows.len(), levels::add3, |d: &mut [[i128; 3]], range| {
            for l in range {
                let [tn, ts, tc] = t.link[l].map(i128::from);
                for &(k, [rn, rs]) in &blocks[l] {
                    // Rᵀ T R for R = [rn; rs] (rows), × 2^-2FX.
                    let col = |a: usize| -> (i128, i128) { (i128::from(rn[a]), i128::from(rs[a])) };
                    let q = |a: usize, b: usize| -> i128 {
                        let ((na, sa), (nb, sb)) = (col(a), col(b));
                        // (na, sa) T (nb, sb)ᵀ
                        let x = (na * tn + sa * tc) >> FX;
                        let y = (na * tc + sa * ts) >> FX;
                        (x * nb + y * sb) >> FX
                    };
                    let e = &mut d[k as usize];
                    e[0] += q(0, 0);
                    e[1] += q(1, 1);
                    e[2] += q(0, 1);
                }
            }
        });
        par::for_each(&mut d, |i, e| {
            let [a, b, c] = t.cell[i].map(i128::from);
            e[0] += a;
            e[1] += b;
            e[2] += c;
        });
        let diag = par::map(n, |i| {
            let [a, b, c] = d[i];
            [a, b, c, (a * b - c * c).max(1)]
        });
        // Clusters of the links that hold at this point.
        let mut up: Vec<usize> = (0..n).collect();
        for (l, k) in g.net.links.iter().enumerate() {
            if t.holds[l] {
                let (a, b) = (find(&mut up, k.i as usize), find(&mut up, k.j as usize));
                up[a.max(b)] = a.min(b);
            }
        }
        let group: Vec<u32> = (0..n).map(|i| find(&mut up, i) as u32).collect();
        // The first coarse level: boxes of 2 × 2 cells of a cluster.
        let mut ids: par::FxMap<levels::Key, u32> = par::FxMap::default();
        let mut keys = Vec::new();
        let agg: Vec<u32> = (0..n)
            .map(|i| {
                let (f, a, b) = g.net.key[i];
                let k = (f, u32::from(a) / 2, u32::from(b) / 2, group[i]);
                let next = keys.len() as u32;
                *ids.entry(k).or_insert_with(|| {
                    keys.push(k);
                    next
                })
            })
            .collect();
        let basis: Vec<[[i64; 3]; 2]> = par::map(n, |i| g.rigid_basis(i));
        let m = keys.len();
        // The coarse blocks are kept × GS (one division by GS, not two):
        // a weak cell's block is then exact to 10⁻¹⁶ instead of 10⁻⁷, far
        // under the lift that stands for the turn a lone cell cannot make
        // ([`levels::Inv`]); at 10⁻⁷ the rounding equalled the lift and the
        // block came out singular or indefinite (step 2b).
        // Own terms: Pᵀ H P / GS.
        let mut cdiag = par::scatter(m, n, add9, |cdiag: &mut [B3], range| {
            for i in range {
                let [a, b, c] = t.cell[i].map(i128::from);
                let p = basis[i];
                let blk = &mut cdiag[agg[i] as usize];
                for r in 0..3 {
                    for s in 0..3 {
                        let (p0r, p1r, p0s, p1s) = (
                            i128::from(p[0][r]),
                            i128::from(p[1][r]),
                            i128::from(p[0][s]),
                            i128::from(p[1][s]),
                        );
                        let v = (p0r * a + p1r * c) * p0s + (p0r * c + p1r * b) * p1s;
                        blk[r * 3 + s] += v / i128::from(GS);
                    }
                }
            }
        });
        // Links: J_A = Σ_{k∈A} R_k P_k (2 × 3, × GS), JᵀTJ / GS. A link's
        // blocks inside one node go to that node's (each thread its own),
        // the blocks between two nodes come back in the links' order, the
        // list of pairs built in that order as on one thread.
        let (inner, between) = par::each(
            blocks.len(),
            || vec![[0_i128; 9]; m],
            |cdiag: &mut Vec<B3>, range| {
                let mut out: Vec<(u32, u32, B3)> = Vec::new();
                for l in range {
                    let bl = &blocks[l];
                    let [tn, ts, tc] = t.link[l].map(i128::from);
                    let mut js: Vec<(u32, [[i128; 3]; 2])> = Vec::with_capacity(4);
                    for &(k, [rn, rs]) in bl {
                        let p = basis[k as usize];
                        let mut j = [[0_i128; 3]; 2];
                        for c in 0..3 {
                            j[0][c] = (i128::from(rn[0]) * i128::from(p[0][c])
                                + i128::from(rn[1]) * i128::from(p[1][c]))
                                >> FX;
                            j[1][c] = (i128::from(rs[0]) * i128::from(p[0][c])
                                + i128::from(rs[1]) * i128::from(p[1][c]))
                                >> FX;
                        }
                        let a = agg[k as usize];
                        match js.iter_mut().find(|x| x.0 == a) {
                            Some(x) => {
                                for r in 0..2 {
                                    for c in 0..3 {
                                        x.1[r][c] += j[r][c];
                                    }
                                }
                            }
                            None => js.push((a, j)),
                        }
                    }
                    for x in 0..js.len() {
                        for y in x..js.len() {
                            let (a, ja) = js[x];
                            let (b, jb) = js[y];
                            let mut blk = [0_i128; 9];
                            for r in 0..3 {
                                // T J_B column... (J_Aᵀ T J_B)[r][s]
                                let (na, sa) = (ja[0][r], ja[1][r]);
                                let xx = na * tn + sa * tc;
                                let yy = na * tc + sa * ts;
                                for s in 0..3 {
                                    blk[r * 3 + s] =
                                        (xx * jb[0][s] + yy * jb[1][s]) / i128::from(GS);
                                }
                            }
                            match a.cmp(&b) {
                                std::cmp::Ordering::Equal => {
                                    let d = &mut cdiag[a as usize];
                                    for r in 0..3 {
                                        for s in 0..3 {
                                            d[r * 3 + s] += if x == y {
                                                blk[r * 3 + s]
                                            } else {
                                                blk[r * 3 + s] + blk[s * 3 + r]
                                            };
                                        }
                                    }
                                }
                                std::cmp::Ordering::Less => out.push((a, b, blk)),
                                std::cmp::Ordering::Greater => {
                                    out.push((b, a, levels::transpose(&blk)));
                                }
                            }
                        }
                    }
                }
                out
            },
        );
        par::for_each(&mut cdiag, |i, e| {
            for c in &inner {
                add9(e, &c[i]);
            }
        });
        let mut at: par::FxMap<(u32, u32), usize> = par::FxMap::default();
        let mut off: Vec<(u32, u32, B3)> = Vec::new();
        for (lo, hi, bb) in between.into_iter().flatten() {
            let e = *at.entry((lo, hi)).or_insert_with(|| {
                off.push((lo, hi, [0; 9]));
                off.len() - 1
            });
            for q in 0..9 {
                off[e].2[q] += bb[q];
            }
        }
        let ladder = Ladder::new(RLevel::new(cdiag, off, keys));
        let mut fine = Self {
            t,
            rows,
            diag,
            basis,
            agg,
            ladder,
            omega: 0,
        };
        // Damped Jacobi converges for ω < 2 / λmax(D⁻¹H): the damping is
        // 4 / (3 λmax), λmax read by power iteration (2/3 when λmax = 2, as
        // for a Laplacian; the turns' wide rows reach 3.4).
        let mut x: Vec<[i64; 2]> = (0..n)
            .map(|i| [0, 1].map(|a| (crate::hash(&[0x5eed, i as u64, a]) % 2001) as i64 - 1000))
            .collect();
        let mut lam = levels::Power::default();
        for _ in 0..levels::POWER_STEPS {
            let h = Globe::hess(fine.t, fine.rows, &x);
            let y: Vec<[i64; 2]> = par::map(n, |i| fine.jacobi(i, h[i]));
            lam.read(
                x.iter().flatten().map(|&v| i128::from(v)),
                y.iter().flatten().map(|&v| i128::from(v)),
            );
            x = par::map(n, |i| y[i].map(|a| lam.down(i128::from(a)) as i64));
        }
        fine.omega = lam.omega();
        fine
    }

    /// `D_i⁻¹ e` on cell `i`'s own block.
    fn jacobi(&self, i: usize, e: [i64; 2]) -> [i64; 2] {
        let [a, b, c, det] = self.diag[i];
        let (ex, ey) = (i128::from(e[0]), i128::from(e[1]));
        [
            ((b * ex - c * ey) / det) as i64,
            ((a * ey - c * ex) / det) as i64,
        ]
    }

    fn smooth(&self, r: &[[i64; 2]], z: &mut [[i64; 2]], sweeps: usize) {
        for _ in 0..sweeps {
            let h = Globe::hess(self.t, self.rows, z);
            par::for_each(z, |i, zi| {
                let d = self.jacobi(i, [r[i][0] - h[i][0], r[i][1] - h[i][1]]);
                for a in 0..2 {
                    zi[a] += (i128::from(d[a]) * self.omega / levels::PPM) as i64;
                }
            });
        }
    }

    /// A V-cycle on `H z = r`.
    pub(crate) fn vcycle(&self, r: &[[i64; 2]]) -> Vec<[i64; 2]> {
        let n = r.len();
        let mut z = vec![[0_i64; 2]; n];
        self.smooth(r, &mut z, 2);
        let h = Globe::hess(self.t, self.rows, &z);
        let c = par::scatter(
            self.ladder.levels[0].len(),
            n,
            levels::add3,
            |c: &mut [[i128; 3]], range| {
                for i in range {
                    let e = [i128::from(r[i][0] - h[i][0]), i128::from(r[i][1] - h[i][1])];
                    let p = self.basis[i];
                    let a = self.agg[i] as usize;
                    for q in 0..3 {
                        // × GS, as the coarse blocks.
                        c[a][q] += i128::from(p[0][q]) * e[0] + i128::from(p[1][q]) * e[1];
                    }
                }
            },
        );
        let e = self.ladder.vcycle(0, &c);
        par::for_each(&mut z, |i, zi| {
            let p = self.basis[i];
            let w = e[self.agg[i] as usize];
            for a in 0..2 {
                zi[a] += ((0..3).map(|q| i128::from(p[a][q]) * w[q]).sum::<i128>() / i128::from(GS))
                    as i64;
            }
        });
        self.smooth(r, &mut z, 2);
        z
    }
}

impl Globe {
    /// Conjugate gradients on `H δ = r`, preconditioned by [`Fine`] (a
    /// symmetric positive V-cycle), from zero, to `eta` ppm of the start's
    /// preconditioned residual, at most `cap` steps. The true residual
    /// `r − H δ` replaces the recurrence's every [`CG_CHECK`] steps; when
    /// it has grown four times the carried one, the solve is at its
    /// rounding's noise (velocities in whole quanta) and the best iterate
    /// so far is returned (residual replacement, van der Vorst and Ye
    /// 2000). Every iterate from zero is a descent direction.
    pub(crate) fn cg(
        pre: &Fine<'_>,
        r0: &[[i64; 2]],
        eta: i128,
        cap: usize,
    ) -> (Vec<[i64; 2]>, usize, CgEnd) {
        let n = r0.len();
        let (t, rows) = (pre.t, pre.rows);
        let dot = |a: &[[i64; 2]], b: &[[i64; 2]]| -> i128 {
            par::sum(n, |i| {
                i128::from(a[i][0]) * i128::from(b[i][0])
                    + i128::from(a[i][1]) * i128::from(b[i][1])
            })
        };
        let mut d = vec![[0_i64; 2]; n];
        let mut r = r0.to_vec();
        let r00 = dot(r0, r0);
        let mut best = (r00, d.clone());
        let mut p = pre.vcycle(&r);
        let mut rz = dot(&r, &p);
        // Done when the preconditioned residual `rᵀ M⁻¹ r` (near the
        // error's energy norm) has fallen to `eta`² of the start's: the
        // plain residual is ruled by the stiff links and says nothing of
        // the slow, soft motions that carry the energy.
        let rz_tol = rz / 1_000_000 * eta / 1_000_000 * eta;
        for it in 0..cap {
            if it > 0 && it % CG_CHECK == 0 {
                let carried = dot(&r, &r);
                let h = Self::hess(t, rows, &d);
                par::for_each(&mut r, |i, ri| {
                    *ri = [r0[i][0] - h[i][0], r0[i][1] - h[i][1]];
                });
                let rr = dot(&r, &r);
                if rr < best.0 {
                    best = (rr, d.clone());
                }
                // The true residual four times the carried one (twice in
                // norm): the rounding's noise has caught up with the solve.
                if rr > carried.saturating_mul(4) {
                    return (best.1, it, CgEnd::Noise);
                }
            }
            if rz <= rz_tol || rz <= 0 {
                return (d, it, CgEnd::Met);
            }
            let h = Self::hess(t, rows, &p);
            let php = dot(&p, &h);
            if php <= 0 {
                return (d, it, CgEnd::Flat);
            }
            let alpha = ratio_fp(rz, php);
            par::for_each(&mut d, |i, di| {
                for a in 0..2 {
                    di[a] += ((alpha * i128::from(p[i][a])) >> FP) as i64;
                }
            });
            par::for_each(&mut r, |i, ri| {
                for a in 0..2 {
                    ri[a] -= ((alpha * i128::from(h[i][a])) >> FP) as i64;
                }
            });
            let z = pre.vcycle(&r);
            let rz1 = dot(&r, &z);
            let beta = ratio_fp(rz1, rz);
            par::for_each(&mut p, |i, pi| {
                for a in 0..2 {
                    pi[a] = z[i][a] + ((beta * i128::from(pi[a])) >> FP) as i64;
                }
            });
            rz = rz1;
        }
        (d, cap, CgEnd::Cap)
    }

    /// The balance of forces on every cell, from the cells' velocities
    /// (through [`Globe::continued`], with [`CONTINUATION_DECADES`]):
    /// Newton's method on the energy (Picard's secant steps first), each
    /// step solved by preconditioned conjugate gradients (an inexact
    /// Newton step), then an exact line search along it (the energy is
    /// convex along any line: bracketing, then bisection on its slope).
    /// Done when every cell's force is balanced to its tolerance (the
    /// drag of 0.2 mm a year) plus its rounding floor; stopped if the
    /// energy can no longer go down, or after [`NEWTON_MAX`] steps.
    pub(crate) fn balance(&mut self, k: &Coeffs, rows: &[Row], log: &mut Log) {
        self.continued(k, rows, log, CONTINUATION_DECADES);
    }

    /// [`Globe::balance`] by continuation on the yielding links' viscous
    /// part (a homotopy in the regularisation: Nocedal and Wright 2006,
    /// § 11.3; Allgower and Georg 2003; for viscoplastic flows, Frigaard
    /// and Nouar 2005): the balance found first with `vref` `decades`
    /// tenfolds under its value (a yielding link's tangent then falls 10
    /// to 10³ times below a holding one's, not 10⁴ to 10⁶), then with ten
    /// times more at each stage, each from the one before, the last with
    /// the law's own. A stage whose balance has no link yielding is
    /// already the law's balance (the energies are the same wherever no
    /// link yields, and convex): the next stage is the last. Each stage's
    /// `vref`, Newton steps and whether it converged.
    pub(crate) fn continued(
        &mut self,
        k: &Coeffs,
        rows: &[Row],
        log: &mut Log,
        decades: u32,
    ) -> Vec<(i64, usize, bool)> {
        let mut decade = if k.vref > 0 { decades } else { 0 };
        let mut stages = Vec::new();
        let mut steps = 0;
        loop {
            let vref = k.vref / 10_i64.pow(decade);
            self.newton(k, vref, rows, log);
            stages.push((vref, log.picard, log.converged));
            steps += log.picard;
            if decade == 0 {
                break;
            }
            decade = if self.yields_at(k, vref, rows) {
                decade - 1
            } else {
                0
            };
        }
        log.picard = steps;
        stages
    }

    /// Whether any link yields at the cells' velocities.
    fn yields_at(&self, k: &Coeffs, vref: i64, rows: &[Row]) -> bool {
        rows.iter().enumerate().any(|(l, row)| {
            let (dn, ds) = row.at(&self.v);
            respond(k.kl[l], &k.st[l], dn, ds, vref).yields
        })
    }

    /// One stage of [`Globe::balance`]: Newton's method at `vref`, from
    /// the cells' velocities.
    fn newton(&mut self, k: &Coeffs, vref: i64, rows: &[Row], log: &mut Log) {
        if self.primal_dual {
            self.newton_pd(k, vref, rows, log);
        } else {
            self.newton_blend(k, vref, rows, log);
        }
    }

    /// The tolerance of each cell (the drag of 0.2 mm a year), and what the
    /// Newton decrement must fall under: every cell off by a quarter of
    /// [`SETTLED_UM`] against its own drag (the root mean square error 5 µm
    /// a year, the worst cell's then under the 20 µm a year the old test
    /// on the step's size allowed).
    fn tolerances(&self) -> Vec<i64> {
        self.net
            .area_m2
            .iter()
            .map(|&a| a / 1_000_000 * 200 * VS)
            .collect()
    }

    /// [`Globe::newton`] by the stress–velocity Newton method (Rudi, Shih
    /// and Stadler 2020, Algorithm 1; [`dual_tangent`]): each link's force
    /// is an unknown beside the velocities, zero at first (the first step
    /// is Picard's). Each step solves the velocities' system, whose links'
    /// matrices carry those forces in place of the slip's direction; the
    /// exact line search of the old method then gives its length `α`, and
    /// each link's force moves by `α` toward its linearized value, its
    /// force at the velocities plus its matrix times the whole step (their
    /// eq. 19, "SU"). The energy, its gradient and the line search are the
    /// law's own. Only Newton's own decrement says the balance is found:
    /// when the step's decrement is small, the next step's forces are set
    /// to those of the velocities (its matrix is then Newton's tangent),
    /// and its decrement decides.
    fn newton_pd(&mut self, k: &Coeffs, vref: i64, rows: &[Row], log: &mut Log) {
        const ONE: i64 = 1 << 20;
        let n = self.net.len();
        let m = self.net.links.len();
        let mut tan = Tangents::new(n, m, true);
        tan.picard = false;
        let mut v = self.v.clone();
        let tol = self.tolerances();
        let along = |g: &[[i64; 2]], d: &[[i64; 2]]| -> i128 {
            par::sum(n, |i| {
                i128::from(g[i][0]) * i128::from(d[i][0])
                    + i128::from(g[i][1]) * i128::from(d[i][1])
            })
        };
        let mut confirm = false;
        log.converged = false;
        for it in 0..NEWTON_MAX {
            log.picard = it + 1;
            tan.reset = confirm;
            let (_, g) = self.eval(k, vref, rows, &v, Some(&mut tan));
            let pre = Fine::new(self, &tan, rows);
            let worst = (0..n)
                .map(|i| {
                    let e = i128::from(g[i][0].abs().max(g[i][1].abs()));
                    e * 1000 / i128::from(tol[i]).max(1)
                })
                .max()
                .unwrap_or(0);
            log.residual = worst.min(i128::from(i64::MAX)) as i64;
            if it == 0 {
                log.residual0 = log.residual;
            }
            if worst == 0 {
                log.converged = true;
                break;
            }
            let top = g
                .iter()
                .flatten()
                .map(|x| x.unsigned_abs())
                .max()
                .unwrap_or(0);
            let sh = 52_u32.saturating_sub(64 - top.leading_zeros()).min(24);
            let r: Vec<[i64; 2]> = g.iter().map(|w| [-w[0] << sh, -w[1] << sh]).collect();
            let (mut d, its, end) = Self::cg(&pre, &r, 50_000, super::CG_MAX);
            log.cg += its;
            match end {
                CgEnd::Noise => log.cg_noise += 1,
                CgEnd::Cap => log.cg_cap += 1,
                CgEnd::Met | CgEnd::Flat => {}
            }
            if along(&g, &d) >= 0 {
                d = pre.vcycle(&r);
                if along(&g, &d) >= 0 {
                    break;
                }
            }
            let s0 = along(&g, &d) >> sh;
            let enough = (0..n)
                .map(|i| {
                    let own = i128::from(tan.cell[i][0].max(tan.cell[i][1])).max(1);
                    own * i128::from(SETTLED_UM * VS / 4).pow(2) / 2
                })
                .fold(0_i128, i128::saturating_add);
            if -s0 <= 2 * enough {
                if confirm {
                    log.converged = true;
                    break;
                }
                confirm = true;
            } else {
                confirm = false;
            }
            let (lo, tv) = self.search(k, vref, rows, &v, &d, sh, s0);
            if lo == 0 {
                break;
            }
            if lo < ONE / 2 {
                log.cut += 1;
            }
            // The forces' update (SU): toward the force at `v` plus the
            // link's matrix times the whole step, by the step's length.
            let (link, force) = (&tan.link, &tan.force);
            par::for_each(&mut tan.dual, |l, dual| {
                let (pn, ps) = rows[l].at(&d);
                let [a, b, c] = link[l].map(i128::from);
                let (pn, ps) = (i128::from(pn), i128::from(ps));
                let lin = [(a * pn + c * ps) >> sh, (c * pn + b * ps) >> sh];
                for e in 0..2 {
                    let target = i128::from(force[l][e]) + lin[e];
                    let now = i128::from(dual[e]);
                    let next = now + (((target - now) * i128::from(lo)) >> 20);
                    dual[e] = next.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
                }
            });
            v = tv;
        }
        self.v = v;
    }

    /// [`Globe::newton`] by step 2b's method: Picard's steps, then Newton's
    /// with a tangent blended with the secant.
    fn newton_blend(&mut self, k: &Coeffs, vref: i64, rows: &[Row], log: &mut Log) {
        /// The line search's unit step, in its fixed point.
        const ONE: i64 = 1 << 20;
        let n = self.net.len();
        let m = self.net.links.len();
        let mut tan = Tangents::new(n, m, false);
        let mut v = self.v.clone();
        let tol = self.tolerances();
        let along = |g: &[[i64; 2]], d: &[[i64; 2]]| -> i128 {
            par::sum(n, |i| {
                i128::from(g[i][0]) * i128::from(d[i][0])
                    + i128::from(g[i][1]) * i128::from(d[i][1])
            })
        };
        // Picard's (Kačanov's) secant steps first, Newton's after two full
        // ones (as the square's); only Newton's decrement says the balance
        // is found (the secant is stiffer than the tangent along a band
        // that slips: its decrement reads less than the energy left), so a
        // small Picard decrement calls a Newton step to confirm it.
        let (mut full, mut blend) = (0, 0_i64);
        log.converged = false;
        for it in 0..NEWTON_MAX {
            log.picard = it + 1;
            if blend == 0 && full >= 2 {
                blend = PPM_64;
            }
            tan.picard = blend == 0;
            tan.blend = blend;
            let (_, g) = self.eval(k, vref, rows, &v, Some(&mut tan));
            let pre = Fine::new(self, &tan, rows);
            // The worst cell's force over its tolerance (the drag of 0.2 mm
            // a year), ‰: read, not a test of the end (a stiff link rounds
            // to more than that; a slow motion of many cells is wrong long
            // before any cell shows it).
            let worst = (0..n)
                .map(|i| {
                    let e = i128::from(g[i][0].abs().max(g[i][1].abs()));
                    e * 1000 / i128::from(tol[i]).max(1)
                })
                .max()
                .unwrap_or(0);
            log.residual = worst.min(i128::from(i64::MAX)) as i64;
            if worst == 0 {
                log.converged = true;
                break;
            }
            // The step is solved in a finer fixed point than the cells'
            // velocities: the residual raised by 2^sh, so that the largest
            // force stays under 2^52 (the products fit their 64 bits), and
            // the step comes back in 2^-sh quanta. In whole quanta, near the
            // balance the preconditioner's output kept one or two digits
            // and the solve stalled in its own rounding.
            let top = g
                .iter()
                .flatten()
                .map(|x| x.unsigned_abs())
                .max()
                .unwrap_or(0);
            let sh = 52_u32.saturating_sub(64 - top.leading_zeros()).min(24);
            let r: Vec<[i64; 2]> = g.iter().map(|w| [-w[0] << sh, -w[1] << sh]).collect();
            let (mut d, its, end) = Self::cg(&pre, &r, 50_000, super::CG_MAX);
            log.cg += its;
            match end {
                CgEnd::Noise => log.cg_noise += 1,
                CgEnd::Cap => log.cg_cap += 1,
                CgEnd::Met | CgEnd::Flat => {}
            }
            if along(&g, &d) >= 0 {
                // No step from the solve: the preconditioner's own (a
                // descent, since it is positive).
                d = pre.vcycle(&r);
                if along(&g, &d) >= 0 {
                    break;
                }
            }
            let s0 = along(&g, &d) >> sh;
            // The Newton decrement: −gᵀd estimates twice the energy left to
            // gain (Boyd and Vandenberghe 2004, § 9.5.1). Done when that is
            // under what every cell off by a quarter of [`SETTLED_UM`]
            // against its own drag would leave (the root mean square error
            // 5 µm a year, the worst cell's then under the 20 µm a year the
            // old test on the step's size allowed).
            let enough = (0..n)
                .map(|i| {
                    let own = i128::from(tan.cell[i][0].max(tan.cell[i][1])).max(1);
                    own * i128::from(SETTLED_UM * VS / 4).pow(2) / 2
                })
                .fold(0_i128, i128::saturating_add);
            if -s0 <= 2 * enough {
                if blend == PPM_64 {
                    log.converged = true;
                    break;
                }
                blend = PPM_64;
            }
            let (lo, tv) = self.search(k, vref, rows, &v, &d, sh, s0);
            if lo == 0 {
                // The energy goes up at once: nothing left to gain.
                break;
            }
            full = if lo >= ONE { full + 1 } else { 0 };
            if !tan.picard && lo < ONE / 2 {
                log.cut += 1;
            }
            if !tan.picard && lo < ONE / 2 {
                // A Newton step cut to less than half: the tangent's share
                // a quarter (Picard's again under a 256th).
                blend = if blend / 4 < PPM_64 / 256 {
                    0
                } else {
                    blend / 4
                };
            } else if !tan.picard && lo >= ONE {
                blend = (blend * 4).min(PPM_64);
            }
            v = tv;
        }
        self.v = v;
    }

    /// The exact line search of [`Globe::newton`] along `d` (in 2^-`sh`
    /// quanta) from `v`, whose slope at 0 is `s0`: the step's length
    /// (`1 << 20` is the whole step; 0: the energy goes up at once) and
    /// the velocities there.
    #[allow(clippy::too_many_arguments, reason = "the step's inputs, one by one")]
    fn search(
        &self,
        k: &Coeffs,
        vref: i64,
        rows: &[Row],
        v: &[[i64; 2]],
        d: &[[i64; 2]],
        sh: u32,
        s0: i128,
    ) -> (i64, Vec<[i64; 2]>) {
        /// The line search's unit step, in its fixed point.
        const ONE: i64 = 1 << 20;
        let n = v.len();
        let along = |g: &[[i64; 2]], d: &[[i64; 2]]| -> i128 {
            par::sum(n, |i| {
                i128::from(g[i][0]) * i128::from(d[i][0])
                    + i128::from(g[i][1]) * i128::from(d[i][1])
            })
        };
        let mut tv = v.to_vec();
        let slope = |a: i64, tv: &mut Vec<[i64; 2]>| -> i128 {
            par::for_each(tv, |i, t| {
                for c in 0..2 {
                    t[c] = v[i][c] + ((i128::from(d[i][c]) * i128::from(a)) >> (20 + sh)) as i64;
                }
            });
            let (_, g1) = self.eval(k, vref, rows, tv, None);
            along(&g1, d) >> sh
        };
        // The slope is close enough to zero when under a tenth of the
        // start's (a strong Wolfe condition, c₂ = 0.1; Nocedal and
        // Wright 2006, § 3.1); a looser one (½) halves the error of a
        // quadratic at each step.
        let flat = |x: i128| x.abs() <= s0.abs() / 10;
        // Bracket the minimum along d: φ'(lo) ≤ 0 < φ'(hi) (hi = 0:
        // none found above lo); the convex φ' rises along the line.
        let (mut lo, mut s_lo, mut hi, mut s_hi) = (0_i64, s0, 0_i64, 0_i128);
        let s1 = slope(ONE, &mut tv);
        if s1 <= 0 {
            (lo, s_lo) = (ONE, s1);
            let mut a = 2 * ONE;
            while !flat(s_lo) && a <= 64 * ONE {
                let sa = slope(a, &mut tv);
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
                let sa = slope(a, &mut tv);
                if sa <= 0 {
                    (lo, s_lo) = (a, sa);
                    break;
                }
                (hi, s_hi) = (a, sa);
                a /= 2;
            }
        }
        // Then the root of φ' inside the bracket by regula falsi
        // (Illinois: an end kept twice has its slope halved), each
        // guess kept a sixteenth of the bracket from its ends.
        let mut cuts = 0;
        let mut kept = 0_i32;
        while hi > 0 && !flat(s_lo) && cuts < 8 {
            let w = hi - lo;
            if w < 2 {
                break;
            }
            let guess = i128::from(lo) + i128::from(w) * (-s_lo) / (s_hi - s_lo).max(1);
            let a = (guess as i64).clamp(lo + (w / 16).max(1), hi - (w / 16).max(1));
            let sa = slope(a, &mut tv);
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
        for i in 0..n {
            for c in 0..2 {
                tv[i][c] = v[i][c] + ((i128::from(d[i][c]) * i128::from(lo)) >> (20 + sh)) as i64;
            }
        }
        (lo, tv)
    }

    /// An evaluation: the balance on every cell, the turns read through
    /// the links that joined plates at the step before; a link that
    /// yields now stops lending its slip to its cells' turns, and the
    /// balance is found again (at most three times) until no more do.
    /// Each link's mode and slip.
    pub(crate) fn evaluate(&mut self, k: &Coeffs, log: &mut Log) -> (Vec<Mode>, Vec<[i64; 2]>) {
        let m = self.net.links.len();
        let mut through: Vec<bool> = (0..m).map(|l| self.joined(l)).collect();
        let all = vec![true; m];
        let mut out = (Vec::new(), Vec::new());
        for pass in 0..3 {
            let spins = self.spins(&through);
            let rows = self.rows(&spins, &all);
            self.balance(k, &rows, log);
            out = self.modes(k, &rows, &all);
            let mut more = false;
            for l in 0..m {
                if through[l] && out.0[l] != Mode::Holds {
                    through[l] = false;
                    more = true;
                }
            }
            if !more || !self.turns || pass == 2 {
                break;
            }
        }
        out
    }

    /// Each link's mode and deformation (µm a year × VS) at the cells'
    /// velocities, for the links `which` asks (the others hold, still).
    pub(crate) fn modes(
        &self,
        k: &Coeffs,
        rows: &[Row],
        which: &[bool],
    ) -> (Vec<Mode>, Vec<[i64; 2]>) {
        let m = self.net.links.len();
        par::map(m, |l| {
            if !which[l] {
                return (Mode::Holds, [0; 2]);
            }
            let (dn, ds) = rows[l].at(&self.v);
            let (md, _) = self.classify(&k.st[l], k.kl[l], dn, ds);
            (md, [dn, ds])
        })
        .into_iter()
        .unzip()
    }
}

#[cfg(test)]
mod study;
#[cfg(test)]
mod tests;
