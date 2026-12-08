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
//! - the **kilojoules** each gave it **directly**: at the breast while it
//!   was carried (the carrier's milk, a day's need a journée carried), or
//!   handed by one who fed it;
//! - the **journées** it was carried by each;
//! - the **nights** it lay nearest each (`dependence.near_tiles`);
//!
//! what it ate from its hearth's reserve (D58), given by the hearth as a
//! whole and never split among those who filled it (D69, step 2, amended
//! 3 December 2026: the first build counted a reserve's meal as given by
//! those who laid there lately, and grown bodies eating at the reserve
//! kept to its biggest filler and took its house every dawn); and what it
//! fed itself (what it ate that it gathered). Each body also keeps whom it
//! gave most to, by hand or at the breast (the parent's side). Every count
//! fades by a `dependence.days`-th each nightfall: a mean over some
//! `dependence.days` journées.
//!
//! **Its tie** is to whoever fed it most: **its person**, of those who fed
//! or carried it, the one that gave most (the days of need it gave, the
//! journées it carried), the nights deciding between equals, when it gave
//! at least what the hearth gave; else **its hearth**, the campement that
//! fills the reserve. **The strength of the tie** is the share of what it
//! ate that others gave it, the hearth among them: whole for a nursed
//! infant, falling as it feeds itself.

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

/// Whom a body is tied to: one who fed it by hand, at the breast or
/// carrying it, or its hearth as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bond {
    /// One who gave it directly, more than its hearth did.
    Person(BodyId),
    /// Its hearth's reserve fed it most, by nobody in particular.
    Hearth,
}

