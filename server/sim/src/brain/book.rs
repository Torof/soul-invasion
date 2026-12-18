//! The trust book (decision v3 piece 9, lot 3a, 20 December 2026; the
//! trust study `content/ai-reserve/review/vivarium/lot-5/confiance`, its
//! § 3 as corrected by its audits; the project lead, 9 December 2026:
//! « c'est un oui pour tout… un seul cœur »).
//!
//! - **One trust per person known**, never by activity: what its own
//!   lived checks found of that person's word, right and wrong, and the
//!   journée it last lived something with it or saw it at its fire.
//! - **Read** as -100 to 100, 0 a stranger: `(right − wrong) / (right +
//!   wrong + prior)`, the beta estimate of « his word holds » with a « not
//!   sure » prior (Jøsang and Ismail 2002), on the scale every credit
//!   reads ([`crate::memory::credit`]). One word found false moves a
//!   stranger a lot and an old companion little (Behrens et al. 2008). A
//!   child's attachment figure starts with some « right » (Corriveau and
//!   Harris 2009).
//! - **Learnt from what one lived**: a place heard of, glanced at; a
//!   place called, gone to see; a home trial after a call, kept or given
//!   up; a gathering call joined, back fed or empty. One lived event, one
//!   move. Hearing alone moves nobody.
//! - **Forgotten** by new evidence (past the window, both counts shrink
//!   together) and slowly while apart (a power-like fade, Wixted and
//!   Ebbesen 1991; wrongs kept twice as long, Buchner et al. 2009), never
//!   while one sees the other at one's fire. Nothing runs by tick: the
//!   fade is read, and folded in when something is written.
//! - **Room**: at most `trust.known` people; a newcomer lets go first one
//!   read exactly as if absent (no decision changes), else the one with
//!   the least evidence left.
//!
//! Lightness: twelve bytes a person kept.

use crate::BodyId;
use crate::content::Trust;

/// Hundredths of a unit of evidence.
const UNIT: u64 = 100;

/// One person a book keeps: what was lived of its word, in hundredths of
/// a unit, and the journée of the last thing lived with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Known {
    pub(super) who: BodyId,
    right: u16,
    wrong: u16,
    day: u32,
}

impl Known {
    /// Its counts on `today`, faded by the time apart: a journée after
    /// the last one together is not yet apart.
    fn left(self, rules: &Trust, today: u32) -> (u64, u64) {
        let apart = u64::from(today.saturating_sub(self.day).saturating_sub(1));
        let h = u64::from(rules.apart_days.max(1));
        (
            share(u64::from(self.right), h, h + apart),
            share(u64::from(self.wrong), 2 * h, 2 * h + apart),
        )
    }
}

/// `x × num / den`, rounded to the nearest.
fn share(x: u64, num: u64, den: u64) -> u64 {
    (x * num + den / 2) / den.max(1)
}

/// What a mind holds of the others' word.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Book {
    known: Vec<Known>,
}

impl Book {
    /// How many people it keeps.
    pub(super) fn len(&self) -> usize {
        self.known.len()
    }

    /// Its trust in `who` on `today`, -100 to 100, 0 a stranger;
    /// `figure`: `who` is its attachment figure.
    pub(super) fn trust(&self, rules: &Trust, (who, figure): (BodyId, bool), today: u32) -> i16 {
        if !rules.on() {
            return 0;
        }
        let held = self
            .known
            .iter()
            .find(|k| k.who == who)
            .map_or((0, 0), |k| k.left(rules, today));
        read(rules, held, figure)
    }

    /// What it lived of `who`'s word, faded to `today`: (right, wrong) in
    /// hundredths of a unit.
    pub(super) fn evidence(&self, rules: &Trust, who: BodyId, today: u32) -> (u64, u64) {
        self.known
            .iter()
            .find(|k| k.who == who)
            .map_or((0, 0), |k| k.left(rules, today))
    }

    /// What it holds of `who`'s word on `today` as its reading counts it
    /// (lot 3b): (right, wrong) in hundredths of a unit, faded, its
    /// attachment figure's start in the right; nothing without a book.
    pub(super) fn held(
        &self,
        rules: &Trust,
        (who, figure): (BodyId, bool),
        today: u32,
    ) -> (u64, u64) {
        if !rules.on() {
            return (0, 0);
        }
        let (right, wrong) = self.evidence(rules, who, today);
        let start = if figure {
            u64::from(rules.figure_units) * UNIT
        } else {
            0
        };
        (right + start, wrong)
    }

    /// Everyone it keeps, by id.
    pub(super) fn whom(&self) -> Vec<BodyId> {
        let mut w: Vec<BodyId> = self.known.iter().map(|k| k.who).collect();
        w.sort_unstable();
        w
    }

    /// One lived event of `who`'s word on `today`: `(right, wrong)` in
    /// hundredths of a unit ([`Trust::event`]). Its trust before and
    /// after; `None` with no book or nothing to add.
    pub(super) fn learn(
        &mut self,
        rules: &Trust,
        (who, figure): (BodyId, bool),
        (right, wrong): (u64, u64),
        today: u32,
    ) -> Option<(i16, i16)> {
        if !rules.on() || right + wrong == 0 {
            return None;
        }
        let before = self.trust(rules, (who, figure), today);
        let (r, w) = if let Some(i) = self.known.iter().position(|k| k.who == who) {
            let (r, w) = self.known.swap_remove(i).left(rules, today);
            (r + right, w + wrong)
        } else {
            self.make_room(rules, today);
            (right, wrong)
        };
        let window = u64::from(rules.window_units) * UNIT;
        let (r, w) = if r + w > window {
            (share(r, window, r + w), share(w, window, r + w))
        } else {
            (r, w)
        };
        self.known.push(Known {
            who,
            right: u16::try_from(r).unwrap_or(u16::MAX),
            wrong: u16::try_from(w).unwrap_or(u16::MAX),
            day: today,
        });
        self.known.sort_unstable_by_key(|k| k.who);
        Some((before, self.trust(rules, (who, figure), today)))
    }

