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
//! asks it made of it that it saw answered, on its page
//! ([`super::page::Page::answers`], the body's own counted belief,
//! [`super::soi::Known`], worn as it is). A refusal seen (the one asked
//! going on with its own in the asker's sight) is one disappointment; an
//! act, one success; **an ask left without an answer the asker could
//! perceive is no occasion at all** (D66 amended 30 December 2026: only
//! what the other showed is counted). A short count is doubted as
//! D66's short counts are (under `each_side` occasions, the content's),
//! and what is doubted is believed from what it lived alike (D66 amended
//! 30 December 2026, [`super::alike`]): a person never asked, and one
//! whose count has worn away, by its asks of the other people; as likely
//! as not only for one who has asked nobody else. **Each ask is counted
//! with what the asker saw that person doing when it turned to it**
//! ([`super::page::Shown`]; D66 amended 30 December 2026, the coherence
//! of an ask), and the chance of asking one in its sight is the person's
//! reading (its asks of that person, whatever it showed) corrected by the
//! moment's (its asks of everyone seen in that state against all its
//! asks; D66 amended 30 December 2026, the person and the moment read
//! together). No threshold, no count of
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
//! Nothing is told at the fire: the head holds no counted belief of its
//! own desire in this lot, and no news of the act.

use super::circle::{Close, Kinship};
use super::page::{Cause, Need, Shown};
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
    /// What it saw that person doing when it turned to it.
    pub(super) shown: Option<Shown>,
}

/// The chance, per mille, that `who` answers `mind`'s ask, seen in the
/// state `shown`: **an ask succeeds if the person is willing and the
/// moment lends itself, and the head reads each of the two from what it
/// lived** (D66 amended 30 December 2026, the person and the moment read
/// together).
///
/// - **The person**: what that person answered to its asks, whatever the
///   state it saw it in (asks answered over asks made), as far as the
///   count is not short; the short of it by what it lived alike, its asks
///   of the other people ([`super::page::Pages::asks_alike`]), as likely
///   as not with none (D66: a side under `each_side` occasions is doubted
///   by what it lacks).
/// - **The moment**: what an ask made of one seen in that state is worth
///   against an ask made at an ordinary moment: its lived rate over
///   everyone it asked seen in that state
///   ([`super::page::Pages::asks_alike_shown`]), set against its lived
///   rate over all its asks.
///
/// The chance is the person's reading corrected by the moment's (the
/// ratio of its two rates), within 0..1000. **The moment's count is
/// doubted when short as the person's is**: under `each_side` occasions
/// in that state, what it lacks is believed from all its asks, so a state
/// lived once corrects little and a state lived much corrects fully. A
/// state it asked nobody in corrects nothing, and one it does not see (`None`) shows nothing: the
/// person's reading alone. No state is named good or bad here: each
/// head's counts say it.
pub(super) fn chance(
    rules: &Content,
    mind: &Mind,
    (who, shown): (BodyId, Option<Shown>),
    day: At,
) -> i64 {
    let (answered, occasions) = mind.pages.answers_of(who, day);
    let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
    let need = i64::from(each_side.max(1)) * 1000;
    let held = i64::try_from(occasions).unwrap_or(i64::MAX).min(need);
    let alike = mind.pages.asks_alike(Some(who), day);
    let person = (answered * held + alike.unwrap_or(super::alike::HALF) * (need - held)) / need;
    // The moment: its asks of those seen in that state, against all its
    // asks. The count of the state is doubted as the person's is: its
    // short side is believed from all its asks, the ordinary moment, and
    // then corrects nothing. With every ask refused there is no ratio to
    // read, and the person's reading already says it.
    let moment = shown
        .and_then(|s| mind.pages.asks_alike_counted(None, Some(s), day))
        .zip(mind.pages.asks_alike(None, day))
        .filter(|&(_, all)| all > 0);
    match moment {
        Some(((in_state, occasions), all)) => {
            let held = i64::try_from(occasions).unwrap_or(i64::MAX).min(need);
            let in_state = (in_state * held + all * (need - held)) / need;
            (person * in_state / all).clamp(0, 1000)
        }
        None => person,
    }
}

/// `mind`'s ask ended without the act (it waits turned to that person no
/// more) and without an answer it saw: nothing is counted of that person.
pub(super) fn settle(mind: &mut Mind) {
    if let Some(who) = mind.embrace.asked
        && mind.doing != super::Doing::Embracing(who)
    {
        left(mind, None);
    }
}

/// `mind` turns to `to` (or, `None`, to nobody): the ask it had made
/// ends there. **Left without an answer it perceived, it teaches nothing
/// of that person** (D66 amended 30 December 2026): the one asked slept,
/// did not perceive it, was not seen answering, or the asker itself
/// went to something else first. Only what the other showed is counted:
/// the act ([`Brains::note_embraces`]) and the refusal seen
/// ([`refused`]).
pub(super) fn left(mind: &mut Mind, to: Option<(BodyId, Option<Shown>)>) {
    mind.embrace.asked = to.map(|(who, _)| who);
    mind.embrace.shown = to.and_then(|(_, shown)| shown);
}

