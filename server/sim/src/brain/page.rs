//! The good and the harm seen of a person, in shadow (the appreciation's
//! lot 2, 24 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/appreciation-etude-globale-2026-12-24.md`,
//! law 2: « what I gain or lose, when I see who caused it, is written on
//! that person's page, in the unit of my own needs »).
//!
//! **The door** ([`Pages::moved`]) reads three things and nothing else:
//! which need of the body moved, by how much in the weighing's own unit
//! (thousandths of a per mille of a day of need, D61), and who the mind
//! holds as its causes ([`Cause`]). It knows no act: a gain is written in
//! the column of good, a loss in the column of harm, split among every
//! cause, the share of a cause not seen written on nobody. A page is
//! opened only for a person seen as a cause at that moment; nobody is
//! reviewed.
//!
//! **A need moves through a person in two ways**, both facts of the
//! world: through **a thing** (the cause is whoever the mind saw lay it,
//! [`super::whose`], or sees take it, [`Brains::pages_events`]) or
//! through **a body within reach** (the hand that feeds it, those lying
//! in its night: [`Brains::hand_on`], [`super::Brains::feel_company`]).
//!
//! **The readings**, one a need the body feels and the weighing prices:
//! its hunger at a meal ([`super::shadow::FoodLaw`]), the night's cold a
//! fire spares it (the price of [`super::shadow`]'s cold, by what it
//! believes of its body), the night's company (D53,
//! [`crate::content::Company::lacking_permille`]) and a thing of its own
//! lost (food it laid, by what its own moments lose of it). Its thirst
//! has no reading: nobody is the cause of a drink today. The intimate
//! and the relational lacks ([`super::worlds::ties`]) are read from the
//! page itself and write nothing on it. A need added to the body adds
//! its reading and its price; an act added to the world adds nothing
//! here.
//!
//! **The second door** ([`Pages::let_down`], the appreciation's lot 6,
//! « the loss seen », 29 December 2026; D79 with a person as holder; the
//! project lead, 22 December 2026: « une déception fait baisser l'espoir
//! et un succès le fait monter »): what a mind expects of someone is
//! what that one has usually given it; received, the first door writes
//! it; counted on and not received, the good held of that person in that
//! need goes down by it, in the same unit, at no other weight. Its
//! caller: the night's company ([`super::Brains::feel_company`]: each of
//! its notebook it counted on in its night and who did not lie there, by
//! the chance it held of it). The other goods a page
//! holds have no caller yet (not built, said).
//!
//! **Read** (the appreciation's lot « the page is read », 29 December
//! 2026): the good a mind holds of a person, every need summed, makes
//! the refuge that person is to it ([`Mind::refuge`]), which its figure,
//! its ties and the lacks of a move read as before. **The harm is read
//! with it** (the appreciation's lot 6, 29 December 2026): taken off the
//! good at the mind's fear of losing ([`Pages::net`]). A thing of its
//! own taken is a harm for what its own moments lose of it, nothing
//! while what is left still covers them (`Brains::lost`). **What it
//! gains when its hand feeds a little one** (the appreciation's lot 8,
//! 30 December 2026, [`Brains::cared`]): the little one's relief, at its
//! care, in a column of its own. The pages are kept
//! beside the notebook ([`super::circle`]) and fade as it does on a dawn
//! apart, kin as anyone. Simplified, said: a fire's warmth is read
//! once an hour and split among the things burning near then, each
//! alike; the loss weighs its fear of losing only when read.

use std::collections::BTreeMap;

use super::soi::{At, Known};
use super::{Brains, Mind, need_kj_per_day, sight_at, within};
use crate::{Body, BodyId, Content, Event, ItemId, Place, Pos, World};

/// The needs a page is written in, by their names in the report.
pub const NEEDS: [&str; 6] = ["hunger", "cold", "company", "own", "desire", "care"];

/// How far a fire's warmth is read, in tiles (the world's own reach).
const WARMTH_TILES: i32 = 10;

