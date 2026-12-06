//! Thinking and doing apart (the light brain, lot 3): a thought sets an
//! activity going, the body does its pieces with no thought, a bell makes
//! the next thought.

use super::going::{Going, back_before_dark, ends_a_piece};
use super::{Aim, Brains, Decision, Doing, Place, Wake, Why, carte, place_of, place_side, set_off};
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
fn away_from_its_camp_its_plan_holds_the_hour_to_leave_and_it_rings_then() {
    // The light brain, lot 3: an activity away from its camp reckons once
    // the hour it must leave to be home before the dark, from its walk
    // home and the light it expects; the clock reaching it is a bell. A
    // walk home holds no such hour.
    let mut rules = rules();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.carte = crate::content::Carte::placeholders();
    assert!(rules.needs.trips.on());
    let map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let here = Pos::new(200, 200);
    let id = world.spawn_body(here);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    let per_day = world.calendar().ticks_per_day();
    world.tick.0 = per_day / 5;
    let mind = &brains.minds[&id];
    let reckon = |world: &World, mind: &super::Mind, going: Going| {
        back_before_dark(world, &rules, (world.body(id).unwrap(), here), mind, going)
    };
    let Some(Err(hour)) = reckon(&world, mind, Going::Corner(Why::Gather)) else {
        panic!("an hour to leave");
    };
    let night = u64::from(rules.needs.night_from_percent.get(world.time().season));
    assert!(
        hour > world.tick().0 && hour < per_day * night / 100,
        "{hour}"
    );
    assert_eq!(
        reckon(&world, mind, Going::Leg(Why::Home)),
        None,
        "walking home"
    );
    // At that hour it reckons again (its walk home as it stands then):
    // a later hour, or past it, the bell, before the night.
    let mut at = hour;
    let rang = loop {
        world.tick.0 = at;
        match reckon(&world, mind, Going::Meal) {
            Some(Ok(())) => break at,
            Some(Err(next)) => {
                assert!(next > at, "{next} after {at}");
                at = next;
            }
            None => panic!("away from its camp"),
        }
    };
    assert!(rang < per_day * night / 100, "{rang}");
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

/// Open grass at midnight under the content's light, the camp at
/// (20, 100), nobody there; the body at (300, 100) walking home by its
/// map, stopped at the first point of its walk, whose next points lie
/// `gap` tiles apart westward: the world, the rules, the brains, the
/// body and the points.
fn home_in_the_dark(gap: i32) -> (World, Content, Brains, BodyId, Vec<Pos>) {
    let mut rules = rules();
    rules.movement.light = Some(crate::content::Light::placeholders());
    let map = Map::filled(400, 200, Terrain::Grass);
    let mut world = World::empty(Calendar::new(1, 2400).unwrap(), map);
    let midnight = 24 * u64::from(rules.needs.night_from_percent.get(world.time().season));
    world.advance(midnight + (2400 - midnight) / 2, &rules, &mut Vec::new());
    let (camp, here) = (Pos::new(20, 100), Pos::new(300, 100));
    let id = world.spawn_body(here);
    assert!(super::too_dark(&world, &rules, here), "night");
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    let points: Vec<Pos> = (0..3)
        .map(|i| Pos::new(here.x - i * gap, here.y))
        .chain([camp])
        .collect();
    let mind = brains.minds.get_mut(&id).unwrap();
    mind.carte.walk = Some(carte::Walk {
        goal: carte::Goal::Home(camp),
        points: points.clone(),
        next: 0,
        thread: 0,
        tiles: 280,
    });
    mind.doing = Doing::Home;
    (mind.due, mind.wake_at) = (false, None);
    (world, rules, brains, id, points)
}

/// `id` stopped at `at` with its walk home going: what its body does
/// next with no thought, and who thinks instead.
fn stopped_at(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    (id, at): (BodyId, Pos),
) -> (Vec<(BodyId, Decision)>, Vec<BodyId>) {
    world.teleport(id, at, rules, &mut Vec::new());
    let mind = brains.minds.get_mut(&id).unwrap();
    mind.going = Some(Going::Leg(Why::Home));
    mind.go_on = Some(Wake::Arrived);
    mind.stopped = true;
    brains.goers = vec![id];
    let mut due = Vec::new();
    let pieces = brains.go_on(world, rules, &mut due);
    (pieces, due)
}

#[test]
fn in_the_dark_it_walks_its_way_home_with_no_thought_while_it_sees_the_next_point() {
    // The light brain, lot D (6 December 2026): its next point within
    // what it sees by night, its body walks to it, point after point, as
    // its thought would, and nobody thinks.
    let (mut world, rules, mut brains, id, points) = home_in_the_dark(15);
    // The next point seen, the one after not.
    let sight = super::sight_at(&world, &rules, points[0]);
    assert!((15..30).contains(&sight), "night sight {sight}");
    for (at, to) in [(points[0], points[1]), (points[1], points[2])] {
        let (pieces, due) = stopped_at(&mut world, &rules, &mut brains, (id, at));
        assert_eq!(due, [], "no thought at {at:?}");
        assert_eq!(
            pieces,
            [(
                id,
                Decision {
                    intention: Intention::MoveTo {
                        body: id,
                        target: to
                    },
                    why: Why::Home,
                }
            )],
            "from {at:?}"
        );
    }
}

#[test]
fn in_the_dark_it_thinks_when_it_no_longer_sees_its_next_point() {
    // Its next point beyond what it sees by night, its camp neither seen
    // nor heard: its body does not walk on through land it has not seen;
    // it thinks (lost, or the one weighing: go on or lie down), its walk
    // as it was. By day the same leg is walked with no thought.
    let (mut world, rules, mut brains, id, points) = home_in_the_dark(40);
    assert!(super::sight_at(&world, &rules, points[0]) < 40);
    let (pieces, due) = stopped_at(&mut world, &rules, &mut brains, (id, points[0]));
    assert_eq!(pieces, []);
    assert_eq!(due, [id], "it thinks");
    let mind = &brains.minds[&id];
    assert_eq!(mind.going, None);
    assert_eq!(
        mind.carte.walk.as_ref().map(|w| w.next),
        Some(0),
        "its walk kept"
    );
    assert_ne!(mind.woke & Wake::Arrived.bit(), 0);
    world.tick.0 += world.calendar().ticks_per_day() / 2;
    assert!(!super::too_dark(&world, &rules, points[0]), "day");
    let mind = brains.minds.get_mut(&id).unwrap();
    (mind.due, mind.woke) = (false, 0);
    let (pieces, due) = stopped_at(&mut world, &rules, &mut brains, (id, points[0]));
    assert_eq!(due, [], "by day, no thought");
    assert_eq!(pieces.len(), 1);
}
