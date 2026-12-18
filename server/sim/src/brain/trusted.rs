//! Trust, lot 0: what each mind holds of the others, read as its
//! decisions read it today (9 December 2026; the study
//! `lot-5/confiance`, the project lead: « c'est un oui pour tout »). A
//! measure, read by no rule: a function of the minds as they are, which
//! changes no mind, no memo and no draw (the credit's jitter is a
//! stateless hash, [`crate::memory::credit`]). Since lot 3a (20 December
//! 2026) what each holds is its trust book (`brain::book`).

use super::{Brains, Content, Mind, today_u32};
use crate::BodyId;
use crate::World;

/// One person a mind holds something of: its trust in it, the credit a
/// call to move from it reads today, and what that rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trusted {
    /// Whom.
    pub who: BodyId,
    /// Its trust in `who` (`Mind::trust`), -100 to 100; 0 is a stranger.
    pub trust: i16,
    /// The credit a call to move from `who` reads today, 1 to 100: the
    /// path the call takes (`Mind::call_credit`), the night's jitter
    /// in.
    pub credit: u8,
    /// A stranger's credit read the same night by the same listener for
    /// the same teller (trust 0, the same jitter).
    pub stranger: u8,
    /// What it lived of `who`'s word, faded to today, in hundredths of a
    /// unit: found as told.
    pub right: u32,
    /// The same, found false.
    pub wrong: u32,
}

impl Mind {
    /// The credit a call to move from `caller` reads today (D56, D67): its
    /// ordinary credit in `caller` ([`crate::memory::credit`]) of its
    /// trust in it (trust, lot 1, 9 December 2026: before, one it believed
    /// best at living was read at its raw reputation credit plus its own
    /// record, 0 to 100 taken as a credit, so that following a caller well
    /// made him less believed; lot 3a, 20 December 2026: its book's).
    pub(super) fn call_credit(
        &self,
        rules: &Content,
        (seed, id, caller): (u64, BodyId, BodyId),
        today: u32,
    ) -> u8 {
        let trust = self.trust(rules, caller, today);
        crate::memory::credit(seed, (id, self.will), (caller, trust), today, today)
    }

    /// Everyone it holds something of today ([`Trusted`]), by id.
    fn trusted(&self, rules: &Content, (seed, id): (u64, BodyId), today: u32) -> Vec<Trusted> {
        self.book
            .whom()
            .into_iter()
            .filter(|&who| who != id)
            .map(|who| {
                let (right, wrong) = self.book.evidence(&rules.needs.trust, who, today);
                Trusted {
                    who,
                    trust: self.trust(rules, who, today),
                    credit: self.call_credit(rules, (seed, id, who), today),
                    stranger: crate::memory::credit(seed, (id, self.will), (who, 0), today, today),
                    right: u32::try_from(right).unwrap_or(u32::MAX),
                    wrong: u32::try_from(wrong).unwrap_or(u32::MAX),
                }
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
            .map(|(&id, mind)| (id, mind.trusted(rules, (self.seed, id), today)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Trust;
    use crate::map::Pos;

    fn rules() -> Content {
        let mut r = Content::sample();
        r.needs.trust = Trust::placeholders();
        r
    }

    #[test]
    fn a_mind_reads_whom_it_holds_as_a_call_reads_them() {
        let rules = rules();
        let me = BodyId(1);
        let (right, liar) = (BodyId(7), BodyId(9));
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.will = 20;
        assert!(mind.trusted(&rules, (7, me), 3).is_empty(), "nobody held");
        mind.learn_of(&rules, right, (true, 100), 3);
        mind.learn_of(&rules, liar, (false, 100), 3);
        let held = mind.trusted(&rules, (7, me), 3);
        let of = |who: BodyId| held.iter().find(|t| t.who == who).expect("held");
        assert_eq!(
            held.iter().map(|t| t.who).collect::<Vec<_>>(),
            [right, liar]
        );
        assert_eq!((of(right).trust, of(liar).trust), (33, -50));
        assert_eq!((of(liar).right, of(liar).wrong), (0, 200));
        assert!(of(right).credit > of(right).stranger);
        assert!(
            of(liar).credit < of(liar).stranger,
            "found false: below a stranger"
        );
        assert_eq!(
            of(right).credit,
            mind.call_credit(&rules, (7, me, right), 3),
            "read as a call reads it"
        );
    }

    #[test]
    fn following_a_caller_well_never_lowers_trust_in_him() {
        // Man 21 (733, journée 24): his followers kept their homes; each
        // kept trial is a day lived on his word, found as told. Read above
        // a stranger, and forgetting him never raises him.
        let rules = rules();
        let (me, man) = (BodyId(1), BodyId(21));
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.will = 20;
        mind.learn_of(&rules, man, (true, 100), 23);
        let stranger = crate::memory::credit(7, (me, 20), (man, 0), 23, 23);
        let followed = mind.call_credit(&rules, (7, me, man), 23);
        assert!(followed > stranger, "{followed} against {stranger}");
        let faded = 23 + 40;
        assert!(
            mind.call_credit(&rules, (7, me, man), faded)
                <= crate::memory::credit(7, (me, 20), (man, 33), faded, faded),
            "forgetting him never raises him"
        );
    }
}
