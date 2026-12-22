//! No way home known is weighed as such; hunger is heard on the way home
//! (21 December 2026; the project lead: « on ne souffle pas, on enlève
//! des règles écrites on ne les ajoute pas… Et on avance »), in one
//! small world each: a body across a river from its camp, its search of
//! a way round given up, weighs its night with no walk home; a body
//! that turned home by day, hungry by a ripe bramble, gathers it.

use super::{
    Brains, Doing, Store, TripChoice, Why, clear_line, clock, place_of, place_side, today, weigh,
};
use crate::content::Content;
use crate::crops::tests::{body_by, run_to, valley_with};
use crate::map::{Map, Terrain};
use crate::{Gauge, Pos, World};

/// The real content, with fire and the real needs.
fn rules() -> Content {
    let mut rules = crate::crops::tests::content()
        .with_burning(include_str!("../../../../content/burning.ron"))
        .unwrap();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules
}

#[test]
fn no_way_home_known_is_weighed_as_such_and_hunger_is_heard_on_the_way_home() {
    // 1. Across a river from its camp, far beyond its sight, no way it
    // knows: its walk home is its guess, until its search of a way round
    // is given up; then it knows no way home, and its night is weighed
    // without one: home is no plan.
    let rules = rules();
    let mut map = Map::filled(800, 40, Terrain::Grass);
    for y in 0..40 {
        for x in 398..402 {
            map.set(Pos::new(x, y), Terrain::Water);
        }
    }
    let mut world = World::empty(crate::Calendar::new(1, 16_200).unwrap(), map);
    let (camp, here) = (Pos::new(20, 20), Pos::new(780, 20));
    let id = world.spawn_body(here);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    let mut mind = brains.minds.remove(&id).unwrap();
    let guess = mind.home_way(&world, &rules, here);
    assert!(guess.is_some(), "a way home believed: its guess");
    mind.give_up(camp);
    assert_eq!(mind.home_way(&world, &rules, here), None, "no way known");
    let body = world.body(id).unwrap().clone();
    let plans = |home_tiles| {
        weigh::plans(
            &world,
            &rules,
            (id, &body, here, camp),
            &mind,
            &Store::new(),
            weigh::Seen {
                sighted: false,
                wanted_kj: 0,
                hearth_kj: 0,
                home_tiles,
                room_kj: u64::MAX,
            },
        )
    };
    assert!(plans(guess).home.is_some(), "with its guess, home weighed");
    let lost = plans(mind.home_way(&world, &rules, here));
    assert!(lost.home.is_none(), "no way known, no plan home");
    assert_ne!(lost.chosen(Some(true)), weigh::Plan::Home);

    // 2. Turned home by day, hungry by a ripe bramble: its hunger rivals
    // its walk home in the one weighing, and it gathers.
    let (mut world, _, _, bramble) = valley_with("bramble");
    let rules = self::rules();
    run_to(&mut world, &rules, 28);
    let id = body_by(&mut world, &bramble);
    let hunger = 60;
    let b = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
    b.condition.deficit_j = u64::from(hunger) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
    b.condition.hunger = Gauge::at(hunger);
    b.condition.press_at(hunger);
    let at = world.body(id).unwrap().pos();
    // Its camp a short walk off on open ground.
    let camp = (20..60)
        .flat_map(|d| [Pos::new(at.x + d, at.y), Pos::new(at.x - d, at.y)])
        .find(|&p| world.map().is_passable(p) && clear_line(world.map(), at, p))
        .expect("open ground near");
    // Its spouse at their camp: home is where it sleeps tonight.
    let spouse = world.spawn_body(camp);
    let index = |world: &World, b| world.bodies.iter().position(|x| x.id() == b).unwrap();
    let (i, j) = (index(&world, id), index(&world, spouse));
    world.bodies[i].spouse = Some(spouse);
    world.bodies[j].spouse = Some(id);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    brains.adopt_at(&world, &rules, spouse, camp);
    let day = today(&world);
    {
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.out = Some((day, TripChoice::Home));
        mind.clock = Some(clock::Clock {
            at: world.tick().0,
            key: place_of(at, place_side(&rules)),
            day,
            rung: true,
            answered: true,
        });
    }
    let mut decided = Vec::new();
    let mut events = Vec::new();
    for _ in 0..30 {
        events.clear();
        world.step(&rules, &mut events);
        for (body, decision) in brains.think(&world, &rules, &events) {
            world.queue(decision.intention.clone());
            if body == id {
                decided.push((body, decision));
            }
        }
        if !decided.is_empty() {
            break;
        }
    }
    let mind = &brains.minds[&id];
    assert!(
        mind.turned_home(day),
        "its walk home due: {:?} {:?} {decided:?}",
        mind.out,
        mind.clock
    );
    // It walks to the plant it chose to gather, for its hunger.
    assert!(
        matches!(mind.doing, Doing::ToGather(_) | Doing::Gathering(_))
            && decided.iter().any(|(_, d)| d.why == Why::Hunger),
        "going home, it goes to gather: {:?} {decided:?}",
        mind.doing
    );
}
