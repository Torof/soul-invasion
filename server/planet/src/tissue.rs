//! The lithosphere as a tissue of linked cells: the first small test of
//! model e (study of 1 December 2026, `etude-source-erreurs-planete`).
//!
//! A flat sheet of square cells, 92 km across. Between two neighbours, a
//! link. A link holds while the force across it stays under its strength:
//! it is then a very stiff viscous sheet (as stiff as plate interiors are
//! measured to be). Beyond, it yields: it carries its strength and no
//! more, and slips or opens. The slip damages its rock, weaker the more
//! it slipped, and the damage heals slowly. Plates are read, never
//! written: the clusters of cells whose links hold. Matter moves from
//! cell to cell by flux: what leaves one cell enters its neighbour, so
//! area and crust are kept to the unit, with a ledger of what the trench
//! took, what openings made and what convergence piled up.
//!
//! The forces are the rigid model's laws (`history::rigid::forces`),
//! applied per cell and per link: the slab's pull and its brakes at the
//! trench, the ridge's push as the gradient of the lithosphere's weight,
//! the mantle's drag under each cell (more under continents, growing with
//! speed), and the fault law (Coulomb friction over the brittle depth) as
//! the links' strength.
//!
//! Integers only (D24). A probe: not plugged into the planet's history.

use std::collections::HashMap;

use crate::history::rigid_laws::{
    BEND_AT_UM, BEND_SHARE, CRUST_M, FAULT_FRICTION, FLAT_MY, MANTLE_K, MECHANICAL_C,
    SLAB_DRAIN_UM, TOROIDAL_KM, drag_of, erfinv_micro, into_slab_km, melt_m, plate_m, ridge_kg_m,
    shear_kg_m, slab_full, slab_kg_m, slab_net,
};
use crate::history::{CONTINENT, CONTINENT_THICK, OCEAN, SLAB_FULL_KM, Settings};

pub mod bench;
pub mod channel;
pub mod ductile;
pub mod globe;
pub mod hybrid;

/// A cell's side, km and m, and its area, km² and m².
pub const CELL_KM: i64 = 92;
const CELL_M: i64 = CELL_KM * 1000;
const CELL_KM2: i64 = CELL_KM * CELL_KM;
/// A cell's area, m².
pub const CELL_M2: i64 = CELL_M * CELL_M;
/// Damage is counted in ten-thousandths: this much is full damage.
pub const DAMAGE_FULL: i64 = 10_000;
/// A link whose damage passes this is a weak zone (half its weakening).
pub const WEAK: i64 = DAMAGE_FULL / 2;
/// Velocities are solved in this fraction of a µm a year.
pub const VS: i64 = 1024;
/// Fixed point of the solver's step lengths.
const FP: u32 = 24;
/// At most this many Newton steps of the balance, and conjugate-gradient
/// steps per Newton step.
const NEWTON_MAX: usize = 40;
/// The balance is found when a step moves no cell by more than this,
/// µm a year (the cells' rounding of a stiff link's force is far less).
const SETTLED_UM: i64 = 20;
const CG_MAX: usize = 400;
/// A cell is continental when its continental crust is at least half a
/// continent's thickness, m.
const CONTINENT_HALF_M: i64 = CONTINENT_THICK as i64 * 50;
/// A µm a year, in m/s, × 10²⁷ (a Julian year, 31,557,600 s): to turn
/// a viscosity into the forces' units.
const UM_YEAR_MS_E27: i128 = 31_688_087_814_029;
/// Gravity, m/s², times the m in a km.
const G_M_KM: i128 = 9_810;
/// Strain rate past which a cell counts as deforming, by its velocity
/// jump across one link, µm a year: 10⁻⁸ a year (Gordon 1998: the
/// highest rates of diffuse boundaries, 25 times the bound of stable
/// interiors) over 92 km.
pub const DEFORMING_UM: i64 = 920;

/// The physics of the tissue and the scene it is set in.
#[derive(Debug, Clone, Copy)]
pub struct Setup {
    /// Columns (west to east) and rows (north to south, wrapping).
    pub cols: usize,
    /// See [`Setup::cols`].
    pub rows: usize,
    /// The continent: columns `[0]..[1]`, rows `[2]..[3]`.
    pub continent: [usize; 4],
    /// The ocean floor's age at the start, My.
    pub floor_my: i64,
    /// Friction of intact and of fully damaged rock, ‰.
    pub mu_intact: i64,
    /// See [`Setup::mu_intact`].
    pub mu_damaged: i64,
    /// Plastic strain that damages a rock fully, ‰.
    pub strain_full: i64,
    /// Damage heals by e in this time, My.
    pub heal_my: i64,
    /// A holding link's depth-integrated viscosity, 10²⁷ Pa s m.
    pub stiff: i64,
    /// Each cell's strength varies by up to this much, ‰.
    pub noise: i64,
    /// The noise's seed.
    pub seed: u64,
    /// The slab coupled (step 1): its sinking an unknown of the balance,
    /// its hinge free to roll back against the mantle around the slab
    /// ([`Tissue::slab_rows`]); else the first test's slab, a fixed pull
    /// on the trench's cells.
    pub coupled: bool,
    /// The ductile layer under the brittle one adds to a link's strength
    /// (step 1, [`ductile`]).
    pub ductile: bool,
    /// A yielding link's viscous part: it carries its strength and this
    /// much more per mm a year of slip over this speed, mm a year (step 1:
    /// 3 % at 30 mm a year at 1,000); 0 for the first test's part, 64 ppm
    /// of a holding link's stiffness whatever its strength.
    pub viscous_mm: i64,
    /// The east edge welded to a still plate (the first test's scene);
    /// else free, a ridge that opens as the sheet leaves it (Schellart et
    /// al. 2010's free sinking plate).
    pub held_east: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            cols: 50,
            rows: 50,
            continent: [32, 50, 15, 35],
            floor_my: 80,
            mu_intact: 100,
            mu_damaged: 30,
            strain_full: 1_000,
            heal_my: 100,
            stiff: 500,
            noise: 50,
            seed: 1,
            coupled: true,
            ductile: true,
            viscous_mm: 1_000,
            held_east: true,
        }
    }
}

impl Setup {
    /// The first test's laws (1 December 2026): the fixed slab, the brittle
    /// layer alone, the viscous part of 64 ppm of a holding link.
    pub fn first_test() -> Self {
        Self {
            coupled: false,
            ductile: false,
            viscous_mm: 0,
            ..Self::default()
        }
    }
}

/// What drives the sheet at a step: the slab on the west edge, pulling
/// at an angle from due west (degrees, toward the south), or gone.
#[derive(Debug, Clone, Copy)]
pub struct Drive {
    /// Whether a slab hangs at the trench.
    pub pull: bool,
    /// The pull's angle from due west, degrees toward the south.
    pub angle_deg: i64,
}

/// What a link does: holds, or yields by opening, sliding or closing
/// (sliding when its motion is within 20° of its line, Bird 2003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// It holds.
    Holds,
    /// It yields and opens.
    Opens,
    /// It yields and slides.
    Slides,
    /// It yields and closes.
    Closes,
}

/// The numbers of a step.
#[derive(Debug, Clone, Default)]
pub struct Log {
    /// The time at the end of the step, and its length, thousands of years.
    pub t_kyr: i64,
    /// See [`Log::t_kyr`].
    pub dt_kyr: i64,
    /// Rounds of the links' state, and conjugate-gradient steps in all.
    pub picard: usize,
    /// Newton steps (the evaluation's) whose line search cut them to
    /// less than half.
    pub cut: usize,
    /// See [`Log::picard`].
    pub cg: usize,
    /// Links that yield.
    pub yielding: usize,
    /// Cells touching a yielding link, and cells whose velocity jumps
    /// past [`DEFORMING_UM`] across a link.
    pub deforming: usize,
    /// See [`Log::deforming`].
    pub fast: usize,
    /// Runs of side-by-side yielding links: the widest, how many are wider
    /// than 3, and the links in runs of 1 or 2.
    pub widest: usize,
    /// See [`Log::widest`].
    pub wide_runs: usize,
    /// See [`Log::widest`].
    pub narrow_links: usize,
    /// Plates: clusters of at least 25 cells whose links hold and are not
    /// weak; and all clusters.
    pub plates: usize,
    /// See [`Log::plates`].
    pub clusters: usize,
    /// The fastest cell, µm a year.
    pub vmax: i64,
    /// Whether the last balance (an evaluation on the planet's grid)
    /// met its tolerance, and its worst cell's force over its tolerance,
    /// ‰.
    pub converged: bool,
    /// See [`Log::converged`].
    pub residual: i64,
    /// The worst cell's force over its tolerance, ‰, at the evaluation's
    /// first Newton step (where it starts from).
    pub residual0: i64,
    /// The evaluation's conjugate-gradient solves stopped at their
    /// rounding's noise, and at their cap of steps.
    pub cg_noise: usize,
    /// See [`Log::cg_noise`].
    pub cg_cap: usize,
    /// Ledgers that must be zero: area, ocean crust, continental crust.
    pub area_err: i128,
    /// See [`Log::area_err`].
    pub ocean_err: i128,
    /// See [`Log::area_err`].
    pub cont_err: i128,
}

/// The sheet.
#[derive(Debug, Clone)]
pub struct Tissue {
    /// The physics and the scene.
    pub setup: Setup,
    /// Each cell's sheet area, m², ocean crust and continental crust, m³,
    /// age × area, thousands of years × m², damage × area.
    pub area: Vec<i64>,
    /// See [`Tissue::area`].
    pub ocean: Vec<i64>,
    /// See [`Tissue::area`].
    pub cont: Vec<i64>,
    /// See [`Tissue::area`].
    pub agem: Vec<i64>,
    /// See [`Tissue::area`].
    pub dmg: Vec<i64>,
    /// Each cell's strength, ‰ of the law's.
    noise: Vec<i64>,
    /// Each cell's velocity, µm a year × [`VS`].
    vx: Vec<i64>,
    vy: Vec<i64>,
    /// What each link does.
    pub mode_x: Vec<Mode>,
    /// See [`Tissue::mode_x`].
    pub mode_y: Vec<Mode>,
    /// Time, thousands of years.
    pub t_kyr: i64,
    /// Ledgers: area gone down the trench, made at openings, piled by
    /// convergence (m²); ocean crust gone down and made, continental crust
    /// gone down (m³); and the totals at the start.
    pub ledger: Ledger,
    /// Where a slab pulls, each row's hinge velocity at the end of the
    /// step, µm a year (east and south; east is the trench rolling back
    /// into the plate); none while no slab pulls.
    pub hinge: Vec<[i64; 2]>,
    /// The ductile layer's columns ([`ductile`]).
    columns: ductile::Columns,
    /// The laws' constants, in the forces' units.
    k: i64,
    full: i64,
    whole: i64,
    erfinv: i64,
    v0: i64,
}

