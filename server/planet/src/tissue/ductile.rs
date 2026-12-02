//! The ductile strength under the brittle layer (step 1 of the hybrid
//! plan, 2 December 2026).
//!
//! Under the depth where its faults stop quaking, the rock still holds:
//! at each depth it carries the lesser of what friction holds there (the
//! same Coulomb law as above, pressed by the rock's weight: the
//! "semi-brittle" rock) and what it carries creeping at the rate it is
//! sheared. The strength envelope of the lithosphere (Goetze and Evans
//! 1979; Brace and Kohlstedt 1980; Kohlstedt, Evans and Mackwell 1995),
//! summed over its thickness and added to the brittle layer's.
//!
//! - **The ocean's mantle** creeps as dry olivine by dislocation creep
//!   (Hirth and Kohlstedt 2003: ε̇ = A σⁿ exp(−(E + PV)/RT), A = 1.1 × 10⁵
//!   MPa⁻ⁿ s⁻¹, n = 3.5, E = 530 kJ/mol; V = 15 cm³/mol, Dixon and Durham
//!   2018), at the temperature of the half-space that also sets the
//!   brittle depth (`brittle_m`): T = `T_m` erf(z / 2√(κt)).
//! - **A continent**: its brittle upper crust (20 km) as before, and its
//!   lower crust, down to its base, creeping as wet quartzite (Gleason
//!   and Tullis 1995: A = 1.1 × 10⁻⁴ MPa⁻⁴ s⁻¹, n = 4, E = 223 kJ/mol),
//!   on the continent's own steady geotherm: the crust's heat
//!   (`CRUST_HEAT_MW`) spread through it, the mantle's heat through the
//!   root (`ROOT_M`, `CONDUCTIVITY_MW`), the rigid model's numbers. The
//!   mantle under a continent is left out, as the plan has it (whether it
//!   is strong is the open "jelly sandwich" or "crème brûlée" question:
//!   Burov and Watts 2006; Jackson 2002).
//! - **The rate** is the link's slip over the shear zone that carries it
//!   (`ZONE_KM`), the slip of the step before (a band's rate), no less
//!   than a slow boundary's ([`FLOOR_UM`]).
//! - Opening or closing, the creep carries its differential stress;
//!   sliding, half of it (the largest shear). Friction keeps Anderson's
//!   three regimes ([`super::anderson`]), with the link's damaged μ: a
//!   damaged band is weak through its whole thickness.

use super::{ZONE_KM, anderson};
use crate::history::rigid_laws::{
    CONDUCTIVITY_MW, CONTINENT_BRITTLE_M, CONTINENT_KG, CRUST_HEAT_MW, DIFFUSION_M, FLAT_MY,
    OCEAN_KG, ROOT_M, brittle_m, erf_micro, exp_milli,
};

/// A link begins to creep at the rate of a slow plate boundary slipping
/// this much, µm a year (the slowest boundaries, 10 mm a year: Bird
/// 2003). A link that holds is weighed at this rate, a band at its own
/// slip of the step before when faster.
pub const FLOOR_UM: i64 = 10_000;
/// The rate of the reference profiles: 10⁻¹⁴ s⁻¹.
/// A slip of a µm a year over [`ZONE_KM`] is this many billionths of it:
/// 10⁻⁶ m / 31,557,600 s / 5,000 m / 10⁻¹⁴ s⁻¹ = 6.3376 × 10⁻⁴.
const RATIO_NANO_PER_UM: i64 = 633_762 * 5 / ZONE_KM;
/// Olivine (dry, dislocation creep): `(10⁻¹⁴ / A)^(1/n)`, kPa ×10¹⁰, n R
/// mJ/mol/K, E mJ/mol, V mm³/mol... as `E + P V` in mJ/mol with P in kPa
/// (kPa × 15 cm³/mol = 15 mJ/mol).
const OLIVINE_PRE: i128 = 36_275_000; // 3.6275 × 10⁻³ kPa, ×10¹⁰
const OLIVINE_NR: i64 = 29_099; // 3.5 × 8.314 J/mol/K, mJ
const OLIVINE_E: i64 = 530_000_000;
const OLIVINE_V: i64 = 15;
/// Wet quartzite: `(10⁻¹⁴ / A)^(1/n)` (3.0878 kPa), ×10¹⁰; n R; E.
const QUARTZ_PRE: i128 = 30_878_000_000;
const QUARTZ_NR: i64 = 33_256; // 4 × 8.314
const QUARTZ_E: i64 = 223_000_000;
/// The ocean's ductile layer is summed to this depth, m (the plate
/// model's base, Parsons and Sclater 1977), a continent's to its crust's
/// base.
const OCEAN_BASE_M: i64 = 125_000;
const SLICE_M: i64 = 1_000;
const G_MM: i64 = 9_810;

/// A slice of a column under the brittle layer: its thickness, m, the
/// rock's weight on it, kPa, what it carries creeping at the reference
/// rate, kPa, and whether it is quartz (else olivine).
#[derive(Debug, Clone, Copy)]
struct Slice {
    dz: i64,
    weight: i64,
    creep: i64,
    quartz: bool,
}

