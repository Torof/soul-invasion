//! Thinking and doing apart (the light brain, lot 3, 5 December 2026;
//! the plan `content/ai-reserve/review/vivarium/lot-5/plan-cerveau-leger-2026-12-05.md`,
//! « Penser et faire, séparés », and the design
//! `conception-cerveau-leger-3-2026-12-05.md` in the same folder).
//!
//! The project lead: « ce qu'on appelle des pensées, c'est des pensées
//! d'actes précis… cueillir, et on cueille, et même quand le buisson il est
//! cueilli… passer au suivant automatiquement… j'arrête de cueillir, qui
//! sera une nouvelle pensée ». A thought decides an activity; the body then
//! does it piece after piece with no thought, as routine action schemas
//! run without deliberation (Norman and Shallice 1986). The next piece is
//! the one the thought chose, by the same reading the thought would make
//! (the nearest plant of the corner it holds, the next mouthful of what it
//! carries, the next point of its way); the body sees none, or a bell
//! rings (its arms full, its store met, a need, the dark, a refusal of the
//! world, its group or its carer calling), and the mind thinks: the stop
//! is the one new thought. Nothing here is an order: no count of pieces,
//! no timer, no outcome written; each bell is a perception or a refusal.
//!
//! - **A corner**: plant after plant at the place it stands on, by its
//!   corner ([`super::corner_kept`]): the hand goes on until the corner
//!   yields less, the next plant does not pay its step, its arms are
//!   full or its store is met.
//! - **A meal**: mouthful after mouthful of what it carries while its
//!   hunger lasts (its `fed_under`).
//! - **Laying down** at its hearth's reserve, heap after heap, and
//!   **feeding a young one** mouthful after mouthful (D58).
//! - **A leg** of a walk by its map: at a point of its way that is not the
//!   last, in the light, nothing barring it, it walks to the next (the
//!   whole trip one thought). It looks around there, as at a thought: its
//!   memory of what it sees is kept, nothing is decided (the look while
//!   walking is the light brain's lot 5).
//! - **Behind its carer**: a young child keeping to its carer it sees walks
//!   behind her again when she sets off, with no thought ([`super::carer`]).
//!
//! The light brain's lot 4 (5 December 2026): a meal is also mouthful
//! after mouthful from its hearth's reserve or the food at its feet.
//!
//! **The evening limit** (lot A of the full objective, 6 December 2026;
//! the study `content/ai-reserve/review/vivarium/lot-5/etude-objectif-complet-2026-12-05.md`;
//! the project lead: « il faut virer les minuteries. Les minuteries, c'est
//! pas naturel, c'est pas une pensée, c'est pas une réalisation »). Every
//! activity that can take a body away from its camp carries a limit
//! ([`Limit`]), reckoned once as the thought sets it going, by the same
//! weighing that chose it: the moment staying stops being worth more than
//! its other choice then (Charnov's marginal value with a camp: the walk
//! home by its map, the dark, a night out counted), or, at the latest,
//! the moment its trip would end past the light. It is reckoned again only
//! on what the body perceives (its map learns something, its pace changes
//! with its fatigue), never on a clock; reaching it is a bell, and the
//! body thinks.

use super::{
    Decision, Doing, ELBOW_TILES, Land, Mind, PlaceKey, TripChoice, Why, carer, carried_believed,
    carried_food, carte, corner_kept, go_gather, light_left_tiles, light_left_umin, on_the_way,
    pasts, place_centre, place_of, place_open, place_side, place_to_gather_in_light, place_trip,
    pooling, read_place, seen_at_work, store, today, too_dark, way_back, within, worth_in_light,
};
use crate::content::Content;
use crate::{Body, BodyId, Intention, Pos, World};

/// The activity a thought set going (lot 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Going {
    /// Plant after plant in its corner, for this reason.
    Corner(Why),
    /// Mouthful after mouthful of what it carries.
    Meal,
    /// Heap after heap at its hearth's reserve.
    Lay,
    /// Mouthful after mouthful to a young one of its hearth.
    Feed,
    /// Point after point of its walk by its map, for this reason.
    Leg(Why),
    /// Behind its carer (a young child).
    Follow,
}