/// A need of the body the weighing prices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Need {
    Hunger = 0,
    Cold = 1,
    Company = 2,
    /// What is its own (the food it laid).
    Own = 3,
    /// Its body's desire calmed (the appreciation's lot 4a,
    /// [`super::desire`]): the one column a mind reads, to remember with
    /// whom ([`Pages::first_of`]).
    Desire = 4,
    /// A little one's need relieved by its hand, at its care (the
    /// appreciation's lot 8, 30 December 2026: caring for a little one
    /// fills a need of the one who cares).
    Care = 5,
}

/// Who a mind holds as a cause of a move of its need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cause {
    /// Itself: its own deed.
    Own,
    /// Another it saw.
    Seen(BodyId),
    /// It saw nobody.
    Unseen,
}

/// What a body shows it is doing, to anyone who sees it: the state one
/// is seen in (D66 amended 30 December 2026, the coherence of an ask). Only
/// what the eyes get of a body, as coarse as the world gives it; never
/// what it means to do, its objective or what it feels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shown {
    /// Asleep.
    Asleep,
    /// Lying down, awake.
    Lying,
    /// Turned to someone for an act for two.
    Turned,
    /// Gathering ([`crate::Body::work`]).
    Gathering,
    /// Its hands at a gesture ([`crate::Body::making`]).
    Making,
    /// Walking.
    Walking,
    /// None of these: standing or sitting there.
    Still,
}

impl Shown {
    /// The states a body shows.
    pub const ALL: [Shown; 7] = [
        Shown::Asleep,
        Shown::Lying,
        Shown::Turned,
        Shown::Gathering,
        Shown::Making,
        Shown::Walking,
        Shown::Still,
    ];

    /// What `body` shows now.
    #[must_use]
    pub fn of(body: &crate::Body) -> Shown {
        if body.condition().asleep {
            Shown::Asleep
        } else if body.turned_to().is_some() {
            // Turned to someone it reads so, lying too: the act for two
            // is held lying (30 December 2026, D73).
            Shown::Turned
        } else if body.is_lying() {
            Shown::Lying
        } else if body.work().is_some() {
            Shown::Gathering
        } else if body.making().is_some() {
            Shown::Making
        } else if body.is_walking() {
            Shown::Walking
        } else {
            Shown::Still
        }
    }

    /// Its name, for the measures.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Shown::Asleep => "asleep",
            Shown::Lying => "lying",
            Shown::Turned => "turned",
            Shown::Gathering => "gathering",
            Shown::Making => "making",
            Shown::Walking => "walking",
            Shown::Still => "still",
        }
    }
}

/// What a mind holds of one person: the good and the harm seen of it, by
/// need, in thousandths of a per mille of a day of its need.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Page {
    /// What it gained by it.
    pub good: [i64; 6],
    /// What it lost by it, unweighed by its fear of losing.
    pub harm: [i64; 6],
    /// What it expects that person to give when asked, counted as every
    /// belief of its body is (`soi::Known`): the asks answered, per mille of
    /// the asks it made, and the occasions it rests on, worn as they are.
    pub answers: Known,
    /// The same asks by the state it saw that person in when it asked
    /// ([`Shown`]): what an ask brings, expected from what was lived
    /// when one seen in that state was asked.
    pub shown: [Known; 7],
}

/// The door's counter, by need: the moves written (a cause seen), those
/// with several persons seen, those of its own deed alone, those with no
/// cause seen; and the things taken that the weighing has no price for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Moves written: a person seen as a cause.
    pub seen: [u64; 6],
    /// Of those, the moves with several persons seen.
    pub several: [u64; 6],
    /// Moves of its own deed alone.
    pub own: [u64; 6],
    /// Moves with no cause seen: written on nobody.
    pub unseen: [u64; 6],
    /// Things taken that the weighing has no price for.
    pub unpriced: u64,
    /// Things of its own taken that left its moments short of nothing:
    /// no loss written.
    pub spared: u64,
    /// The good written, summed, in the page's unit.
    pub given: [i64; 6],
    /// The harm written, summed, in the page's unit, unweighed.
    pub taken: [i64; 6],
    /// The let-downs written: a good counted on and not received
    /// (the second door).
    pub downs: [u64; 6],
    /// What they took off the pages, summed, in the page's unit.
    pub let_down: [i64; 6],
    /// The gains of care written on a carer's page of a little one it
    /// does not hold its own child.
    pub care_other: u64,
    /// Those gains, summed, in the page's unit.
    pub care_other_given: i64,
}

