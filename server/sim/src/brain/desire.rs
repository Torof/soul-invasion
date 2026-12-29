//! The desire a person wakes, and the act for two asked and answered (the
//! appreciation's lot 4a, 24 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/appreciation-etude-globale-2026-12-24.md`,
//! « Lot 4 : point d'arrêt »; the world's side: [`crate::desire`]).
//!
//! **Who wakes it, with no review of anyone.** Its body's signal
//! ([`crate::World::desire_permille`]) names nobody; a person does, by
//! two doors, the thirst's own:
//!
//! 1. **one in its sight** whom its body's filters let through
//!    ([`wakes`]): of a sex its body is woken by (its trait), grown (seen),
//!    awake, and not one it grew up with: not its parent, its child, nor
//!    one it saw newborn in its own parent's arms (the first cue of
//!    Lieberman, Tooby and Cosmides 2007, as its notebook already keeps
//!    kin; simplified, said: a kinship only told is read alike, and the
//!    second cue, the years lived under one roof as a child, comes with
//!    lot 7). Those in its sight are weighed as the foods in its sight
//!    are: the best by its bound;
//! 2. **the one its memory gives first**, out of its sight: the person
//!    with whom that desire was calmed before, the most (the good of
//!    that need on its page, written by the door of lot 2 and by nothing
//!    else), where it last saw it. One who never lived the act remembers
//!    nobody, and nothing is born until someone passes.
//!
//! One who turned to it ([`Event::EmbraceAsked`]) is weighed the same
//! way, standing there.
//!
//! **What a person is expected to give is a counted belief like every
//! other** (the project lead, 22 December 2026: « à chaque fois qu'il y a
//! une déception, l'espoir baisse… un succès le fait monter », « un fait
//! vérifié est un fait avéré »): the asks that person answered over the
//! asks it made of it, on its page ([`super::page::Page::answers`], the
//! body's own counted belief, [`super::soi::Known`], worn as it is). An
//! ask left unanswered, its wait ended by anything but the act, is one
//! disappointment; an act, one success. A short count is doubted as
//! D66's short counts are (under `each_side` occasions, the content's),
//! and what is doubted is as likely as not: so is a person never asked,
//! and one whose refusals have worn away. No threshold, no count of
//! refusals, no term to the wait: the chance prices the piece, and the
//! weighing does the rest.
//!
//! **In the one weighing** ([`super::shadow::Kind::Embrace`]): the walk
//! to the person, then the act's minutes by the person, worth the desire
//! it holds that person's act to calm ([`gives`]) at the content's price
//! (`desire.worth_permille`, réglé). The
//! answer is the other's own weighing: yes is the same order, no is going
//! on with what it held, **and the asker who sees it has its answer in
//! that moment** ([`Brains::see_answers`]: what a person does in one's
//! sight is seen; no timer, no cap on the wait, no price added to it).
//! **A refusal has no rule**: the objective held its
//! expectation ([`super::expect`]), a person is one more holder of it,
//! and what was spent by that person without the act is the least
//! expected of it again, worn as every memory is.
//!
//! **What the act gives** ([`Event::Embraced`]): its desire fell and it
//! saw by whom, a body within its reach: lot 2's door writes it
//! ([`super::page::Pages::moved`]), with nothing added to the door but
//! the need's name and its price.
//!
//! **Toward whom: an offer is worth what was lived of it** (29 December
//! 2026, D73 amended). The world calms a body in the share the other's
//! body is awake too ([`crate::desire`]); a mind sees nothing of the
//! other's body and learns what that person brings by what it received:
//! the share of its own signal each act with that person calmed, one
//! occasion an act, counted on that person's page as its answers are
//! ([`super::page::Page::gives`], [`gives`]: a short count as likely as
//! not). The act with a person is priced at that share of the desire it
//! feels. No couple, no taste, no kind of person is written.
//!
//! **What is seen is not doubted**: one seen turned to it within its
//! reach has answered, its act priced at no chance and no wait (the
//! project lead, 22 December 2026: « un fait vérifié est un fait
//! avéré »).
//!
//! Nothing is told at the fire: the head holds no counted belief of its
//! own desire in this lot, and no news of the act.