impl Going {
    /// Every kind, in the order of the measure ([`super::cost::Cost::pieces`]).
    pub(super) const KINDS: [&'static str; 6] = ["corner", "meal", "lay", "feed", "leg", "follow"];

    /// Its index in [`Going::KINDS`].
    pub(super) fn index(self) -> usize {
        match self {
            Going::Corner(_) => 0,
            Going::Meal => 1,
            Going::Lay => 2,
            Going::Feed => 3,
            Going::Leg(_) => 4,
            Going::Follow => 5,
        }
    }
}

/// What a thought's decision sets going, if anything (lot 3): read from
/// the decision and what the mind is about after it.
pub(super) fn set_going(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    decision: Option<&Decision>,
) {
    mind.going = decision.and_then(|d| going_of(world, rules, (id, here), mind, d));
    // The food lying at its feet it eats from, seen as it eats (lot 4).
    mind.eating = match decision.map(|d| &d.intention) {
        Some(&Intention::Eat { item, .. }) => lying_at_feet(world, here, item),
        _ => None,
    };
    mind.limit = world.body(id).and_then(|body| {
        let outing = outing_of(rules, mind, mind.going, decision)?;
        limit(world, rules, (body, here), mind, outing)
    });
}

fn going_of(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &Mind,
    d: &Decision,
) -> Option<Going> {
    let side = place_side(rules);
    match (&d.intention, mind.doing) {
        (Intention::Gather { .. }, Doing::Gathering(_))
        | (Intention::MoveTo { .. }, Doing::ToGather(_)) => Some(Going::Corner(d.why)),
        (Intention::Eat { item, .. }, _)
            if world
                .body(id)
                .is_some_and(|b| b.inventory().any(|i| i == *item)) =>
        {
            // Eating what it picked in the corner it stands in: eating
            // there until sated, picking again when its hands are empty.
            if mind.corner.is_some_and(|c| c.key == place_of(here, side)) {
                Some(Going::Corner(Why::Hunger))
            } else {
                Some(Going::Meal)
            }
        }
        // Eating from its hearth's reserve or what lies at its feet (the
        // light brain, lot 4): a meal too, mouthful after mouthful.
        (Intention::Eat { .. }, _) => Some(Going::Meal),
        (Intention::Follow { leader, .. }, Doing::Carer(c)) if *leader == c => Some(Going::Follow),
        (Intention::MoveTo { target, .. }, _)
            if mind
                .carte
                .walk
                .as_ref()
                .is_some_and(|w| w.point() == Some(*target)) =>
        {
            Some(Going::Leg(d.why))
        }
        _ => None,
    }
}

/// Whether `event`, heard by a mind whose body goes on with `going`, ends
/// a piece of it (lot 3): its body then does the next without a thought
/// ([`piece`]).
pub(super) fn ends_a_piece(going: Option<Going>, event: &crate::Event, doing: Doing) -> bool {
    use crate::Event;
    match (going, event) {
        (
            Some(Going::Corner(_)),
            Event::WorkStopped {
                why: crate::WorkEnd::Bare,
                ..
            },
        ) => matches!(doing, Doing::Gathering(_)),
        (Some(Going::Corner(_)), Event::BodyStopped { .. }) => matches!(doing, Doing::ToGather(_)),
        (Some(Going::Corner(Why::Hunger) | Going::Meal), Event::BodyAte { .. })
        | (Some(Going::Leg(_) | Going::Follow), Event::BodyStopped { .. }) => true,
        _ => false,
    }
}

/// What bounds an activity's evening limit ([`Limit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bound {
    /// Staying grew worth less than its other choice then: another place
    /// it knows (a corner), or nothing (a walk to a place whose trip is
    /// worth nothing any more). Its thought lets the corner or the place
    /// go and chooses again ([`super::decide`]).
    Worth,
    /// Its trip home from where the activity ends would end past the
    /// light: its thought weighs its plans to the next dawn
    /// ([`super::trip_turn`]), as at its point of no return.
    Light,
}

/// Where an activity away from its camp ends, as its limit reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Outing {
    /// Its corner, at the place it stands on.
    Corner,
    /// Where it stands: a meal.
    Here,
    /// A walk to `end`: to gather at the place `place`, if `Some`.
    To {
        end: crate::Pos,
        place: Option<PlaceKey>,
    },
}

/// The evening limit of an activity away from its camp (lot A of the full
/// objective, 6 December 2026): the tick it comes, what bounds it, the
/// activity it bounds and what the body perceived as it reckoned it (its
/// map's news, its pace).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Limit {
    /// The tick it comes; 0: past it already as the activity began.
    pub(super) at: u64,
    pub(super) bound: Bound,
    outing: Outing,
    seen: (u32, u32),
}