/// What came in and went out of the sheet.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ledger {
    /// Area gone down the trench, m².
    pub area_out: i128,
    /// Area of new floor made where the sheet opened, m².
    pub area_new: i128,
    /// Area lost to convergence (the crust thickened in place), m².
    pub area_short: i128,
    /// Ocean crust gone down the trench and made, m³.
    pub ocean_out: i128,
    /// See [`Ledger::ocean_out`].
    pub ocean_new: i128,
    /// Continental crust gone down the trench, m³.
    pub cont_out: i128,
    /// The totals at the start.
    pub area0: i128,
    /// See [`Ledger::area0`].
    pub ocean0: i128,
    /// See [`Ledger::area0`].
    pub cont0: i128,
}

/// `minmod` of two slopes.
fn minmod(a: i64, b: i64) -> i64 {
    if (a > 0) != (b > 0) || a == 0 || b == 0 {
        0
    } else if a.abs() < b.abs() {
        a
    } else {
        b
    }
}

/// A link's strength by its mode, in the forces' units for one link:
/// against opening, closing and sliding.
#[derive(Debug, Clone, Copy, Default)]
pub struct Strength {
    /// Against opening (normal faulting).
    pub open: i64,
    /// Against closing (thrust faulting).
    pub close: i64,
    /// Against sliding (a vertical fault).
    pub slide: i64,
}

/// Coulomb's law in Anderson's three regimes, for a friction `mu` ppm:
/// the differential stress at failure over the vertical stress, ppm, for
/// normal faulting (σ₁ vertical), thrusting (σ₃ vertical), and the shear
/// on a vertical plane (σ₂ vertical). σ₁/σ₃ = (√(1+μ²) + μ)² for a fault
/// without cohesion (Jaeger and Cook; Sibson 1974).
pub fn anderson(mu: i64) -> (i64, i64, i64) {
    let one = 1_000_000_i128;
    let m = i128::from(mu);
    let s = (one * one + m * m).cast_unsigned().isqrt().cast_signed();
    let q = (s + m) * (s + m) / one;
    let open = one - one * one / q;
    let close = q - one;
    (open as i64, close as i64, mu)
}

/// A link's response to a velocity jump across it (VS units: `dn`
/// opening, `ds` sliding): its dissipation (E units), its force × VS
/// (opening, sliding), whether it yields, and its tangent (force per µm a
/// year: opening, sliding, cross).
#[derive(Debug, Clone, Copy)]
pub struct Response {
    /// Dissipation, force × µm a year × VS².
    pub energy: i128,
    /// Force × VS across the link (positive opens) and along it.
    pub fo: i64,
    /// See [`Response::fo`].
    pub fs: i64,
    /// Whether the force reached the link's strength.
    pub yields: bool,
    /// The tangent: opening, sliding, cross.
    pub t: [i64; 3],
    /// The secant: the force over the jump, each way (Picard's matrix).
    pub secant: [i64; 3],
}

/// A link's law (associated plasticity): it holds as a stiff viscous
/// sheet, `k` against sliding and `k (S_open / S_slide)²` against opening
/// (a thin viscous sheet is some 4 times stiffer stretched than sheared:
/// the ratio here is 3.3 to 4.9), until its force reaches the ellipse of
/// its strengths, `(f_open / S_open)² + (f_slide / S_slide)² = 1`; beyond,
/// the force stays on the ellipse, where the dissipation
/// `√((S_o Δv_o)² + (S_s Δv_s)²)` puts it (the normal to the yield surface). Its energy is
/// that dissipation, quadratic under the strength (a Huber function of
/// it): convex, so the balance has one solution.
pub fn respond(k: i64, st: &Strength, dn: i64, ds: i64, vref: i64) -> Response {
    let so = if dn > 0 { st.open } else { st.close };
    if so <= 0 || st.slide <= 0 {
        return Response {
            energy: 0,
            fo: 0,
            fs: 0,
            yields: dn != 0 || ds != 0,
            t: [0; 3],
            secant: [0; 3],
        };
    }
    let (an, at) = (
        i128::from(so) * i128::from(so),
        i128::from(st.slide) * i128::from(st.slide),
    );
    let (n, s, kk, vs) = (
        i128::from(dn),
        i128::from(ds),
        i128::from(k),
        i128::from(VS),
    );
    let norm = hypot(i128::from(so) * n, i128::from(st.slide) * s);
    if kk * norm <= at * vs {
        let kn = kk * an / at;
        return Response {
            energy: i128::midpoint(kn * n * n, kk * s * s),
            fo: (kn * n) as i64,
            fs: (kk * s) as i64,
            yields: false,
            t: [kn as i64, k, 0],
            secant: [kn as i64, k, 0],
        };
    }
    // Past its strength: the force on the ellipse, plus a viscous part
    // that grows with the slip past the yield (viscoplastic
    // regularisation).
    let n0 = at * vs / kk;
    let excess = norm - n0;
    let (un, us) = (an * n / norm, at * s / norm);
    if vref > 0 {
        // Step 1: the part is `slip / vref` of the strength, whatever the
        // strength: H'(N) = 1 + (N − N₀) / (S vref), N in strength ×
        // velocity, S the strength against opening (or closing): opening
        // or closing, the slip over `vref`; sliding, less (S_slide / S of
        // it: rock is weaker sliding than closing or opening).
        let c = i128::from(so) * i128::from(vref) * vs;
        let hp = 1_000_000 + excess * 1_000_000 / c;
        let soft = |x: i128| x * hp / 1_000_000;
        let visc = |a: i128, b: i128| vs * a * b / c;
        return Response {
            energy: vs * norm - vs * n0 / 2 + (vs * excess * 1024 / c) * excess / 2048,
            fo: soft(vs * un) as i64,
            fs: soft(vs * us) as i64,
            yields: true,
            t: [
                (visc(un, un) + soft(vs * (an - un * un) / norm)) as i64,
                (visc(us, us) + soft(vs * (at - us * us) / norm)) as i64,
                (visc(un, us) - soft(vs * un * us / norm)) as i64,
            ],
            secant: [soft(vs * an / norm) as i64, soft(vs * at / norm) as i64, 0],
        };
    }
    // The first test's: `FLOW` ppm of the holding stiffness.
    let rho = FLOW;
    let hp = 1_000_000 + rho * excess / n0.max(1); // H'(N), ppm
    let soft = |x: i128| x * hp / 1_000_000;
    Response {
        energy: vs * norm - vs * n0 / 2 + vs * rho * excess / 1_000_000 * excess / (2 * n0.max(1)),
        fo: soft(vs * un) as i64,
        fs: soft(vs * us) as i64,
        yields: true,
        t: [
            (vs * rho * un / 1_000_000 * un / n0.max(1) + soft(vs * (an - un * un) / norm)) as i64,
            (vs * rho * us / 1_000_000 * us / n0.max(1) + soft(vs * (at - us * us) / norm)) as i64,
            (vs * rho * un / 1_000_000 * us / n0.max(1) - soft(vs * un * us / norm)) as i64,
        ],
        secant: [soft(vs * an / norm) as i64, soft(vs * at / norm) as i64, 0],
    }
}

/// `√(a² + b²)` without overflow (shifted down past 62 bits).
fn hypot(a: i128, b: i128) -> i128 {
    let m = a.abs().max(b.abs());
    let sh = (128 - m.leading_zeros()).saturating_sub(62);
    let (a, b) = (a >> sh, b >> sh);
    (a * a + b * b).cast_unsigned().isqrt().cast_signed() << sh
}

/// A yielding link's tangent in the stress–velocity Newton method (Rudi,
/// Shih and Stadler 2020, G³ 21 e2020GC009059, § 4.2–4.3, eqs. 19–22 and
/// Algorithm 1; a primal–dual Newton after Chan, Golub and Mulet 1999,
/// and Hintermüller and Stadler 2006): `None` while the link holds (its
/// tangent is then exact and linear).
///
/// A yielding link's energy is `H(N)`, `N = |A Δv|`, `A = diag(S_o, S_s)`;
/// its force `A H'(N) q`, `q = A Δv / N`. Newton's tangent is
/// `A (H'/N) (I − ψ q qᵀ) A`, `ψ = 1 − N H''/H'`: across the slip, the
/// curvature `H'/N` holds only while the slip keeps its direction, and
/// Newton's model is cut short wherever the direction turns. The method
/// carries the link's force as its own unknown `dual` (force × VS,
/// opening and sliding, as [`Response::fo`]) and puts it in one factor of
/// the term in place of the velocity's direction: `ψ q qᵀ` becomes
/// `sym(q aᵀ)`, `a = ψ A⁻¹ dual / H'`, scaled back to `|a| ≤ 1` (their
/// eqs. 21–22, `τ / max(1, τ_II / τ_y)`; here the bound that keeps the
/// tangent positive whatever the viscous part). At `dual = 0` it is
/// Picard's secant; at the force of the current velocities, Newton's
/// own tangent. The law is unchanged: only the step's matrix is.
pub(crate) fn dual_tangent(
    k: i64,
    st: &Strength,
    dn: i64,
    ds: i64,
    vref: i64,
    dual: [i64; 2],
) -> Option<[i64; 3]> {
    const PPM: i128 = 1_000_000;
    let so = if dn > 0 { st.open } else { st.close };
    if so <= 0 || st.slide <= 0 {
        return None;
    }
    let (so, ss) = (i128::from(so), i128::from(st.slide));
    let (an, at) = (so * so, ss * ss);
    let (n, s, kk, vs) = (
        i128::from(dn),
        i128::from(ds),
        i128::from(k),
        i128::from(VS),
    );
    let norm = hypot(so * n, ss * s);
    if kk * norm <= at * vs {
        return None;
    }
    let n0 = at * vs / kk;
    let excess = norm - n0;
    let (un, us) = (an * n / norm, at * s / norm);
    // H'(N) over VS, ppm, and ψ, ppm (the law's own, as in `respond`).
    let (hp, psi) = if vref > 0 {
        let c = so * i128::from(vref) * vs;
        (
            PPM + excess * PPM / c,
            ((c - n0) * PPM / (c + excess)).clamp(0, PPM),
        )
    } else {
        let hp = PPM + FLOW * excess / n0.max(1);
        (
            hp,
            (PPM - norm * FLOW * PPM / (n0.max(1) * hp)).clamp(0, PPM),
        )
    };
    // a, carried as A a (the units of `un` and `us`).
    let h = vs * hp;
    let mut r = [psi * i128::from(dual[0]) / h, psi * i128::from(dual[1]) / h];
    // |a| ≤ 1: |A⁻¹ r| ≤ 1, i.e. hypot(r_o S_s, r_s S_o) ≤ S_o S_s.
    let m = hypot(r[0] * ss, r[1] * so);
    let lim = so * ss;
    if m > lim {
        let f = ratio_fp(lim, m);
        r = r.map(|x| (x * f) >> FP);
    }
    let soft = |x: i128| x * hp / PPM;
    Some([
        soft(vs * (an - r[0] * un) / norm) as i64,
        soft(vs * (at - r[1] * us) / norm) as i64,
        (-soft(vs * (r[0] * us + r[1] * un) / (2 * norm))) as i64,
    ])
}

