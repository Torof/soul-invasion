//! Thinking and doing apart (the light brain, lot 3): a thought sets an
//! activity going, the body does its pieces with no thought, a bell makes
//! the next thought.

use super::going::{Going, ends_a_piece};
use super::{
    Aim, Brains, Decision, Doing, Place, Wake, Why, carte, clock, place_of, place_side, set_off,
};
use crate::content::Content;
use crate::crops::{PlantKey, Source};
use crate::map::{ChunkPos, FinePos};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Event, Gauge, Intention, Pos, WorkEnd, World};

/// The sample rules with the mental map.
fn rules() -> Content {
    let mut rules = Content::sample();
    rules.needs.carte = crate::content::Carte::placeholders();
    rules
}

/// The tiles from `a` to `b` along a row or a column.
fn line_of(a: Pos, b: Pos) -> Vec<Pos> {
    let n = (b.x - a.x).abs().max((b.y - a.y).abs());
    (0..=n)
        .map(|i| {
            Pos::new(
                a.x + (b.x - a.x) * i / n.max(1),
                a.y + (b.y - a.y) * i / n.max(1),
            )
        })
        .collect()
}

/// The thoughts counted so far, every cause.
fn thoughts(brains: &Brains) -> u64 {
    brains.cost.total()
}

/// A river down x = 50 from the map's top to y = 190, the camp at
/// (40, 5) on its west. The body walked out down the west bank, round
/// the river's end, up the east bank and east to (70, 20), a place it
/// gathered at, and stands there at noon, nothing pressing it.
fn across_the_river() -> (World, Content, Brains, BodyId) {
    let rules = rules();
    let mut map = Map::filled(200, 200, Terrain::Grass);
    for y in 0..190 {
        map.set(Pos::new(50, y), Terrain::Water);
    }
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let here = Pos::new(70, 20);
    let id = world.spawn_body(here);
    world.tick.0 = world.calendar().ticks_per_day() / 2;
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(40, 5));
    let map = world.map().clone();
    let mind = brains.minds.get_mut(&id).unwrap();
    for p in [
        line_of(Pos::new(40, 5), Pos::new(42, 5)),
        line_of(Pos::new(42, 5), Pos::new(42, 195)),
        line_of(Pos::new(42, 195), Pos::new(54, 195)),
        line_of(Pos::new(54, 195), Pos::new(54, 20)),
        line_of(Pos::new(54, 20), here),
    ]
    .concat()
    {
        mind.walked_to(&map, &rules, p, 0);
    }
    let key = place_of(here, place_side(&rules));
    mind.places.insert(key, Place::default());
    mind.arrive(&map, &rules, (carte::Kind::Gathered, here, 0));
    (mind.due, mind.wake_at) = (false, None);
    (world, rules, brains, id)
}

/// Runs the world and the brain until `id` stands within `tiles` of
/// `to` or `ticks` pass, its needs held at nothing: the decisions `id`
/// took.
fn run_to(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    (id, to, tiles): (BodyId, Pos, i32),
    ticks: u64,
) -> Vec<Decision> {
    let mut decided = Vec::new();
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        for body in &mut world.bodies {
            body.condition.thirst = Gauge::at(0);
            body.condition.hunger = Gauge::at(0);
        }
        for (body, decision) in brains.think(world, rules, &events) {
            if body == id {
                decided.push(decision.clone());
            }
            world.queue(decision.intention);
        }
        let here = world.body(id).unwrap().pos();
        if (here.x - to.x).abs() <= tiles && (here.y - to.y).abs() <= tiles {
            break;
        }
    }
    decided
}