impl Limit {
    /// Reached at `now` (past it as it began, or come).
    pub(super) fn reached(self, now: u64) -> bool {
        now >= self.at
    }

    /// Reached at `now`, bounded by `bound`.
    pub(super) fn reached_by(self, now: u64, bound: Bound) -> bool {
        self.bound == bound && self.reached(now)
    }

    /// Come at `now` since it was reckoned (a bell): not past as it began.
    pub(super) fn rings(self, now: u64) -> bool {
        self.at > 0 && now >= self.at
    }
}

/// The activity a limit bounds, from what the thought set going and its
/// decision ([`set_going`]): `None` for a walk home, a child behind its
/// carer, laying down or feeding at its hearth, or no outing at all.
fn outing_of(
    rules: &Content,
    mind: &Mind,
    going: Option<Going>,
    decision: Option<&Decision>,
) -> Option<Outing> {
    match going {
        Some(Going::Leg(Why::Home | Why::Night) | Going::Follow | Going::Lay | Going::Feed) => {
            return None;
        }
        Some(Going::Corner(_)) => return Some(Outing::Corner),
        Some(Going::Meal) => return Some(Outing::Here),
        _ => {}
    }
    let Some(Decision {
        intention: Intention::MoveTo { target, .. },
        ..
    }) = decision
    else {
        return None;
    };
    let side = place_side(rules);
    let (end, place) = match mind.doing {
        Doing::ToPlace(key) => (place_centre(key, side), Some(key)),
        Doing::ToDrink(water) => (water.stand, None),
        Doing::ToEat(_, at) => (at, None),
        Doing::ToGather(aim) => (aim.at.tile(), None),
        Doing::Exploring(_) => (mind.leg.map_or(*target, |leg| leg.to), None),
        _ => return None,
    };
    Some(Outing::To { end, place })
}

/// What a limit reads of the body: its map's news, and its pace by steps
/// of a tenth (its fatigue felt a step further, or rested): reckoned again
/// when either changes.
fn seen_of(rules: &Content, body: &Body, mind: &Mind) -> (u32, u32) {
    (
        mind.carte.news(),
        body.condition().pace_percent(&rules.needs) / 10,
    )
}

/// The ticks `body` takes to walk `tiles` at its pace on the reference
/// ground, as its light left is read in tiles ([`light_left_tiles`]).
fn walk_ticks(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm_per_s = super::paced_cm(rules, body, rules.movement.walk_speed_cm_per_s).max(1);
    tiles.saturating_mul(100) / cm_per_s * u64::from(world.calendar().ticks_per_second())
}

