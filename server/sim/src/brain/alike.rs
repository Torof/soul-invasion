//! What I doubt, I believe from what I lived alike — **in shadow** (30
//! December 2026; the study card
//! `content/ai-reserve/review/plan/cerveau/vers-qui-etude-2026-12-30.md`).
//!
//! **The finding.** Everywhere a thing never tried is believed « as
//! likely as not » (D66). For the ask of the act for two, a person never
//! asked answers far less often than that, and a companion who answered
//! sits under it: every unknown is worth more than anyone known.
//!
//! **The law measured here.** The prior of a never-tried thing of a kind
//! is the head's own lived rate over the other things of that same kind;
//! « as likely as not » only when it lived nothing alike. By its own
//! counts only, never the world's truth, and with no new number.
//!
//! **Two kinds read:**
//!
//! - **a person asked** (`super::desire::chance`): alike is its other
//!   asks, of the other people, each count weighing by its occasions as
//!   they are now (`Pages::asks_alike`). **In force** (D66 amended 30
//!   December 2026): the weighing reads it;
//! - **a place it gathers at** (`super::shadow::place_doubt`, the
//!   doubt of a piece in the weighing): alike is its other places of
//!   that kind, looked at since it saw this crop come on, bearing or
//!   found bare (`places_alike`). **In shadow only**: this reading
//!   overshoots on the scarce kinds and is not sound yet; the weighing
//!   still reads the half.
//!
//! The counters ([`Tally`]) are filled where an ask ends and where a
//! place is read standing there, and go to the measures: no choice
//! reads them.

use super::page::{Pages, Shown};
use super::soi::At;
use super::{Mind, PlaceKey};
use crate::{BodyId, Content, World};
use std::collections::BTreeMap;

/// « As likely as not », per mille: what is believed of a thing doubted
/// with nothing lived alike (D66).
pub(super) const HALF: i64 = 500;

/// The steps of the histogram of the shadow's prior: 10 per mille each.
pub const STEPS: usize = 101;

/// What the shadow counted of one kind of food.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FoodAlike {
    /// The places read standing there, believed bearing this kind, the
    /// read ending bearing or found bare.
    pub looks: u64,
    /// Of those, found bearing.
    pub bore: u64,
    /// What the weighing believed of them, summed, per mille (its doubt
    /// read as likely as not).
    pub held: u64,
    /// What the shadow would believe, summed, per mille.
    pub shadow: u64,
    /// The looks at a place wholly doubted (never gathered at).
    pub new_looks: u64,
    /// Of those, found bearing.
    pub new_bore: u64,
    /// The shadow's prior at those looks, summed, per mille.
    pub new_prior: u64,
    /// Of those, the looks with nothing lived alike: 500 stays.
    pub new_none: u64,
}

/// The shadow's counters: never the source of a decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    /// The asks ended that were made of a person never asked.
    pub asks_new: u64,
    /// Of those, answered.
    pub asks_new_yes: u64,
    /// Of those, the asks with no other ask lived: 500 stays.
    pub asks_new_none: u64,
    /// The shadow's prior at those asks, by steps of 10 per mille.
    pub asks_new_prior: [u32; STEPS],
    /// The asks ended that were made of a person asked before.
    pub asks_known: u64,
    /// Of those, answered.
    pub asks_known_yes: u64,
    /// The asks ended and, of them, those answered, by the state the
    /// asker saw the asked one in when it asked ([`Shown`], in its order).
    pub asks_shown: [(u64, u64); 7],
    /// By kind of food.
    pub food: BTreeMap<u16, FoodAlike>,
    /// The place it last read standing there, and the journée.
    last_read: Option<(PlaceKey, u32)>,
}

impl Default for Tally {
    fn default() -> Self {
        Tally {
            asks_new: 0,
            asks_new_yes: 0,
            asks_new_none: 0,
            asks_new_prior: [0; STEPS],
            asks_known: 0,
            asks_known_yes: 0,
            asks_shown: [(0, 0); 7],
            food: BTreeMap::new(),
            last_read: None,
        }
    }
}

