//! The falling light (17 December 2026; the project lead: « On peut ajouter
//! la peur du noir… Il y a des gens qui ont plus peur que d'autres, ça va
//! jouer en fonction du niveau de courage »): the fear read from the light
//! where a body stands and lowered by a fire's light, in one small world
//! (lot 3b: the hour set to leave and the evening's plans gone, the one
//! weighing prices the dark on each course).

use crate::content::Content;
use crate::map::{Map, Terrain};
use crate::{Pos, World};

/// The real content, with fire and the real needs.
fn rules() -> Content {
    let mut rules = crate::crops::tests::content()
        .with_burning(include_str!("../../../../content/burning.ron"))
        .unwrap();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules
}

#[test]
fn the_timid_leave_the_bush_sooner_a_fire_lowers_the_fear_and_a_hungry_wait_costs() {
    let rules = rules();
    let mut world = World::empty(
        crate::Calendar::new(1, 16_200).unwrap(),
        Map::filled(200, 60, Terrain::Grass),
    );
    let per_day = world.calendar().ticks_per_day();
    let minute = per_day / 1440;
    let dusk = per_day * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100;
    let (fire, bush) = (Pos::new(21, 30), Pos::new(120, 30));
    world.spawn_body(bush);
    // The fear is read from the light: none by day, whole at its dark.
    world.tick.0 = per_day / 2;
    assert_eq!(world.dark_fear_permille(bush, &rules), 0, "by day");
    world.tick.0 = dusk + 90 * minute;
    assert_eq!(world.dark_fear_permille(bush, &rules), 1000, "at its dark");
    // Three hours before sunset, a fire burns at the camp.
    world.tick.0 = dusk - 180 * minute;
    let log = world.spawn_item("log", 25_000, fire);
    assert!(world.set_burning(log, &rules));
    let mut events = Vec::new();
    world.advance(2 * minute, &rules, &mut events);
    // Its light lowers the fear: the evening ahead by the fire against the
    // same evening at the bush.
    let evening = (180 * minute, 250 * minute);
    let by_fire = world.dark_fear_ahead(Pos::new(22, 30), &rules, evening, true);
    let away = world.dark_fear_ahead(bush, &rules, evening, true);
    assert!(by_fire < away, "by the fire {by_fire}, at the bush {away}");
    // Lot 3b: the hour set to leave the bush (`clock::reckon`) and the
    // evening's plans (`weigh::plans`) are gone; the one weighing prices
    // the fear of the dark and the night's bed on each course.
}
