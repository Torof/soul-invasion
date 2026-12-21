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
//!   times what the fire is worth that night, a loss, weighed by its own
//!   fear of losing when the fire is its own (it lit it or fed it; decision
//!   lot 2). All of it times what its count says a branch
//!   laid changes (D66): while the count shows nothing yet, the effect it
//!   knows (flames come of a branch laid on embers) at its face; shown, the
//!   count's; fallen, nothing.
//! - **Laying a branch** (`tend`): at home, lying down at night or woken
//!   there, or idle by day, against bearing it (worth nothing): a branch in
//!   its arms, or lying within its hands' sight of it or of the fire; the
//!   walk to it and to the fire and the gesture are its cost, and the
//!   warmth of its bed left a while.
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
    Decision, HOME_TILES, Mind, News, PlaceKey, World, far, place_centre, place_side, within,
};
use crate::content::Content;
use crate::hands::Gesture;
use crate::{Body, BodyId, ItemId, Pos};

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
    /// It laid a branch it took for its fire by its camp bed: its grams
    /// (a measure only).
    Laid {
        /// The branch's grams.
        grams: u32,
    },
}

/// What a mind holds of its fire (block 2, lot L3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    /// The branches its hands hold for its fire: not let go while away.
    pub wood: Vec<ItemId>,
    /// Where it took each of them up (block 2, lot L4): the wood it took
    /// by its camp bed is not laid there again ([`lay_home`]).
    pub taken: Vec<(ItemId, Pos)>,
    /// Those of them it was told home with (a measure).
    pub told: Vec<ItemId>,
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
    /// The fires of its campement it saw burning or glowing with its own
    /// eyes, each tile with the journée it last saw it so (lot P3, 15
    /// December 2026, the project lead: « tout feu réchauffe », whoever's
    /// fire it is): forgotten when it sees the tile and nothing burns
    /// there, or the tile leaves its campement.
    pub alive: Vec<(Pos, u32)>,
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
    let burning = world.burning_lying_on(tile);
    let &(item, _) = burning.iter().max_by_key(|(_, f)| *f)?;
    let flames = burning.iter().any(|(_, f)| *f);
    let pieces = u16::try_from(burning.len()).unwrap_or(u16::MAX);
    Some((item, flames, pieces))
}

/// Its fire (block 2, lot L3): the one it holds, read on its tile alone,
/// flames or embers; never a neighbour's while it burns. None held at
/// this home yet, or its fire out (block 2, lot L4: a fire out is no
/// fire; before, the dead tile stayed its fire, its wood weighed for a
/// fire out while another burnt a tile off), the fire burning within its
/// home's reach that it sees
/// nearest its bed (where it lies, else tonight's spot, else its home)
/// becomes its fire, by the same choice. Its tile, a thing burning there,
/// flames, pieces; `None` when nothing burns at home.
fn my_fire(
    world: &World,
    rules: &Content,
    (here, camp, lying): (Pos, Pos, bool),
    mind: &mut Mind,
) -> Option<(Pos, ItemId, bool, u16)> {
    let fire = fire_seen(world, rules, (here, camp, lying), mind)?;
    mind.fire.held = Some(fire.0);
    Some(fire)
}

/// Its fire as [`my_fire`] reads it, without holding it.
fn fire_seen(
    world: &World,
    rules: &Content,
    (here, camp, lying): (Pos, Pos, bool),
    mind: &Mind,
) -> Option<(Pos, ItemId, bool, u16)> {
    let home = |p: Pos| by_home(p, camp);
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
        world
            .burning_seen_from(here, rules)
            .into_iter()
            .map(|g| g.at)
            .filter(|&p| home(p) && fire_on(world, p).is_some())
            .min_by_key(|&p| (far(p, bed), p.y, p.x))?
    };
    let (item, flames, pieces) = fire_on(world, held)?;
    Some((held, item, flames, pieces))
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
    let (left, whole) = super::dark::night_ahead(world, mind);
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
fn cold_per_minute(world: &World, rules: &Content, mind: &Mind) -> u64 {
    u64::from(mind.soi.night_cold(rules, world.time().season)) * 1000 / 1_440
}