/// A mind's pages, beside its notebook.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Pages {
    of: BTreeMap<BodyId, Page>,
    /// The acts for two it lived with each person, by their journée (the
    /// father is a belief, 29 December 2026): its own acts and when, held
    /// until [`Pages::forget_acts`] lets them go.
    acts: BTreeMap<BodyId, Vec<i64>>,
    /// The warmth it felt since its last reading, per mille minutes.
    warm: u64,
}

impl Pages {
    /// The door: `need` moved by `amount` (a gain above zero, a loss
    /// below), `causes` held of it.
    pub(super) fn moved(&mut self, need: Need, amount: i64, causes: &[Cause], tally: &mut Tally) {
        let n = need as usize;
        if amount == 0 || causes.is_empty() {
            return;
        }
        let mut seen: Vec<BodyId> = causes
            .iter()
            .filter_map(|c| match c {
                Cause::Seen(who) => Some(*who),
                _ => None,
            })
            .collect();
        if seen.is_empty() {
            if causes.contains(&Cause::Unseen) {
                tally.unseen[n] += 1;
            } else {
                tally.own[n] += 1;
            }
            return;
        }
        let share = amount / i64::try_from(causes.len()).unwrap_or(i64::MAX);
        for &who in &seen {
            let page = self.of.entry(who).or_default();
            if share > 0 {
                page.good[n] = page.good[n].saturating_add(share);
                tally.given[n] = tally.given[n].saturating_add(share);
            } else {
                page.harm[n] = page.harm[n].saturating_sub(share);
                tally.taken[n] = tally.taken[n].saturating_sub(share);
            }
        }
        seen.sort_unstable();
        seen.dedup();
        tally.seen[n] += 1;
        if seen.len() > 1 {
            tally.several[n] += 1;
        }
    }

    /// The second door (the appreciation's lot 6, « the loss seen », 29
    /// December 2026; D79 with a person as holder): a good in `need` the
    /// mind counted on of `who` and did not receive, `short` of it in the
    /// page's unit, lowers the good it holds of that person in that need,
    /// never below nothing. The caller says what an occasion is and what
    /// was counted on: the chance that person gives, as the mind lived it
    /// (a counted belief: a disappointment lowers it, a success raises
    /// it), of what the first door would have written had it given. It
    /// knows no act and no kind of person. Nothing held of that person in
    /// that need: nothing to lower.
    pub(super) fn let_down(&mut self, need: Need, who: BodyId, short: i64, tally: &mut Tally) {
        let n = need as usize;
        let Some(page) = self.of.get_mut(&who) else {
            return;
        };
        let lowered = short.clamp(0, page.good[n].max(0));
        if lowered == 0 {
            return;
        }
        page.good[n] -= lowered;
        tally.downs[n] += 1;
        tally.let_down[n] = tally.let_down[n].saturating_add(lowered);
    }

    /// The good it holds of `who`, every need summed.
    pub(super) fn good(&self, who: BodyId) -> i64 {
        self.of
            .get(&who)
            .map_or(0, |p| p.good.iter().fold(0i64, |a, &g| a.saturating_add(g)))
    }

    /// What it holds of `who`, every need summed: the good less the
    /// harm, a loss weighing its fear of losing times a gain (`loss`
    /// percent, its own dial), never below nothing: what its refuge reads
    /// ([`Mind::refuge`]).
    pub(super) fn net(&self, who: BodyId, loss: i64) -> i64 {
        let harm = self
            .of
            .get(&who)
            .map_or(0, |p| p.harm.iter().fold(0i64, |a, &h| a.saturating_add(h)));
        self.good(who)
            .saturating_sub(harm.saturating_mul(loss.max(0)) / 100)
            .max(0)
    }

