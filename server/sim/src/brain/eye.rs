//! The eye on the walk (the attention lot, block 4, 17 December 2026; the
//! project lead: « quand on a un objectif, on le voit en ligne droite
//! dessus… est-ce que ça veut dire que du coup on ne réfléchit plus du
//! tout ?… on traverse le feu… On voit une source d'eau, on ne la remarque
//! pas parce qu'elle n'est pas dans notre objectif »).
//!
//! **The eyes look as the body walks.** Each tile it steps on, what it
//! sees burning (the fires' last list, [`World::burning_lately`]: flames
//! within its sight, embers within their glow); each chunk it enters, the
//! water and the food lying in its sight, and the trees and plants bearing
//! when they could change its walk ([`reads_plants`], [`super::look_timed`]). The reach of each is
//! the eye's own law already (D53, the far sight of lot 2), no distance of
//! this lot. What it sees is kept in its memory as at any look.
//!
//! **What is new wakes a thought only when it could change what it
//! weighs** (Sokolov 1963: what does not match the brain's model of the
//! world draws the orienting reflex, what matches it no longer does; Folk,
//! Remington and Johnston 1992: what bears on a goal or a need of the
//! moment draws the eye unbidden). Its model is what it holds: its memory,
//! its last weighing ([`shadow::Glance`]) and the walk it set off on. The
//! test is a pure read of them, no weighing, no thought:
//! - **an answer to a need** its walk is not for (a water as it gathers):
//!   its bound now ([`shadow::bound`], what it relieves less the straight
//!   walk) against the bound that need's best answer had at its last
//!   thought, by what that answer lacked to win then (the glance's law,
//!   [`shadow::Glance::seen_wakes`]); one new to its memory only (23
//!   December 2026: before, a water or a food it knew counted as its walk
//!   to it melted, and an answer it had weighed a thought before, a tile
//!   nearer, was news whenever it had lacked next to nothing: a body
//!   walked a night long between its bed and the water three tiles from
//!   it, 1,104 times, arrived at the water it went to drink at and
//!   weighing again for the food of its hearth seen a tile nearer);
//! - **an answer to the need its walk is for**: one new to its memory
//!   that beats the one it walks to by the measure its choice counts (the
//!   answers it knew were weighed when it chose): a water walking to drink
//!   by its bound; food lying walking to eat or gather, a place bearing
//!   looking for food, by what a trip there is worth at most against its
//!   cost, the search worth the choice's zero line (`food_rough`,
//!   `place_rough`; never the bound of a meal to the full) (a place
//!   chosen to gather is kept while it holds, the light brain's lot 3: no
//!   other place seen could change it);
//! - **a danger on its way**: a tile it sees burning, not weighed by its
//!   walk nor met before on it, on its way ahead, when its walk prices a
//!   step there (`heed`, its fear of the burn). The least way round can
//!   cost nothing, so any price could change its way;
//! - **the place it walks to**, open as it knew it, seen spent or closed,
//!   or barred by what its map keeps;
//! - **the person it walks to** (24 December 2026, [`person_ahead`]):
//!   seen within its reach, its walk is over where it stands, on its way
//!   as at its last tile. It is no news: its walk's end, read as any
//!   arrival, and what it holds reads the person again with no weighing.
//!   (Before, a walk to a person looked at nothing on its way: two
//!   walking to each other passed each other and stood, each where the
//!   other had been, a night long.)
//!
//! The one weighing decides at the thought: drink on the way, go round,
//! walk on. One not thirsty, or who never learnt the burn, does not think:
//! it may be wrong and get burnt. A person seen that its walk is not for
//! has no worth in the weighing yet, and wakes nothing.
//!
//! It replaces three readings of one case each: the world's own look at
//! what burns ahead (#591, `World::see_burning_ahead`, fire only, the way
//! weighed again without the mind), the finds of a search for food (the
//! brain's `look_on`, food only) and the place seen closed at a map-walk's
//! elbow (the `going` module's leg).

use std::collections::BTreeSet;

use super::shadow::{self, Kind, Piece};
use super::{
    Doing, Mind, PlaceKey, Why, carried_kj, food_rough, place_centre, place_of, place_open,
    place_rough, place_side, plant_sight_at, sight_at, within,
};
use crate::content::Content;
use crate::{Body, BodyId, ChunkPos, ItemId, Pos, World, map};

