//! A belief's width and its draw (decision v3 § 2.4, § 7 and § 9.3, lot
//! 3c, 21 December 2026; the project lead, 19 December 2026: « pour tout le
//! reste, je suis d'accord, vas-y »).
//!
//! **A belief of a place** is what its own notes or a tale say the place
//! gives over home, and the chance that it holds so rather than being no
//! better than home (D67's two outcomes of a tale, now one belief). The
//! chance is what its evidence makes beside the prior's
//! (`moving.known_days` journées, réglé, the weight of « no better than
//! home » before anything is known):
//!
//! - **its own journées there**, each counting less as it ages: a note a
//!   season old counts half, two seasons a third (forgetting is
//!   hyperbolic, Wixted and Ebbesen 1991; at D67's scale of a season: a
//!   memory fades and the place changes);
//! - **a tale alone**, its credit (the word's law, lot 3b: a place never
//!   seen holds nothing of one's own to set the word against);
//! - **a tale beside its own notes**, the share a word takes beside a
//!   lived journée ([`super::Mind::word_share`]): one's own notes no
//!   longer win whole; each counts by what it is worth.
//!
//! **Its width** is the spread of those two outcomes: the value times
//! `√(p (1 − p))`, `p` the chance. Narrow when the evidence is sure, wide
//! when it is thin or old (Kelly 2013: what foragers know of a place is as
//! good as how much and how lately they saw it). Before, a gain was read at
//! the low end of what one's notes tell, the same for all
//! (`moving.known_days` as `n / (n + 4)`), and one's own memory was doubted
//! apart, by its age in a straight line over a season and half for notes
//! of another season (`doubt::own_doubt`): both are this one belief now.
//!
//! **The draw** (Vul et al. 2014, « one and done »; Wilson et al. 2014):
//! a choice reads one draw of the belief, not its mean. One rank a belief,
//! a stateless hash of what is known (the body, the place, its last
//! journée there, the tale's teller and what it said: D24): the same
//! knowledge, the same draw; a new journée there or a new tale redraws
//! it, never the journée nor the thought. The rank is kept as the belief
//! widens with age, so the value drawn drifts away from the mean gently,
//! without flipping. **The tolerance of the unknown**
//! ([`super::Mind::tolerance_milli`]) moves the rank, and only that: in a
//! narrow belief it changes nothing. The value drawn stays within the two
//! outcomes, no better than told, no worse than home.

use super::{Mind, PlaceKey, Pos, place_of};
use crate::content::Content;
use crate::r#gen::scatter::{self, purpose};

impl Mind {
    /// Its tolerance of the unknown now, `age_milli` thousandths of a year
    /// old (lot 3c), in thousandths of a belief's deviation: its dial at
    /// the content's scale, and the youth's lean, sliding to nothing at
    /// `temperament.unknown_years` (Tymula et al. 2012).
    pub(super) fn tolerance_milli(&self, rules: &Content, age_milli: u64) -> i64 {
        let t = &rules.needs.temperament;
        let z = self.dials.map_or(0, |d| d.unknown.z());
        let grown = u64::from(t.unknown_years) * 1000;
        let lean = if age_milli < grown {
            i64::from(t.unknown_young_milli) * i64::try_from(grown - age_milli).unwrap_or(0)
                / i64::try_from(grown).unwrap_or(1).max(1)
        } else {
            0
        };
        z * i64::from(t.unknown_spread_milli) / 1000 + lean
    }
}

/// What a mind's own notes of a place hold (lot 3c): the journées lived
/// there, in thousandths, each counted less as it ages, and the last
/// journée it lived there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Notes {
    /// The journées lived there, aged, in thousandths.
    pub(super) lived: u64,
    /// The last journée it lived there.
    pub(super) last: u32,
}

/// `lived` thousandths of a journée, last lived `age` journées ago, as
/// they count now: halved at a season's age (`season` journées), a third
/// at two seasons.
#[must_use]
pub(super) fn aged(lived: u64, age: u32, season: u32) -> u64 {
    let season = u64::from(season.max(1));
    lived * season / (season + u64::from(age))
}

/// `mind`'s notes of the place of `at` and of the grove it stands in
/// (`sides`: the place's and the grove's), aged on `today`: the more of
/// the two, as its notes of the place are read ([`super::own_gain`]).
#[must_use]
pub(super) fn notes(mind: &Mind, at: Pos, sides: (i32, i32), today: u32, season: u32) -> Notes {
    let keys = [
        (place_of(at, sides.0), false),
        (place_of(at, sides.1), true),
    ];
    let mut out = Notes::default();
    for (key, grove) in keys {
        let mut sum = 0;
        for l in mind
            .lived
            .iter()
            .filter(|l| l.place == key && l.grove == grove && l.lived() > 0)
        {
            sum += aged(l.lived(), today.saturating_sub(l.last), season);
            out.last = out.last.max(l.last);
        }
        out.lived = out.lived.max(sum);
    }
    out
}

