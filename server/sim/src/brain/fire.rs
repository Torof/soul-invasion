//! The fire kept (block 2, lot L3 + B3, 13 December 2026; the project
//! lead, 12 December: « Vas-y, tu peux lancer », each family starting
//! with its fire lit as a kit object, keeping it up to the family; the
//! founders know that a branch laid on embers gives flames again, its
//! worth still learnt). The design:
//! `content/ai-reserve/review/plan/bloc-2/l3-feu-garde-2026-12-13.md`.
//!
//! Two possibilities of the one weighing, never a step of the rank, both
//! valued by one worth: **one branch more at its fire**.
//!
//! - **Its fire** is the fire burning or glowing nearest where it lies at
//!   home, as it sees it (an evident state, nothing whispered); whose it
//!   is, nobody knows yet (« les miens », lot L5).
//! - **The worth of a branch** (`branch_worth`), in per mille of a day
//!   of need: by night, the cold of the hours its fire and the wood it
//!   sees by it do not cover, at most a branch's flames, by the warmth it
//!   felt by flames, priced as the night weighed prices the cold (a point
//!   of the gauge is `1,000 / cold_relief_per_day`); and, the fire in
//!   embers, the chance it dies before the next night without the branch
//!   times what the fire is worth that night, a loss, counted
//!   `moving.loss_percent`. All of it times what its count says a branch
//!   laid changes (D66): while the count shows nothing yet, the effect it
//!   knows (flames come of a branch laid on embers) at its face; shown, the
//!   count's; fallen, nothing.
//! - **Laying a branch** (`tend`): at home, lying down at night or woken
//!   there, or idle by day, against bearing it (worth nothing): a branch in
//!   its arms, or lying within its hands' sight of it or of the fire; the
//!   walk to it and to the fire and the gesture are its cost, the warmth of
//!   its bed left a while a loss.
//! - **Taking that wood** (`gather`): setting off home, a branch within
//!   its hands' sight, or a place it remembers wood at whose detour costs
//!   less than the branch is worth: on the way, the walk is nearly
//!   nothing, so wood comes home by itself.
//!
//! How long a branch flames and a hearth's bed glows, a body knows as it
//! knows the lengths of its days: the world's, off by a factor drawn for
//! it (`learning.starting_spread_permille`), a simplification named:
//! nothing yet makes it learn them.

use super::handwork::{self, Deed, EMBERS, FLAMES, HandTarget};
use super::{
    Decision, HOME_TILES, Mind, News, PlaceKey, Store, World, far, place_centre, place_side,
};
use crate::content::Content;
use crate::hands::Gesture;
use crate::{Body, BodyId, ItemId, Pos, Terrain};

/// The material of the wood a fire is fed with.
const WOOD: &str = "branch";

/// What a body's fire is to it now (an act of [`News::Fire`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireAct {
    /// It set out to lay a branch on its fire.
    Lay,
    /// It set out to take up a branch for its fire.
    Take,
    /// It set off to a place it remembers wood at, on its way home.
    ToWood,
    /// It came home with a branch it took for its fire: its grams, and
    /// how far it carried it, in tiles (a measure only).
    Brought {
        /// The branch's grams.
        grams: u32,
        /// From where it lay to home, in tiles.
        tiles: u32,
    },
    /// It set out to take an ember where something burns (block 2, lot
    /// L4): at its own fire's tile or elsewhere, the fire it burns for
    /// (a measure only), and how far it means to carry it, in tiles.
    Ember {
        /// Taken at the tile of its own fire, still smouldering there.
        own: bool,
        /// The fire the ember burns for (a measure: whose, nobody knows).
        fire: u32,
        /// From where it takes it to where it lays it, in tiles.
        tiles: u32,
    },
    /// It held a branch against its brand, the flames running low.
    Relay,
    /// Its brand laid on wood, its fire burns again where it laid it, so
    /// many tiles from where it took the ember.
    Relit {
        /// From the ember's tile to the hearth, in tiles.
        tiles: u32,
    },
    /// Its errand broken off (thirst, hunger, the night, its choice to go
    /// home, its carer) and dropped, as a gesture broken is ([`drop_errand`]).
    Dropped,
}

/// Taking an ember where something burns and laying it on wood at home
/// (block 2, lot L4): what the mind holds of it while it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ember {
    /// The tile it takes the ember at.
    pub source: Pos,
    /// The branch its fire is to be laid on: lying, or in its arms.
    pub wood: ItemId,
    /// The tile its fire is to burn on.
    pub hearth: Pos,
    /// The brand it holds, once taken.
    pub brand: Option<ItemId>,
    /// The things it laid at its feet to free its hands, taken up again
    /// before it walks on.
    pub down: Vec<ItemId>,
    /// Its fire burns again, or it gave up: only what it laid at its feet
    /// is left to take up.
    pub done: bool,
    /// The laying it is freeing its hands for: what on what.
    pub laying: Option<(ItemId, ItemId)>,
    /// The spent brand it still holds after a relay, let go as it walks
    /// on (never at its feet where it stands).
    pub spent: Option<ItemId>,
    /// Where it last set off from, and how many walks it set off on from
    /// there in a row: a walk that takes it nowhere, given up at the third.
    pub from: Option<(Pos, u8)>,
}

/// What a mind holds of its fire (block 2, lot L3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    /// The branches its hands hold for its fire: not let go while away.
    pub wood: Vec<ItemId>,
    /// Where it took each of them up, for the measure of the wood brought
    /// home (block 2, lot L4): nothing reads it.
    pub taken: Vec<(ItemId, Pos)>,
    /// The warmth it felt by flames lying at home at night, in
    /// thousandths of what it needs; `None` never felt, read as whole: the
    /// effect it knows.
    pub felt: Option<u16>,
    /// Its fire as it last saw it from home: where, whether it burnt, and
    /// how many branches lay by it.
    pub seen: Option<Seen>,
    /// The tile of its fire, held once seen from its bed or home: read
    /// there alone after, never switched to a neighbour's fire.
    pub held: Option<Pos>,
    /// The journée it last set off to a place it remembers wood at: one
    /// detour a journée, the way home's.
    pub detoured: Option<u32>,
    /// The place and journée it last looked for wood lying: once a place
    /// a journée, known to its notebook or not.
    pub looked: Option<(super::PlaceKey, u32)>,
    /// An ember it is taking home (block 2, lot L4).
    pub ember: Option<Ember>,
}

/// Its fire as last seen from home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// The tile it burns on.
    pub at: Pos,
    /// It burnt or glowed when last seen.
    pub alive: bool,
    /// The branches lying by it, not burning.
    pub stack: u16,
}

/// The deed founders know (the project lead, 12 December 2026): a branch
/// laid on a branch in embers gives flames.
pub(super) fn feeding(rules: &Content) -> Option<Deed> {
    let branch = handwork::material_kind(rules, WOOD)?;
    Some(Deed {
        gesture: Gesture::LayOn,
        on: branch | EMBERS,
        with: branch,
    })
}

/// The feeding deed of a laying of `deed`, if it is one: a branch laid on
/// a branch that burns, in flames or embers.
pub(super) fn feeding_of(rules: &Content, deed: Deed) -> Option<Deed> {
    let feed = feeding(rules)?;
    (deed.gesture == Gesture::LayOn
        && deed.with == feed.with
        && deed.on & !(FLAMES | EMBERS) == feed.with
        && deed.on & (FLAMES | EMBERS) != 0)
        .then_some(feed)
}