/// A yielding link carries its strength and, beyond, a viscous part:
/// this much of a holding link's stiffness, ppm: the band flows as the
/// asthenosphere under it does (the drag law's 3 × 10²⁰ Pa s, over
/// 100 km of lithosphere). It makes the balance
/// unique where many links are nearly as weak, and Newton's method well
/// posed (viscoplastic regularisation, Duretz et al. 2019).
const FLOW: i128 = 64;
/// A link at its strength that slips slower than this, µm a year, is
/// counted as holding (at its limit, it moves less than 10 km in 50 My).
pub const MOVING_UM: i64 = 200;

/// A yielding link's slip is carried by a shear zone this wide inside
/// its cell, km: mantle shear zones are kilometres wide (Vauchez,
/// Tommasi and Mainprice 2012), not the cell's 92 km.
const ZONE_KM: i64 = 5;

/// `a / b` in fixed point ([`FP`]), without overflow.
fn ratio_fp(a: i128, b: i128) -> i128 {
    if a.abs() < (1_i128 << (126 - FP)) {
        (a << FP) / b.max(1)
    } else {
        a / (b >> FP).max(1)
    }
}

/// The forces of a step: on each cell (force × VS), the drag of each
/// cell, the brake of each row's trench cell, the links' strengths.
struct Coeffs {
    bx: Vec<i64>,
    by: Vec<i64>,
    drag0: Vec<i64>,
    brake: Vec<i64>,
    vref: i64,
    sx: Vec<Strength>,
    sy: Vec<Strength>,
    /// Each row's slab: its pull (force: east, south), its brakes on the
    /// sinking (Stokes and bending), the mantle's on its hinge.
    slab: Vec<SlabRow>,
}

/// The ductile parts of a step's links already summed, by their walls'
/// columns, friction and slip.
type Memo = HashMap<(usize, usize, i64, i64), [i64; 3]>;

/// A row's slab on the square ([`Tissue::slab_rows`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct SlabRow {
    /// The pull, forces' units (east, south).
    pub pull: [i64; 2],
    /// The brakes on its sinking, forces' units per µm a year: Stokes and
    /// the plate's bending.
    pub sink: i64,
    /// The mantle's brake on its hinge's motion (the flow around the
    /// slab's edges), forces' units per µm a year.
    pub hinge: i64,
}

/// The tangents at a point of the balance: each cell's own block, each
/// east and south link's (xx, yy, xy).
struct Tangents {
    picard: bool,
    cell: Vec<[i64; 3]>,
    x: Vec<[i64; 3]>,
    y: Vec<[i64; 3]>,
    /// Whether each east and south link holds at this point.
    holds_x: Vec<bool>,
    holds_y: Vec<bool>,
}

/// One level of the multigrid that preconditions the solve: a grid of
/// cells (rows wrapping), each cell's own 2 × 2 block and its east and
/// south links' blocks (xx, yy, xy). The level below merges 2 × 2 cells:
/// its blocks are the sums of theirs, its links the sums of the links
/// between them (the links inside a merged cell drop out: Galerkin's
/// coarse operator for velocities constant over each merged cell).
struct Level {
    cols: usize,
    rows: usize,
    cell: Vec<[i64; 3]>,
    x: Vec<[i64; 3]>,
    y: Vec<[i64; 3]>,
    /// Each cell's whole diagonal block, its determinant.
    diag: Vec<[i128; 4]>,
}

impl Level {
    fn new(
        cols: usize,
        rows: usize,
        cell: Vec<[i64; 3]>,
        x: Vec<[i64; 3]>,
        y: Vec<[i64; 3]>,
    ) -> Self {
        let n = cols * rows;
        let mut d: Vec<[i64; 3]> = cell.clone();
        for i in 0..n {
            let j = (i + cols) % n;
            for m in 0..3 {
                if i % cols + 1 < cols {
                    d[i][m] += x[i][m];
                    d[i + 1][m] += x[i][m];
                }
                if rows > 1 {
                    d[i][m] += y[i][m];
                    d[j][m] += y[i][m];
                }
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
            cols,
            rows,
            cell,
            x,
            y,
            diag,
        }
    }

    /// `A p` into `h`.
    fn apply(&self, px: &[i64], py: &[i64], hx: &mut [i64], hy: &mut [i64]) {
        let (cols, n) = (self.cols, px.len());
        for i in 0..n {
            let [a, b, c] = self.cell[i];
            hx[i] = a * px[i] + c * py[i];
            hy[i] = c * px[i] + b * py[i];
        }
        for i in 0..n {
            let mut link = |j: usize, t: [i64; 3]| {
                let [a, b, c] = t;
                let (dx, dy) = (px[j] - px[i], py[j] - py[i]);
                let fx = a * dx + c * dy;
                let fy = c * dx + b * dy;
                hx[j] += fx;
                hy[j] += fy;
                hx[i] -= fx;
                hy[i] -= fy;
            };
            if i % cols + 1 < cols {
                link(i + 1, self.x[i]);
            }
            if self.rows > 1 {
                link((i + cols) % n, self.y[i]);
            }
        }
    }

    /// The level below, or none when this one is small.
    fn coarse(&self) -> Option<Self> {
        if self.cols <= 3 || self.rows <= 3 {
            return None;
        }
        let (cc, cr) = (self.cols.div_ceil(2), self.rows.div_ceil(2));
        let m = cc * cr;
        let up = |i: usize| (i / self.cols / 2) * cc + (i % self.cols) / 2;
        let mut cell = vec![[0_i64; 3]; m];
        let mut x = vec![[0_i64; 3]; m];
        let mut y = vec![[0_i64; 3]; m];
        let n = self.cols * self.rows;
        for i in 0..n {
            let a = up(i);
            for k in 0..3 {
                cell[a][k] += self.cell[i][k];
            }
            if i % self.cols + 1 < self.cols && up(i + 1) != a {
                for k in 0..3 {
                    x[a][k] += self.x[i][k];
                }
            }
            let j = (i + self.cols) % n;
            if up(j) != a {
                // A south link: from the last fine row of a merged row (or
                // the lone row of an odd count) to the next merged row.
                for k in 0..3 {
                    y[a][k] += self.y[i][k];
                }
            }
        }
        Some(Self::new(cc, cr, cell, x, y))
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
}

/// A V-cycle: smooth, correct from the level below, smooth.
fn vcycle(levels: &[Level], rx: &[i64], ry: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let l = &levels[0];
    let n = rx.len();
    let (mut zx, mut zy) = (vec![0_i64; n], vec![0_i64; n]);
    if levels.len() == 1 {
        l.smooth(rx, ry, &mut zx, &mut zy, 40);
        return (zx, zy);
    }
    l.smooth(rx, ry, &mut zx, &mut zy, 2);
    let (mut hx, mut hy) = (vec![0_i64; n], vec![0_i64; n]);
    l.apply(&zx, &zy, &mut hx, &mut hy);
    let c = &levels[1];
    let m = c.cols * c.rows;
    let (mut cx, mut cy) = (vec![0_i64; m], vec![0_i64; m]);
    let up = |i: usize| (i / l.cols / 2) * c.cols + (i % l.cols) / 2;
    for i in 0..n {
        cx[up(i)] += rx[i] - hx[i];
        cy[up(i)] += ry[i] - hy[i];
    }
    let (ex, ey) = vcycle(&levels[1..], &cx, &cy);
    for i in 0..n {
        zx[i] += ex[up(i)];
        zy[i] += ey[up(i)];
    }
    l.smooth(rx, ry, &mut zx, &mut zy, 2);
    (zx, zy)
}

/// The laws' constants a link's strength needs ([`strength_of`]).
pub(crate) struct Laws<'a> {
    pub(crate) columns: &'a ductile::Columns,
    pub(crate) full: i64,
    pub(crate) whole: i64,
    pub(crate) erfinv: i64,
}

/// A link's strength between two cells (each continental or not, and
/// its age, My), `face_km` long: Coulomb's friction on the rock over its
/// brittle depth, μ ρ g H² / 2 (the rigid model's fault law,
/// [`shear_kg_m`], μ taken out of it), in Anderson's three regimes
/// ([`anderson`]), with a friction that falls from intact to damaged
/// with the link's `damage`, the two cells' noise (`noise2`, their sum,
/// ‰ each); and with [`Setup::ductile`], the ductile layer under it at a
/// slip of `slip_um` µm a year ([`ductile`]). `memo` keeps the ductile
/// parts already summed in a step.
#[allow(clippy::too_many_arguments, reason = "the law's inputs, one by one")]
pub(crate) fn strength_of(
    laws: &Laws<'_>,
    setup: &Setup,
    walls: [(bool, i64); 2],
    damage: i64,
    noise2: i64,
    slip_um: i64,
    memo: Option<&mut Memo>,
    face_km: i64,
) -> Strength {
    let wall = |w: (bool, i64)| if w.0 { (CONTINENT, 0) } else { (OCEAN, w.1) };
    let base = i128::from(shear_kg_m([wall(walls[0]), wall(walls[1])], laws.erfinv))
        * i128::from(1000 / FAULT_FRICTION);
    let d = i128::from(damage.min(DAMAGE_FULL));
    let (mi, md) = (i128::from(setup.mu_intact), i128::from(setup.mu_damaged));
    let mu = ((mi - (mi - md) * d / i128::from(DAMAGE_FULL)) * 1000) as i64;
    let (o, c, sl) = anderson(mu);
    let noise = i128::from(noise2) / 2;
    let duct = if setup.ductile {
        let col = |w: (bool, i64)| ductile::Columns::index(w.0, w.1);
        let (a, b) = (
            col(walls[0]).min(col(walls[1])),
            col(walls[0]).max(col(walls[1])),
        );
        let slip = slip_um.max(ductile::FLOOR_UM);
        let get = || ductile::link_kgm(laws.columns, [a, b], mu, ductile::rate_factors(slip));
        match memo {
            Some(m) => *m.entry((a, b, mu, slip)).or_insert_with(get),
            None => get(),
        }
    } else {
        [0; 3]
    };
    let to = |f: i64, d: i64| -> i64 {
        ((base * i128::from(f) / 1_000_000 + i128::from(d))
            * i128::from(laws.full)
            * i128::from(face_km)
            / i128::from(laws.whole)
            * noise
            / 1000) as i64
    };
    Strength {
        open: to(o, duct[0]),
        close: to(c, duct[1]),
        slide: to(sl, duct[2]),
    }
}

/// A cell's own terms of the balance at velocity `(x, y)` (VS units):
/// the mantle's drag `d0`, growing with speed (D v (1 + v/v₀)), and a
/// linear part `lin` (the slab's brakes on a trench cell, the weld to a
/// held edge). Its energy (E units, force × µm a year × VS²), its force
/// × VS, and its tangent (force per µm a year: xx, yy, xy).
pub(crate) fn own_terms(d0: i64, lin: i64, v0: i64, x: i64, y: i64) -> (i128, [i64; 2], [i64; 3]) {
    let (xi, yi) = (i128::from(x), i128::from(y));
    let sp = i128::from(isqrt2(x, y));
    let (d, vs, v0) = (i128::from(d0), i128::from(VS), i128::from(v0.max(1)));
    let lin = i128::from(lin);
    let energy = (d + lin) * (xi * xi + yi * yi) / 2 + d * sp * sp * sp / (3 * v0 * vs);
    let m = d + d * sp / (vs * v0) + lin; // force per µm a year along v
    let fx = (m * xi) as i64;
    let fy = (m * yi) as i64;
    let (mut hxx, mut hyy, mut hxy) = (m, m, 0_i128);
    if sp > 0 {
        let q = sp * vs * v0;
        hxx += d * xi * xi / q;
        hyy += d * yi * yi / q;
        hxy += d * xi * yi / q;
    }
    (energy, [fx, fy], [hxx as i64, hyy as i64, hxy as i64])
}

impl Tissue {
    /// A sheet of old ocean floor with its continent, at rest.
    pub fn new(setup: Setup, s: &Settings) -> Self {
        let n = setup.cols * setup.rows;
        let [c0, c1, r0, r1] = setup.continent;
        let mut t = Self {
            setup,
            area: vec![CELL_M2; n],
            ocean: vec![0; n],
            cont: vec![0; n],
            agem: vec![setup.floor_my * 1000 * CELL_M2; n],
            dmg: vec![0; n],
            noise: (0..n)
                .map(|i| {
                    let h = crate::hash(&[setup.seed, 0x7155_0e00, i as u64]);
                    1000 - setup.noise + (h % (2 * setup.noise as u64 + 1)) as i64
                })
                .collect(),
            vx: vec![0; n],
            vy: vec![0; n],
            mode_x: vec![Mode::Holds; n],
            mode_y: vec![Mode::Holds; n],
            t_kyr: 0,
            ledger: Ledger::default(),
            hinge: Vec::new(),
            columns: ductile::Columns::new(
                erfinv_micro(MECHANICAL_C * 1_000_000 / MANTLE_K),
                MANTLE_K,
            ),
            k: 0,
            full: slab_full(s),
            whole: slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0),
            erfinv: erfinv_micro(MECHANICAL_C * 1_000_000 / MANTLE_K),
            v0: s.mantle_drag_mm * 1000,
        };
        for r in 0..setup.rows {
            for c in 0..setup.cols {
                let i = r * setup.cols + c;
                if (c0..c1).contains(&c) && (r0..r1).contains(&r) {
                    t.cont[i] = i64::from(CONTINENT_THICK) * 100 * CELL_M2;
                } else {
                    t.ocean[i] = CRUST_M * CELL_M2;
                }
            }
        }
        // A holding link carries η h Δv: the depth-integrated viscosity
        // times the velocity jump, in N; the forces' unit is the drag of a
        // km² of ocean floor at a µm a year, which the slab's law fixes:
        // `full` units a km of trench weigh `whole` kg a m.
        t.k = (i128::from(setup.stiff) * UM_YEAR_MS_E27 * i128::from(t.full)
            / (i128::from(t.whole) * G_M_KM)) as i64;
        t.ledger.area0 = t.area.iter().map(|&a| i128::from(a)).sum();
        t.ledger.ocean0 = t.ocean.iter().map(|&a| i128::from(a)).sum();
        t.ledger.cont0 = t.cont.iter().map(|&a| i128::from(a)).sum();
        t
    }