/// Thousandths of points of cold priced in per mille of a day of need: a
/// point is `1,000 / cold_relief_per_day`.
fn priced(rules: &Content, mind: &Mind, milli_points: u64) -> i64 {
    let relief = u64::from(mind.soi.cold_relief(rules).max(1));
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
    /// It is its own: it lit it or fed it ([`super::whose::fire_owned`]).
    own: bool,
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
    let cold = cold_per_minute(world, rules, mind);
    let (to_dusk, night_left) = to_nightfall(world, mind, night);
    // By night, the flames it brings back keep the cold off for as long as
    // they burn, at most the night left.
    let now = if night && !fire.flames {
        priced(rules, mind, cold * night_left.min(flames) * felt / 1000)
    } else {
        0
    };
    // In embers, the fire may die before the next night: its glow, a
    // bed's where two pieces burn together, else a stick's, read as it
    // could end at any minute of it; its death a loss, weighed by its fear
    // of losing when the fire is its own (decision lot 2).
    let keep = if fire.flames {
        0
    } else {
        // What the branch buys is the chance it takes away: without it
        // the glow may end at any minute of it; with it, the fire burns
        // its flames and its bed's glow first (lot 4a: before, the whole
        // chance, so a branch at noon was worth a fire saved to the night
        // and its hands tended all day).
        let glow = if fire.pieces >= 2 { bed } else { embers }.max(1);
        let chance = (to_dusk * 1000 / glow).min(1000);
        let fed = to_dusk.saturating_sub(flames + bed.max(1)) * 1000 / bed.max(1);
        let chance = chance.saturating_sub(fed.min(1000));
        let worth = nights_worth(world, rules, mind, flames);
        let lost = super::whose::owner_loss(rules, mind, worth, fire.own);
        lost * i64::try_from(chance).unwrap_or(0) / 1000
    };
    (now + keep) * effect / 1000
}

/// What a fire is worth to `mind` (lot L3): its nights to come, each the
/// flames of a branch (`flames` minutes as it knows them) at the least,
/// by the warmth it felt by flames, over the stay it expects here, each
/// journée discounted by its own patience (decision lot 2; before, the
/// same-for-all `moving.half_value_seasons`): nobody here lights a fire
/// (block 7). In per mille of a day of need.
fn nights_worth(world: &World, rules: &Content, mind: &Mind, flames: u64) -> i64 {
    let felt = u64::from(mind.fire.felt.unwrap_or(1000));
    let a_night = priced(
        rules,
        mind,
        cold_per_minute(world, rules, mind) * flames * felt / 1000,
    );
    let season = (world.calendar().days_per_cycle() / 4).max(1);
    let stay = mind.stay.expected(super::today_u32(world), season);
    let nights = super::place::discounted(stay, mind.half_days(rules, season));
    a_night * nights / 1000
}

/// What `id` leaves of its own fire going to live at `to` (decision lot
/// 2; the possession card, step 2): its fire at home, alive, its own (it
/// lit it or fed it, [`super::whose::fire_owned`]) and away from `to`, is
/// worth its nights ([`nights_worth`]); nothing else. Unweighed: the
/// owner's loss is the caller's.
pub(super) fn left_at(
    world: &World,
    rules: &Content,
    (id, seed): (BodyId, u64),
    mind: &Mind,
    to: Pos,
) -> i64 {
    let Some(at) = mind.fire.held else {
        return 0;
    };
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let away = (at.x - to.x).abs() > chain || (at.y - to.y).abs() > chain;
    if !away
        || !by_home(at, mind.ways.home)
        || fire_on(world, at).is_none()
        || !super::whose::fire_owned(world, id, at)
    {
        return 0;
    }
    let (flames, _, _) = branch_minutes(rules, seed, id);
    nights_worth(world, rules, mind, flames)
}

