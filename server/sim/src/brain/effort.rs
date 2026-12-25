//! What its effort costs a body, as it believes it (K13, 3 December 2026;
//! the project lead: « un mélange des deux… une connaissance innée et
//! ensuite une connaissance apprise »). Before, every mind read the
//! world's law of a tile walked and an hour gathered.
//!
//! - **Innate, rough**: at its birth (or adoption) a body believes the
//!   cost of its resting journée, of a tile walked and of an hour gathered
//!   as the law gives them for its size, each off by its own draw, from
//!   0.7 to 1.3 times (per mille factors, [`INNATE_LOW`] to
//!   [`INNATE_HIGH`]). The felt exertion, the tiredness of D61, stays
//!   innate and exact: only the estimate before acting is believed.
//! - **Learnt, by the hunger that follows**: at each dawn, a body that was
//!   thin at the dusk before and is thin still feels what its journée
//!   spent (what it ate, and how much thinner it got: the same reading as
//!   its need, O11). It sets that against what it believed the journée
//!   would cost (its rest, the tiles it walked, the hours it gathered) and
//!   moves each belief by its share of the error: the delta rule
//!   (Rescorla and Wagner 1972; Widrow and Hoff 1960), each cue present
//!   taking the blame in proportion to its weight. Days of much walking
//!   and days of much gathering tell the two apart over time.
//! - **Not told**: a cost of effort is not a thing said at a fire.
//!
//! Simplified, said: what the hands make and the fever burn are not cues of
//! their own; their cost is blamed on the rest, the walk and the gathering
//! of that journée. A body full (not thin) feels no balance: what it ate
//! beyond its need is not felt as spent.

use crate::Body;
use crate::content::Content;
use crate::r#gen::scatter::{self, purpose};

/// The innate belief's lowest factor, per mille of the law.
pub(super) const INNATE_LOW: u64 = 700;
/// The innate belief's highest factor, per mille of the law.
pub(super) const INNATE_HIGH: u64 = 1300;
/// How far a journée's error moves the beliefs, per mille of the delta
/// rule's whole step (a learning rate of a half).
const RATE_PERMILLE: i128 = 500;
/// The beliefs' bounds, per mille of the law: an error never makes a cost
/// nothing nor runaway.
const LOWEST: i64 = 200;
const HIGHEST: i64 = 5000;

/// The three costs a body believes, as factors of the law at its size:
/// its resting journée first (index 0), then a tile walked, then an hour
/// gathered.
pub(super) const WALK: usize = 1;
/// See [`WALK`].
pub(super) const GATHER: usize = 2;

/// A body's beliefs of what its effort costs (K13).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Effort {
    /// Its beliefs, per mille of the law at its size: its resting journée,
    /// a tile walked, an hour gathered. Zero: not drawn yet (the law).
    pub(super) factor: [i64; 3],
    /// Its innate draw, kept for the measure.
    pub(super) innate: [i64; 3],
    /// The journées it learnt from.
    pub(super) learnt: u32,
    /// Today's tiles walked and ticks gathered.
    pub(super) tiles: u64,
    pub(super) gather_ticks: u64,
    /// The journée before's tiles walked, ticks gathered and kJ eaten (a
    /// measure for the move's trace, 25 December 2026: nothing reads it).
    pub(super) last: (u64, u64, u64),
    /// The tick it set to gather, while it gathers.
    pub(super) gather_from: Option<u64>,
    /// Its thinness at the last dawn, kJ (None: not thin, or unknown).
    pub(super) thin_kj: Option<u64>,
}

impl Effort {
    /// Its innate beliefs, drawn from the run's seed and its id.
    pub(super) fn innate(run_seed: u64, id: u64) -> Self {
        let span = INNATE_HIGH - INNATE_LOW + 1;
        let mut factor = [0; 3];
        for (i, f) in factor.iter_mut().enumerate() {
            let roll = scatter::roll(run_seed, purpose::LEARN_EFFORT, &[id, i as u64]);
            *f = i64::try_from(INNATE_LOW + roll % span).unwrap_or(1000);
        }
        Effort {
            factor,
            innate: factor,
            ..Effort::default()
        }
    }