/// The evening limit of `outing` for `body` at `here` (lot A of the full
/// objective; the study's §2.3): `None` at its camp or with the trips'
/// choices off.
///
/// - **By the light**, at the latest: the moment the light left is its
///   walk home by its map ([`Mind::walk_home`]) from where it will stand
///   then, at its pace: where it stands for a corner or a meal; along its
///   walk, its walk home read in a line from where it stands to where the
///   walk ends, then from there. Past it as it begins when its walk home
///   from where it stands already takes the light. It replaces the point
///   of no return as the bell of an activity (lot 3: reckoned walking
///   straight away from its camp, again at each hour reached; a first
///   tour of this lot took the walk's end alone, and weighed the plans of
///   a far walk as it set off: more nights out, more bodies lost).
/// - **By its worth**, before that if it comes first: the same weighing
///   that chose the activity ([`super::worth_in_light`]: what the load
///   gives in the light left, its effort, the walk home by its map, the
///   dark on it as it believes it, or a night out), made for a later
///   moment, the light left being the one thing that surely changes with
///   the hour. A corner: the moment it is worth less than it expected of
///   the place and less than the best other place it knows then
///   ([`super::place_to_gather`]), as its thought weighs it ([`super::goal`]).
///   A walk to a place: the moment that trip, from where it will stand
///   then, is worth nothing (the zero line of a choice). The worth falls
///   as the light goes: the moment is found by halves, to the game minute.
///   Worth less already as it chose: it chose knowing it, and the light
///   bounds it.
pub(super) fn limit(
    world: &World,
    rules: &Content,
    (body, here): (&Body, crate::Pos),
    mind: &mut Mind,
    outing: Outing,
) -> Option<Limit> {
    if !rules.needs.trips.on() || within(here, mind.ways.home, super::HOME_TILES) {
        return None;
    }
    let now = world.tick().0;
    let seen = seen_of(rules, body, mind);
    let (end, place) = match outing {
        Outing::Corner | Outing::Here => (here, None),
        Outing::To { end, place } => (end, place),
    };
    let there = if end == here {
        0
    } else {
        mind.walk_cost(world, rules, (here, end))
    };
    let (home_here, home) = (mind.walk_home(rules, here), mind.walk_home(rules, end));
    let light_tiles = light_left_tiles(world, rules, body);
    let past = Limit {
        at: 0,
        bound: Bound::Light,
        outing,
        seen,
    };
    if home_here >= light_tiles {
        return Some(past);
    }
    // Its walk home from where it will stand, read in a line from where it
    // stands now to where its walk ends, then from there: the light left
    // falls as it walks, a tile a tile walked (the study's « point de
    // non-retour », along its own way, not straight away from its camp).
    let (l, d, h0, he) = (
        i128::from(light_tiles),
        i128::from(there),
        i128::from(home_here),
        i128::from(home),
    );
    let grows = d + he - h0;
    let on_the_way = (d > 0 && grows > 0)
        .then(|| (l - h0) * d / grows)
        .filter(|&walked| walked <= d);
    let walked = on_the_way.unwrap_or(l - he).max(1);
    let by_light = now
        + walk_ticks(
            world,
            rules,
            body,
            u64::try_from(walked).unwrap_or(u64::MAX),
        );
    let light = Limit {
        at: by_light,
        ..past
    };
    match by_worth(world, rules, here, mind, (outing, place), (now, by_light)) {
        Some(at) => Some(Limit {
            at,
            bound: Bound::Worth,
            ..light
        }),
        None => Some(light),
    }
}

/// Whether staying is worth less than its other choice at a tick to come
/// ([`by_worth`]).
type Worse<'a> = Box<dyn Fn(&mut Mind, u64) -> bool + 'a>;

/// The tick, after `now` and before `by_light`, at which the activity
/// `outing` (to gather at `place`) grows worth less than its other choice
/// ([`limit`], by its worth); `None` if it does not by then, or was
/// already as it chose it.
fn by_worth(
    world: &World,
    rules: &Content,
    here: crate::Pos,
    mind: &mut Mind,
    (outing, place): (Outing, Option<PlaceKey>),
    (now, by_light): (u64, u64),
) -> Option<u64> {
    // The light left at a tick to come, as the sky will show it.
    let per_day = u128::from(world.calendar().ticks_per_day().max(1));
    let light_now = light_left_umin(world, rules);
    let light_at = move |t: u64| {
        let gone = u128::from(t - now) * 1_440_000_000 / per_day;
        light_now.saturating_sub(u64::try_from(gone).unwrap_or(u64::MAX))
    };
    let side = place_side(rules);
    let worse: Worse<'_> = match (outing, place) {
        (Outing::Corner, _) => {
            let c = mind.corner?;
            Box::new(move |mind: &mut Mind, t: u64| {
                let light = light_at(t);
                let (load, share, to, tiles, home) = c.trip;
                let worth =
                    worth_in_light(world, rules, mind, (load, share), (to, tiles, home), light);
                let met = mind
                    .expected
                    .is_some_and(|(k, expected)| k == c.key && worth >= expected);
                !met && place_to_gather_in_light(
                    world,
                    rules,
                    (here, side, Some(c.key)),
                    mind,
                    light,
                )
                .is_some_and(|(_, better)| better > worth)
            })
        }
        (Outing::To { .. }, Some(key)) => {
            let (load, share, at, (there, home)) = mind
                .places
                .get(&key)
                .and_then(|p| place_trip(world, rules, mind, (here, key, side), p))?;
            let tile_umin = u128::from(mind.tile_umin.max(1));
            Box::new(move |mind: &mut Mind, t: u64| {
                // Walking on, it stands nearer the place then.
                let gone = u128::from(t - now) * 1_440_000_000 / per_day;
                let walked = u64::try_from(gone / tile_umin).unwrap_or(u64::MAX);
                let worth = worth_in_light(
                    world,
                    rules,
                    mind,
                    (load, share),
                    (at, there.saturating_sub(walked), home),
                    light_at(t),
                );
                worth <= 0
            })
        }
        _ => return None,
    };
    if !worse(mind, by_light) || worse(mind, now + 1) {
        return None;
    }
    // By halves: worth no less at `lo`, worse at `hi`.
    let minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let (mut lo, mut hi) = (now + 1, by_light);
    while hi - lo > minute {
        let half = lo + (hi - lo) / 2;
        if worse(mind, half) {
            hi = half;
        } else {
            lo = half;
        }
    }
    Some(hi)
}

