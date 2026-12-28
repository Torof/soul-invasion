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
//!   corner ([`corner_next`]): the hand goes on until the corner
//!   yields less, the next plant does not pay its step, its arms are
//!   full or its store is met.
//! - **A meal**: mouthful after mouthful of what it carries while its
//!   room to eat lasts.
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
//! - **Its hands** (lot E, 6 December 2026, the project lead: « une
//!   pensée qui va avoir 5 conséquences plutôt que 500 pensées qui ne
//!   vont pas avoir de conséquences »): the things it lets go, one after
//!   the other, and the things it lays down or takes up for the gesture
//!   its thought chose, then the gesture itself
//!   ([`super::handwork::hands_piece`]). What the gesture gives, the
//!   things let go all gone, or anything else its hands would choose
//!   wakes its mind.
//!
//! - **A search for food** (lot C of the wakes, 6 December 2026, the
//!   project lead: « je vais jusque-là pour trouver ça, sinon
//!   demi-tour »; Simon's satisficing): the thought that sets off to look
//!   for food fixes what it looks for (food, from its hunger), how far (the
//!   hour it set itself for its outing, [`super::clock`], reckoned again
//!   from each leg's end) and the way (the least known); the walk of its
//!   leg is a piece while nothing it sees looks like food
//!   ([`super::look_on`]). A find, a surprise, its hour or the leg's end
//!   wakes its mind (21 December 2026: before, the next leg too was a
//!   piece).
//!
//! No activity keeps an hour of its own (step 3 of the core refound, 7
//! December 2026): the hour the body set itself for its outing rings for
//! all of them ([`super::clock`]).

use super::cost::CornerEnd;
use super::{
    Aim, Bears, Decision, Doing, ELBOW_TILES, Land, Mind, PlaceKey, Target, Why, carer,
    carried_believed, carried_food, carte, clock, far, go_gather, handwork, kj_of_an_hour, load,
    on_the_way, pays, place_centre, place_of, place_open, place_side, pooling, read_place,
    seen_at_work, store, today, too_dark, way_back, within,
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
    /// Thing after thing let go, laid down or taken up by its hands, and
    /// the gesture they were cleared for (lot E).
    Hands,
    /// Leg after leg of a search for food, while nothing it sees looks
    /// like food (lot C of the wakes).
    Look,
}

impl Going {
    /// Every kind, in the order of the measure ([`super::cost::Cost::pieces`]).
    pub(super) const KINDS: [&'static str; 8] = [
        "corner", "meal", "lay", "feed", "leg", "follow", "hands", "look",
    ];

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
            Going::Look => 7,
        }
    }
}

/// What a thought's decision sets going, if anything (lot 3): the
/// activity the decision chose and wrote in its objective slot
/// ([`super::objective`], step 2 of the core refound, 7 December 2026:
/// before, it was guessed after the decision from its order and what the
/// mind was about).
pub(super) fn set_going(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    decision: Option<&Decision>,
) {
    // The activity its decision chose, as the decision wrote it in its
    // objective slot ([`super::objective`]); none without a decision.
    mind.going = decision.and_then(|d| mind.slot.chosen(d));
    // The food lying at its feet it eats from, seen as it eats (lot 4).
    mind.eating = match decision.map(|d| &d.intention) {
        Some(&Intention::Eat { item, .. }) => lying_at_feet(world, here, item),
        _ => None,
    };
    // Going elsewhere for it, it sets its hour from there (step 3 of the
    // core refound, [`clock::going_to`]): « en fait je vais aller
    // ailleurs ».
    if let Some(to) = mind.going.and_then(|g| where_to(rules, here, mind, g))
        && let Some(body) = world.body(id)
    {
        clock::going_to(world, rules, body, mind, to);
    }
}

