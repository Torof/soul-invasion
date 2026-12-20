//! The count of what follows (D66; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-causes-2026-12-02.md`,
//! its first step, approved by the project lead on 2 December 2026: "le
//! doute et la vérification au cœur du compte dès le départ").
//!
//! One learns that a thing comes **more often after than without**
//! (Rescorla 1968), not that it comes after. So each thing a body holds
//! for a cause carries a **count** of four numbers: the occasions it was
//! done and followed by the good, done and by the bad, not done and by the
//! good, not done and by the bad. The count lives in the body; nothing
//! reads the world's law.
//!
//! - **What is held**: a [`Cause`]. In this first step, the deeds its
//!   hands keep (D57). The ways (D50), the beliefs (D59) and the places
//!   (D53) plug in later: a way kept is always "done" (its "not done"
//!   side never grows once kept), and a belief's good occasions need the
//!   episodes to note what the body did (the study's third step).
//! - **Born**: the judge that keeps a deed (D57) is its birth; the count
//!   begins at one occasion done and good, the dawn that kept it.
//! - **The occasion**: the moment the judge of its problem already reads
//!   (a gathering stopped, thirst come far from water, any dawn for the
//!   cold), whatever the trial. Done is "done within the problem's window
//!   before it" (the content's `windows`).
//! - **The circumstance** (4 December 2026, the list's (a)): each lived
//!   occasion is also counted in the season it came in, a circumstance
//!   every body perceives. Done and not done are compared within each
//!   season, then the seasons pooled (a Mantel–Haenszel difference);
//!   a season in which the problem never came, done or not, tells
//!   nothing of the deed against it. Nothing names the season as the
//!   cause of anything: before, the cold's occasions alone were limited
//!   to the season it was lived in, the code taking the season out as
//!   the cause in the body's place.
//! - **The balance**: what the deed changes (the share of good occasions
//!   done, less not done; nothing while the count is **mixed**, the
//!   difference under what a count of its size can show) times what the
//!   bad costs the body as it felt it ([`Felt`]), less what the deed costs
//!   it (the minutes from setting out to the gesture's end, a done
//!   occasion's mean). With `each_side` occasions on both sides and a
//!   balance under zero it **falls**: its hands no longer keep it, it is
//!   remembered as seen, and told as "it does not work". A deed that
//!   costs nothing and changes nothing stays (Foster and Kokko 2009).
//! - **Heard**: the count is told at the fire the night after it moved,
//!   its lived numbers only; a listener who keeps the same deed holds it
//!   apart as its heard count, each occasion told worth the word's share
//!   of a lived one (its credit in the teller weighed by its reserve, the
//!   word's law, [`crate::memory::word_share`]; amended 20 December 2026,
//!   lot 3b: before, 30 % times the credit), from one source, replaced only by
//!   a newer count (no echo, D59 amended 1 December 2026). A fallen deed
//!   told reaches its holders as occasions "done and nothing".
//! - **Doubt** is the state of the count, never a feeling ([`Tally::doubt`]):
//!   short, mixed or heard. Nothing decides on it yet (the study's second
//!   step, verification).
//! - **Fading**: a deed neither done again nor heard of counts whole
//!   `whole_seasons`, then is told at half `half_seasons` more, then is
//!   forgotten (D59's law for a belief).
//!
//! Lightness: a few dozen bytes a deed kept, nothing by tick; an
//! occasion walks the deeds kept (sixteen at most).

use super::handwork::Deed;
use super::{Brains, Mind, News};
use crate::content::{Causes as Rules, Content};

use crate::{BodyId, World};

/// The four cells of a count: done and good, done and bad, not done and
/// good, not done and bad.
pub(super) const DONE_GOOD: usize = 0;
pub(super) const DONE_BAD: usize = 1;
pub(super) const NOT_GOOD: usize = 2;
pub(super) const NOT_BAD: usize = 3;

/// Hundredths of an occasion in a whole one: the heard counts are kept
/// in hundredths.
const WHOLE: u32 = 100;

/// An act a way of doing is made of (lot 1 of « apprendre », 16 December
/// 2026): what the body does, of its hands today; the acts of its body
/// (go to a point seen, climb, look, enter the water) come as more kinds
/// of the same act, its count and its weighing unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// A deed its hands keep (D57).
    Hands(Deed),
    /// A look: it stands and looks far (lot 2 of « apprendre », 17
    /// December 2026): what it saw is worth the walk it spares (L4).
    Look,
    /// Food carried home and laid there (the store found, 21 December
    /// 2026; [`super::carry`]): done when it lays food at home, counted at
    /// the occasions of the problem it was kept from.
    CarryHome,
}

/// A thing a body holds for a cause (D66): a way of doing, an act counted
/// by its value (lot 1 of « apprendre »). A fear (D59) is the same unit
/// read the other way: its act is going into the circumstances its
/// belief accuses, its count the belief's own (`learning`'s
/// `Held::count`), its value read by the same law
/// ([`Tally::value_permille`]). Each act is counted alone, so that a
/// superstitious one falls by its own count; the weighing composes them
/// into short sequences (`shadow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// An act it does.
    Act(Act),
}

/// A circumstance a body perceives at an occasion, beside the season
/// (L2 of « apprendre », 16 December 2026): the same list for every act,
/// nothing naming what it is for. The count finds which matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Circumstance {
    /// No circumstance: an empty place in the count.
    #[default]
    None,
    /// The light it saw by (`memory::LIGHTS`): 0 the sun high, 1 low, 2
    /// the twilight, 3 the dark.
    Light(u8),
    /// The ground under its feet, by its kind.
    Ground(u8),
    /// The land around it as its eye sees it: 0 rising all around (a
    /// hollow), 1 neither, 2 falling all around (a height).
    Height(u8),
    /// The kind of thing in its hand, as its hands name it.
    Held(u16),
}

/// What a body perceives at an occasion (L2 of « apprendre »): the season
/// and the circumstances of every act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Perceived {
    /// The season, 0 (spring) to 3 (winter).
    pub season: usize,
    /// The others, as perceived.
    pub around: [Circumstance; 4],
}

impl Perceived {
    /// The season alone.
    #[must_use]
    pub fn season(season: usize) -> Self {
        Perceived {
            season,
            around: [Circumstance::None; 4],
        }
    }
}

/// The places a count keeps for its circumstances other than the season:
/// a circumstance first met when they are all taken is not compared (a
/// simplification, named; 8, « réglé »: room for the four kinds perceived
/// twice).
const AROUND: usize = 8;

/// The count of a thing held: lived and heard apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    /// The occasions it lived: done and good, done and bad, not done and
    /// good, not done and bad.
    pub lived: [u16; 4],
    /// The count it heard, in hundredths of an occasion, already weighed
    /// by the word's law (its credit in the teller, its reserve).
    pub heard: [u16; 4],
    /// The occasions it saw another live, the deed done within its sight
    /// and what came of it shown to its eye (lot 3a of « apprendre », 17
    /// December 2026: seeing is learning, Bandura 1977): first-hand, read
    /// as a lived one, its own side named apart.
    pub seen: [u16; 4],
    /// The lived and seen occasions again, each in the season it came in (spring
    /// to winter): the circumstance of each. All zero for a count kept
    /// without it, which is then read whole.
    pub seasons: [[u16; 4]; 4],
    /// What the bad cost as it was felt, in per mille of a day of need
    /// (lot D2, 13 December 2026: the law of the instant): the mean of
    /// its bad occasions lived, each the price of the pain felt then; or,
    /// before any, what it heard told, at the word's share.
    /// 0 for a count no pain marked.
    pub felt: u32,
    /// What the good brought as it was felt, in per mille of a day of
    /// need: the mean of its good occasions that brought anything (lot 1
    /// of « apprendre », 16 December 2026: a way of doing is counted by
    /// its value, gained or lost). 0 while a good occasion only means the
    /// bad did not come.
    pub gained: u32,
    /// The lived occasions again, in each other circumstance it perceived
    /// then (L2): what it compares done and not done within, to read its
    /// count where it is now ([`Tally::value_in`]).
    pub around: [(Circumstance, [u16; 4]); AROUND],
}

impl Tally {
    /// Its four cells, lived, seen and heard, in hundredths of an
    /// occasion.
    fn cells(&self) -> [u64; 4] {
        std::array::from_fn(|i| {
            u64::from(self.first_hand(i)) * u64::from(WHOLE) + u64::from(self.heard[i])
        })
    }

    /// The occasions of `cell` it lived or saw: first-hand, whole.
    fn first_hand(&self, cell: usize) -> u32 {
        u32::from(self.lived[cell]) + u32::from(self.seen[cell])
    }

    /// Its occasions lived or seen, by cell.
    fn first_hands(&self) -> [u16; 4] {
        std::array::from_fn(|i| u16::try_from(self.first_hand(i)).unwrap_or(u16::MAX))
    }

    /// Its occasions done and not done, in hundredths.
    #[must_use]
    pub fn sides(&self) -> (u64, u64) {
        let c = self.cells();
        (c[DONE_GOOD] + c[DONE_BAD], c[NOT_GOOD] + c[NOT_BAD])
    }

    /// One lived occasion gone badly in `cell`, of `price` as felt, in
    /// the season `season`: counted, and its price felt the mean of its
    /// bad occasions lived (the first replaces what was heard).
    pub fn live_bad(&mut self, cell: usize, season: usize, price: u32) {
        self.bad(cell, season, price, false);
    }

