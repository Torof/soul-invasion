//! The lack of what is expected (D79, step 1, 26 December 2026, in
//! shadow; read by the night's price since 29 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-le-manque-de-l-autre-2026-12-26.md`;
//! the project lead: « ça ne doit pas être une somme, ça doit être un
//! choix fait à un moment. Qui peut bouger avec le temps… ce genre de
//! choix fait qu'augmenter pendant un certain temps, jusqu'à culminer, et
//! puis après il redescend, comme la douleur », and « Une loi, c'est une
//! loi du monde. Donc toutes les choses qui en découlent vont suivre le
//! même modèle »).
//!
//! **The law names no kind of thing.** What came, occasion after
//! occasion, is expected at the next: the chance it comes is a counted
//! belief ([`Known`], the piece of the law of 22 December: « à chaque
//! fois qu'il y a une déception, l'espoir baisse », the last result
//! weighing more than the old ones and fading), kept by a key the caller
//! chooses ([`Awaited`]). At an occasion, what was expected and is not
//! received leaves a lack in the need the thing served; what is received
//! answers the lack carried, in the share it gives of what was expected,
//! whoever or whatever it comes from: a [`Level`] kept from
//! one occasion to the next, fading between them as every memory does
//! ([`belief::aged`], half at a season, as a counted belief's fresh swing
//! fades). An expectation worn feeds the lack no more, and a lack fed no
//! more fades: it rises, peaks and falls with no peak nor length written.
//!
//! The caller says what an occasion is, what was expected and what was
//! received, in the unit of the need; this module knows neither. Its
//! first caller is the presence of one's own in one's night
//! ([`super::presence`]). No number is new: the share of a surprise and
//! the season are the counted belief's own.
//!
//! **Read by one choice** (D79 amended, 29 December 2026): the price of a
//! night reads the level its first caller keeps, as that night would
//! move it ([`super::presence::ahead`]). The hour's caller
//! ([`super::company_day`], D85) stays in shadow.

use std::collections::BTreeMap;

use super::belief;
use super::soi::{At, Known};

/// A level of lack, in the unit of the need its caller counts in, as it
/// was when it last moved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Level {
    level: i64,
    /// The moment it last moved, thousandths of a journée.
    moved: u64,
}

impl Level {
    /// The level at `milli` (thousandths of a journée), faded since it
    /// last moved as a counted belief's swing is, a season of `season`
    /// journées.
    pub(super) fn read(&self, milli: u64, season: u32) -> i64 {
        let age = u32::try_from(milli.saturating_sub(self.moved)).unwrap_or(u32::MAX);
        let left = belief::aged(self.level.unsigned_abs(), age, season.saturating_mul(1000));
        i64::try_from(left).unwrap_or(i64::MAX)
    }

    /// One occasion: what it kept, faded, is answered by what was
    /// `received`, in the share it gives of what was `expected` (all of
    /// it received, the lack carried ends; none, it stays whole); then
    /// what was expected and not received is added. Nothing expected:
    /// nothing is answered and nothing added. The level after.
    pub(super) fn occasion(&mut self, expected: i64, received: i64, at: At) -> i64 {
        let kept = self.read(at.milli, at.day.1);
        self.level = if expected > 0 {
            let short = expected - received.clamp(0, expected);
            let carried = i128::from(kept) * i128::from(short) / i128::from(expected);
            i64::try_from(carried).unwrap_or(kept) + short
        } else {
            kept
        };
        self.moved = at.milli;
        self.level
    }

    /// What `received` would answer of the lack carried over `permille`
    /// of an occasion, and nothing added: the share it gives of what was
    /// `expected`, of what the level reads now (the first half of
    /// [`Level::occasion`]; what is expected and not received is the
    /// occasion's own to add, when it is read). A pure read.
    pub(super) fn answer(&self, expected: i64, received: i64, at: At, permille: i64) -> i64 {
        if expected <= 0 {
            return 0;
        }
        let kept = i128::from(self.read(at.milli, at.day.1));
        let given = i128::from(received.clamp(0, expected));
        let whole = kept * given / i128::from(expected);
        i64::try_from(whole * i128::from(permille.clamp(0, 1000)) / 1000).unwrap_or(0)
    }