/// What its count says a branch laid changes, in thousandths (D66): its
/// count fallen, or never known, nothing; shown, the count's; else the
/// effect it knows, whole.
fn effect(rules: &Content, mind: &Mind) -> i64 {
    let Some(feed) = feeding(rules) else {
        return 0;
    };
    let Some(i) = mind.counts.at(feed) else {
        return 0;
    };
    let tally = &mind.counts.held[i].tally;
    let each = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
    let (done, not) = tally.sides();
    let need = u64::from(each) * 100;
    if done >= need && not >= need && !tally.mixed() {
        tally.effect_permille().clamp(0, 1000)
    } else {
        1000
    }
}

/// A length of the fire as `id` knows it: `minutes` of the world's law,
/// off by its own factor for `what`.
fn known_minutes(rules: &Content, seed: u64, id: BodyId, (minutes, what): (u64, u64)) -> u64 {
    minutes * super::starting_permille(rules, seed, id, what) / 1000
}

/// What a branch on its fire gives as `id` knows it, in game minutes: its
/// flames, its own embers, and a hearth bed's glow.
fn branch_minutes(rules: &Content, seed: u64, id: BodyId) -> (u64, u64, u64) {
    let Some(law) = rules.burning.as_ref() else {
        return (0, 0, 0);
    };
    let grams = law.tree.drop_g;
    let flames = crate::burning::minutes_for(law.wood.flame_minutes_per_sqrt_kg, grams);
    let embers = crate::burning::minutes_for(law.wood.ember_minutes_per_sqrt_kg, grams);
    let bed = u64::from(law.wood.bed_hours) * 60;
    (
        known_minutes(rules, seed, id, (flames, 0xF1A3)),
        known_minutes(rules, seed, id, (embers, 0xE3B5)),
        known_minutes(rules, seed, id, (bed, 0xBED0)),
    )
}

/// What burns on `tile` now: a burning thing lying there (one in flames
/// first), whether something flames, and the pieces burning.
fn fire_on(world: &World, tile: Pos) -> Option<(ItemId, bool, u16)> {
    let burning: Vec<(ItemId, bool)> = world
        .items_near(tile, 0)
        .iter()
        .filter_map(|i| world.burning(i.id()).map(|f| (i.id(), f)))
        .collect();
    let &(item, _) = burning.iter().max_by_key(|(_, f)| *f)?;
    let flames = burning.iter().any(|(_, f)| *f);
    let pieces = u16::try_from(burning.len()).unwrap_or(u16::MAX);
    Some((item, flames, pieces))
}

/// Its fire (block 2, lot L3): the one it holds, read on its tile alone,
/// flames or embers; never a neighbour's while it burns. None held at
/// this home yet, or its fire out (block 2, lot L4: a fire out is no
/// fire; before, the dead tile stayed its fire, and with a fire burning a
/// tile off it took an ember from it to light a second one beside it, on
/// the woodpile), the fire burning within its home's reach that it sees
/// nearest its bed (where it lies, else tonight's spot, else its home)
/// becomes its fire, by the same choice. Its tile, a thing burning there,
/// flames, pieces; `None` when nothing burns at home (the gap L4 fills:
/// an ember taken where something burns).
fn my_fire(
    world: &World,
    rules: &Content,
    (here, camp, lying): (Pos, Pos, bool),
    mind: &mut Mind,
) -> Option<(Pos, ItemId, bool, u16)> {
    let home = |p: Pos| (p.x - camp.x).abs() <= HOME_TILES && (p.y - camp.y).abs() <= HOME_TILES;
    let held = if let Some(at) = mind
        .fire
        .held
        .filter(|&p| home(p) && fire_on(world, p).is_some())
    {
        at
    } else {
        let bed = if lying {
            here
        } else {
            mind.bed.spot_at().unwrap_or(camp)
        };
        let at = world
            .burning_seen_from(here, rules)
            .into_iter()
            .map(|g| g.at)
            .filter(|&p| home(p) && fire_on(world, p).is_some())
            .min_by_key(|&p| (far(p, bed), p.y, p.x))?;
        mind.fire.held = Some(at);
        at
    };
    let (item, flames, pieces) = fire_on(world, held)?;
    Some((held, item, flames, pieces))
}

/// Whether something burns on `tile`, a thing lying there.
#[cfg(test)]
pub(super) fn fire_burns_on(world: &World, tile: Pos) -> bool {
    fire_on(world, tile).is_some()
}

/// Branches lying within `near` of `at`, not burning, nearest `from`
/// first: their ids and tiles.
fn wood_lying(world: &World, (at, near, from): (Pos, i32, Pos)) -> Vec<(ItemId, Pos, u32)> {
    let items = world.items_near(at, near);
    // A branch lying where something burns is on a fire already: laid,
    // catching, not wood to take (block 2, lot L3: before, one took up
    // the branch it had laid and not yet caught, stepping on the embers,
    // and laid it again).
    let fires: Vec<Pos> = items
        .iter()
        .filter(|i| world.burning(i.id()).is_some())
        .filter_map(crate::Item::pos)
        .collect();
    let mut out: Vec<(ItemId, Pos, u32)> = items
        .iter()
        .filter(|i| i.material() == WOOD && world.burning(i.id()).is_none())
        .filter_map(|i| i.pos().map(|p| (i.id(), p, i.mass_g())))
        .filter(|(_, p, _)| !fires.contains(p) && world.ground_burning(*p).is_none())
        .collect();
    out.sort_by_key(|&(id, p, _)| (far(p, from), id));
    out
}

/// The branches `body` carries that do not burn.
fn wood_carried(world: &World, body: &Body) -> Vec<ItemId> {
    body.inventory()
        .filter(|&i| {
            world.item(i).is_some_and(|t| t.material() == WOOD) && world.burning(i).is_none()
        })
        .collect()
}

/// The minutes to the next nightfall as `mind` knows its days, and what is
/// left of the night now (0 by day).
fn to_nightfall(world: &World, mind: &Mind, night: bool) -> (u64, u64) {
    let per_day = world.calendar().ticks_per_day().max(1);
    let per_minute = (per_day / 1_440).max(1);
    let (left, whole) = super::weigh::night_ahead(world, mind);
    let day = per_day.saturating_sub(whole);
    let now = world.tick().0;
    let ticks = if night {
        left + day
    } else {
        let since_dawn = mind.sky.dawn.map_or(0, |d| now.saturating_sub(d));
        day.saturating_sub(since_dawn)
    };
    (
        ticks / per_minute,
        if night { left / per_minute } else { 0 },
    )
}

/// The night's cold of the season, in thousandths of a point a minute.
fn cold_per_minute(world: &World, rules: &Content) -> u64 {
    u64::from(crate::night_cold(&rules.needs, world.time().season)) * 1000 / 1_440
}

/// Thousandths of points of cold priced in per mille of a day of need: a
/// point is `1,000 / cold_relief_per_day`.
fn priced(rules: &Content, milli_points: u64) -> i64 {
    let relief = u64::from(rules.needs.cold_relief_per_day.max(1));
    i64::try_from(milli_points / relief).unwrap_or(i64::MAX)
}