/// Where the activity `going` takes the body, for the hour it sets
/// itself ([`clock`]): its corner, the place or spot its walk goes to, or
/// where it stands for a search; `None` for an activity at hand or a walk
/// home.
fn where_to(rules: &Content, here: Pos, mind: &Mind, going: Going) -> Option<Pos> {
    match going {
        Going::Corner(_) => Some(
            mind.corner
                .map_or(here, |c| place_centre(c.key, place_side(rules))),
        ),
        Going::Leg(why) if !matches!(why, Why::Home | Why::Night) => {
            match mind.carte.walk.as_ref().map(|w| w.goal) {
                Some(carte::Goal::Place(key)) => Some(place_centre(key, place_side(rules))),
                Some(carte::Goal::Spot(spot)) => Some(spot),
                _ => None,
            }
        }
        Going::Look => Some(here),
        Going::Leg(_) | Going::Meal | Going::Lay | Going::Feed | Going::Follow | Going::Hands => {
            None
        }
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
        | (Some(Going::Leg(_) | Going::Follow | Going::Look), Event::BodyStopped { .. }) => true,
        _ => false,
    }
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
    // No line of thirst or hunger ends a piece (lot P2 of the thought): a
    // need that rises wakes it by its value ([`super::shadow::Glance`]).
    // Eating or looking for food goes on while its hunger lasts and its
    // stomach has room (lot 1d follow-up: a full stomach, felt, ends it).
    let sated = !body.condition().can_eat(&rules.needs);
    if body.condition().asleep || mind.resting.is_some() || mind.lost_dark.is_some() {
        return ended(mind, CornerEnd::AsleepOrResting);
    }
    // Past the hour it set itself for its outing and not yet weighed (the
    // glance rang it asleep or in the dark), a piece of an activity out
    // there is a thought ([`clock`]); a walk home, its carer, its hearth or
    // its hands, none.
    let out_there = matches!(going, Going::Corner(_) | Going::Meal | Going::Look)
        || matches!(going, Going::Leg(why) if !matches!(why, Why::Home | Why::Night));
    if out_there
        && mind
            .clock
            .is_some_and(|c| !c.answered && world.tick().0 >= c.at)
    {
        return ended(mind, CornerEnd::HourOut);
    }
    // A search's leg ends elsewhere: its hour is set from there (step 3
    // of the core refound, [`clock::going_to`]); come, it thinks.
    if going == Going::Look {
        clock::going_to(world, rules, body, mind, here);
    }
    let decision = match going {
        Going::Corner(why) => corner(world, rules, land, (id, body), mind, why, sated)?,
        // Its meal and the food it lays at its hearth pass through #576's
        // lever as every walk does (lot D2, 13 December 2026: before, they
        // returned before it, and a body learnt in the burn walked onto
        // the embers of its reserve's tile each time it laid food there).
        Going::Meal => {
            let d = meal(world, rules, land, (id, body), mind)?;
            return Some(super::off_flames(
                world,
                rules,
                here,
                (mind, land.memory),
                d,
            ));
        }
        Going::Lay => {
            // At camp, as the rank's laying reads it ([`pooling::at_camp`]).
            if !pooling::at_camp(rules, land.ties, here, mind) {
                return None;
            }
            let night =
                too_dark(world, rules, here) || world.sleep_holds(body, rules) == Some(true);
            let d = pooling::put_down(world, rules, land.ties, (id, body, night), mind, land.news)?;
            return Some(super::off_flames(
                world,
                rules,
                here,
                (mind, land.memory),
                d,
            ));
        }
        Going::Feed => {
            return pooling::feed_young(world, rules, land.ties, (id, body, here), mind);
        }
        Going::Leg(why) => leg(world, rules, (id, here), mind, why)?,
        Going::Follow => {
            if too_dark(world, rules, here) {
                return None;
            }
            let fed = pooling::fed_by_hearth(world, rules, land.ties, body);
            let in_camp = pooling::camp_reach(rules, land.ties, mind);
            return carer::behind_again(world, rules, (id, body, here), &in_camp, mind, fed);
        }
        Going::Hands => hands(world, rules, land, (id, body), mind)?,
        Going::Look => look(world, rules, land, (id, body), mind, !sated)?,
    };
    let passed = passes(world, rules, land, (id, body), mind, decision);
    if passed.is_none() {
        ended(mind, CornerEnd::Passes);
    }
    passed
}