    /// The company of the nights it lay with `who` before the world
    /// began (the founders' start kit, [`Mind::nights_before`]): at least
    /// `good` held of it in that need.
    pub(super) fn before(&mut self, who: BodyId, good: i64) {
        let held = &mut self.of.entry(who).or_default().good[Need::Company as usize];
        *held = (*held).max(good);
    }

    /// The good it holds of `who` in `need`.
    #[cfg(test)]
    pub(super) fn good_of(&self, who: BodyId, need: Need) -> i64 {
        self.of.get(&who).map_or(0, |p| p.good[need as usize])
    }

    /// The person its memory gives first for `need`: the one it holds
    /// the most good of in it, if any (as its thirst recalls the place
    /// where it ceased).
    pub(super) fn first_of(&self, need: Need) -> Option<BodyId> {
        self.of
            .iter()
            .filter(|(_, p)| p.good[need as usize] > 0)
            .max_by_key(|(who, p)| (p.good[need as usize], std::cmp::Reverse(who.0)))
            .map(|(who, _)| *who)
    }

    /// A dawn: the page of one it lived nothing with keeps `keep` per
    /// mille of itself, as its notebook's does; an empty page is gone.
    pub(super) fn dawn(&mut self, keep: i64, lived: &dyn Fn(BodyId) -> bool) {
        let fade = |x: &mut i64| *x = *x * keep / 1000;
        self.of.retain(|&who, page| {
            if !lived(who) {
                page.good.iter_mut().for_each(fade);
                page.harm.iter_mut().for_each(fade);
            }
            page.good.iter().chain(&page.harm).any(|&x| x != 0) || page.answers.count != 0
        });
    }

    /// It lived the act for two with `who` on the journée `day`.
    pub(super) fn act(&mut self, who: BodyId, day: i64) {
        self.acts.entry(who).or_default().push(day);
    }

    /// The journées of the acts it still holds made with `who`.
    pub(super) fn acts_with(&self, who: BodyId) -> impl Iterator<Item = i64> + '_ {
        self.acts.get(&who).into_iter().flatten().copied()
    }

    /// A dawn: an act older than `span` journées is held no more (the
    /// body's window and a pregnancy, the world's own lengths: past
    /// them it tells nothing of a child to come), but those made with
    /// one it is `waiting` a child of: what it noted when a thing began
    /// stays with the thing until its end.
    ///
    /// Whom each act let go was made with: no child came of it.
    pub(super) fn forget_acts(
        &mut self,
        today: i64,
        span: i64,
        waiting: &dyn Fn(BodyId) -> bool,
    ) -> Vec<BodyId> {
        let mut gone = Vec::new();
        self.acts.retain(|&who, days| {
            if !waiting(who) {
                let before = days.len();
                days.retain(|&d| today - d <= span);
                gone.extend(std::iter::repeat_n(who, before - days.len()));
            }
            !days.is_empty()
        });
        gone
    }

    /// The acts it holds made with one `with` lets through, on the
    /// journées `from` to `to`, are held no more: a child came of them,
    /// none can tell of which. With whom they were made, each once.
    pub(super) fn acts_gave(
        &mut self,
        (from, to): (i64, i64),
        with: &dyn Fn(BodyId) -> bool,
    ) -> Vec<BodyId> {
        let mut whom = Vec::new();
        self.acts.retain(|&who, days| {
            if with(who) {
                let before = days.len();
                days.retain(|d| !(from..=to).contains(d));
                if days.len() < before {
                    whom.push(who);
                }
            }
            !days.is_empty()
        });
        whom
    }

    /// An ask made of `who` ended, `answered` or not: one occasion more
    /// in what it expects of that person (a success raises it, a
    /// disappointment lowers it, each its share of all, [`Known::pool`]).
    /// Counted too with the state it saw that person in when it asked,
    /// `shown` (`None`: it did not see it).
    pub(super) fn asked(&mut self, who: BodyId, shown: Option<Shown>, answered: bool, day: At) {
        let seen = if answered { 1000 } else { 0 };
        let page = self.of.entry(who).or_default();
        page.answers.occasion(seen, day);
        if let Some(shown) = shown {
            page.shown[shown as usize].occasion(seen, day);
        }
    }

    /// The people it holds a count of asks of.
    pub(super) fn asked_people(&self) -> impl Iterator<Item = BodyId> + '_ {
        self.of
            .iter()
            .filter(|(_, p)| p.answers.count != 0)
            .map(|(&who, _)| who)
    }

    /// What it expects of `who` when asked: the asks answered per mille,
    /// and the occasions that rests on now (thousandths). Never asked:
    /// no occasion.
    pub(super) fn answers_of(&self, who: BodyId, at: At) -> (i64, u64) {
        self.answers_shown(who, None, at)
    }

    /// The same of its asks of `who` seen in the state `shown`; `None`,
    /// of all its asks of it.
    pub(super) fn answers_shown(&self, who: BodyId, shown: Option<Shown>, at: At) -> (i64, u64) {
        self.of.get(&who).map_or((0, 0), |p| {
            let k = shown.map_or(&p.answers, |s| &p.shown[s as usize]);
            (
                k.read(at.milli, at.day.1).clamp(0, 1000),
                k.occasions(at.day),
            )
        })
    }
}