/// How much of its own memory of the place of `at` its age has taken, in
/// percent (lot 3c; before, `doubt::own_doubt`): what the newest of what
/// it saw or lived there lost of its weight ([`aged`]): its last look at
/// the place itself, or its last journée gathering there; 100 when it
/// never saw it itself. The doubt the day's weighing reads of a place it
/// gathers at (D66): what it saw there is a fact, only its age weighs (a
/// place seen, 22 December 2026: before, 100 with no journée lived there,
/// a place seen this very hour weighed as likely as not).
#[must_use]
pub(super) fn forgotten(mind: &Mind, at: Pos, sides: (i32, i32), today: u32, season: u32) -> u8 {
    let n = notes(mind, at, sides, today, season);
    let lived = (n.lived > 0).then_some(n.last);
    let looked = mind
        .places
        .get(&place_of(at, sides.0))
        .and_then(|p| p.looked_day);
    let Some(last) = lived.max(looked) else {
        return 100;
    };
    let age = u64::from(today.saturating_sub(last));
    let season = u64::from(season.max(1));
    u8::try_from(age * 100 / (season + age)).unwrap_or(100)
}

/// The chance, per mille, that evidence of `lived` thousandths of a
/// journée holds against the prior's `known_days` journées.
#[must_use]
pub(super) fn held(lived: u64, known_days: u32) -> u32 {
    let prior = u64::from(known_days) * 1000;
    if lived + prior == 0 {
        return 1000;
    }
    u32::try_from(lived * 1000 / (lived + prior)).unwrap_or(1000)
}

/// The rank of `id`'s belief of `place`, per mille (lot 3c): a hash of
/// what it knows of it (`known`: its last journée there, the teller and
/// what the tale said), never of the journée it thinks.
#[must_use]
pub(super) fn rank(seed: u64, id: u32, place: PlaceKey, known: [u64; 4]) -> u64 {
    let (x, y) = place;
    // Six keys at most a roll: the place's two halves in one.
    let keys = [
        u64::from(id),
        (u64::from(x.cast_unsigned()) << 32) | u64::from(y.cast_unsigned()),
        known[0],
        known[1],
        known[2],
        known[3],
    ];
    scatter::roll(seed, purpose::BELIEF_DRAW, &keys) % 1000
}

/// The value drawn in a belief held at `held` per mille, as a share of
/// what was noted or told, per mille: its `rank` read through the probit,
/// moved by its `tolerance` (thousandths of a deviation), at the belief's
/// width `√(held (1000 − held))`; within nothing (no better than home) and
/// all (as told).
#[must_use]
pub(super) fn drawn(held: u32, rank: u64, tolerance: i64) -> u32 {
    let p = i64::from(held.min(1000));
    // The middle of its thousandth, the two halves alike.
    let below = if rank < 500 { rank } else { rank.min(999) + 1 };
    let z = super::dials::probit_milli(below) + tolerance;
    let width = (p * (1000 - p)).isqrt();
    u32::try_from((p + z * width / 1000).clamp(0, 1000)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_counts_half_at_a_season_and_the_prior_weighs_its_journees() {
        assert_eq!(aged(4000, 0, 16), 4000);
        assert_eq!(aged(4000, 16, 16), 2000);
        assert_eq!(aged(4000, 32, 16), 1333);
        assert_eq!(held(4000, 4), 500);
        assert_eq!(held(0, 4), 0);
        assert_eq!(held(0, 0), 1000);
    }

    #[test]
    fn a_draw_spreads_in_a_wide_belief_and_stays_in_a_sure_one() {
        // Sure either way: the draw is the belief.
        assert_eq!(drawn(1000, 10, -2000), 1000);
        assert_eq!(drawn(0, 990, 2000), 0);
        // Even odds: the middle rank at the mean, the ends at the two
        // outcomes.
        assert!((490..=510).contains(&drawn(500, 499, 0)));
        assert_eq!(drawn(500, 999, 0), 1000);
        assert_eq!(drawn(500, 0, 0), 0);
        // The intolerant reads the same rank lower, more in a wide belief.
        let wide = drawn(500, 700, 0) - drawn(500, 700, -500);
        let narrow = drawn(950, 700, 0) - drawn(950, 700, -500);
        assert!(wide > narrow && narrow > 0, "{wide} {narrow}");
    }
}