impl Tally {
    /// `other`'s counters added to these.
    pub fn add(&mut self, other: &Tally) {
        self.asks_new += other.asks_new;
        self.asks_new_yes += other.asks_new_yes;
        self.asks_new_none += other.asks_new_none;
        for (a, b) in self.asks_new_prior.iter_mut().zip(other.asks_new_prior) {
            *a += b;
        }
        self.asks_known += other.asks_known;
        self.asks_known_yes += other.asks_known_yes;
        for (a, b) in self.asks_shown.iter_mut().zip(other.asks_shown) {
            a.0 += b.0;
            a.1 += b.1;
        }
        for (&kind, f) in &other.food {
            let mine = self.food.entry(kind).or_default();
            mine.looks += f.looks;
            mine.bore += f.bore;
            mine.held += f.held;
            mine.shadow += f.shadow;
            mine.new_looks += f.new_looks;
            mine.new_bore += f.new_bore;
            mine.new_prior += f.new_prior;
            mine.new_none += f.new_none;
        }
    }
}

/// `prior` between 0 and 1000, as a count.
fn clamped(prior: i64) -> u64 {
    u64::try_from(prior.clamp(0, 1000)).unwrap_or(0)
}

/// An ask `mind` made of `who` ends, `answered` or not: counted before
/// its page takes the occasion.
pub(super) fn ask_ends(
    mind: &mut Mind,
    who: BodyId,
    shown: Option<Shown>,
    answered: bool,
    day: At,
) {
    let (_, occasions) = mind.pages.answers_of(who, day);
    let prior = mind.pages.asks_alike(Some(who), day);
    let t = &mut mind.alike;
    if let Some(shown) = shown {
        let s = &mut t.asks_shown[shown as usize];
        s.0 += 1;
        s.1 += u64::from(answered);
    }
    if occasions > 0 {
        t.asks_known += 1;
        t.asks_known_yes += u64::from(answered);
        return;
    }
    t.asks_new += 1;
    t.asks_new_yes += u64::from(answered);
    if prior.is_none() {
        t.asks_new_none += 1;
    }
    let step = usize::try_from(clamped(prior.unwrap_or(HALF)) / 10).unwrap_or(0);
    t.asks_new_prior[step.min(STEPS - 1)] += 1;
}

/// What `mind` lived of its other places of `kind` (not `but`), looked at
/// since it saw the kind's crop come on: those it saw bearing and not
/// found bare, per mille of them; `None` with none.
fn places_alike(mind: &Mind, kind: u16, but: PlaceKey) -> Option<i64> {
    let year = mind.seasons.now(kind)?.year;
    let came = mind.seasons.lived(kind).and_then(|l| l.came).map(|c| c.1);
    let (mut all, mut bore) = (0i64, 0i64);
    for (&key, place) in &mind.places {
        let Some(seen) = place.kinds.iter().find(|s| s.kind == kind) else {
            continue;
        };
        let looked = place
            .looked_day
            .is_some_and(|d| came.is_none_or(|c| d >= c));
        if key == but || !looked {
            continue;
        }
        all += 1;
        if seen.holding > 0 && !place.is_spent(kind, year) {
            bore += 1;
        }
    }
    if all == 0 {
        return None;
    }
    Some(bore * 1000 / all)
}

/// What a mind held of the place it is about to read standing there.
#[derive(Debug, Clone, Copy)]
pub(super) struct Before {
    kind: u16,
    year: u64,
    doubt: u8,
    prior: Option<i64>,
}

/// Before `mind` reads the place `key` standing there: the kind it
/// believes bearing there, its doubt of the place as the weighing reads
/// it, and what it lived alike. `None` for a place it read last (plant
/// after plant, one look) or believes bearing nothing.
pub(super) fn before_read(
    world: &World,
    rules: &Content,
    mind: &mut Mind,
    key: PlaceKey,
) -> Option<Before> {
    let today = super::today_u32(world);
    if mind.alike.last_read == Some((key, today)) {
        return None;
    }
    mind.alike.last_read = Some((key, today));
    let seen = mind.places.get(&key)?.bearing(&mind.seasons)?;
    let year = mind.seasons.now(seen.kind)?.year;
    let at = super::place_centre(key, super::place_side(rules));
    Some(Before {
        kind: seen.kind,
        year,
        doubt: super::shadow::place_doubt(world, rules, mind, at),
        prior: places_alike(mind, seen.kind, key),
    })
}