/// Each mind's pages, as read for the measures: the mind, its fear of
/// losing in percent of a gain, and each person's page.
pub type PagesHeld = Vec<(BodyId, i64, Vec<(BodyId, Page)>)>;

/// What a meal of `kj` is worth to `body`, as its weighing prices it: its
/// kilojoules as days of its need, and the share of its road's death they
/// walk back.
fn meal_worth(world: &World, rules: &Content, (body, mind): (&Body, &Mind), kj: u64) -> i64 {
    let need = need_kj_per_day(rules, body).max(1);
    let law = super::shadow::FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules));
    let lean = mind.soi.lean(rules, body).saturating_mul(1000);
    let days = i64::try_from(kj.saturating_mul(1_000_000) / need).unwrap_or(i64::MAX);
    days.saturating_add(law.relief(lean, days))
}

/// Whether `mind`'s body, awake, has `at` in its sight.
fn sees(world: &World, rules: &Content, id: BodyId, at: Pos) -> bool {
    world.body(id).is_some_and(|b| {
        !b.condition().asleep && within(b.pos(), at, sight_at(world, rules, b.pos()))
    })
}

impl Brains {
    /// **Caring for a little one fills a need of the one who cares**
    /// (the appreciation's lot 8, 30 December 2026): `carer`'s hand
    /// relieved `young`'s need by `relief` (the page's unit, as the
    /// young one's own weighing prices it); that is the carer's own need
    /// relieved, at its care (its trait: the share of a young one's need
    /// it counts in its own, `pooling.care_percent`), written by the
    /// door on the page it holds of that little one. No number is new,
    /// and none for one's own child: who gives more gains more.
    pub(super) fn cared(&mut self, carer: BodyId, young: BodyId, relief: i64) {
        let Some(mind) = self.minds.get_mut(&carer) else {
            return;
        };
        let gain = relief * i64::from(mind.care) / 100;
        if gain <= 0 {
            return;
        }
        mind.pages.moved(
            Need::Care,
            gain,
            &[Cause::Seen(young)],
            &mut self.pages_tally,
        );
        if !mind.knows_kin(young, super::circle::Kinship::Child) {
            self.pages_tally.care_other += 1;
            self.pages_tally.care_other_given =
                self.pages_tally.care_other_given.saturating_add(gain);
        }
    }