    /// Its belief `which` as a factor per mille (the law, 1000, if none).
    #[must_use]
    pub(super) fn factor(&self, which: usize) -> u64 {
        u64::try_from(self.factor[which])
            .ok()
            .filter(|&f| f > 0)
            .unwrap_or(1000)
    }

    /// `law` scaled by its belief `which`.
    #[must_use]
    pub(super) fn believed(&self, which: usize, law: u64) -> u64 {
        law.saturating_mul(self.factor(which)) / 1000
    }

    /// It set to gather at `now`.
    pub(super) fn gather_started(&mut self, now: u64) {
        self.gather_from = Some(now);
    }

    /// It stopped gathering at `now`.
    pub(super) fn gather_stopped(&mut self, now: u64) {
        if let Some(from) = self.gather_from.take() {
            self.gather_ticks += now.saturating_sub(from);
        }
    }

    /// The dawn: what the journée before spent (`eaten` kJ, and how much
    /// thinner it got), felt when it was thin at both ends (`thin_kj` now),
    /// set against what it believed it would
    /// cost: `laws` are the law's costs at its size of its rest, the tiles
    /// it walked and the hours it gathered, in kJ. Whether it learnt.
    pub(super) fn day_closed(&mut self, eaten: u64, thin_kj: Option<u64>, laws: [u64; 3]) -> bool {
        self.last = (self.tiles, self.gather_ticks, eaten);
        self.tiles = 0;
        self.gather_ticks = 0;
        let before = std::mem::replace(&mut self.thin_kj, thin_kj.filter(|&t| t > 0));
        let (Some(before), Some(now)) = (before, self.thin_kj) else {
            return false;
        };
        if self.factor == [0; 3] {
            return false;
        }
        let felt = i128::from(eaten) + i128::from(now) - i128::from(before);
        let b: [i128; 3] = laws.map(i128::from);
        let believed: i128 = (0..3)
            .map(|i| i128::from(self.factor[i]) * b[i])
            .sum::<i128>()
            / 1000;
        let norm: i128 = b.iter().map(|x| x * x).sum();
        if norm == 0 {
            return false;
        }
        let error = felt - believed;
        for (factor, cue) in self.factor.iter_mut().zip(b) {
            let step = RATE_PERMILLE * error * cue / norm;
            let f = i128::from(*factor) + step;
            *factor =
                i64::try_from(f.clamp(i128::from(LOWEST), i128::from(HIGHEST))).unwrap_or(1000);
        }
        self.learnt += 1;
        true
    }
}

/// The law's costs at `body`'s size, in kJ, of its resting journée, of
/// `tiles` walked unloaded and of `gather_ticks` gathered, at `per_day`
/// ticks a journée.
#[must_use]
pub(super) fn laws_kj(
    world: &crate::World,
    rules: &Content,
    body: &Body,
    tiles: u64,
    (gather_ticks, per_day): (u64, u64),
) -> [u64; 3] {
    let c = body.condition();
    let size = u64::from(c.size_permille.min(1000));
    let rest =
        c.need_j_per_day(&rules.needs) * u64::from(rules.needs.rest_burn_percent) / 100 / 1000;
    let per_tile_mm = u64::from(crate::map::MM_PER_TILE.unsigned_abs());
    // The law's metre walked, as the real metres it stands for (lot 1c).
    let walk =
        tiles * super::walk_mj_per_m(world, rules) * per_tile_mm / 1000 * size / 1000 / 1000 / 1000;
    let gather = u64::from(rules.needs.gather_kj_per_hour) * size / 1000 * gather_ticks * 24
        / per_day.max(1);
    [rest, walk, gather]
}

