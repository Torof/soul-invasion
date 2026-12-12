//! The notebook of one's own (the groups held in minds, lot 1, 12 December
//! 2026; the projection audit
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/audit-projection/audit-2026-12-12.md`
//! § 1 to 3, the project lead: « je suis d'accord avec absolument tout »;
//! before, lot D2's circle of one's own, 11 December 2026).
//!
//! Each mind keeps **one weight per person** it knows well, learnt from
//! the life shared: the nights lying near (`moving.circle_near_tiles`),
//! the walks of a group of the day (D56), the fire shared, each its points
//! (`moving.circle_*_points`, each point an hour shared), faded only on a
//! dawn apart (`moving.circle_keep_permille`, about half in a season
//! apart). It is a **limit of memory, weighted**, never a cut:
//! `moving.circle_size` count, the heaviest; twice as many are kept, so a
//! newcomer's count can grow past the weakest. **Kin never fade** (Roberts
//! and Dunbar 2011: closeness to kin holds without contact, to friends it
//! decays), nor leave the memory; but kin are not whole at once: a sister
//! weighs what was lived with her. Who is kin is **known by what was
//! lived** ([`Kinship`], D6 amended 12 December 2026): its own marriage, a
//! birth or a newborn in its mother's arms seen, a pregnancy of its spouse
//! seen, or being told at the evening talk; never read in the world. The
//! weight may go negative; nothing makes it so yet (anger, disputes,
//! later).
//!
//! What a person weighs a journée ([`Mind::tie_of`]): the learnt tie,
//! growing with the hours shared ever more slowly and **with no ceiling**
//! (the whisper audit's decision 1, 12 December 2026, the project lead:
//! « pas juste modifier les choses pour avoir le comportement qu'on
//! veut »): `moving.tie_permille` a layer of closeness, a layer each time
//! the hours shared double past `moving.friend_points` (Hall 2019: about
//! 50 hours make a casual friend, 90 a friend, 200 a close one). A spouse
//! slept beside for years outweighs a season's campmate because of the
//! nights, not of a number. With it, the innate care for a child of its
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
    /// The day it was born, as seen.
    pub(super) born: i64,
}

/// How one is kin to a mind, as it learnt it (D6, amended 12 December
/// 2026): by what it lived or was told, never by the world's register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kinship {
    /// Its spouse: its own wedding, lived.
    Spouse,
    /// One of its parents: born of her, or told by the parent.
    Parent,
    /// A child of its own: borne, seen newborn in its mother's arms when
    /// it saw her with child as its spouse, or told.
    Child,
    /// A brother or a sister: seen newborn in its own parent's arms, or
    /// told by that parent.
    Sibling,
    /// A child of its child: told by its child. Not of the notebook's kin
    /// (its spouse, parents, children, brothers and sisters).
    Grandchild,
}

impl Mind {
    /// The dawn of its notebook: the life shared last night and yesterday
    /// adds (`lived`, each other once); every count of one it lived
    /// nothing with fades, but its kin's (decision 1 of the whisper audit,
    /// 12 December 2026: a tie fades apart only, so a life shared grows
    /// with no ceiling); the memory keeps its kin and the heaviest others,
    /// twice `moving.circle_size` at most; `alive` says who it believes
    /// alive (N8: a death not learnt is not known).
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
            if !c.kin && !lived.iter().any(|s| s.who == c.who) {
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
                }
                None => self.own.push(Close {
                    who: s.who,
                    weight: points(s.points),
                    kin: self
                        .known_kin
                        .iter()
                        .any(|k| k.0 == s.who && k.1 != Kinship::Grandchild),
                    child: self
                        .known_kin
                        .iter()
                        .any(|k| k.0 == s.who && k.1 == Kinship::Child),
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

    /// What one dawn showed it of its kin (D6, amended 12 December 2026:
    /// known by what was lived, never read in the world): its spouse, its
    /// own wedding lived (`spouse`); a pregnancy of its spouse seen as she
    /// lay near it or sat at its talk (her belly, a simplification named),
    /// the child to come its own; a newborn it lay near in the arms of one
    /// it knows its parent, a brother or a sister; in the arms of the wife
    /// it saw with child, its own child, and the expecting forgotten.
    pub(super) fn note_kin(&mut self, world: &World, spouse: Option<BodyId>, lived: &[Shared]) {
        if let Some(s) = spouse {
            self.learn_kin(s, Kinship::Spouse, world.body(s).map_or(0, Body::born_day));
        }
        for s in lived {
            let Some(other) = world.body(s.who) else {
                continue;
            };
            if spouse == Some(s.who)
                && let Some(p) = other.pregnant()
                && !self.expecting.iter().any(|e| e.0 == s.who)
            {
                self.expecting.push((s.who, p.since_day));
            }
            // A newborn seen in the arms of who carries it.
            let Some(carrier) = other.carried_by() else {
                continue;
            };
            let born = other.born_day();
            if self.knows_kin(carrier, Kinship::Parent) {
                self.learn_kin(s.who, Kinship::Sibling, born);
            }
            if let Some(at) = self
                .expecting
                .iter()
                .position(|&(m, since)| m == carrier && born >= since)
            {
                self.expecting.remove(at);
                self.learn_kin(s.who, Kinship::Child, born);
            }
        }
    }

    /// Whether it knows `who` as its `kinship`.
    pub(super) fn knows_kin(&self, who: BodyId, kinship: Kinship) -> bool {
        self.known_kin.contains(&(who, kinship))
    }

    /// It learns `who`, born on `born`, is its `kinship` (D6): known from
    /// now on, in its notebook as kin (never faded nor forgotten), with
    /// what they lived, nothing more.
    pub(super) fn learn_kin(&mut self, who: BodyId, kinship: Kinship, born: i64) {
        if self.known_kin.iter().any(|k| k.0 == who) {
            return;
        }
        self.known_kin.push((who, kinship));
        if kinship == Kinship::Grandchild {
            return;
        }
        let child = kinship == Kinship::Child;
        match self.own.iter_mut().find(|c| c.who == who) {
            Some(c) => (c.kin, c.child) = (true, child),
            None => self.own.push(Close {
                who,
                weight: 0,
                kin: true,
                child,
                born,
                at: None,
            }),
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
    /// of need: `moving.tie_permille` a layer of closeness, the layers
    /// the base-2 log of one plus its hours shared over
    /// `moving.friend_points` (Hall 2019), with no ceiling; kin as any
    /// other (decision 1 of the whisper audit, 12 December 2026: a sister
    /// weighs what was lived with her). Negative, the same pushing away.
    pub(super) fn learnt(rules: &Content, c: &Close) -> i64 {
        let m = &rules.needs.moving;
        let first = u64::from(m.friend_points.max(1));
        let hours = u64::from(c.weight.unsigned_abs());
        let layers = log2_milli(first + hours, first);
        let tie = i64::from(m.tie_permille) * layers / 1000;
        if c.weight < 0 { -tie } else { tie }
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

/// The base-2 log of `num / den` in thousandths, `num` at least `den`
/// (else 0): integer arithmetic, the same on every machine.
pub(super) fn log2_milli(num: u64, den: u64) -> i64 {
    if num <= den || den == 0 {
        return 0;
    }
    let one: u128 = 1 << 32;
    let mut y: u128 = (u128::from(num) << 32) / u128::from(den);
    // The whole part: how many halvings bring it under two.
    let mut whole = 0_i64;
    while y >= 2 * one {
        y >>= 1;
        whole += 1;
    }
    // The fraction, bit by bit: squaring doubles the log.
    let mut frac = 0_i64;
    for bit in (0..12).rev() {
        y = (y * y) >> 32;
        if y >= 2 * one {
            y >>= 1;
            frac |= 1 << bit;
        }
    }
    whole * 1000 + frac * 1000 / 4096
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
    fn a_tie_grows_ever_more_slowly_with_no_season_ceiling_and_kin_weigh_what_was_lived() {
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        let tie = i64::from(rules.needs.moving.tie_permille);
        let first = i32::try_from(rules.needs.moving.friend_points).unwrap();
        // Hall 2019: the hours of a casual friend make one layer; each
        // layer more takes twice the hours.
        assert_eq!(Mind::learnt(&rules, &close(1, first, false)), tie);
        assert_eq!(Mind::learnt(&rules, &close(1, first * 3, false)), tie * 2);
        assert_eq!(Mind::learnt(&rules, &close(1, first * 7, false)), tie * 3);
        // No ceiling: a season of nights near (16 × 10 hours) is passed
        // by a cycle's (64 × 10), and that by eight cycles'.
        let season = Mind::learnt(&rules, &close(1, 160, false));
        let cycle = Mind::learnt(&rules, &close(1, 640, false));
        let years = Mind::learnt(&rules, &close(1, 5120, false));
        assert!(season < cycle && cycle < years, "{season} {cycle} {years}");
        // Ever more slowly: the eighth cycle adds less than the first.
        assert!(years - Mind::learnt(&rules, &close(1, 4480, false)) < cycle - season);
        // A sister barely lived with weighs barely: kin is not whole at once.
        assert_eq!(Mind::learnt(&rules, &close(2, 0, true)), 0);
        assert!(Mind::learnt(&rules, &close(2, 10, true)) < tie / 2);
        // Negative, a tie pushes away: nothing makes it so yet.
        assert_eq!(Mind::learnt(&rules, &close(3, -first, false)), -tie);
    }

    #[test]
    fn the_log_is_exact_enough() {
        assert_eq!(log2_milli(1, 1), 0);
        assert_eq!(log2_milli(2, 1), 1000);
        assert_eq!(log2_milli(8, 1), 3000);
        assert!((log2_milli(3, 1) - 1585).abs() <= 1);
        assert!((log2_milli(100, 50) - 1000).abs() <= 1);
    }

    #[test]
    fn kin_are_known_by_what_was_lived_never_read_in_the_world() {
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.learn_kin(BodyId(4), Kinship::Parent, 0);
        assert!(mind.knows_kin(BodyId(4), Kinship::Parent));
        let c = mind.close(BodyId(4)).copied().unwrap();
        assert!(c.kin && !c.child && c.weight == 0);
        // Learnt once: told again, nothing changes.
        mind.learn_kin(BodyId(4), Kinship::Sibling, 0);
        assert!(!mind.knows_kin(BodyId(4), Kinship::Sibling));
        // A kin it lived nothing with stays in its memory, unfaded.
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        mind.circle_dawn(&rules, &[], &|_| true);
        assert!(mind.close(BodyId(4)).is_some());
    }
}
