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
//! - **The reserve toward the word** (lot 3b, 20 December 2026): the
//!   share of its own opinion it keeps against what it is told, read as
//!   the weight a stranger's word takes against an equally sure opinion
//!   of its own (Bailey et al. 2023, 346 measures: mean 0.39), spread on
//!   its logit. Low in the child (Harris et al. 2018): a newborn leans
//!   toward the word, the lean fading to nothing as it grows up. A word
//!   lived as told lowers it, one found false raises it (Fetchenhauer and
//!   Dunning 2010): its learnt part, by what its trust book learns. Read
//!   once, in the word's law ([`crate::memory::word_share`]), never as a
//!   multiplier of the book.
//! - **The tolerance of the unknown** (lot 3c, 21 December 2026): where
//!   one draws in a wide belief, and nothing else
//!   ([`super::belief::drawn`]): a rank moved up or down, in thousandths
//!   of the belief's deviation (Hauser et al. 2017: a continuous trait;
//!   the scale is réglé). High in the young, lower with age (Tymula et al.
//!   2012: adolescents tolerate the unknown more than adults): the birth
//!   point slides with age ([`super::Mind::tolerance_milli`]). Nothing
//!   moves its learnt part yet (a risky choice that paid, or cost, comes
//!   with the choice's own lot); it comes back like the others.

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
    pub(super) fn z(self) -> i64 {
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
    /// Its reserve toward the word: read as the weight a stranger's word
    /// takes, in per mille (lot 3b).
    pub(super) word: Dial,
    /// Its tolerance of the unknown: read in thousandths of a belief's
    /// deviation (lot 3c).
    pub(super) unknown: Dial,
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
            word: Dial::born(normal_milli(seed, purpose::WORD_RESERVE, key)),
            unknown: Dial::born(normal_milli(seed, purpose::UNKNOWN_TOLERANCE, key)),
        }
    }

    /// A season gone (the law of return): every dial's learnt part closes
    /// the content's share of itself.
    pub(super) fn season(&mut self, rules: &Content) {
        let share = rules.needs.temperament.return_permille;
        self.patience.settle(share);
        self.loss.settle(share);
        self.word.settle(share);
        self.unknown.settle(share);
    }

    /// A word lived (lot 3b): `right` and `wrong` in hundredths of a unit,
    /// as the trust book learnt them; the reserve's learnt part moves by
    /// the content's step a unit, down for a word as told (the word
    /// weighs more), up for one found false.
    pub(super) fn word_lived(&mut self, rules: &Content, (right, wrong): (u64, u64)) {
        let step = i64::from(rules.needs.temperament.word_step_milli);
        let units = i64::try_from(right).unwrap_or(0) - i64::try_from(wrong).unwrap_or(0);
        let moved = i64::from(self.word.learnt) + step * units / 100;
        self.word.learnt = i32::try_from(moved.clamp(-STRAY, STRAY)).unwrap_or(0);
    }
}

/// The weight `median` (percent) moved by `z` thousandths of a deviation
/// of `sigma` thousandths on its logit, in per mille: the odds times `e`
/// to the `sigma` × `z`.
pub(super) fn weight_permille(median: u32, sigma: u32, z: i64) -> u32 {
    let median = u64::from(median.clamp(1, 99));
    let odds = median * 1_000_000 / (100 - median);
    let odds = odds * exp_milli(i64::from(sigma) * z / 1000) / 1000;
    u32::try_from(odds * 1000 / (1_000_000 + odds)).unwrap_or(1000)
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

    #[test]
    fn the_word_weighs_its_median_at_the_middle_and_more_leaning_toward_it() {
        assert!((385..=391).contains(&weight_permille(39, 800, 0)));
        assert!(weight_permille(39, 800, 1000) > 500);
        assert!(weight_permille(39, 800, -1000) < 250);
    }
}