    /// What a journée's need of `young` is worth to it, as its weighing
    /// prices a meal of it (the infant carried and nursed, a day's need
    /// a journée carried: the dependence count's own reading).
    pub(super) fn day_fed_worth(&self, world: &World, rules: &Content, young: &Body) -> i64 {
        self.minds.get(&young.id()).map_or(0, |mind| {
            meal_worth(world, rules, (young, mind), need_kj_per_day(rules, young))
        })
    }

    /// The body whose hand is on `thing` for `body` now, at its touch
    /// (the one reading of « this body acts on mine »): whoever holds it
    /// out to it, alive and a tile away at most.
    fn hand_on(&self, world: &World, body: &Body, thing: ItemId) -> Option<BodyId> {
        let giver = self.ties.feeding.get(&thing).copied()?;
        world
            .body(giver)
            .filter(|g| {
                giver != body.id()
                    && g.condition().vitality.points() > 0
                    && within(g.pos(), body.pos(), 1)
            })
            .map(|_| giver)
    }

    /// Who `eater` holds as the causes of `thing` reaching it: the hand it
    /// sees on it; carried, itself; lying, whoever it saw lay it and
    /// itself if it laid there too (a heap two laid on is of both),
    /// nobody otherwise.
    fn causes_of(&self, world: &World, eater: &Body, (thing, lay): (ItemId, bool)) -> Vec<Cause> {
        if let Some(hand) = self.hand_on(world, eater, thing) {
            return vec![Cause::Seen(hand)];
        }
        let Some(mind) = self.minds.get(&eater.id()) else {
            return vec![Cause::Unseen];
        };
        if !lay {
            return vec![Cause::Own];
        }
        let mut causes: Vec<Cause> = mind
            .whose
            .hands(thing)
            .iter()
            .copied()
            .map(Cause::Seen)
            .collect();
        if mind.handwork.laid.iter().any(|l| l.item == thing) {
            causes.push(Cause::Own);
        }
        if causes.is_empty() {
            causes.push(Cause::Unseen);
        }
        causes
    }

    /// A thing of food `kj` left where `owner` laid it, by the hand of
    /// `by` at `at`: its loss, on the page of `by` if it saw it. **The
    /// loss is what its own moments lose** (the appreciation's lot 6, 29
    /// December 2026; [`super::heap::far_loss`]): what that thing
    /// would have left to its far moments and its journées to come,
    /// before less after; nothing while what is left still covers them.
    /// Food laid at a camp is laid to be eaten; one of its own eating of
    /// it is a loss only where it leaves it short. Before, the whole
    /// kilojoules taken, as days of its need. No loss
    /// when it saw `by` lay on that heap too: it holds it as of both, and
    /// keeps no shares of it (a simplification, named).
    fn lost(
        &mut self,
        world: &World,
        rules: &Content,
        (thing, kj): (ItemId, u64),
        (by, at): (BodyId, Pos),
        kind: Option<(&str, crate::Tick)>,
    ) {
        let owners: Vec<BodyId> = self
            .minds
            .iter()
            .filter(|&(&id, mind)| {
                id != by
                    && !mind.whose.saw_lay(thing, by)
                    && mind.handwork.laid.iter().any(|l| l.item == thing)
            })
            .map(|(&id, _)| id)
            .collect();
        for owner in owners {
            // Its own hand holding it out is no loss.
            if self.ties.feeding.get(&thing) == Some(&owner) {
                continue;
            }
            let Some(body) = world.body(owner) else {
                continue;
            };
            if kj == 0 {
                self.pages_tally.unpriced += 1;
                continue;
            }
            let (Some(kind), Some(mind)) = (kind, self.minds.get(&owner)) else {
                self.pages_tally.unpriced += 1;
                continue;
            };
            // What it held the thing to hold, at least what left it.
            let before = mind.food.get(&thing).map_or(kj, |&(_, held)| held.max(kj));
            let worth = super::heap::far_loss(world, rules, (body, mind), kind, (before, kj));
            if worth == 0 {
                self.pages_tally.spared += 1;
                continue;
            }
            let cause = if sees(world, rules, owner, at) {
                Cause::Seen(by)
            } else {
                Cause::Unseen
            };
            if let Some(mind) = self.minds.get_mut(&owner) {
                mind.pages
                    .moved(Need::Own, -worth, &[cause], &mut self.pages_tally);
            }
        }
    }