/// The eye on its walk: the tile and the chunk it last looked from, and
/// the burning tiles it met on this walk (its walk did not weigh them;
/// met once, they are no longer new to it).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Eye {
    tile: Option<Pos>,
    chunk: Option<ChunkPos>,
    fires: BTreeSet<Pos>,
}

impl Eye {
    /// Its walk weighed anew: what it met burning is its walk's now.
    pub(super) fn walk_weighed(&mut self) {
        self.fires.clear();
    }

    /// Not walking: the next walk looks from its first step.
    pub(super) fn rest(&mut self) {
        self.tile = None;
        self.chunk = None;
        self.fires.clear();
    }

    /// It stands on `tile`: whether it is a new tile, and a new chunk.
    pub(super) fn step(&mut self, tile: Pos) -> (bool, bool) {
        if self.tile == Some(tile) {
            return (false, false);
        }
        self.tile = Some(tile);
        let chunk = tile.chunk();
        let new_chunk = self.chunk != Some(chunk);
        self.chunk = Some(chunk);
        (true, new_chunk)
    }
}

/// What it knew in its sight before it looked: the chunks of its waters,
/// the food it saw lying, the places it knew bearing.
pub(super) struct Known {
    water: Vec<ChunkPos>,
    food: Vec<ItemId>,
    places: Vec<PlaceKey>,
    /// The place it walks to, open as it knew it.
    open: bool,
}

/// Whether its eye reads the trees and plants on its walk from `here`:
/// only when what they bear could change its walk, looking for food, or
/// the place it walks to to gather within their sight (seen spent); read
/// for nothing else, they cost a look ten times its water.
pub(super) fn reads_plants(world: &World, rules: &Content, here: Pos, mind: &Mind) -> bool {
    match mind.doing {
        Doing::Exploring(Why::Hunger) => true,
        Doing::ToPlace(key) => {
            let (at, reach) = (
                place_centre(key, place_side(rules)),
                plant_sight_at(world, rules, here),
            );
            (at.x - here.x).abs() <= reach && (at.y - here.y).abs() <= reach
        }
        _ => false,
    }
}

/// What it knows in its sight from `here`, before it looks.
pub(super) fn known(world: &World, rules: &Content, here: Pos, mind: &Mind) -> Known {
    let sight = sight_at(world, rules, here);
    let near = |p: Pos, reach: i32| (p.x - here.x).abs() <= reach && (p.y - here.y).abs() <= reach;
    let water = mind
        .water
        .iter()
        .filter(|(_, w)| near(w.stand, sight))
        .map(|(c, _)| *c)
        .collect();
    let food = mind
        .food
        .iter()
        .filter(|(_, (p, _))| near(*p, sight))
        .map(|(i, _)| *i)
        .collect();
    let side = place_side(rules);
    let open = match mind.doing {
        Doing::ToPlace(key) => place_open(world, rules, mind, (key, side, here)),
        _ => true,
    };
    let places = if mind.doing == Doing::Exploring(Why::Hunger) {
        let reach = plant_sight_at(world, rules, here);
        mind.places
            .iter()
            .filter(|(k, p)| {
                near(place_centre(**k, side), reach) && p.bearing(&mind.seasons).is_some()
            })
            .map(|(k, _)| *k)
            .collect()
    } else {
        Vec::new()
    };
    Known {
        water,
        food,
        places,
        open,
    }
}

