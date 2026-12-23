//! What a held course rests on (weigh on news, 23 December 2026).
//!
//! The law, for every course and every person: a course it holds rests on
//! what it saw true when it weighed it; seen no longer true, or seen true
//! again, it is news, and it weighs again. A weighing's exit that read a
//! fact by its eyes, and would have gone another way had the fact been
//! other, keeps the fact as it read it ([`Rests::keep`]); between two
//! thoughts its eyes read it again each tick ([`Rests::changed`]), awake:
//! one asleep sees nothing. Before, only what a thought happened to read
//! again was seen changed, and a body that thought at every act's end read
//! often enough; thinking at the news alone, a fact changed between two
//! thoughts was never seen.
//!
//! Seen in humans: an intention is reconsidered when what it presupposes
//! is seen to fail, not at every step (Bratman 1987, *Intention, Plans,
//! and Practical Reason*).
//!
//! The facts are their readers' own: each names who reads it by sight.

use super::carer;

/// A fact read by sight, by the piece that reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fact {
    /// A fact of its carer ([`carer::Fact`]).
    Carer(carer::Fact),
}

/// The facts its course rests on, each as it read it at its weighing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Rests([Option<(Fact, bool)>; 4]);

impl Rests {
    /// Its course rests on `fact` read `was`; a fact already kept is read
    /// anew.
    pub(super) fn keep(&mut self, fact: Fact, was: bool) {
        let at = self
            .0
            .iter()
            .position(|k| k.is_some_and(|(f, _)| f == fact))
            .or_else(|| self.0.iter().position(Option::is_none));
        if let Some(at) = at {
            self.0[at] = Some((fact, was));
        }
    }

    /// The facts `of` picks are let go: their reader reads them anew.
    pub(super) fn let_go(&mut self, of: impl Fn(Fact) -> bool) {
        for k in &mut self.0 {
            if k.is_some_and(|(f, _)| of(f)) {
                *k = None;
            }
        }
    }

    /// Nothing kept.
    pub(super) fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    /// Whether a fact it rests on reads other than it was, by `read`.
    pub(super) fn changed(&self, read: impl Fn(Fact) -> bool) -> bool {
        self.0
            .iter()
            .flatten()
            .any(|&(fact, was)| read(fact) != was)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BodyId;

    #[test]
    fn a_fact_kept_reads_changed_when_it_is_other_and_only_then() {
        let seen = Fact::Carer(carer::Fact::Seen(BodyId(1)));
        let grown = Fact::Carer(carer::Fact::GrownBy(BodyId(1)));
        let mut rests = Rests::default();
        assert!(rests.is_empty() && !rests.changed(|_| true));
        rests.keep(seen, false);
        rests.keep(grown, true);
        assert!(!rests.changed(|f| f == grown));
        // No longer true, or true again: either is news.
        assert!(rests.changed(|_| false));
        assert!(rests.changed(|_| true));
        rests.keep(seen, true);
        assert!(!rests.changed(|_| true));
        rests.let_go(|f| f == seen);
        assert!(rests.changed(|_| false) && !rests.changed(|_| true));
    }
}
