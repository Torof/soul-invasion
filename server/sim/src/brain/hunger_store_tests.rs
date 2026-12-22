//! Hunger sends one to eat, a store wanted or not (21 December 2026; the
//! project lead: « Ok, vas-y… je suis d'accord pour ton plan, on y va »):
//! what a body wants in hand from its gathering is what it will eat, its
//! reserve on top; at dusk, staying to gather is weighed for what it will
//! eat of it, its store's want on top, in one small world.

use super::{Bears, Brains, Place, Seen, carry, place_of, place_side, store, walk_permille, weigh};
use crate::content::Content;
use crate::map::{Map, Terrain};
use crate::memory::Store;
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
fn hunger_sends_one_to_gather_and_to_stay_and_gather_whether_it_wants_a_store_or_not() {
    let rules = rules();
    let mut world = World::empty(
        crate::Calendar::new(1, 16_200).unwrap(),
        Map::filled(200, 60, Terrain::Grass),
    );
    let per_day = world.calendar().ticks_per_day();
    let minute = per_day / 1440;
    let dusk = per_day * u64::from(rules.needs.night_from_percent.get(world.time().season)) / 100;
    let (camp, bush) = (Pos::new(20, 30), Pos::new(120, 30));
    let id = world.spawn_body(bush);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, camp);
    let mut mind = brains.minds.remove(&id).unwrap();
    mind.walk_kilotile = walk_permille(&world, &rules, world.body(id).unwrap(), &mind.effort, 1000);
    // A rich bush where it stands, bearing: more an hour than a day of
    // its eating.
    mind.seasons.kinds = vec![(
        1,
        Some(Bears {
            crop: 0,
            year: 1,
            kj: 20_000,
            per_hour_g: 2_000,
        }),
        1,
    )];
    let mut place = Place::default();
    place.kinds.push(Seen {
        kind: 1,
        plants: 1,
        holding: 1,
        best_kj: 20_000,
        looked: None,
    });
    mind.places
        .insert(place_of(bush, place_side(&rules)), place);
    // Without the act « carry home and lay », it wants no reserve: sated,
    // nothing sends it to gather; hungry, what it will eat does.
    store::refresh_store(&world, &rules, id, &mut mind);
    assert!(!carry::holds(&rules, &mind));
    assert_eq!(store::wanted_now(&rules, &mind), 0);
    let body = |world: &World| world.body(id).unwrap().clone();
    world.bodies[0].condition.hunger = Gauge::at(0);
    world.bodies[0].condition.press_at(0);
    assert_eq!(store::to_gather(&rules, &body(&world), &mind), 0);
    world.bodies[0].condition.hunger = Gauge::at(60);
    world.bodies[0].condition.press_at(60);
    assert_eq!(
        store::to_gather(&rules, &body(&world), &mind),
        60 * u64::from(rules.needs.kj_per_hunger_point)
    );
    // Two hours before its dark at the bush, 100 m from its camp: staying
    // to gather is weighed for what it will eat of it, its hunger; sated
    // and wanting no store, nothing to stay for.
    world.tick.0 = dusk - 120 * minute;
    mind.light_umin = super::light_left_umin(&world, &rules);
    let plans = |world: &World, wanted_kj: u64| {
        let b = body(world);
        weigh::plans(
            world,
            &rules,
            (id, &b, bush, camp),
            &mind,
            &Store::new(),
            weigh::Seen {
                sighted: true,
                wanted_kj,
                hearth_kj: 0,
                home_tiles: Some(100),
                room_kj: u64::MAX,
            },
        )
    };
    let gathered = |p: &weigh::Plans| p.parts[1].unwrap().food - p.parts[3].unwrap().food;
    let hungry = plans(&world, 0);
    assert!(
        hungry.stay.is_some(),
        "hungry, staying to gather is weighed"
    );
    // A day's eating is 1,000 ‰: a hunger of 60 points is 600 ‰ of it.
    let eaten = gathered(&hungry);
    assert!(
        (590..=600).contains(&eaten),
        "what it eats of it: {eaten} ‰"
    );
    // Its store's want on top: it gathers more.
    let storing = plans(&world, 5_000);
    assert!(gathered(&storing) > eaten, "{} ‰", gathered(&storing));
    world.bodies[0].condition.hunger = Gauge::at(0);
    world.bodies[0].condition.press_at(0);
    assert!(plans(&world, 0).stay.is_none(), "sated, no store");
}