/// The columns: the ocean's floor of each age to [`FLAT_MY`], then a
/// continent's.
#[derive(Debug, Clone)]
pub struct Columns(Vec<Vec<Slice>>);

/// The creep strength at the reference rate, kPa: `pre × e^x`, x = (E + P
/// V) / (n R T), T in kelvin.
fn creep_kpa(quartz: bool, weight_kpa: i64, t_c: i64) -> i64 {
    let t = t_c + 273;
    let (pre, nr, e) = if quartz {
        (QUARTZ_PRE, QUARTZ_NR, QUARTZ_E)
    } else {
        (OLIVINE_PRE, OLIVINE_NR, OLIVINE_E + OLIVINE_V * weight_kpa)
    };
    let x = i128::from(e) * 1000 / (i128::from(nr) * i128::from(t.max(1)));
    let ex = i128::from(exp_milli(x.min(30_000) as i64));
    (ex * pre / 10_000_000_000_000).min(i128::from(i64::MAX / 4)) as i64
}

impl Columns {
    /// The columns, with the brittle law's `erfinv` (`erf⁻¹(600 / ΔT)`),
    /// over a mantle at `mantle_k` °C.
    pub fn new(erfinv: i64, mantle_k: i64) -> Self {
        let mut cols = Vec::new();
        for age in 0..=FLAT_MY {
            let top = brittle_m(age, erfinv);
            // 2 √(κt), m.
            let width = 2 * DIFFUSION_M * (age * 1_000_000).isqrt() / 1000;
            let temp = |z: i64| {
                if width == 0 {
                    mantle_k
                } else {
                    mantle_k * erf_micro(z * 1_000_000 / width) / 1_000_000
                }
            };
            cols.push(slices(top, OCEAN_BASE_M, |z| {
                let w = OCEAN_KG * G_MM * z / 1_000_000;
                (w, creep_kpa(false, w, temp(z)), false)
            }));
        }
        let h = i64::from(crate::history::CONTINENT_THICK) * 100;
        let temp = continent_temp(h, mantle_k);
        cols.push(slices(CONTINENT_BRITTLE_M, h, |z| {
            let w = CONTINENT_KG * G_MM * z / 1_000_000;
            (w, creep_kpa(true, w, temp(z)), true)
        }));
        Self(cols)
    }

    /// The column of a wall: ocean floor of an age, or a continent.
    pub fn index(continental: bool, age_my: i64) -> usize {
        if continental {
            (FLAT_MY + 1) as usize
        } else {
            age_my.clamp(0, FLAT_MY) as usize
        }
    }

    /// What a column holds under its brittle layer, kg a m (the force
    /// over g, as `shear_kg_m`): at each depth the lesser of friction
    /// (`friction` ppm of the rock's weight) and creep (`share` ppm of the
    /// creep's differential stress at the rate, the factors `rate` from
    /// [`rate_factors`]).
    pub fn holds(&self, col: usize, friction: i64, share: i64, rate: (i64, i64)) -> i64 {
        let mut sum = 0_i128;
        for s in &self.0[col] {
            let f = i128::from(s.weight) * i128::from(friction) / 1_000_000;
            let r = if s.quartz { rate.1 } else { rate.0 };
            let c = i128::from(s.creep) * i128::from(r) / 1_000_000 * i128::from(share) / 1_000_000;
            sum += f.min(c) * i128::from(s.dz);
        }
        // kPa × m = 1000 N a m; over g.
        (sum * 1_000_000 / i128::from(G_MM)) as i64
    }
}

/// A continent's steady geotherm, °C at a depth in m, for a crust `h_m`
/// thick over a mantle at `mantle_k` °C: heat A h made in its crust (the
/// same heat a m³ as a continent's whole crust, [`CRUST_HEAT_MW`]), the
/// mantle's heat qm through its root L to the mantle's temperature: qm =
/// (Tm − A h / 2k) k / L; in the crust, T = (qs z − A h z² / 2h) / k,
/// qs = qm + A h.
pub(crate) fn continent_temp(h_m: i64, mantle_k: i64) -> impl Fn(i64) -> i64 {
    let h = h_m.max(1);
    let whole = i64::from(crate::history::CONTINENT_THICK) * 100;
    // A h, µW a m².
    let ah = CRUST_HEAT_MW * 1000 * h / whole;
    let k = CONDUCTIVITY_MW;
    let qm_x1000 = (mantle_k * 1000 - ah * h / (2 * k)) * k / ROOT_M;
    let qs_x1000 = qm_x1000 + ah;
    move |z: i64| (qs_x1000 * z - ah * z * z / (2 * h)) / (k * 1000)
}

/// The slices under `top`, m, down to `base`: `at(z)` gives the weight,
/// the creep and the rock at a slice's middle.
fn slices(top: i64, base: i64, at: impl Fn(i64) -> (i64, i64, bool)) -> Vec<Slice> {
    let mut out = Vec::new();
    let mut z = top;
    while z < base {
        let next = ((z / SLICE_M) + 1) * SLICE_M;
        let dz = next.min(base) - z;
        let (weight, creep, quartz) = at(z + dz / 2);
        out.push(Slice {
            dz,
            weight,
            creep,
            quartz,
        });
        z += dz;
    }
    out
}