    /// The level answered by [`Level::answer`]: what is left of it, moved
    /// now. What was answered.
    pub(super) fn answered(&mut self, expected: i64, received: i64, at: At, permille: i64) -> i64 {
        let kept = self.read(at.milli, at.day.1);
        let by = self.answer(expected, received, at, permille).min(kept);
        self.level = kept - by;
        self.moved = at.milli;
        by
    }

    /// A share of an occasion, `permille` of it: the level moves by that
    /// share of what the whole occasion would move it (an hour's law read
    /// of a part of an hour). The level after.
    pub(super) fn part(&mut self, expected: i64, received: i64, at: At, permille: i64) -> i64 {
        let kept = self.read(at.milli, at.day.1);
        let mut whole = *self;
        let after = whole.occasion(expected, received, at);
        self.level = kept + (after - kept) * permille.clamp(0, 1000) / 1000;
        self.moved = at.milli;
        self.level
    }
}

/// What a mind expects, each thing by its key: the chance it comes at
/// its next occasion, as it lived it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Awaited<K: Ord> {
    of: BTreeMap<K, Known>,
}

impl<K: Ord> Default for Awaited<K> {
    fn default() -> Self {
        Self {
            of: BTreeMap::new(),
        }
    }
}

impl<K: Ord + Copy> Awaited<K> {
    /// The chance `key` comes at an occasion now, per mille: nothing
    /// lived of it, nothing expected.
    pub(super) fn chance(&self, key: K, at: At) -> i64 {
        self.of
            .get(&key)
            .map_or(0, |k| k.read(at.milli, at.day.1).clamp(0, 1000))
    }

    /// One occasion of `key` lived: it came or it did not.
    pub(super) fn occasion(&mut self, key: K, came: bool, at: At) {
        let seen = if came { 1000 } else { 0 };
        self.of.entry(key).or_default().occasion(seen, at);
    }

    /// A memory of `key` held before any occasion lived here (a start
    /// kit): it came at each of `occasions` occasions, in thousandths.
    /// Nothing when something is already held of it.
    pub(super) fn remembered(&mut self, key: K, occasions: u64, at: At) {
        if occasions == 0 || self.of.contains_key(&key) {
            return;
        }
        self.of.insert(
            key,
            Known {
                value: 1000,
                count: occasions,
                last: at.day.0,
                ..Known::default()
            },
        );
    }

    /// An amount of `key` lived, in the caller's unit: summed with what
    /// it holds of it, worn as every counted belief's occasions are
    /// ([`belief::aged`], half at a season).
    pub(super) fn poured(&mut self, key: K, amount: u64, at: At) {
        self.of.entry(key).or_default().pool(1000, amount, at);
    }

    /// What was poured of `key`, as it counts now.
    pub(super) fn poured_of(&self, key: K, at: At) -> u64 {
        self.of.get(&key).map_or(0, |k| k.occasions(at.day))
    }

    /// Each key it holds: what was poured of it or the occasions it
    /// rests on, as they count now, and its chance.
    pub(super) fn held(&self, at: At) -> Vec<(K, u64, i64)> {
        self.of
            .iter()
            .map(|(&k, known)| {
                let chance = known.read(at.milli, at.day.1).clamp(0, 1000);
                (k, known.occasions(at.day), chance)
            })
            .collect()
    }

    /// Only the keys `keep` says stay.
    pub(super) fn retain(&mut self, keep: &dyn Fn(K) -> bool) {
        self.of.retain(|&k, _| keep(k));
    }
}

#[cfg(test)]
mod tests {
    use super::{At, Awaited, Level};

