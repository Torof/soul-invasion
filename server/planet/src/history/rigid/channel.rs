//! The lower crust's flow (step 5 of the hybrid plan, 2 December 2026;
//! carried from the archived tissue to the rigid model's columns at step
//! R2 of the rigid plan, 3 December 2026).
//!
//! A thickened crust stands higher than the crust around it (Airy
//! isostasy), so at the same depth the rock under it presses harder.
//! Under its brittle upper crust its lower crust creeps, and that
//! difference of pressure drives it sideways toward the thinner crust,
//! in a channel between the upper crust and the mantle: a Poiseuille
//! flow, the velocity nothing at the channel's top and base (Bird 1991,
//! "Lateral extrusion of lower crust from under high topography, in the
//! isostatic limit"; Clark and Royden 2000, "Topographic ooze").
//!
//! - **The channel** of a column runs from the brittle crust's base
//!   ([`CONTINENT_BRITTLE_M`]) to its crust's base, in slices of a km.
//! - **Its temperature** at each depth is the continent's steady
//!   geotherm for that thickness ([`continent_temp`]): a thicker crust
//!   makes more heat and its base lies deeper, so it is hotter. (The real
//!   geotherm of a crust just thickened lags by its heating time, 10 to
//!   50 My: the law lets such a crust flow somewhat early. Following it
//!   would need a heat state a cell.)
//! - **Its creep** is the wet quartzite's of the ductile columns (Gleason
//!   and Tullis 1995: ε̇ = A σⁿ e^(−E/RT), n = 4), in simple shear γ̇ =
//!   3^((n+1)/2) A τⁿ e^(−E/RT) (Ranalli 1995).
//! - **The flow**: the shear stress is linear across the channel, τ(z) =
//!   G (z − z₀), z₀ where the velocity comes back to nothing at the base;
//!   the flux a metre of side is q = Gⁿ Φ(h), Φ the channel's creep summed
//!   ([`psi`]). G = ρc g α Δh / L, the weight of the difference of
//!   surface (α = [`ISOSTASY_M`]).
//! - **Between two columns** of different thickness, the flux of a steady
//!   flow along the way: q = C (∫ Φ(h)^(1/4) dh / L)⁴ from the thinner to
//!   the thicker (Kirchhoff's transform): the thin column's narrow, cold
//!   channel holds the flux back.
//!
//! Only between columns of light crust across a side (continents and
//! arcs, thicker than [`LIGHT_THICK`]): oceanic lithosphere is cold and
//! strong, a wall to the channel (as the Sichuan basin is to eastern
//! Tibet's: Clark and Royden 2000). It replaces the rule that a pile past
//! 60 km gave a quarter of its excess to its neighbours, whatever they
//! were.

use super::forces::CONTINENT_BRITTLE_M;
use super::{CONDUCTIVITY_MW, CRUST_HEAT_MW, ROOT_M, exp_milli};
use crate::history::ISOSTASY_M;

/// Crust this thick is too light to go down, tenths of a km (Cloos 1993:
/// about 15 km): a continent's or an arc's, a channel's wall else.
pub(crate) const LIGHT_THICK: u16 = 150;

/// A continent's steady geotherm, °C at a depth in m, for a crust `h_m`
/// thick over a mantle at `mantle_k` °C: heat A h made in its crust (the
/// same heat a m³ as a continent's whole crust, [`CRUST_HEAT_MW`]), the
/// mantle's heat qm through its root L to the mantle's temperature: qm =
/// (Tm − A h / 2k) k / L; in the crust, T = (qs z − A h z² / 2h) / k,
/// qs = qm + A h. (Carried from the tissue's `ductile.rs`.)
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

/// The quartzite's E / R, K (223 kJ/mol over 8.314 J/mol/K).
const E_OVER_R_K: i64 = 26_822;
/// The reference temperature of the creep's factor, K.
const T_REF_K: i64 = 1_000;
/// Positions in the channel, m a unit (10 m).
const UNIT_M: i64 = 10;
/// The flux's factor, × 10⁻¹³ thousandths of a m² a year for `(ΔP / L / 10⁶)⁴` (ΔP in
/// [`Table`]'s units, L in km): ρc g α (2,800 × 9.81 × 0.150, 4.120
/// megapascals a km of slope) to the fourth, times the creep's factor 3^(5/2) A
/// e^(−E / R Tref) (A = 1.1 × 10⁻⁴ MPa⁻⁴ s⁻¹, Tref = 1,000 K: 3.850 ×
/// 10⁻¹⁵ MPa⁻⁴ s⁻¹), times a year in seconds and a km² in m², times the
/// units' 10⁻¹³ (positions in units of 10 m to the fifth power, in km;
/// the creep in thousandths) and [`psi`]'s 10⁻⁶ to the fourth: 3.5013 ×
/// 10⁻³⁶ for ΔP / L, 3.5013 × 10⁻¹² for it over 10⁶.
const FLUX_E16: i128 = 35_013;