/// What `mind` saw `who` doing when it turned to it, its ask of that
/// person not ended.
fn shown_at_ask(mind: &Mind, who: BodyId) -> Option<Shown> {
    mind.embrace
        .shown
        .filter(|_| mind.embrace.asked == Some(who))
}

/// `mind` saw `who`, asked, go on with its own: the answer it showed,
/// one disappointment in what it expects of that person, counted with
/// the state it saw it in when it asked, and the ask ends.
pub(super) fn refused(mind: &mut Mind, who: BodyId, day: At) {
    let shown = shown_at_ask(mind, who);
    super::alike::ask_ends(mind, who, shown, false, day);
    mind.pages.asked(who, shown, false, day);
    left(mind, None);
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
fn piece(
    rules: &Content,
    mind: &Mind,
    (who, shown, at): (BodyId, Option<Shown>, Pos),
    (felt, day): (u32, At),
) -> Option<Piece> {
    let desire = rules.needs.desire.as_ref()?;
    // At the chance that person answers: what was lived of it, corrected
    // by what was lived of asking one seen in that state.
    let gain =
        i64::from(desire.worth_permille) * i64::from(felt) * chance(rules, mind, (who, shown), day)
            / 1000;
    Some(Piece::embrace(at, who, u64::from(desire.act_minutes), gain))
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
        if let Some(p) = piece(
            rules,
            mind,
            (other.id(), Some(Shown::of(other)), other.pos()),
            felt,
        ) {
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
        && let Some(p) = piece(rules, mind, (who, None, seen.at), felt)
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
                refused(mind, of, day);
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
                    for (who, other, felt) in [(body, with, calmed.0), (with, body, calmed.1)] {
                        let Some(mind) = self.minds.get_mut(&who) else {
                            continue;
                        };
                        // Asked and answered: one success; an ask it had
                        // made of anyone else ended with no answer seen.
                        // Counted with what it saw that one doing when
                        // it turned to it.
                        let shown = shown_at_ask(mind, other);
                        left(mind, Some((other, shown)));
                        super::alike::ask_ends(mind, other, shown, true, day);
                        mind.pages.asked(other, shown, true, day);
                        mind.pages.act(other, world.today());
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
    /// likely as not; each refusal seen lowers it, an act raises
    /// it, each its share of all; and a count left to wear goes back to
    /// as likely as not, as every memory does.
    #[test]
    fn what_a_person_is_expected_to_give_falls_by_disappointments_and_rises_by_successes() {
        let rules = Content::sample();
        let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
        let (who, day, season) = (BodyId(7), 10, 16);
        let mut mind = Mind::new(Pos::new(0, 0));
        let chance = |mind: &Mind, today: u32| {
            super::chance(&rules, mind, (who, None), At::on((today, season), 0))
        };
        assert_eq!(chance(&mind, day), 500, "never asked");
        let mut last = 500;
        for _ in 0..each_side {
            mind.embrace.asked = Some(who);
            refused(&mut mind, who, At::on((day, season), 0));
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
        mind.pages.asked(who, None, true, At::on((day, season), 0));
        assert!(chance(&mind, day) > 0);
        // What it doubts, it believes from what it lived alike: its asks
        // of the other people; as likely as not with none.
        let (new, at) = (BodyId(9), At::on((day, season), 0));
        let mut other = Mind::new(Pos::new(0, 0));
        assert_eq!(
            super::chance(&rules, &other, (new, None), at),
            500,
            "no other ask"
        );
        other.pages.asked(BodyId(7), None, true, at);
        for _ in 0..3 {
            other.pages.asked(BodyId(8), None, false, at);
        }
        assert_eq!(other.pages.asks_alike(Some(new), at), Some(250));
        assert_eq!(
            super::chance(&rules, &other, (new, None), at),
            250,
            "one in four"
        );
        assert_eq!(other.pages.asks_alike(Some(BodyId(8)), at), Some(1000));
        // Still turned to that person: the ask has not ended.
        mind.embrace.asked = Some(who);
        mind.doing = super::super::Doing::Embracing(who);
        let before = chance(&mind, day);
        settle(&mut mind);
        assert_eq!(mind.embrace.asked, Some(who));
        assert_eq!(chance(&mind, day), before);
    }

    /// Only what the other showed is counted: an ask left without an
    /// answer seen (the asker went to something else, or turned to
    /// another) teaches nothing of that person; a refusal seen does.
    #[test]
    fn an_ask_left_without_an_answer_seen_teaches_nothing_of_that_person() {
        let rules = Content::sample();
        let (who, at) = (BodyId(7), At::on((10, 16), 0));
        let mut mind = Mind::new(Pos::new(0, 0));
        for to in [None, Some(BodyId(8)), None] {
            mind.embrace.asked = Some(who);
            mind.doing = super::super::Doing::Nothing;
            settle(&mut mind);
            assert!(mind.embrace.asked.is_none());
            mind.embrace.asked = Some(who);
            left(&mut mind, to.map(|w| (w, None)));
            assert_eq!(mind.embrace.asked, to);
        }
        mind.embrace.asked = None;
        assert_eq!(mind.pages.answers_of(who, at), (0, 0), "no occasion");
        assert_eq!(super::chance(&rules, &mind, (who, None), at), 500);
        assert_eq!(mind.alike.asks_new, 0);
        mind.embrace.asked = Some(who);
        refused(&mut mind, who, at);
        assert!(mind.pages.answers_of(who, at).1 > 0, "a refusal seen");
        assert!(super::chance(&rules, &mind, (who, None), at) < 500);
        assert_eq!(mind.alike.asks_new, 1);
    }

    /// What an ask will bring is expected from what was lived when one
    /// seen in that state was asked: the same person, asked gathering
    /// and asked standing there, with different answers, is given
    /// different chances; a state it asked nobody in is as likely as not;
    /// and a person never asked in a state is believed from the others it
    /// asked in that state.
    #[test]
    fn an_ask_is_weighed_by_what_was_lived_of_those_seen_in_that_state() {
        let rules = Content::sample();
        let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
        let (who, at) = (BodyId(7), At::on((10, 16), 0));
        let mut mind = Mind::new(Pos::new(0, 0));
        let chance = |mind: &Mind, who, shown| super::chance(&rules, mind, (who, Some(shown)), at);
        for _ in 0..each_side {
            left(&mut mind, Some((who, Some(Shown::Gathering))));
            refused(&mut mind, who, at);
            assert!(mind.embrace.shown.is_none());
            mind.pages.asked(who, Some(Shown::Still), true, at);
        }
        assert_eq!(chance(&mind, who, Shown::Gathering), 0);
        assert_eq!(chance(&mind, who, Shown::Still), 1000);
        assert_eq!(
            mind.alike.asks_shown[Shown::Gathering as usize],
            (u64::from(each_side), 0)
        );
        // Nothing lived in that state with anyone: as likely as not.
        assert_eq!(chance(&mind, who, Shown::Walking), 500);
        assert_eq!(chance(&mind, BodyId(9), Shown::Walking), 500);
        // One never asked: what it lived of the others seen in that state.
        assert_eq!(chance(&mind, BodyId(9), Shown::Gathering), 0);
        assert_eq!(chance(&mind, BodyId(9), Shown::Still), 1000);
        // Not seen, it shows nothing: all its asks of that person.
        assert_eq!(super::chance(&rules, &mind, (who, None), at), 500);
    }
    /// The person and the moment are read together: in the same state,
    /// the partner who answers stands above one never asked; the same
    /// person stands higher seen at rest than seen gathering; and a state
    /// it asked nobody in leaves the person's reading alone.
    #[test]
    fn an_ask_reads_the_person_and_the_moment_together() {
        let rules = Content::sample();
        let (partner, other, new) = (BodyId(7), BodyId(8), BodyId(9));
        let at = At::on((10, 16), 0);
        let mut mind = Mind::new(Pos::new(0, 0));
        let chance = |mind: &Mind, who, shown| super::chance(&rules, mind, (who, shown), at);
        // The partner: yes at rest, the one ask made of it gathering
        // refused. Another: mostly no, with one yes in each state.
        for _ in 0..5 {
            mind.pages.asked(partner, Some(Shown::Still), true, at);
        }
        mind.pages.asked(partner, Some(Shown::Gathering), false, at);
        for (shown, yes) in [
            (Shown::Still, true),
            (Shown::Still, false),
            (Shown::Still, false),
            (Shown::Gathering, true),
            (Shown::Gathering, false),
        ] {
            mind.pages.asked(other, Some(shown), yes, at);
        }
        let person = chance(&mind, partner, None);
        let (gathering, still) = (Some(Shown::Gathering), Some(Shown::Still));
        // Same state: the partner above one never asked, above the other.
        for state in [gathering, still] {
            assert!(chance(&mind, partner, state) > chance(&mind, new, state));
            assert!(chance(&mind, partner, state) > chance(&mind, other, state));
        }
        // Same person: at rest above gathering, the reading of the
        // person between the two.
        for who in [partner, other, new] {
            let unseen = chance(&mind, who, None);
            assert!(chance(&mind, who, still) > unseen);
            assert!(chance(&mind, who, gathering) < unseen);
        }
        assert!(chance(&mind, partner, gathering) > 0, "it is still her");
        // Nothing lived in that state: the person's reading alone.
        assert_eq!(chance(&mind, partner, Some(Shown::Walking)), person);
        assert!(chance(&mind, partner, still) <= 1000);
        // A state with one refusal lived: a short count, doubted; it
        // lowers the partner's chance and does not send it to 0.
        mind.pages.asked(other, Some(Shown::Lying), false, at);
        let (lying, unseen) = (
            chance(&mind, partner, Some(Shown::Lying)),
            chance(&mind, partner, None),
        );
        assert!(lying > unseen / 2 && lying < unseen, "{lying} of {unseen}");
    }
}