#[test]
fn a_walk_home_by_its_map_is_one_thought_and_its_legs_are_walked_with_none() {
    // Its way home known, round the river's end: the thought that sets
    // off is the trip's one thought; at each point of its way it walks to
    // the next with no thought (it looks around there, its memory kept).
    let (mut world, rules, mut brains, id) = across_the_river();
    let camp = Pos::new(40, 5);
    let here = Pos::new(70, 20);
    let mind = brains.minds.get_mut(&id).unwrap();
    let (step, by_map) = set_off(&world, &rules, mind, (id, here, camp)).expect("a way home");
    assert!(by_map, "by its map");
    let points = mind.carte.walk.as_ref().unwrap().points.len();
    assert!(points >= 4, "{points} points");
    let decision = Decision {
        intention: Intention::MoveTo {
            body: id,
            target: step,
        },
        why: Why::Home,
    };
    mind.doing = Doing::Home;
    super::going::set_going(&world, &rules, (id, here), mind, Some(&decision));
    assert_eq!(mind.going, Some(Going::Leg(Why::Home)));
    world.queue(decision.intention);
    let before = thoughts(&brains);
    let decided = run_to(&mut world, &rules, &mut brains, (id, step, 1), 20_000);
    assert!(decided.is_empty(), "to its first point: {decided:?}");
    // From the first point on, its legs with no thought, until the last.
    let decided = run_to(&mut world, &rules, &mut brains, (id, camp, 3), 200_000);
    let legs = brains.cost.pieces[Going::Leg(Why::Home).index()];
    assert_eq!(
        legs,
        u64::try_from(points - 1).unwrap(),
        "every leg walked on"
    );
    let thought = thoughts(&brains) - before;
    assert_eq!(thought, 0, "no thought on its way: {decided:?}");
    let at = world.body(id).unwrap().pos();
    assert!(
        (at.x - camp.x).abs() <= 3 && (at.y - camp.y).abs() <= 3,
        "home: {at:?}"
    );
    // Never across the river.
    assert!(decided.iter().all(|d| match d.intention {
        Intention::MoveTo { target, .. } => target.x < 50 || target.y >= 20 || target.x > 50,
        _ => true,
    }));
}

#[test]
fn at_the_last_point_of_its_way_it_thinks() {
    let (world, rules, mut brains, id) = across_the_river();
    let camp = Pos::new(40, 5);
    let here = Pos::new(70, 20);
    let mind = brains.minds.get_mut(&id).unwrap();
    set_off(&world, &rules, mind, (id, here, camp)).expect("a way home");
    let walk = mind.carte.walk.as_mut().unwrap();
    walk.next = walk.points.len() - 1;
    let last = walk.points[walk.next];
    mind.going = Some(Going::Leg(Why::Home));
    mind.go_on = Some(Wake::Arrived);
    mind.stopped = true;
    let mut world = world;
    world.teleport(id, last, &rules, &mut Vec::new());
    brains.goers = vec![id];
    let mut due = Vec::new();
    let pieces = brains.go_on(&world, &rules, &mut due);
    assert_eq!(pieces, []);
    assert_eq!(due, [id], "it thinks at the end of its way");
    let mind = &brains.minds[&id];
    assert!(mind.due);
    assert_eq!(mind.going, None);
    assert_ne!(mind.woke & Wake::Arrived.bit(), 0);
}