/// The fire as `branch_worth` reads it.
#[derive(Debug, Clone, Copy)]
struct Fire {
    /// It flames (else it glows).
    flames: bool,
    /// The pieces burning there.
    pieces: u16,
    /// The branches it sees lying by it and carries, not burning.
    wood: u16,
}

/// The worth of one branch more at its fire, in per mille of its day of
/// need (the module's doc): by night, the cold it keeps off; the fire in
/// embers, the night it keeps the fire for, a loss.
fn branch_worth(
    world: &World,
    rules: &Content,
    (id, seed, night): (BodyId, u64, bool),
    mind: &Mind,
    fire: Fire,
) -> i64 {
    let effect = effect(rules, mind);
    if effect <= 0 {
        return 0;
    }
    let (flames, embers, bed) = branch_minutes(rules, seed, id);
    let felt = u64::from(mind.fire.felt.unwrap_or(1000));
    let cold = cold_per_minute(world, rules);
    let (to_dusk, night_left) = to_nightfall(world, mind, night);
    // By night, the flames it brings back keep the cold off for as long as
    // they burn, at most the night left.
    let now = if night && !fire.flames {
        priced(rules, cold * night_left.min(flames) * felt / 1000)
    } else {
        0
    };
    // In embers, the fire may die before the next night: its glow, a
    // bed's where two pieces burn together, else a stick's, read as it
    // could end at any minute of it.
    // Its fire is worth its nights to come, each the flames of a branch
    // at the least, over the stay it expects here, each journée discounted
    // as a move weighs what lasts (lot D1: `moving.half_value_seasons`):
    // nobody here lights a fire (block 7).
    let keep = if fire.flames {
        0
    } else {
        let glow = if fire.pieces >= 2 { bed } else { embers }.max(1);
        let chance = (to_dusk * 1000 / glow).min(1000);
        let a_night = priced(rules, cold * flames * felt / 1000);
        let moving = &rules.needs.moving;
        let season = (world.calendar().days_per_cycle() / 4).max(1);
        let stay = mind.stay.expected(super::today_u32(world), season);
        let nights = super::place::discounted(
            stay,
            u64::from(moving.half_value_seasons) * u64::from(season),
        );
        let worth = a_night * nights / 1000;
        let loss = i64::from(moving.loss_percent);
        worth * i64::try_from(chance).unwrap_or(0) / 1000 * loss / 100
    };
    (now + keep) * effect / 1000
}

/// The cost of `minutes` of walk and work, in per mille of its day.
fn cost(world: &World, rules: &Content, body: &Body, minutes: u64) -> i64 {
    let c = body.condition();
    super::worth::walk_cost(
        rules,
        (c.fatigue.points(), c.weariness.points()),
        minutes,
        super::worth::m_per_hour(world, rules),
    )
}

/// The walk of `tiles` (straight, in tiles) in minutes at its pace.
fn walk(world: &World, rules: &Content, body: &Body, tiles: i64) -> u64 {
    super::worth::walk_minutes(world, rules, body, u64::try_from(tiles).unwrap_or(0))
}

/// Home with wood it took for its fire: each branch still in its arms
/// told, its grams and how far it carried it (a measure).
fn brought(
    world: &World,
    (id, here): (BodyId, Pos),
    carried: &[ItemId],
    mind: &mut Mind,
    news: &mut Vec<News>,
) {
    let taken = std::mem::take(&mut mind.fire.taken);
    for item in std::mem::take(&mut mind.fire.wood) {
        if carried.contains(&item) {
            let from = taken
                .iter()
                .find(|(i, _)| *i == item)
                .map_or(here, |&(_, p)| p);
            news.push(News::Fire {
                body: id,
                act: FireAct::Brought {
                    grams: world.item(item).map_or(0, crate::Item::mass_g),
                    tiles: u32::try_from(far(from, here).isqrt()).unwrap_or(u32::MAX),
                },
                at: world.tick().0,
            });
        }
    }
}

/// Laying a branch on its fire, weighed against bearing it (block 2, lot
/// L3): at home, by night lying down or woken, or idle by day. Its fire
/// seen is noted ([`Kept::seen`]), and the warmth it feels by flames. The
/// decision that sets it about it: a step to a branch, a taking up, a
/// step to the fire, the laying; `None` when bearing it is worth more.
pub(super) fn tend(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &mut Mind,
    (memory, news): (&Store, &mut Vec<News>),
) -> Option<Decision> {
    let body = world.body(id)?;
    let night = world.is_night(rules);
    let carried = wood_carried(world, body);
    brought(world, (id, here), &carried, mind, news);
    // Its fire still in its kit: none lit to hold yet.
    if world.holds_kit_fire(id) {
        return None;
    }
    let Some((at, on, flames, pieces)) = my_fire(world, rules, (here, camp, body.is_lying()), mind)
    else {
        // A fire still in its kit is not lit yet: none to see.
        if let Some(seen) = mind.fire.seen.as_mut()
            && !world.holds_kit_fire(id)
            && (seen.at.x - here.x).abs() <= HOME_TILES
            && (seen.at.y - here.y).abs() <= HOME_TILES
        {
            seen.alive = false;
        }
        // No fire alive at home: an ember taken where something burns is
        // weighed (block 2, lot L4).
        return ember(world, rules, (id, here, camp, seed), mind, (memory, news));
    };
    let near = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
    let lying = wood_lying(world, (at, near, here));
    let stack = u16::try_from(lying.len()).unwrap_or(u16::MAX);
    mind.fire.seen = Some(Seen {
        at,
        alive: true,
        stack,
    });
    if night && flames && body.is_lying() {
        mind.fire.felt = Some(u16::try_from(world.warmth_permille(id)).unwrap_or(1000));
    }
    // What it knows: a branch laid on embers gives flames again. In
    // flames, its fire needs nothing yet.
    feeding(rules)?;
    if flames {
        return None;
    }
    let fire = Fire {
        flames,
        pieces,
        wood: stack.saturating_add(u16::try_from(carried.len()).unwrap_or(0)),
    };
    // The branch it lays: one it carries, else the nearest lying by the
    // fire or by itself.
    let room = body
        .capacity_g(&rules.movement)
        .saturating_sub(body.load_g());
    let takes = |&&(item, _, g): &&(ItemId, Pos, u32)| {
        g <= room && !handwork::too_heavy_for(world, mind, item)
    };
    let (branch, fetch) = if let Some(&item) = carried.first() {
        (item, None)
    } else {
        let (item, p, _) = lying.iter().find(takes).copied().or_else(|| {
            wood_lying(world, (here, near, here))
                .iter()
                .find(takes)
                .copied()
        })?;
        (item, Some(p))
    };
    let worth = branch_worth(world, rules, (id, seed, night), mind, fire);
    if worth <= 0 {
        return None;
    }
    let tiles = fetch.map_or(far(here, at).isqrt(), |p| {
        far(here, p).isqrt() + far(p, at).isqrt()
    });
    let walk_min = walk(world, rules, body, tiles);
    let gesture = u64::from(rules.needs.hands.gesture_minutes);
    let mut price = cost(world, rules, body, walk_min + gesture);
    if night && body.is_lying() {
        // Its bed's warmth left while it is up, a loss.
        let felt = u64::from(world.warmth_permille(id));
        let lost = priced(
            rules,
            cold_per_minute(world, rules) * (walk_min + gesture) * felt / 1000,
        );
        price += lost * i64::from(rules.needs.moving.loss_percent) / 100;
    }
    if worth <= price {
        return None;
    }
    let decision = set_about(
        world,
        rules,
        (id, here),
        (branch, fetch, on, at),
        mind,
        news,
    )?;
    then(world, mind, &decision);
    Some(decision)
}