/// Home with wood it took for its fire: each branch still in its arms
/// told once, its grams and how far it carried it (a measure). The branch
/// stays its fire's wood till it is laid ([`lay_home`]): before (22
/// December 2026), coming home it was its fire's no more, and its hands'
/// list kept it in its arms for a deed, laid and taken up at each plant.
fn brought(
    world: &World,
    (id, here): (BodyId, Pos),
    carried: &[ItemId],
    mind: &mut Mind,
    news: &mut Vec<News>,
) {
    let fire = &mut mind.fire;
    fire.wood.retain(|w| carried.contains(w));
    fire.taken.retain(|(i, _)| carried.contains(i));
    fire.told.retain(|i| carried.contains(i));
    for &item in &fire.wood {
        if !fire.told.contains(&item) {
            fire.told.push(item);
            let from = fire
                .taken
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

/// The wood it took for its fire laid by its camp bed, one branch a tick
/// (the block's loops, 22 December 2026): the end of the course that took
/// it, whose worth its weighing read as wood laid at its bed tonight
/// ([`super::shadow`]'s `wood`). Standing within its hands' reach of its
/// camp bed (by its fire, where the wood is its fire's, [`look_home`]),
/// each branch still in its arms that it took for its fire away from
/// there is laid at its feet. A branch it took up by its fire to lay on
/// it is not: that course ends on the fire ([`tend_do`]). Before, nothing
/// laid it: home, it stayed in its arms.
pub(super) fn lay_home(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Decision> {
    if mind.fire.wood.is_empty() {
        return None;
    }
    let near = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
    let bed = camp_bed(mind).0;
    let by = |p: Pos| (p.x - bed.x).abs() <= near && (p.y - bed.y).abs() <= near;
    if !by(here) {
        return None;
    }
    let body = world.body(id)?;
    let carried = wood_carried(world, body);
    let taken = &mind.fire.taken;
    let &branch = mind.fire.wood.iter().find(|w| {
        carried.contains(w)
            && taken
                .iter()
                .find(|(i, _)| i == *w)
                .is_none_or(|&(_, p)| !by(p))
    })?;
    mind.fire.wood.retain(|&w| w != branch);
    mind.fire.taken.retain(|&(i, _)| i != branch);
    news.push(News::Fire {
        body: id,
        act: FireAct::Laid {
            grams: world.item(branch).map_or(0, crate::Item::mass_g),
        },
        at: world.tick().0,
    });
    // Its hands go on at the next tick, as after any thing laid down.
    mind.go_on = Some(super::Wake::Hands);
    Some(Decision {
        intention: crate::Intention::Drop {
            body: id,
            item: branch,
        },
        why: super::Why::Home,
    })
}

/// What it perceives of its fire at its home, at each thought there (lot
/// 3b: before, read by the laying of a branch, [`tend_target`], at the
/// steps that called it): the wood it brought home told, its fire seen
/// alive or out and the wood by it, the warmth it feels by flames lying.
pub(super) fn look_home(
    world: &World,
    rules: &Content,
    (id, here, camp): (BodyId, Pos, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) {
    let Some(body) = world.body(id) else {
        return;
    };
    let carried = wood_carried(world, body);
    brought(world, (id, here), &carried, mind, news);
    // Its fire still in its kit: none lit to hold yet.
    if world.holds_kit_fire(id) {
        return;
    }
    let Some((at, _, flames, _)) = my_fire(world, rules, (here, camp, body.is_lying()), mind)
    else {
        if let Some(seen) = mind.fire.seen.as_mut()
            && (seen.at.x - here.x).abs() <= HOME_TILES
            && (seen.at.y - here.y).abs() <= HOME_TILES
        {
            seen.alive = false;
        }
        return;
    };
    let near = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
    // The wood by its fire and by its camp bed, as it sees it there: all
    // its fire has for tonight (lot 4a: before, only by the fire, so a
    // branch laid down by its bed was wood to fetch home again).
    let mut lying = wood_lying(world, (at, near, here));
    for w in wood_lying(world, (camp, near, here)) {
        if !lying.iter().any(|l| l.0 == w.0) {
            lying.push(w);
        }
    }
    let stack = u16::try_from(lying.len()).unwrap_or(u16::MAX);
    mind.fire.seen = Some(Seen {
        at,
        alive: true,
        stack,
    });
    if world.is_night(rules) && flames && body.is_lying() {
        mind.fire.felt = Some(u16::try_from(world.warmth_permille(id)).unwrap_or(1000));
    }
}

/// A branch to lay on its fire ([`tend_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tend {
    branch: ItemId,
    fetch: Option<Pos>,
    on: ItemId,
    at: Pos,
}

/// Laying a branch on its fire, an option of its one weighing (lot 3b;
/// block 2, lot L3: before, weighed against its walk and gesture by the
/// steps that lay down at home, idle at home, or leave it by day): its
/// fire in embers, the branch it lays one it carries, else the nearest
/// lying by the fire or by itself, worth the nights of fire a branch on
/// embers gives ([`branch_worth`]); the walk and the gesture are the
/// course's (the warmth of its bed left while it is up, no longer priced:
/// a simplification, named). Read without deciding: the branch, where it
/// goes first, and the worth in per mille of its day of need.
pub(super) fn tend_target(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &Mind,
) -> Option<(Tend, Pos, i64)> {
    let body = world.body(id)?;
    if world.holds_kit_fire(id) {
        return None;
    }
    let night = world.is_night(rules);
    let (at, on, flames, pieces) = fire_seen(world, rules, (here, camp, body.is_lying()), mind)?;
    // What it knows: a branch laid on embers gives flames again. In
    // flames, its fire needs nothing yet.
    feeding(rules)?;
    if flames {
        return None;
    }
    let carried = wood_carried(world, body);
    let near = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
    let lying = wood_lying(world, (at, near, here));
    let stack = u16::try_from(lying.len()).unwrap_or(u16::MAX);
    let fire = Fire {
        flames,
        pieces,
        wood: stack.saturating_add(u16::try_from(carried.len()).unwrap_or(0)),
        own: super::whose::fire_owned(world, id, at),
    };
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
    (worth > 0).then_some((
        Tend {
            branch,
            fetch,
            on,
            at,
        },
        fetch.unwrap_or(at),
        worth,
    ))
}

/// Laying the branch its weighing chose ([`tend_target`]).
pub(super) fn tend_do(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    tend: Tend,
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Decision> {
    let Tend {
        branch,
        fetch,
        on,
        at,
    } = tend;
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

/// Whether a fire at `p` is its own, by its home at `camp` (block 2, lot
/// L3): a fire's place, not where the body stands ([`at_home`]).
fn by_home(p: Pos, camp: Pos) -> bool {
    (p.x - camp.x).abs() <= HOME_TILES && (p.y - camp.y).abs() <= HOME_TILES
}

/// Where it would take wood for its fire ([`wood_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WoodAt {
    /// A branch lying within its hands' sight.
    Lying(ItemId, Pos),
    /// A place it remembers wood at.
    Place(PlaceKey),
}

/// Wood for its fire, an option of its one weighing (lot 3b; block 2, B3:
/// before, a passenger of its walk home, weighed there against the walk's
/// detour): a branch within its hands' sight its arms can take, else the
/// place it remembers wood at nearest its way home (one a journée), worth
/// one more branch at its fire tonight ([`night_worth`]); its walk there
/// and to its bed is the course's. Its fire as it last saw it alive, at
/// its home: a dead or unknown fire, or one at a home it left, makes wood
/// worth nothing. Read without deciding: where, and the worth in per
/// mille of its day of need.
pub(super) fn wood_target(
    world: &World,
    rules: &Content,
    (id, here, camp, seed): (BodyId, Pos, Pos, u64),
    mind: &Mind,
) -> Option<(WoodAt, Pos, i64)> {
    let body = world.body(id)?;
    let burns = fire_seen(world, rules, (here, camp, body.is_lying()), mind).is_some();
    let known = mind.fire.seen.filter(|s| s.alive && by_home(s.at, camp));
    if !burns && known.is_none() {
        return None;
    }
    let carried = wood_carried(world, body);
    let fire = Fire {
        flames: true,
        pieces: 1,
        wood: known
            .map_or(0, |k| k.stack)
            .saturating_add(u16::try_from(carried.len()).unwrap_or(0)),
        // Read in flames: its death is not weighed tonight.
        own: false,
    };
    // Tonight's worth of one more branch, as it will lie down.
    let worth = night_worth(world, rules, (id, seed), mind, fire);
    if worth <= 0 {
        return None;
    }
    // The wood it sees, as it sees plants; what its arms can still take.
    let room = body
        .capacity_g(&rules.movement)
        .saturating_sub(body.load_g());
    let sight = super::plant_sight_at(world, rules, here);
    // Wood already by its camp bed or its fire is home: carried there it
    // adds nothing (lot 4a: before, it took up the branch it had laid by
    // its bed and brought it home again, 5,680 times in three journées).
    let near = i32::try_from(rules.needs.hands.near_tiles).unwrap_or(4);
    let home_at = |p: Pos| within(p, camp, near) || known.is_some_and(|k| within(p, k.at, near));
    if let Some(&(item, p, _)) =
        wood_lying(world, (here, sight, here))
            .iter()
            .find(|(item, p, g)| {
                *g <= room && !home_at(*p) && !handwork::too_heavy_for(world, mind, *item)
            })
    {
        return Some((WoodAt::Lying(item, p), p, worth));
    }
    // A place it remembers wood at, by its walk's detour: one a journée.
    if mind.fire.detoured == Some(super::today_u32(world)) {
        return None;
    }
    let side = place_side(rules);
    let here_key = super::place_of(here, side);
    let home = far(here, camp).isqrt();
    let (_, key) = mind
        .places
        .iter()
        .filter(|(key, p)| **key != here_key && p.wood.is_some_and(|(n, _)| n > 0))
        .map(|(&key, _)| {
            let c = place_centre(key, side);
            (far(here, c).isqrt() + far(c, camp).isqrt() - home, key)
        })
        .min_by_key(|&(detour, key)| (detour, key))?;
    Some((WoodAt::Place(key), place_centre(key, side), worth))
}

/// Taking the wood its weighing chose ([`wood_target`]).
pub(super) fn take_wood(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    at: WoodAt,
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Decision> {
    let body = world.body(id)?;
    let carried = wood_carried(world, body);
    mind.fire.wood.retain(|w| carried.contains(w));
    match at {
        WoodAt::Lying(item, p) => {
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
            Some(decision)
        }
        WoodAt::Place(key) => {
            mind.fire.detoured = Some(super::today_u32(world));
            news.push(News::Fire {
                body: id,
                act: FireAct::ToWood,
                at: world.tick().0,
            });
            Some(handwork::to_wood(
                id,
                place_centre(key, place_side(rules)),
                mind,
            ))
        }
    }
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
    let (left, _) = super::dark::night_ahead(world, mind);
    let night_left = left / per_minute;
    let covered = flames * u64::from(fire.wood);
    let felt = u64::from(mind.fire.felt.unwrap_or(1000));
    priced(
        rules,
        mind,
        cold_per_minute(world, rules, mind) * night_left.saturating_sub(covered).min(flames) * felt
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

/// The fires `mind` sees from `here` (lot P3, 15 December 2026): each
/// one burning or glowing within its campement (D64's chain, `camps`, as
/// its home is of it) kept with the journée, D62's perception
/// ([`World::burning_seen_from`]); a fire it believed that it now stands
/// near enough to see (its sight for plants) and does not, forgotten.
/// Nothing without the content's fire.
pub(super) fn see_fires(
    world: &World,
    rules: &Content,
    camps: &crate::campement::Campements,
    here: Pos,
    mind: &mut Mind,
) {
    if rules.burning.is_none() {
        return;
    }
    let chain = rules.needs.camps.chain_tiles;
    let Some(own) = camps.fire_by_chain(mind.ways.home, chain) else {
        mind.fire.alive.clear();
        return;
    };
    let ours = |p: Pos| camps.fire_by_chain(p, chain) == Some(own);
    let glows = world.burning_seen_from(here, rules);
    let sight = super::plant_sight_at(world, rules, here);
    mind.fire.alive.retain(|&(at, _)| {
        ours(at)
            && (glows.iter().any(|g| g.at == at)
                || (at.x - here.x).abs() > sight
                || (at.y - here.y).abs() > sight)
    });
    let day = super::today_u32(world);
    for g in glows.iter().filter(|g| ours(g.at)) {
        match mind.fire.alive.iter_mut().find(|(at, _)| *at == g.at) {
            Some(seen) => seen.1 = day,
            None => mind.fire.alive.push((g.at, day)),
        }
    }
}

/// Where it believes it lies warmest at its camp tonight and the warmth
/// it believes there, in thousandths of the night's cold spared (lot P3,
/// amended 15 December 2026, the project lead: « tout feu réchauffe »):
/// by the fire of its campement it believes alive nearest its home
/// ([`see_fires`]; its own as it last saw it from home, a fire still in
/// its kit burning at home tonight), at the
/// warmth it felt lying by flames (never felt: whole, the effect it
/// knows); with none, its home and nothing. Before, its own fire alone.
pub(super) fn camp_bed(mind: &Mind) -> (Pos, u32) {
    let home = mind.ways.home;
    let own = mind.fire.seen.filter(|s| s.alive).map(|s| s.at);
    own.into_iter()
        .chain(mind.fire.alive.iter().map(|&(at, _)| at))
        .min_by_key(|&at| (far(at, home), at.y, at.x))
        .map_or((home, 0), |at| {
            (at, u32::from(mind.fire.felt.unwrap_or(1000)).min(1000))
        })
}

/// The warmth it believes a bed at `at` finds tonight, in thousandths of
/// the night's cold spared (B, 15 December 2026): the warmth it felt lying
/// by flames ([`camp_bed`]'s) over the square of its distance in tiles
/// from the nearest fire it believes alive at its camp, the inverse square
/// law the world's warmth follows ([`World::warmth_permille`]); none
/// believed, nothing.
pub(super) fn warmth_at(mind: &Mind, at: Pos) -> u32 {
    let felt = u32::from(mind.fire.felt.unwrap_or(1000)).min(1000);
    let own = mind.fire.seen.filter(|s| s.alive).map(|s| s.at);
    own.into_iter()
        .chain(mind.fire.alive.iter().map(|&(f, _)| f))
        .map(|f| u32::try_from(far(at, f).max(1)).map_or(0, |d2| felt / d2))
        .max()
        .unwrap_or(0)
}

/// Whether `here` is at home (D70 amended 15 December 2026): within its
/// home's reach, or within its camp bed's ([`camp_bed`]), or within the
/// reach of the bed it chose tonight ([`super::bed::choose_tonight`]);
/// the one reach
/// read wherever « at home » is asked, by day or by night. Before, a bed
/// by a fire beyond its home's reach read as away, and the body walked
/// home and chose that bed again, all night; and each « at home » read
/// its own reach (study of the reaches, 15 December 2026).
pub(super) fn at_home(mind: &Mind, here: Pos) -> bool {
    home_reach(mind)(here)
}

/// [`at_home`] read of `mind` once, for places read while its mind is
/// borrowed elsewhere.
pub(super) fn home_reach(mind: &Mind) -> impl Fn(Pos) -> bool + use<> {
    let (home, bed) = (mind.ways.home, camp_bed(mind).0);
    let idea = mind.bed.idea.unwrap_or(bed);
    move |p: Pos| {
        let near = |at: Pos| (p.x - at.x).abs() <= HOME_TILES && (p.y - at.y).abs() <= HOME_TILES;
        near(home) || near(bed) || near(idea)
    }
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
    by_home(at, camp) && world.glow_seen(here, at, rules)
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