/// Whether its evening limit still holds at a piece (lot A of the full
/// objective): reached, it thinks (`false`); reckoned again only when what
/// it reads changed (its map learnt something, its pace changed a step
/// with its fatigue), never on the clock.
pub(super) fn limit_holds(
    world: &World,
    rules: &Content,
    (body, here): (&Body, crate::Pos),
    mind: &mut Mind,
) -> bool {
    let Some(l) = mind.limit else {
        return true;
    };
    let now = world.tick().0;
    if l.reached(now) {
        return false;
    }
    if l.seen != seen_of(rules, body, mind) {
        mind.limit = limit(world, rules, (body, here), mind, l.outing);
        return !mind.limit.is_some_and(|l| l.reached(now));
    }
    true
}

/// The next piece of what `id`'s body goes on with, or `None`: it sees
/// none, or a bell rang, and it thinks (lot 3). The piece is what its
/// thought would decide by the same reading; it passes through the same
/// steps a thought's decision passes through, and any of them changing it
/// makes a thought of it.
pub(super) fn piece(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
) -> Option<Decision> {
    let going = mind.going?;
    let here = body.pos();
    let (thirsty, _, hungry, asleep, _) = pasts(world, rules, id, mind.past.2);
    if asleep || mind.resting.is_some() || mind.lost_dark.is_some() {
        return None;
    }
    if !limit_holds(world, rules, (body, here), mind) {
        return None;
    }
    let decision = match going {
        Going::Corner(why) => corner(world, rules, land, (id, body), mind, why, (thirsty, hungry))?,
        Going::Meal => return meal(world, rules, land, (id, body), mind, (thirsty, hungry)),
        Going::Lay => {
            if thirsty || hungry {
                return None;
            }
            let camp = mind.ways.home;
            let at_home =
                within(here, camp, super::HOME_TILES) || pooling::at_reserve_walked_to(here, mind);
            if !at_home {
                return None;
            }
            let night =
                too_dark(world, rules, here) || world.sleep_holds(body, rules) == Some(true);
            return pooling::put_down(
                world,
                rules,
                land.reserves,
                (id, body, night),
                mind,
                land.news,
            );
        }
        Going::Feed => {
            if thirsty {
                return None;
            }
            return pooling::feed_young(world, rules, land.reserves, (id, body, here), mind);
        }
        Going::Leg(why) => leg(world, rules, (id, here), mind, why)?,
        Going::Follow => {
            if thirsty || hungry || too_dark(world, rules, here) {
                return None;
            }
            let fed = pooling::fed_by_hearth(world, rules, land.reserves, body);
            return carer::behind_again(world, rules, (id, body, here), mind, fed);
        }
    };
    passes(world, rules, land, (id, body), mind, decision)
}

/// The next mouthful of its meal (lot 3; the light brain's lot 4 for the
/// hearth and the ground), what its thought would eat, in the same order:
/// hungry and not thirsty, from its hearth's reserve where it stands at it
/// (D58: the heap it believes spoils first, the young first unless its
/// hunger gives way), else from what it carries, else from the food lying
/// at its feet it was eating, still there. The next heap of the reserve
/// some steps away, or nothing left to eat at hand: it thinks.
fn meal(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    (thirsty, hungry): (bool, bool),
) -> Option<Decision> {
    if !hungry || thirsty {
        return None;
    }
    let here = body.pos();
    let eat = |item| Decision {
        intention: Intention::Eat { body: id, item },
        why: Why::Hunger,
    };
    match pooling::eat_at_hearth(
        world,
        rules,
        (land.reserves, land.news),
        (id, body, here),
        mind,
    ) {
        Some(d) if matches!(d.intention, Intention::Eat { .. }) => return Some(d),
        Some(_) => return None,
        None => {}
    }
    if let Some(item) = carried_food(world, rules, id) {
        if mind.hearth_carried_kj > 0 {
            mind.hearth_meal = Some(world.tick().0);
        }
        mind.doing = Doing::Nothing;
        return Some(eat(item));
    }
    let item = mind.eating.filter(|&item| {
        lying_at_feet(world, here, item).is_some()
            && !world.is_spoiled(item, rules)
            && land.reserves.camp_holding(item).is_none()
    })?;
    mind.doing = Doing::Nothing;
    Some(eat(item))
}

