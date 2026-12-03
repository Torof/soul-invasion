//! The dependence count (the children's lot, decided by the project lead
//! on 3 December 2026; the study `etude-enfants-2026-12-03.md`, § 4).
//!
//! The real process: a child is fed by others long after it is weaned
//! (Kaplan et al. 2000), by its mother and by others (Hrdy 2009;
//! Crittenden and Marlowe 2008), and it seeks the nearness of whoever
//! cares for it (Bowlby 1969; Ainsworth 1978); what ties it fades as it
//! feeds itself. Nothing here reads an age: each body keeps, for the few
//! others that gave it most these last journées,
//!
//! - the **kilojoules** each gave it: at the breast while it was carried
//!   (the carrier's milk, a day's need a journée carried), or eaten from a
//!   reserve, shared among those who laid food there lately by what each
//!   laid (the reserve is a ledger of heaps, D58: who laid a bite is not
//!   kept, so each layer's share of the camp's recent laying stands for
//!   it, a simplification named);
//! - the **journées** it was carried by each;
//! - the **nights** it lay nearest each (`dependence.near_tiles`);
//!
//! and what it fed itself (what it ate that it gathered, carried or not
//! from a reserve). Each body also keeps whom it gave most to (the
//! parent's side). Every count fades by a `dependence.days`-th each nightfall: a
//! mean over some `dependence.days` journées.
//!
//! **Its person** is, of those who fed or carried it, the one that gave
//! most (the days of need it gave, the journées it carried), the nights
//! deciding between equals. **The strength of
//! the tie** is the share of what it ate that others gave it: whole for a
//! nursed infant, falling as it feeds itself. Measured only in this first
//! step (PR 1 of 3): nothing decides by it yet.

use crate::BodyId;
use crate::content::Dependence as Rules;

/// One who fed, carried or lay near a body lately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Giver {
    /// Who.
    pub who: BodyId,
    /// The kilojoules it gave, faded.
    pub fed_kj: u64,
    /// The journées it carried the body, in thousandths, faded.
    pub carried_milli: u64,
    /// The nights the body lay nearest it, in thousandths, faded.
    pub nights_milli: u64,
}

impl Giver {
    fn of(who: BodyId) -> Self {
        Self {
            who,
            fed_kj: 0,
            carried_milli: 0,
            nights_milli: 0,
        }
    }

    /// How much it weighs, in thousandths of a journée: the days of need
    /// it gave (`need_kj` a day), the journées it carried, the nights.
    #[must_use]
    pub fn weight(&self, need_kj: u64) -> u64 {
        self.fed_kj * 1000 / need_kj.max(1) + self.carried_milli + self.nights_milli
    }
}

/// A body's dependence count, both ways.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Count {
    /// Those who fed, carried or lay near it lately, the most weighed
    /// first (by fed kilojoules when adding; read with [`Count::person`]).
    pub by: Vec<Giver>,
    /// What it fed itself, in kilojoules, faded.
    pub own_kj: u64,
    /// What it ate from a reserve where nobody laid lately (older heaps),
    /// in kilojoules, faded: given, by nobody it can name (D68, step 2).
    pub hearth_kj: u64,
    /// Whom it gave food to, with the kilojoules, faded, the most first.
    pub gave: Vec<(BodyId, u64)>,
}

/// One more count for `who` in `list`, keeping at most `people`: the
/// least weighed goes (the newcomer too, if it weighs least).
fn add(
    list: &mut Vec<Giver>,
    rules: &Rules,
    need_kj: u64,
    who: BodyId,
    change: impl FnOnce(&mut Giver),
) {
    let i = list.iter().position(|t| t.who == who).unwrap_or_else(|| {
        list.push(Giver::of(who));
        list.len() - 1
    });
    change(&mut list[i]);
    list.sort_by(|a, b| {
        b.weight(need_kj)
            .cmp(&a.weight(need_kj))
            .then(a.who.cmp(&b.who))
    });
    list.truncate(rules.people as usize);
}

impl Count {
    /// `who` gave it `kj` (a body's day of need `need_kj`).
    pub fn fed_by(&mut self, rules: &Rules, need_kj: u64, who: BodyId, kj: u64) {
        add(&mut self.by, rules, need_kj, who, |t| t.fed_kj += kj);
    }

    /// It was carried by `who` a journée: carried, and nursed its day's
    /// need (`need_kj`).
    pub fn carried_by(&mut self, rules: &Rules, need_kj: u64, who: BodyId) {
        add(&mut self.by, rules, need_kj, who, |t| {
            t.carried_milli += 1000;
            t.fed_kj += need_kj;
        });
    }