    /// One occasion gone badly in `cell` that it saw another live (lot 3a
    /// of « apprendre »), of `price` as its eye showed the pain: counted
    /// as a lived one, on its seen side.
    pub fn see_bad(&mut self, cell: usize, season: usize, price: u32) {
        self.bad(cell, season, price, true);
    }

    /// One occasion gone well in `cell` that it saw another live (lot 3a
    /// of « apprendre »): counted as a lived one, on its seen side.
    pub fn see_good(&mut self, cell: usize, season: usize) {
        self.mark(cell, season, true);
    }

    fn bad(&mut self, cell: usize, season: usize, price: u32, seen: bool) {
        let before = u64::from(self.first_hand(DONE_BAD)) + u64::from(self.first_hand(NOT_BAD));
        self.mark(cell, season, seen);
        let felt = (u64::from(self.felt) * before + u64::from(price)) / (before + 1);
        self.felt = u32::try_from(felt).unwrap_or(u32::MAX);
    }

    /// One lived occasion gone well in `cell`, having brought `gain` as
    /// felt, in the season `season`: counted, and what the good brings
    /// the mean of its good occasions that brought anything.
    pub fn live_good(&mut self, cell: usize, season: usize, gain: u32) {
        self.live(cell, season);
        if gain == 0 {
            return;
        }
        let before =
            u64::from(self.first_hand(DONE_GOOD)) + u64::from(self.first_hand(NOT_GOOD)) - 1;
        let gained = (u64::from(self.gained) * before + u64::from(gain)) / (before + 1);
        self.gained = u32::try_from(gained).unwrap_or(u32::MAX);
    }

    /// One lived occasion in `cell`, in the circumstances `perceived`
    /// other than the season (L2; the season is counted by the occasion
    /// itself, [`Tally::live`]).
    pub fn note(&mut self, cell: usize, perceived: &Perceived) {
        for c in perceived.around {
            if c == Circumstance::None {
                continue;
            }
            let at = match self.around.iter().position(|(k, _)| *k == c) {
                Some(i) => i,
                None => match self
                    .around
                    .iter()
                    .position(|(k, _)| *k == Circumstance::None)
                {
                    Some(i) => {
                        self.around[i].0 = c;
                        i
                    }
                    None => continue,
                },
            };
            let cells = &mut self.around[at].1;
            cells[cell] = cells[cell].saturating_add(1);
        }
    }

    /// One lived occasion in `cell`, come in the season `season` (0 to 3).
    pub fn live(&mut self, cell: usize, season: usize) {
        self.mark(cell, season, false);
    }

    /// One occasion in `cell`, come in the season `season`, lived or
    /// `seen`.
    fn mark(&mut self, cell: usize, season: usize, seen: bool) {
        let side = if seen {
            &mut self.seen
        } else {
            &mut self.lived
        };
        side[cell] = side[cell].saturating_add(1);
        if let Some(s) = self.seasons.get_mut(season) {
            s[cell] = s[cell].saturating_add(1);
        }
    }

    /// The strata it compares done and not done within, in hundredths of
    /// an occasion: each season it lived an occasion in where the problem
    /// came at least once, and what it heard apart; or, kept without its
    /// seasons, the whole of it.
    fn strata(&self) -> Vec<[u64; 4]> {
        if self.seasons.iter().all(|s| s.iter().all(|&c| c == 0)) {
            return vec![self.cells()];
        }
        let mut out: Vec<[u64; 4]> = self
            .seasons
            .iter()
            .filter(|s| s[DONE_BAD] + s[NOT_BAD] > 0)
            .map(|s| std::array::from_fn(|i| u64::from(s[i]) * u64::from(WHOLE)))
            .collect();
        if self.heard.iter().any(|&h| h > 0) {
            out.push(self.heard.map(u64::from));
        }
        out
    }

    /// What doing it changes, in per mille, and the weight of what shows
    /// it: within each stratum the share of good occasions done less not
    /// done, weighed by the stratum's done × not ÷ (done + not); the
    /// weights summed (Mantel–Haenszel). (0, 0) when no stratum holds both
    /// sides.
    fn pooled(&self) -> (i64, u64) {
        let (mut sum, mut weight) = (0i128, 0u64);
        for c in self.strata() {
            let (done, not) = (c[DONE_GOOD] + c[DONE_BAD], c[NOT_GOOD] + c[NOT_BAD]);
            if done == 0 || not == 0 {
                continue;
            }
            let good_done = i128::from(c[DONE_GOOD] * 1000 / done);
            let good_not = i128::from(c[NOT_GOOD] * 1000 / not);
            let k = done * not / (done + not);
            sum += (good_done - good_not) * i128::from(k);
            weight += k;
        }
        if weight == 0 {
            return (0, 0);
        }
        (i64::try_from(sum / i128::from(weight)).unwrap_or(0), weight)
    }

    /// What doing it changes, in per mille: the share of good occasions
    /// done, less not done, within each of its circumstances, pooled
    /// (its strata); 0 when no circumstance holds both sides.
    #[must_use]
    pub fn effect_permille(&self) -> i64 {
        self.pooled().0
    }

    /// What the difference it shows is worth against what a count of its
    /// size can show, in percent: 100 is just shown. What a count can
    /// show is the root of one over the occasions done plus one over the
    /// occasions not done (the study's §6.4, "one over the root of the
    /// occasions", taken side by side: four occasions done against
    /// seventy without show no more than four), its circumstances' weights
    /// summed. Simplified, said: a root, not a statistic.
    #[must_use]
    pub fn shown_percent(&self) -> u64 {
        // effect / 1000 / sqrt(100 / k) * 100, with k in hundredths:
        // effect * sqrt(k) / 100.
        let (effect, k) = self.pooled();
        effect.unsigned_abs() * isqrt(k) / 100
    }

    /// Whether the count is mixed (the study, §6.4): the difference it
    /// shows is under what a count of its size can show
    /// ([`Tally::shown_percent`]).
    #[must_use]
    pub fn mixed(&self) -> bool {
        self.shown_percent() < 100
    }

    /// What its occasions done brought, on average, in per mille of a day
    /// of need, signed (lot 1 of « apprendre », 16 December 2026; the
    /// project lead: « le positif, le négatif… c'est juste un
    /// apprentissage technique »): an occasion gone badly is worth minus
    /// `foreseen`, what the plan that reads it would lose by it now (the
    /// night out a walk lost in the dark lies, its own death to a beast:
    /// the price is the plan's, the count gives how often); one gone well,
    /// what it brought ([`Tally::gained`]); `None` with none done. What a
    /// plan that does it, in its circumstances, carries: a fear of the
    /// dark, the share of its walks so that ended lost × the night out
    /// (before lot 1, its chance × the price: the same while nothing good
    /// brought anything).
    #[must_use]
    pub fn mean_done(&self, foreseen: u32) -> Option<i64> {
        let c = self.cells();
        let n = c[DONE_GOOD] + c[DONE_BAD];
        (n > 0).then(|| {
            let (g, b) = (
                i64::try_from(c[DONE_GOOD]).unwrap_or(0),
                i64::try_from(c[DONE_BAD]).unwrap_or(0),
            );
            // Each side's share in per mille, as a chance is held.
            let n = (g + b).max(1);
            ((g * 1000 / n) * i64::from(self.gained) - (b * 1000 / n) * i64::from(foreseen)) / 1000
        })
    }

    /// The mean value of `good` and `bad` occasions (in hundredths).
    fn mean(&self, good: u64, bad: u64, foreseen: u32) -> i64 {
        let n = i64::try_from(good + bad).unwrap_or(i64::MAX).max(1);
        let worse = i64::from(if self.felt > 0 { self.felt } else { foreseen });
        let (g, b) = (
            i64::try_from(good).unwrap_or(0),
            i64::try_from(bad).unwrap_or(0),
        );
        (g * i64::from(self.gained) - b * worse) / n
    }

    /// What doing it changes, in per mille of a day of need, signed (lot 1
    /// of « apprendre »): the mean value of its occasions done less that
    /// of those not done (Rescorla 1968, by magnitude, Rescorla and Wagner
    /// 1972), compared within each circumstance and pooled, as the effect
    /// is; with no circumstance holding both sides, the sides whole, an
    /// empty side read 0. What a plan that does it carries more than the
    /// same plan without it, when that plan's own price leaves out what
    /// comes without it (a gathering priced without the walk back its full
    /// arms cost). Never zeroed by a mixed count: what a body noticed it
    /// acts on (the fall alone asks the count to show it, `falls`).
    #[must_use]
    pub fn value_permille(&self, foreseen: u32) -> i64 {
        let bad = i64::from(if self.felt > 0 { self.felt } else { foreseen });
        let (effect, weight) = self.pooled();
        if weight > 0 {
            // The share of good done less not done, times the step from a
            // bad occasion to a good one.
            return effect * (i64::from(self.gained) + bad) / 1000;
        }
        let c = self.cells();
        let side = |g: u64, b: u64| {
            if g + b == 0 {
                0
            } else {
                self.mean(g, b, foreseen)
            }
        };
        side(c[DONE_GOOD], c[DONE_BAD]) - side(c[NOT_GOOD], c[NOT_BAD])
    }