#[test]
fn a_hungry_body_eats_what_it_carries_mouthful_after_mouthful_with_one_thought() {
    let rules = rules();
    let map = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let here = Pos::new(30, 30);
    let id = world.spawn_body(here);
    world.tick.0 = world.calendar().ticks_per_day() / 5;
    for _ in 0..6 {
        let item = world.spawn_item("berries", 100, here);
        world.queue(Intention::PickUp { body: id, item });
        world.advance(1, &rules, &mut Vec::new());
    }
    assert_eq!(world.body(id).unwrap().inventory().count(), 6);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    // Hungry: its body's deficit, as hunger is read from it.
    world.bodies[0].condition.deficit_j = 60 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
    world.bodies[0].condition.hunger = Gauge::at(60);
    let (mut events, mut eaten, mut meal) = (Vec::new(), 0, None);
    for _ in 0..600 {
        events.clear();
        world.step(&rules, &mut events);
        world.bodies[0].condition.thirst = Gauge::at(0);
        eaten += events
            .iter()
            .filter(|e| matches!(e, Event::BodyAte { body, .. } if *body == id))
            .count();
        let decided = brains.think(&world, &rules, &events);
        if meal.is_none() && brains.minds[&id].going == Some(Going::Meal) {
            meal = Some(thoughts(&brains));
        }
        for (_, decision) in decided {
            world.queue(decision.intention);
        }
        if eaten >= 3 {
            break;
        }
    }
    let at_meal = meal.expect("a meal set going");
    assert!(eaten >= 3, "{eaten} mouthfuls");
    let pieces = brains.cost.pieces[Going::Meal.index()];
    assert!(pieces >= 2, "{pieces} mouthfuls with no thought");
    assert_eq!(thoughts(&brains), at_meal, "no thought after the first");
}

#[test]
fn only_its_own_ends_go_on_with_no_thought() {
    let body = BodyId(1);
    let stopped = Event::BodyStopped {
        body,
        at: FinePos::new(0, 0),
    };
    let ate = Event::BodyAte {
        body,
        item: crate::ItemId(1),
        material: "berries".to_owned(),
        grams: 100,
        energy_kj: 250,
    };
    let bare = Event::WorkStopped {
        body,
        gives: "berries".to_owned(),
        grams: 100,
        why: WorkEnd::Bare,
    };
    let aim = Aim {
        key: (
            ChunkPos { x: 0, y: 0 },
            Source::Plant(PlantKey {
                x_mm: 500,
                y_mm: 500,
            }),
        ),
        at: FinePos::new(500, 500),
        kind: 0,
    };
    let (gathering, to_gather) = (Doing::Gathering(aim), Doing::ToGather(aim));
    let corner = Some(Going::Corner(Why::Gather));
    assert!(ends_a_piece(corner, &bare, gathering));
    assert!(ends_a_piece(corner, &stopped, to_gather));
    assert!(!ends_a_piece(corner, &stopped, gathering), "stopped short");
    assert!(!ends_a_piece(corner, &ate, gathering), "eating ends it");
    assert!(ends_a_piece(
        Some(Going::Corner(Why::Hunger)),
        &ate,
        gathering
    ));
    assert!(ends_a_piece(Some(Going::Meal), &ate, Doing::Nothing));
    assert!(ends_a_piece(
        Some(Going::Leg(Why::Home)),
        &stopped,
        Doing::Home
    ));
    assert!(ends_a_piece(Some(Going::Follow), &stopped, Doing::Nothing));
    assert!(!ends_a_piece(
        Some(Going::Leg(Why::Home)),
        &ate,
        Doing::Home
    ));
    assert!(!ends_a_piece(None, &stopped, Doing::Home));
}

#[test]
fn routine_wakes_ask_the_quick_question() {
    // Step 4 of the core refound (7 December 2026): a routine wake is a
    // piece when the mind holds an activity; every other wake, or no
    // activity held, is a whole thought.
    let body = BodyId(1);
    let stopped = Event::BodyStopped {
        body,
        at: FinePos::new(0, 0),
    };
    let drank = Event::BodyDrank {
        body,
        at: Pos::new(0, 0),
    };
    let gestured = Event::Gestured {
        body,
        gesture: crate::hands::Gesture::Cut,
        item: crate::ItemId(1),
        on: "oak".to_owned(),
        into: None,
        part: None,
        gave: None,
        broke: false,
    };
    let nothing = Doing::Nothing;
    // A sip while its meal goes on; an arrival where it meant to go with
    // its hands, its meal, its heaps or a young one to feed.
    assert!(ends_a_piece(Some(Going::Meal), &drank, nothing));
    assert!(ends_a_piece(
        Some(Going::Corner(Why::Hunger)),
        &drank,
        nothing
    ));
    for going in [Going::Hands, Going::Meal, Going::Lay, Going::Feed] {
        assert!(ends_a_piece(Some(going), &stopped, nothing), "{going:?}");
    }
    // A gesture done while its trial goes on.
    assert!(ends_a_piece(Some(Going::Hands), &gestured, nothing));
    assert!(!ends_a_piece(Some(Going::Meal), &gestured, nothing));
    assert!(!ends_a_piece(None, &gestured, nothing));
    // A drink while it gathers for its store is no piece of it.
    assert!(!ends_a_piece(
        Some(Going::Corner(Why::Gather)),
        &drank,
        nothing
    ));
}