/// `mind` read the place `key` standing there, something worth a step
/// `found` or not: counted when it bore or was found bare (its mates at
/// it, or a crop still coming, tell neither).
pub(super) fn after_read(mind: &mut Mind, key: PlaceKey, before: Before, found: bool) {
    let bare = mind
        .places
        .get(&key)
        .is_some_and(|p| p.is_spent(before.kind, before.year));
    if !found && !bare {
        return;
    }
    let doubt = u64::from(before.doubt.min(100));
    let prior = clamped(before.prior.unwrap_or(HALF));
    let f = mind.alike.food.entry(before.kind).or_default();
    f.looks += 1;
    f.bore += u64::from(found);
    f.held += 1000 - 5 * doubt;
    f.shadow += (1000 * (100 - doubt) + prior * doubt) / 100;
    if doubt == 100 {
        f.new_looks += 1;
        f.new_bore += u64::from(found);
        f.new_prior += prior;
        f.new_none += u64::from(before.prior.is_none());
    }
}

impl Pages {
    /// What it lived of its asks of the people other than `but`: the
    /// asks answered, per mille, each person's count weighing by the
    /// occasions it rests on now; `None` with no such occasion.
    pub(super) fn asks_alike(&self, but: Option<BodyId>, at: At) -> Option<i64> {
        self.asks_alike_shown(but, None, at)
    }

    /// The same of its asks of those it saw in the state `shown` when
    /// it asked (`None`: of all its asks): what it lived alike of an ask
    /// made of one seen in that state.
    pub(super) fn asks_alike_shown(
        &self,
        but: Option<BodyId>,
        shown: Option<Shown>,
        at: At,
    ) -> Option<i64> {
        self.asks_alike_counted(but, shown, at)
            .map(|(rate, _)| rate)
    }

    /// The same, with the occasions it rests on now (thousandths), all
    /// the people together.
    pub(super) fn asks_alike_counted(
        &self,
        but: Option<BodyId>,
        shown: Option<Shown>,
        at: At,
    ) -> Option<(i64, u64)> {
        let (mut sum, mut all) = (0i128, 0i128);
        for who in self.asked_people() {
            if Some(who) == but {
                continue;
            }
            let (answered, occasions) = self.answers_shown(who, shown, at);
            sum += i128::from(answered) * i128::from(occasions);
            all += i128::from(occasions);
        }
        if all == 0 {
            return None;
        }
        Some((i64::try_from(sum / all).ok()?, u64::try_from(all).ok()?))
    }
}

/// The askers and their main partner, for the measures: those holding an
/// act with someone; of them, those whose partner of the most acts
/// stands above a person never asked, as the weighing reads it and as
/// the half read it before.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Partners {
    /// The minds holding an act with someone.
    pub askers: u64,
    /// Their main partner above a stranger, as the weighing reads it.
    pub above_now: u64,
    /// The same, the doubt read at the half (D66 before 30 December
    /// 2026).
    pub above_half: u64,
}

impl super::Brains {
    /// The shadow's counters since the start, the dead's with the
    /// living's (a measure).
    #[must_use]
    pub fn alike_tally(&self) -> Tally {
        let mut all = self.alike_gone.clone();
        for mind in self.minds.values() {
            all.add(&mind.alike);
        }
        all
    }

    /// Each asker's main partner against a stranger, now (a measure).
    #[must_use]
    pub fn alike_partners(&self, world: &World, rules: &Content) -> Partners {
        let day = At::of(world, rules);
        let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
        let need = i64::from(each_side.max(1)) * 1000;
        let mut out = Partners::default();
        for mind in self.minds.values() {
            let main = mind
                .pages
                .asked_people()
                .map(|who| (mind.pages.acts_with(who).count(), who))
                .filter(|&(acts, _)| acts > 0)
                .max_by_key(|&(acts, who)| (acts, std::cmp::Reverse(who)));
            let Some((_, main)) = main else {
                continue;
            };
            out.askers += 1;
            let stranger = mind.pages.asks_alike(None, day).unwrap_or(HALF);
            if super::desire::chance(rules, mind, (main, None), day) > stranger {
                out.above_now += 1;
            }
            let (answered, occasions) = mind.pages.answers_of(main, day);
            let held = i64::try_from(occasions).unwrap_or(i64::MAX).min(need);
            if (answered * held + HALF * (need - held)) / need > HALF {
                out.above_half += 1;
            }
        }
        out
    }
}