/// The decision that sets it about laying `branch` on its fire `on` at
/// `at`: taking it up first where it lies (`fetch`), else the laying.
fn set_about(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    (branch, fetch, on, at): (ItemId, Option<Pos>, ItemId, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Decision> {
    let wood = handwork::material_kind(rules, WOOD)?;
    let (target, deed, act) = if let Some(p) = fetch {
        mind.fire.wood.push(branch);
        mind.fire.taken.push((branch, p));
        let deed = Deed {
            gesture: Gesture::PickUp,
            on: wood,
            with: handwork::NOTHING,
        };
        (HandTarget::Item(branch, p), deed, FireAct::Take)
    } else {
        let deed = Deed {
            gesture: Gesture::LayOn,
            on: handwork::kind_of(world, rules, world.item(on)?)?,
            with: wood,
        };
        mind.fire.wood.retain(|&w| w != branch);
        let target = HandTarget::Lay {
            item: branch,
            on,
            at,
        };
        (target, deed, FireAct::Lay)
    };
    news.push(News::Fire {
        body: id,
        act,
        at: world.tick().0,
    });
    Some(handwork::go_do(
        world,
        rules,
        (id, here),
        (target, deed),
        mind,
        news,
    ))
}

/// After a thing taken up or laid at its feet to free its hands for its
/// fire, it thinks again at the next tick: the laying follows (a gesture
/// a thought, as its hands' pieces go on, D57).
fn then(world: &World, mind: &mut Mind, decision: &Decision) {
    if matches!(
        decision.intention,
        crate::Intention::PickUp { .. } | crate::Intention::Drop { .. }
    ) {
        let now = world.tick().0;
        mind.wake_later(now, now + 1, super::Wake::Hands);
    }
}

/// Taking that wood (block 2, B3), weighed as it sets off home: a branch
/// within its hands' sight, or a detour by a place it remembers wood at,
/// worth more than its walk. Its fire as it last saw it alive: a dead or
/// unknown fire makes wood worth nothing. The decision, or `None`.
pub(super) fn gather(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &mut Mind,
    (memory, news): (&Store, &mut Vec<News>),
) -> Option<Decision> {
    // Its fire at this home: the one it sees burn now ([`my_fire`], as
    // [`tend`] reads it), else the one it last saw alive there. Neither (out,
    // or left at a home it moved from): an ember taken where something
    // burns is weighed (block 2, lot L4; the same act carries its fire on a
    // move). Before, the fire last seen alone was read: seen out, a fire
    // burning again since was not its fire, and an ember was taken from it
    // to light a second one beside it (trial 5, seed 611: 12 embers of 23
    // from one's own fire burning).
    let home = |p: Pos| (p.x - camp.x).abs() <= HOME_TILES && (p.y - camp.y).abs() <= HOME_TILES;
    let body = world.body(id)?;
    let burns = my_fire(world, rules, (here, camp, body.is_lying()), mind).is_some();
    let known = mind.fire.seen.filter(|s| s.alive && home(s.at));
    if !burns && known.is_none() {
        return ember(world, rules, (id, here, camp, seed), mind, (memory, news));
    }
    let carried = wood_carried(world, body);
    mind.fire.wood.retain(|w| carried.contains(w));
    let fire = Fire {
        flames: true,
        pieces: 1,
        wood: known
            .map_or(0, |k| k.stack)
            .saturating_add(u16::try_from(carried.len()).unwrap_or(0)),
    };
    // Tonight's worth of one more branch, as it will lie down.
    let worth = night_worth(world, rules, (id, seed), mind, fire);
    if worth <= 0 {
        return None;
    }
    let home = far(here, camp).isqrt();
    // The wood it sees, as it sees plants; what its arms can still take.
    let room = body
        .capacity_g(&rules.movement)
        .saturating_sub(body.load_g());
    let sight = super::plant_sight_at(world, rules, here);
    if let Some(&(item, p, _)) = wood_lying(world, (here, sight, here))
        .iter()
        .find(|(item, _, g)| *g <= room && !handwork::too_heavy_for(world, mind, *item))
    {
        let detour = far(here, p).isqrt() + far(p, camp).isqrt() - home;
        if worth > cost(world, rules, body, walk(world, rules, body, detour.max(0))) {
            mind.fire.wood.push(item);
            mind.fire.taken.push((item, p));
            news.push(News::Fire {
                body: id,
                act: FireAct::Take,
                at: world.tick().0,
            });
            let decision = handwork::go_do(
                world,
                rules,
                (id, here),
                (
                    HandTarget::Item(item, p),
                    Deed {
                        gesture: Gesture::PickUp,
                        on: handwork::material_kind(rules, WOOD)?,
                        with: handwork::NOTHING,
                    },
                ),
                mind,
                news,
            );
            then(world, mind, &decision);
            return Some(decision);
        }
        return None;
    }
    // A place it remembers wood at, by its walk's detour: one a journée.
    let day = super::today_u32(world);
    if mind.fire.detoured == Some(day) {
        return None;
    }
    let side = place_side(rules);
    let here_key = super::place_of(here, side);
    let best = mind
        .places
        .iter()
        .filter(|(key, p)| **key != here_key && p.wood.is_some_and(|(n, _)| n > 0))
        .map(|(&key, _)| {
            let c = place_centre(key, side);
            (far(here, c).isqrt() + far(c, camp).isqrt() - home, key)
        })
        .min_by_key(|&(detour, key)| (detour, key))?;
    let (detour, key): (i64, PlaceKey) = best;
    if worth <= cost(world, rules, body, walk(world, rules, body, detour.max(0))) {
        return None;
    }
    mind.fire.detoured = Some(day);
    news.push(News::Fire {
        body: id,
        act: FireAct::ToWood,
        at: world.tick().0,
    });
    Some(handwork::to_wood(id, place_centre(key, side), mind))
}

/// The worth of one more branch at its fire tonight, from where it is by
/// day or night (the night ahead whole by day).
fn night_worth(
    world: &World,
    rules: &Content,
    (id, seed): (BodyId, u64),
    mind: &Mind,
    fire: Fire,
) -> i64 {
    let effect = effect(rules, mind);
    if effect <= 0 {
        return 0;
    }
    let (flames, _, _) = branch_minutes(rules, seed, id);
    let per_minute = (world.calendar().ticks_per_day() / 1_440).max(1);
    let (left, _) = super::weigh::night_ahead(world, mind);
    let night_left = left / per_minute;
    let covered = flames * u64::from(fire.wood);
    let felt = u64::from(mind.fire.felt.unwrap_or(1000));
    priced(
        rules,
        cold_per_minute(world, rules) * night_left.saturating_sub(covered).min(flames) * felt
            / 1000,
    ) * effect
        / 1000
}

/// The wood `id` sees on the place it stands at, kept by place (block 2,
/// B3): counted at its first look there on `day`, at the sight it has for
/// plants. Forgotten with the place (`thought.places_remembered`).
pub(super) fn see_wood(world: &World, rules: &Content, (here, day): (Pos, u32), mind: &mut Mind) {
    let side = place_side(rules);
    let key = super::place_of(here, side);
    if mind.fire.looked == Some((key, day)) {
        return;
    }
    mind.fire.looked = Some((key, day));
    if mind
        .places
        .get(&key)
        .and_then(|p| p.wood)
        .is_some_and(|(_, d)| d == day)
    {
        return;
    }
    let sight = super::plant_sight_at(world, rules, here);
    let n = world
        .items_near(here, sight)
        .iter()
        .filter(|i| i.material() == WOOD && world.burning(i.id()).is_none())
        .count();
    let n = u16::try_from(n).unwrap_or(u16::MAX);
    if n == 0 && !mind.places.contains_key(&key) {
        return;
    }
    mind.places.entry(key).or_default().wood = Some((n, day));
}

/// The worth of its fire regained (block 2, lot L4): the worth of
/// [`branch_worth`] with nothing left burning, a gain and not a loss
/// (the fire is out already): by night, the cold the flames of a branch
/// keep off now; and its nights to come over the stay it expects here,
/// each the flames of a branch at the least, discounted as a move weighs
/// what lasts. All of it times what its count says feeding a fire
/// changes (D66).
fn regained(
    world: &World,
    rules: &Content,
    (id, seed, night): (BodyId, u64, bool),
    mind: &Mind,
) -> i64 {
    let effect = effect(rules, mind);
    if effect <= 0 {
        return 0;
    }
    let (flames, _, _) = branch_minutes(rules, seed, id);
    let felt = u64::from(mind.fire.felt.unwrap_or(1000));
    let cold = cold_per_minute(world, rules);
    let (_, night_left) = to_nightfall(world, mind, night);
    let now = if night {
        priced(rules, cold * night_left.min(flames) * felt / 1000)
    } else {
        0
    };
    let a_night = priced(rules, cold * flames * felt / 1000);
    let moving = &rules.needs.moving;
    let season = (world.calendar().days_per_cycle() / 4).max(1);
    let stay = mind.stay.expected(super::today_u32(world), season);
    let nights = super::place::discounted(
        stay,
        u64::from(moving.half_value_seasons) * u64::from(season),
    );
    (now + a_night * nights / 1000) * effect / 1000
}

/// The share, in thousandths, of the warmth a fire on `at` gives a body
/// lying on `bed`, against one a metre off: D62's law, the square of the
/// distance, a metre at the least.
fn warmth_share(at: Pos, bed: Pos) -> i64 {
    1000 / far(at, bed).max(1)
}

/// The tiles around `at` it can stand on, nearest `from` first: beside a
/// thing burning, never on it (D62's burn).
fn beside(world: &World, rules: &Content, at: Pos, from: Pos) -> Option<Pos> {
    crate::burning::AROUND_EIGHT
        .iter()
        .map(|&(dx, dy)| Pos::new(at.x + dx, at.y + dy))
        .filter(|&p| {
            world
                .map()
                .get(p)
                .is_some_and(|t| rules.movement.cost(t).is_some())
                && world.ground_burning(p).is_none()
                && fire_on(world, p).is_none()
        })
        .min_by_key(|&p| (far(p, from), p.y, p.x))
}

/// Within reach of `at`: on it or on a tile around it.
fn at_hand(here: Pos, at: Pos) -> bool {
    (here.x - at.x).abs() <= 1 && (here.y - at.y).abs() <= 1
}

/// The ticks of a minute of the clock.
fn per_minute(world: &World) -> u64 {
    (world.calendar().ticks_per_day() / 1_440).max(1)
}

/// What a burning thing it holds is, the one whose fire reaches the hand
/// last: the brand it may carry.
fn brand_held(world: &World, rules: &Content, body: &Body) -> Option<ItemId> {
    body.inventory()
        .filter_map(|i| Some((world.hand_end(i, rules)?, i)))
        .max()
        .map(|(_, i)| i)
}

/// The piece in flames on `tile` a hand can take up by its cold end, the
/// one whose fire reaches the hand last ([`World::hand_end`]: how much of
/// it is left unburnt is evident); `None` when nothing flames there or
/// every piece burns along its whole length (caught lying in the fire).
fn brand_at(world: &World, rules: &Content, tile: Pos) -> Option<ItemId> {
    world
        .items_near(tile, 0)
        .iter()
        .map(crate::Item::id)
        .filter(|&i| world.burning(i) == Some(true))
        .filter_map(|i| Some((world.hand_end(i, rules)?, i)))
        .max()
        .map(|(_, i)| i)
}

/// How long a branch burns before its fire reaches the hand that carries
/// it, as `flames` and `embers` known minutes and the law's shares (the
/// mass flames take, the share the hand holds): a brand held glowing.
fn held_minutes(rules: &Content, (flames, embers): (u64, u64)) -> u64 {
    let Some(law) = rules.burning.as_ref() else {
        return flames;
    };
    let Some(held) = law.hurt.and_then(|h| h.held_end_percent) else {
        return flames;
    };
    let in_flames = u64::from(law.wood.flame_mass_percent.min(100));
    let rest = 100 - in_flames;
    let held = u64::from(held.min(100));
    if held < rest {
        flames + embers * (rest - held) / rest.max(1)
    } else {
        flames * (100 - held) / in_flames.max(1)
    }
}

/// A walk to `to`, its hands' errand.
fn walk_to(id: BodyId, to: Pos, mind: &mut Mind) -> Decision {
    mind.doing = super::Doing::ToHands;
    Decision {
        intention: crate::Intention::MoveTo {
            body: id,
            target: to,
        },
        why: super::Why::Hands,
    }
}

/// Taking an ember where something burns (block 2, lot L4; the project
/// lead, 13 December 2026: « Pourquoi c'est pas juste prendre une
/// braise? Ça peut être une braise par terre, ça peut être une braise
/// dans un grand feu, ça peut être chez mon voisin »), weighed when no
/// fire of its own is alive at home: its fire regained ([`regained`]),
/// laid on the wood it chooses by the warmth it adds at its bed (D62:
/// the square of the distance; past what the fires burning now already
/// give it, whole at most, nothing more), against the walk to what burns
/// and on to that wood, the gestures, a relay for each length the
/// carrying walk lasts of a brand held till its fire reaches the hand,
/// and by night its bed's warmth left (a loss).
/// Whose the fire is, neither the world nor the mind reads. The wood: a
/// branch it sees lying, laid on where it lies, or one in its arms laid
/// on its held fire's tile or a tile around its bed; the relays need as
/// many more in its arms. The decision that sets it going, or `None`.
fn ember(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &mut Mind,
    (memory, news): (&Store, &mut Vec<News>),
) -> Option<Decision> {
    if mind.fire.ember.is_some() || world.holds_kit_fire(id) {
        return None;
    }
    let (value, source, (wood, hearth, _), tiles) =
        best_ember(world, rules, (id, here, camp, seed), (mind, memory))?;
    if value <= 0 {
        return None;
    }
    let (piece, _, _) = fire_on(world, source)?;
    news.push(News::Fire {
        body: id,
        act: FireAct::Ember {
            own: mind.fire.held == Some(source),
            fire: world.fire_of(piece).unwrap_or(0),
            tiles,
        },
        at: world.tick().0,
    });
    mind.fire.ember = Some(Ember {
        source,
        wood,
        hearth,
        brand: None,
        down: Vec::new(),
        done: false,
        laying: None,
        spent: None,
        from: None,
    });
    match carry(world, rules, (id, here), mind, news)? {
        Carrying::Does(decision) => Some(decision),
        Carrying::GoesOn => None,
    }
}

/// The best ember it can take ([`ember`]): its value (the warmth its fire
/// regained adds at its bed, less the walk and the gestures, the walk in
/// the dark priced as the one weighing prices it), the source, its wood
/// and where it lays it, the tiles carried; `None` when none is weighed.
#[allow(
    clippy::too_many_lines,
    reason = "one weighing read top to bottom: what burns, the wood, the value"
)]
pub(super) fn best_ember(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    (mind, memory): (&Mind, &Store),
) -> Option<Choice> {
    feeding(rules)?;
    let body = world.body(id)?;
    let night = world.is_night(rules);
    let worth = regained(world, rules, (id, seed, night), mind);
    if worth <= 0 {
        return None;
    }
    // What burns that it sees, a thing lying there, asked of its map as
    // every goal is (lot 3 of the mental map, [`Mind::barred`]): out of
    // reach from here, it is not one.
    let sources: Vec<Pos> = world
        .burning_seen_from(here, rules)
        .into_iter()
        .map(|g| g.at)
        .filter(|&p| fire_on(world, p).is_some() && !mind.barred(world, rules, (here, p)))
        .collect();
    if sources.is_empty() {
        return None;
    }
    let bed = if body.is_lying() {
        here
    } else {
        mind.bed.spot_at().unwrap_or(camp)
    };
    let home = |p: Pos| (p.x - camp.x).abs() <= HOME_TILES && (p.y - camp.y).abs() <= HOME_TILES;
    // The wood its fire would be laid on, and where: the branches it
    // sees, where they lie; one in its arms, on its held fire's tile or
    // around its bed, where nobody lies.
    let carried = wood_carried(world, body);
    let sight = super::plant_sight_at(world, rules, here);
    let mut woods: Vec<(ItemId, Pos, bool)> = wood_lying(world, (here, sight, here))
        .into_iter()
        .filter(|&(_, p, _)| p != bed && world.lying_on(p, id).is_none())
        .map(|(i, p, _)| (i, p, false))
        .collect();
    if let Some(&branch) = carried.first() {
        let held = mind.fire.held.filter(|&p| home(p));
        for p in held.into_iter().chain(
            crate::burning::AROUND_EIGHT
                .iter()
                .map(|&(dx, dy)| Pos::new(bed.x + dx, bed.y + dy)),
        ) {
            if world.map().get(p).is_some_and(|t| {
                rules.movement.cost(t).is_some()
                    && !matches!(t, Terrain::Water | Terrain::Ford | Terrain::Brook)
            }) && world.lying_on(p, id).is_none()
                && fire_on(world, p).is_none()
                && world.ground_burning(p).is_none()
            {
                woods.push((branch, p, true));
            }
        }
    }
    let (flames, embers, _) = branch_minutes(rules, seed, id);
    let carried_min = held_minutes(rules, (flames, embers));
    let gesture = u64::from(rules.needs.hands.gesture_minutes);
    // What a fire relit adds at its bed: the warmth its own fire gave
    // there, by the distance of the new one (D62's inverse square), past
    // what the fires burning now already give it, whole at most.
    let felt = i64::from(mind.fire.felt.unwrap_or(1000)).max(1);
    let given = i64::from(world.warmth_at(bed, rules));
    // Its walk in the dark priced as the one weighing prices a walk home
    // ([`super::weigh::dark_walk_price`]): the risk its beliefs put on a
    // night out, by the walk's share of the night, and being lost, which
    // costs it the night out it would then lie, out of every warmth.
    let light_min = if super::too_dark(world, rules, here) {
        0
    } else {
        mind.light_umin / 1_000_000
    };
    let night_risk =
        super::weigh::night_out_risk(world, rules, (id, body, here, camp), mind, memory, None);
    let (night_left, night_whole) = super::weigh::night_ahead(world, mind);
    let lost_price =
        night_risk * i64::try_from(night_left * 1000 / night_whole.max(1)).unwrap_or(1000) / 1000
            + super::weigh::night_cold_ahead(world, rules, mind);
    let mut best: Option<Choice> = None;
    for &source in &sources {
        // The walk there as its map measures it ([`Mind::walk_cost`]).
        let to_source =
            i64::try_from(mind.walk_cost(world, rules, (here, source))).unwrap_or(i64::MAX);
        let lit = brand_at(world, rules, source).is_some();
        for &(wood, at, in_arms) in &woods {
            let carrying = far(source, at).isqrt();
            let carry_min = walk(world, rules, body, carrying);
            let relays = carry_min / carried_min.max(1);
            // The branches in its arms beside the wood: one more to lay
            // on embers when nothing flames there.
            let spare = u64::try_from(carried.len()).unwrap_or(0) - u64::from(in_arms);
            let needs = relays + u64::from(!lit);
            if needs > spare {
                continue;
            }
            let day_min = walk(world, rules, body, to_source.saturating_add(carrying));
            let walk_min = if night {
                super::weigh::dark_minutes(mind, (day_min, 0))
            } else {
                day_min
            };
            let gestures = 2 + u64::from(in_arms) + needs;
            let mut price = cost(world, rules, body, walk_min + gestures * gesture)
                + super::weigh::dark_walk_price(
                    world,
                    rules,
                    (body, here, camp),
                    (mind, memory),
                    (day_min + gestures * gesture, light_min),
                    (night_risk, lost_price),
                );
            if night && body.is_lying() {
                let felt = u64::from(world.warmth_permille(id));
                let lost = priced(
                    rules,
                    cold_per_minute(world, rules) * (walk_min + gestures * gesture) * felt / 1000,
                );
                price += lost * i64::from(rules.needs.moving.loss_percent) / 100;
            }
            let adds = felt * warmth_share(at, bed) / 1000;
            let value = worth * adds.min(1000 - given) / felt - price;
            if best.is_none_or(|(v, ..)| value > v) {
                best = Some((
                    value,
                    source,
                    (wood, at, in_arms),
                    u32::try_from(carrying).unwrap_or(u32::MAX),
                ));
            }
        }
    }
    best
}