/// A corner's run of plants ends for `end` (step 0 of gathering by patch:
/// a measure, no rule reads it); `None`, its piece refused.
fn ended(mind: &mut Mind, end: CornerEnd) -> Option<Decision> {
    if matches!(mind.going, Some(Going::Corner(_))) {
        mind.corner_run.1 = Some(end);
    }
    None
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
) -> Option<Decision> {
    // A meal is one act its body goes on with until it has no room left
    // (lot P2 of the thought): no line of hunger ends it, nor one of
    // thirst; a thirst that rises wakes it by its value. Its stomach
    // full, felt, or its hunger met, it ends (lot 1d follow-up).
    if !body.condition().can_eat(&rules.needs) {
        return None;
    }
    let here = body.pos();
    let eat = |item| Decision {
        intention: Intention::Eat { body: id, item },
        why: Why::Hunger,
    };
    match pooling::eat_at_hearth(world, rules, land.ties, (id, body, here), mind) {
        Some(d) if matches!(d.intention, Intention::Eat { .. }) => return Some(d),
        Some(_) => return None,
        None => {}
    }
    if let Some(item) = carried_food(world, rules, id) {
        mind.doing = Doing::Nothing;
        return Some(eat(item));
    }
    let item = mind.eating.filter(|&item| {
        lying_at_feet(world, here, item).is_some() && !world.is_spoiled(item, rules)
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

/// The next piece of its hands (lot E): its thought would come to its
/// hands with nothing before them ([`super::hands_hold`]); then the same
/// next thing let go, or the next step of the gesture it cleared its
/// hands for ([`handwork::hands_piece`]). Anything else, it thinks.
fn hands(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
) -> Option<Decision> {
    let here = body.pos();
    if !super::hands_hold(
        world,
        rules,
        land.ties,
        (id, body, here),
        mind,
        (false, false),
    ) {
        return None;
    }
    // As at a thought ([`super::decide_with_arms`]): its strength felt
    // in its arms, a full armful forgotten when its arms lighten.
    mind.handwork.feel_strength(
        body.arms_g(&rules.movement),
        body.capacity_g(&rules.movement),
    );
    let decision = handwork::hands_piece(world, rules, (id, here), mind, land.news)?;
    if super::lightens_arms(&decision.intention) {
        mind.full_armful = None;
    }
    Some(decision)
}

/// The walk of a leg of its search for food (lot C of the wakes): nothing
/// its thought reads first could choose otherwise, and nothing it sees
/// looks like food ([`super::look_on`]); a point of its map's way to the
/// leg's end not the last, it walks on to it ([`leg`]). At the leg's end
/// it thinks: whether to look on is weighed by what it believes a search
/// gives ([`super::search_hope`], 21 December 2026; before, the next leg
/// was taken there with no thought, leg after leg until its hour to turn
/// home).
fn look(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    hungry: bool,
) -> Option<Decision> {
    if !super::look_on(world, rules, land, (id, body), mind, (false, hungry)) {
        return None;
    }
    leg(world, rules, (id, body.pos()), mind, Why::Explore)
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
    let d = super::off_flames(world, rules, here, (mind, land.memory), d);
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
#[allow(
    clippy::too_many_lines,
    reason = "one reading, top to bottom, each gate telling why the run ends"
)]
fn corner(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
    why: Why,
    sated: bool,
) -> Option<Decision> {
    let here = body.pos();
    let to_eat = why == Why::Hunger;
    // Each gate in its turn, the first closed telling why the run ended
    // (step 0 of gathering by patch: before, one test of them all).
    let gates = [
        (to_eat && sated, CornerEnd::Hunger),
        (
            body.work().is_some() || body.making().is_some(),
            CornerEnd::AtWork,
        ),
        (mind.carer.called, CornerEnd::CarerCalled),
    ];
    if let Some(&(_, end)) = gates.iter().find(|(closed, _)| *closed) {
        return ended(mind, end);
    }
    if too_dark(world, rules, here) {
        return ended(mind, CornerEnd::Dark);
    }
    if world.sleep_holds(body, rules) == Some(true) {
        return ended(mind, CornerEnd::Sleep);
    }
    let day = today(world);
    if mind.turned_home(day) {
        return ended(mind, CornerEnd::GoingHome);
    }
    if pooling::fed_by_hearth(world, rules, land.ties, body) {
        return ended(mind, CornerEnd::FedByHearth);
    }
    if to_eat && let Some(item) = carried_food(world, rules, id) {
        mind.doing = Doing::Nothing;
        return Some(Decision {
            intention: Intention::Eat { body: id, item },
            why: Why::Hunger,
        });
    }
    mind.room_g = super::handwork::trip_room_g(world, rules, body, mind);
    if mind.room_g == 0 {
        return ended(mind, CornerEnd::NoRoom);
    }
    if !to_eat {
        // What it will eat and its store met, it gathers no more (as its
        // thought reads it, [`store::to_gather`]).
        store::refresh_store(world, rules, id, mind);
        let wanted = store::to_gather(rules, body, mind);
        let carried = carried_believed(world, rules, id, mind);
        // Its heaps read where it sees them (D58, amended 21 December
        // 2026, [`pooling::seen_laid_kj`]).
        let full = carried >= wanted
            || carried + pooling::seen_laid_kj(world, rules, here, mind) >= wanted;
        // What tonight asks met, it gathers on while its far moments
        // still lack of what its hands are on (the far moment's lot, 25
        // December 2026, [`super::far`]): past them a kilojoule more
        // relieves nothing. Before, what tonight asks ended it.
        super::far::refresh(world, rules, body, mind);
        let keeps = match mind.doing {
            Doing::Gathering(aim) | Doing::ToGather(aim) => land
                .food
                .kinds
                .get(usize::from(aim.kind))
                .map_or(0, |kind| super::shadow::keeps_of(rules, mind, kind, None)),
            _ => 0,
        };
        // The journées to come are read by a gathering its weighing
        // chose; one the rank's order sent ends as before they were
        // read, on its far moments alone (28 December 2026; PROVISIONAL
        // with that order: one written piece leaves at a time).
        let lacks = if mind.store_won {
            mind.far.lacking(keeps)
        } else {
            mind.far.lacking_far(keeps)
        };
        let full = full && lacks == 0;
        if full && !on_the_way(world, land.groups, id, mind) {
            return ended(mind, CornerEnd::StoreMet);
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
            return ended(mind, CornerEnd::AimLost);
        }
        let Some(bears) = mind.seasons.now(aim.kind) else {
            return ended(mind, CornerEnd::AimLost);
        };
        let gives = rules.crops[bears.crop].gives.as_str();
        let gather = go_gather(world, rules, id, mind, super::Target { aim, gives }, why);
        return gather.or_else(|| ended(mind, CornerEnd::NoPlant));
    }
    if !matches!(mind.doing, Doing::Gathering(_) | Doing::Nothing) {
        return ended(mind, CornerEnd::OtherDoing);
    }
    let key = place_of(here, side);
    if mind.corner.is_none_or(|c| c.key != key) {
        return ended(mind, CornerEnd::LeftTheSquare);
    }
    if !place_open(world, rules, mind, (key, side, here)) {
        return ended(mind, CornerEnd::PlaceClosed);
    }
    let Some(picks) = corner_picks(world, rules, land, mind, &taken, (key, now, here)) else {
        return ended(mind, CornerEnd::NoPlantRead);
    };
    let target = match corner_next_why(rules, mind, &picks, (key, here)) {
        Ok((target, _)) => target,
        Err(end) => return ended(mind, end),
    };
    go_gather(world, rules, id, mind, target, why).or_else(|| ended(mind, CornerEnd::NoPlant))
}

/// The corner rule, judged here only (D53, amended 3 December 2026, then
/// 7 December 2026: no hour of its own, step 3 of the core refound; one
/// place since step 2 of the core refound, 7 December 2026: before, the
/// thought judged it too): its corner at `key` still held now, the
/// nearest plant of its kind among `picks` is the next its hand goes to,
/// with the corner's worth; or `None` and the corner forgotten, to be
/// weighed again. The piece asks it plant after plant; a thought standing
/// in its corner asks it too ([`super::pick_in_place`]), with the place
/// it read.
pub(super) fn corner_next<'a>(
    rules: &'a Content,
    mind: &mut Mind,
    picks: &[(Aim, Bears, u32)],
    (key, here): (PlaceKey, Pos),
) -> Option<(Target<'a>, i64)> {
    corner_next_why(rules, mind, picks, (key, here)).ok()
}

/// [`corner_next`], and when it gives none, why (step 0 of gathering by
/// patch): the zero line or no plant of its kind. The half rule (a corner
/// left when it held less than half what it held) is gone (lot P1 of the
/// thought): going on here against the best corner elsewhere is weighed
/// by sequences, Charnov's rule itself.
fn corner_next_why<'a>(
    rules: &'a Content,
    mind: &mut Mind,
    picks: &[(Aim, Bears, u32)],
    (key, here): (PlaceKey, Pos),
) -> Result<(Target<'a>, i64), CornerEnd> {
    let c = mind
        .corner
        .filter(|c| c.key == key)
        .ok_or(CornerEnd::LeftTheSquare)?;
    let next = picks
        .iter()
        .filter(|p| p.0.kind == c.kind)
        .min_by_key(|p| (far(p.0.at.tile(), here), p.0.key));
    // The next plant pays its step and picking (lot A's zero line), or the
    // corner is weighed again.
    let pays_its_way = |&(aim, bears, left_g): &(Aim, Bears, u32)| {
        let kj = kj_of_an_hour(bears.kj, bears.per_hour_g, left_g).unwrap_or(0);
        let tiles = u64::try_from(far(aim.at.tile(), here).isqrt()).unwrap_or(u64::MAX);
        pays(load(Some(bears), kj, mind.room_g), tiles, mind.trip_now())
    };
    let end = match next {
        Some(&(aim, bears, g)) if pays_its_way(&(aim, bears, g)) => {
            let gives = rules.crops[bears.crop].gives.as_str();
            return Ok((Target { aim, gives }, c.worth));
        }
        Some(_) => CornerEnd::ZeroLine,
        None => CornerEnd::NoPlant,
    };
    mind.corner = None;
    Err(end)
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
    if let Some(picks) =
        super::corner_plants_now(world, (land.food, land.bearers), mind, taken, (key, now))
    {
        return Some(picks);
    }
    let read = read_place(
        world,
        rules,
        (land.food, land.bearers),
        mind,
        taken,
        (key, now, here),
    )?;
    super::keep_corner_plants(mind, &read.picks, &read.index);
    Some(read.picks)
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
        // The place seen closed wakes it by its eye ([`super::eye`]).
        (carte::Goal::Place(key), Doing::ToPlace(k)) if k == key => {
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
        intention: Intention::move_to(id, target),
        why,
    })
}
