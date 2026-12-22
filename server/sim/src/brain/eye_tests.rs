//! The eye on the walk (the attention lot, 17 December 2026): what a
//! walker meets new on its way wakes its thought when it could change
//! what it weighs, and the one weighing decides.

use super::{Brains, Doing, DrinkingPlace, Wake, causes, fears, learning, walk_permille};
use crate::content::Content;
use crate::map::{Map, Terrain};
use crate::memory::{self, Access, Record};
use crate::{BodyId, Calendar, Event, Gauge, Pos, World};

/// The sample rules with the mental map and fire.
fn rules() -> Content {
    let mut rules = crate::crops::tests::content()
        .with_burning(include_str!("../../../../content/burning.ron"))
        .unwrap();
    // The walk's cost, the thirst felt and the burn priced: the real needs.
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.carte = crate::content::Carte::placeholders();
    crate::crops::tests::keep_walk_scale(&mut rules, 7200);
    rules
}

/// Its camp at (20, 30) by a pond it knows, a grass land 400 × 60 with
/// a pond it has never seen at (160, 36), six tiles off its line home: the
/// body at (300, 30) in the morning, its thirst at `thirst`.
fn west_of_a_pond(thirst: u32) -> (World, Content, Brains, BodyId, Pos) {
    let rules = rules();
    let mut map = Map::filled(400, 60, Terrain::Grass);
    for (x, y) in [(18, 29), (19, 29), (18, 30), (19, 30)] {
        map.set(Pos::new(x, y), Terrain::Water);
    }
    let pond = Pos::new(160, 36);
    for dx in 0..3 {
        for dy in 0..3 {
            map.set(Pos::new(pond.x + dx, pond.y + dy), Terrain::Water);
        }
    }
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let id = world.spawn_body(Pos::new(300, 30));
    world.tick.0 = world.calendar().ticks_per_day() * 3 / 10;
    world.bodies[0].condition.thirst = Gauge::at(thirst);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(20, 30));
    let mind = brains.minds.get_mut(&id).unwrap();
    // What a walk costs it, as it learns it at a nightfall.
    mind.walk_kilotile = walk_permille(&world, &rules, &world.bodies[0], &mind.effort, 1000);
    // It knows its camp's pond, and no other water.
    let stand = Pos::new(20, 30);
    mind.water.clear();
    mind.water.insert(
        stand.chunk(),
        DrinkingPlace {
            stand,
            water: Pos::new(19, 30),
        },
    );
    (world, rules, brains, id, pond)
}

/// It learnt the burn: one burn underfoot lived, felt at 400.
fn burnt_once(world: &World, rules: &Content, brains: &mut Brains, id: BodyId) {
    let kind = rules.needs.problems.kind_of("burnt").unwrap();
    let (record, _) = brains.memory.intern(Record::Belief {
        body: id,
        day: 0,
        kind,
        sign: memory::Sign::Fear,
        suspects: vec![memory::Suspect {
            clue: memory::Clue::Underfoot,
            kind: 0,
        }],
    });
    let mind = brains.minds.get_mut(&id).unwrap();
    mind.learner.beliefs.push(learning::Held {
        kind,
        access: Access {
            record,
            by: id,
            day: 0,
        },
        renewed: 0,
        against: 0,
        credit: 100,
        fresh: false,
        tradition: false,
        strength: 100,
        lesson: false,
        count: causes::Tally::default(),
    });
    fears::occasion(
        world,
        rules,
        (id, mind, &brains.memory),
        (kind, true, 400),
        |s| fears::among(s, &[memory::Clue::Underfoot]),
        &mut Vec::new(),
    );
}

