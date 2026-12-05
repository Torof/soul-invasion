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

use super::{
    Decision, Doing, ELBOW_TILES, Land, Mind, TripChoice, Why, carer, carried_believed,
    carried_food, carte, corner_kept, go_gather, on_the_way, pasts, place_of, place_open,
    place_side, pooling, read_place, seen_at_work, store, today, too_dark, way_back, within,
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
    /// Thing after thing its hands let go (lot 4): what they no longer
    /// keep, laid down one a tick.
    Hands,
    /// A walk to do something there, for this reason (lot 4): to the
    /// water to drink, to its hearth's reserve to eat or lay down, to
    /// food lying in its sight to eat it. Come there, it does it.
    Walk(Why),
}

impl Going {
    /// Every kind, in the order of the measure ([`super::cost::Cost::pieces`]).
    /// The last is a drink taken on the way of any of them (lot 4).
    pub(super) const KINDS: [&'static str; 9] = [
        "corner", "meal", "lay", "feed", "leg", "follow", "hands", "walk", "drink",
    ];

    /// The index of a drink in [`Going::KINDS`].
    pub(super) const DRINK: usize = 8;

    /// Its index in [`Going::KINDS`].
    pub(super) fn index(self) -> usize {
        match self {
            Going::Corner(_) => 0,
            Going::Meal => 1,
            Going::Lay => 2,
            Going::Feed => 3,
            Going::Leg(_) => 4,
            Going::Follow => 5,
            Going::Hands => 6,
            Going::Walk(_) => 7,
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
    // The food lying at its feet it eats from, seen as it eats.
    mind.eating = match decision.map(|d| &d.intention) {
        Some(&Intention::Eat { item, .. }) => lying_at_feet(world, here, item),
        _ => None,
    };
    mind.leave_by = mind
        .going
        .zip(world.body(id))
        .and_then(|(g, body)| leave_hour(back_before_dark(world, rules, (body, here), mind, g)));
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
        // A thing let go by its hands (D57): the next one too, a tick
        // later, with no thought (lot 4).
        (Intention::Drop { .. }, _) if d.why == Why::Hands => Some(Going::Hands),
        (Intention::MoveTo { target, .. }, _) if leg_of(mind, *target) => Some(Going::Leg(d.why)),
        // A walk to a place to gather there (lot 4): come there, its hand
        // goes to the plant it chooses there.
        (Intention::MoveTo { .. }, Doing::ToPlace(_)) => Some(Going::Corner(d.why)),
        // A walk to do something there (lot 4).
        (Intention::MoveTo { target, .. }, Doing::ToDrink(place)) if *target == place.stand => {
            Some(Going::Walk(d.why))
        }
        (Intention::MoveTo { target, .. }, Doing::ToReserve(at) | Doing::ToEat(_, at))
            if *target == at =>
        {
            Some(Going::Walk(d.why))
        }
        _ => None,
    }
}

/// Whether a walk to `target` is a leg of its walk by its map: to the
/// point it walks to; or, walking home by its map and searching no way
/// round, to a tile by that point (lot 4: a point by a trunk is stood
/// beside, [`super::beside_trunk`]; before, such a leg was a thought).
fn leg_of(mind: &Mind, target: Pos) -> bool {
    mind.carte.walk.as_ref().is_some_and(|w| {
        w.point() == Some(target)
            || mind.doing == Doing::Home
                && w.goal == carte::Goal::Home(mind.ways.home)
                && mind.detour.is_none()
                && w.point().is_some_and(|p| within(target, p, ELBOW_TILES))
    })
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
        (Some(Going::Corner(_)), Event::BodyStopped { .. }) => {
            matches!(doing, Doing::ToGather(_) | Doing::ToPlace(_))
        }
        (Some(Going::Corner(Why::Hunger) | Going::Meal), Event::BodyAte { .. })
        | (Some(Going::Leg(_) | Going::Follow | Going::Walk(_)), Event::BodyStopped { .. }) => true,
        // A drink taken on the way of what it is about (lot 4).
        (Some(g), Event::BodyDrank { .. }) => !matches!(g, Going::Follow),
        _ => false,
    }
}