use super::circle::{Close, Kinship};
use super::page::{Cause, Need};
use super::rank::Step;
use super::shadow::{self, Piece, Rival};
use super::soi::At;
use super::{Brains, Mind, Pos, sight_at, within};
use crate::{Body, BodyId, Content, Event, World};

/// What a mind holds of its desire between two thoughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Held {
    /// The act for two its last weighing was offered: the piece.
    pub(super) offered: Option<Piece>,
    /// The act for two it went for or waits at, as it was offered.
    pub(super) kept: Option<Piece>,
    /// The person it turned to and waits for, its ask not yet ended.
    pub(super) asked: Option<BodyId>,
}

/// The chance, per mille, that `who` answers `mind`'s ask: what its count
/// of that person says (asks answered over asks made), as far as the
/// count is not short; the short of it as likely as not (D66: a side
/// under `each_side` occasions is doubted by what it lacks).
pub(super) fn chance(rules: &Content, mind: &Mind, who: BodyId, day: At) -> i64 {
    doubted(rules, mind.pages.answers_of(who, day))
}

/// What the act with `who` gives `mind` of what its body signals, per
/// mille: what its count of the acts lived with that person says, read
/// as [`chance`] reads its answers (the short of a count as likely as
/// not). The mind sees nothing of the other's body: it learns what that
/// one brings by what it received.
pub(super) fn gives(rules: &Content, mind: &Mind, who: BodyId, day: At) -> i64 {
    doubted(rules, mind.pages.gives_of(who, day))
}

/// A count of a person read: its value as far as it is not short, the
/// short of it as likely as not (D66).
fn doubted(rules: &Content, (value, occasions): (i64, u64)) -> i64 {
    let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
    let need = i64::from(each_side.max(1)) * 1000;
    let held = i64::try_from(occasions).unwrap_or(i64::MAX).min(need);
    (value * held + 500 * (need - held)) / need
}

/// `mind`'s ask ended without the act (it waits turned to that person no
/// more): one disappointment in what it expects of that person.
pub(super) fn settle(mind: &mut Mind, day: At) {
    if let Some(who) = mind.embrace.asked
        && mind.doing != super::Doing::Embracing(who)
    {
        left(mind, None, day);
    }
}

/// `mind` turns to `to` (or, `None`, to nobody): the ask it had made
/// ends there, unanswered, unless it still waits turned to that same
/// person (one it stopped waiting for, walked after and asks again was
/// not answered the first time).
pub(super) fn left(mind: &mut Mind, to: Option<BodyId>, day: At) {
    if let Some(who) = mind.embrace.asked
        && (to != Some(who) || mind.doing != super::Doing::Embracing(who))
    {
        mind.pages.asked(who, false, day);
    }
    mind.embrace.asked = to;
}

/// Whether `mind` holds `who` as one it grew up with or raised.
fn marked(mind: &Mind, who: BodyId) -> bool {
    mind.known_kin
        .iter()
        .any(|&(k, kinship)| k == who && kinship != Kinship::Spouse)
}

/// Whether `other`, perceived, wakes the desire of `body`: its body's
/// filters, and nothing of its thoughts.
pub(super) fn wakes(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    other: &Body,
) -> bool {
    other.id() != body.id()
        && other.condition().vitality.points() > 0
        && world.is_grown(rules, other)
        && world
            .desire_traits(rules, body)
            .is_some_and(|t| t.toward.wakes(body.sex(), other.sex()))
        && !marked(mind, other.id())
        // PROVISIONAL, named (D73), the project lead, 24 December 2026: a
        // written rule, « pas de lien sexuel entre parents directs »
        // ([`World::direct_kin`]).
        && !world.direct_kin(body.id(), other.id())
}

/// What the act for two with `who` standing at `at` is to `mind` now: its
/// piece, worth what it holds the act with that person to calm of its
/// body's desire (`felt`, per mille). `turned`: that person is seen
/// turned to it.
fn piece(
    rules: &Content,
    mind: &Mind,
    (who, at): (BodyId, Pos),
    (felt, day): (u32, At),
    turned: bool,
) -> Option<Piece> {
    let desire = rules.needs.desire.as_ref()?;
    // At the chance that person answers, by what was lived with it; one
    // seen turned to it has answered.
    let chance = if turned {
        1000
    } else {
        chance(rules, mind, who, day)
    };
    let calmed =
        i64::from(desire.worth_permille) * i64::from(felt) * gives(rules, mind, who, day) / 1000;
    let piece = Piece::embrace(
        at,
        who,
        u64::from(desire.act_minutes),
        calmed * chance / 1000,
    );
    Some(if turned { piece.turned() } else { piece })
}

