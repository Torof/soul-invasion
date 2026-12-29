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
//! it calms at the content's price (`desire.worth_permille`, réglé). The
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
//! **What is seen is not doubted; a fact seen holds until something seen
//! changes it** (29 December 2026, « toward whom »; the project lead, 22
//! December 2026: « un fait vérifié est un fait avéré »). Both ways:
//! one seen turned to it has answered, its act priced at no chance and
//! no wait ([`Shown::turned`]); and a refusal seen is a fact, not one
//! more count: while it sees the one who did not answer as it stood then
//! ([`Shown`]: where, walking, lying, at work, its hands at a deed, whom
//! it is turned to; what a body shows, nothing of its thoughts), the act
//! with that person is no offer; anything of it seen changed, or that
//! one no longer seen where it stood, the count is read again
//! ([`look`]). No timer, no number.
//!
//! **What the act's minutes by a person answer of the lack carried**
//! (D79, the same day): the minutes of the act are minutes by that
//! person, a share of a night (the act's minutes over the night's, as
//! D85 reads a part of an hour); what is received answers the lack
//! carried in the share it gives of what was expected
//! ([`super::presence::by`]), added to the desire calmed, at the same
//! chance; the act made, the level falls by what was priced
//! ([`super::presence::lived_by`]). One it expects nothing of answers
//! nothing; one who carries no lack has none answered.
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

/// What a body shows of what it is at, to one who sees it: nothing of
/// its thoughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shown {
    at: Pos,
    /// Walking, lying, at work, its hands at a deed.
    at_what: [bool; 4],
    turned: Option<BodyId>,
}

impl Shown {
    fn of(body: &Body) -> Self {
        Shown {
            at: body.pos(),
            at_what: [
                body.is_walking(),
                body.is_lying(),
                body.work().is_some(),
                body.making().is_some(),
            ],
            turned: body.turned_to(),
        }
    }
}

/// What a mind holds of its desire between two thoughts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Held {
    /// The act for two its last weighing was offered: the piece.
    pub(super) offered: Option<Piece>,
    /// The act for two it went for or waits at, as it was offered.
    pub(super) kept: Option<Piece>,
    /// The person it turned to and waits for, its ask not yet ended.
    pub(super) asked: Option<BodyId>,
    /// Those it saw not answer it, each as it stood then: a fact seen,
    /// held until something seen changes it ([`look`]).
    refused: Vec<(BodyId, Shown)>,
}

/// The share of a night the act's minutes are, per mille: the content's
/// minutes over the night's of the season.
fn night_share(world: &World, rules: &Content) -> i64 {
    let Some(desire) = rules.needs.desire.as_ref() else {
        return 0;
    };
    let from = u64::from(rules.needs.night_from_percent.get(world.time().season)).min(99);
    let night = 1_440 * (100 - from) / 100;
    i64::try_from(u64::from(desire.act_minutes) * 1000 / night.max(1))
        .unwrap_or(1000)
        .min(1000)
}

/// What it sees now of those it saw not answer it: one seen as it stood
/// then, or whose place then is out of its sight, is still held not to
/// answer; anything else seen (it moved, it is at something else, it
/// turned to someone, it is no longer there) ends the fact.
pub(super) fn look(world: &World, rules: &Content, here: Pos, mind: &mut Mind) {
    if mind.embrace.refused.is_empty() {
        return;
    }
    let sight = sight_at(world, rules, here);
    mind.embrace.refused.retain(|&(who, then)| {
        match world.body(who).filter(|b| within(b.pos(), here, sight)) {
            Some(b) => Shown::of(b) == then,
            None => world.body(who).is_some() && !within(then.at, here, sight),
        }
    });
}