/// Back before dark (the light brain, lot 3): the hour an activity away
/// from its camp expects the body to leave to be home before the dark,
/// from its own walk home by its map ([`Mind::walk_home`]) and the light
/// it expects ([`super::past_no_return_by`]), reckoned once, as one plans
/// a day's outing: `Err` with that hour, `Ok` when it is already past it
/// (its thought weighed its plans to the next dawn then,
/// [`super::trip_turn`]); `None` for a walk home, a child behind its
/// carer, or at its camp. The clock
/// reaching that hour is a bell; so is its walk home changing, which a
/// leg's walk reckons again. It replaces the hourly choice of a place
/// that weighed the dark before (D53, S8), and is no order: its own
/// expectation of its plan.
pub(super) fn back_before_dark(
    world: &World,
    rules: &Content,
    (body, here): (&Body, Pos),
    mind: &Mind,
    going: Going,
) -> Option<Result<(), u64>> {
    if matches!(
        going,
        Going::Leg(Why::Home | Why::Night)
            | Going::Follow
            | Going::Lay
            | Going::Feed
            | Going::Hands
            | Going::Walk(_)
    ) || !rules.needs.trips.on()
        || within(here, mind.ways.home, super::HOME_TILES)
    {
        return None;
    }
    let way = mind.walk_home(rules, here);
    Some(super::past_no_return_by(world, rules, body, way))
}