/// The act for two the body `id` at `here` is offered now, if a person
/// wakes its desire: the best by its bound of those in its sight, the one
/// who turned to it, and the one its memory gives first.
pub(super) fn offer(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
) -> Option<(i64, Rival)> {
    let felt = world.desire_permille(rules, body);
    if felt == 0 {
        return None;
    }
    let sight = sight_at(world, rules, here);
    let felt = (felt, At::of(world, rules));
    let mut best: Option<(i64, Piece)> = None;
    let mut weigh = |p: Piece| {
        let b = shadow::bound((world, rules), body, mind, &p);
        if best.is_none_or(|(bb, _)| b > bb) {
            best = Some((b, p));
        }
    };
    let mut in_sight = false;
    for other in world.bodies_within(here, sight) {
        if other.id() == id || !wakes(world, rules, (body, mind), other) {
            continue;
        }
        // PROVISIONAL, named (D73): nobody asleep is asked. A case of
        // ours; the law is the sleeper's own (woken or not by a
        // neighbour, D70), to take its place.
        if other.condition().asleep {
            continue;
        }
        in_sight |= mind.pages.first_of(Need::Desire) == Some(other.id());
        let turned = other.turned_to() == Some(id) && within(other.pos(), here, 1);
        if let Some(p) = piece(rules, mind, (other.id(), other.pos()), felt, turned) {
            weigh(p);
        }
    }
    // The one its memory gives first, where it last saw it and still
    // believes it (D79 amended: not a place it since saw empty of it).
    if !in_sight
        && let Some(who) = mind.pages.first_of(Need::Desire)
        && !marked(mind, who)
        && let Some(seen) = mind
            .own
            .iter()
            .find(|c| c.who == who)
            .and_then(Close::last_seen)
        && !within(seen.at, here, sight)
        && let Some(p) = piece(rules, mind, (who, seen.at), felt, false)
    {
        weigh(p);
    }
    best.filter(|(b, _)| *b > 0).map(|(b, piece)| {
        (
            b,
            Rival {
                step: Step::Embrace,
                piece,
                then: None,
            },
        )
    })
}

impl Brains {
    /// What a person does in one's sight is seen: the one asked weighed
    /// the ask it perceived ([`Brains::note_embraces`]); the act did not
    /// win there and it goes on with its own, a fact of the world. The
    /// asker who sees it (the asked one in its sight, as every seen
    /// thing) has its answer in that moment: news, the state wanted did
    /// not come. That is its disappointment, written once in what it
    /// expects of that person; it holds the act no more and weighs
    /// again. The asked one's weighing not yet made (the tick's share of
    /// work spent, [`super::tick_share`]), nothing is seen yet and the
    /// wait goes on; the asker not seeing it, likewise, while it waits.
    pub(super) fn see_answers(&mut self, world: &World, rules: &Content) {
        if self.embrace_asks.is_empty() {
            return;
        }
        let day = At::of(world, rules);
        let asks = std::mem::take(&mut self.embrace_asks);
        for (asker, of) in asks {
            let waits = self.minds.get(&asker).is_some_and(|m| {
                m.embrace.asked == Some(of) && m.doing == super::Doing::Embracing(of)
            });
            let Some(answer) = self.minds.get(&of).filter(|_| waits) else {
                continue;
            };
            if answer.due {
                // Not weighed yet.
                self.embrace_asks.push((asker, of));
                continue;
            }
            if answer.doing == super::Doing::Embracing(asker) {
                continue;
            }
            let seen = match (world.body(asker), world.body(of)) {
                (Some(a), Some(o)) => {
                    !a.condition().asleep
                        && within(o.pos(), a.pos(), sight_at(world, rules, a.pos()))
                }
                _ => false,
            };
            if !seen {
                self.embrace_asks.push((asker, of));
                continue;
            }
            if let Some(mind) = self.minds.get_mut(&asker) {
                left(mind, None, day);
                mind.course.unanswered(of);
                mind.embrace.kept = None;
                mind.doing = super::Doing::Nothing;
                mind.wake(super::Wake::Other);
            }
        }
    }