/// Runs the world and the brain `ticks` ticks, its thirst held at
/// `thirst` till it drinks, its hunger and fatigue at nothing, or until
/// `until` holds: the events, the tiles it stood on.
fn walk(
    (world, rules, brains): (&mut World, &Content, &mut Brains),
    (id, thirst): (BodyId, u32),
    ticks: u64,
    until: &dyn Fn(&World) -> bool,
) -> (Vec<Event>, Vec<Pos>) {
    let (mut all, mut stood) = (Vec::new(), Vec::new());
    let mut events = Vec::new();
    let mut drank = false;
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        drank |= events
            .iter()
            .any(|e| matches!(e, Event::BodyDrank { body, .. } if *body == id));
        for body in &mut world.bodies {
            if !drank {
                body.condition.thirst = Gauge::at(thirst);
            }
            body.condition.hunger = Gauge::at(0);
            body.condition.press_at(0);
            body.condition.fatigue = Gauge::at(0);
        }
        for (_, decision) in brains.think(world, rules, &events) {
            world.queue(decision.intention);
        }
        stood.push(world.body(id).unwrap().pos());
        all.append(&mut events);
        if until(world) {
            break;
        }
    }
    (all, stood)
}

/// Thoughts woken by what the eye saw.
fn seen(brains: &Brains) -> u64 {
    brains.cost.thoughts[Wake::Seen as usize].iter().sum()
}

#[test]
fn what_a_walker_meets_new_on_its_way_wakes_it_when_it_could_change_its_weighing() {
    // Thirsty, it walks to the pond it knows by its camp, 280 tiles west;
    // a pond it never saw comes into its sight, six tiles off its line:
    // nearer, worth more by its bound than the one it walks to, it thinks
    // and drinks there.
    let (mut world, rules, mut brains, id, pond) = west_of_a_pond(70);
    let (events, _) = walk((&mut world, &rules, &mut brains), (id, 70), 60_000, &|w| {
        w.body(id).unwrap().pos().x < 120
    });
    assert!(seen(&brains) >= 1, "the pond seen woke it");
    let drank = events.iter().find_map(|e| match e {
        Event::BodyDrank { body, at, .. } if *body == id => Some(*at),
        _ => None,
    });
    assert!(
        drank.is_some_and(|at| (at.x - pond.x).abs() <= 3),
        "it drank at the pond it met: {drank:?}"
    );
    // Not thirsty, walking home at the end of the light: the pond is
    // seen and kept, and wakes nothing.
    let (mut world, rules, mut brains, id, _) = west_of_a_pond(0);
    world.tick.0 = world.calendar().ticks_per_day() * 62 / 100;
    let (events, _) = walk((&mut world, &rules, &mut brains), (id, 0), 60_000, &|w| {
        w.body(id).unwrap().pos().x < 120
    });
    assert!(
        world.body(id).unwrap().pos().x < 120,
        "it walked on past the pond"
    );
    assert_eq!(seen(&brains), 0, "nothing it saw could change its walk");
    assert!(
        !events.iter().any(|e| matches!(e, Event::BodyDrank { .. })),
        "it did not drink"
    );
    let mind = &brains.minds[&id];
    assert!(
        mind.water.values().any(|w| w.stand.x > 100),
        "it keeps the pond it saw"
    );
    assert_eq!(mind.doing, Doing::Home);
    // Thirsty, it learnt the burn: 55 tiles from the pond it knows,
    // embers lie on its line there, beyond their glow when it sets off.
    // Met on its way, they wake it, and its way, weighed again, goes round
    // them (a target beyond its sight is walked straight on, D66).
    let (mut world, rules, mut brains, id, _) = west_of_a_pond(70);
    world.teleport(id, Pos::new(75, 30), &rules, &mut Vec::new());
    let embers = Pos::new(50, 30);
    let branch = world.spawn_item("branch", 1500, embers);
    world.set_burning(branch, &rules);
    let mut quiet = Vec::new();
    while world.burning(branch) != Some(false) {
        world.step(&rules, &mut quiet);
        quiet.clear();
    }
    burnt_once(&world, &rules, &mut brains, id);
    let (_, stood) = walk((&mut world, &rules, &mut brains), (id, 70), 60_000, &|w| {
        w.body(id).unwrap().pos().x < 30
    });
    assert!(seen(&brains) >= 1, "the embers met woke it");
    assert!(!stood.contains(&embers), "it went round the embers");
    assert!(world.body(id).unwrap().pos().x < 30, "and walked on");
}