    /// `who` was at its fire tonight: they were not apart. What it holds
    /// of it is folded to `today` and its day renewed.
    pub(super) fn together(&mut self, rules: &Trust, who: BodyId, today: u32) {
        if let Some(k) = self.known.iter_mut().find(|k| k.who == who)
            && k.day < today
        {
            let (r, w) = k.left(rules, today);
            k.right = u16::try_from(r).unwrap_or(u16::MAX);
            k.wrong = u16::try_from(w).unwrap_or(u16::MAX);
            k.day = today;
        }
    }

    /// Room for one more: every person read exactly as if it held nothing
    /// of it let go; else the one with the least evidence left (the
    /// oldest day, then the smallest id, at a tie).
    fn make_room(&mut self, rules: &Trust, today: u32) {
        let most = usize::try_from(rules.known).unwrap_or(usize::MAX);
        if self.known.len() < most {
            return;
        }
        self.known.retain(|k| {
            let held = k.left(rules, today);
            read(rules, held, false) != read(rules, (0, 0), false)
        });
        if self.known.len() < most {
            return;
        }
        if let Some(i) = self
            .known
            .iter()
            .enumerate()
            .min_by_key(|(_, k)| {
                let (r, w) = k.left(rules, today);
                (r + w, k.day, k.who)
            })
            .map(|(i, _)| i)
        {
            self.known.remove(i);
        }
    }
}

/// A trust read from evidence left (hundredths of a unit), -100 to 100.
fn read(rules: &Trust, (right, wrong): (u64, u64), figure: bool) -> i16 {
    let right = right
        + if figure {
            u64::from(rules.figure_units) * UNIT
        } else {
            0
        };
    let all =
        i64::try_from(right + wrong + u64::from(rules.prior_units) * UNIT).unwrap_or(i64::MAX);
    let diff = i64::try_from(right).unwrap_or(i64::MAX) - i64::try_from(wrong).unwrap_or(i64::MAX);
    // Rounded to the nearest, halves away from nothing.
    let t = (200 * diff + diff.signum() * all) / (2 * all.max(1));
    i16::try_from(t.clamp(-100, 100)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_wrong_moves_a_stranger_more_than_an_old_companion_and_apart_fades_to_not_sure() {
        let rules = Trust::placeholders();
        let (stranger, old) = (BodyId(3), BodyId(4));
        let mut book = Book::default();
        // An old companion: twelve units right, four wrong (two words
        // found false), on journée 10.
        book.learn(&rules, (old, false), (1200, 400), 10);
        assert_eq!(book.trust(&rules, (old, false), 10), 44);
        assert_eq!(book.trust(&rules, (stranger, false), 10), 0);
        let once = rules.event(false, 100);
        let of_stranger = book.learn(&rules, (stranger, false), once, 10);
        let of_old = book.learn(&rules, (old, false), once, 10);
        assert_eq!(of_stranger, Some((0, -50)), "a stranger found false once");
        assert_eq!(of_old, Some((44, 30)), "an old companion, a little");
        // Past the window both shrink together: 16 units at most.
        let (r, w) = book.evidence(&rules, old, 10);
        assert_eq!(r + w, 1600);
        // A cycle apart: the rights halve, the wrongs keep two thirds.
        let (r0, _) = book.evidence(&rules, old, 10);
        let (r1, w1) = book.evidence(&rules, old, 10 + 1 + 64);
        assert_eq!(r1, r0.div_ceil(2));
        assert!(w1 * 3 >= w * 2 - 2 && w1 < w);
        // Seen at one's fire each night: nothing fades.
        let mut seen = book.clone();
        for day in 11..=75 {
            seen.together(&rules, old, day);
        }
        assert_eq!(seen.evidence(&rules, old, 75), (r0, w));
        // Only rights, apart: toward a stranger, never under one.
        let mut b = Book::default();
        b.learn(&rules, (stranger, false), (300, 0), 1);
        assert!((1..=100).all(|k| b.trust(&rules, (stranger, false), k * 50) >= 0));
        // The figure starts above a stranger; found false, it drops.
        assert_eq!(Book::default().trust(&rules, (old, true), 1), 50);
    }

    #[test]
    fn a_newcomer_lets_go_one_read_as_absent_else_the_least_evidence() {
        let mut rules = Trust::placeholders();
        rules.known = 3;
        let mut book = Book::default();
        book.learn(&rules, (BodyId(1), false), (100, 0), 1);
        book.learn(&rules, (BodyId(2), false), (25, 0), 1);
        book.learn(&rules, (BodyId(3), false), (100, 100), 1);
        // 3 reads as a stranger (one right, one wrong unit): let go first.
        book.learn(&rules, (BodyId(4), false), (100, 0), 2);
        assert_eq!(book.whom(), [BodyId(1), BodyId(2), BodyId(4)]);
        // None reads as absent: the least evidence left goes.
        book.learn(&rules, (BodyId(5), false), (100, 0), 3);
        assert_eq!(book.whom(), [BodyId(1), BodyId(4), BodyId(5)]);
        assert!(book.len() <= 3);
    }
}