    /// It lay nearest `who` a night.
    pub fn night_near(&mut self, rules: &Rules, need_kj: u64, who: BodyId) {
        add(&mut self.by, rules, need_kj, who, |t| {
            t.nights_milli += 1000;
        });
    }

    /// It fed itself `kj`.
    pub fn fed_self(&mut self, kj: u64) {
        self.own_kj += kj;
    }

    /// It ate `kj` from a reserve where nobody laid lately.
    pub fn fed_by_hearth(&mut self, kj: u64) {
        self.hearth_kj += kj;
    }

    /// It gave `kj` to `whom`.
    pub fn gave_to(&mut self, rules: &Rules, whom: BodyId, kj: u64) {
        match self.gave.iter_mut().find(|(w, _)| *w == whom) {
            Some(g) => g.1 += kj,
            None => self.gave.push((whom, kj)),
        }
        self.gave.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        self.gave.truncate(rules.people as usize);
    }

    /// The nightfall's fading: each count loses a `days`-th; what fades
    /// to nothing goes.
    pub fn fade(&mut self, rules: &Rules) {
        let days = u64::from(rules.days.max(1));
        let keep = |v: u64| v - v.div_ceil(days);
        for t in &mut self.by {
            t.fed_kj = keep(t.fed_kj);
            t.carried_milli = keep(t.carried_milli);
            t.nights_milli = keep(t.nights_milli);
        }
        self.by
            .retain(|t| t.fed_kj + t.carried_milli + t.nights_milli > 0);
        self.own_kj = keep(self.own_kj);
        self.hearth_kj = keep(self.hearth_kj);
        for g in &mut self.gave {
            g.1 = keep(g.1);
        }
        self.gave.retain(|g| g.1 > 0);
    }

    /// Its person: of those who fed or carried it, the one that gave most
    /// (the days of need it gave, the journées it carried), the nights it
    /// lay near it deciding between equals; none when nobody fed it (D68,
    /// step 2: the first build weighed a night as a day of need, and a
    /// sibling lying nearest every night was the person of a child of
    /// five its mother and the hearth fed; who cares for a child is who
    /// feeds it, Hrdy 2009).
    #[must_use]
    pub fn person(&self, need_kj: u64) -> Option<BodyId> {
        let care = |t: &Giver| t.fed_kj * 1000 / need_kj.max(1) + t.carried_milli;
        self.by
            .iter()
            .filter(|t| care(t) > 0)
            .max_by(|a, b| {
                care(a)
                    .cmp(&care(b))
                    .then(a.nights_milli.cmp(&b.nights_milli))
                    .then(b.who.cmp(&a.who))
            })
            .map(|t| t.who)
    }

    /// The strength of its tie, in thousandths: the share of what it ate
    /// that others gave it. 0 when it ate nothing counted.
    #[must_use]
    pub fn strength_permille(&self) -> u64 {
        let given: u64 = self.by.iter().map(|t| t.fed_kj).sum::<u64>() + self.hearth_kj;
        let all = given + self.own_kj;
        (given * 1000).checked_div(all).unwrap_or(0)
    }

    /// What `who` gave it a journée lately, in thousandths of its day of
    /// need (`need_kj`): its count over the `days` it looks back on.
    #[must_use]
    pub fn gift_permille(&self, rules: &Rules, need_kj: u64, who: BodyId) -> u64 {
        self.by.iter().find(|t| t.who == who).map_or(0, |t| {
            t.fed_kj * 1000 / (need_kj.max(1) * u64::from(rules.days.max(1)))
        })
    }

    /// Whom it keeps to (D68, step 2): its person, when the share of what
    /// it ate that others gave it, raised by its alarm (`alarm` in
    /// thousandths of a full gauge, times `alarm_percent`), reaches
    /// `keeps_to_permille`.
    #[must_use]
    pub fn keeps_to(&self, rules: &Rules, need_kj: u64, alarm: u64) -> Option<BodyId> {
        if rules.keeps_to_permille == 0 {
            return None;
        }
        let raised = self.strength_permille()
            * (100_000 + u64::from(rules.alarm_percent) * alarm.min(1000))
            / 100_000;
        if raised < u64::from(rules.keeps_to_permille) {
            return None;
        }
        self.person(need_kj)
    }

    /// What it gave `whom` lately, in kilojoules.
    #[must_use]
    pub fn given_to(&self, whom: BodyId) -> u64 {
        self.gave
            .iter()
            .find(|(w, _)| *w == whom)
            .map_or(0, |g| g.1)
    }
}

