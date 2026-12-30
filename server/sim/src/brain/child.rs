//! What a head holds of a child to come (D49, amended 29 December 2026,
//! the appreciation's lot 8, its first half; the project lead, 22
//! December 2026: « à chaque fois qu'il y a une déception, l'espoir
//! baisse… un succès le fait monter »).
//!
//! Two counted beliefs, in the form of every counted belief of the brain
//! ([`Known`]: a value, its occasions, their wear, the fresh swing), and
//! nothing read from the world's law:
//!
//! - **How long a child takes to come** ([`Lore::takes`], thousandths of
//!   a journée). Lived by the mother alone: from the dawn her body told
//!   her a child had begun to the birth (**simplified, said**: her body
//!   tells her at the first dawn; a missed bleeding is four weeks of
//!   forty, 0.6 journée of a pregnancy of six). The count-back of a man
//!   at a birth seen ([`super::Mind::note_kin`]) reads the length his own
//!   head holds; one who holds none counts nothing back.
//! - **What an act between a man and a woman is expected to give**
//!   ([`Lore::gives`], the chance of a child, per mille): a success when
//!   a child came of it (her body told her; he counted back and holds
//!   the child his), a disappointment when an act is held no more and no
//!   child came of it. One who holds no such belief does not believe a
//!   child to come his. **Not counted, said**: « never without »; an act
//!   between two of one sex is not this act and counts nothing. Its
//!   value is read by no choice yet.
//!
//! **Told at the fire** ([`Brains::child_told`]), as the beliefs of the
//! body are ([`Brains::soi_told`]): what a head lived since its last fire,
//! taken by each who hears it at the share it gives the voice; a listener
//! who held nothing holds it from then. **The start kit**
//! ([`Brains::founders_lore`]): a founder mother lived one length a child
//! the world's past gave her; every founder holds both as its people's
//! word. Nothing is stored, as no mind is.
//!
//! **Why not the causes' count** (D66, the plan's wording): its occasions
//! belong to a problem whose window is the content's; a difference of a
//! few per cent is under what its cells can ever show; and a count is
//! heard only by one who already keeps the deed.

use super::soi::{At, Known};
use super::{Brains, season_days, today_u32};
use crate::content::Content;
use crate::{Body, BodyId, World};

/// A whole occasion, in thousandths.
const ONE: u64 = 1000;

/// What a head holds of a child to come.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Lore {
    /// How long a child takes to come, thousandths of a journée.
    takes: Known,
    /// The chance an act between a man and a woman gives a child, per
    /// mille.
    gives: Known,
    /// The journée her body told her a child had begun, while it has
    /// not come.
    with_child: Option<i64>,
}

/// Who a head believes the other parent of each child of its own (D49,
/// amended 30 December 2026, step 5 of the marriage label's leaving): the
/// mother's belief is the mirror of the father's. **She** holds, from the
/// dawn her body told her a child had begun, the men of the acts she
/// held in her body's window before it (`to_come`): none can tell of
/// which the child came, so she may hold several; at the birth she lived
/// they are the child's father to her. **He** holds, of a child he
/// counted his, the one he saw carrying it at his count-back. **The
/// asymmetry, said**: she knows the beginning from her body and counts
/// nothing back; he counts back at the birth by the length he holds. A
/// founder holds what the world's past gave it. The register's father is
/// read by no head.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Others {
    /// The men she believes the father of the child she bears.
    to_come: Vec<BodyId>,
    /// Each child of its own, and one it believes its other parent.
    held: Vec<(BodyId, BodyId)>,
}

impl Others {
    /// Her body told her a child had begun: the `men` of the acts she
    /// held in the window before it.
    pub(super) fn began(&mut self, men: Vec<BodyId>) {
        self.to_come = men;
    }

    /// She bore `child`: those she believed the father of the child to
    /// come are its father to her.
    pub(super) fn bore(&mut self, child: BodyId) {
        for man in self.to_come.clone() {
            self.hold(child, man);
        }
    }

    /// It holds `other` the other parent of its `child`.
    pub(super) fn hold(&mut self, child: BodyId, other: BodyId) {
        if !self.held.contains(&(child, other)) {
            self.held.push((child, other));
        }
    }

    /// Those it believes the other parent of its `child`: none, one or
    /// several.
    pub(super) fn of(&self, child: BodyId) -> impl Iterator<Item = BodyId> + '_ {
        self.held.iter().filter(move |h| h.0 == child).map(|h| h.1)
    }

    /// A dawn: what it held of those it believes dead is held no more.
    pub(super) fn forget(&mut self, alive: &dyn Fn(BodyId) -> bool) {
        self.to_come.retain(|&m| alive(m));
        self.held.retain(|&(c, o)| alive(c) && alive(o));
    }
}

impl Lore {
    /// The journées a child takes to come, as it holds it; `None` for a
    /// head that holds no length.
    pub(super) fn length(&self, at: At) -> Option<i64> {
        if self.takes.occasions(at.day) > 0 {
            Some((self.takes.read(at.milli, at.day.1) + 500) / 1000)
        } else {
            None
        }
    }

    /// Whether it holds that a child comes of an act.
    pub(super) fn holds(&self, at: At) -> bool {
        self.gives.occasions(at.day) > 0
    }