/// Whether what it sees from where it stands, `before` what it knew in its
/// sight, could change what it weighs: an answer to a need new to what it
/// knew, or the place it walks to closed (the module's law: what is new
/// wakes, in every branch). A pure read.
pub(super) fn wakes(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
    before: &Known,
) -> bool {
    let here = body.pos();
    let side = place_side(rules);
    if let Doing::ToPlace(key) = mind.doing
        && before.open
        && !place_open(world, rules, mind, (key, side, here))
    {
        return true;
    }
    let sight = sight_at(world, rules, here);
    let near = |p: Pos, reach: i32| (p.x - here.x).abs() <= reach && (p.y - here.y).abs() <= reach;
    let carried = carried_kj(world, rules, id);
    let bound = |piece: Piece| shadow::bound((world, rules), body, mind, &piece, carried);
    // Thirst: the waters in its sight it can walk to.
    let waters = mind
        .water
        .iter()
        .filter(|(_, w)| near(w.stand, sight) && !mind.barred(world, rules, (here, w.stand)));
    let drink = |at: Pos| bound(Piece::at(Kind::Drink, at, 0));
    if let Doing::ToDrink(to) = mind.doing {
        let walked = drink(to.stand);
        if waters
            .filter(|(c, _)| !before.water.contains(c))
            .any(|(_, w)| drink(w.stand) > walked)
        {
            return true;
        }
    } else if let Some(best) = waters
        .filter(|(c, _)| !before.water.contains(c))
        .map(|(_, w)| drink(w.stand))
        .max()
        && mind.need_glance.seen_wakes(0, best)
    {
        return true;
    }
    // Hunger: the food lying in its sight; on a walk for food, the places
    // bearing it sees new. Judged on a walk for food by what the choice
    // itself counts (the attention lot's fix, 17 December 2026: one
    // measure, shared with the choice): a food or a place by what a trip
    // there is worth at most against the trip's cost ([`food_rough`],
    // [`place_rough`]), the search by the choice's zero line.
    let lying = mind.food.iter().filter(|(_, (p, _))| near(*p, sight));
    let food = |at: Pos, kj: u64| food_rough(mind, (here, sight), (at, kj)).0;
    let place = |key: PlaceKey| {
        mind.places
            .get(&key)
            .filter(|p| !p.closed_now(&mind.seasons))
            .and_then(|p| place_rough(mind, here, (key, p), side))
            .map_or(0, |r| r.bound)
    };
    let walked = match mind.doing {
        Doing::ToEat(item, at) => Some(mind.food.get(&item).map_or(0, |&(_, kj)| food(at, kj))),
        Doing::ToGather(aim) => Some(place(place_of(aim.at.tile(), side))),
        Doing::ToPlace(key) => Some(place(key)),
        Doing::Exploring(Why::Hunger) => Some(0),
        _ => None,
    };
    match walked {
        Some(walked) => {
            let walked = walked.max(0);
            let reach = plant_sight_at(world, rules, here);
            lying
                .filter(|(i, _)| !before.food.contains(i))
                .any(|(_, &(p, kj))| food(p, kj) > walked)
                || mind
                    .places
                    .keys()
                    .filter(|k| {
                        mind.doing == Doing::Exploring(Why::Hunger)
                            && !before.places.contains(k)
                            && near(place_centre(**k, side), reach)
                    })
                    .any(|&k| place(k) > walked)
        }
        // Not walking for food: by the weighing's own measure of food
        // remembered (its rival, [`shadow::bound`]), against its last
        // answer (the glance).
        None => lying
            .filter(|(i, _)| !before.food.contains(i))
            .map(|(_, (p, _))| bound(Piece::at(Kind::Eat, *p, u64::MAX)))
            .max()
            .is_some_and(|best| mind.need_glance.seen_wakes(1, best)),
    }
}

/// What answers a need in its hands now: (water, food it has room to
/// eat). Read at each weighing and at each act's end ([`at_hand`]).
pub(super) fn in_hands(world: &World, rules: &Content, (id, body): (BodyId, &Body)) -> [bool; 2] {
    [
        !world.water_carried(id, rules).is_empty(),
        !body.condition().full(&rules.needs) && super::carried_food(world, rules, id).is_some(),
    ]
}

/// Whether an answer to a need come to its hands could change what it
/// weighs (weigh on news, 23 December 2026): the module's law for what it
/// sees, read for what it holds. A need it feels, an answer in its hands:
/// one it did not hold when it weighed, or one whose bound now beats its
/// last answer's by what that lacked ([`shadow::Glance::at_hand_wakes`]).
/// A pure read.
pub(super) fn at_hand(
    world: &World,
    rules: &Content,
    (id, body): (BodyId, &Body),
    mind: &Mind,
) -> bool {
    let here = body.pos();
    let c = body.condition();
    let carried = carried_kj(world, rules, id);
    let holds = in_hands(world, rules, (id, body));
    let felt = [c.thirst.points() > 0, c.felt_hunger(&rules.needs).felt()];
    // Food come to its hands is its body's (the outing as lived, 26
    // December 2026, [`super::at_hand`]): eaten with no thought when its
    // hunger is open, it changes no weighing. Before, it woke a thought
    // that offered the meal.
    let piece = Piece::at(Kind::Drink, here, 0);
    holds[0] && felt[0] && {
        let bound = shadow::bound((world, rules), body, mind, &piece, carried);
        mind.need_glance.at_hand_wakes(0, bound, !mind.in_hands[0])
    }
}

