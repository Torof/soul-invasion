//! The falling light (17 December 2026; the project lead: « On peut ajouter
//! la peur du noir… Il y a des gens qui ont plus peur que d'autres, ça va
//! jouer en fonction du niveau de courage »): the fear read from the light
//! where a body stands, the twilight's cold, gathering that stops when the
//! next minute no longer pays, and the hunger felt while waiting, in one
//! small world.

use super::{
    Bears, Brains, Mind, News, Place, Seen, TripChoice, clock, place_of, place_side, thought_alone,
    walk_permille,
};
use crate::content::Content;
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

/// A gatherer at `at`, its camp at `camp`, of `will`, believing the fire
/// at `fire` alive, knowing a bush bearing where it stands.
fn gatherer(world: &World, rules: &Content, (at, camp, fire): (Pos, Pos, Pos), will: u8) -> Mind {
    let id = world.bodies().iter().find(|b| b.pos() == at).unwrap().id();
    let mut brains = Brains::new(7);
    brains.adopt_at(world, rules, id, camp);
    let mut mind = brains.minds.remove(&id).unwrap();
    mind.will = will;
    mind.walk_kilotile = walk_permille(world, rules, world.body(id).unwrap(), &mind.effort, 1000);
    mind.fire.alive.push((fire, 1));
    mind.fire.felt = Some(1000);
    mind.seasons.kinds = vec![(
        1,
        Some(Bears {
            crop: 0,
            year: 1,
            kj: 900,
            per_hour_g: 100,
        }),
        1,
    )];
    let mut place = Place::default();
    place.kinds.push(Seen {
        kind: 1,
        plants: 1,
        holding: 1,
        best_kj: 900,
        looked: None,
    });
    mind.places.insert(place_of(at, place_side(rules)), place);
    mind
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
    let (camp, fire, bush) = (Pos::new(20, 30), Pos::new(21, 30), Pos::new(120, 30));
    let timid_id = world.spawn_body(bush);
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
    // Two gatherers at a bush 100 m out, alike but for their will, a fire
    // believed at their camp:
    // each leaves when a minute more there gives less than the fear and
    // the cold it would then feel arriving rather than by the fire. Both
    // leave before their walk home meets the dark; the timid sooner.
    let timid = gatherer(&world, &rules, (bush, camp, fire), 0);
    let mut bold = timid.clone();
    bold.will = 100;
    let body = |at: Pos| world.bodies().iter().find(|b| b.pos() == at).unwrap();
    let at = |mind: &Mind, here: Pos| {
        clock::reckon(&world, &rules, body(here), mind, here)
            .expect("an hour set")
            .at
    };
    let mut no_fire = timid.clone();
    no_fire.fire.alive.clear();
    let last = at(&no_fire, bush);
    let (t, b) = (at(&timid, bush), at(&bold, bush));
    assert!(t < b, "the timid at {t}, the bold at {b}");
    assert!(b <= last, "the bold at {b}, its dark's limit {last}");
    // Half an hour before its dark, at the bush: its list is read to each
    // bed (weighing step 3, 23 December 2026: the bed is the last
    // objective of its list; before, `weigh::plans` priced « home » and
    // « lie » account by account, and this test read the hunger account of
    // each). The fire it believes at its bed, the night's cold and its
    // fears lying out make its bed at home the better: its list sleeps
    // home, lying out worth less.
    world.tick.0 = dusk - 30 * minute;
    world.bodies[0].condition.hunger = Gauge::at(60);
    world.bodies[0].condition.press_at(60);
    let mut timid = timid;
    let (_, news) = thought_alone(&world, &rules, timid_id, &mut timid);
    let day = super::today(&world);
    assert_eq!(timid.out, Some((day, TripChoice::Home)), "{news:?}");
    assert!(
        news.iter()
            .any(|n| matches!(n, News::Turned { balance, .. } if *balance < 0)),
        "lying out is worth less than its bed: {news:?}"
    );
}
