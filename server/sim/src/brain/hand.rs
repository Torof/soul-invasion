//! The body's hand at its mouth (D83, 27 December 2026; the study
//! `content/ai-reserve/review/plan/cerveau/commencer-un-repas-2026-12-27.md`).
//!
//! The project lead: « on en profite pour manger, parce qu'on a faim… la
//! nourriture, c'est pas des choix » (21 December 2026); « J'ai faim, je
//! mange… Un cerveau humain, il ne fait pas 12 000 calculs sur chaque
//! bouchée » (23 December 2026).
//!
//! **A law of the body, for everyone, at every hour**: a body that is
//! hungry ([`crate::Condition::hungry`]) and whose stomach has room eats
//! the food under its hand, and goes on until its body says enough
//! ([`crate::Condition::can_eat`], as a meal always ended). Under its
//! hand: what it carries, a heap it laid and food it knows lying within
//! the reach the world gives the act of eating (the next tile). No
//! weighing, no walk, no hour, no kin, no number of ours. Its hands at a
//! handful or a gesture, it eats all the same: the mouth is not the
//! hands, for every act of the hands (amended 30 December 2026, the
//! outing as lived; the project lead: « on mange en cueillant et on
//! ramène les surplus »; before, the mouthful waited for the handful's
//! end, the world stopping the work at any other act, D57).
//!
//! **The same law for its thirst** (amended 30 December 2026, the outing
//! as lived; the project lead, 23 December 2026: « le corps, lui, il a
//! ses signaux… les mêmes lois, qu'on peut écrire »): a signal of its
//! body open and its answer within its hand's reach, the body takes it.
//! Its thirst felt ([`crate::Condition::thirst_felt`]) and water on the
//! tile it stands on or one beside it (the reach the world gives the act
//! of drinking), it drinks its fill ([`drinks`]). Water farther is a
//! walk, and a walk is its head's (D84's wake). Before, the drink at the
//! bank it stood on was a rival of the weighing.
//!
//! **The one restraint** (the belonging's law 3, D82): of food it
//! believes another's, its hand is held back while what it believes the
//! mouthful takes from its owner ([`heap::against`]) outweighs the hunger
//! its body says, both in millionths of its day of need.
//!
//! Before, a meal within reach began only as a rival of the weighing
//! (three offers of [`super::rank`]), priced by its pressing hunger, under
//! ten points most of the day: a hungry body sat an arm from food (seed
//! 829, 96 journées: 414 hungry hours within 1 m).

use super::{Mind, carried_food, heap, pooling, water_by};
use crate::content::Content;
use crate::{Body, BodyId, ItemId, Pos, World};

/// What the hand of a body takes this turn with no thought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Taken {
    /// A drink of the water at its hand, there.
    Drink(Pos),
    /// A mouthful of this food.
    Eat(ItemId),
}

/// The water `body` drinks now with no thought (the module's law for its
/// thirst): its thirst felt, awake, the water within its hand's reach.
pub(super) fn drinks(world: &World, rules: &Content, body: &Body) -> Option<Pos> {
    let c = body.condition();
    if c.asleep || c.thirst_felt(&rules.needs) == 0 {
        return None;
    }
    water_by(world.map(), body.pos())
}

/// Where the food its hand takes is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum From {
    /// A heap it laid: whether it is not the world's first to spoil of
    /// those at its hand (a measure).
    Heap(bool),
    /// What it carries.
    Carried,
    /// Food it knows lying at its hand.
    Lying,
}

/// Whether the body of `mind` is at a mouthful: hungry with room in its
/// stomach, or at a meal begun and not yet sated; and a mouthful would
/// bring it something (what its fat misses is not all in its gut yet).
/// Whatever its hands are at: the mouth is not the hands (amended 30
/// December 2026; before, at a handful or a gesture, the mouthful waited
/// for its end).
pub(super) fn open(rules: &Content, body: &Body, mind: &Mind) -> bool {
    let c = body.condition();
    let needs = &rules.needs;
    let held = if needs.gut_kj_per_hour > 0 {
        c.gut_j
    } else {
        0
    };
    !c.asleep
        && c.lack_j() > held
        && if mind.at_meal {
            c.can_eat(needs)
        } else {
            c.hungry(needs) && !c.full(needs)
        }
}

/// What the hand of `body`, at a mouthful ([`open`]), takes to its mouth
/// (the module's law), in the order its meals always had: a heap it
/// laid, what it carries, food lying. A pure read.
pub(super) fn takes(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
) -> Option<(ItemId, From)> {
    let here = body.pos();
    let let_be = |item: &ItemId| !mind.hand_refused.contains(item);
    if let Some((item, not_the_worlds)) =
        pooling::heap_at_hand(world, rules, here, mind).filter(|(item, _)| let_be(item))
    {
        return Some((item, From::Heap(not_the_worlds)));
    }
    if let Some(item) = carried_food(world, rules, id).filter(let_be) {
        return Some((item, From::Carried));
    }
    // Its hunger as its body says it, and the mouthful it would take:
    // millionths of its day of need, kilojoules.
    let c = body.condition();
    let need = c.need_j_per_day(&rules.needs).max(1);
    let room = c.room_j(&rules.needs);
    let hunger = i64::try_from(room * 1_000_000 / need).unwrap_or(i64::MAX);
    mind.food
        .iter()
        .filter(|(item, (pos, _))| {
            (pos.x - here.x).abs() <= 1
                && (pos.y - here.y).abs() <= 1
                && let_be(item)
                && !mind.barred_seeing(world, rules, (here, *pos))
        })
        .filter(|&(&item, &(_, kj))| {
            heap::against(world, rules, (body, mind), item, kj.min(room / 1000)) <= hunger
        })
        .map(|(&item, &(pos, _))| (super::far(pos, here), item))
        .min()
        .map(|(_, item)| (item, From::Lying))
}