    /// Whether any of step 1's laws is on (else the first test's, to the
    /// digit).
    fn step1(&self) -> bool {
        self.setup.coupled || self.setup.ductile || self.setup.viscous_mm > 0
    }

    /// A holding link's stiffness, forces' units per µm a year.
    pub fn stiffness(&self) -> i64 {
        self.k
    }

    /// A cell's velocity, µm a year.
    pub fn velocity(&self, i: usize) -> (i64, i64) {
        (self.vx[i] / VS, self.vy[i] / VS)
    }

    /// A cell's age, My, damage (of [`DAMAGE_FULL`]) and whether it is
    /// continental.
    pub fn age_my(&self, i: usize) -> i64 {
        self.agem[i] / self.area[i].max(1) / 1000
    }

    /// See [`Tissue::age_my`].
    pub fn damage(&self, i: usize) -> i64 {
        self.dmg[i] / self.area[i].max(1)
    }

    /// See [`Tissue::age_my`].
    pub fn continental(&self, i: usize) -> bool {
        self.cont[i] / self.area[i].max(1) >= CONTINENT_HALF_M
    }

    /// The cell south of `i` (rows wrap).
    fn south(&self, i: usize) -> usize {
        let n = self.setup.cols * self.setup.rows;
        (i + self.setup.cols) % n
    }

    /// The damage of a link between two cells: their mean.
    pub fn link_damage(&self, i: usize, j: usize) -> i64 {
        i64::midpoint(self.damage(i), self.damage(j))
    }

    /// A link's strength between cells `i` and `j`: Coulomb's friction
    /// on the rock over its brittle depth, μ ρ g H² / 2 (the rigid model's
    /// fault law, [`shear_kg_m`], μ taken out of it), in Anderson's three
    /// regimes ([`anderson`]), with a friction that falls from intact to
    /// damaged with the link's damage, and each cell's noise.
    pub fn strength(&self, i: usize, j: usize) -> Strength {
        self.strength_at(i, j, 0, None)
    }

    /// A link's strength at a slip of `slip_um` µm a year: the brittle
    /// layer's ([`Tissue::strength`]) and, with [`Setup::ductile`], the
    /// ductile layer's under it at that rate ([`ductile`]). `memo` keeps
    /// the ductile parts already summed in a step.
    fn strength_at(&self, i: usize, j: usize, slip_um: i64, memo: Option<&mut Memo>) -> Strength {
        let wall = |c: usize| (self.continental(c), self.age_my(c));
        strength_of(
            &self.laws(),
            &self.setup,
            [wall(i), wall(j)],
            self.link_damage(i, j),
            self.noise[i] + self.noise[j],
            slip_um,
            memo,
            CELL_KM,
        )
    }