    /// The model's hand table (a), § 5: a thing that came at every
    /// occasion (seventeen held, the steady count of an occasion a
    /// journée) and gave 463 comes no more. Nothing but the counted
    /// belief and the level: the lack rises some occasions, peaks, falls.
    #[test]
    fn a_thing_that_comes_no_more_is_lacked_more_then_less() {
        let season = 16;
        let share = 250;
        let mut awaited: Awaited<u8> = Awaited::default();
        awaited.remembered(0, 17_000, At::on((0, season), share));
        let mut level = Level::default();
        let (mut curve, mut expected) = (Vec::new(), Vec::new());
        for night in 1..=64u32 {
            let at = At::on((night, season), share);
            let chance = awaited.chance(0, at);
            expected.push(chance);
            curve.push(level.occasion(463 * chance / 1000, 0, at));
            awaited.occasion(0, false, at);
        }
        let of = |n: usize| (expected[n - 1], curve[n - 1]);
        // The card's hand figures: 463, 946, 1 121, 1 087, 766, 350, 60.
        assert_eq!(of(1), (1000, 463));
        for (night, hand) in [
            (3, 946),
            (6, 1121),
            (8, 1087),
            (16, 766),
            (32, 350),
            (64, 60),
        ] {
            let (_, lack) = of(night);
            assert!(
                (lack - hand).abs() <= 8,
                "night {night}: {lack} against {hand}"
            );
        }
        let peak = (1..=64).max_by_key(|&n| curve[n - 1]).unwrap();
        assert_eq!(peak, 6, "{curve:?}");
        let half = (peak..=64).find(|&n| curve[n - 1] * 2 < curve[peak - 1]);
        assert_eq!(half, Some(23), "{curve:?}");
        assert!(expected.windows(2).all(|w| w[1] <= w[0]), "{expected:?}");
    }

    /// What is received answers the lack carried in the share it gives
    /// of what was expected: a thing back after five occasions without
    /// it, the level falls at once; half of it, half the lack carried
    /// stays; nothing expected, nothing answered nor added; left alone
    /// it fades to nothing.
    #[test]
    fn what_is_received_answers_it_and_it_fades_to_nothing() {
        let at = |day| At::on((day, 16), 250);
        let mut level = Level::default();
        let mut last = 0;
        for night in 1..=5 {
            let now = level.occasion(400, 0, at(night));
            assert!(now > last, "night {night}: {now}");
            last = now;
        }
        assert!(last > 1700, "{last}");
        let mut half = level;
        assert_eq!(level.occasion(400, 400, at(6)), 0, "back: it ends at once");
        assert_eq!(level.occasion(400, 900, at(7)), 0, "more than expected");
        assert_eq!(half.occasion(400, 200, at(6)), last * 16 / 17 / 2 + 200);
        assert_eq!(level.occasion(400, 0, at(8)), 400);
        assert_eq!(
            level.occasion(0, 1000, at(9)),
            400 * 16 / 17,
            "nothing expected"
        );
        let mut level = Level::default();
        level.occasion(400, 0, at(4));
        assert_eq!(level.read(20_000, 16), 200, "half at a season");
        let mut n = 0;
        while level.occasion(0, 0, at(5 + n)) > 0 {
            n += 1;
            assert!(n < 200, "it never ends");
        }
    }

    /// Nothing lived of a thing, nothing expected of it; a memory held
    /// is not written over.
    #[test]
    fn nothing_lived_nothing_expected() {
        let at = At::on((3, 16), 250);
        let mut awaited: Awaited<u8> = Awaited::default();
        assert_eq!(awaited.chance(0, at), 0);
        awaited.occasion(0, false, at);
        assert_eq!(awaited.chance(0, at), 0);
        awaited.occasion(1, true, at);
        assert_eq!(awaited.chance(1, at), 1000);
        awaited.remembered(1, 5000, at);
        awaited.occasion(1, false, At::on((4, 16), 250));
        assert!(
            awaited.chance(1, At::on((4, 16), 250)) < 400,
            "one night held"
        );
        awaited.retain(&|k| k == 0);
        assert_eq!(awaited.chance(1, at), 0);
    }

    /// Amounts poured sum, and wear by half at a season.
    #[test]
    fn what_is_poured_sums_and_wears() {
        let mut held: Awaited<u8> = Awaited::default();
        held.poured(0, 600, At::on((3, 16), 250));
        held.poured(0, 400, At::on((3, 16), 250));
        held.poured(1, 0, At::on((3, 16), 250));
        let now = held.held(At::on((3, 16), 250));
        assert_eq!((now[0].1, now[1].1), (1000, 0));
        assert_eq!(held.held(At::on((19, 16), 250))[0].1, 500);
    }
}
