//! Trust, lot 0: what each mind holds of the others, read as its
//! decisions read it today (9 December 2026; the study
//! `lot-5/confiance`, the project lead: « c'est un oui pour tout »). A
//! measure, read by no rule: a function of the minds as they are, which
//! changes no mind, no memo and no draw (the credit's jitter is a
//! stateless hash, [`crate::memory::credit`]).

use super::{Brains, Content, Mind, Record, Store, activity_index, doubt, today_u32};
use crate::BodyId;
use crate::World;
use std::collections::BTreeSet;

/// One person a mind holds something of: its trust in it, the credit a
/// call to move from it reads today, and what that rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trusted {
    /// Whom.
    pub who: BodyId,
    /// Its trust in `who` for a tale of no activity (`Mind::trust_in`),
    /// -100 to 100; 0 is a stranger.
    pub trust: i16,
    /// The credit a call to move from `who` reads today, 1 to 100: the
    /// path the call takes (`Mind::call_credit`), the night's jitter
    /// in.
    pub credit: u8,
    /// A stranger's credit read the same night by the same listener for
    /// the same teller (trust 0, the same jitter).
    pub stranger: u8,
    /// The activities it believes `who` best at, with its reputation
    /// credit today (0 to 100, faded): `content::ACTIVITIES` indices.
    pub reputed: Vec<(u8, u8)>,
    /// What its own verifications found of `who`, by activity, today
    /// (-100 to 100, faded).
    pub vouched: Vec<(u8, i16)>,
}

impl Mind {
    /// The credit a call to move from `caller` reads today (D56, D67):
    /// its reputation credit plus its own record when it believes
    /// `caller` best at living, else its ordinary credit in `caller`.
    pub(super) fn call_credit(
        &self,
        memory: &Store,
        rules: &Content,
        (seed, id, caller): (u64, BodyId, BodyId),
        today: u32,
    ) -> u8 {
        let rep = &rules.needs.reputation;
        let live = activity_index("live");
        match self.believed(memory, rep, live, today) {
            // Its own record of the caller weighs on its reputation (D67).
            Some((who, credit)) if who == caller => u8::try_from(
                (i16::from(credit) + self.vouched(rules, caller, Some(live), today)).clamp(1, 100),
            )
            .unwrap_or(1),
            _ => {
                let trust = self.trust_in(memory, rules, (caller, Some(live)), today);
                crate::memory::credit(seed, (id, self.will), (caller, trust), today, today)
            }
        }
    }

    /// Everyone it holds something of today ([`Trusted`]), by id.
    fn trusted(
        &self,
        memory: &Store,
        rules: &Content,
        (seed, id): (u64, BodyId),
        today: u32,
    ) -> Vec<Trusted> {
        let rep = &rules.needs.reputation;
        let mut reputed: Vec<(BodyId, u8, u8)> = self
            .reputed
            .iter()
            .filter_map(|b| match memory.get(b.access.record) {
                Some(Record::Reputed { who, .. }) => {
                    Some((*who, b.activity, Self::credit_today(b, memory, rep, today)))
                }
                _ => None,
            })
            .collect();
        reputed.sort_unstable();
        let vouched = doubt::records(&self.vouched, rules, today);
        let known: BTreeSet<BodyId> = reputed
            .iter()
            .map(|r| r.0)
            .chain(vouched.iter().map(|v| v.0))
            .filter(|&who| who != id)
            .collect();
        known
            .into_iter()
            .map(|who| Trusted {
                who,
                trust: self.trust_in(memory, rules, (who, None), today),
                credit: self.call_credit(memory, rules, (seed, id, who), today),
                stranger: crate::memory::credit(seed, (id, self.will), (who, 0), today, today),
                reputed: reputed
                    .iter()
                    .filter(|r| r.0 == who)
                    .map(|r| (r.1, r.2))
                    .collect(),
                vouched: vouched
                    .iter()
                    .filter(|v| v.0 == who)
                    .map(|v| (v.1, v.2))
                    .collect(),
            })
            .collect()
    }
}

impl Brains {
    /// What each mind holds of the others today, by mind ([`Trusted`]):
    /// the vivarium's trust block (`--count-trust`), a measure.
    #[must_use]
    pub fn trust_held(&self, world: &World, rules: &Content) -> Vec<(BodyId, Vec<Trusted>)> {
        let today = today_u32(world);
        self.minds
            .iter()
            .map(|(&id, mind)| {
                (
                    id,
                    mind.trusted(&self.memory, rules, (self.seed, id), today),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{Doubt, Reputation};
    use crate::map::Pos;

    fn rules() -> Content {
        let mut r = Content::sample();
        r.needs.reputation = Reputation::placeholders();
        r.needs.doubt = Some(Doubt::placeholders());
        r
    }

    #[test]
    fn a_mind_reads_whom_it_holds_as_a_call_reads_them() {
        let rules = rules();
        let rep = &rules.needs.reputation;
        let mut memory = Store::new();
        let me = BodyId(1);
        let (right, liar, best) = (BodyId(7), BodyId(9), BodyId(21));
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.will = 20;
        assert!(
            mind.trusted(&memory, &rules, (7, me), 3).is_empty(),
            "nobody held"
        );
        let live = activity_index("live");
        mind.vouch(&rules, (right, live), 100, 3);
        mind.vouch(&rules, (liar, live), -100, 3);
        assert!(mind.believe((me, me), (live, best), 19, (&mut memory, rep, 3)));
        mind.vouch(&rules, (best, live), 9, 3);
        let held = mind.trusted(&memory, &rules, (7, me), 3);
        let of = |who: BodyId| held.iter().find(|t| t.who == who).expect("held");
        assert_eq!(
            held.iter().map(|t| t.who).collect::<Vec<_>>(),
            [right, liar, best]
        );
        assert_eq!((of(right).trust, of(liar).trust), (100, -100));
        assert!(of(right).credit > of(right).stranger);
        assert!(
            of(liar).credit < of(liar).stranger,
            "found false: below a stranger"
        );
        assert_eq!(of(liar).vouched, [(live, -100)]);
        assert_eq!(of(best).reputed, [(live, 19)]);
        assert_eq!(
            of(best).credit,
            mind.call_credit(&memory, &rules, (7, me, best), 3),
            "read as a call reads it"
        );
    }
}
