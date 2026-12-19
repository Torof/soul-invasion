//! The Willpower, read in one place (decision v3 § 3, lot 2, 19 December
//! 2026). Provisional and minimal: the price of a thought for the body
//! (Kool and Botvinick 2018; Westbrook et al. 2013; Lieder and Griffiths
//! 2020), the « richness of thought » of the lore (`docs/02-lore.md`) and
//! the « how far » of D12. Each lot of the decision adds its reading here,
//! and none reads `will` elsewhere, so that its study can recut it without
//! running through the brain. The older readings of `will` outside these
//! lots (the trials' chance, `try_percent_by_will`; the lessons' weight;
//! the order of speech at the fire) stay, named, until that study.
//!
//! **How it moves** (the project lead, 19 December 2026: « la volonté
//! c'est une barre qui monte et qui descend en fonction des actions, des
//! succès, des échecs. Elle est plus ou moins mise à la naissance et elle
//! évolue en fonction »): drawn at birth (`trials.will_innate`), then
//! moved by what one lives (D50's tempered will, rules 1, 2 and 4); it
//! never comes back toward its birth point, unlike the temperament's
//! dials ([`super::dials`]).
//!
//! **Lot 2's reading: the patience at birth.** Those who think more are a
//! little more patient (r ≈ 0.25, Shamosh and Gray 2008, 24 studies;
//! Dohmen et al. 2010); many very patient people think little. The
//! patience is a dial of its own; the Willpower at birth only leans it.
//!
//! **Lot 3b's reading: checking a teller** (decision v3 § 3, « vérifier
//! ce qu'on nous dit »). To check a teller is to recall what one lived of
//! its word and set it against what one saw: a thought, at its price.
//! One thinks the step while what it could change is worth its price
//! (Lieder and Griffiths 2020): what a check can change is the share of
//! the book's reading that its evidence makes beside the « not sure »
//! prior; its price falls as the will rises. The credulous think less,
//! they are not more partial (Pennycook and Rand 2019). Who does not
//! check reads the teller as the kit teaches the people
//! ([`crate::memory::credit`]).
//!
//! **Lot 5's reading: the places that come to mind** (decision v3 § 2.1,
//! « ce qui vient à l'esprit »). To recall one more place and think it
//! through is a thought, at its price: it comes to mind whole when what it
//! could add to the best already in mind, times the will, pays the price.
//! A weak memory costs more to bring back: recalling takes the longer as
//! the memory is the weaker, inversely to the journées lived there, faded
//! (ACT-R's retrieval, Anderson and Lebiere 1998: latency `F·e^−A`, its
//! base-level activation `A` the memory's frequency and recency, Anderson
//! and Schooler 1991). The price is the content's `moving.recall_price`
//! (réglé, controlled by the 2 to 4 options people recall, Morris et al.
//! 2021). The same form as checking a teller: what the step could change
//! against a price that falls as the will rises, never to nothing.

use crate::content::{Content, Trust};

/// Whether a mind of will `will` thinks one more place through (decision
/// lot 5): when what it could add over the best already in mind
/// (`could_add`, in per mille of a day of need over the stay) times its
/// will and its memory of the place (`lived`, the journées lived there,
/// faded, in thousandths) reaches the content's `moving.recall_price` a
/// journée. A price of 0: every place comes to mind.
pub(super) fn recalls(rules: &Content, will: u8, (could_add, lived): (i64, u64)) -> bool {
    let price = i128::from(rules.needs.moving.recall_price);
    price == 0 || i128::from(could_add) * i128::from(will) * i128::from(lived) >= price * 1000
}

/// Whether a mind of will `will` checks a teller of whom it holds
/// `evidence` (hundredths of a unit, right and wrong, its attachment
/// figure's start in) against the book's `prior` (decision lot 3b): when
/// the share its evidence makes of the book's reading, in percent, times
/// its will reaches the content's `trust.check_price` (réglé).
pub(super) fn checks(trust: &Trust, will: u8, (evidence, prior): (u64, u64)) -> bool {
    let all = (evidence + prior).max(1);
    evidence * 100 * u64::from(will) >= u64::from(trust.check_price) * all
}

/// Where the innate will `innate` stands among everyone's, as a standard
/// normal score, in thousandths: its middle rank on the content's
/// `trials.will_innate` table, through the probit. What the patience at
/// birth leans with (decision lot 2).
pub(super) fn patience_lean_milli(rules: &Content, innate: u8) -> i64 {
    let trials = &rules.needs.trials;
    let ranks = (0..=1000_u64).filter(|&p| trials.will_at(p) == innate);
    let (low, high) = ranks.fold((None, 0), |(low, _), p| (low.or(Some(p)), p));
    let middle = match low {
        Some(low) => u64::midpoint(low, high),
        // A will the table never draws (a test's): by its place among them.
        None => (0..=1000_u64)
            .find(|&p| trials.will_at(p) >= innate)
            .unwrap_or(1000),
    };
    super::dials::probit_milli(middle)
}