/// What the living believe their effort costs, at a moment (K13): a
/// measure, read by no rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffortMeasure {
    /// The living with a mind.
    pub minds: u32,
    /// The journées learnt from, over the run (each a dawn a body felt
    /// what its journée spent).
    pub journees_learnt: u64,
    /// Of the living, how many learnt from at least one journée.
    pub learning: u32,
    /// Their journées learnt from, mean.
    pub journees_mean: u64,
    /// The innate error, mean per mille off the law: rest, walk, gather.
    pub innate_error_permille: [u64; 3],
    /// The error now, the same.
    pub error_permille: [u64; 3],
}

impl super::Brains {
    /// What the living believe their effort costs (K13).
    #[must_use]
    pub fn effort_measure(&self, world: &crate::World) -> EffortMeasure {
        let mut m = EffortMeasure {
            journees_learnt: self.effort_learnt,
            ..EffortMeasure::default()
        };
        let (mut innate, mut now, mut days) = ([0u64; 3], [0u64; 3], 0u64);
        for body in world.bodies() {
            if body.condition().vitality.points() == 0 {
                continue;
            }
            let Some(mind) = self.minds.get(&body.id()) else {
                continue;
            };
            let e = &mind.effort;
            if e.factor == [0; 3] {
                continue;
            }
            m.minds += 1;
            if e.learnt > 0 {
                m.learning += 1;
                days += u64::from(e.learnt);
            }
            for (k, (born, believed)) in e.innate.iter().zip(&e.factor).enumerate() {
                innate[k] += born.abs_diff(1000);
                now[k] += believed.abs_diff(1000);
            }
        }
        let n = u64::from(m.minds).max(1);
        m.innate_error_permille = innate.map(|x| x / n);
        m.error_permille = now.map(|x| x / n);
        m.journees_mean = days / u64::from(m.learning).max(1);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_innate_belief_is_rough_and_its_own() {
        let a = Effort::innate(7, 1);
        let b = Effort::innate(7, 2);
        for f in &a.factor {
            assert!((700..=1300).contains(f));
        }
        assert_ne!(a.factor, b.factor, "each its own draw");
    }

    #[test]
    fn the_hunger_that_follows_corrects_the_belief() {
        // The truth: rest 6000 kJ, a walk of 3000, a gathering of 2000;
        // it believes the walk half what it is.
        let mut e = Effort {
            factor: [1000, 500, 1000],
            innate: [1000, 500, 1000],
            ..Effort::default()
        };
        let mut thin = 20_000;
        e.day_closed(0, Some(thin), [6000, 3000, 2000]);
        let day = |walk: u64, gather: u64| [6000, walk, gather];
        for d in 0..150_u64 {
            // Days of much walking, of much gathering, and of rest: three
            // kinds of journée tell the three costs apart. The body eats
            // 1000 kJ short of what it spends.
            let (walk, gather) = match d % 3 {
                0 => (4000, 1000),
                1 => (1000, 3000),
                _ => (300, 0),
            };
            thin += 1000;
            e.day_closed(6000 + walk + gather - 1000, Some(thin), day(walk, gather));
        }
        assert!((e.factor[WALK] - 1000).abs() < 60, "{:?}", e.factor);
        assert!((e.factor[GATHER] - 1000).abs() < 60, "{:?}", e.factor);
        assert!((e.factor[0] - 1000).abs() < 60, "{:?}", e.factor);
        assert!(e.learnt >= 149);
    }

    #[test]
    fn a_body_not_thin_feels_no_balance() {
        let mut e = Effort::innate(7, 1);
        let before = e.factor;
        assert!(!e.day_closed(50_000, Some(0), [6000, 3000, 2000]));
        assert!(!e.day_closed(50_000, Some(0), [6000, 3000, 2000]));
        assert_eq!(e.factor, before);
        assert!(!e.day_closed(50_000, None, [6000, 3000, 2000]));
    }
}