#[test]
fn away_from_its_camp_it_sets_its_hour_once_and_it_rings_then() {
    // Step 3 of the core refound (7 December 2026): setting off, a body
    // sets its own hour, the light's end less its walk home and its
    // margin; the glance at the sky rings it once. At its camp, none.
    let mut rules = rules();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.carte = crate::content::Carte::placeholders();
    assert!(rules.needs.trips.is_some());
    let map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let here = Pos::new(200, 200);
    let id = world.spawn_body(here);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    let per_day = world.calendar().ticks_per_day();
    world.tick.0 = per_day / 5;
    let night = per_day * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100;
    let body = world.body(id).unwrap();
    let mind = brains.minds.get_mut(&id).unwrap();
    let clock = clock::reckon(&world, &rules, body, mind, here).expect("an hour away");
    assert!(
        clock.at > world.tick().0 && clock.at < night,
        "{}",
        clock.at
    );
    assert!(
        clock::reckon(&world, &rules, body, mind, Pos::new(5, 5)).is_none(),
        "at its camp"
    );
    // Its margin from its returns: the cautious leave at the worst, the
    // bold at the middle, so earlier and later.
    for ticks in [0, 6, 60, 600] {
        clock::overran(mind, ticks);
    }
    mind.will = 0;
    assert_eq!(clock::margin_ticks(mind), 600);
    let cautious = clock::reckon(&world, &rules, body, mind, here).unwrap().at;
    mind.will = 100;
    assert_eq!(clock::margin_ticks(mind), 6);
    let bold = clock::reckon(&world, &rules, body, mind, here).unwrap().at;
    assert_eq!(bold - cautious, 600 - 6);
    assert_eq!(clock.at - bold, 6);
    // Its last eight returns only.
    for _ in 0..clock::RETURNS_KEPT {
        clock::overran(mind, 5);
    }
    assert_eq!(mind.overruns, vec![5; clock::RETURNS_KEPT]);
    // The glance rings once, at the hour.
    mind.clock = Some(clock);
    assert!(!clock::ring(mind, clock.at - 1));
    assert!(clock::ring(mind, clock.at));
    assert!(!clock::ring(mind, clock.at + 1), "once");
}

/// Runs `world` and `brains` until `done` says so or `ticks` pass, needs
/// held as `hold` sets them each tick: the thoughts counted from the
/// first tick `id`'s mind held `going`, if it ever did.
fn thoughts_from_going(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    (id, going): (BodyId, Going),
    ticks: u64,
    mut hold: impl FnMut(&mut World),
    mut done: impl FnMut(&World, &[Event]) -> bool,
) -> Option<u64> {
    let (mut events, mut at) = (Vec::new(), None);
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        hold(world);
        let decided = brains.think(world, rules, &events);
        if at.is_none() && brains.minds[&id].going == Some(going) {
            at = Some(thoughts(brains));
        }
        for (_, decision) in decided {
            world.queue(decision.intention);
        }
        if done(world, &events) {
            break;
        }
    }
    at
}