    /// [`Tally::value_permille`] read where it is now (L2 of « apprendre »,
    /// 16 December 2026; « on apprend quand ça marche »): within the
    /// circumstances it perceives now, its season among them, those where
    /// it lived both sides, pooled as its seasons are; none such, its
    /// whole count. An occasion lies in several circumstances at once and
    /// weighs in each (a simplification, named).
    #[must_use]
    pub fn value_in(&self, foreseen: u32, now: &Perceived) -> i64 {
        let mut strata: Vec<[u16; 4]> = Vec::new();
        if let Some(s) = self.seasons.get(now.season) {
            strata.push(*s);
        }
        for c in now.around {
            if c == Circumstance::None {
                continue;
            }
            if let Some((_, cells)) = self.around.iter().find(|(k, _)| *k == c) {
                strata.push(*cells);
            }
        }
        let (mut sum, mut weight) = (0i128, 0u64);
        for c in strata {
            let c = c.map(|n| u64::from(n) * u64::from(WHOLE));
            let (done, not) = (c[DONE_GOOD] + c[DONE_BAD], c[NOT_GOOD] + c[NOT_BAD]);
            if done == 0 || not == 0 {
                continue;
            }
            let good_done = i128::from(c[DONE_GOOD] * 1000 / done);
            let good_not = i128::from(c[NOT_GOOD] * 1000 / not);
            let k = done * not / (done + not);
            sum += (good_done - good_not) * i128::from(k);
            weight += k;
        }
        if weight == 0 {
            return self.value_permille(foreseen);
        }
        let effect = i64::try_from(sum / i128::from(weight)).unwrap_or(0);
        let bad = i64::from(if self.felt > 0 { self.felt } else { foreseen });
        effect * (i64::from(self.gained) + bad) / 1000
    }

    /// The most an occasion of a one-sided count brings in any stratum it
    /// counted ([`Tally::mean_done_in`]): a bound, read before any place
    /// is (lot 2 of « apprendre »).
    #[must_use]
    pub fn mean_done_best(&self) -> i64 {
        let share = |c: &[u16; 4]| {
            let n = u64::from(c[DONE_GOOD]) + u64::from(c[DONE_BAD]);
            (n > 0).then(|| u64::from(c[DONE_GOOD]) * 1000 / n)
        };
        let best = self
            .seasons
            .iter()
            .filter_map(share)
            .chain(self.around.iter().filter_map(|(_, c)| share(c)))
            .chain(share(&self.first_hands()))
            .max()
            .unwrap_or(0);
        i64::try_from(best * u64::from(self.gained) / 1000).unwrap_or(i64::MAX)
    }

    /// What an occasion of a one-sided count brings in the circumstances
    /// `now` (lot 2 of « apprendre », 17 December 2026; L4): the share of
    /// its occasions that brought anything in the strata `now` falls in
    /// (its season and each circumstance it perceives), weighed by their
    /// occasions, times the mean of what those brought ([`Tally::gained`],
    /// one mean for all: a simplification, named); with no stratum met,
    /// its whole count's share.
    #[must_use]
    pub fn mean_done_in(&self, now: &Perceived) -> i64 {
        let share = |c: &[u16; 4]| {
            let n = u64::from(c[DONE_GOOD]) + u64::from(c[DONE_BAD]);
            (n > 0).then(|| (u64::from(c[DONE_GOOD]) * 1000 / n, n))
        };
        let mut strata: Vec<(u64, u64)> = Vec::new();
        if let Some(s) = self.seasons.get(now.season).and_then(share) {
            strata.push(s);
        }
        for c in now.around {
            if c == Circumstance::None {
                continue;
            }
            if let Some(s) = self
                .around
                .iter()
                .find(|(k, _)| *k == c)
                .and_then(|(_, cells)| share(cells))
            {
                strata.push(s);
            }
        }
        let (sum, weight) = strata
            .iter()
            .fold((0u64, 0u64), |(s, w), (share, n)| (s + share * n, w + n));
        let share = sum
            .checked_div(weight)
            .or_else(|| share(&self.first_hands()).map(|s| s.0));
        share.map_or(0, |s| {
            i64::try_from(s * u64::from(self.gained) / 1000).unwrap_or(i64::MAX)
        })
    }

    /// Its doubt, 0 (sure) to 100 (nothing known), the state of the count
    /// (the study, §6.4 (1)): the most of three parts, **short** (a side
    /// under `each_side` occasions), **mixed** (the difference shown
    /// against what its size can show) and **heard** (the share of it
    /// heard, by how little the teller was believed, `credit`). Read by
    /// the measures only in this first step.
    #[must_use]
    pub fn doubt(&self, each_side: u32, credit: u8) -> u8 {
        let (done, not) = self.sides();
        let need = u64::from(each_side.max(1)) * u64::from(WHOLE);
        let short = need.saturating_sub(done.min(not)) * 100 / need;
        let n = done + not;
        let mixed = 100u64.saturating_sub(self.shown_percent());
        let heard: u64 = self.heard.iter().map(|&h| u64::from(h)).sum();
        let heard = (heard * (100 - u64::from(credit.min(100))))
            .checked_div(n)
            .unwrap_or(0);
        u8::try_from(short.max(mixed).max(heard).min(100)).unwrap_or(100)
    }
}

/// The integer root of `n`.
fn isqrt(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = u64::midpoint(x, n / x);
    }
    x
}

/// A thing held and its count (D66).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counted {
    /// What is held.
    pub cause: Cause,
    /// The problem it was kept from, whose occasions it counts; `None`
    /// for a deed kept from no problem: it only fades.
    pub problem: Option<u8>,
    /// Its count.
    pub tally: Tally,
    /// Who its heard count came from, and the day of the last occasion
    /// that teller had lived when told: only a newer one is news.
    pub heard_from: Option<(BodyId, u32)>,
    /// Its credit in that teller, when heard.
    pub credit: u8,
    /// The tick it was last done.
    pub last_done: Option<u64>,
    /// The game minutes its doing took since its problem's last
    /// occasion.
    pub spent_since: u32,
    /// Done since its problem's last occasion (lot 1 of « apprendre »):
    /// the next occasion counts it done already, and doing it again
    /// changes nothing the count can see.
    pub done_since: bool,
    /// The game minutes its doing took over its lived occasions.
    pub spent: u32,
    /// The day of its last renewal: born, done again, or heard.
    pub renewed: u32,
    /// The day of its last lived occasion.
    pub counted: u32,
    /// Its count moved since it last told it.
    pub fresh: bool,
}

impl Counted {
    /// The deed it holds.
    #[must_use]
    pub fn deed(&self) -> Option<Deed> {
        match self.cause {
            Cause::Act(Act::Hands(d)) => Some(d),
            Cause::Act(Act::Look | Act::CarryHome) => None,
        }
    }

    /// The game minutes its doing took, a lived occasion done's mean.
    #[must_use]
    pub fn cost_minutes(&self) -> u32 {
        self.spent / u32::from(self.tally.lived[DONE_GOOD] + self.tally.lived[DONE_BAD]).max(1)
    }
}

/// What a problem cost a body each time it went badly, as it felt it
/// (the body's learned estimate; the world holds the law): game minutes
/// summed and the times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Felt {
    /// The problem.
    pub kind: u8,
    /// The minutes it cost, summed.
    pub minutes: u32,
    /// The times.
    pub times: u32,
}

/// A body's counts (D66).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    /// The things it holds and their counts.
    pub held: Vec<Counted>,
    /// The things fallen since its last fire: told as "it does not work".
    pub fallen: Vec<Counted>,
    /// What each teller's word added to a count it holds (the start kit,
    /// 20 December 2026: a count heard joins what it holds, never
    /// replaces it): the deed, the teller, the day of the teller's count
    /// and the hundredths it added, by cell. A teller's newer count takes
    /// the place of its older; the others' word and the tradition stay.
    pub heard_by: Vec<(Deed, BodyId, u32, [u16; 4])>,
    /// What each problem cost it when it went badly.
    pub felt: Vec<Felt>,
}

impl Counts {
    /// What the bad of `kind` costs it, in game minutes, as it felt it; 0
    /// before it lived it.
    #[must_use]
    pub fn felt_minutes(&self, kind: u8) -> u32 {
        self.felt
            .iter()
            .find(|f| f.kind == kind)
            .map_or(0, |f| f.minutes / f.times.max(1))
    }

    fn feel(&mut self, kind: u8, minutes: u32) {
        match self.felt.iter_mut().find(|f| f.kind == kind) {
            Some(f) => {
                f.minutes = f.minutes.saturating_add(minutes);
                f.times = f.times.saturating_add(1);
            }
            None => self.felt.push(Felt {
                kind,
                minutes,
                times: 1,
            }),
        }
    }

    pub(super) fn at(&self, deed: Deed) -> Option<usize> {
        self.at_act(Act::Hands(deed))
    }

    /// Where its count of `act` is, if it holds one.
    pub(super) fn at_act(&self, act: Act) -> Option<usize> {
        self.held.iter().position(|c| c.cause == Cause::Act(act))
    }

    /// The count of `deed`, if it holds one.
    #[must_use]
    pub fn of(&self, deed: Deed) -> Option<&Counted> {
        self.at(deed).map(|i| &self.held[i])
    }
}

/// What happened to a count (D66), for the vivarium's measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountStep {
    /// The thing held fell: its balance under zero, both sides counted.
    Fell {
        /// Its count.
        tally: Tally,
        /// What doing it took, a done occasion's mean, in game minutes.
        cost_minutes: u32,
        /// What the bad cost the body, in game minutes, as it felt it.
        worth_minutes: u32,
        /// The fall came of a count heard, the body's own not enough.
        heard: bool,
    },
    /// The thing held was forgotten: neither done again nor heard of.
    Faded {
        /// Its count.
        tally: Tally,
        /// What doing it took, a done occasion's mean, in game minutes.
        cost_minutes: u32,
    },
    /// Its count told at the fire to `listeners`.
    Told {
        /// How many heard it.
        listeners: u32,
        /// Told as fallen: "it does not work".
        fell: bool,
    },
    /// A count heard, taken by one who keeps the same thing.
    Heard {
        /// The teller.
        from: BodyId,
        /// Its credit in the teller.
        credit: u8,
        /// Told as fallen.
        fell: bool,
    },
}