    /// The chance it holds that an act gives a child, per mille (read by
    /// no choice yet: the tests and the measures).
    #[cfg(test)]
    pub(super) fn chance(&self, at: At) -> i64 {
        self.gives.read(at.milli, at.day.1)
    }

    /// An act of its own gave a child (`gave`), or was held no more with
    /// no child come of it: one occasion.
    pub(super) fn act(&mut self, gave: bool, at: At) {
        self.gives.occasion(if gave { 1000 } else { 0 }, at);
        self.gives.lived += ONE;
    }

    /// Her body told her on the journée `since` that a child had begun:
    /// whether it is news to her.
    pub(super) fn began(&mut self, since: i64) -> bool {
        let news = self.with_child.is_none();
        if news {
            self.with_child = Some(since);
        }
        news
    }

    /// She is with child no more: the journée it had begun, if she held
    /// one.
    pub(super) fn ended(&mut self) -> Option<i64> {
        self.with_child.take()
    }

    /// She bore, on `born`, the child begun on `since`: one length lived.
    pub(super) fn bore(&mut self, since: i64, born: i64, at: At) {
        self.takes
            .occasion(born.saturating_sub(since).max(0) * 1000, at);
        self.takes.lived += ONE;
    }

    /// Its people's word (the start kit): a child takes `days` journées,
    /// an act gives one `permille` times in a thousand, each one occasion
    /// at `share` per mille of a lived one; and the `bore` lengths a
    /// mother lived herself.
    fn kit(&mut self, (days, permille): (i64, i64), share: u64, bore: u64, at: At) {
        self.takes.pool(days * 1000, share + bore * ONE, at);
        self.gives.pool(permille, share, at);
    }
}

impl Brains {
    /// The founders' kit (CLAUDE.md: memories, never rules): what the
    /// world's past before its first day left in each head, read once.
    /// The length is the one their bodies lived (the world's own, as
    /// generations lived it); the chance of an act is the content's cited
    /// figure (`life.act_gives_permille`). A founder mother lived one
    /// length a child the past gave her; every founder holds both as its
    /// people's word, by the word's law (a stranger's credit, its own
    /// reserve at its age).
    pub(super) fn founders_lore(&mut self, world: &World, rules: &Content) {
        let life = &rules.needs.life;
        if life.conceive_window_days == 0 {
            return;
        }
        let days = i64::from(life.pregnancy_quarters)
            * i64::from(world.calendar().days_per_age_year())
            / 4;
        let permille = i64::from(life.act_gives_permille);
        let at = At::of(world, rules);
        let stranger = u8::try_from(rules.needs.trust.stranger_percent.min(100)).unwrap_or(100);
        for (&id, mind) in &mut self.minds {
            let Some(body) = world.body(id) else {
                continue;
            };
            let share = u64::from(mind.word_share(rules, stranger, world.age_milli(body)));
            let bore = world
                .bodies()
                .iter()
                .filter(|b| b.mother() == Some(id))
                .count();
            let bore = u64::try_from(bore).unwrap_or(0);
            mind.child.kit((days, permille), share, bore, at);
        }
    }

    /// What each present lived of a child to come since its last fire is
    /// told at this one, the one law of telling ([`Brains::soi_told`]):
    /// each who hears the teller takes it as a weighted mean of its own
    /// and the teller's, at the share it gives the voice.
    pub(super) fn child_told(&mut self, world: &World, rules: &Content, present: &[BodyId]) {
        let day = (today_u32(world), season_days(world));
        let at = At::of(world, rules);
        let mut told: Vec<(BodyId, bool, i64, u64)> = Vec::new();
        for id in present {
            if let Some(mind) = self.minds.get_mut(id) {
                for (length, b) in [
                    (true, &mut mind.child.takes),
                    (false, &mut mind.child.gives),
                ] {
                    if b.lived > 0 {
                        told.push((*id, length, b.value, std::mem::take(&mut b.lived)));
                    }
                }
            }
        }
        for (teller, length, value, count) in told {
            for &id in present
                .iter()
                .filter(|&&p| p != teller && self.ears.hears(p, teller))
            {
                let Some(mind) = self.minds.get_mut(&id) else {
                    continue;
                };
                let age = world.body(id).map_or(0, |b| world.age_milli(b));
                let credit = mind.credit(rules, (id, teller), day.0);
                let share = u64::from(mind.word_share(rules, credit, age));
                let b = if length {
                    &mut mind.child.takes
                } else {
                    &mut mind.child.gives
                };
                b.pool(value, count * share / 1000, at);
            }
        }
    }

    /// Whether `id` holds a length a child takes to come, and that a
    /// child comes of an act (a measure: never the source of a decision).
    #[must_use]
    pub fn child_lore(&self, world: &World, rules: &Content, id: BodyId) -> (bool, bool) {
        let at = At::of(world, rules);
        self.minds.get(&id).map_or((false, false), |m| {
            (m.child.length(at).is_some(), m.child.holds(at))
        })
    }

    /// The times a man began to believe a child to come his (a measure).
    #[must_use]
    pub fn expecting_begun(&self) -> u64 {
        self.expecting_begun
    }
}

/// Whether `a` and `b` are a man and a woman.
pub(super) fn man_and_woman(a: &Body, b: &Body) -> bool {
    a.sex() != b.sex()
}