#[test]
fn a_hungry_body_eats_the_food_at_its_feet_mouthful_after_mouthful_with_one_thought() {
    // The light brain, lot 4: food lying at its feet, eaten mouthful after
    // mouthful as a meal, not a thought each.
    let rules = rules();
    let map = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let here = Pos::new(30, 30);
    let id = world.spawn_body(here);
    world.tick.0 = world.calendar().ticks_per_day() / 5;
    world.spawn_item("berries", 2_000, here);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    world.bodies[0].condition.deficit_j = 95 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
    world.bodies[0].condition.hunger = Gauge::at(95);
    let mut eaten = 0;
    let at_meal = thoughts_from_going(
        &mut world,
        &rules,
        &mut brains,
        (id, Going::Meal),
        600,
        |w| w.bodies[0].condition.thirst = Gauge::at(0),
        |_, events| {
            eaten += events
                .iter()
                .filter(|e| matches!(e, Event::BodyAte { body, .. } if *body == id))
                .count();
            eaten >= 2
        },
    )
    .expect("a meal set going");
    assert!(eaten >= 2, "{eaten} mouthfuls");
    let pieces = brains.cost.pieces[Going::Meal.index()];
    assert!(pieces >= 1, "{pieces} mouthfuls with no thought");
    assert_eq!(thoughts(&brains), at_meal, "no thought after the first");
}

/// Lot C of the wakes: open grass 600 tiles wide, the camp at its middle,
/// nothing anywhere to eat, the body at its camp at the morning's end.
fn hungry_on_bare_land() -> (World, Content, Brains, BodyId) {
    let rules = rules();
    let map = Map::filled(600, 600, Terrain::Grass);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let camp = Pos::new(300, 300);
    let id = world.spawn_body(camp);
    world.tick.0 = world.calendar().ticks_per_day() * 3 / 10;
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    (world, rules, brains, id)
}

/// Runs the world and the brain `ticks` ticks, its body hungry, not
/// thirsty nor tired, or until `until` holds of the brain.
fn run_hungry(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    ticks: u64,
    until: &dyn Fn(&Brains) -> bool,
) {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        for body in &mut world.bodies {
            body.condition.thirst = Gauge::at(0);
            body.condition.hunger = Gauge::at(super::HUNGRY + 10);
            body.condition.fatigue = Gauge::at(0);
        }
        for (_, decision) in brains.think(world, rules, &events) {
            world.queue(decision.intention);
        }
        if until(brains) {
            break;
        }
    }
}

#[test]
fn a_search_for_food_that_finds_nothing_is_one_thought_till_its_limit() {
    // « Je vais jusque-là pour trouver ça, sinon demi-tour »: the thought
    // that sets off to look for food is the search's one thought; leg
    // after leg, nothing seen looking like food, the body walks on with
    // none; its hour to turn home come, it thinks once.
    let (mut world, rules, mut brains, id) = hungry_on_bare_land();
    let look = Going::Look.index();
    run_hungry(&mut world, &rules, &mut brains, 40_000, &|b| {
        b.cost.pieces[look] >= 4
    });
    let mind = &brains.minds[&id];
    assert_eq!(
        mind.doing,
        Doing::Exploring(Why::Hunger),
        "it looks for food"
    );
    assert!(brains.cost.pieces[look] >= 4, "legs walked as pieces");
    assert_eq!(
        brains.cost.explore_arrivals, 0,
        "no leg's end was a thought"
    );
    let arrived: u64 = brains.cost.thoughts[Wake::Arrived as usize].iter().sum();
    assert_eq!(arrived, 0, "no stop woke it");
    let walked = world.body(id).unwrap().pos();
    assert!(
        (walked.x - 300).abs().max((walked.y - 300).abs()) > 30,
        "it went out: {walked:?}"
    );
    // The light nearly gone: at its next stop its limit is come, and it
    // thinks, once.
    world.tick.0 = world.calendar().ticks_per_day() * 66 / 100;
    let before = brains.cost.explore_arrivals;
    run_hungry(&mut world, &rules, &mut brains, 20_000, &|b| {
        b.cost.explore_arrivals > before || b.minds[&id].doing != Doing::Exploring(Why::Hunger)
    });
    let mind = &brains.minds[&id];
    assert!(
        brains.cost.explore_arrivals == before + 1 || mind.doing != Doing::Exploring(Why::Hunger),
        "a thought at its limit"
    );
}