/// The news of `id`'s count of `deed`.
fn news(id: BodyId, deed: Deed, problem: Option<u8>, step: CountStep, at: u64) -> News {
    News::Count {
        body: id,
        deed,
        problem,
        step,
        at,
    }
}

/// `deed` became a deed `mind`'s hands keep, from `problem` (D66): its
/// count is born, one occasion done and good (the occasion that kept
/// it), and, its trial begun from that problem lived, that occasion
/// without it, gone badly at what the problem cost as felt (lot 1 of
/// « apprendre », 16 December 2026: both lived; before, the first alone,
/// and a way kept was worth nothing until a season without it), on
/// `day`. Nothing without the content's `causes`.
pub(super) fn born(
    world: &World,
    rules: &Content,
    mind: &mut Mind,
    (deed, problem): (Deed, Option<u8>),
    when: (u32, usize, u64),
) {
    born_act(world, rules, mind, (Act::Hands(deed), problem), when);
}

/// [`born`], of any act (the store found, 21 December 2026: the act
/// « carry home and lay » kept from a trial is born the same way).
pub(super) fn born_act(
    world: &World,
    rules: &Content,
    mind: &mut Mind,
    (act, problem): (Act, Option<u8>),
    (day, season, now): (u32, usize, u64),
) {
    if rules.needs.causes.is_none() {
        return;
    }
    let price = problem.map_or(0, |kind| {
        minutes_permille(world, rules, mind, mind.counts.felt_minutes(kind))
    });
    let counts = &mut mind.counts;
    if let Some(i) = counts.at_act(act) {
        counts.held.remove(i);
        if let Act::Hands(deed) = act {
            counts.heard_by.retain(|h| h.0 != deed);
        }
    }
    let mut tally = Tally::default();
    if problem.is_some() {
        tally.live(DONE_GOOD, season);
        tally.live_bad(NOT_BAD, season, price);
    }
    counts.held.push(Counted {
        cause: Cause::Act(act),
        problem,
        tally,
        heard_from: None,
        credit: 0,
        last_done: Some(now),
        spent_since: 0,
        done_since: false,
        spent: 0,
        renewed: day,
        counted: day,
        fresh: false,
    });
}

/// `deed` is known to `mind` for the problem `problem` before it ever did
/// it (block 2, lot L3: the founders know a branch laid on embers gives
/// flames again, its worth still learnt): its count is born empty, read as
/// every count no occasion has filled. Nothing without the content's
/// `causes`, or when it holds a count of it.
pub(super) fn known(rules: &Content, mind: &mut Mind, (deed, problem): (Deed, u8), day: u32) {
    if rules.needs.causes.is_none() || mind.counts.at(deed).is_some() {
        return;
    }
    mind.counts.held.push(Counted {
        cause: Cause::Act(Act::Hands(deed)),
        problem: Some(problem),
        tally: Tally::default(),
        heard_from: None,
        credit: 0,
        last_done: None,
        spent_since: 0,
        done_since: false,
        spent: 0,
        renewed: day,
        counted: day,
        fresh: false,
    });
}

/// `deed` is held by `mind` for the problem `problem` as its people's
/// tradition tells it (the start kit, 20 December 2026: the founders hold
/// what generations taught them, as memories with their counts): the
/// count a way kept is born with ([`born`]: one occasion done and gone
/// well, one without it gone badly), heard at `share` per mille of a
/// lived one (the word's law, lot 3b), as the tradition's fears are
/// held. What the bad costs is not told: its own felt price of the
/// problem prices it, as a count no pain marked. Nothing without the
/// content's `causes`, or when it holds a count of it.
pub(super) fn told(
    rules: &Content,
    mind: &mut Mind,
    (deed, problem): (Deed, u8),
    heard: (u32, u32),
) {
    told_act(rules, mind, (Act::Hands(deed), problem), heard);
}

/// [`told`], of any act (the store found, 21 December 2026: the founders
/// hold « carry home and lay » as their people's word tells it).
pub(super) fn told_act(
    rules: &Content,
    mind: &mut Mind,
    (act, problem): (Act, u8),
    (share, day): (u32, u32),
) {
    if rules.needs.causes.is_none() || mind.counts.at_act(act).is_some() {
        return;
    }
    let mut tally = Tally::default();
    let heard = u16::try_from(u64::from(share) * u64::from(WHOLE) / 1000).unwrap_or(u16::MAX);
    tally.heard[DONE_GOOD] = heard;
    tally.heard[NOT_BAD] = heard;
    mind.counts.held.push(Counted {
        cause: Cause::Act(act),
        problem: Some(problem),
        tally,
        heard_from: None,
        credit: 0,
        last_done: None,
        spent_since: 0,
        done_since: false,
        spent: 0,
        renewed: day,
        counted: day,
        fresh: false,
    });
}

/// `mind` did `deed`, taking `minutes` game minutes from setting out to
/// the gesture's end (D66): when it holds a count of it, its last doing,
/// its renewal and what it spent.
pub(super) fn done(mind: &mut Mind, deed: Deed, minutes: u32, when: (u32, u64)) {
    done_act(mind, Act::Hands(deed), minutes, when);
}

/// [`done`], of any act.
pub(super) fn done_act(mind: &mut Mind, act: Act, minutes: u32, (day, now): (u32, u64)) {
    let counts = &mut mind.counts;
    let Some(i) = counts.at_act(act) else {
        return;
    };
    let c = &mut counts.held[i];
    c.last_done = Some(now);
    c.done_since = true;
    c.spent_since = c.spent_since.saturating_add(minutes);
    c.renewed = c.renewed.max(day);
}

/// An occasion of the problem `kind` came to `id` (D66): `good` when the
/// problem was not there, else it cost the body `felt` game minutes.
/// Each deed it keeps from that problem counts it, done when done within
/// the problem's window; one whose balance falls under zero falls. The
/// news.
pub(super) fn occasion(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    (kind, good, felt): (u8, bool, u32),
) -> Vec<News> {
    let Some(causes) = &rules.needs.causes else {
        return Vec::new();
    };
    let Some(refusal) = rules.needs.problems.kinds.get(usize::from(kind)) else {
        return Vec::new();
    };
    let cycle = world.calendar().days_per_cycle();
    let Some(days) = causes.window_days(&refusal.refusal, cycle) else {
        return Vec::new();
    };
    let window = u64::from(days) * world.calendar().ticks_per_day();
    let now = world.tick().0;
    let day = super::today_u32(world);
    let season = usize::from(super::season_of_day(world, u64::from(day)));
    if !good {
        mind.counts.feel(kind, felt);
    }
    // What the bad cost, in the weighing's currency (lot 1 of
    // « apprendre »): its minutes at the price of a minute.
    let price = minutes_permille(world, rules, mind, felt);
    let around = perceived(world, rules, id);
    let mut counting: Vec<usize> = Vec::new();
    for (i, c) in mind.counts.held.iter_mut().enumerate() {
        if c.problem != Some(kind) {
            continue;
        }
        let done = c.last_done.is_some_and(|t| now.saturating_sub(t) <= window);
        let cell = match (done, good) {
            (true, true) => DONE_GOOD,
            (true, false) => DONE_BAD,
            (false, true) => NOT_GOOD,
            (false, false) => NOT_BAD,
        };
        if good {
            c.tally.live_good(cell, season, 0);
        } else {
            c.tally.live_bad(cell, season, price);
        }
        c.tally.note(cell, &around);
        c.spent = c.spent.saturating_add(std::mem::take(&mut c.spent_since));
        c.done_since = false;
        (c.counted, c.fresh) = (day, true);
        counting.push(i);
    }
    let worth = mind.counts.felt_minutes(kind);
    let foreseen = minutes_permille(world, rules, mind, worth);
    let mut out = Vec::new();
    for i in counting.into_iter().rev() {
        let c = mind.counts.held[i];
        let cost = minutes_permille(world, rules, mind, c.cost_minutes());
        if falls(causes, &c.tally, foreseen, cost) {
            let lived_alone = Tally {
                heard: [0; 4],
                ..c.tally
            };
            let heard = !falls(causes, &lived_alone, foreseen, cost);
            out.push(fall(rules, (id, mind), i, (worth, heard), now));
        }
    }
    out
}