/// What each laid lately at one reserve, in kilojoules, faded alike: the
/// shares a meal eaten there is counted to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Laid {
    by: Vec<(BodyId, u64)>,
}

impl Laid {
    /// `who` laid `kj` there.
    pub fn laid(&mut self, who: BodyId, kj: u64) {
        if let Some(l) = self.by.iter_mut().find(|(w, _)| *w == who) {
            l.1 += kj;
        } else {
            self.by.push((who, kj));
            self.by.sort_unstable();
        }
    }

    /// A meal of `kj` eaten there, shared among the layers by what each
    /// laid: (who, kilojoules), the rest of the division to the first.
    #[must_use]
    pub fn shares(&self, kj: u64) -> Vec<(BodyId, u64)> {
        let all: u64 = self.by.iter().map(|l| l.1).sum();
        if all == 0 {
            return Vec::new();
        }
        let mut shares: Vec<(BodyId, u64)> =
            self.by.iter().map(|&(w, l)| (w, kj * l / all)).collect();
        let rest = kj - shares.iter().map(|s| s.1).sum::<u64>();
        if let Some(first) = shares.first_mut() {
            first.1 += rest;
        }
        shares.retain(|s| s.1 > 0);
        shares
    }

    /// The nightfall's fading; whether anything is left.
    pub fn fade(&mut self, rules: &Rules) -> bool {
        let days = u64::from(rules.days.max(1));
        for l in &mut self.by {
            l.1 -= l.1.div_ceil(days);
        }
        self.by.retain(|l| l.1 > 0);
        !self.by.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            days: 8,
            near_tiles: 2,
            people: 3,
            ..Rules::default()
        }
    }

    #[test]
    fn the_person_is_who_gave_most_and_the_tie_falls_as_it_feeds_itself() {
        let r = rules();
        let (mum, gran) = (BodyId(1), BodyId(2));
        let mut t = Count::default();
        t.fed_by(&r, 4000, mum, 3000);
        t.fed_by(&r, 4000, gran, 1000);
        t.night_near(&r, 4000, mum);
        assert_eq!(t.person(4000), Some(mum));
        assert_eq!(t.strength_permille(), 1000);
        t.fed_self(4000);
        assert_eq!(t.strength_permille(), 500);
        // The grandmother feeds it now, for days: she becomes its person.
        for _ in 0..12 {
            t.fade(&r);
            t.fed_by(&r, 4000, gran, 3000);
            t.night_near(&r, 4000, gran);
        }
        assert_eq!(t.person(4000), Some(gran));
        // A sibling lying nearest every night feeds it nothing: not its
        // person.
        for _ in 0..8 {
            t.night_near(&r, 4000, BodyId(9));
        }
        assert_eq!(t.person(4000), Some(gran));
        assert_eq!(Count::default().person(4000), None);
    }

    #[test]
    fn counts_fade_by_an_eighth_and_go() {
        let r = rules();
        let mut t = Count::default();
        t.fed_by(&r, 4000, BodyId(1), 800);
        t.gave_to(&r, BodyId(5), 80);
        t.fade(&r);
        assert_eq!(t.by[0].fed_kj, 700);
        assert_eq!(t.given_to(BodyId(5)), 70);
        for _ in 0..100 {
            t.fade(&r);
        }
        assert!(t.by.is_empty() && t.gave.is_empty());
    }

    #[test]
    fn a_carried_infant_is_nursed_by_its_carrier() {
        let r = rules();
        let mut t = Count::default();
        t.carried_by(&r, 1200, BodyId(7));
        assert_eq!(t.by[0].fed_kj, 1200);
        assert_eq!(t.by[0].carried_milli, 1000);
        assert_eq!(t.strength_permille(), 1000);
    }

    #[test]
    fn at_most_so_many_others_the_least_goes() {
        let r = rules();
        let mut t = Count::default();
        for (who, kj) in [(1, 400), (2, 300), (3, 200), (4, 100)] {
            t.fed_by(&r, 1000, BodyId(who), kj);
        }
        let kept: Vec<u32> = t.by.iter().map(|x| x.who.0).collect();
        assert_eq!(kept, vec![1, 2, 3]);
    }

    #[test]
    fn a_meal_at_a_reserve_is_shared_by_what_each_laid() {
        let r = rules();
        let mut laid = Laid::default();
        laid.laid(BodyId(2), 300);
        laid.laid(BodyId(1), 100);
        assert_eq!(laid.shares(100), vec![(BodyId(1), 25), (BodyId(2), 75)]);
        assert!(laid.fade(&r));
    }
}