#[test]
fn a_find_on_its_search_wakes_its_thought() {
    // A leg's end with nothing like food in sight: the next leg is a
    // piece; the same stop with food lying in its sight: it thinks.
    let (mut world, rules, mut brains, id) = hungry_on_bare_land();
    let look = Going::Look.index();
    run_hungry(&mut world, &rules, &mut brains, 40_000, &|b| {
        b.cost.pieces[look] >= 1
    });
    let mind = brains.minds.get_mut(&id).unwrap();
    assert_eq!(mind.going, Some(Going::Look));
    // Stopped at the end of its leg, as the world tells it.
    let to = mind.leg.expect("a leg").to;
    world.teleport(id, to, &rules, &mut Vec::new());
    for body in &mut world.bodies {
        body.condition.hunger = Gauge::at(super::HUNGRY + 10);
    }
    let stop = |brains: &mut Brains| {
        let mind = brains.minds.get_mut(&id).unwrap();
        (mind.go_on, mind.stopped, mind.due) = (Some(Wake::Arrived), true, false);
        mind.going = Some(Going::Look);
        brains.goers = vec![id];
    };
    let mut seen = brains.clone();
    stop(&mut brains);
    let mut due = Vec::new();
    let pieces = brains.go_on(&world, &rules, &mut due);
    assert!(due.is_empty(), "nothing like food: no thought");
    assert!(
        matches!(pieces.as_slice(), [(b, d)] if *b == id && d.why == Why::Explore),
        "the next leg: {pieces:?}"
    );
    // The same stop, berries lying in its sight.
    world.spawn_item("berries", 2_000, Pos::new(to.x + 2, to.y));
    stop(&mut seen);
    let mut due = Vec::new();
    let pieces = seen.go_on(&world, &rules, &mut due);
    assert_eq!(pieces, [], "no piece");
    assert_eq!(due, [id], "food seen: it thinks");
    assert_ne!(seen.minds[&id].woke & Wake::Arrived.bit(), 0);
}

#[test]
fn an_edge_of_the_land_it_saw_is_never_aimed_beyond() {
    // Map C′, seed 520, person 24, journée 65: looking for food the way
    // it knew least, beyond the map's edge, it went to and fro along it.
    // The edge it sees is kept on its map, and no leg aims beyond it.
    let rules = rules();
    let map = Map::filled(400, 400, Terrain::Grass);
    let world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let mut world = world;
    let camp = Pos::new(200, 4);
    let id = world.spawn_body(camp);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    let side = place_side(&rules);
    let mind = brains.minds.get_mut(&id).unwrap();
    // A place known every way but the edge's: the edge's ways are the
    // least known.
    for (dx, dy) in super::DIRECTIONS {
        if dy >= 0 {
            let at = Pos::new(camp.x + dx * 40, camp.y + dy * 40);
            mind.places.insert(place_of(at, side), Place::default());
        }
    }
    let mut here = camp;
    for leg in 0..12 {
        let decision = super::explore(
            world.map(),
            &rules,
            id,
            here,
            mind,
            (7, 0, 0),
            (Why::Hunger, &|_| true),
        )
        .expect("a leg");
        let Intention::MoveTo { target, .. } = decision.intention else {
            panic!("a walk");
        };
        assert!(target.y > 0, "leg {leg} along the edge: {target:?}");
        here = target;
    }
    assert!(
        mind.carte
            .beyond_edge(Pos::new(200, -1), Pos::new(399, 399)),
        "the edge kept"
    );
}