/// What `id`'s eye showed it of another's occasion (lot 3a of
/// « apprendre », 17 December 2026; the project lead, 9 December 2026:
/// « copier demande de voir »): `from`, within its sight, did `deed`
/// within the problem `kind`'s window before an occasion of it, and the
/// occasion showed `good` (food carried in a thing beyond the arms, water
/// drunk from a hollow away from the water), or showed the deed's pain
/// (`price`, a burn: the cry, the thing let go). Counted as a lived one,
/// on the count's seen side, in what `from` perceived then (the act's
/// circumstances are evident: the light, the ground, the land, the thing
/// in its hand). A deed it does not keep, seen to serve, becomes a deed
/// its hands keep, its count born of that occasion and, when it lived the
/// problem, of that occasion without it at what the problem cost it as
/// felt ([`born`]'s law); seen to hurt, its hands remember it as a
/// gesture that gave pain (the doer's own reading, `handwork::burnt_by`).
/// Whether the deed was new to its hands, and its fall's news; `None`
/// when nothing was counted. Nothing without the content's `causes`.
pub(super) fn seen(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    (from, deed, kind): (BodyId, Deed, Option<u8>),
    (good, price): (bool, u32),
) -> Option<(bool, Option<News>)> {
    let causes = rules.needs.causes.as_ref()?;
    let now = world.tick().0;
    let day = super::today_u32(world);
    let season = usize::from(super::season_of_day(world, u64::from(day)));
    let around = perceived(world, rules, from);
    let i = match mind.counts.at(deed) {
        Some(i) => i,
        None if !good => {
            if !mind.ways.hands.contains(deed) {
                mind.handwork.seen.retain(|d| *d != deed);
                mind.handwork.fail(deed, rules.needs.hands.failures_kept);
                return Some((false, None));
            }
            return None;
        }
        None => {
            if !mind.ways.hands.add(deed) {
                return None;
            }
            mind.handwork.seen.retain(|d| *d != deed);
            mind.handwork.failed.remove(&deed);
            let felt = kind.map_or(0, |k| mind.counts.felt_minutes(k));
            let own = minutes_permille(world, rules, mind, felt);
            let mut tally = Tally::default();
            tally.see_good(DONE_GOOD, season);
            tally.note(DONE_GOOD, &around);
            if felt > 0 {
                tally.live_bad(NOT_BAD, season, own);
            }
            mind.counts.held.push(Counted {
                cause: Cause::Act(Act::Hands(deed)),
                problem: kind,
                tally,
                heard_from: None,
                credit: 0,
                last_done: None,
                spent_since: 0,
                done_since: false,
                spent: 0,
                renewed: day,
                counted: day,
                fresh: false,
            });
            return Some((true, None));
        }
    };
    let c = &mut mind.counts.held[i];
    let cell = if good { DONE_GOOD } else { DONE_BAD };
    if good {
        c.tally.see_good(cell, season);
    } else {
        c.tally.see_bad(cell, season, price);
    }
    c.tally.note(cell, &around);
    (c.renewed, c.counted, c.fresh) = (c.renewed.max(day), day, true);
    let c = mind.counts.held[i];
    let Some(problem) = c.problem else {
        return Some((false, None));
    };
    let worth = mind.counts.felt_minutes(problem);
    let foreseen = minutes_permille(world, rules, mind, worth);
    let cost = minutes_permille(world, rules, mind, c.cost_minutes());
    if !falls(causes, &c.tally, foreseen, cost) {
        return Some((false, None));
    }
    let lived_alone = Tally {
        heard: [0; 4],
        ..c.tally
    };
    let heard = !falls(causes, &lived_alone, foreseen, cost);
    Some((false, Some(fall(rules, (id, mind), i, (worth, heard), now))))
}

/// What `id` perceives where it stands now (L2 of « apprendre », 16
/// December 2026): the season, the light it sees by, the ground under its
/// feet, the land around it as far as it sees (rising all around, falling
/// all around, or neither: the eight ways at its sight's reach, the
/// evident shape of the land), the kind of thing in its hand. The same
/// list for every act.
pub(super) fn perceived(world: &World, rules: &Content, id: BodyId) -> Perceived {
    let Some(here) = world.body(id).map(crate::Body::pos) else {
        let season = usize::from(super::season_of_day(
            world,
            u64::from(super::today_u32(world)),
        ));
        return Perceived::season(season);
    };
    perceived_at(world, rules, id, (here, None))
}

/// What `id` would perceive standing at `here` ([`perceived`]), the light
/// `light` when given (the sky's over a few tens of metres: a point in
/// view read as where it stands, lot 2 of « apprendre »).
pub(super) fn perceived_at(
    world: &World,
    rules: &Content,
    id: BodyId,
    (here, light): (crate::Pos, Option<u8>),
) -> Perceived {
    perceived_seen(world, rules, id, (here, light, None))
}

/// [`perceived_at`], the sight `sight` when given (a point in view read
/// with the sight where it stands: the same sky, lot 2 of « apprendre »).
pub(super) fn perceived_seen(
    world: &World,
    rules: &Content,
    id: BodyId,
    (here, light, sight): (crate::Pos, Option<u8>, Option<i32>),
) -> Perceived {
    let season = usize::from(super::season_of_day(
        world,
        u64::from(super::today_u32(world)),
    ));
    let mut out = Perceived::season(season);
    let Some(body) = world.body(id) else {
        return out;
    };
    let map = world.map();
    out.around[0] =
        Circumstance::Light(light.unwrap_or_else(|| super::light_seen(world, rules, here)));
    if let Some(t) = map.get(here) {
        out.around[1] = Circumstance::Ground(t as u8);
    }
    if let Some(h) = world.height_dm(here) {
        let reach =
            sight.unwrap_or_else(|| i32::try_from(world.sight_tiles_at(here, rules)).unwrap_or(1));
        let (mut above, mut below) = (true, true);
        for (dx, dy) in [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ] {
            let at = crate::Pos::new(here.x + dx * reach, here.y + dy * reach);
            if let Some(e) = world.height_dm(at) {
                above &= h > e;
                below &= h < e;
            }
        }
        out.around[2] = Circumstance::Height(match (below, above) {
            (true, _) => 0,
            (_, true) => 2,
            _ => 1,
        });
    }
    if let Some(kind) = body
        .held()
        .and_then(|i| world.item(i))
        .and_then(|t| super::handwork::kind_of(world, rules, t))
    {
        out.around[3] = Circumstance::Held(kind);
    }
    out
}

/// `minutes` of a body's time in the weighing's currency, per mille of a
/// day of need (lot 1 of « apprendre », 16 December 2026): at the price
/// of a minute of its usual day, its day's worth over the day's light
/// (the weighing's usual price of a minute, [`super::shadow`]).
pub(super) fn minutes_permille(world: &World, rules: &Content, mind: &Mind, minutes: u32) -> u32 {
    let light = 1_440 * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100;
    let worth = mind.walk(rules).day_worth;
    u32::try_from(u64::from(minutes) * worth / light.max(1)).unwrap_or(u32::MAX)
}

/// What a way of doing `c` is worth to `mind` now, per mille of a day of
/// need, signed (lot 1 of « apprendre »): its count's value read in what
/// it perceives `now` ([`Tally::value_in`]), the bad never felt at what its problem
/// cost it as felt; nothing when done since its problem last came (its
/// next occasion counts it done already). Its cost is not in it: the
/// weighing pays its minutes.
pub(super) fn worth_of(
    world: &World,
    rules: &Content,
    mind: &Mind,
    (c, now): (&Counted, &Perceived),
) -> i64 {
    let foreseen = c.problem.map_or(0, |kind| {
        minutes_permille(world, rules, mind, mind.counts.felt_minutes(kind))
    });
    if c.done_since {
        // Done since its problem last came: its next occasion counts it
        // done already; doing it again changes nothing.
        return 0;
    }
    c.tally.value_in(foreseen, now)
}

/// Whether a count `tally` makes its thing fall (D66): both sides counted
/// `each_side` times or more, and its balance under zero ([`balance`]):
/// nothing for nothing does not fall (the study, §3.2 (4)).
#[must_use]
pub fn falls(causes: &Rules, tally: &Tally, worth: u32, cost: u32) -> bool {
    let (done, not) = tally.sides();
    let need = u64::from(causes.each_side) * u64::from(WHOLE);
    if done < need || not < need {
        return false;
    }
    balance(tally, worth, cost) < 0
}

/// Whether a count with no side « not done » by its nature makes its thing
/// fall (a look: not looking learns nothing, lot 2 of « apprendre »):
/// done `each_side` times or more, and the mean of what its occasions
/// brought ([`Tally::value_permille`]) under `cost`.
#[must_use]
pub fn falls_alone(causes: &Rules, tally: &Tally, cost: u32) -> bool {
    let (done, _) = tally.sides();
    done >= u64::from(causes.each_side) * u64::from(WHOLE)
        && tally.value_permille(0) < i64::from(cost)
}

/// The balance of a count, per mille of a day of need an occasion (D66;
/// in game minutes before lot 1 of « apprendre »): its value
/// ([`Tally::value_permille`], the bad never felt at `worth`), less
/// `cost`. To fall, a difference the count cannot show
/// ([`Tally::mixed`]) is nothing.
#[must_use]
pub fn balance(tally: &Tally, worth: u32, cost: u32) -> i64 {
    let value = if tally.mixed() {
        0
    } else {
        tally.value_permille(worth)
    };
    value - i64::from(cost)
}

/// The thing at `i` of `id`'s counts fell (D66): its hands no longer keep
/// its deed, remembered as seen ("it gives that, it brought me nothing");
/// told at the next fire. The news.
fn fall(
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    i: usize,
    (worth, heard): (u32, bool),
    now: u64,
) -> News {
    let c = mind.counts.held.remove(i);
    if let Some(deed) = c.deed() {
        mind.counts.heard_by.retain(|h| h.0 != deed);
    }
    let deed = match c.cause {
        Cause::Act(Act::Hands(deed)) => deed,
        // A look fell: its count is gone, told by nobody yet (lot 3).
        Cause::Act(Act::Look) => {
            return News::Look {
                body: id,
                step: super::LookStep::Fell {
                    looks: u32::from(c.tally.lived[DONE_GOOD]) + u32::from(c.tally.lived[DONE_BAD]),
                },
                at: now,
            };
        }
        // Carrying home fell: it no longer holds it, told by nobody yet.
        Cause::Act(Act::CarryHome) => {
            return News::Carry {
                body: id,
                step: super::CarryStep::Fell {
                    tally: c.tally,
                    cost_minutes: c.cost_minutes(),
                    worth_minutes: worth,
                },
                at: now,
            };
        }
    };
    mind.handwork
        .unkeep(&mut mind.ways.hands, deed, rules.needs.hands.seen_kept);
    mind.counts.fallen.push(c);
    news(
        id,
        deed,
        c.problem,
        CountStep::Fell {
            tally: c.tally,
            cost_minutes: c.cost_minutes(),
            worth_minutes: worth,
            heard,
        },
        now,
    )
}

