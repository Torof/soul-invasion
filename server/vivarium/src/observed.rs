//! The couples as we observe them (30 December 2026, the decision of 29
//! December: no « married » box in any head; a couple is what we see).
//! The JSON's `couples_observed` block, counted at each dawn beside
//! [`crate::couples::Lived`] and without the world's register: an
//! observed couple at a dawn is two grown bodies (sixteen and more,
//! [`crate::nights::NightsProbe`]'s nights), each the one the other
//! turns to ([`sim::brain::Brains::standings_held`]'s figure, the
//! greatest refuge of `Mind::attachment`), whose last lays of the night
//! were in one campement by the chain
//! ([`sim::campement::Campements::fire_by_chain`], `camps.chain_tiles`,
//! D64: [`crate::couples::Lain::fire`]). The register
//! ([`sim::Body::spouse`]) is read only to compare (`last_dawn_also_written`,
//! `written_last_dawn`, `written_not_observed`: to delete at lot 9's
//! step 6). A body's partner ([`Observed::partner`]) is the other of its
//! latest observed pair: what every measure of « the two of a couple »
//! stands on (lot 9, step 2). A measure: no rule reads it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::BodyId;

use crate::couples::Lain;

/// The observed couples ([`crate::nights::NightsProbe::observed`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Observed {
    /// The dawns counted.
    dawns: u64,
    /// The pairs observed at the last dawn, the lower id first.
    last: BTreeSet<(BodyId, BodyId)>,
    /// Each pair ever observed and the dawns it was.
    seen: BTreeMap<(BodyId, BodyId), u64>,
    /// Of `last`, those the register writes spouses.
    last_written: u64,
    /// At the last dawn, the written couples both grown and alive, and
    /// those of them not observed.
    written: u64,
    written_unobserved: u64,
    /// The births, and those whose mother and register's father were an
    /// observed pair at the last dawn before.
    births: u64,
    births_of_pairs: u64,
    /// Each body's partner: the other of its latest observed pair.
    partners: BTreeMap<BodyId, BodyId>,
    /// Each change of a body's partner: the day (from 1) of the dawn,
    /// the body, its new partner.
    changes: Vec<(u64, BodyId, BodyId)>,
}

/// A pair, the lower id first.
fn pair(a: BodyId, b: BodyId) -> (BodyId, BodyId) {
    if a < b { (a, b) } else { (b, a) }
}

impl Observed {
    /// `id`'s partner, for every measure that means « the two of a
    /// couple » (lot 9, step 2, 30 December 2026): the other of its
    /// latest observed pair, alive or not; `None` when it was never
    /// observed in a pair.
    #[must_use]
    pub fn partner(&self, id: BodyId) -> Option<BodyId> {
        self.partners.get(&id).copied()
    }

    /// The couples of the measures: each body with its partner, once, the
    /// lower id first.
    #[must_use]
    pub fn couples(&self) -> BTreeSet<(BodyId, BodyId)> {
        self.partners.iter().map(|(&a, &b)| pair(a, b)).collect()
    }

    /// Each change of a body's partner, in order: the day (from 1) of
    /// the dawn, the body, its new partner.
    #[must_use]
    pub fn changes(&self) -> &[(u64, BodyId, BodyId)] {
        &self.changes
    }

    /// A dawn opening `day` (from 1): the pairs observed among `lain`
    /// (each living grown body's last lay, by id), `figures` naming whom
    /// each mind turns to.
    pub fn dawn(&mut self, day: u64, lain: &[Lain], figures: &BTreeMap<BodyId, BodyId>) {
        self.dawns += 1;
        self.last.clear();
        self.last_written = 0;
        self.written = 0;
        self.written_unobserved = 0;
        for (i, a) in lain.iter().enumerate() {
            for b in &lain[i + 1..] {
                let observed = figures.get(&a.id) == Some(&b.id)
                    && figures.get(&b.id) == Some(&a.id)
                    && a.fire.is_some()
                    && a.fire == b.fire;
                let written = a.spouse == Some(b.id) || b.spouse == Some(a.id);
                if observed {
                    self.last.insert(pair(a.id, b.id));
                    *self.seen.entry(pair(a.id, b.id)).or_default() += 1;
                    self.last_written += u64::from(written);
                    for (one, other) in [(a.id, b.id), (b.id, a.id)] {
                        if self.partners.insert(one, other) != Some(other) {
                            self.changes.push((day, one, other));
                        }
                    }
                }
                if written {
                    self.written += 1;
                    self.written_unobserved += u64::from(!observed);
                }
            }
        }
    }

