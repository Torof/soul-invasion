//! The circle of one's own (lot D2 of the moves, law 4, 11 December 2026;
//! the project lead, 8 December: « je suis d'accord avec toutes tes
//! suggestions… beaucoup plus réaliste »; the synthesis
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/synthese-demenagements-2026-12-08.md`
//! § 6, the design `3-une-conception-legere.md` § 2, law 4, and its two
//! audits).
//!
//! Each mind keeps the people it lived with the most lately: the nights
//! lying near (`moving.circle_near_tiles`), the walks of a group of the
//! day (D56), the fire shared, each its points (`moving.circle_*_points`),
//! faded each dawn (`moving.circle_keep_permille`, about half in a
//! season). It is a **limit of memory, weighted**, never a cut (audit A):
//! `moving.circle_size` count, the heaviest; twice as many are kept, so a
//! newcomer's count can grow past the weakest. **Kin never fade** (its
//! spouse, parents, children, brothers and sisters: one forgets a
//! campmate, not a sister; audit A), nor leave the memory.
//!
//! In a move's weighing it feels **the share of its own** that goes, not
//! their number (Asch; the quorums of social animals): each counted by its
//! count up to a season of fires shared (one of its own is one of its own;
//! the closest weigh more by the family's ties, #536), where it would live, going or staying, or where it was last
//! seen to live, near a place less and less with the distance at the
//! mind's own reach ([`super::place::falls`]). Nobody is read in another's
//! mind: the hands raised at the fire, the fires sat at, the homes said.

use super::place::falls;
use super::{Brains, Mind, far};
use crate::content::Content;
use crate::{BodyId, Pos};

/// One of its own (lot D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Close {
    /// Who.
    pub(super) who: BodyId,
    /// The life shared lately, in points, faded each dawn (kin unfaded).
    pub(super) weight: u32,
    /// Kin: its spouse, a parent, a child, a brother or a sister.
    pub(super) kin: bool,
    /// Where it lives, as the mind last knew: the fire they sat at, or
    /// the place it said at a fire it goes to live at.
    pub(super) at: Pos,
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
}

impl Mind {
    /// The dawn of its circle (lot D2): every count fades but its kin's,
    /// the life shared last night and yesterday adds (`lived`, each
    /// other once), and the memory keeps its kin and the heaviest others,
    /// twice `moving.circle_size` at most (one met on a walk only is
    /// believed to live at its `home`); `alive` says who it believes
    /// alive (N8: a death not learnt is not known).
    pub(super) fn circle_dawn(
        &mut self,
        rules: &Content,
        lived: &[Shared],
        home: Pos,
        alive: &dyn Fn(BodyId) -> bool,
    ) {
        let moving = &rules.needs.moving;
        let size = usize::try_from(moving.circle_size).unwrap_or(usize::MAX);
        if size == 0 {
            self.own.clear();
            return;
        }
        let keep = u64::from(moving.circle_keep_permille.min(1000));
        self.own.retain(|c| alive(c.who));
        for c in &mut self.own {
            if !c.kin {
                c.weight = u32::try_from(u64::from(c.weight) * keep / 1000).unwrap_or(u32::MAX);
            }
        }
        for s in lived {
            match self.own.iter_mut().find(|c| c.who == s.who) {
                Some(c) => {
                    c.weight = c.weight.saturating_add(s.points);
                    if let Some(at) = s.at {
                        c.at = at;
                    }
                    c.kin |= s.kin;
                }
                None => self.own.push(Close {
                    who: s.who,
                    weight: s.points,
                    kin: s.kin,
                    // Met on a walk only: it lives where the mind does,
                    // as far as it knows.
                    at: s.at.unwrap_or(home),
                }),
            }
        }
        self.own.retain(|c| c.kin || c.weight > 0);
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

    /// The members of its circle that count: all its kin and the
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

    /// One of its own said at a fire it goes to live at `to` (lot D2):
    /// the mind knows it lives there now.
    pub(super) fn own_lives_at(&mut self, who: BodyId, to: Pos) {
        if let Some(c) = self.own.iter_mut().find(|c| c.who == who) {
            c.at = to;
        }
    }
}

/// One of a mind's own as read for the measures: who, the count of the
/// life shared, kin.
pub type OwnHeld = (BodyId, u32, bool);

/// Each mind with its own as read for the measures.
pub type CirclesHeld = Vec<(BodyId, Vec<OwnHeld>)>;

impl Brains {
    /// Each mind's own as it keeps them, kin first then the heaviest:
    /// who, the count of the life shared, kin (lot 0 of the groups held
    /// in minds, 12 December 2026). A reading for the vivarium's
    /// measures, never the source of a decision.
    #[must_use]
    pub fn circles_held(&self) -> CirclesHeld {
        self.minds
            .iter()
            .map(|(&id, mind)| {
                let own = mind.own.iter().map(|c| (c.who, c.weight, c.kin)).collect();
                (id, own)
            })
            .collect()
    }
}

/// What makes one of its own whole in a share: the count of a season of
/// fires shared (`circle_fire_points` a dawn, kept `circle_keep_permille`):
/// one of its own is one of its own; who lies with it closest and whom it
/// raises weigh more by the ties of the family and of attachment (#536,
/// D69), not twice. The memory still ranks by the whole count.
pub(super) fn whole(rules: &Content) -> u64 {
    let m = &rules.needs.moving;
    let fade = 1000 - u64::from(m.circle_keep_permille.min(999));
    (u64::from(m.circle_fire_points.max(1)) * 1000 / fade).max(1)
}

/// The share of its own near `here` and near `there`, in per mille of its
/// circle, each where `at` says it lives (lot D2): each counted by its
/// count up to [`whole`], near a place by [`falls`] at the mind's `reach`;
/// `None`, with it in both worlds (lot 1 of the moves: one who comes if
/// it comes, or keeps to it), near both. (0, 0) for an empty circle.
pub(super) fn shares<'a>(
    rules: &Content,
    circle: impl Iterator<Item = &'a Close>,
    at: &dyn Fn(&Close) -> Option<Pos>,
    (here, there): (Pos, Pos),
    reach: u64,
) -> (i64, i64) {
    let full = whole(rules);
    let (mut all, mut at_home, mut at_place) = (0u64, 0u64, 0u64);
    for c in circle {
        let w = u64::from(c.weight).min(full);
        if w == 0 {
            continue;
        }
        all += w;
        let Some(p) = at(c) else {
            at_home += w * 1000;
            at_place += w * 1000;
            continue;
        };
        let d = |q: Pos| u64::try_from(far(p, q).isqrt()).unwrap_or(u64::MAX);
        at_home += w * falls(d(here), reach);
        at_place += w * falls(d(there), reach);
    }
    if all == 0 {
        return (0, 0);
    }
    let share = |n: u64| i64::try_from(n / all).unwrap_or(i64::MAX);
    (share(at_home), share(at_place))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32) -> Pos {
        Pos::new(x, 0)
    }

    #[test]
    fn the_share_of_ones_own_is_by_weight_and_falls_with_the_distance() {
        let c = |who: u32, weight: u32, x: i32| Close {
            who: BodyId(who),
            weight,
            kin: false,
            at: at(x),
        };
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        // A season of fires shared makes one whole (23 at the
        // placeholders): a heavier one counts no more, a lighter less.
        let circle = [
            c(1, 900, 0),
            c(2, 23, 0),
            c(3, 23, 0),
            c(4, 23, 1000),
            c(5, 0, 1000),
        ];
        let (here, there) = shares(
            &rules,
            circle.iter(),
            &|c| Some(c.at),
            (at(0), at(1000)),
            100,
        );
        assert_eq!((here, there), (750, 250));
        // At a reach from where they live, a place keeps 368 of them.
        let (_, near) = shares(
            &rules,
            circle[..1].iter(),
            &|c| Some(c.at),
            (at(0), at(100)),
            100,
        );
        assert!((360..=375).contains(&near), "{near}");
        assert_eq!(
            shares(&rules, [].iter(), &|c| Some(c.at), (at(0), at(1)), 100),
            (0, 0)
        );
    }
}