    /// The laws' constants of this sheet.
    fn laws(&self) -> Laws<'_> {
        Laws {
            columns: &self.columns,
            full: self.full,
            whole: self.whole,
            erfinv: self.erfinv,
        }
    }

    /// The ridge's push per link of floor `age_my` old, forces' units:
    /// the weight of the lithosphere that thickens as it cools pushes from
    /// young to old ([`ridge_kg_m`]).
    fn push(&self, i: usize) -> i64 {
        let age = if self.continental(i) {
            FLAT_MY
        } else {
            self.age_my(i)
        };
        (i128::from(ridge_kg_m(age, 0)) * i128::from(self.full) * i128::from(CELL_KM)
            / i128::from(self.whole)) as i64
    }

    /// The slab's pull on one trench cell (92 km of trench), forces' units,
    /// and its brakes, forces' units per µm a year: its sinking through
    /// the mantle (Stokes) and the plate's bending into the trench (Conrad
    /// and Hager 1999), the rigid model's laws ([`slab_net`] and
    /// `slab_brakes`), for a slab of floor [`Settings::slab_age_my`]
    /// hanging whole.
    pub fn slab(&self, s: &Settings) -> (i64, i64) {
        let full = i128::from(self.full);
        let pull = full * i128::from(slab_net(s, s.slab_age_my, SLAB_FULL_KM, 0)) / 1000
            * i128::from(CELL_KM);
        let k_slab = full * i128::from(CELL_KM) / i128::from(SLAB_DRAIN_UM);
        let h = i128::from(plate_m(s.slab_age_my).max(melt_m(0)));
        let h0 = i128::from(plate_m(s.slab_age_my).max(1));
        let k_bend = full * i128::from(BEND_SHARE) / 1000 * h * h / h0 * h / h0 / h0
            * i128::from(CELL_KM)
            / i128::from(BEND_AT_UM);
        (pull as i64, (k_slab + k_bend) as i64)
    }

    /// Each row's slab while one pulls at `angle_deg` from due west: its
    /// pull, its sinking's brakes and its hinge's. The slab hangs under the
    /// whole west edge, its two edges at the seam of the rows: a row `d`
    /// km from the nearer edge has the mantle's brake on its hinge of the
    /// rigid model, the slab's Stokes drag × d (W − d) / W over
    /// `TOROIDAL_KM` (Schellart et al. 2007, 2010).
    pub fn slab_rows(&self, s: &Settings, angle_deg: i64) -> Vec<SlabRow> {
        let rows = self.setup.rows;
        let (pull, sink) = self.slab(s);
        let k_stokes = i128::from(self.full) * i128::from(CELL_KM) / i128::from(SLAB_DRAIN_UM);
        let (cos, sin) = angle(angle_deg);
        let w = rows as i64 * CELL_KM;
        (0..rows)
            .map(|r| {
                let d = r as i64 * CELL_KM + CELL_KM / 2;
                SlabRow {
                    pull: [
                        -(i128::from(pull) * i128::from(cos) / 1_000_000) as i64,
                        (i128::from(pull) * i128::from(sin) / 1_000_000) as i64,
                    ],
                    sink,
                    hinge: (k_stokes * i128::from(into_slab_km(d, w - d)) / i128::from(TOROIDAL_KM))
                        as i64,
                }
            })
            .collect()
    }

    /// Each row's hinge velocity at the cells' velocities, µm a year: the
    /// balance of the slab's pull, its sinking's brakes (on the plate's
    /// motion past the hinge) and the mantle's on the hinge, h = (K v − P)
    /// / (K + `K_h`) ([`Tissue::slab_rows`]); still for the first test's
    /// slab.
    fn hinges(&mut self, k: &Coeffs) {
        let cols = self.setup.cols;
        self.hinge = k
            .slab
            .iter()
            .enumerate()
            .map(|(r, sr)| {
                if !self.setup.coupled {
                    return [0, 0];
                }
                let i = r * cols;
                let kk = i128::from(sr.sink);
                let all = (kk + i128::from(sr.hinge)).max(1);
                let v = [self.vx[i], self.vy[i]];
                [0, 1].map(|a| {
                    ((kk * i128::from(v[a]) / i128::from(VS) - i128::from(sr.pull[a])) / all) as i64
                })
            })
            .collect();
    }

    /// A cell's own terms of the balance at velocity `(x, y)` (VS units):
    /// the mantle's drag, growing with speed (`dragged`: D v (1 + v/v₀)),
    /// the slab's brakes on a trench cell, the weld to the held edge on
    /// the last column. Its energy (E units, force × µm a year × VS²), its
    /// force × VS, and its tangent (force per µm a year: xx, yy, xy).
    fn own(&self, i: usize, d0: i64, brake: i64, x: i64, y: i64) -> (i128, [i64; 2], [i64; 3]) {
        let c = i % self.setup.cols;
        let mut lin = 0;
        if c == 0 {
            lin += brake;
        }
        if c + 1 == self.setup.cols && self.setup.held_east {
            lin += self.k;
        }
        own_terms(d0, lin, self.v0, x, y)
    }

    /// The whole balance at velocities `(vx, vy)`: its energy (the links'
    /// dissipation, the cells' drag and brakes, less the work of the
    /// forces `b`), and if asked, its gradient (force × VS, what is left
    /// unbalanced) and the links' and cells' tangents.
    fn eval(
        &self,
        k: &Coeffs,
        vx: &[i64],
        vy: &[i64],
        tangents: Option<&mut Tangents>,
    ) -> (i128, Vec<i64>, Vec<i64>) {
        let (cols, n) = (self.setup.cols, vx.len());
        let mut gx = vec![0_i64; n];
        let mut gy = vec![0_i64; n];
        let mut energy = 0_i128;
        let mut tan = tangents;
        for i in 0..n {
            let (e, f, h) = self.own(i, k.drag0[i], k.brake[i / cols], vx[i], vy[i]);
            energy += e
                - i128::from(k.bx[i]) * i128::from(vx[i])
                - i128::from(k.by[i]) * i128::from(vy[i]);
            gx[i] += f[0] - k.bx[i];
            gy[i] += f[1] - k.by[i];
            if let Some(t) = tan.as_deref_mut() {
                t.cell[i] = h;
            }
        }
        for i in 0..n {
            for east in [true, false] {
                if east && i % cols + 1 == cols {
                    continue;
                }
                let (j, st) = if east {
                    (i + 1, &k.sx[i])
                } else {
                    (self.south(i), &k.sy[i])
                };
                let (dx, dy) = (vx[j] - vx[i], vy[j] - vy[i]);
                let (dn, ds) = if east { (dx, dy) } else { (dy, dx) };
                let r = respond(self.k, st, dn, ds, k.vref);
                energy += r.energy;
                let (fx, fy) = if east { (r.fo, r.fs) } else { (r.fs, r.fo) };
                gx[j] += fx;
                gy[j] += fy;
                gx[i] -= fx;
                gy[i] -= fy;
                if let Some(t) = tan.as_deref_mut() {
                    let [nn, ss, ns] = if t.picard { r.secant } else { r.t };
                    let xy = if east { [nn, ss, ns] } else { [ss, nn, ns] };
                    if east {
                        t.x[i] = xy;
                        t.holds_x[i] = !r.yields;
                    } else {
                        t.y[i] = xy;
                        t.holds_y[i] = !r.yields;
                    }
                }
            }
        }
        (energy, gx, gy)
    }

    /// `H p`: the tangent of the balance applied to `p`.
    fn hess(&self, t: &Tangents, px: &[i64], py: &[i64], hx: &mut [i64], hy: &mut [i64]) {
        let (cols, n) = (self.setup.cols, px.len());
        for i in 0..n {
            let [a, b, c] = t.cell[i];
            hx[i] = a * px[i] + c * py[i];
            hy[i] = c * px[i] + b * py[i];
        }
        for i in 0..n {
            for east in [true, false] {
                if east && i % cols + 1 == cols {
                    continue;
                }
                let j = if east { i + 1 } else { self.south(i) };
                let [a, b, c] = if east { t.x[i] } else { t.y[i] };
                let (dx, dy) = (px[j] - px[i], py[j] - py[i]);
                let fx = a * dx + c * dy;
                let fy = c * dx + b * dy;
                hx[j] += fx;
                hy[j] += fy;
                hx[i] -= fx;
                hy[i] -= fy;
            }
        }
    }

    /// Conjugate gradients on `H δ = r`, preconditioned by each cell's
    /// 2 × 2 block, in integers: steps' lengths in fixed point ([`FP`]),
    /// its residual recomputed whole every 50 steps, until the residual
    /// is `eta` ppm of the start.
    fn cg(
        &self,
        t: &Tangents,
        rx0: &[i64],
        ry0: &[i64],
        eta: i128,
        cap: usize,
        plates_aware: bool,
    ) -> (Vec<i64>, Vec<i64>, usize) {
        let (cols, n) = (self.setup.cols, rx0.len());
        // The preconditioner: a multigrid V-cycle on the tangent, its cells
        // merged 2 × 2 (test 1), or merged 2 × 2 within each cluster of
        // holding links only, down to whole plates (the hybrid, test 2).
        let mut levels = Vec::new();
        let graph = if plates_aware {
            Some(hybrid::Multigrid::new(cols, self.setup.rows, t))
        } else {
            let mut xs = t.x.clone();
            for i in 0..n {
                if i % cols + 1 == cols {
                    xs[i] = [0; 3];
                }
            }
            levels.push(Level::new(
                cols,
                self.setup.rows,
                t.cell.clone(),
                xs,
                t.y.clone(),
            ));
            while let Some(c) = levels[levels.len() - 1].coarse() {
                levels.push(c);
            }
            None
        };
        let pre = |rx: &[i64], ry: &[i64], zx: &mut [i64], zy: &mut [i64]| {
            let (a, b) = match &graph {
                Some(g) => g.vcycle(0, rx, ry),
                None => vcycle(&levels, rx, ry),
            };
            zx.copy_from_slice(&a);
            zy.copy_from_slice(&b);
        };
        let dot = |a: &[i64], b: &[i64], c: &[i64], d: &[i64]| -> i128 {
            (0..n)
                .map(|i| i128::from(a[i]) * i128::from(b[i]) + i128::from(c[i]) * i128::from(d[i]))
                .sum()
        };
        let (mut dx, mut dy) = (vec![0_i64; n], vec![0_i64; n]);
        let (mut rx, mut ry) = (rx0.to_vec(), ry0.to_vec());
        let (mut zx, mut zy) = (vec![0_i64; n], vec![0_i64; n]);
        let (mut px, mut py) = (vec![0_i64; n], vec![0_i64; n]);
        let (mut hx, mut hy) = (vec![0_i64; n], vec![0_i64; n]);
        let r00 = dot(rx0, rx0, ry0, ry0);
        // Or the rounding's floor: four stiff links' force over one VS unit
        // on every cell.
        let floor = match &graph {
            // The hybrid: each cell's own stiffness (a cell held by the
            // edge, or a trench cell's brakes, are stiffer than four links).
            Some(g) => g.floor().max(i128::from(4 * self.k).pow(2) * n as i128),
            None => i128::from(4 * self.k).pow(2) * n as i128,
        };
        let tol = (r00 / 1_000_000 * eta / 1_000_000 * eta / 1_000_000 * 1_000_000).max(floor);
        let mut rz = 0_i128;
        // Step 1: the iterate with the least residual, given back if the
        // iterations stall or grow (the integer V-cycle is not exactly
        // linear; with step 1's laws, plastic bands as soft as their
        // viscous part beside links thousands of times stiffer, its
        // rounding can turn the iterations away).
        let guard = self.step1();
        let mut best = (r00, Vec::new(), Vec::new());
        for it in 0..cap {
            if it == 0 {
                pre(&rx, &ry, &mut zx, &mut zy);
                px.clone_from(&zx);
                py.clone_from(&zy);
                rz = dot(&rx, &zx, &ry, &zy);
            } else if it % 50 == 0 {
                // The rounding's drift: the true residual, the directions kept.
                self.hess(t, &dx, &dy, &mut hx, &mut hy);
                for i in 0..n {
                    rx[i] = rx0[i] - hx[i];
                    ry[i] = ry0[i] - hy[i];
                }
            }
            let rr = dot(&rx, &rx, &ry, &ry);
            if rr <= tol || rz <= 0 {
                return (dx, dy, it);
            }
            if guard {
                if rr < best.0 {
                    best = (rr, dx.clone(), dy.clone());
                } else if rr > best.0.saturating_mul(100) {
                    break;
                }
            }
            self.hess(t, &px, &py, &mut hx, &mut hy);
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
            pre(&rx, &ry, &mut zx, &mut zy);
            let rz1 = dot(&rx, &zx, &ry, &zy);
            let beta = ratio_fp(rz1, rz);
            for i in 0..n {
                px[i] = zx[i] + ((beta * i128::from(px[i])) >> FP) as i64;
                py[i] = zy[i] + ((beta * i128::from(py[i])) >> FP) as i64;
            }
            rz = rz1;
        }
        if guard {
            if best.1.is_empty() {
                return (vec![0; n], vec![0; n], cap);
            }
            return (best.1, best.2, cap);
        }
        (dx, dy, cap)
    }

    /// The balance of forces: the velocities that minimise the energy of
    /// the step (the links' dissipation and the cells' drag against the
    /// forces' work). Convex, so Newton's method with a line search on the
    /// energy finds it; each Newton step solved by [`Tissue::cg`].
    fn balance(&mut self, k: &mut Coeffs, log: &mut Log, plates_aware: bool) {
        let n = self.vx.len();
        let mut tan = Tangents {
            picard: true,
            cell: vec![[0; 3]; n],
            x: vec![[0; 3]; n],
            y: vec![[0; 3]; n],
            holds_x: vec![false; n],
            holds_y: vec![false; n],
        };
        let (mut vx, mut vy) = (self.vx.clone(), self.vy.clone());
        // Converged when no cell is left with more unbalanced force than
        // the drag of a cell of ocean floor at 0.2 mm a year.
        let tol = CELL_KM2 * 200 * VS;
        // Picard's steps (the secant: each link's force over its jump) while
        // the links' state settles, robust far from the balance; Newton's
        // (the tangent) once a whole step is taken, fast near it
        // (Spiegelman, May and Wilson 2016).
        let mut full = 0;
        for it in 0..NEWTON_MAX {
            log.picard = it + 1;
            tan.picard = full < 2;
            let (_, gx, gy) = self.eval(k, &vx, &vy, Some(&mut tan));
            let worst = gx.iter().chain(&gy).map(|g| g.abs()).max().unwrap_or(0);
            if worst <= tol {
                break;
            }
            let rx: Vec<i64> = gx.iter().map(|g| -g).collect();
            let ry: Vec<i64> = gy.iter().map(|g| -g).collect();
            let (mut dx, mut dy, its) = self.cg(&tan, &rx, &ry, 50_000, CG_MAX, plates_aware);
            log.cg += its;
            let descent: i128 = (0..n)
                .map(|i| {
                    i128::from(gx[i]) * i128::from(dx[i]) + i128::from(gy[i]) * i128::from(dy[i])
                })
                .sum();
            if descent >= 0 {
                // The solve failed: fall back on the gradient, each cell's
                // force over its own stiffness.
                (dx, dy, _) = self.cg(&tan, &rx, &ry, 0, 1, plates_aware);
            }
            // Step 1: a trust region, as the hybrid's blocks: no cell's
            // velocity changes by more than 100 mm a year in one step.
            if self.step1() {
                let big = (0..n)
                    .map(|i| dx[i].abs().max(dy[i].abs()))
                    .max()
                    .unwrap_or(0);
                if big > hybrid::STEP_CAP {
                    for i in 0..n {
                        dx[i] = (i128::from(dx[i]) * i128::from(hybrid::STEP_CAP) / i128::from(big))
                            as i64;
                        dy[i] = (i128::from(dy[i]) * i128::from(hybrid::STEP_CAP) / i128::from(big))
                            as i64;
                    }
                }
            }
            let along = |gx: &[i64], gy: &[i64]| -> i128 {
                (0..n)
                    .map(|i| {
                        i128::from(gx[i]) * i128::from(dx[i])
                            + i128::from(gy[i]) * i128::from(dy[i])
                    })
                    .sum()
            };
            if along(&gx, &gy) >= 0 {
                break;
            }
            // The step's length: where the energy stops falling along the
            // Newton direction (its slope found by halving), at most 1.
            let (mut lo, mut hi) = (0_i64, 1024_i64);
            let (mut tx, mut ty) = (vx.clone(), vy.clone());
            let at = |a: i64, tx: &mut Vec<i64>, ty: &mut Vec<i64>| -> i128 {
                for i in 0..n {
                    tx[i] = vx[i] + dx[i] * a / 1024;
                    ty[i] = vy[i] + dy[i] * a / 1024;
                }
                let (_, g1x, g1y) = self.eval(k, tx, ty, None);
                along(&g1x, &g1y)
            };
            if at(hi, &mut tx, &mut ty) > 0 {
                for _ in 0..10 {
                    let mid = i64::midpoint(lo, hi);
                    if at(mid, &mut tx, &mut ty) > 0 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                at(lo.max(1), &mut tx, &mut ty);
            }
            full = if hi == 1024 && lo == 0 { full + 1 } else { 0 };
            let moved = (0..n)
                .map(|i| (tx[i] - vx[i]).abs().max((ty[i] - vy[i]).abs()))
                .max()
                .unwrap_or(0);
            vx = tx;
            vy = ty;
            // Settled when a step moves little; with step 1's small viscous
            // part, only a Newton step says so: a Picard step across a
            // band at its strength (its secant, the strength over a small
            // slip) moves little however far the balance is.
            let newton = !tan.picard || self.setup.viscous_mm == 0;
            if moved <= SETTLED_UM * VS && newton {
                break;
            }
        }
        self.vx = vx;
        self.vy = vy;
    }

    /// One step: the forces' balance with each link holding or yielding,
    /// the damage, then the matter's flux over a step as long as `dt_cap`
    /// thousand years or as the fastest cell takes to cross half a cell.
    pub fn step(&mut self, s: &Settings, drive: Drive, dt_cap_kyr: i64) -> Log {
        let (cols, n) = (self.setup.cols, self.area.len());
        let mut log = Log::default();
        let mut k = self.coeffs(s, drive);
        self.balance(&mut k, &mut log, false);
        self.hinges(&k);
        // What each link does, and the damage its slip leaves.
        let dt = self.dt_for(dt_cap_kyr, &mut log);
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
                    (self.south(i), &k.sy[i])
                };
                let (mode, slip) = self.classify(st, east, i, j);
                if mode != Mode::Holds {
                    log.yielding += 1;
                    let d = self.damage_of(slip, dt);
                    inc[i] = inc[i].max(d);
                    inc[j] = inc[j].max(d);
                }
                if east {
                    mode_x[i] = mode;
                } else {
                    mode_y[i] = mode;
                }
            }
        }
        self.settle(mode_x, mode_y, &inc, dt, &mut log);
        log
    }

    /// The links' strengths and the forces of this state and drive.
    fn coeffs(&self, s: &Settings, drive: Drive) -> Coeffs {
        let (cols, rows) = (self.setup.cols, self.setup.rows);
        let n = cols * rows;
        let mut sx = vec![Strength::default(); n];
        let mut sy = vec![Strength::default(); n];
        // Each link's ductile part at its slip of the step before.
        let mut memo = HashMap::new();
        let slip =
            |i: usize, j: usize| isqrt2(self.vx[j] - self.vx[i], self.vy[j] - self.vy[i]) / VS;
        for i in 0..n {
            if (i % cols) + 1 < cols {
                sx[i] = self.strength_at(i, i + 1, slip(i, i + 1), Some(&mut memo));
            }
            let j = self.south(i);
            sy[i] = self.strength_at(i, j, slip(i, j), Some(&mut memo));
        }
        let mut bx = vec![0_i64; n];
        let mut by = vec![0_i64; n];
        let push: Vec<i64> = (0..n).map(|i| self.push(i)).collect();
        for i in 0..n {
            if (i % cols) + 1 < cols {
                let f = push[i + 1] - push[i];
                bx[i + 1] += f * VS;
                bx[i] -= f * VS;
            }
            let j = self.south(i);
            let f = push[j] - push[i];
            by[j] += f * VS;
            by[i] -= f * VS;
        }
        // Each row's slab: the first test's fixed pull and brakes on its
        // trench cell; or coupled, its sinking speed and its hinge's speed
        // unknowns of the balance. Both are quadratic and local to the row:
        // the hinge's speed that balances the slab, h = (K v − P) / (K +
        // K_h), put back in its energy, leaves the trench cell a pull P and
        // a brake K, both × K_h / (K + K_h) (static condensation: the same
        // minimum of the same convex energy, one unknown fewer).
        let slab = if drive.pull {
            self.slab_rows(s, drive.angle_deg)
        } else {
            Vec::new()
        };
        let mut brake = vec![0_i64; rows];
        for (r, sr) in slab.iter().enumerate() {
            let i = r * cols;
            let (kk, kh) = (i128::from(sr.sink), i128::from(sr.hinge));
            let share = |x: i64| -> i64 {
                if self.setup.coupled {
                    (i128::from(x) * kh / (kk + kh).max(1)) as i64
                } else {
                    x
                }
            };
            bx[i] += share(sr.pull[0]) * VS;
            by[i] += share(sr.pull[1]) * VS;
            brake[r] = share(sr.sink);
        }
        let drag0: Vec<i64> = (0..n)
            .map(|i| {
                let class = if self.continental(i) {
                    CONTINENT
                } else {
                    OCEAN
                };
                CELL_KM2 * drag_of(s, class) / 1000
            })
            .collect();
        Coeffs {
            bx,
            by,
            drag0,
            brake,
            vref: self.setup.viscous_mm * 1000,
            sx,
            sy,
            slab,
        }
    }

    /// The step's length: `cap` thousand years, or as long as the fastest
    /// cell takes to cross half a cell.
    fn dt_for(&self, cap: i64, log: &mut Log) -> i64 {
        let (vx, vy) = (&self.vx, &self.vy);
        let mut dt = cap;
        let vmax = (0..vx.len())
            .map(|i| isqrt2(vx[i], vy[i]) / VS)
            .max()
            .unwrap_or(0);
        if vmax > 0 {
            // Half a cell, 46 km = 4.6 × 10¹⁰ µm, at the fastest speed.
            dt = dt.min((46_000_000_000 / vmax / 1000).max(1));
        }
        log.vmax = vmax;
        dt
    }

    /// What the link from `i` to `j` (east or south) does at the cells'
    /// velocities, and its slip, µm a year.
    fn classify(&self, st: &Strength, east: bool, i: usize, j: usize) -> (Mode, i64) {
        let (dx, dy) = (self.vx[j] - self.vx[i], self.vy[j] - self.vy[i]);
        let (dn, ds) = if east { (dx, dy) } else { (dy, dx) };
        let slip = isqrt2(dx, dy) / VS;
        let vref = self.setup.viscous_mm * 1000;
        let mode = if !respond(self.k, st, dn, ds, vref).yields || slip < MOVING_UM {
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

    /// The damage a link slipping `slip` µm a year leaves over `dt` thousand
    /// years: the strain of the shear zone that carries it inside the cell
    /// ([`ZONE_KM`]), ppm, in ten-thousandths of the strain that damages
    /// fully.
    fn damage_of(&self, slip: i64, dt: i64) -> i64 {
        let strain = slip * dt / ZONE_KM;
        strain * DAMAGE_FULL / (self.setup.strain_full * 1000)
    }

    /// The end of a step: the links' modes and the damage they left, the
    /// counts, then the matter's flux, the ages, the healing and the
    /// ledgers.
    fn settle(
        &mut self,
        mode_x: Vec<Mode>,
        mode_y: Vec<Mode>,
        inc: &[i64],
        dt: i64,
        log: &mut Log,
    ) {
        let n = self.area.len();
        self.mode_x = mode_x;
        self.mode_y = mode_y;
        for i in 0..n {
            if inc[i] > 0 {
                let d = (self.damage(i) + inc[i]).min(DAMAGE_FULL);
                self.dmg[i] = d * self.area[i];
            }
        }
        self.measure(log);
        // The matter's flux, the ledgers, the ages and the healing.
        self.advect(dt);
        let heal = self.setup.heal_my * 1000;
        for i in 0..n {
            self.agem[i] += self.area[i] * dt;
            self.dmg[i] =
                (i128::from(self.dmg[i]) * i128::from(heal - dt).max(0) / i128::from(heal)) as i64;
        }
        self.t_kyr += dt;
        log.t_kyr = self.t_kyr;
        log.dt_kyr = dt;
        let l = &self.ledger;
        let sum = |v: &[i64]| -> i128 { v.iter().map(|&a| i128::from(a)).sum() };
        log.area_err = sum(&self.area) + l.area_out + l.area_short - l.area_new - l.area0;
        log.ocean_err = sum(&self.ocean) + l.ocean_out - l.ocean_new - l.ocean0;
        log.cont_err = sum(&self.cont) + l.cont_out - l.cont0;
    }

    /// The counts of a step: deforming cells, bands' widths, plates.
    fn measure(&self, log: &mut Log) {
        let (cols, rows) = (self.setup.cols, self.setup.rows);
        let n = cols * rows;
        let mut touched = vec![false; n];
        let mut fast = vec![false; n];
        for i in 0..n {
            let c = i % cols;
            if c + 1 < cols {
                let j = i + 1;
                if self.mode_x[i] != Mode::Holds {
                    touched[i] = true;
                    touched[j] = true;
                }
                if isqrt2(self.vx[j] - self.vx[i], self.vy[j] - self.vy[i]) / VS > DEFORMING_UM {
                    fast[i] = true;
                    fast[j] = true;
                }
            }
            let j = self.south(i);
            if self.mode_y[i] != Mode::Holds {
                touched[i] = true;
                touched[j] = true;
            }
            if isqrt2(self.vx[j] - self.vx[i], self.vy[j] - self.vy[i]) / VS > DEFORMING_UM {
                fast[i] = true;
                fast[j] = true;
            }
        }
        log.deforming = touched.iter().filter(|&&b| b).count();
        log.fast = fast.iter().filter(|&&b| b).count();
        // Runs of parallel yielding links: east links along a row, south
        // links down a column (wrapping).
        let mut runs: Vec<usize> = Vec::new();
        for r in 0..rows {
            let mut run = 0;
            for c in 0..cols {
                if c + 1 < cols && self.mode_x[r * cols + c] != Mode::Holds {
                    run += 1;
                } else if run > 0 {
                    runs.push(run);
                    run = 0;
                }
            }
        }
        for c in 0..cols {
            let yields = |r: usize| self.mode_y[r * cols + c] != Mode::Holds;
            if (0..rows).all(yields) {
                runs.push(rows);
                continue;
            }
            let start = (0..rows).find(|&r| !yields(r)).unwrap_or(0);
            let mut run = 0;
            for k in 1..=rows {
                let r = (start + k) % rows;
                if yields(r) {
                    run += 1;
                } else if run > 0 {
                    runs.push(run);
                    run = 0;
                }
            }
        }
        log.widest = runs.iter().copied().max().unwrap_or(0);
        log.wide_runs = runs.iter().filter(|&&w| w > 3).count();
        log.narrow_links = runs.iter().filter(|&&w| w <= 2).sum();
        let (plates, clusters) = {
            let id = self.plates();
            let mut size = vec![0_usize; n];
            for &p in &id {
                size[p] += 1;
            }
            (
                size.iter().filter(|&&s| s >= 25).count(),
                size.iter().filter(|&&s| s > 0).count(),
            )
        };
        log.plates = plates;
        log.clusters = clusters;
    }

    /// Each cell's plate: the lowest cell of its cluster, the cells joined
    /// by links that hold and are not weak.
    pub fn plates(&self) -> Vec<usize> {
        let cols = self.setup.cols;
        let n = cols * self.setup.rows;
        let mut up: Vec<usize> = (0..n).collect();
        let find = |up: &mut Vec<usize>, mut x: usize| {
            while up[x] != x {
                up[x] = up[up[x]];
                x = up[x];
            }
            x
        };
        for i in 0..n {
            let mut join = |j: usize, holds: bool| {
                if holds && self.link_damage(i, j) < WEAK {
                    let (a, b) = (find(&mut up, i), find(&mut up, j));
                    let (lo, hi) = (a.min(b), a.max(b));
                    up[hi] = lo;
                }
            };
            if i % cols + 1 < cols {
                join(i + 1, self.mode_x[i] == Mode::Holds);
            }
            join(self.south(i), self.mode_y[i] == Mode::Holds);
        }
        (0..n).map(|i| find(&mut up, i)).collect()
    }

    /// The matter's flux over `dt` thousand years: east-west then
    /// north-south (alternately the other way round), each face's flux
    /// from the cell upstream with a limited slope (minmod), so what leaves
    /// a cell enters its neighbour; then new floor where the sheet opened
    /// and thickening where it closed.
    fn advect(&mut self, dt: i64) {
        let odd = (self.t_kyr / dt.max(1)) % 2 == 1;
        for pass in 0..2 {
            self.sweep((pass == 0) != odd, dt);
        }
        let n = self.area.len();
        for i in 0..n {
            let a = self.area[i];
            if a < CELL_M2 {
                let d = CELL_M2 - a;
                self.ocean[i] += d * CRUST_M;
                self.ledger.area_new += i128::from(d);
                self.ledger.ocean_new += i128::from(d) * i128::from(CRUST_M);
                self.area[i] = CELL_M2;
            } else if a > CELL_M2 {
                self.ledger.area_short += i128::from(a - CELL_M2);
                let rescale = |v: i64| (i128::from(v) * i128::from(CELL_M2) / i128::from(a)) as i64;
                self.agem[i] = rescale(self.agem[i]);
                self.dmg[i] = rescale(self.dmg[i]);
                self.area[i] = CELL_M2;
            }
        }
    }

    /// One direction of the flux. East-west the west edge is the trench
    /// (what crosses it goes down, nothing comes out of it) and the east
    /// edge is held; north-south the rows wrap.
    fn sweep(&mut self, east: bool, dt: i64) {
        let (cols, rows) = (self.setup.cols, self.setup.rows);
        let lines: Vec<Vec<usize>> = if east {
            (0..rows)
                .map(|r| (0..cols).map(|c| r * cols + c).collect())
                .collect()
        } else {
            (0..cols)
                .map(|c| (0..rows).map(|r| r * cols + c).collect())
                .collect()
        };
        let wrap = !east;
        for line in lines {
            let len = line.len();
            let v = |k: usize| {
                if east {
                    self.vx[line[k]] / VS
                } else {
                    self.vy[line[k]] / VS
                }
            };
            // Swept area of each face, m² (µm a year × kyr × 92,000 m / 10⁶):
            // face k is on the low side of cell k.
            let faces = if wrap { len } else { len + 1 };
            let mut swept = vec![0_i64; faces];
            for (f, sw) in swept.iter_mut().enumerate() {
                let u = if wrap {
                    i64::midpoint(v((f + len - 1) % len), v(f))
                } else if f == 0 {
                    v(0).min(0)
                } else if f == len {
                    0
                } else {
                    i64::midpoint(v(f - 1), v(f))
                };
                *sw = u * dt * CELL_KM;
            }
            let fields: [&Vec<i64>; 4] = [&self.ocean, &self.cont, &self.agem, &self.dmg];
            // Each face's flux of area and of the four fields: (from, to)
            // cells along the line (`len` = out of the sheet).
            let mut flux: Vec<(usize, usize, i64, [i64; 4])> = Vec::with_capacity(faces);
            for (f, &sw) in swept.iter().enumerate() {
                if sw == 0 {
                    continue;
                }
                let lo = if wrap {
                    (f + len - 1) % len
                } else {
                    f.wrapping_sub(1)
                };
                let hi = f;
                let (from, to) = if sw > 0 { (lo, hi) } else { (hi, lo) };
                if from >= len {
                    continue; // nothing comes in across the trench
                }
                let ci = line[from];
                let a = self.area[ci];
                let area = (i128::from(sw.abs()) * i128::from(a) / i128::from(CELL_M2)) as i64;
                let courant = i128::from(sw.abs()) * 1_000_000 / i128::from(CELL_M2);
                let side = |k: isize| -> Option<usize> {
                    let k = from as isize + k;
                    if wrap {
                        Some(k.rem_euclid(len as isize) as usize)
                    } else if k < 0 || k >= len as isize {
                        None
                    } else {
                        Some(k as usize)
                    }
                };
                let mut q = [0_i64; 4];
                for (fi, field) in fields.iter().enumerate() {
                    let dens = |k: usize| -> i64 {
                        let c = line[k];
                        ((i128::from(field[c]) << 10) / i128::from(self.area[c].max(1))) as i64
                    };
                    let here = dens(from);
                    let slope = match (side(-1), side(1)) {
                        (Some(a), Some(b)) => minmod(here - dens(a), dens(b) - here),
                        _ => 0,
                    };
                    let half = (i128::from(slope) * (1_000_000 - courant) / 2_000_000) as i64;
                    let face = if sw > 0 { here + half } else { here - half };
                    let amount = ((i128::from(area) * i128::from(face.max(0))) >> 10) as i64;
                    q[fi] = amount.min(field[ci]);
                }
                flux.push((from, to, area, q));
            }
            for (from, to, area, q) in flux {
                let ci = line[from];
                self.area[ci] -= area;
                self.ocean[ci] -= q[0];
                self.cont[ci] -= q[1];
                self.agem[ci] -= q[2];
                self.dmg[ci] -= q[3];
                if to >= len {
                    self.ledger.area_out += i128::from(area);
                    self.ledger.ocean_out += i128::from(q[0]);
                    self.ledger.cont_out += i128::from(q[1]);
                } else {
                    let cj = line[to];
                    self.area[cj] += area;
                    self.ocean[cj] += q[0];
                    self.cont[cj] += q[1];
                    self.agem[cj] += q[2];
                    self.dmg[cj] += q[3];
                }
            }
        }
    }
}

/// `|(x, y)|`.
fn isqrt2(x: i64, y: i64) -> i64 {
    (i128::from(x) * i128::from(x) + i128::from(y) * i128::from(y))
        .cast_unsigned()
        .isqrt() as i64
}

/// The cosine and sine of an angle in whole degrees, ppm (0, 45 and 90
/// exactly; others by a short series).
fn angle(deg: i64) -> (i64, i64) {
    match deg {
        0 => (1_000_000, 0),
        45 => (707_107, 707_107),
        90 => (0, 1_000_000),
        _ => {
            // Taylor to the 7th power, x in ppm of a radian.
            let x = i128::from(deg) * 17_453;
            let one = 1_000_000_i128;
            let x2 = x * x / one;
            let sin = x - x * x2 / one / 6 + x * x2 / one * x2 / one / 120
                - x * x2 / one * x2 / one * x2 / one / 5040;
            let cos = one - x2 / 2 + x2 * x2 / one / 24 - x2 * x2 / one * x2 / one / 720;
            (cos as i64, sin as i64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first test's laws: the link's own law under a known load.
    fn small(cols: usize, rows: usize) -> Setup {
        Setup {
            cols,
            rows,
            continent: [0, 0, 0, 0],
            noise: 0,
            ..Setup::first_test()
        }
    }

    #[test]
    fn anderson_matches_its_closed_form() {
        // μ = 0.6: σ₁/σ₃ = 3.12; normal 0.68, thrust 2.12 (Sibson 1974).
        let (o, c, s) = anderson(600_000);
        assert!((o - 679_500).abs() < 1_000, "{o}");
        assert!((c - 2_120_000).abs() < 2_000, "{c}");
        assert_eq!(s, 600_000);
        // Rock is weaker opening than closing, always.
        let (o, c, _) = anderson(100_000);
        assert!(o < c);
    }

    #[test]
    fn a_link_holds_under_its_strength() {
        let st = Strength {
            open: 1_000_000_000,
            close: 3_000_000_000,
            slide: 500_000_000,
        };
        let k = 100_000_000;
        // Under its strength: a stiff sheet, more against opening.
        for vref in [0, 1_000_000] {
            let r = respond(k, &st, 2 * VS, 0, vref);
            assert!(!r.yields && r.fo == 2 * VS * k * 4, "{r:?}");
            let r = respond(k, &st, 0, 4 * VS, vref);
            assert!(!r.yields && r.fs == 4 * VS * k, "{r:?}");
        }
        // Past it, the force stays on the strength's ellipse; the viscous
        // part adds a little beyond it, growing with the slip: the first
        // test's (0), step 1's (slip / 1 m a year: 0.01 % at 100 µm a year).
        for (dn, ds) in [(100, 0), (-100, 0), (0, 100), (70, 70), (-30, 90)] {
            let so = if dn > 0 { st.open } else { st.close };
            let on_ellipse = |vref: i64| {
                let r = respond(k, &st, dn * VS, ds * VS, vref);
                assert!(r.yields, "{dn} {ds}");
                let o = i128::from(r.fo / VS) * 1_000_000 / i128::from(so);
                let l = i128::from(r.fs / VS) * 1_000_000 / i128::from(st.slide);
                o * o + l * l
            };
            let e = on_ellipse(1_000_000_000_000);
            assert!(
                (e - 1_000_000_000_000).abs() < 1_000_000_000,
                "{dn} {ds} {e}"
            );
            let e = on_ellipse(0);
            assert!(
                (999_000_000_000..1_020_000_000_000).contains(&e),
                "{dn} {ds} {e}"
            );
            let e = on_ellipse(1_000_000);
            assert!(
                (999_000_000_000..1_001_000_000_000).contains(&e),
                "{dn} {ds} {e}"
            );
        }
        // Rock is weaker opening than closing.
        assert!(respond(k, &st, 100 * VS, 0, 0).fo < -respond(k, &st, -100 * VS, 0, 0).fo);
    }

    /// One link held at its east cell, its west cell pulled across it (or
    /// along it, or pushed) hard enough to slip `slip_mm` mm a year: the
    /// balance's Newton steps, the link's force over its strength (ppm),
    /// and its slip, µm a year.
    fn pulled_link(how: usize, slip_mm: i64) -> (usize, i64, i64) {
        let s = Settings::default();
        let mut t = Tissue::new(
            Setup {
                cols: 2,
                rows: 1,
                continent: [0, 0, 0, 0],
                noise: 0,
                ..Setup::default()
            },
            &s,
        );
        let st = t.strength(0, 1);
        let vref = t.setup.viscous_mm * 1000;
        let drag = CELL_KM2;
        let v = slip_mm * 1000;
        // The force that slips it so far: its strength and viscous part,
        // the cell's drag (growing with speed, `own`).
        let so = [st.open, st.slide, st.close][how];
        // The viscous part is the slip over `vref` of the opening (or
        // closing) strength: of the sliding one, less (`respond`).
        let scale = i128::from([st.open, st.close, st.close][how]);
        let pull = i128::from(so)
            + i128::from(so) * i128::from(so) / scale * i128::from(v) / i128::from(vref)
            + i128::from(drag) * i128::from(v) * i128::from(t.v0 + v) / i128::from(t.v0);
        let f = pull as i64 * VS;
        let mut k = Coeffs {
            bx: vec![[-f, 0, f][how], 0],
            by: vec![[0, f, 0][how], 0],
            drag0: vec![drag, drag],
            brake: vec![0],
            vref,
            sx: vec![st, Strength::default()],
            sy: vec![Strength::default(); 2],
            slab: Vec::new(),
        };
        let mut log = Log::default();
        t.balance(&mut k, &mut log, false);
        let (dx, dy) = (t.vx[1] - t.vx[0], t.vy[1] - t.vy[0]);
        let r = respond(t.k, &st, dx, dy, vref);
        let force = isqrt2(r.fo, r.fs) / VS;
        (
            log.picard,
            (i128::from(force) * 1_000_000 / i128::from(so)) as i64,
            isqrt2(dx, dy) / VS,
        )
    }

    /// Step 1's viscous part: a link slipping at 30 mm a year carries at
    /// most 5 % more than its strength, opening, sliding or closing; the
    /// balance still converges at 30, 100 and 500 mm a year, and the law's
    /// numbers do not overflow.
    #[test]
    fn a_slipping_link_carries_little_more_than_its_strength() {
        for how in 0..3 {
            for (mm, most) in [(30, 1_050_000), (100, 1_120_000), (500, 1_600_000)] {
                let (newton, ratio, slip) = pulled_link(how, mm);
                assert!(newton < NEWTON_MAX, "{how} {mm}: {newton}");
                assert!((1_000_000..=most).contains(&ratio), "{how} {mm}: {ratio}");
                assert!(
                    (slip - mm * 1000).abs() * 20 < mm * 1000,
                    "{how} {mm}: {slip}"
                );
            }
        }
    }

    /// The coupled slab: a row's pull and brake shared with its hinge; a
    /// plate held still gets `K_h / (K + K_h)` of the pull, little near the
    /// slab's edges, most in its middle; the hinge then rolls back at P /
    /// `(K + K_h)`.
    #[test]
    fn the_coupled_slab_pulls_what_its_hinge_holds() {
        let s = Settings::default();
        let t = Tissue::new(
            Setup {
                cols: 4,
                rows: 50,
                continent: [0, 0, 0, 0],
                noise: 0,
                ..Setup::default()
            },
            &s,
        );
        let rows = t.slab_rows(&s, 0);
        let (pull, sink) = t.slab(&s);
        assert!(rows.iter().all(|r| r.pull == [-pull, 0] && r.sink == sink));
        // The edges' hinges are free, the middle's held: d (W − d) / W.
        assert!(rows[0].hinge * 20 < rows[25].hinge, "{rows:?}");
        assert_eq!(rows[10].hinge, rows[39].hinge);
        let k = t.coeffs(
            &s,
            Drive {
                pull: true,
                angle_deg: 0,
            },
        );
        let share = |r: usize| -k.bx[r * 4] / VS * 1000 / pull;
        assert!(
            share(0) < 100 && share(25) > 300 && share(25) < 600,
            "{} {}",
            share(0),
            share(25)
        );
        // At rest, the hinge rolls back east at P / (K + K_h).
        let mut t = t;
        t.hinges(&k);
        let h = t.hinge[25][0];
        let want = pull / (sink + rows[25].hinge);
        assert!(h > 0 && (h - want).abs() <= 1, "{h} {want}");
        // The first test's slab: all the pull, no hinge.
        let mut fixed = t.clone();
        fixed.setup.coupled = false;
        let k = fixed.coeffs(
            &s,
            Drive {
                pull: true,
                angle_deg: 0,
            },
        );
        assert_eq!(-k.bx[0] / VS, pull);
        assert_eq!(k.brake[0], sink);
    }

    #[test]
    fn damage_weakens_a_link() {
        let s = Settings::default();
        let mut t = Tissue::new(small(4, 3), &s);
        let intact = t.strength(0, 1);
        t.dmg[0] = DAMAGE_FULL * CELL_M2;
        t.dmg[1] = DAMAGE_FULL * CELL_M2;
        let weak = t.strength(0, 1);
        // Fully damaged: the friction falls from 0.1 to 0.03.
        assert!(weak.slide * 10 < intact.slide * 4, "{weak:?} {intact:?}");
        assert!(weak.open < intact.open);
        // Young floor is weaker than old (its brittle layer is thin).
        let mut y = Tissue::new(small(4, 3), &s);
        y.agem[0] = 1000 * CELL_M2;
        y.agem[1] = 1000 * CELL_M2;
        assert!(y.strength(0, 1).open * 10 < intact.open);
    }

    /// A short sheet held at its east edge: strong enough, it holds; under
    /// the whole slab it opens at the trench, and only there where the
    /// rest is stronger; its slip damages it; at rest it heals.
    #[test]
    fn a_link_holds_yields_and_heals() {
        let s = Settings::default();
        let go = Drive {
            pull: true,
            angle_deg: 0,
        };
        // Ten times stronger than the law: nothing yields, nothing moves
        // faster than the sheet stretches (a fraction of a mm a year).
        let mut t = Tissue::new(small(6, 2), &s);
        t.noise = vec![10_000; 12];
        let log = t.step(&s, go, 1000);
        assert_eq!(log.yielding, 0, "{log:?}");
        assert!(
            t.velocity(0).0 < 0 && t.velocity(0).0 > -2_000,
            "{:?}",
            t.velocity(0)
        );
        // The law's strength, the trench's links the weakest: they open,
        // the trench's cells sink with their slab, the rest stays. The
        // rest is 2.5 times as strong: a link's strength is the mean of its
        // two cells' (1.75 for the trench's), and a link slipping carries
        // its strength and its viscous part, some 25 % more at 30 mm a year.
        let mut t = Tissue::new(small(6, 2), &s);
        t.noise = vec![2_500; 12];
        t.noise[0] = 1_000;
        t.noise[6] = 1_000;
        let log = t.step(&s, go, 1000);
        assert_eq!(log.yielding, 2, "{log:?}");
        assert_eq!((t.mode_x[0], t.mode_x[6]), (Mode::Opens, Mode::Opens));
        assert!(t.velocity(0).0 < -20_000 && t.velocity(1).0 > -1_000);
        // The trench swallows what reaches it: its cells' speed over the
        // step, along their 92 km (µm a year × 1000 years × 92,000 m).
        let sunk: i64 = [0, 6]
            .iter()
            .map(|&i| -t.velocity(i).0 * log.dt_kyr * CELL_KM)
            .sum();
        let out = t.ledger.area_out as i64;
        assert!((out - sunk).abs() * 100 < sunk, "{out} {sunk}");
        assert!(t.damage(0) > 0 && t.damage(1) > 0 && t.damage(2) == 0);
        // At rest, the damage heals: by e in `heal_my`.
        let d0: i64 = (0..12).map(|i| t.damage(i)).sum();
        for _ in 0..10 {
            t.step(
                &s,
                Drive {
                    pull: false,
                    angle_deg: 0,
                },
                1000,
            );
        }
        let d1: i64 = (0..12).map(|i| t.damage(i)).sum();
        assert!(d1 < d0 && d1 * 100 > d0 * 85, "{d0} {d1}");
    }

    #[test]
    fn matter_is_kept_to_the_unit() {
        let s = Settings::default();
        let mut t = Tissue::new(
            Setup {
                cols: 12,
                rows: 8,
                continent: [8, 12, 2, 6],
                ..Setup::default()
            },
            &s,
        );
        for k in 0..12 {
            let log = t.step(
                &s,
                Drive {
                    pull: k < 9,
                    angle_deg: if k < 5 { 0 } else { 45 },
                },
                1000,
            );
            assert_eq!(
                (log.area_err, log.ocean_err, log.cont_err),
                (0, 0, 0),
                "{log:?}"
            );
        }
        // Something went down, and new floor was made.
        assert!(t.ledger.area_out > 0 && t.ledger.area_new > 0);
    }

    #[test]
    fn angles() {
        let (c, s) = angle(30);
        assert!(
            (c - 866_025).abs() < 50 && (s - 500_000).abs() < 50,
            "{c} {s}"
        );
    }
}