    /// What the tick moved of each body's needs through a thing, and the
    /// warmth of the minute (the readings of hunger, of its own, of the
    /// cold).
    pub(super) fn pages_events(&mut self, events: &[Event], world: &World, rules: &Content) {
        let food_kj = |material: &str, grams: u32| {
            rules
                .material(material)
                .and_then(|m| m.food)
                .map_or(0, |f| u64::from(f.energy_kj(grams)))
        };
        for event in events {
            match event {
                Event::BodyAte {
                    body,
                    item,
                    energy_kj,
                    made,
                    material,
                    ..
                } => {
                    let Some(eater) = world.body(*body) else {
                        continue;
                    };
                    let lay = world
                        .item(*item)
                        .is_some_and(|i| matches!(i.place(), Place::Ground { .. }))
                        || events
                            .iter()
                            .any(|e| matches!(e, Event::ItemRemoved { item: i, .. } if i == item));
                    let causes = self.causes_of(world, eater, (*item, lay));
                    let kj = u64::from(*energy_kj);
                    // What another brought served it (D80, in shadow).
                    if let Some(mind) = self.minds.get_mut(body) {
                        for cause in &causes {
                            if let Cause::Seen(by) = cause {
                                mind.belong.served(*by, *item, At::of(world, rules));
                            }
                        }
                    }
                    if let Some(mind) = self.minds.get(body) {
                        let worth = meal_worth(world, rules, (eater, mind), kj);
                        if let Some(mind) = self.minds.get_mut(body) {
                            mind.pages
                                .moved(Need::Hunger, worth, &causes, &mut self.pages_tally);
                        }
                        // The hand that fed it: its own need of care.
                        if let Some(hand) = self.hand_on(world, eater, *item) {
                            self.cared(hand, *body, worth);
                        }
                    }
                    self.lost(
                        world,
                        rules,
                        (*item, kj),
                        (*body, eater.pos()),
                        Some((material.as_str(), *made)),
                    );
                }
                Event::ItemRemoved {
                    item,
                    at,
                    by: Some(by),
                    ..
                } if !eaten(events, *item) => {
                    let thing = world.item(*item);
                    let kj = thing.map_or(0, |i| food_kj(i.material(), i.mass_g()));
                    let kind = thing.map(|i| (i.material(), i.made()));
                    self.lost(world, rules, (*item, kj), (*by, *at), kind);
                }
                Event::ItemChanged {
                    item,
                    material,
                    lost_g,
                    at,
                    by: Some(by),
                    ..
                } if !eaten(events, *item) => {
                    let kind = world.item(*item).map(|i| (material.as_str(), i.made()));
                    self.lost(
                        world,
                        rules,
                        (*item, food_kj(material, *lost_g)),
                        (*by, *at),
                        kind,
                    );
                }
                _ => {}
            }
        }
        self.pages_warmth(world, rules);
    }