    /// The act for two perceived and felt ([`crate::desire`]): one turned
    /// to wakes the mind it turned to, which weighs its answer; the act
    /// ended, each feels its desire fall and sees by whom: the door of
    /// lot 2 writes it, at the content's price.
    pub(super) fn note_embraces(&mut self, events: &[Event], world: &World, rules: &Content) {
        let Some(desire) = rules.needs.desire.as_ref() else {
            return;
        };
        for e in events {
            match *e {
                Event::EmbraceAsked { body, of } => {
                    let awake = world.body(of).is_some_and(|b| !b.condition().asleep);
                    if awake && let Some(mind) = self.minds.get_mut(&of) {
                        // It perceives who turned to it (`body`, within
                        // its reach, in its sight): it thinks, and that
                        // one is weighed as anyone in its sight.
                        mind.wake(super::Wake::Other);
                        self.embrace_asks.push((body, of));
                    }
                }
                Event::Embraced {
                    body,
                    with,
                    calmed,
                    signal,
                    ..
                } => {
                    let day = At::of(world, rules);
                    for (who, other, felt, own) in [
                        (body, with, calmed.0, signal.0),
                        (with, body, calmed.1, signal.1),
                    ] {
                        let Some(mind) = self.minds.get_mut(&who) else {
                            continue;
                        };
                        // Asked and answered: one success; an ask it had
                        // made of anyone else ended unanswered.
                        left(mind, Some(other), day);
                        mind.pages.asked(other, true, day);
                        mind.pages.act(other, world.today());
                        // What it received of what its body signalled:
                        // what that person brought, as it lived it.
                        if own > 0 {
                            let share = i64::from(felt) * 1000 / i64::from(own);
                            mind.pages.gave(other, share, day);
                        }
                        let gain = i64::from(desire.worth_permille) * i64::from(felt);
                        mind.pages.moved(
                            Need::Desire,
                            gain,
                            &[Cause::Seen(other)],
                            &mut self.pages_tally,
                        );
                        mind.embrace = Held::default();
                        if matches!(
                            mind.doing,
                            super::Doing::ToEmbrace(_) | super::Doing::Embracing(_)
                        ) {
                            mind.doing = super::Doing::Nothing;
                        }
                        mind.wake(super::Wake::Other);
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a person is expected to give, counted: never asked, as
    /// likely as not; each ask left unanswered lowers it, an act raises
    /// it, each its share of all; and a count left to wear goes back to
    /// as likely as not, as every memory does.
    #[test]
    fn what_a_person_is_expected_to_give_falls_by_disappointments_and_rises_by_successes() {
        let rules = Content::sample();
        let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
        let (who, day, season) = (BodyId(7), 10, 16);
        let mut mind = Mind::new(Pos::new(0, 0));
        let chance =
            |mind: &Mind, today: u32| super::chance(&rules, mind, who, At::on((today, season), 0));
        assert_eq!(chance(&mind, day), 500, "never asked");
        let mut last = 500;
        for _ in 0..each_side {
            mind.embrace.asked = Some(who);
            settle(&mut mind, At::on((day, season), 0));
            assert!(mind.embrace.asked.is_none());
            let now = chance(&mind, day);
            assert!(now < last, "a disappointment: {last} -> {now}");
            last = now;
        }
        assert_eq!(last, 0, "a count no longer short, never answered");
        // Left to wear: back toward as likely as not.
        let worn = chance(&mind, day + season);
        assert!(worn > 0 && worn < 500, "{worn}");
        assert!(chance(&mind, day + 20 * season) > worn);
        // A success raises it.
        mind.pages.asked(who, true, At::on((day, season), 0));
        assert!(chance(&mind, day) > 0);
        // Still turned to that person: the ask has not ended.
        mind.embrace.asked = Some(who);
        mind.doing = super::super::Doing::Embracing(who);
        let before = chance(&mind, day);
        settle(&mut mind, At::on((day, season), 0));
        assert_eq!(mind.embrace.asked, Some(who));
        assert_eq!(chance(&mind, day), before);
    }
    /// The case the runs cannot show apart: two in its sight alike in
    /// everything but what was lived. What the act with a person gives is
    /// counted as its answers are: never lived, as likely as not; the
    /// acts lived say the rest, and the one whose acts calmed the most of
    /// what its body signalled is the one its weighing is offered.
    #[test]
    fn of_two_in_sight_the_act_is_offered_with_the_one_whose_acts_gave_the_most() {
        use crate::content::Sex;
        use crate::map::{Map, Terrain};
        use crate::time::Calendar;
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
        let calendar = Calendar::new(1, 2400).unwrap().with_cycle(8, 1).unwrap();
        let mut world = World::empty(calendar, Map::filled(64, 64, Terrain::Grass));
        let per_day = world.calendar().ticks_per_day();
        let year = u64::from(world.calendar().days_per_age_year());
        world.tick.0 = 40 * year * per_day + per_day / 4;
        let here = Pos::new(10, 10);
        let me = world.spawn_body(here);
        let one = world.spawn_body(Pos::new(11, 10));
        let other = world.spawn_body(Pos::new(9, 10));
        world.set_birth(me, 30 * year, Sex::Male);
        world.set_birth(one, 30 * year, Sex::Female);
        world.set_birth(other, 30 * year, Sex::Female);
        let day = At::of(&world, &rules);
        let offered = |mind: &Mind| {
            let body = world.body(me).unwrap();
            offer(&world, &rules, (me, body, here), mind).and_then(|(_, r)| r.piece.who())
        };
        let mut mind = Mind::new(here);
        assert_eq!(gives(&rules, &mind, one, day), 500, "never lived");
        // Both answered as often; the acts with `one` calmed the whole
        // of what its body signalled, those with `other` a fifth.
        let lived = |mind: &mut Mind, whole: BodyId, fifth: BodyId| {
            mind.pages = super::super::page::Pages::default();
            for _ in 0..each_side {
                for (who, share) in [(whole, 1000), (fifth, 200)] {
                    mind.pages.asked(who, true, day);
                    mind.pages.gave(who, share, day);
                }
            }
        };
        lived(&mut mind, one, other);
        assert_eq!(gives(&rules, &mind, one, day), 1000);
        assert_eq!(gives(&rules, &mind, other, day), 200);
        assert_eq!(offered(&mind), Some(one));
        lived(&mut mind, other, one);
        assert_eq!(offered(&mind), Some(other));
    }

    /// What is seen is not doubted: one seen turned to it has answered,
    /// its act priced whole whatever its count of that one's answers.
    #[test]
    fn one_seen_turned_to_it_has_answered() {
        use crate::content::Sex;
        use crate::map::{Map, Terrain};
        use crate::time::Calendar;
        use crate::{Event, Intention};
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let calendar = Calendar::new(1, 2400).unwrap().with_cycle(8, 1).unwrap();
        let mut world = World::empty(calendar, Map::filled(64, 64, Terrain::Grass));
        let per_day = world.calendar().ticks_per_day();
        let year = u64::from(world.calendar().days_per_age_year());
        world.tick.0 = 40 * year * per_day + per_day / 4;
        let (here, beside) = (Pos::new(10, 10), Pos::new(11, 10));
        let me = world.spawn_body(here);
        let her = world.spawn_body(beside);
        world.set_birth(me, 30 * year, Sex::Male);
        world.set_birth(her, 30 * year, Sex::Female);
        let mut mind = Mind::new(here);
        let day = At::of(&world, &rules);
        let offered = |world: &World, mind: &Mind| {
            let body = world.body(me).unwrap();
            offer(world, &rules, (me, body, here), mind).map(|(b, _)| b)
        };
        let doubted = offered(&world, &mind).expect("as likely as not");
        // Never answered, by its count: nothing is expected of her.
        for _ in 0..3 {
            mind.pages.asked(her, false, day);
        }
        assert_eq!(chance(&rules, &mind, her, day), 0);
        assert_eq!(offered(&world, &mind), None);
        // She turns to it: seen, she has answered.
        let mut events = Vec::new();
        world.queue(Intention::Embrace {
            body: her,
            other: me,
        });
        world.step(&rules, &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::EmbraceAsked { .. }))
        );
        let whole = offered(&world, &mind).expect("she is turned to it");
        assert!(whole > doubted, "{whole} {doubted}");
    }
}
