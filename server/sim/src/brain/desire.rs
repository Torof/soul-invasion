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
//! way, standing there. A person with whom it never lived the act is as
//! likely as not to give it (D66's doubt of what was never lived); one
//! with whom it did, held sure.
//!
//! **In the one weighing** ([`super::shadow::Kind::Embrace`]): the walk
//! to the person, then the act's minutes by the person, worth the desire
//! it calms at the content's price (`desire.worth_permille`, réglé). The
//! answer is the other's own weighing: yes is the same order, no is going
//! on with what it held. **A refusal has no rule**: the objective held its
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

use super::circle::Kinship;
use super::page::{Cause, Need};
use super::rank::Step;
use super::shadow::{self, Piece, Rival};
use super::{Brains, Mind, Pos, sight_at, within};
use crate::{Body, BodyId, Content, Event, World};

/// What a mind holds of its desire between two thoughts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Held {
    /// The act for two its last weighing was offered: the piece.
    pub(super) offered: Option<Piece>,
    /// The act for two it went for or waits at, as it was offered.
    pub(super) held: Option<Piece>,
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
}

/// What the act for two with `who` standing at `at` is to `mind` now: its
/// piece, worth the desire of its body it would calm (`felt`, per mille).
fn piece(rules: &Content, mind: &Mind, (who, at): (BodyId, Pos), felt: u32) -> Option<Piece> {
    let desire = rules.needs.desire.as_ref()?;
    let gain = i64::from(desire.worth_permille) * i64::from(felt);
    // Never lived with that person: as likely as not (D66).
    let lived = mind.pages.good_of(who, Need::Desire) > 0;
    let doubt = if lived { 0 } else { 100 };
    Some(Piece::embrace(at, who, u64::from(desire.act_minutes), gain).doubted(doubt))
}

/// The act for two the body `id` at `here` is offered now, if a person
/// wakes its desire: the best by its bound of those in its sight, the one
/// who turned to it, and the one its memory gives first.
pub(super) fn offer(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    carried: u64,
) -> Option<(i64, Rival)> {
    let felt = world.desire_permille(rules, body);
    if felt == 0 {
        return None;
    }
    let sight = sight_at(world, rules, here);
    let mut best: Option<(i64, Piece)> = None;
    let mut weigh = |p: Piece| {
        let b = shadow::bound((world, rules), body, mind, &p, carried);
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
        if let Some(p) = piece(rules, mind, (other.id(), other.pos()), felt) {
            weigh(p);
        }
    }
    // The one its memory gives first, where it last saw it.
    if !in_sight
        && let Some(who) = mind.pages.first_of(Need::Desire)
        && !marked(mind, who)
        && let Some(seen) = mind.own.iter().find(|c| c.who == who).and_then(|c| c.seen)
        && !within(seen.at, here, sight)
        && let Some(p) = piece(rules, mind, (who, seen.at), felt)
    {
        weigh(p);
    }
    best.filter(|(b, _)| *b > 0).map(|(b, piece)| {
        (
            b,
            Rival {
                step: Step::Embrace,
                piece,
            },
        )
    })
}

impl Brains {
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
                        let _ = body;
                        mind.wake(super::Wake::Other);
                    }
                }
                Event::Embraced {
                    body, with, calmed, ..
                } => {
                    for (who, other, felt) in [(body, with, calmed.0), (with, body, calmed.1)] {
                        let Some(mind) = self.minds.get_mut(&who) else {
                            continue;
                        };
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