/// The hour kept in its plan ([`Mind::leave_by`]): its hour to leave; 0
/// when it was past it already as it chose: from then on each piece is a
/// thought again, its plans to the next dawn weighed afresh as the light
/// goes (the second tour of lot 3: past its hour, one weighing for the
/// rest of the activity left 49 of 185 bodies lost in the dark on seed
/// 503, gathering on till the dark and then walking home in it).
fn leave_hour(reckoned: Option<Result<(), u64>>) -> Option<u64> {
    reckoned.map(|r| r.err().unwrap_or(0))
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
    // Back before dark: at its hour (the clock against its plan, nothing
    // weighed between), or at each leg's end (its walk home changes), it
    // reckons again: past it, it thinks; else the next hour is kept.
    let at_hour = mind.leave_by.is_some_and(|at| world.tick().0 >= at);
    if at_hour || matches!(going, Going::Leg(_)) {
        let reckoned = back_before_dark(world, rules, (body, here), mind, going);
        if reckoned == Some(Ok(())) {
            return None;
        }
        mind.leave_by = leave_hour(reckoned);
    }
    // Thirsty with water at hand, it drinks, and goes on with what it is
    // about (the light brain, lot 4): the drink is one piece of it, as a
    // reflex (D60: at the water it drinks); away from water, its thirst
    // rings and it thinks.
    if thirsty
        && !matches!(going, Going::Follow)
        && let Some(water) = super::water_by(world.map(), here)
    {
        if matches!(mind.doing, Doing::ToDrink(_)) {
            // Come to the water it walked to: there.
            mind.doing = Doing::Nothing;
        }
        return Some(Decision {
            intention: Intention::Drink {
                body: id,
                at: water,
            },
            why: Why::Thirst,
        });
    }
    let decision = match going {
        Going::Corner(why) => corner(world, rules, land, (id, body), mind, why, (thirsty, hungry))?,
        Going::Meal => return meal(world, rules, land, (id, body), mind, (thirsty, hungry)),
        Going::Lay => return lay(world, rules, land, (id, body), mind, (thirsty, hungry)),
        Going::Walk(_) => return walked(world, rules, land, (id, body), mind, (thirsty, hungry)),
        Going::Feed => {
            if thirsty {
                return None;
            }
            return pooling::feed_young(world, rules, land.reserves, (id, body, here), mind);
        }
        Going::Leg(why) => leg(world, rules, (id, here), mind, why)?,
        Going::Hands => {
            if thirsty || hungry || too_dark(world, rules, here) || mind.carer.called {
                return None;
            }
            let next = super::handwork::let_go_next(world, rules, id, mind)?;
            let at = world.tick().0 + 1;
            mind.wake_at = Some(mind.wake_at.map_or(at, |w| w.min(at)));
            return Some(next);
        }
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

/// The next heap it lays at its hearth's reserve (lot 3), not thirsty
/// nor hungry, at its camp or the reserve it walked to.
fn lay(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    (thirsty, hungry): (bool, bool),
) -> Option<Decision> {
    if thirsty || hungry {
        return None;
    }
    let here = body.pos();
    let camp = mind.ways.home;
    let at_home =
        within(here, camp, super::HOME_TILES) || pooling::at_reserve_walked_to(here, mind);
    if !at_home {
        return None;
    }
    let night = too_dark(world, rules, here) || world.sleep_holds(body, rules) == Some(true);
    pooling::put_down(
        world,
        rules,
        land.reserves,
        (id, body, night),
        mind,
        land.news,
    )
}

/// Come where it walked to do something (lot 4), it does it: at its
/// hearth's reserve, hungry, it eats there (its meal); else it lays down
/// what it brought (its laying); at the food it walked to, hungry, it
/// eats it. Stopped short, barred, or nothing to do there: it thinks. A
/// drink at the water it walked to is the drink of [`piece`].
fn walked(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    (thirsty, hungry): (bool, bool),
) -> Option<Decision> {
    if !mind.stopped || mind.blocked.is_some() || thirsty {
        return None;
    }
    let here = body.pos();
    match mind.doing {
        Doing::ToReserve(at) if within(here, at, 1) => {
            let going = if hungry { Going::Meal } else { Going::Lay };
            let decision = if hungry {
                meal(world, rules, land, (id, body), mind, (thirsty, hungry))
            } else {
                lay(world, rules, land, (id, body), mind, (thirsty, hungry))
            }?;
            mind.going = Some(going);
            Some(decision)
        }
        Doing::ToEat(item, at) if hungry && within(here, at, 1) => {
            let item = lying_at_feet(world, here, item).filter(|&item| {
                !world.is_spoiled(item, rules) && land.reserves.camp_holding(item).is_none()
            })?;
            mind.doing = Doing::Nothing;
            mind.going = Some(Going::Meal);
            mind.eating = Some(item);
            Some(Decision {
                intention: Intention::Eat { body: id, item },
                why: Why::Hunger,
            })
        }
        _ => None,
    }
}

/// The next mouthful of its meal (lot 3; lot 4 for the hearth and the
/// ground), what its thought would eat, in the same order: hungry and not
/// thirsty, from its hearth's reserve where it stands at it (D58: the
/// heap it believes spoils first, the young first unless its hunger gives
/// way), else from what it carries, else from the food lying at its feet
/// it was eating, still there. The next heap of the reserve some steps
/// away, or nothing left to eat at hand: it thinks.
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
    // Come to the place it walked to (lot 4): the plant it chooses there,
    // as its thought would ([`super::goal`]: the place read, what it sees
    // there against what it expected); another place to go to, a plan of
    // its group, or stopped short: it thinks.
    if let Doing::ToPlace(key) = mind.doing {
        if !mind.stopped
            || mind.blocked.is_some()
            || !super::at_place(here, key, side)
            || super::plan_today(world, mind).is_some()
        {
            return None;
        }
        let (goal, _) = super::goal(world, rules, land.food, land.bearers, (id, here), mind, now);
        let Some(super::Goal::Plant(target)) = goal else {
            return None;
        };
        return go_gather(world, rules, id, mind, target, why);
    }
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
