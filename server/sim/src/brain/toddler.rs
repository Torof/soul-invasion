//! A small child keeps to its carer (D47, amended 1 December 2026; the
//! project lead: "a two-year-old does not fend for itself").
//!
//! Measured before: weaned at dawn, a child of two had no hearth that day
//! (an infant never lay in a circle, D58), so it gathered its store alone
//! like a grown body; thirsty, it knew no water (it had only ever been
//! nursed, D60's memory is written by drinking), walked on and looked,
//! lost its mother and died of thirst two journées later, some 150 tiles
//! from its camp.
//!
//! **The rule.** An infant is carried until it is weaned (D47). Weaned,
//! a child younger than the content's `ages.keeps_to_carer_years` keeps
//! to the one who carried it last (its mother, or the woman who took it
//! up an orphan; its mother for a child of the start, never carried in
//! the world): it walks behind her when it sees her walk, walks to her
//! when it sees her farther, stands by her when she stands and lies down
//! by her at night. It never gathers, looks for food nor walks to water
//! alone: thirsty, it drinks at the water it stands at, and **at the
//! water with her it drinks**, thirsty or not, as a child drinks when its
//! mother drinks. It learns its water so: D60's memory, written by the
//! drink.
//!
//! **No telepathy.** It reads its carer only within its own sight
//! (asleep or awake: she lies there). Out of it, it walks to where it saw
//! her last; there, still not seeing her, it is lost, and lives as a
//! child its hearth feeds: no gathering, home by its way, thirst as
//! D60's. **Its carer dead, it keeps to nobody**: no one takes it up by
//! rule, an orphan's fate, as hard as it is.

use super::objective::Means;
use super::{
    Decision, Doing, Glance, HOME_TILES, Mind, PARCHED, Turn, Why, sight_at, water_by, within,
};
use crate::content::Content;
use crate::map::Pos;
use crate::{Body, BodyId, FOLLOW_TILES, Intention, World};

/// The one `body` keeps to, alive: weaned and younger than the content's
/// `ages.keeps_to_carer_years`, the last who carried it, or its mother
/// when nobody did. `None`: grown enough, or an orphan.
pub(super) fn carer(world: &World, rules: &Content, body: &Body, mind: &Mind) -> Option<BodyId> {
    if !rules.needs.ages.keeps_to_carer(world.age_milli(body)) {
        return None;
    }
    let carer = mind.kept.carer.or(body.mother())?;
    world
        .body(carer)
        .filter(|b| b.condition().vitality.points() > 0)
        .map(Body::id)
}

/// Whether its carer `her` is seen from `here`: within its sight, on her
/// own feet, asleep or awake.
fn seen(world: &World, rules: &Content, her: &Body, here: Pos) -> bool {
    her.carried_by().is_none() && within(her.pos(), here, sight_at(world.map(), rules, here))
}

/// Whether `body` keeps to a carer it sees now: then it bears its thirst
/// by her rather than walk to water alone ([`turn`] drinks with her;
/// parched, it walks to water in its sight).
pub(super) fn with_carer(world: &World, rules: &Content, body: &Body, mind: &Mind) -> bool {
    carer(world, rules, body, mind)
        .and_then(|c| world.body(c))
        .is_some_and(|her| seen(world, rules, her, body.pos()))
}

/// What a small child keeps of its carer (D47, amended 1 December 2026).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Kept {
    /// The last who carried it, read at nightfall while it was carried.
    pub(super) carer: Option<BodyId>,
    /// Where it last saw its carer, while it keeps to her.
    pub(super) seen: Option<Pos>,
}

/// A walk of a small child to its carer, or to where it saw her.
fn step(mind: &mut Mind, intention: Intention) -> Turn {
    mind.slot.say(Means::ByCarer);
    Turn::Decide(Some(Decision {
        intention,
        why: Why::Carer,
    }))
}

/// A small child at its turn, after its thirst's and its hunger's own
/// gestures (eating what it holds or is given at its hearth): at the
/// water, it drinks; it walks behind its carer, to her, or to where it saw
/// her last; by her, it stands, or lies down at night. [`Turn::Go`]: it
/// keeps to nobody, or is lost, and the cascade goes on.
pub(super) fn turn(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
    night: bool,
) -> Turn {
    let Some(her) = carer(world, rules, body, mind).and_then(|c| world.body(c)) else {
        mind.kept.seen = None;
        if matches!(mind.doing, Doing::ToCarer(_)) {
            mind.doing = Doing::Nothing;
        }
        return Turn::Go;
    };
    if seen(world, rules, her, here) {
        by_her((world, rules), (id, body, here), mind, her, night)
    } else {
        lost(id, body, here, mind, her.id())
    }
}

/// Its carer out of its sight: it walks to where it saw her last, once;
/// there, or stopped short, it is lost ([`Turn::Go`]).
fn lost(id: BodyId, body: &Body, here: Pos, mind: &mut Mind, carer: BodyId) -> Turn {
    let last = mind.kept.seen.filter(|at| !within(*at, here, HOME_TILES));
    let walking = mind.doing == Doing::ToCarer(carer);
    match last {
        Some(at) if !(walking && mind.stopped) => {
            if walking && body.is_walking() {
                return Turn::Decide(None);
            }
            mind.doing = Doing::ToCarer(carer);
            step(
                mind,
                Intention::MoveTo {
                    body: id,
                    target: at,
                },
            )
        }
        _ => {
            mind.kept.seen = None;
            if matches!(mind.doing, Doing::ToCarer(_)) {
                mind.doing = Doing::Nothing;
            }
            Turn::Go
        }
    }
}