/// A body's dependence count, both ways.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Count {
    /// Those who fed, carried or lay near it lately, the most weighed
    /// first (by fed kilojoules when adding; read with [`Count::person`]).
    pub by: Vec<Giver>,
    /// What it fed itself, in kilojoules, faded.
    pub own_kj: u64,
    /// What it ate from its hearth's reserve, in kilojoules, faded: given
    /// by the hearth as a whole, by nobody it can name (D69, step 2).
    pub hearth_kj: u64,
    /// What it laid at its hearth's reserve, in kilojoules, faded (D69,
    /// step 3): what it ate there up to this much was its own.
    pub laid_kj: u64,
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

    /// It ate `kj` from its hearth's reserve.
    pub fn fed_by_hearth(&mut self, kj: u64) {
        self.hearth_kj += kj;
    }

    /// It laid `kj` at its hearth's reserve.
    pub fn laid_at_hearth(&mut self, kj: u64) {
        self.laid_kj += kj;
    }

    /// What its hearth gave it beyond what it laid there, in kilojoules:
    /// a producer eating at the pot it filled is fed by itself (Kaplan et
    /// al. 2000: a net producer or a net consumer).
    #[must_use]
    pub fn hearth_net_kj(&self) -> u64 {
        self.hearth_kj.saturating_sub(self.laid_kj)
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
        self.laid_kj = keep(self.laid_kj);
        for g in &mut self.gave {
            g.1 = keep(g.1);
        }
        self.gave.retain(|g| g.1 > 0);
    }

    /// Its person: of those who fed or carried it, the one that gave most
    /// (the days of need it gave, the journées it carried), the nights it
    /// lay near it deciding between equals; none when nobody fed it (D69,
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

    /// Whom it would take as its attachment figure (D69, amended 8
    /// December 2026; Harlow 1958, Schaffer and Emerson 1964): of those it
    /// counts, the one weighed most, what it was served, the journées it
    /// was carried and the nights it lay near weighing alike
    /// ([`Giver::weight`]); never its hearth. None when nobody is counted.
    #[must_use]
    pub fn figure(&self, need_kj: u64) -> Option<BodyId> {
        self.by
            .iter()
            .max_by(|a, b| {
                a.weight(need_kj)
                    .cmp(&b.weight(need_kj))
                    .then(b.who.cmp(&a.who))
            })
            .map(|t| t.who)
    }

    /// The strength of its tie, in thousandths: the share of what it ate
    /// that others gave it. 0 when it ate nothing counted.
    #[must_use]
    pub fn strength_permille(&self) -> u64 {
        let hearth = self.hearth_net_kj();
        let given: u64 = self.by.iter().map(|t| t.fed_kj).sum::<u64>() + hearth;
        let all = given + self.own_kj + (self.hearth_kj - hearth);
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

    /// Whom it is tied to: its person when it gave it at least what the
    /// hearth gave, else its hearth when the hearth fed it, else its
    /// person if any (one that only carried it, or none).
    #[must_use]
    pub fn tie(&self, need_kj: u64) -> Option<Bond> {
        let person = self.person(need_kj);
        let gave = |p: BodyId| self.by.iter().find(|t| t.who == p).map_or(0, |t| t.fed_kj);
        match person {
            Some(p) if gave(p) >= self.hearth_net_kj() => Some(Bond::Person(p)),
            _ if self.hearth_net_kj() > 0 => Some(Bond::Hearth),
            p => p.map(Bond::Person),
        }
    }

    /// What its hearth gave it a journée lately, in thousandths of its day
    /// of need (`need_kj`).
    #[must_use]
    pub fn hearth_gift_permille(&self, rules: &Rules, need_kj: u64) -> u64 {
        self.hearth_net_kj() * 1000 / (need_kj.max(1) * u64::from(rules.days.max(1)))
    }

    /// Whom it keeps to (D69, step 2): its tie ([`Count::tie`]), when the
    /// share of what it ate that others gave it, raised by its alarm
    /// (`alarm` in thousandths of a full gauge, times `alarm_percent`),
    /// reaches `keeps_to_permille`.
    #[must_use]
    pub fn keeps_to(&self, rules: &Rules, need_kj: u64, alarm: u64) -> Option<Bond> {
        if rules.keeps_to_permille == 0 {
            return None;
        }
        let raised = self.strength_permille()
            * (100_000 + u64::from(rules.alarm_percent) * alarm.min(1000))
            / 100_000;
        if raised < u64::from(rules.keeps_to_permille) {
            return None;
        }
        self.tie(need_kj)
    }

    /// Whether it depends on others (D69, step 3): with the count
    /// deciding, the share of what it ate that others gave it is
    /// `keeps_to_permille` or more, its alarm aside (what it is, not
    /// what it feels this hour). It replaces the written ages of who is
    /// fed by its hearth, eats first, is a parent's own and is grown.
    #[must_use]
    pub fn depends(&self, rules: &Rules) -> bool {
        rules.keeps_to_permille > 0
            && self.strength_permille() >= u64::from(rules.keeps_to_permille)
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
    fn what_it_laid_at_the_pot_is_its_own_when_it_eats_there() {
        // D69, step 3: a producer eating at the reserve it filled feeds
        // itself; a child that lays nothing is fed by its hearth.
        let r = Rules {
            keeps_to_permille: 500,
            ..rules()
        };
        let mut grown = Count::default();
        grown.fed_by_hearth(3000);
        grown.laid_at_hearth(5000);
        grown.fed_self(1000);
        assert_eq!(grown.hearth_net_kj(), 0);
        assert_eq!(grown.strength_permille(), 0);
        assert!(!grown.depends(&r));
        assert_eq!(grown.tie(4000), None);
        let mut child = Count::default();
        child.fed_by_hearth(3000);
        child.laid_at_hearth(500);
        child.fed_self(500);
        assert_eq!(child.strength_permille(), 714);
        assert!(child.depends(&r));
        assert_eq!(child.tie(4000), Some(Bond::Hearth));
    }

    #[test]
    fn a_reserve_feeds_by_the_hearth_never_by_its_fillers() {
        let r = Rules {
            keeps_to_permille: 500,
            ..rules()
        };
        let mut t = Count::default();
        // A grown body eating mostly at the reserve: tied to its hearth,
        // to nobody.
        t.fed_by_hearth(3000);
        t.fed_self(1000);
        t.night_near(&r, 4000, BodyId(3));
        assert_eq!(t.person(4000), None);
        assert_eq!(t.tie(4000), Some(Bond::Hearth));
        assert_eq!(t.keeps_to(&r, 4000, 0), Some(Bond::Hearth));
        assert_eq!(t.hearth_gift_permille(&r, 4000), 93);
        // Its mother hands it more than the hearth gives: her.
        t.fed_by(&r, 4000, BodyId(1), 3500);
        assert_eq!(t.tie(4000), Some(Bond::Person(BodyId(1))));
        // A grown body feeding itself keeps to nobody.
        let mut g = Count::default();
        g.fed_by_hearth(1000);
        g.fed_self(4000);
        assert_eq!(g.keeps_to(&r, 4000, 0), None);
    }
}