/// The creep's exponent at `t_c` °C over the reference's, thousandths:
/// 1000 E/R (1/Tref − 1/T).
fn activation_milli(t_c: i64) -> i64 {
    let t = (t_c + 273).max(1);
    E_OVER_R_K * (t - T_REF_K) / t
}

/// A column of crust `h_m` thick over a mantle at `mantle_c` °C: the
/// fourth root of its channel's creep Φ, × 10⁶ over (3^(5/2) A e^(−E/R
/// Tref) 10⁻¹³)^(1/4) (see [`FLUX_E16`]). Nothing when its crust is no
/// thicker than its brittle part.
pub(crate) fn psi(h_m: i64, mantle_c: i64) -> i128 {
    let top = CONTINENT_BRITTLE_M;
    let n = (h_m - top) / 1000;
    if n <= 0 {
        return 0;
    }
    let bot = top + n * 1000;
    let temp = continent_temp(h_m, mantle_c);
    // Each slice's middle (units) and creep's exponent.
    let mids: Vec<(i64, i64)> = (0..n)
        .map(|k| {
            let z = top + 500 + k * 1000;
            (z / UNIT_M, activation_milli(temp(z)))
        })
        .collect();
    let x_max = mids.iter().map(|m| m.1).max().unwrap_or(0);
    // The creep relative to the hottest slice's, thousandths.
    let c: Vec<i128> = mids
        .iter()
        .map(|&(_, x)| i128::from(exp_milli(x - x_max)))
        .collect();
    let pow4 = |d: i128| d * d * d * d.abs();
    // z₀: the sum of the creep times (z − z₀)|z − z₀|³ falls as z₀
    // deepens; it is nothing where the base's velocity is.
    let sum_at = |z0: i64| -> i128 {
        mids.iter()
            .zip(&c)
            .map(|(&(z, _), &ci)| ci * pow4(i128::from(z - z0)))
            .sum()
    };
    let (mut lo, mut hi) = (top / UNIT_M, bot / UNIT_M);
    while hi - lo > 1 {
        let mid = i64::midpoint(lo, hi);
        if sum_at(mid) > 0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let z0 = lo;
    let b = bot / UNIT_M;
    let s: i128 = mids
        .iter()
        .zip(&c)
        .map(|(&(z, _), &ci)| i128::from(b - z) * ci * pow4(i128::from(z - z0)))
        .sum::<i128>()
        .abs();
    let root = s.isqrt().isqrt();
    // e^(x_max / 4000) × 10⁶ (e^6.908 = 1,000, and the thousandths).
    root * i128::from(exp_milli(x_max / 4 + 6_908))
}

/// [`psi`] summed over the crust's thickness, a value a km from 0 up, for
/// one mantle: P(h) = ∫ ψ dh, h in km.
pub(crate) struct Table {
    mantle_c: i64,
    cum: Vec<i128>,
}

impl Table {
    /// An empty table over a mantle at `mantle_c` °C.
    pub(crate) fn new(mantle_c: i64) -> Self {
        Self {
            mantle_c,
            cum: vec![0],
        }
    }

    /// P at `h_m` (linear between whole km), the table grown as needed.
    /// The channel ends at the continent's root ([`ROOT_M`]): deeper, the
    /// crust would lie in the convecting mantle, no longer in a channel
    /// between two walls (only a cell almost all squeezed away at a
    /// trench gets there); past it, P goes on at the root's ψ, a flux that
    /// levels any pair within a step.
    pub(crate) fn at(&mut self, h_m: i64) -> i128 {
        let h = h_m.max(0);
        if h > ROOT_M {
            let below = self.at(ROOT_M);
            let last = psi(ROOT_M, self.mantle_c);
            return below + last * i128::from(h - ROOT_M) / 1000;
        }
        let km = (h / 1000) as usize;
        while self.cum.len() < km + 2 {
            let k = self.cum.len() as i64;
            let step = i128::midpoint(
                psi((k - 1) * 1000, self.mantle_c),
                psi(k * 1000, self.mantle_c),
            );
            let last = self.cum[self.cum.len() - 1];
            self.cum.push(last + step);
        }
        let (a, b) = (self.cum[km], self.cum[km + 1]);
        a + (b - a) * i128::from(h % 1000) / 1000
    }

    /// The flux from a crust `hi_m` thick to one `hj_m` thick, cells
    /// `dist_km` apart, thousandths of a m² a year (of a m³ a year a
    /// metre of side); nothing when `hi_m` is the thinner.
    pub(crate) fn flux_mm2(&mut self, hi_m: i64, hj_m: i64, dist_km: i64) -> i64 {
        if hi_m <= hj_m {
            return 0;
        }
        let dp = self.at(hi_m) - self.at(hj_m);
        let y = dp / i128::from(dist_km.max(1)) / 1_000_000;
        let y2 = y.saturating_mul(y);
        let q = y2.saturating_mul(y2).saturating_mul(FLUX_E16) / 10_000_000_000_000;
        q.min(i128::from(i64::MAX)) as i64
    }
}

/// A pair's exchange may move at most this share of what would level
/// it in one tick, a divisor (a column has up to six sides counted in
/// its frame: the explicit step stays below levelling, never past it).
/// A numerical guard of ours, not a law: it binds only where the flow
/// levels a pair within a tick (a plateau past ~60 km).
const LEVEL_SHARE: i64 = 6;

/// What flows over `ticks` (of [`super::TICKS_MY`] a My) from a column of
/// light crust `hi` thick to a thinner one `hj` thick (tenths of a km),
/// their areas km², the side between them and their centres' distance,
/// km: km³ (nothing when `hi` is not the thicker).
pub(crate) fn exchange_km3(
    t: &mut Table,
    (hi, hj): (i64, i64),
    (ai, aj): (i64, i64),
    (side_km, dist_km): (i64, i64),
    ticks: i64,
) -> i64 {
    if hi <= hj {
        return 0;
    }
    let q = i128::from(t.flux_mm2(hi * 100, hj * 100, dist_km));
    let v = q * i128::from(side_km) * i128::from(ticks) / i128::from(super::TICKS_MY * 1000);
    let level =
        i128::from(hi - hj) * i128::from(ai) * i128::from(aj) / i128::from((ai + aj).max(1)) / 10;
    v.min(level / i128::from(LEVEL_SHARE)) as i64
}

/// [`ISOSTASY_M`] used as the channel's α: kept here to say the flux's
/// factor ([`FLUX_E16`]) assumes it.
const _: () = assert!(ISOSTASY_M == 150);

#[cfg(test)]
mod tests {
    use super::super::MANTLE_K;
    use super::*;

    /// A pair of columns levels toward each other and keeps its volume:
    /// a plateau beside a shield gives it crust over a My, never more
    /// than levels them; a shield beside a shield gives none.
    #[test]
    fn a_pair_levels_and_keeps_its_volume() {
        let mut t = Table::new(MANTLE_K + 200);
        let a = 8_500;
        let one_my = super::super::TICKS_MY;
        let v = exchange_km3(&mut t, (650, 500), (a, a), (92, 92), one_my);
        // ~92 km a My over the thinner cell would overshoot: a sixth of
        // levelling (7.5 km over 8,500 km²) in the step.
        assert_eq!(v, 15 * a / 2 / 6, "{v}");
        // Over a thousandth of a My, the flux itself: ~92 m over the
        // thinner cell, ~780 km³.
        let v = exchange_km3(&mut t, (650, 500), (a, a), (92, 92), one_my / 1000);
        assert!((700..900).contains(&v), "{v}");
        assert_eq!(
            exchange_km3(&mut t, (500, 650), (a, a), (92, 92), one_my),
            0
        );
        assert_eq!(
            exchange_km3(&mut t, (350, 350), (a, a), (92, 92), one_my),
            0
        );
        // 50 km by 35 km: a few m a My over the cell, some 25 km³.
        let shield = exchange_km3(&mut t, (500, 350), (a, a), (92, 92), one_my);
        assert!((10..60).contains(&shield), "{shield}");
    }

    /// The flux across a side of 92 km gives the thinner cell, m a My.
    fn gain(t: &mut Table, hi: i64, hj: i64) -> i64 {
        // q over the 92 km side, a My, over the cell's 92 × 92 km.
        t.flux_mm2(hi * 1000, hj * 1000, 92) * 1_000 / 92_000
    }

    /// A shield stays, a high plateau levels out: over a mantle 200 K
    /// hotter than today's, 50 km of crust beside 35 km moves a few m a
    /// My, 65 km beside 50 km some tens of km a My (Bird 1991: negligible
    /// under shields, very significant under high plateaus). The numbers
    /// of the study's Python prototype, the same law in floats: 4 m a My,
    /// 93 km a My, 127 km a My.
    #[test]
    fn a_shield_stays_a_plateau_flows() {
        let mut t = Table::new(MANTLE_K + 200);
        let flat = gain(&mut t, 35, 35);
        let shield = gain(&mut t, 50, 35);
        let plateau = gain(&mut t, 65, 50);
        let steep = gain(&mut t, 65, 35);
        println!("35/35 {flat}, 50/35 {shield}, 65/50 {plateau}, 65/35 {steep} m a My");
        assert_eq!(flat, 0);
        assert!((2..=8).contains(&shield), "{shield}");
        assert!((70_000..=120_000).contains(&plateau), "{plateau}");
        assert!((95_000..=160_000).contains(&steep), "{steep}");
        // Today's mantle: the same plateau flows less.
        let mut today = Table::new(MANTLE_K);
        assert!(gain(&mut today, 65, 50) < plateau);
    }
}