/// `x` (ppm) to the power `1/n`, n = 7/2 (olivine) or 4 (quartz), ppm.
fn root_ppm(x: i128, quartz: bool) -> i64 {
    let one = 1_000_000_i128;
    let power = |r: i128| {
        let mut p = one;
        for _ in 0..(if quartz { 4 } else { 7 }) {
            p = p * r / one;
        }
        p
    };
    // r⁴ = x, or r⁷ = x².
    let goal = if quartz { x } else { x * x / one };
    let (mut lo, mut hi) = (1_i128, 1_000_000_000_i128);
    while hi - lo > 1 {
        let mid = i128::midpoint(lo, hi);
        if power(mid) <= goal {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo as i64
}

/// The creep's stress at a link slipping `slip_um` µm a year (no less
/// than [`FLOOR_UM`]), over the reference rate's: olivine's and quartz's,
/// ppm ((ε̇ / ε̇₀)^(1/n)).
pub fn rate_factors(slip_um: i64) -> (i64, i64) {
    let ratio_ppm = i128::from(slip_um.max(FLOOR_UM)) * i128::from(RATIO_NANO_PER_UM) / 1000;
    (root_ppm(ratio_ppm, false), root_ppm(ratio_ppm, true))
}

/// A link's ductile strength, kg a m, against opening, closing and
/// sliding: the mean of its two walls' columns, at friction `mu` ppm and
/// the rate factors `rate`.
pub fn link_kgm(cols: &Columns, walls: [usize; 2], mu: i64, rate: (i64, i64)) -> [i64; 3] {
    let (o, c, s) = anderson(mu);
    let mut out = [0_i64; 3];
    for (k, (f, share)) in [(o, 1_000_000), (c, 1_000_000), (s, 500_000)]
        .into_iter()
        .enumerate()
    {
        out[k] = i64::midpoint(
            cols.holds(walls[0], f, share, rate),
            cols.holds(walls[1], f, share, rate),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::rigid_laws::{MANTLE_K, MECHANICAL_C, erfinv_micro};

    fn cols() -> Columns {
        Columns::new(erfinv_micro(MECHANICAL_C * 1_000_000 / MANTLE_K), MANTLE_K)
    }

    /// Olivine at 600 °C under 42 km creeps at some gigapascals at 10⁻¹⁴ s⁻¹;
    /// at 1,000 °C at a few megapascals (the envelopes of Kohlstedt et al. 1995).
    #[test]
    fn olivine_creeps_as_measured() {
        let w = OCEAN_KG * G_MM * 42_000 / 1_000_000;
        let cold = creep_kpa(false, w, 600);
        assert!((2_000_000..20_000_000).contains(&cold), "{cold}");
        let hot = creep_kpa(false, w, 1000);
        assert!((1_000..30_000).contains(&hot), "{hot}");
        // Wet quartz at 400 °C: some tens of MPa.
        let q = creep_kpa(true, 0, 400);
        assert!((20_000..200_000).contains(&q), "{q}");
    }

    /// The ductile layer adds to the brittle one: under old floor about
    /// as much again at μ = 0.1; nothing under the ridge; more the faster
    /// it is sheared, but little (the creep goes as the rate to 1/3.5);
    /// less where the band is damaged.
    #[test]
    fn the_ductile_layer_holds() {
        let c = cols();
        let slow = rate_factors(0);
        assert_eq!(slow, rate_factors(FLOOR_UM));
        let old = link_kgm(&c, [80, 80], 100_000, slow);
        // The brittle layer at 80 My, opening: 0.173 ρ H² / 2, H = 41.9 km.
        let brittle = 173 * 3_300 * 41_900_i64 * 41_900 / 2 / 1000;
        assert!(
            old[0] > brittle / 2 && old[0] < brittle * 2,
            "{old:?} {brittle}"
        );
        assert!(old[2] < old[0] && old[0] < old[1], "{old:?}");
        let ridge = link_kgm(&c, [0, 0], 100_000, slow);
        assert!(ridge[0] * 20 < old[0], "{ridge:?}");
        let fast = link_kgm(&c, [80, 80], 100_000, rate_factors(100_000));
        assert!(
            fast[0] > old[0] && fast[0] * 10 < old[0] * 13,
            "{fast:?} {old:?}"
        );
        let damaged = link_kgm(&c, [80, 80], 30_000, slow);
        assert!(damaged[0] * 2 < old[0], "{damaged:?}");
        // A continent's lower crust holds, less than old floor's mantle.
        let cont = Columns::index(true, 0);
        let land = link_kgm(&c, [cont, cont], 100_000, slow);
        assert!(land[0] > 0 && land[0] < old[0], "{land:?}");
    }

    #[test]
    fn roots() {
        assert_eq!(root_ppm(16_000_000, true), 2_000_000);
        // 10^(1/3.5) = 1.9307.
        assert!((root_ppm(10_000_000, false) - 1_930_698).abs() < 5);
    }
}
