//! What a body takes with no thought (the outing as lived, 26 December
//! 2026; the model `content/ai-reserve/review/plan/cerveau/modele-la-sortie-2026-12-25.md`,
//! its body laws C1 and C3; the project lead: « J'ai faim, je mange… Un
//! cerveau humain, il ne fait pas 12 000 calculs sur chaque bouchée »,
//! « on mange en cueillant et on ramène les surplus », « le corps, lui, il
//! a ses signaux… les mêmes lois, qu'on peut écrire »).
//!
//! **The law.** A signal of its body open and its answer at hand, the body
//! takes it until the signal closes. Its conditions are states of its body
//! and a contact, nothing else: no place, no hour, no aim, no case.
//!
//! - **Its hunger**: the body's two signals (weighing step 4, 23 December
//!   2026): its hunger opens a meal ([`crate::Condition::hungry`]) and its
//!   satiety closes it ([`crate::Condition::can_eat`]: its hunger met or
//!   its stomach full); between the two the meal is on, pinch after pinch
//!   of what its hands pick. It holds from the starved to the obese, since
//!   it is the satiety that closes: a thin body is less sated by the same
//!   meal.
//! - **Its thirst**: felt ([`crate::Condition::thirst_felt`]), it drinks
//!   its fill.
//! - **At hand** is the world's own reach of the hand, as it exists
//!   ([`crate::World::eat`], [`crate::World::drink`]): what it carries, the
//!   tile it stands on and those beside it. No figure of ours; a step
//!   more is a walk, and a walk is its head's.
//! - **The mouth does not stop the hands** ([`crate::World::apply`]):
//!   eating does not wait for a gathering to end.
//!
//! Read at every turn before any thought and whatever its body is about;
//! what it takes wakes no thought. It lives beside the head because it
//! reads what the head keeps: the PROVISIONAL rule of the project, kept
//! exactly as it is, a body neither takes nor eats food it saw another lay
//! ([`super::whose`]: such food is no food lying about for it).
//!
//! **A written piece still there, named, not this lot's**: of several
//! things at hand, the order is D58's, as its meal read it before: a heap
//! it laid, the one it believes spoils first; then what it carries, what
//! spoils first; then the food lying at its feet, the nearest.
//!
//! Before: every meal began by winning the weighing (17,721 meals on seed
//! 611 × 96, all of them), a mouthful stopped the hands, a gathering for
//! its store ate nothing, and a hungry body could stand with its arms
//! full of food.

use super::{Decision, Doing, Mind, Why, carried_food, far, pooling, water_by};
use crate::content::Content;
use crate::{Body, BodyId, Intention, ItemId, Pos, World};

/// What `id`'s body takes now with no thought, if anything: a drink of
/// the water at hand, or a mouthful of the food at hand.
pub(super) fn takes(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
) -> Option<Decision> {
    let c = body.condition();
    let needs = &rules.needs;
    // Asleep it feels neither; one still nursed feeds at the breast.
    if c.asleep || world.is_infant(body, rules) {
        return None;
    }
    let here = body.pos();
    if c.thirst_felt(needs) > 0
        && let Some(at) = water_by(world.map(), here)
    {
        if matches!(mind.doing, Doing::ToDrink(_)) {
            // What it walked for, its body did.
            mind.doing = Doing::Nothing;
        }
        return Some(Decision {
            intention: Intention::Drink { body: id, at },
            why: Why::Thirst,
        });
    }
    if !c.can_eat(needs) {
        mind.meal = false;
        return None;
    }
    mind.meal |= c.hungry(needs);
    if !mind.meal {
        return None;
    }
    let item = pooling::heap_at_hand(world, rules, here, mind)
        .or_else(|| carried_food(world, rules, id))
        .or_else(|| lying(world, rules, here, mind))?;
    if matches!(mind.doing, Doing::ToEat(..) | Doing::ToHeap(_)) {
        mind.doing = Doing::Nothing;
    }
    Some(Decision {
        intention: Intention::Eat { body: id, item },
        why: Why::Hunger,
    })
}

/// The food lying within its hand's reach from `here`, as its eye kept it
/// (never a thing it saw another lay, nor spoiled): the nearest.
fn lying(world: &World, rules: &Content, here: Pos, mind: &Mind) -> Option<ItemId> {
    mind.food
        .iter()
        .filter(|(_, (pos, _))| (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1)
        .filter(|&(&item, &(pos, _))| {
            world.item(item).and_then(crate::Item::pos) == Some(pos)
                && !world.is_spoiled(item, rules)
                && !mind.whose.another_s(item)
                && !mind.barred_seeing(world, rules, (here, pos))
        })
        .map(|(&item, &(pos, _))| (far(pos, here), item))
        .min()
        .map(|(_, item)| item)
}