/// `item`, if it lies on the ground within its reach from `here` (the
/// tile or one beside it): what a body eating there sees.
fn lying_at_feet(world: &World, here: Pos, item: crate::ItemId) -> Option<crate::ItemId> {
    let at = world.item(item)?.pos()?;
    ((at.x - here.x).abs() <= 1 && (at.y - here.y).abs() <= 1).then_some(item)
}

/// The steps a thought's walk passes through ([`super::Brains::think`]):
/// its rest weighed, a trunk's foot, its map's way, its carer's leash, a
/// walk refused at its feet. Any changing it, `None`: it thinks.
fn passes(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    decision: Decision,
) -> Option<Decision> {
    let here = body.pos();
    // A rest weighed again only when its last weighing said so (its
    // agenda), not at each piece.
    if mind.rest_due.is_none_or(|at| world.tick().0 >= at) {
        let rested = super::rest_or_walk(
            world,
            rules,
            (id, body),
            mind,
            Some(decision.clone()),
            land.news,
        )?;
        if rested != decision {
            // It sat to rest: what its thought would have done, by its body.
            return Some(rested);
        }
    }
    let d = super::beside_trunk(world, rules, here, decision);
    let d = super::by_known_way(world, rules, here, mind, d);
    let leashed = carer::leashed(world, rules, (here, mind), Some(d.clone()))?;
    if leashed != d {
        return None;
    }
    let kept = super::not_again(world, rules, (id, body), mind, d.clone())?;
    (kept == d).then_some(d)
}

/// The next piece of its gathering (lot 3), what its thought reads with
/// no other thing in the way: come to the plant it walked to, it gathers
/// from it while it holds as its thought chose it; a plant done, the
/// nearest of the corner it holds. Gathering for its store: not thirsty
/// nor hungry, its arms not full, its store not met. Gathering to eat
/// (`Why::Hunger`): while its hunger lasts, it eats what it picked, and
/// picks again when its hands are empty; sated, it thinks.
fn corner(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    why: Why,
    (thirsty, hungry): (bool, bool),
) -> Option<Decision> {
    let here = body.pos();
    let to_eat = why == Why::Hunger;
    if thirsty
        || hungry != to_eat
        || body.work().is_some()
        || body.making().is_some()
        || mind.carer.called
        || too_dark(world, rules, here)
        || world.sleep_holds(body, rules) == Some(true)
    {
        return None;
    }
    let day = today(world);
    if mind
        .out
        .is_some_and(|(d, c)| d == day && c == TripChoice::Home)
        || pooling::fed_by_hearth(world, rules, land.reserves, body)
    {
        return None;
    }
    if to_eat && let Some(item) = carried_food(world, rules, id) {
        if mind.hearth_carried_kj > 0 {
            mind.hearth_meal = Some(world.tick().0);
        }
        mind.doing = Doing::Nothing;
        return Some(Decision {
            intention: Intention::Eat { body: id, item },
            why: Why::Hunger,
        });
    }
    mind.room_g = body.food_room_g(&rules.movement);
    if mind.room_g == 0 {
        return None;
    }
    if !to_eat {
        // Its store met, it gathers no more (as its thought reads it).
        store::refresh_store(world, rules, id, mind);
        let wanted = if mind.stores.need_how().is_none() {
            u64::MAX
        } else {
            mind.stores.wanted() + mind.hearth_owed()
        };
        let carried = carried_believed(world, rules, id, &mind.stores);
        let full = carried >= wanted
            || carried + pooling::known_share_kj(world, rules, land.reserves, mind) >= wanted;
        if full && !on_the_way(world, land.groups, id, mind) {
            return None;
        }
    }
    let now = world.tick().0;
    let side = place_side(rules);
    let taken = seen_at_work(world, rules, id, here);
    // Come to the plant it walked to: within its reach, still as its
    // thought chose it ([`super::goal`]), it gathers; short of its reach,
    // its thought reads what stopped it ([`super::stopped_short`]).
    if let Doing::ToGather(aim) = mind.doing {
        let (dx, dy) = (
            i64::from(body.at().x - aim.at.x),
            i64::from(body.at().y - aim.at.y),
        );
        if dx * dx + dy * dy > super::GATHER_REACH_MM * super::GATHER_REACH_MM
            || taken.contains(&aim.key)
            || mind.left_alone.get(&aim.key).is_some_and(|&t| now < t)
            || !place_open(
                world,
                rules,
                mind,
                (place_of(aim.at.tile(), side), side, here),
            )
        {
            return None;
        }
        let bears = mind.seasons.now(aim.kind)?;
        let gives = rules.crops[bears.crop].gives.as_str();
        return go_gather(world, rules, id, mind, super::Target { aim, gives }, why);
    }
    if !matches!(mind.doing, Doing::Gathering(_) | Doing::Nothing) {
        return None;
    }
    let key = place_of(here, side);
    if mind.corner.is_none_or(|c| c.key != key)
        || !place_open(world, rules, mind, (key, side, here))
    {
        return None;
    }
    let picks = corner_picks(world, rules, land, mind, &taken, (key, now, here))?;
    let (aim, bears, _) = corner_kept(mind, &picks, (key, here))?;
    let gives = rules.crops[bears.crop].gives.as_str();
    go_gather(world, rules, id, mind, super::Target { aim, gives }, why)
}

