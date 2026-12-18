//! Trust, lot 0: what each mind holds of the others, read as its
//! decisions read it today (9 December 2026; the study
//! `lot-5/confiance`, the project lead: « c'est un oui pour tout »). A
//! measure, read by no rule: a function of the minds as they are, which
//! changes no mind, no memo and no draw. Since lot 3a (20 December 2026)
//! what each holds is its trust book (`brain::book`); since lot 3b its
//! credits are the word's law ([`crate::memory::credit`]).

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
    /// Its credit in `who`'s word today, 1 to 100: the word's law
    /// (`Mind::credit`, lot 3b), every tale and call read so.
    pub credit: u8,
    /// Whether it pays the thought of checking `who` (lot 3b): if not,
    /// its credit is the kit's for anyone.
    pub checked: bool,
    /// A stranger's credit (the kit's, `trust.stranger_percent`).
    pub stranger: u8,
    /// What it lived of `who`'s word, faded to today, in hundredths of a
    /// unit: found as told.
    pub right: u32,
    /// The same, found false.
    pub wrong: u32,
}

impl Mind {
    /// Everyone it holds something of today ([`Trusted`]), by id.
    fn trusted(&self, rules: &Content, id: BodyId, today: u32) -> Vec<Trusted> {
        self.book
            .whom()
            .into_iter()
            .filter(|&who| who != id)
            .map(|who| {
                let (right, wrong) = self.book.evidence(&rules.needs.trust, who, today);
                let (credit, checked) = self.credit_checked(rules, (id, who), today);
                Trusted {
                    who,
                    trust: self.trust(rules, who, today),
                    credit,
                    checked,
                    stranger: u8::try_from(rules.needs.trust.stranger_percent.min(100))
                        .unwrap_or(100),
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
            .map(|(&id, mind)| (id, mind.trusted(rules, id, today)))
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
        assert!(mind.trusted(&rules, me, 3).is_empty(), "nobody held");
        mind.learn_of(&rules, right, (true, 100), 3);
        mind.learn_of(&rules, liar, (false, 100), 3);
        let held = mind.trusted(&rules, me, 3);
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
            mind.credit(&rules, (me, right), 3),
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
        let stranger = mind.credit(&rules, (me, BodyId(5)), 23);
        let followed = mind.credit(&rules, (me, man), 23);
        assert!(followed > stranger, "{followed} against {stranger}");
        let faded = 23 + 40;
        assert!(
            (stranger..=followed).contains(&mind.credit(&rules, (me, man), faded)),
            "forgetting him never raises him, nor drops him below a stranger"
        );
    }
}