/// Its carer in its sight: at the water with her it drinks, thirsty or
/// not, as she does; parched, it walks to water in its sight; she
/// standing at the water, it goes to her side; it
/// walks behind her when she walks (near, her way
/// whole; farther, to her), walks to her when she stands farther, and
/// by her stands, or lies down at night.
fn by_her(
    (world, rules): (&World, &Content),
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
    her: &Body,
    night: bool,
) -> Turn {
    let (carer, there) = (her.id(), her.pos());
    let c = body.condition();
    mind.kept.seen = Some(there);
    if c.thirst.points() > 0
        && let Some(water) = water_by(world.map(), here)
    {
        mind.doing = Doing::Nothing;
        mind.slot.say(Means::DrinkHere);
        return Turn::Decide(Some(Decision {
            intention: Intention::Drink {
                body: id,
                at: water,
            },
            why: Why::Thirst,
        }));
    }
    // Parched, water in its sight: it walks there, a reflex, as anyone
    // (the water her own way passes by, or a spring she does not need).
    if c.thirst.points() >= PARCHED {
        let sight = sight_at(world.map(), rules, here);
        let seen_water = mind
            .water
            .values()
            .filter(|p| within(p.stand, here, sight) && within(p.water, here, sight))
            .min_by_key(|p| (super::far(p.stand, here), p.stand.y, p.stand.x))
            .copied();
        if let Some(place) = seen_water {
            mind.doing = Doing::ToDrink(place);
            mind.slot.say(Means::ToSeenWater);
            return Turn::Decide(Some(Decision {
                intention: Intention::MoveTo {
                    body: id,
                    target: place.stand,
                },
                why: Why::Thirst,
            }));
        }
    }
    // She stands at the water: it goes to her side, and drinks there
    // with her.
    if c.thirst.points() > 0
        && !her.is_walking()
        && water_by(world.map(), there).is_some()
        && !within(there, here, 1)
    {
        mind.doing = Doing::ToCarer(carer);
        return step(
            mind,
            Intention::MoveTo {
                body: id,
                target: there,
            },
        );
    }
    if her.is_walking() && !her.condition().asleep {
        mind.glance = Some(Glance::Carer(carer));
        if mind.doing == Doing::ToCarer(carer) && body.is_walking() && !mind.stopped {
            return Turn::Decide(None);
        }
        mind.doing = Doing::ToCarer(carer);
        return step(
            mind,
            Intention::Follow {
                body: id,
                leader: carer,
                target: there,
            },
        );
    }
    if !within(there, here, FOLLOW_TILES) {
        mind.doing = Doing::ToCarer(carer);
        return step(
            mind,
            Intention::MoveTo {
                body: id,
                target: there,
            },
        );
    }
    mind.doing = Doing::Nothing;
    if night && !c.asleep {
        mind.slot.say(Means::Sleep);
        return Turn::Decide(Some(Decision {
            intention: Intention::Sleep { body: id },
            why: Why::Night,
        }));
    }
    mind.glance = Some(Glance::Carer(carer));
    if body.is_walking() {
        // Its walk would take it past her: it stops by her.
        return step(
            mind,
            Intention::MoveTo {
                body: id,
                target: here,
            },
        );
    }
    mind.slot.say(Means::ByCarer);
    Turn::Decide(None)
}

/// A small child by its carer, between two thoughts
/// ([`Glance::Carer`]): whether it should think again: she is gone or out
/// of its sight; she walks and it stands; it stands and she is farther
/// than [`FOLLOW_TILES`]; she stopped while it walks on near her; she
/// stands at the water and it does not; or the night came and she lies
/// asleep by it, awake.
pub(super) fn carer_calls(world: &World, rules: &Content, me: &Body, carer: BodyId) -> bool {
    let here = me.pos();
    world.body(carer).is_none_or(|her| {
        let walking = me.is_walking();
        let asleep = her.condition().asleep;
        let near = within(her.pos(), here, FOLLOW_TILES);
        !seen(world, rules, her, here)
            || her.condition().vitality.points() == 0
            || (her.is_walking() && !asleep && !walking)
            || (!walking && !near)
            || (walking && near && !her.is_walking())
            || (!walking
                && !her.is_walking()
                && me.condition().thirst.points() > 0
                && water_by(world.map(), her.pos()).is_some()
                && water_by(world.map(), here).is_none())
            || (!walking && asleep && !me.condition().asleep && world.is_night(rules) && near)
    })
}

impl super::Brains {
    /// Read at nightfall and at dawn: each infant's carrier is its carer,
    /// kept once it is weaned; and each carer's small children who keep
    /// to it ([`super::pooling::Reserves::kept`]), for it to see hungry by
    /// it wherever they slept.
    pub(super) fn note_carers(&mut self, world: &World, rules: &Content) {
        for (&carrier, infants) in &self.carried {
            for infant in infants {
                if let Some(mind) = self.minds.get_mut(infant) {
                    mind.kept.carer = Some(carrier);
                }
            }
        }
        self.reserves.kept.clear();
        for (&id, mind) in &self.minds {
            if let Some(c) = world
                .body(id)
                .and_then(|body| carer(world, rules, body, mind))
            {
                self.reserves.kept.entry(c).or_default().push(id);
            }
        }
    }
}