/// Whether, from the tile it stands on, it sees burning on its way ahead
/// a tile its walk did not weigh and it has not met before on it, its
/// walk pricing such a step (its fear of the burn, `heed`): a danger that
/// could change its way (the module's law). What it meets is kept: met
/// once, it is no longer new on this walk. Read first from the fires'
/// last list, within the widest any body sees; looked at afresh only when
/// one such tile lies ahead ([`World::burning_tiles_seen`]).
pub(super) fn danger_ahead(world: &World, rules: &Content, body: &Body, mind: &mut Mind) -> bool {
    let Some(law) = rules.burning.as_ref() else {
        return false;
    };
    if body.heed() == 0 {
        return false;
    }
    let all = world.burning_lately();
    if all.is_empty() {
        return false;
    }
    let tile = body.pos();
    let sight = i32::try_from(world.sight_tiles_at(tile, rules)).unwrap_or(i32::MAX);
    let glow = i32::try_from(law.light.ember_seen_tiles).unwrap_or(i32::MAX);
    let weighed = body.burning_weighed();
    let met = &mind.eye.fires;
    let (west, east) = (
        all.partition_point(|&(p, _)| p.x < tile.x.saturating_sub(sight)),
        all.partition_point(|&(p, _)| p.x <= tile.x.saturating_add(sight)),
    );
    let new: Vec<Pos> = all[west..east.max(west)]
        .iter()
        .filter(|&&(p, flames)| {
            let reach = if flames { sight } else { glow };
            (p.x - tile.x).abs() <= reach
                && (p.y - tile.y).abs() <= reach
                && !weighed.contains(&p)
                && !met.contains(&p)
        })
        .map(|&(p, _)| p)
        .collect();
    if new.is_empty() || !on_way(body, &new) {
        return false;
    }
    // It looks: what it sees burning now, new to it, on its way ahead.
    let seen: Vec<Pos> = world
        .burning_tiles_seen(tile, rules)
        .into_iter()
        .filter(|p| !weighed.contains(p) && !met.contains(p))
        .collect();
    if seen.is_empty() || !on_way(body, &seen) {
        return false;
    }
    mind.eye.fires.extend(seen);
    true
}

/// Whether, from the tile it stands on, it sees the person its walk goes
/// to (the module's law) within its reach: its walk's end. The same
/// sight as the thought that set it off ([`sight_at`]); a person out of
/// its sight, or one it walks to no more, is nothing to its eye. Where
/// that person is seen to have moved is read at its walk's end, as
/// before. A pure read.
pub(super) fn person_ahead(world: &World, rules: &Content, body: &Body, mind: &Mind) -> bool {
    let Doing::ToEmbrace(who) = mind.doing else {
        return false;
    };
    let here = body.pos();
    world
        .body(who)
        .filter(|b| b.condition().vitality.points() > 0)
        .map(Body::pos)
        .is_some_and(|at| within(at, here, sight_at(world, rules, here)) && within(at, here, 1))
}

/// Whether one of `tiles` lies on the body's way ahead: its route's legs
/// walked tile by tile, only where one of them lies within a leg's bounds.
fn on_way(body: &Body, tiles: &[Pos]) -> bool {
    std::iter::once(body.at())
        .chain(body.route())
        .zip(body.route())
        .any(|(a, b)| {
            let (a_t, b_t) = (a.tile(), b.tile());
            let near: Vec<Pos> = tiles
                .iter()
                .copied()
                .filter(|t| {
                    (a_t.x.min(b_t.x) - 1..=a_t.x.max(b_t.x) + 1).contains(&t.x)
                        && (a_t.y.min(b_t.y) - 1..=a_t.y.max(b_t.y) + 1).contains(&t.y)
                })
                .collect();
            !near.is_empty() && !map::line_clear(a, b, |p| !near.contains(&p))
        })
}