/// The chance, per mille, that `who` answers `mind`'s ask: what its count
/// of that person says (asks answered over asks made), as far as the
/// count is not short; the short of it as likely as not (D66: a side
/// under `each_side` occasions is doubted by what it lacks).
pub(super) fn chance(rules: &Content, mind: &Mind, who: BodyId, day: At) -> i64 {
    let (answered, occasions) = mind.pages.answers_of(who, day);
    let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
    let need = i64::from(each_side.max(1)) * 1000;
    let held = i64::try_from(occasions).unwrap_or(i64::MAX).min(need);
    (answered * held + 500 * (need - held)) / need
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
/// piece, worth the desire of its body it would calm (`felt`, per mille).
/// `turned`: that person is seen turned to it. `by`: what the act's
/// minutes by that person answer of the lack it carries.
fn piece(
    rules: &Content,
    mind: &Mind,
    (who, at): (BodyId, Pos),
    (felt, day): (u32, At),
    (turned, by): (bool, i64),
) -> Option<Piece> {
    let desire = rules.needs.desire.as_ref()?;
    // At the chance that person answers, by what was lived with it; one
    // seen turned to it has answered.
    let chance = if turned {
        1000
    } else {
        chance(rules, mind, who, day)
    };
    let calmed = i64::from(desire.worth_permille) * i64::from(felt);
    let gain = calmed.saturating_add(by.saturating_mul(1000)) * chance / 1000;
    let piece = Piece::embrace(at, who, u64::from(desire.act_minutes), gain);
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
    let share = night_share(world, rules);
    let by = |who: BodyId| super::presence::by(world, rules, (body, mind), who, share);
    let refused = |who: BodyId| mind.embrace.refused.iter().any(|&(w, _)| w == who);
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
        // One it saw not answer and sees as it stood then: the answer
        // is known.
        if refused(other.id()) {
            continue;
        }
        let turned = other.turned_to() == Some(id) && within(other.pos(), here, 1);
        let seen = (turned, by(other.id()));
        if let Some(p) = piece(rules, mind, (other.id(), other.pos()), felt, seen) {
            weigh(p);
        }
    }
    // The one its memory gives first, where it last saw it and still
    // believes it (D79 amended: not a place it since saw empty of it).
    if !in_sight
        && let Some(who) = mind.pages.first_of(Need::Desire)
        && !marked(mind, who)
        && !refused(who)
        && let Some(seen) = mind
            .own
            .iter()
            .find(|c| c.who == who)
            .and_then(Close::last_seen)
        && !within(seen.at, here, sight)
        && let Some(p) = piece(rules, mind, (who, seen.at), felt, (false, by(who)))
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
            let shown = world.body(of).map(Shown::of);
            if let Some(mind) = self.minds.get_mut(&asker) {
                left(mind, None, day);
                // The refusal seen: a fact, as that one stood.
                mind.embrace.refused.retain(|&(w, _)| w != of);
                mind.embrace.refused.extend(shown.map(|s| (of, s)));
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
                    body, with, calmed, ..
                } => {
                    let day = At::of(world, rules);
                    let share = night_share(world, rules);
                    for (who, other, felt) in [(body, with, calmed.0), (with, body, calmed.1)] {
                        let Some(mind) = self.minds.get_mut(&who) else {
                            continue;
                        };
                        // Asked and answered: one success; an ask it had
                        // made of anyone else ended unanswered.
                        left(mind, Some(other), day);
                        mind.pages.asked(other, true, day);
                        mind.pages.act(other, world.today());
                        let gain = i64::from(desire.worth_permille) * i64::from(felt);
                        mind.pages.moved(
                            Need::Desire,
                            gain,
                            &[Cause::Seen(other)],
                            &mut self.pages_tally,
                        );
                        // The act's minutes were minutes by that person:
                        // the lack it carries is answered by them.
                        if let Some(b) = world.body(who) {
                            super::presence::lived_by(world, rules, (b, mind), other, share);
                        }
                        mind.embrace = Held {
                            refused: std::mem::take(&mut mind.embrace.refused),
                            ..Held::default()
                        };
                        mind.embrace.refused.retain(|&(w, _)| w != other);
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

    /// What is seen is not doubted; a fact seen holds until something
    /// seen changes it. One seen turned to it has answered: its act is
    /// priced whole, whatever its count of that one says. One it saw not
    /// answer, seen as it stood then, is no offer; seen otherwise, it is
    /// one again.
    #[test]
    fn one_seen_turned_to_it_has_answered_and_a_refusal_seen_holds_until_what_is_seen_changes() {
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
        // A refusal seen: while she is seen as she stood, no offer.
        mind.pages = super::super::page::Pages::default();
        let shown = Shown::of(world.body(her).unwrap());
        mind.embrace.refused.push((
            her,
            Shown {
                turned: None,
                ..shown
            },
        ));
        assert_eq!(offered(&world, &mind), None, "the answer is known");
        // What it sees of her changed (she is turned to it): read again.
        look(&world, &rules, here, &mut mind);
        assert_eq!(mind.embrace.refused.len(), 0);
        assert!(offered(&world, &mind).is_some());
        // Seen as she stood then: the fact holds.
        mind.embrace.refused.push((her, shown));
        look(&world, &rules, here, &mut mind);
        assert_eq!(mind.embrace.refused.len(), 1);
        // No longer where she stood, a place in its sight: it ends.
        mind.embrace.refused[0].0 = BodyId(99);
        look(&world, &rules, here, &mut mind);
        assert_eq!(mind.embrace.refused.len(), 0);
    }
}