/// At dawn on `day` (D66): `id`'s deeds kept neither done again nor heard
/// of for the content's whole and half seasons are forgotten. The news.
pub(super) fn fade(world: &World, rules: &Content, (id, mind): (BodyId, &mut Mind)) -> Vec<News> {
    let Some(causes) = &rules.needs.causes else {
        return Vec::new();
    };
    if mind.counts.held.is_empty() {
        return Vec::new();
    }
    let day = super::today_u32(world);
    let (_, total) = causes.whole_days(world.calendar().days_per_cycle());
    let now = world.tick().0;
    let mut out = Vec::new();
    let mut i = 0;
    while i < mind.counts.held.len() {
        let c = mind.counts.held[i];
        if day.saturating_sub(c.renewed) < total {
            i += 1;
            continue;
        }
        mind.counts.held.remove(i);
        if let Some(deed) = c.deed() {
            mind.counts.heard_by.retain(|h| h.0 != deed);
        }
        let deed = match c.cause {
            Cause::Act(Act::Hands(deed)) => deed,
            // A look not done for so long: forgotten.
            Cause::Act(Act::Look) => {
                out.push(News::Look {
                    body: id,
                    step: super::LookStep::Fell {
                        looks: u32::from(c.tally.lived[DONE_GOOD])
                            + u32::from(c.tally.lived[DONE_BAD]),
                    },
                    at: now,
                });
                continue;
            }
            // Carrying home neither done nor renewed for so long:
            // forgotten.
            Cause::Act(Act::CarryHome) => {
                out.push(News::Carry {
                    body: id,
                    step: super::CarryStep::Faded { tally: c.tally },
                    at: now,
                });
                continue;
            }
        };
        mind.handwork
            .unkeep(&mut mind.ways.hands, deed, rules.needs.hands.seen_kept);
        out.push(news(
            id,
            deed,
            c.problem,
            CountStep::Faded {
                tally: c.tally,
                cost_minutes: c.cost_minutes(),
            },
            now,
        ));
    }
    out
}

/// A count told at a fire: the teller's lived numbers, fallen or not.
#[derive(Debug, Clone, Copy)]
struct Telling {
    teller: BodyId,
    deed: Deed,
    problem: Option<u8>,
    lived: [u16; 4],
    /// The day of the teller's last lived occasion of it.
    counted: u32,
    /// The day of its last renewal: a count not renewed for its whole
    /// seasons is told at half.
    renewed: u32,
    fell: bool,
}

impl Brains {
    /// At dawn (D66): each body's deeds kept neither done again nor heard
    /// of are forgotten ([`fade`]).
    pub(super) fn fade_counts(&mut self, world: &World, rules: &Content) {
        if rules.needs.causes.is_none() {
            return;
        }
        for (&id, mind) in &mut self.minds {
            let news = fade(world, rules, (id, mind));
            self.news.extend(news);
        }
    }

    /// At dawn, around each fire of `circles` (D66): each present tells
    /// its fallen deeds, then its counts that moved, the freshest first,
    /// `told_per_night` at most; each listener who keeps the same deed
    /// hears the count ([`Brains::hear_count`]).
    pub(super) fn tell_counts(
        &mut self,
        world: &World,
        rules: &Content,
        circles: &[(crate::Pos, Vec<BodyId>)],
    ) {
        let Some(causes) = &rules.needs.causes else {
            return;
        };
        let now = world.tick().0;
        let most = usize::try_from(causes.told_per_night).unwrap_or(usize::MAX);
        for (_, present) in circles {
            let mut tellings: Vec<Telling> = Vec::new();
            for &id in present {
                let Some(mind) = self.minds.get_mut(&id) else {
                    continue;
                };
                let counts = &mut mind.counts;
                let mut told = 0;
                for c in std::mem::take(&mut counts.fallen) {
                    let Some(deed) = c.deed() else {
                        continue;
                    };
                    if told < most && !self.ears.of(id).is_empty() {
                        tellings.push(Telling {
                            teller: id,
                            deed,
                            problem: c.problem,
                            lived: c.tally.lived,
                            counted: c.counted,
                            renewed: c.renewed,
                            fell: true,
                        });
                        told += 1;
                    }
                }
                // A look's count is not told yet (lot 3 of « apprendre »).
                let mut fresh: Vec<usize> = (0..counts.held.len())
                    .filter(|&i| counts.held[i].fresh && counts.held[i].deed().is_some())
                    .collect();
                fresh.sort_by_key(|&i| std::cmp::Reverse(counts.held[i].counted));
                for i in fresh {
                    let c = &mut counts.held[i];
                    c.fresh = false;
                    let Some(deed) = c.deed() else {
                        continue;
                    };
                    if told < most && !self.ears.of(id).is_empty() {
                        tellings.push(Telling {
                            teller: id,
                            deed,
                            problem: c.problem,
                            lived: c.tally.lived,
                            counted: c.counted,
                            renewed: c.renewed,
                            fell: false,
                        });
                        told += 1;
                    }
                }
            }
            for told in tellings {
                let listeners = u32::try_from(self.ears.of(told.teller).len()).unwrap_or(u32::MAX);
                self.news.push(news(
                    told.teller,
                    told.deed,
                    told.problem,
                    CountStep::Told {
                        listeners,
                        fell: told.fell,
                    },
                    now,
                ));
                for &id in present {
                    if self.ears.hears(id, told.teller) {
                        self.hear_count(world, rules, causes, id, told);
                    }
                }
            }
        }
    }