    /// A birth, of `mother` and the register's `father`.
    pub fn born(&mut self, mother: BodyId, father: BodyId) {
        self.births += 1;
        self.births_of_pairs += u64::from(self.last.contains(&pair(mother, father)));
    }

    /// The JSON block.
    #[must_use]
    pub fn json(&self) -> Value {
        let mut lengths: Vec<u64> = self.seen.values().copied().collect();
        lengths.sort_unstable();
        // The lower of the two middle ones with an even count.
        let median = lengths
            .get(lengths.len().saturating_sub(1) / 2)
            .copied()
            .unwrap_or(0);
        json!({
            "dawns": self.dawns,
            "pairs_last_dawn": self.last.len(),
            "pair_dawns": lengths.iter().sum::<u64>(),
            "pairs_ever": lengths.len(),
            "median_dawns": median,
            "last_dawn_also_written": self.last_written,
            "written_last_dawn": self.written,
            "written_not_observed": self.written_unobserved,
            "births": self.births,
            "births_of_observed": self.births_of_pairs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::map::Pos;

    fn lain(id: u32, fire: Option<i32>, spouse: Option<u32>) -> Lain {
        Lain {
            id: BodyId(id),
            at: Some(Pos::new(0, 0)),
            fire: fire.map(|f| Pos::new(f, 0)),
            own: true,
            spouse: spouse.map(BodyId),
        }
    }

    #[test]
    fn a_pair_is_observed_when_each_turns_to_the_other_and_they_lay_at_one_fire() {
        let figures: BTreeMap<BodyId, BodyId> = [(1, 2), (2, 1), (3, 4), (4, 3), (5, 1)]
            .into_iter()
            .map(|(a, b)| (BodyId(a), BodyId(b)))
            .collect();
        let mut o = Observed::default();
        // 1 and 2: each other's figure at one fire, unwritten. 3 and 4:
        // written and each other's figure, at two fires. 5 turns to 1,
        // who does not turn to it; 6 and 7 lie out, written.
        let night = [
            lain(1, Some(0), None),
            lain(2, Some(0), None),
            lain(3, Some(0), Some(4)),
            lain(4, Some(90), Some(3)),
            lain(5, Some(0), None),
            lain(6, None, Some(7)),
            lain(7, None, None),
        ];
        o.dawn(2, &night, &figures);
        o.born(BodyId(2), BodyId(1));
        o.born(BodyId(4), BodyId(3));
        let mut next = night;
        next[3] = lain(4, Some(0), Some(3));
        o.dawn(3, &next, &figures);
        assert_eq!(
            o.json(),
            json!({
                "dawns": 2,
                "pairs_last_dawn": 2,
                "pair_dawns": 3,
                "pairs_ever": 2,
                "median_dawns": 1,
                "last_dawn_also_written": 1,
                "written_last_dawn": 2,
                "written_not_observed": 1,
                "births": 2,
                "births_of_observed": 1,
            })
        );
        // A partner is the other of the latest observed pair; 3 and 4
        // were one from the second dawn only.
        assert_eq!(o.partner(BodyId(1)), Some(BodyId(2)));
        assert_eq!(o.partner(BodyId(4)), Some(BodyId(3)));
        assert_eq!(o.partner(BodyId(5)), None);
        assert_eq!(o.partner(BodyId(6)), None);
        assert_eq!(
            o.changes(),
            [
                (2, BodyId(1), BodyId(2)),
                (2, BodyId(2), BodyId(1)),
                (3, BodyId(3), BodyId(4)),
                (3, BodyId(4), BodyId(3)),
            ]
        );
    }
}
