//! The temperament's dials (decision v3 § 7, lot 2, 19 December 2026; the
//! project lead: « pour tout le reste, je suis d'accord, vas-y »).
//!
//! **One law for every dial**: each body has a birth point, drawn from the
//! run's seed and its id, and a learnt part that life moves; the learnt
//! part comes back toward the birth point, a share a season
//! (`temperament.return_permille`, réglé; Roberts and Del Vecchio 2000:
//! traits hold, and hold more with age). Nothing moves a learnt part yet:
//! the hardships of a childhood (the patience) and what the kit and the
//! tales teach of owning (the fear of losing) come with their own lots.
//! The Willpower is no dial: it never comes back ([`super::willpower`]).
//!
//! - **The patience**: how much tomorrow counts, the discount of what
//!   lasts (a stay, a fire's nights): a better journée this many
//!   thousandths of a season ahead is worth half of one now. Its birth
//!   point leans with the Willpower at birth (r ≈ 0.25, Shamosh and Gray
//!   2008), spread on a logarithm (Odum 2011: a stable trait).
//! - **The fear of losing**: how much losing what it holds and what is
//!   tied to it weighs against the same gain, in percent (Brown et al.
//!   2024: median 1.69; Gächter et al. 2022: half of the people between
//!   1.33 and 3). Read only on what it holds: its food laid, its fire, its
//!   ties, its own life ([`super::whose`]).

use crate::BodyId;
use crate::content::Content;
use crate::r#gen::scatter::{self, purpose};

/// One dial: where a body stands among all, a birth point and the learnt
/// part life adds to it, in thousandths of a deviation on the dial's
/// logarithm; the content gives the median and the spread it is read at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Dial {
    /// Its birth point.
    birth: i32,
    /// What life added to it (or took), coming back toward nothing.
    learnt: i32,
}

impl Dial {
    /// A dial at its birth point `z`.
    fn born(z: i64) -> Self {
        Self {
            birth: i32::try_from(z).unwrap_or(0),
            learnt: 0,
        }
    }

    /// Where it stands now, in thousandths of a deviation.
    fn z(self) -> i64 {
        i64::from(self.birth) + i64::from(self.learnt)
    }

    /// Its value now, read at `median` and the spread `sigma` (thousandths
    /// of the logarithm's deviation).
    pub(super) fn at(self, median: u32, sigma: u32) -> u32 {
        spread(median, sigma, self.z())
    }

    /// A season gone: the learnt part closes `permille` of itself.
    fn settle(&mut self, permille: u32) {
        let back = i64::from(self.learnt) * i64::from(permille.min(1000)) / 1000;
        self.learnt = i32::try_from(i64::from(self.learnt) - back).unwrap_or(0);
    }
}

/// A body's dials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Dials {
    /// Its patience: read in thousandths of a season (the half-value's
    /// delay).
    pub(super) patience: Dial,
    /// Its fear of losing: read in percent of a gain.
    pub(super) loss: Dial,
}

impl Dials {
    /// The dials of `id` born with the innate will `innate`, from the
    /// run's seed (decision lot 2): each on its logarithm, around the
    /// content's median, the patience leaning with the Willpower at birth.
    pub(super) fn born(rules: &Content, seed: u64, id: BodyId, innate: u8) -> Self {
        let t = &rules.needs.temperament;
        let key = u64::from(id.0);
        let r = i64::from(t.patience_will_milli.min(1000));
        let own = normal_milli(seed, purpose::PATIENCE, key);
        let lean = super::willpower::patience_lean_milli(rules, innate);
        Self {
            patience: Dial::born((r * lean + (1_000_000 - r * r).isqrt() * own) / 1000),
            loss: Dial::born(normal_milli(seed, purpose::LOSS_FEAR, key)),
        }
    }

    /// A season gone (the law of return): every dial's learnt part closes
    /// the content's share of itself.
    pub(super) fn season(&mut self, rules: &Content) {
        let share = rules.needs.temperament.return_permille;
        self.patience.settle(share);
        self.loss.settle(share);
    }
}

/// `median` times `e` to the `sigma` × `z` (both in thousandths): a point
/// on a logarithmic spread.
fn spread(median: u32, sigma: u32, z: i64) -> u32 {
    let x = i64::from(sigma) * z / 1000;
    u32::try_from(u64::from(median) * exp_milli(x) / 1000).unwrap_or(u32::MAX)
}

/// The most a draw strays, in thousandths of a deviation: three.
const STRAY: i64 = 3000;

/// A standard normal draw from the run's `seed`, `what` and `key`, in
/// thousandths, within three deviations: the sum of twelve even draws less
/// six (Irwin–Hall), in integers (the same on every machine, D24).
pub(super) fn normal_milli(seed: u64, what: u64, key: u64) -> i64 {
    let sum: i64 = (0..12_u64)
        .map(|i| i64::try_from(scatter::roll(seed, what, &[key, i]) % 1_000_000).unwrap_or(0))
        .sum();
    (sum / 1000 - 6000).clamp(-STRAY, STRAY)
}

/// `e` to the `x` thousandths, in thousandths (`x` within ±10,000): two to
/// `x` log2 e, its fraction by eighths, straight between.
pub(super) fn exp_milli(x: i64) -> u64 {
    // 2^(k/8), k = 0 to 8, in millionths.
    const EIGHTHS: [u64; 9] = [
        1_000_000, 1_090_508, 1_189_207, 1_296_840, 1_414_214, 1_542_211, 1_681_793, 1_834_008,
        2_000_000,
    ];
    let doublings = x.clamp(-10_000, 10_000) * 1443 / 1000;
    let (whole, part) = (doublings.div_euclid(1000), doublings.rem_euclid(1000));
    let i = usize::try_from(part / 125).unwrap_or(7).min(7);
    let r = u64::try_from(part % 125).unwrap_or(0);
    let v = EIGHTHS[i] + (EIGHTHS[i + 1] - EIGHTHS[i]) * r / 125;
    let v = if whole >= 0 {
        v << whole.min(40)
    } else {
        v >> (-whole).min(63)
    };
    v / 1000
}

/// Where a standard normal leaves `permille` of its draws below, in
/// thousandths of a deviation (the probit), straight between its
/// quantiles, within three deviations.
pub(super) fn probit_milli(permille: u64) -> i64 {
    // (per mille below, z in thousandths), the lower half; the upper is
    // its mirror.
    const LOW: [(u64, i64); 14] = [
        (1, -3090),
        (5, -2576),
        (10, -2326),
        (25, -1960),
        (50, -1645),
        (100, -1282),
        (150, -1036),
        (200, -842),
        (250, -674),
        (300, -524),
        (350, -385),
        (400, -253),
        (450, -126),
        (500, 0),
    ];
    let p = permille.min(1000);
    if p > 500 {
        return -probit_milli(1000 - p);
    }
    if p <= LOW[0].0 {
        return LOW[0].1;
    }
    let k = LOW
        .iter()
        .position(|&(q, _)| q >= p)
        .unwrap_or(LOW.len() - 1);
    let ((p0, z0), (p1, z1)) = (LOW[k - 1], LOW[k]);
    let span = i64::try_from(p1 - p0).unwrap_or(1).max(1);
    z0 + (z1 - z0) * i64::try_from(p - p0).unwrap_or(0) / span
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_learnt_part_comes_back_toward_the_birth_point() {
        let mut d = Dial::born(500);
        d.learnt = 1000;
        d.settle(500);
        assert_eq!(d.z(), 1000);
        d.settle(500);
        assert_eq!(d.z(), 750);
        assert_eq!(d.at(169, 0), 169, "no spread, the median");
    }
}
