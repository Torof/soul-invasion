//! The evening, one weighing (17 December 2026; the project lead: « Ils
//! sont juste à côté de la rivière… il se lève, il va à la rivière, il
//! boit, il revient, et il dort… Ça prend 1 heure à tout casser »): where
//! it sleeps tonight is one idea weighed at each thought, food counts once
//! where it arrives, and a need met at night is one act held to its end.

use super::{Brains, DrinkingPlace, Food, Mind, News, TripChoice, today, trip_turn, walk_permille};
use crate::content::Content;
use crate::map::{Map, Terrain};
use crate::memory::Store;
use crate::{Event, Gauge, ItemId, Pos, World};

/// The real needs, with the mental map.
fn rules() -> Content {
    let mut rules = crate::crops::tests::content();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.carte = crate::content::Carte::placeholders();
    rules
}

/// Its camp at (20, 30), a pond it knows 100 tiles east, on a grass land
/// 400 × 60, the game's journée (4 h 30 réelles); the body at `at`.
fn by_the_pond(at: Pos) -> (World, Content, Brains) {
    let rules = rules();
    let mut map = Map::filled(400, 60, Terrain::Grass);
    for x in 120..123 {
        for y in 29..32 {
            map.set(Pos::new(x, y), Terrain::Water);
        }
    }
    let mut world = World::empty(crate::Calendar::new(1, 16_200).unwrap(), map);
    let id = world.spawn_body(at);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(20, 30));
    let mind = brains.minds.get_mut(&id).unwrap();
    mind.walk_kilotile = walk_permille(&world, &rules, &world.bodies[0], &mind.effort, 1000);
    // Its body known by the species' form, not a founder's own draw (lot
    // 2): the walk's law, whoever walks.
    mind.soi = super::soi::Soi::innate(&world, &rules);
    let stand = Pos::new(119, 30);
    mind.water.clear();
    mind.water.insert(
        stand.chunk(),
        DrinkingPlace {
            stand,
            water: Pos::new(120, 30),
        },
    );
    (world, rules, brains)
}

#[test]
fn a_thirsty_body_set_off_to_drink_at_nightfall_drinks_and_sleeps_at_camp_within_the_hour() {
    // At its camp in the last of the light, thirsty, tired from its day:
    // it sets off for the pond 100 m east; the dark falls on its way. The
    // walk to drink is held to its end (before, the dark turned it home
    // undrunk, and its thirst sent it out again): it drinks, walks back
    // and lies down at its camp, once, within the game hour.
    let (mut world, rules, mut brains) = by_the_pond(Pos::new(20, 30));
    let id = world.bodies[0].id();
    let dusk = world.calendar().ticks_per_day()
        * u64::from(rules.needs.night_from_percent.get(world.time().season))
        / 100;
    world.tick.0 = dusk - world.calendar().ticks_per_day() / 1440;
    world.bodies[0].condition.thirst = Gauge::at(85);
    world.bodies[0].condition.fatigue = Gauge::at(80);
    // It set off for the pond in the last of the light.
    let place = DrinkingPlace {
        stand: Pos::new(119, 30),
        water: Pos::new(120, 30),
    };
    brains.minds.get_mut(&id).unwrap().doing = super::Doing::ToDrink(place);
    world.queue(crate::Intention::move_to(id, place.stand));
    let hour = world.calendar().ticks_per_day() / 24;
    let camp = Pos::new(20, 30);
    let at_camp = |p: Pos| (p.x - camp.x).abs() <= 8 && (p.y - camp.y).abs() <= 8;
    let (mut drank, mut asleep_at, mut left) = (None, None, 0);
    let mut was_home = true;
    let mut events = Vec::new();
    for t in 0..hour * 2 {
        events.clear();
        world.step(&rules, &mut events);
        if drank.is_none()
            && events
                .iter()
                .any(|e| matches!(e, Event::BodyDrank { body, .. } if *body == id))
        {
            drank = Some(t);
        }
        for (_, decision) in brains.think(&world, &rules, &events) {
            world.queue(decision.intention);
        }
        let body = world.body(id).unwrap();
        let home = at_camp(body.pos());
        left += u32::from(was_home && !home);
        was_home = home;
        if drank.is_some() && body.condition().asleep && asleep_at.is_none() {
            asleep_at = Some((t, body.pos()));
        }
    }
    assert!(drank.is_some(), "it drank");
    let (t, at) = asleep_at.expect("it slept again");
    assert!(at_camp(at), "at its camp: {at:?}");
    assert!(t <= hour, "within the hour: {t} ticks, an hour {hour}");
    assert_eq!(left, 1, "one walk to the water and back, no loop");
}

#[test]
fn far_out_at_its_hour_with_food_in_sight_it_picks_it_up_and_goes_home() {
    // 300 tiles out, its hour come with the light enough for its walk,
    // food lying in its sight, its store not met: the food is worth one
    // count where it arrives, picked up either way; its night at home
    // wins, and its walk home is due. The next thought holds the idea.
    let (mut world, rules, mut brains) = by_the_pond(Pos::new(320, 30));
    let id = world.bodies[0].id();
    world.tick.0 = world.calendar().ticks_per_day() * 55 / 100;
    world.bodies[0].condition.hunger = Gauge::at(40);
    world.bodies[0].condition.press_at(40);
    let mut mind: Mind = brains.minds.remove(&id).unwrap();
    mind.food.insert(ItemId(1), (Pos::new(322, 31), 500));
    let mut food = Food::default();
    food.refresh(&world, &rules);
    let turn = |world: &World, mind: &mut Mind| {
        let body = world.body(id).unwrap();
        let mut news = Vec::new();
        trip_turn(
            world,
            &rules,
            (id, body, body.pos()),
            mind,
            (&food, true, (0, 4_000), true),
            (&Store::new(), &mut news),
        );
        news
    };
    turn(&world, &mut mind);
    let mut c = mind.clock.expect("its hour set");
    c.at = world.tick().0;
    mind.clock = Some(c);
    turn(&world, &mut mind);
    let day = today(&world);
    assert_eq!(mind.out, Some((day, TripChoice::Home)));
    assert!(mind.turned_home(day), "its walk home is due");
    let news = turn(&world, &mut mind);
    assert!(
        !news.iter().any(|n| matches!(n, News::Turned { .. })),
        "held: {news:?}"
    );
}
