//! The notebook of one's own (the groups held in minds, lot 1, 12 December
//! 2026; the projection audit
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/audit-projection/audit-2026-12-12.md`
//! § 1 to 3, the project lead: « je suis d'accord avec absolument tout »;
//! before, lot D2's circle of one's own, 11 December 2026).
//!
//! Each mind keeps **one weight per person** it knows well, learnt from
//! the life shared: the nights lying near (`moving.circle_near_tiles`),
//! the walks of a group of the day (D56), the fire shared, each its points
//! (`moving.circle_*_points`), faded each dawn
//! (`moving.circle_keep_permille`, about half in a season). It is a **limit
//! of memory, weighted**, never a cut: `moving.circle_size` count, the
//! heaviest; twice as many are kept, so a newcomer's count can grow past
//! the weakest. **Kin enter strong and never fade** (its spouse, parents,
//! children, brothers and sisters: one forgets a campmate, not a sister),
//! nor leave the memory. The weight may go negative; nothing makes it so
//! yet (anger, disputes, later).
//!
//! What a person weighs a journée ([`Mind::tie_of`]): the learnt tie,
//! `moving.tie_permille` at most (a season of nights lying near makes one
//! whole; kin are whole at once), with the innate care for a child of its
//! own and the innate attachment to its figure on the curve of the age
//! (D69), which stop with it. **Each person counts once**, where it will
//! live ([`super::worlds::ties`]). The groups (the couple, the household,
//! the cluster, the fire, the people) are the layers of these weights;
//! nothing here names one. Nobody is read in another's mind, nor in the
//! world: who lives where, alive or not, is what the mind saw or was told.

use super::{Brains, Mind, attachment_strength, child_care};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// One of its own, as its notebook keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Close {
    /// Who.
    pub(super) who: BodyId,
    /// The life shared lately, in points, faded each dawn (kin unfaded);
    /// may go negative.
    pub(super) weight: i32,
    /// Kin: its spouse, a parent, a child, a brother or a sister.
    pub(super) kin: bool,
    /// A child of its own (kin), cared for by the curve at its age.
    pub(super) child: bool,
    /// The day it was born, as the mind saw its age.
    pub(super) born: i64,
    /// Where it lives, as the mind last knew: where it lay near, the fire
    /// they sat at, or the place it said at a fire it goes to live at.
    /// `None`: never seen living anywhere (met on a walk only).
    pub(super) at: Option<Pos>,
}

/// What one dawn gave a mind of another: the points, where the other
/// lives as it sees it, kin or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shared {
    pub(super) who: BodyId,
    pub(super) points: u32,
    /// Where it saw it live, if it did.
    pub(super) at: Option<Pos>,
    pub(super) kin: bool,
    /// A child of its own.
    pub(super) child: bool,
    /// The day it was born, as seen.
    pub(super) born: i64,
}

impl Mind {
    /// The dawn of its notebook: every count fades but its kin's, the life
    /// shared last night and yesterday adds (`lived`, each other once),
    /// and the memory keeps its kin and the heaviest others, twice
    /// `moving.circle_size` at most; `alive` says who it believes alive
    /// (N8: a death not learnt is not known).
    pub(super) fn circle_dawn(
        &mut self,
        rules: &Content,
        lived: &[Shared],
        alive: &dyn Fn(BodyId) -> bool,
    ) {
        let moving = &rules.needs.moving;
        let size = usize::try_from(moving.circle_size).unwrap_or(usize::MAX);
        if size == 0 {
            self.own.clear();
            return;
        }
        let keep = i64::from(moving.circle_keep_permille.min(1000));
        self.own.retain(|c| alive(c.who));
        self.expecting.retain(|&(m, _)| alive(m));
        for c in &mut self.own {
            if !c.kin {
                c.weight = i32::try_from(i64::from(c.weight) * keep / 1000).unwrap_or(c.weight);
            }
        }
        let points = |p: u32| i32::try_from(p).unwrap_or(i32::MAX);
        for s in lived {
            match self.own.iter_mut().find(|c| c.who == s.who) {
                Some(c) => {
                    c.weight = c.weight.saturating_add(points(s.points));
                    if s.at.is_some() {
                        c.at = s.at;
                    }
                    c.kin |= s.kin;
                    c.child |= s.child;
                }
                None => self.own.push(Close {
                    who: s.who,
                    weight: points(s.points),
                    kin: s.kin,
                    child: s.child,
                    born: s.born,
                    at: s.at,
                }),
            }
        }
        self.own.retain(|c| c.kin || c.weight != 0);
        // Kin first, then the heaviest, the lower number at a tie.
        self.own.sort_unstable_by(|a, b| {
            b.kin
                .cmp(&a.kin)
                .then(b.weight.cmp(&a.weight))
                .then(a.who.cmp(&b.who))
        });
        let kin = self.own.iter().filter(|c| c.kin).count();
        self.own
            .truncate(kin.saturating_add(size.saturating_mul(2)));
    }

    /// The members of its notebook that count: all its kin and the
    /// `moving.circle_size` heaviest others.
    pub(super) fn circle<'a>(&'a self, rules: &Content) -> impl Iterator<Item = &'a Close> + 'a {
        let size = usize::try_from(rules.needs.moving.circle_size).unwrap_or(usize::MAX);
        let mut others = 0;
        self.own.iter().filter(move |c| {
            if c.kin {
                return true;
            }
            others += 1;
            others <= size
        })
    }

    /// A child of its own it knows is coming, from what one dawn gave
    /// it (`lived`): its mother, with child by it, lay near it or sat at
    /// its fire (the word between them, the belly later: a
    /// simplification, named); forgotten once it lived near the child
    /// born of her since.
    pub(super) fn note_expecting(&mut self, world: &World, id: BodyId, lived: &[Shared]) {
        for s in lived {
            let Some(other) = world.body(s.who) else {
                continue;
            };
            if let Some(p) = other.pregnant().filter(|p| p.father == id)
                && !self.expecting.iter().any(|e| e.0 == s.who)
            {
                self.expecting.push((s.who, p.since_day));
            }
            if s.child
                && let Some(m) = other.mother()
            {
                self.expecting
                    .retain(|&(e, since)| e != m || other.born_day() < since);
            }
        }
    }

    /// One of its own said at a fire it goes to live at `to` (lot D2):
    /// the mind knows it lives there now.
    pub(super) fn own_lives_at(&mut self, who: BodyId, to: Pos) {
        if let Some(c) = self.own.iter_mut().find(|c| c.who == who) {
            c.at = Some(to);
        }
    }

    /// The learnt tie to one of its own, a journée, in per mille of a day
    /// of need: `moving.tie_permille` times its points over a whole
    /// ([`whole`]), between minus and plus one whole; kin whole at least.
    pub(super) fn learnt(rules: &Content, c: &Close) -> i64 {
        let tie = i64::from(rules.needs.moving.tie_permille);
        let full = whole(rules);
        let learnt = tie * i64::from(c.weight).clamp(-full, full) / full;
        if c.kin { learnt.max(tie) } else { learnt }
    }

    /// What `c`, one of its own, weighs to `body` with this mind a
    /// journée, in per mille of a day of need: the learnt tie
    /// ([`Mind::learnt`]); a child of its own, its innate care by the
    /// curve at the child's age as it saw it ([`child_care`], D69); its
    /// figure, its innate attachment by the curve at its own age
    /// ([`attachment_strength`], D69). The curve stops, and the innate
    /// with it: a grown child and its parent are tied by what they live.
    pub(super) fn tie_of(&self, world: &World, rules: &Content, body: &Body, c: &Close) -> i64 {
        let mut tie = Self::learnt(rules, c);
        if c.child {
            let days = u64::try_from(world.today() - c.born).unwrap_or(0);
            let age = days * 1000 / u64::from(world.calendar().days_per_age_year().max(1));
            tie += i64::try_from(child_care(rules, self, age)).unwrap_or(i64::MAX);
        }
        if self.figure == Some(c.who) {
            tie += attachment_strength(world, rules, (body, self), false);
        }
        tie
    }

    /// One of its own by who it is, as its notebook keeps it.
    pub(super) fn close(&self, who: BodyId) -> Option<&Close> {
        self.own.iter().find(|c| c.who == who)
    }
}

/// One of a mind's own as read for the measures: who, the count of the
/// life shared, kin, and what it weighs a journée (`Mind::tie_of`).
pub type OwnHeld = (BodyId, i32, bool, i64);

/// Each mind with its own as read for the measures.
pub type CirclesHeld = Vec<(BodyId, Vec<OwnHeld>)>;

impl Brains {
    /// Each mind's own as it keeps them, kin first then the heaviest:
    /// who, the count of the life shared, kin, its weight a journée (the
    /// groups held in minds, lots 0 and 1, 12 December 2026). A reading
    /// for the vivarium's measures, never the source of a decision.
    #[must_use]
    pub fn circles_held(&self, world: &World, rules: &Content) -> CirclesHeld {
        self.minds
            .iter()
            .filter_map(|(&id, mind)| {
                let body = world.body(id)?;
                let own = mind
                    .own
                    .iter()
                    .map(|c| (c.who, c.weight, c.kin, mind.tie_of(world, rules, body, c)))
                    .collect();
                Some((id, own))
            })
            .collect()
    }
}

/// What makes a learnt tie whole, in points: a season of nights lying
/// near (`circle_near_points` a night, kept `circle_keep_permille`).
pub(super) fn whole(rules: &Content) -> i64 {
    let m = &rules.needs.moving;
    let fade = 1000 - i64::from(m.circle_keep_permille.min(999));
    (i64::from(m.circle_near_points.max(1)) * 1000 / fade).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(who: u32, weight: i32, kin: bool) -> Close {
        Close {
            who: BodyId(who),
            weight,
            kin,
            child: false,
            born: 0,
            at: None,
        }
    }

    #[test]
    fn a_learnt_tie_grows_with_the_life_shared_kin_whole_at_once_and_it_may_go_negative() {
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        let tie = i64::from(rules.needs.moving.tie_permille);
        let full = i32::try_from(whole(&rules)).unwrap();
        // A season of nights lying near makes one whole (238 points at the
        // placeholders); more counts no more, half counts half.
        assert_eq!(full, 238);
        assert_eq!(Mind::learnt(&rules, &close(1, full * 3, false)), tie);
        assert_eq!(Mind::learnt(&rules, &close(1, full / 2, false)), tie / 2);
        // A sister met yesterday is whole at once.
        assert_eq!(Mind::learnt(&rules, &close(2, 1, true)), tie);
        // Negative, a tie pushes away: nothing makes it so yet.
        assert_eq!(Mind::learnt(&rules, &close(3, -full, false)), -tie);
    }
}