/// The plants of its corner as it sees them now (lot 3): those it read
/// when it weighed its corner, what is left on each seen afresh; the
/// place read again only when it holds none, or a new crop came.
fn corner_picks(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    mind: &mut Mind,
    taken: &[(crate::map::ChunkPos, crate::crops::Source)],
    (key, now, here): (super::PlaceKey, u64, Pos),
) -> Option<Vec<(super::Aim, super::Bears, u32)>> {
    if let Some(picks) = super::corner_plants_now(world, land.food, mind, taken, (key, now)) {
        return Some(picks);
    }
    let picks = read_place(
        world,
        rules,
        (land.food, land.bearers),
        mind,
        taken,
        (key, now, here),
    )?
    .picks;
    super::keep_corner_plants(mind, &picks);
    Some(picks)
}

/// The next point of its walk by its map (lot 3): stopped at the point it
/// walked to, not the last, or short of it, in the light, nothing barring
/// it (a need crossing its threshold wakes it on the way); its group not
/// leading it.
fn leg(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    why: Why,
) -> Option<Decision> {
    if too_dark(world, rules, here)
        || mind.blocked.is_some()
        || !mind.stopped
        || super::plan_today(world, mind).is_some_and(|p| p.leader.is_some())
    {
        return None;
    }
    // At its last point it came where it went: it thinks. Short of the
    // point it walked to, nothing barring it (the world planned its walk
    // as far as it sees), it walks on to it, as its thought would.
    let walk = mind.carte.walk.as_ref()?;
    let point = walk.point()?;
    if within(here, point, ELBOW_TILES) && walk.next + 1 >= walk.points.len() {
        return None;
    }
    let goal = walk.goal;
    let target = match (goal, mind.doing) {
        (carte::Goal::Home(camp), Doing::Home) if camp == mind.ways.home => {
            let at = super::point_reached(mind, here);
            let mut next = way_back(world, rules, mind, (here, camp, at));
            while let Some(t) = next
                && t == here
                && t != camp
            {
                next = way_back(world, rules, mind, (here, camp, false));
            }
            next?
        }
        (carte::Goal::Place(key), Doing::ToPlace(k)) if k == key => {
            let side = place_side(rules);
            if !place_open(world, rules, mind, (key, side, here)) {
                return None;
            }
            super::point_reached(mind, here);
            mind.carte.walk.as_ref()?.point()?
        }
        (
            carte::Goal::Spot(spot),
            Doing::ToDrink(_) | Doing::ToEat(..) | Doing::ToGather(_) | Doing::Exploring(_),
        ) => {
            super::point_reached(mind, here);
            // Its map's way to the spot, taken up where it stands
            // ([`super::by_known_way`], in [`passes`]).
            spot
        }
        _ => return None,
    };
    if target == here {
        return None;
    }
    Some(Decision {
        intention: Intention::MoveTo { body: id, target },
        why,
    })
}