    /// `id` hears `told` at dawn (D66): when it keeps the same deed and
    /// the count is newer than the one it heard from that teller, it
    /// joins what it holds, the word's share of a lived one (its credit
    /// in the teller, halved for a count not renewed for its whole
    /// seasons, as a belief, weighed by its reserve): the teller's newer
    /// count in place of its older, the others' word and its people's
    /// tradition kept (the start kit, 20 December 2026; before, the last
    /// count heard replaced all it had heard). A fallen deed told is
    /// heard as its done occasions "done and nothing". Its own lived
    /// count stays apart. The deed may fall of it.
    fn hear_count(
        &mut self,
        world: &World,
        rules: &Content,
        causes: &Rules,
        id: BodyId,
        told: Telling,
    ) {
        let Some(mind) = self.minds.get_mut(&id) else {
            return;
        };
        let Some(i) = mind.counts.at(told.deed) else {
            return;
        };
        let before = mind
            .counts
            .heard_by
            .iter()
            .position(|h| h.0 == told.deed && h.1 == told.teller);
        if before.is_some_and(|b| told.counted <= mind.counts.heard_by[b].2) {
            return;
        }
        let dawn = super::today_u32(world);
        let mut credit = mind.credit(rules, (id, told.teller), dawn);
        let (whole, _) = causes.whole_days(world.calendar().days_per_cycle());
        if dawn.saturating_sub(told.renewed) >= whole {
            credit /= 2;
        }
        let mut lived = told.lived;
        if told.fell {
            // "It does not work": what it did, done and nothing.
            lived[DONE_BAD] = lived[DONE_BAD].saturating_add(lived[DONE_GOOD]);
            lived[DONE_GOOD] = 0;
        }
        // The word's law (lot 3b): a lived occasion told is worth its
        // share of one's own.
        let age = world.body(id).map_or(0, |b| world.age_milli(b));
        let share = u64::from(mind.word_share(rules, credit, age));
        let heard: [u16; 4] = std::array::from_fn(|k| {
            // lived * 100 hundredths * share / 1000.
            u16::try_from(u64::from(lived[k]) * share / 10).unwrap_or(u16::MAX)
        });
        let now = world.tick().0;
        let counts = &mut mind.counts;
        let was = if let Some(b) = before {
            let was = counts.heard_by[b].3;
            counts.heard_by[b] = (told.deed, told.teller, told.counted, heard);
            was
        } else {
            counts
                .heard_by
                .push((told.deed, told.teller, told.counted, heard));
            [0; 4]
        };
        let held = &mut counts.held[i];
        for k in 0..4 {
            held.tally.heard[k] = held.tally.heard[k]
                .saturating_sub(was[k])
                .saturating_add(heard[k]);
        }
        held.heard_from = Some((told.teller, told.counted));
        held.credit = credit;
        held.renewed = held.renewed.max(told.counted);
        self.news.push(news(
            id,
            told.deed,
            held.problem,
            CountStep::Heard {
                from: told.teller,
                credit,
                fell: told.fell,
            },
            now,
        ));
        let Some(kind) = held.problem else {
            return;
        };
        let worth = mind.counts.felt_minutes(kind);
        let held = mind.counts.held[i];
        let foreseen = minutes_permille(world, rules, mind, worth);
        let cost = minutes_permille(world, rules, mind, held.cost_minutes());
        if falls(causes, &held.tally, foreseen, cost) {
            let news = fall(rules, (id, mind), i, (worth, true), now);
            self.news.push(news);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World;
    use crate::hands::Gesture;
    use crate::map::Pos;
    use crate::time::Calendar;

    /// The repository's content, a valley of minute ticks and two bodies
    /// side by side with minds that never try (will 0): the rules,
    /// world, brains and bodies.
    fn valley() -> (Content, World, Brains, [BodyId; 2]) {
        let mut rules = crate::crops::tests::content();
        rules.needs.trials.try_percent_by_will = vec![(0, 0), (100, 100)];
        rules.needs.trials.try_floor_permille = 0;
        let mut world = World::with_valley(Calendar::new(1, 1440).unwrap(), &rules, 768);
        let side = i32::try_from(world.map().chunks_wide()).unwrap() * 32;
        let stand = (0..side)
            .flat_map(|y| (0..side).map(move |x| Pos::new(x, y)))
            .find(|&p| {
                world.map().is_passable(p) && world.map().is_passable(Pos::new(p.x + 1, p.y))
            })
            .unwrap();
        let a = world.spawn_body(stand);
        let b = world.spawn_body(Pos::new(stand.x + 1, stand.y));
        let mut brains = Brains::new(7);
        for id in [a, b] {
            brains.adopt(&world, &rules, id);
            brains.minds.get_mut(&id).unwrap().will = 0;
        }
        (rules, world, brains, [a, b])
    }

    /// A pick-up of the content's flint: a deed with no bearing on the
    /// cold.
    fn stone(rules: &Content) -> Deed {
        let on = u16::try_from(
            rules
                .materials
                .iter()
                .position(|m| m.id == "flint")
                .unwrap(),
        )
        .unwrap();
        Deed {
            gesture: Gesture::PickUp,
            on,
            with: super::super::NOTHING,
        }
    }

    /// `id` keeps `deed` against the cold, its count born today.
    fn keeps(world: &World, rules: &Content, brains: &mut Brains, id: BodyId, deed: Deed) {
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.ways.hands.add(deed);
        born(
            world,
            rules,
            mind,
            (deed, Some(cold)),
            (0, 0, world.tick().0),
        );
    }

    /// A dawn for `id`: done or not (taking `minutes`), woken cold or
    /// not. The cold is carried from the first cold dawn on.
    fn dawn(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        (done_it, minutes, cold): (bool, u32, bool),
    ) {
        let deed = stone(rules);
        let now = world.tick().0;
        let mind = brains.minds.get_mut(&id).unwrap();
        if done_it {
            done(mind, deed, minutes, (0, now));
        } else if let Some(i) = mind.counts.at(deed) {
            mind.counts.held[i].last_done = None;
        }
        let b = world.bodies.iter_mut().find(|b| b.id == id).unwrap();
        b.condition.cold = crate::Gauge::at(if cold { 80 } else { 10 });
        brains.wake_cold(world, rules);
    }

    /// The same dawns, done or not, warm or cold, in turn: nothing
    /// changes with the deed.
    fn as_often_without(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
        minutes: u32,
    ) {
        // The first cold dawn puts the cold on its mind.
        dawn(world, rules, brains, id, (false, 0, true));
        for _ in 0..3 {
            for (done_it, cold) in [(true, false), (true, true), (false, false), (false, true)] {
                dawn(world, rules, brains, id, (done_it, minutes, cold));
            }
        }
    }

    #[test]
    fn a_kept_deed_that_costs_and_changes_nothing_falls_and_is_seen() {
        let (rules, mut world, mut brains, [a, _]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        as_often_without(&mut world, &rules, &mut brains, a, 30);
        let mind = &brains.minds[&a];
        assert!(!mind.ways.hands.contains(deed), "fallen from its hands");
        assert!(mind.handwork.seen.contains(&deed), "remembered as seen");
        assert!(mind.counts.of(deed).is_none());
        assert_eq!(mind.counts.fallen.len(), 1, "to tell at its fire");
        assert!(brains.news.iter().any(|n| matches!(
            n,
            News::Count { body, step: CountStep::Fell { heard: false, cost_minutes, .. }, .. }
                if *body == a && *cost_minutes >= 20
        )));
        // What the cold costs it, as it felt it: 80 points undone at the
        // relief it believes a day (lot 2; the law's 600: 192 minutes).
        let cold = rules.needs.problems.kind_of("cold").unwrap();
        let relief = mind.soi.cold_relief(&rules);
        assert_eq!(mind.counts.felt_minutes(cold), 80 * 1_440 / relief);
    }

    #[test]
    fn a_kept_deed_that_costs_nothing_and_changes_nothing_stays() {
        let (rules, mut world, mut brains, [a, _]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        as_often_without(&mut world, &rules, &mut brains, a, 0);
        let mind = &brains.minds[&a];
        assert!(mind.ways.hands.contains(deed));
        let c = mind.counts.of(deed).unwrap();
        // Born done and good, and without it, gone badly (the occasion
        // its trial began from, lot 1 of « apprendre »), then six a side.
        assert_eq!(c.tally.lived, [4, 3, 3, 4]);
        assert_eq!(c.cost_minutes(), 0);
    }

    #[test]
    fn a_kept_deed_that_works_stays_for_its_cost() {
        let (rules, mut world, mut brains, [a, _]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        dawn(&mut world, &rules, &mut brains, a, (false, 0, true));
        for _ in 0..4 {
            dawn(&mut world, &rules, &mut brains, a, (true, 60, false));
            dawn(&mut world, &rules, &mut brains, a, (false, 60, true));
        }
        let mind = &brains.minds[&a];
        assert!(
            mind.ways.hands.contains(deed),
            "an hour for 192 minutes of cold spared"
        );
        // The first cold dawn only put the cold on its mind.
        // Born with the occasion its trial began from, without it.
        assert_eq!(mind.counts.of(deed).unwrap().tally.lived, [5, 0, 0, 5]);
    }

    #[test]
    fn a_count_told_is_heard_at_the_words_share_by_one_who_keeps_the_deed() {
        let (rules, mut world, mut brains, [a, b]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        dawn(&mut world, &rules, &mut brains, a, (false, 0, true));
        dawn(&mut world, &rules, &mut brains, a, (false, 0, false));
        let circle = [(Pos::new(0, 0), vec![a, b])];
        // One who does not keep it hears nothing of it.
        brains.sit_among(&circle);
        brains.tell_counts(&world, &rules, &circle);
        assert_eq!(brains.minds[&b].counts.held.len(), 0);
        assert!(!brains.minds[&a].counts.held[0].fresh, "told");
        // Kept, it hears the next count told.
        keeps(&world, &rules, &mut brains, b, deed);
        dawn(&mut world, &rules, &mut brains, a, (false, 0, false));
        brains.sit_among(&circle);
        brains.tell_counts(&world, &rules, &circle);
        let heard = brains.minds[&b].counts.of(deed).unwrap();
        let age = world.body(b).map_or(0, |x| world.age_milli(x));
        let share = u64::from(brains.minds[&b].word_share(&rules, heard.credit, age));
        let told = brains.minds[&a].counts.of(deed).unwrap().tally.lived;
        assert_eq!(told, [1, 0, 2, 1]);
        for (k, (&h, &t)) in heard.tally.heard.iter().zip(&told).enumerate() {
            assert_eq!(u64::from(h), u64::from(t) * share / 10, "cell {k}");
        }
        assert_eq!(heard.tally.lived, [1, 0, 0, 1], "its own count apart");
        assert_eq!(heard.heard_from.map(|h| h.0), Some(a));
        // A newer count of the same teller takes the place of its older;
        // what it held besides stays (the start kit, 20 December 2026: a
        // count heard joins, never replaces).
        let before = heard.tally.heard;
        let i = brains.minds[&b].counts.at(deed).unwrap();
        brains.minds.get_mut(&b).unwrap().counts.held[i].tally.heard[DONE_GOOD] += 50;
        let day = world.calendar().ticks_per_day();
        world.advance(day, &rules, &mut Vec::new());
        dawn(&mut world, &rules, &mut brains, a, (false, 0, false));
        brains.sit_among(&circle);
        brains.tell_counts(&world, &rules, &circle);
        let now = brains.minds[&b].counts.of(deed).unwrap();
        let joined = now.tally.heard;
        let share = u64::from(brains.minds[&b].word_share(&rules, now.credit, age));
        let told = brains.minds[&a].counts.of(deed).unwrap().tally.lived;
        assert_eq!(told, [1, 0, 3, 1]);
        assert_eq!(
            u64::from(joined[DONE_GOOD]),
            u64::from(before[DONE_GOOD]) + 50,
            "its own besides kept"
        );
        assert_eq!(
            u64::from(joined[NOT_GOOD]),
            3 * share / 10,
            "the newer in place"
        );
        // Told again with nothing newer: no news (no echo).
        brains.minds.get_mut(&a).unwrap().counts.held[0].fresh = true;
        let _ = brains.news();
        brains.sit_among(&circle);
        brains.tell_counts(&world, &rules, &circle);
        assert!(!brains.news().iter().any(|n| matches!(
            n,
            News::Count {
                step: CountStep::Heard { .. },
                ..
            }
        )));
    }

    #[test]
    fn a_fallen_deed_told_reaches_its_holders_as_done_and_nothing() {
        let (rules, mut world, mut brains, [a, b]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        keeps(&world, &rules, &mut brains, b, deed);
        as_often_without(&mut world, &rules, &mut brains, a, 30);
        assert!(!brains.minds[&a].ways.hands.contains(deed));
        brains.sit_among(&[(Pos::new(0, 0), vec![a, b])]);
        brains.tell_counts(&world, &rules, &[(Pos::new(0, 0), vec![a, b])]);
        let c = brains.minds[&b].counts.of(deed).unwrap();
        assert_eq!(c.tally.heard[DONE_GOOD], 0, "it does not work");
        assert!(c.tally.heard[DONE_BAD] > 0);
        assert!(brains.news.iter().any(|n| matches!(
            n,
            News::Count {
                step: CountStep::Told {
                    fell: true,
                    listeners: 1
                },
                ..
            }
        )));
        assert!(brains.minds[&a].counts.fallen.is_empty(), "told once");
    }

    #[test]
    fn a_deed_neither_done_nor_heard_of_fades_after_its_seasons() {
        let (rules, world, mut brains, [a, _]) = valley();
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        let (_, total) = rules
            .needs
            .causes
            .as_ref()
            .unwrap()
            .whole_days(world.calendar().days_per_cycle());
        brains.minds.get_mut(&a).unwrap().counts.held[0].renewed = 1;
        let mut w = world;
        w.advance(
            u64::from(total) * w.calendar().ticks_per_day(),
            &rules,
            &mut Vec::new(),
        );
        brains.fade_counts(&w, &rules);
        assert!(
            brains.minds[&a].ways.hands.contains(deed),
            "renewed a day later"
        );
        brains.minds.get_mut(&a).unwrap().counts.held[0].renewed = 0;
        brains.fade_counts(&w, &rules);
        assert!(!brains.minds[&a].ways.hands.contains(deed), "forgotten");
        assert!(brains.news.iter().any(|n| matches!(
            n,
            News::Count {
                step: CountStep::Faded { .. },
                ..
            }
        )));
    }

    #[test]
    fn without_the_section_nothing_is_counted() {
        let (mut rules, mut world, mut brains, [a, _]) = valley();
        rules.needs.causes = None;
        let deed = stone(&rules);
        keeps(&world, &rules, &mut brains, a, deed);
        as_often_without(&mut world, &rules, &mut brains, a, 30);
        let mind = &brains.minds[&a];
        assert!(mind.counts.held.is_empty() && mind.counts.felt.is_empty());
        assert!(mind.ways.hands.contains(deed));
    }

    fn rules() -> Rules {
        Rules::placeholders()
    }

    fn tally(lived: [u16; 4]) -> Tally {
        Tally {
            lived,
            ..Tally::default()
        }
    }

    #[test]
    fn what_comes_as_often_without_changes_nothing() {
        // Rescorla 1968: shocks as often with the tone as without, nothing
        // learnt of the tone.
        let t = tally([5, 5, 5, 5]);
        assert_eq!(t.effect_permille(), 0);
        assert!(t.mixed());
        // As many good after as without, many times: still nothing.
        let t = tally([40, 10, 40, 10]);
        assert_eq!(t.effect_permille(), 0);
        // Good after it every time, bad without it every time: it works.
        let t = tally([5, 0, 0, 5]);
        assert_eq!(t.effect_permille(), 1000);
        assert!(!t.mixed());
    }

    #[test]
    fn a_small_difference_on_few_occasions_is_mixed() {
        // 3 of 4 good done, 2 of 4 without: 250 per mille on 8 occasions,
        // under one over the root of 8 (354).
        let t = tally([3, 1, 2, 2]);
        assert_eq!(t.effect_permille(), 250);
        assert!(t.mixed());
        // The same shares on 80 occasions show (250 > 112).
        let t = tally([30, 10, 20, 20]);
        assert!(!t.mixed());
    }

    #[test]
    fn a_few_times_done_against_many_without_show_little() {
        // Four dawns done, three warm; seventy without, thirty warm: a
        // difference of 321 per mille, under what four can show (500).
        let t = tally([3, 1, 30, 40]);
        assert_eq!(t.effect_permille(), 322);
        assert!(t.mixed());
        // The same shares on forty done show.
        let t = tally([30, 10, 30, 40]);
        assert!(!t.mixed());
    }

    #[test]
    fn a_thing_that_costs_and_changes_nothing_falls_a_free_one_stays() {
        let r = rules();
        let t = tally([4, 4, 4, 4]);
        // Half an hour a dawn for nothing: it falls.
        assert!(falls(&r, &t, 150, 30));
        // Nothing for nothing: it stays (Foster and Kokko 2009).
        assert!(!falls(&r, &t, 150, 0));
        assert_eq!(balance(&t, 150, 0), 0);
    }

    #[test]
    fn a_difference_the_count_cannot_show_is_nothing() {
        let r = rules();
        // Slightly worse with it, on few occasions: nothing shown; free,
        // it stays.
        let t = tally([3, 2, 3, 1]);
        assert!(t.mixed());
        assert_eq!(balance(&t, 150, 0), 0);
        assert!(!falls(&r, &t, 150, 0));
        // Clearly worse with it: it falls, free or not.
        let t = tally([5, 15, 15, 5]);
        assert!(!t.mixed());
        assert!(falls(&r, &t, 150, 0));
    }

    #[test]
    fn a_thing_that_works_stays_for_its_cost() {
        let r = rules();
        // Warm every dawn after it, cold every dawn without: an hour of
        // walking for two hours of cold spared is worth it.
        let t = tally([6, 0, 0, 6]);
        assert_eq!(balance(&t, 120, 60), 60);
        assert!(!falls(&r, &t, 120, 60));
        // For three hours a dawn it is not.
        assert!(falls(&r, &t, 120, 180));
    }

    #[test]
    fn nothing_falls_before_each_side_is_counted() {
        let r = rules();
        // Done many times, never without: no comparison, no fall, however
        // much it costs (the fear one avoids is never tested).
        let t = tally([2, 9, 0, 0]);
        assert!(!falls(&r, &t, 150, 600));
        let t = tally([2, 9, 2, 0]);
        assert!(!falls(&r, &t, 150, 600), "two without, under three");
        let t = tally([2, 9, 3, 0]);
        assert!(falls(&r, &t, 150, 600));
    }

    #[test]
    fn intermittent_reward_lasts_while_without_is_worse() {
        // Humphreys 1939: good one time in two with it, never without: it
        // keeps a positive balance and stays.
        let r = rules();
        let t = tally([10, 10, 0, 12]);
        assert!(!falls(&r, &t, 120, 10));
        assert!(balance(&t, 120, 10) > 0);
    }

    #[test]
    fn a_count_heard_weighs_less_than_one_lived_and_is_a_doubt() {
        // Heard at 30 % of a credit of 100: 0.3 of an occasion a cell.
        let mut t = tally([0; 4]);
        t.heard = [30, 0, 0, 30];
        assert_eq!(t.sides(), (30, 30));
        let r = rules();
        // Nine heard occasions a side, from a teller believed at 100,
        // weigh 2.7 lived: not enough alone; ten weigh three.
        t.heard = [270, 0, 270, 0];
        assert!(!falls(&r, &t, 100, 30));
        t.heard = [300, 0, 300, 0];
        assert!(falls(&r, &t, 100, 30));
        // Heard from a teller believed at 40: most of it is doubt.
        let mut h = tally([0; 4]);
        h.heard = [300, 0, 0, 300];
        assert_eq!(h.doubt(3, 40), 60);
        // Its own long, clear count: little doubt.
        let own = tally([20, 0, 0, 20]);
        assert_eq!(own.doubt(3, 100), 0);
    }

    #[test]
    fn doubt_is_short_mixed_or_heard() {
        // Short: one occasion a side of three.
        assert!(tally([1, 0, 0, 1]).doubt(3, 100) >= 66);
        // Mixed: long but no difference.
        assert_eq!(tally([10, 10, 10, 10]).doubt(3, 100), 100);
        // Neither: a long count that shows.
        assert!(tally([18, 2, 2, 18]).doubt(3, 100) < 10);
    }

    #[test]
    fn a_season_where_the_problem_never_came_tells_nothing() {
        // The list's (a), 4 December 2026. Done in summer, never cold
        // then; not done in winter, cold: whole, the count would call it
        // a cure. Season by season, nothing compares it.
        let (spring, summer, winter) = (0, 1, 3);
        let mut t = Tally::default();
        for _ in 0..10 {
            t.live(DONE_GOOD, summer);
            t.live(NOT_BAD, winter);
        }
        assert!(tally(t.lived).effect_permille() > 900, "whole: a cure");
        assert_eq!(t.effect_permille(), 0, "by season: nothing shown");
        // A deed that helps in winter keeps its difference, the warm
        // seasons' many good nights not diluting it.
        let mut t = Tally::default();
        for i in 0..10 {
            t.live(if i < 8 { DONE_GOOD } else { DONE_BAD }, winter);
            t.live(if i < 2 { NOT_GOOD } else { NOT_BAD }, winter);
            t.live(DONE_GOOD, spring);
            t.live(NOT_GOOD, spring);
            t.live(NOT_GOOD, summer);
        }
        assert_eq!(t.effect_permille(), 600);
        assert!(!t.mixed());
        assert!(tally(t.lived).effect_permille() < 600, "whole, diluted");
    }

    #[test]
    fn a_count_is_light() {
        // The study supposed some 150 bytes for eight things held; one
        // thing held is this, sixteen at most a body.
        // 104 before lot D2: the price felt (4 bytes) and its alignment;
        // 112 before lot 1 of « apprendre »: what the good brought (4) and
        // the circumstances other than the season (8 of 10 bytes, L2).
        // 208 before lot 3a: the seen side (8).
        assert_eq!(std::mem::size_of::<Counted>(), 216);
        assert_eq!(std::mem::size_of::<Felt>(), 12);
    }

    #[test]
    fn the_root_is_exact_below() {
        for n in [0u64, 1, 2, 3, 4, 8, 9, 10, 99, 100, 101, 10_000, 123_456] {
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n, "{n}");
        }
    }
}