/// What carrying its ember asks of it now ([`carry`]).
#[derive(Debug)]
pub(super) enum Carrying {
    /// It goes on as it does: a walk, a gesture.
    GoesOn,
    /// It does this.
    Does(Decision),
}

/// An option of [`ember`] by its value: what burns, the wood and where,
/// whether that wood is in its arms, the tiles carried.
type Choice = (i64, Pos, (ItemId, Pos, bool), u32);

/// Its ember taken home, a gesture or a walk a thought (block 2, lot
/// L4): to what burns, a piece in flames taken up (or, only embers
/// there, a branch of its arms laid on them first, taken up once it
/// flames); then home, a branch of its arms held against the brand
/// when it sees the brand's flames run low (the relay, D63: two things
/// held against each other), the spent brand let go; at its wood, the
/// branch it carries laid down where it chose and the brand laid on it.
/// Its hands freed for a gesture as D57 asks (what is in the way laid at
/// its feet), and what it laid taken up again before it walks on.
/// `Some(Carrying::GoesOn)`: it goes on as it does; `Some(decision)`; `None`: nothing
/// held, or given up (what burnt went out, the brand lost).
#[allow(
    clippy::too_many_lines,
    reason = "one errand read top to bottom: to what burns, home, the relay, the laying"
)]
pub(super) fn carry(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Carrying> {
    let mut e = mind.fire.ember.take()?;
    let body = world.body(id)?;
    let now = world.tick().0;
    let gesture = u64::from(rules.needs.hands.gesture_minutes) * per_minute(world);
    if body.making().is_some() {
        mind.fire.ember = Some(e);
        return Some(Carrying::GoesOn);
    }
    if e.done {
        return take_back(world, (id, here), e, mind, now);
    }
    // A laying its hands are being freed for goes on while both things
    // are still there.
    if let Some((item, on)) = e.laying.take()
        && body.has(item)
        && (body.has(on)
            || world
                .item(on)
                .and_then(crate::Item::pos)
                .is_some_and(|p| at_hand(here, p)))
    {
        let things: Vec<ItemId> = if body.has(on) {
            vec![item, on]
        } else {
            vec![item]
        };
        let gesture = u64::from(rules.needs.hands.gesture_minutes) * per_minute(world);
        return Some(gesture_with(
            world,
            id,
            (item, on, &things),
            e,
            mind,
            gesture,
        ));
    }
    let wake = |mind: &mut Mind, at: u64| mind.wake_later(now, at.max(now + 1), super::Wake::Hands);
    let decide = |intention| {
        Some(Carrying::Does(Decision {
            intention,
            why: super::Why::Hands,
        }))
    };
    // Laid on its wood: its fire burns there.
    if let Some(b) = e.brand
        && !body.has(b)
        && world.item(b).and_then(crate::Item::pos) == Some(e.hearth)
        && world.burning(b).is_some()
    {
        news.push(News::Fire {
            body: id,
            act: FireAct::Relit {
                tiles: u32::try_from(far(e.source, e.hearth).isqrt()).unwrap_or(u32::MAX),
            },
            at: now,
        });
        mind.fire.held = Some(e.hearth);
        mind.fire.seen = Some(Seen {
            at: e.hearth,
            alive: true,
            stack: 0,
        });
        return take_back(world, (id, here), e, mind, now);
    }
    // The brand it holds: the one it took, or the branch that caught from
    // it; lost (out, or let go by a burnt hand), it gives up.
    let held = brand_held(world, rules, body);
    match (e.brand, held) {
        (Some(b), Some(h)) if b != h && world.burning(b).is_some() && body.has(b) => {
            // Relayed: the new one held, the spent brand let go as it
            // walks on.
            e.brand = Some(h);
            e.spent = Some(b);
            mind.fire.wood.retain(|&w| w != b);
        }
        (Some(_), Some(h)) => e.brand = Some(h),
        (Some(_), None) => return give_up(world, (id, here), e, mind, now),
        (None, Some(h)) => {
            e.brand = Some(h);
            mind.fire.wood.push(h);
        }
        (None, None) => {}
    }
    let Some(brand) = e.brand else {
        // Not taken yet: to what burns.
        let Some((piece, _, _)) = fire_on(world, e.source) else {
            return give_up(world, (id, here), e, mind, now);
        };
        if !at_hand(here, e.source) || here == e.source {
            if body.is_walking() && mind.doing == super::Doing::ToHands {
                mind.fire.ember = Some(e);
                return Some(Carrying::GoesOn);
            }
            let Some(to) = beside(world, rules, e.source, here) else {
                return give_up(world, (id, here), e, mind, now);
            };
            return set_off((world, rules), (id, here, to), e, mind);
        }
        if let Some(piece) = brand_at(world, rules, e.source) {
            // A piece in flames taken up by its cold end: its hands need
            // not be free.
            mind.fire.ember = Some(e);
            wake(mind, now + 1);
            return decide(crate::Intention::PickUp {
                body: id,
                item: piece,
            });
        }
        // Only embers there, or pieces burning whole: a branch of its arms
        // laid on them.
        let spare = wood_carried(world, body).into_iter().find(|&w| w != e.wood);
        let Some(spare) = spare else {
            return give_up(world, (id, here), e, mind, now);
        };
        e.laying = Some((spare, piece));
        return Some(gesture_with(
            world,
            id,
            (spare, piece, &[spare]),
            e,
            mind,
            gesture,
        ));
    };
    // Its brand in hand: what it laid at its feet first.
    if let Some(d) = pick_back(world, (id, here), &mut e) {
        mind.fire.ember = Some(e);
        wake(mind, now + 1);
        return Some(Carrying::Does(d));
    }
    // The spent brand, let go as it walks.
    if let Some(spent) = e.spent {
        if !body.has(spent) || world.burning(spent).is_none() {
            e.spent = None;
        } else if body.is_walking() {
            e.spent = None;
            mind.fire.wood.retain(|&w| w != spent);
            mind.fire.ember = Some(e);
            return decide(crate::Intention::Drop {
                body: id,
                item: spent,
            });
        }
    }
    let wood_in_arms = body.has(e.wood);
    let wood_at = world.item(e.wood).and_then(crate::Item::pos);
    if !wood_in_arms && wood_at != Some(e.hearth) {
        // Its wood is gone: taken, or burnt.
        return give_up(world, (id, here), e, mind, now);
    }
    // Its fire seen to burn down towards the hand, away from its wood: a
    // relay.
    let catch = rules.burning.as_ref().map_or(0, |law| {
        crate::burning::minutes_for(law.wood.catch_minutes_per_sqrt_kg, law.tree.drop_g)
    }) * per_minute(world);
    let end = world.hand_end(brand, rules);
    if !at_hand(here, e.hearth)
        && let Some(end) = end
        && end <= now + gesture + catch
        && let Some(spare) = wood_carried(world, body).into_iter().find(|&w| w != e.wood)
    {
        news.push(News::Fire {
            body: id,
            act: FireAct::Relay,
            at: now,
        });
        if !mind.fire.wood.contains(&spare) {
            mind.fire.wood.push(spare);
        }
        e.laying = Some((spare, brand));
        return Some(gesture_with(
            world,
            id,
            (spare, brand, &[spare, brand]),
            e,
            mind,
            gesture,
        ));
    }
    if wood_in_arms {
        // To the tile it chose, its wood laid down there.
        if here == e.hearth {
            mind.fire.ember = Some(e.clone());
            wake(mind, now + 1);
            return decide(crate::Intention::Drop {
                body: id,
                item: e.wood,
            });
        }
        if let Some(end) = end {
            wake(mind, end.saturating_sub(gesture + catch));
        }
        if e.spent.is_some() {
            wake(mind, now + 1);
        }
        if body.is_walking() && mind.doing == super::Doing::ToHands {
            mind.fire.ember = Some(e);
            return Some(Carrying::GoesOn);
        }
        let to = e.hearth;
        return set_off((world, rules), (id, here, to), e, mind);
    }
    // Its wood lying on its tile: the brand laid on it, from beside.
    if here == e.hearth || !at_hand(here, e.hearth) {
        if let Some(end) = end {
            wake(mind, end.saturating_sub(gesture + catch));
        }
        if e.spent.is_some() {
            wake(mind, now + 1);
        }
        if body.is_walking() && mind.doing == super::Doing::ToHands && here != e.hearth {
            mind.fire.ember = Some(e);
            return Some(Carrying::GoesOn);
        }
        let Some(to) = beside(world, rules, e.hearth, here) else {
            return give_up(world, (id, here), e, mind, now);
        };
        return set_off((world, rules), (id, here, to), e, mind);
    }
    let wood = e.wood;
    e.laying = Some((brand, wood));
    Some(gesture_with(
        world,
        id,
        (brand, wood, &[brand]),
        e,
        mind,
        gesture,
    ))
}

/// A walk to `to` on its errand; set off from the same tile a third time
/// in a row, it took it nowhere: given up.
fn set_off(
    (world, rules): (&World, &Content),
    (id, here, to): (BodyId, Pos, Pos),
    mut e: Ember,
    mind: &mut Mind,
) -> Option<Carrying> {
    // Asked of its map as every walk is ([`Mind::barred`]): out of reach
    // from here (a walk there barred, the water or rock kept), it gives
    // up.
    if mind.barred(world, rules, (here, to)) {
        return give_up(world, (id, here), e, mind, world.tick().0);
    }
    let again = match e.from {
        Some((from, n)) if from == here => n.saturating_add(1),
        _ => 0,
    };
    if again >= 2 {
        return give_up(world, (id, here), e, mind, world.tick().0);
    }
    e.from = Some((here, again));
    mind.fire.ember = Some(e);
    Some(Carrying::Does(walk_to(id, to, mind)))
}

/// The gesture laying `item` on `on`, its hands freed first (D57): a
/// thing in the way laid at its feet, a thing a thought.
fn gesture_with(
    world: &World,
    id: BodyId,
    (item, on, things): (ItemId, ItemId, &[ItemId]),
    mut e: Ember,
    mind: &mut Mind,
    gesture: u64,
) -> Carrying {
    let now = world.tick().0;
    if let Some(rest) = world.in_the_way(id, things) {
        // Still to lay once its hands are free.
        e.laying = Some((item, on));
        e.down.push(rest);
        mind.fire.ember = Some(e);
        mind.wake_later(now, now + 1, super::Wake::Hands);
        return Carrying::Does(Decision {
            intention: crate::Intention::Drop {
                body: id,
                item: rest,
            },
            why: super::Why::Hands,
        });
    }
    e.laying = None;
    mind.fire.ember = Some(e);
    mind.wake_later(now, now + gesture + 1, super::Wake::Hands);
    Carrying::Does(Decision {
        intention: crate::Intention::LayOn { body: id, item, on },
        why: super::Why::Hands,
    })
}

/// What it laid at its feet for a gesture, still lying within reach,
/// taken up again: the next one, or `None`.
fn pick_back(world: &World, (id, here): (BodyId, Pos), e: &mut Ember) -> Option<Decision> {
    e.down.retain(|&i| {
        world
            .item(i)
            .and_then(crate::Item::pos)
            .is_some_and(|p| at_hand(here, p))
    });
    let item = e.down.pop()?;
    Some(Decision {
        intention: crate::Intention::PickUp { body: id, item },
        why: super::Why::Hands,
    })
}

/// Done, or given up: what it laid at its feet taken up first, then the
/// ember forgotten.
fn take_back(
    world: &World,
    (id, here): (BodyId, Pos),
    mut e: Ember,
    mind: &mut Mind,
    now: u64,
) -> Option<Carrying> {
    e.done = true;
    if let Some(d) = pick_back(world, (id, here), &mut e) {
        mind.fire.ember = Some(e);
        mind.wake_later(now, now + 1, super::Wake::Hands);
        return Some(Carrying::Does(d));
    }
    if mind.doing == super::Doing::ToHands {
        mind.doing = super::Doing::Nothing;
    }
    None
}

/// It gives up its ember: what burnt went out, or its brand is lost.
/// Its errand broken off, dropped as a gesture broken is (D57; block 2,
/// lot L4, after trial 5): nothing of it stays in its mind, and its next
/// thought weighs an ember again with everything else ([`ember`]). Before,
/// the errand waited unweighed, broken off at each thought by its hunger,
/// till the fire it went to died (trial 5, seed 733: 20 of 21, 1.6 to 17
/// journées). What it holds stays in its hands; what it laid at its feet
/// is its hands' to take back ([`super::handwork`]).
pub(super) fn drop_errand(world: &World, id: BodyId, mind: &mut Mind, news: &mut Vec<News>) {
    if mind.fire.ember.take().is_none() {
        return;
    }
    mind.fire
        .wood
        .retain(|w| world.body(id).is_some_and(|b| b.has(*w)) && world.burning(*w).is_none());
    if mind.doing == super::Doing::ToHands {
        mind.doing = super::Doing::Nothing;
    }
    news.push(News::Fire {
        body: id,
        act: FireAct::Dropped,
        at: world.tick().0,
    });
}

fn give_up(
    world: &World,
    (id, here): (BodyId, Pos),
    e: Ember,
    mind: &mut Mind,
    now: u64,
) -> Option<Carrying> {
    mind.fire
        .wood
        .retain(|w| world.body(id).is_some_and(|b| b.has(*w)) && world.burning(*w).is_none());
    take_back(world, (id, here), e, mind, now)
}

/// Whether `mind`, at `here`, sees the glow of its fire by its home at
/// `camp` (block 2, lot L4): the tile of its fire it holds, something
/// burning there, seen by D62's perception from where it stands
/// ([`World::glow_seen`]: flames by night under an open sky for
/// kilometres, under trees as far as the forest lets it see, embers and a
/// hearth's bed close).
pub(super) fn glow_seen(
    world: &World,
    rules: &Content,
    mind: &Mind,
    (here, camp): (Pos, Pos),
) -> bool {
    let Some(at) = mind.fire.held else {
        return false;
    };
    (at.x - camp.x).abs() <= HOME_TILES
        && (at.y - camp.y).abs() <= HOME_TILES
        && world.glow_seen(here, at, rules)
}

impl super::Brains {
    /// What a founder knows of its fire (block 2, lot L3; the project
    /// lead's yes of 12 December 2026: founders know that a branch laid
    /// on embers gives flames again, its worth still learnt): the deed seen
    /// (« this gives that »), and its count against the cold born empty.
    /// Nothing without the content's fire or `hands.founders_feed_fire`.
    pub fn teach_fire(&mut self, world: &World, rules: &Content, id: BodyId) {
        if rules.burning.is_none() || !rules.needs.hands.founders_feed_fire {
            return;
        }
        let (Some(deed), Some(cold)) = (feeding(rules), rules.needs.problems.kind_of("cold"))
        else {
            return;
        };
        let Some(mind) = self.minds.get_mut(&id) else {
            return;
        };
        mind.handwork.see(deed, rules.needs.hands.seen_kept);
        super::causes::known(rules, mind, (deed, cold), super::today_u32(world));
    }

    /// `id` and its spouse carry their kit fire (block 2, lot L3): each
    /// knows it will burn at home tonight.
    pub fn kit_fire_known(&mut self, world: &World, id: BodyId) {
        if !world.holds_kit_fire(id) {
            return;
        }
        if let Some(mind) = self.minds.get_mut(&id) {
            mind.fire.seen = Some(Seen {
                at: mind.ways.home,
                alive: true,
                stack: 0,
            });
        }
    }
}