    /// The warmth each body felt this minute; once an hour, the cold it
    /// spared, on the pages of those it saw lay what burns near it.
    fn pages_warmth(&mut self, world: &World, rules: &Content) {
        let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
        if !world.tick().0.is_multiple_of(per_minute) {
            return;
        }
        let hour = world.tick().0.is_multiple_of(per_minute * 60);
        let season = world.time().season;
        let burning: Vec<(ItemId, Pos)> = if hour {
            world.burning_things().collect()
        } else {
            Vec::new()
        };
        for (&id, mind) in &mut self.minds {
            let Some(body) = world.body(id) else {
                continue;
            };
            mind.pages.warm += u64::from(world.warmth_permille(id));
            if !hour || mind.pages.warm == 0 {
                continue;
            }
            // The cold those minutes of warmth spared it, as its weighing
            // prices a night's cold.
            let warm = i64::try_from(std::mem::take(&mut mind.pages.warm)).unwrap_or(i64::MAX);
            let relief = i64::from(mind.soi.cold_relief(rules));
            if relief == 0 {
                continue;
            }
            let rise = i64::from(mind.soi.night_cold(rules, season));
            let spared = warm.saturating_mul(rise).saturating_mul(1000) / (1_440 * relief);
            let mut causes: Vec<Cause> = burning
                .iter()
                .filter(|&&(_, at)| within(at, body.pos(), WARMTH_TILES))
                .map(|&(thing, _)| {
                    if let Some(by) = mind.whose.laid_by(thing) {
                        Cause::Seen(by)
                    } else if mind.handwork.laid.iter().any(|l| l.item == thing) {
                        Cause::Own
                    } else {
                        Cause::Unseen
                    }
                })
                .collect();
            if causes.is_empty() {
                causes.push(Cause::Unseen);
            }
            // What another brought served it (D80, in shadow).
            for &(thing, at) in &burning {
                if let (true, Some(by)) = (
                    within(at, body.pos(), WARMTH_TILES),
                    mind.whose.laid_by(thing),
                ) {
                    mind.belong.served(by, thing, At::of(world, rules));
                }
            }
            mind.pages
                .moved(Need::Cold, spared, &causes, &mut self.pages_tally);
        }
    }

    /// Each mind's pages and its fear of losing, as read for the measures
    /// (the appreciation's lot 2): never the source of a decision.
    #[must_use]
    pub fn pages_held(&self, rules: &Content) -> PagesHeld {
        self.minds
            .iter()
            .map(|(&id, mind)| {
                let pages = mind.pages.of.iter().map(|(&who, &p)| (who, p)).collect();
                (id, mind.loss_percent(rules), pages)
            })
            .collect()
    }

    /// The door's counter since the start (a measure).
    #[must_use]
    pub fn pages_tally(&self) -> Tally {
        self.pages_tally
    }
}

/// Whether `item` was eaten this tick: its change is a meal, not a taking.
fn eaten(events: &[Event], item: ItemId) -> bool {
    events
        .iter()
        .any(|e| matches!(e, Event::BodyAte { item: i, .. } if *i == item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_is_split_among_its_causes_and_written_only_on_who_was_seen() {
        let mut pages = Pages::default();
        let mut tally = Tally::default();
        let (a, b) = (BodyId(1), BodyId(2));
        // A gain of three causes, two seen: a third each, the rest on nobody.
        pages.moved(
            Need::Cold,
            900,
            &[Cause::Seen(a), Cause::Own, Cause::Seen(b)],
            &mut tally,
        );
        assert_eq!(pages.of[&a].good[Need::Cold as usize], 300);
        assert_eq!(pages.of[&b].good[Need::Cold as usize], 300);
        // A loss goes to the column of harm, unweighed.
        pages.moved(Need::Own, -500, &[Cause::Seen(a)], &mut tally);
        assert_eq!(pages.of[&a].harm[Need::Own as usize], 500);
        // No cause seen, or its own deed: nothing written, nobody's page opened.
        pages.moved(Need::Hunger, 700, &[Cause::Unseen], &mut tally);
        pages.moved(Need::Hunger, 700, &[Cause::Own], &mut tally);
        assert_eq!(pages.of.len(), 2);
        assert_eq!((tally.seen[1], tally.several[1]), (1, 1));
        assert_eq!((tally.seen[3], tally.unseen[0], tally.own[0]), (1, 1, 1));
        // A dawn apart fades a page as the notebook's; one lived with keeps.
        pages.dawn(500, &|who| who == b);
        assert_eq!(pages.of[&a].good[1], 150);
        assert_eq!(pages.of[&a].harm[3], 250);
        assert_eq!(pages.of[&b].good[1], 300);
    }
}
