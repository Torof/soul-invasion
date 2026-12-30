//! The laws of fire in the world (D62), each on its own small world.

use super::*;
use crate::map::Map;
use crate::time::Calendar;
use crate::{Intention, ItemId, Pos};

/// The repository's content, with its laws of fire.
fn rules() -> Content {
    crate::crops::tests::content()
        .with_burning(include_str!("../../../../content/burning.ron"))
        .expect("the repository's burning.ron is valid")
}

/// A day of 14,400 ticks: ten a minute of the clock.
fn calendar() -> Calendar {
    Calendar::new(10, 1440).unwrap()
}

/// A world of one terrain, `side` tiles square, on its first day at
/// dawn.
fn world_of(terrain: Terrain, side: u32) -> World {
    World::empty(calendar(), Map::filled(side, side, terrain))
}

/// Ticks of `minutes` minutes of the clock in [`calendar`].
fn minutes(m: u64) -> u64 {
    m * 10
}

fn run(w: &mut World, rules: &Content, ticks: u64) -> Vec<Event> {
    let mut events = Vec::new();
    w.advance(ticks, rules, &mut events);
    events
}

/// To the first tick of journée `day` (from 1).
fn to_day(w: &mut World, rules: &Content, day: u64) {
    let target = (day - 1) * w.calendar().ticks_per_day();
    let now = w.tick().0;
    run(w, rules, target - now);
}

#[test]
fn the_fire_dice_are_their_own() {
    assert!(!crate::r#gen::scatter::purpose::ALL.contains(&BURNING));
}

#[test]
fn the_repository_laws_parse_and_check() {
    let rules = rules();
    let law = rules.burning.as_ref().unwrap();
    assert!(law.check(&rules).is_ok());
    let mut bad = law.clone();
    bad.tree.drop_material = "flint".to_owned();
    assert!(bad.check(&rules).is_err(), "flint does not burn");
    // Without the file, nothing burns.
    let none = crate::crops::tests::content();
    let mut w = world_of(Terrain::Rock, 8);
    let branch = w.spawn_item("branch", 1500, Pos::new(2, 2));
    assert!(!w.set_burning(branch, &none));
}

#[test]
fn a_branch_flames_then_glows_then_is_ash() {
    let rules = rules();
    // On rock: nothing under it burns.
    let mut w = world_of(Terrain::Rock, 8);
    let branch = w.spawn_item("branch", 1500, Pos::new(2, 2));
    assert!(w.set_burning(branch, &rules));
    assert_eq!(w.burning(branch), Some(true));
    // 1.5 kg: √1.5 × 30 = 36 minutes of flames, losing three quarters.
    run(&mut w, &rules, minutes(30));
    assert_eq!(w.burning(branch), Some(true));
    let mass = w.item(branch).unwrap().mass_g();
    assert!((500..1000).contains(&mass), "{mass}");
    run(&mut w, &rules, minutes(10));
    assert_eq!(w.burning(branch), Some(false), "embers after 37 minutes");
    // Then √1.5 × 60 = 73 minutes of embers, and nothing.
    run(&mut w, &rules, minutes(60));
    assert_eq!(w.burning(branch), Some(false));
    let events = run(&mut w, &rules, minutes(20));
    assert!(w.item(branch).is_none(), "burnt to ash");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::ItemRemoved { item, .. } if *item == branch))
    );
    let log = w.fire_log();
    assert_eq!(log.fires.len(), 1);
    assert!(log.fires[0].out_tick.is_some());
}

#[test]
fn wood_laid_on_embers_catches_and_flames_again() {
    let rules = rules();
    let mut w = world_of(Terrain::Rock, 8);
    let first = w.spawn_item("branch", 1500, Pos::new(2, 2));
    w.set_burning(first, &rules);
    run(&mut w, &rules, minutes(45));
    assert_eq!(w.burning(first), Some(false), "embers");
    // A branch beside it, on the next tile, does not catch; one laid on
    // the embers does, in minutes.
    let beside = w.spawn_item("branch", 1500, Pos::new(3, 2));
    let laid = w.spawn_item("branch", 1500, Pos::new(2, 2));
    let stone = w.spawn_item("flint", 400, Pos::new(2, 2));
    run(&mut w, &rules, minutes(20));
    assert_eq!(w.burning(laid), Some(true), "it flames again");
    assert_eq!(w.burning(beside), None);
    assert_eq!(w.burning(stone), None, "a flint does not burn");
}

#[test]
fn a_brand_burns_on_in_the_hand_glowing_till_its_fire_reaches_the_hand_and_is_let_go() {
    let rules = rules();
    // Rock cannot be walked: a body stands on a strip of grass.
    let mut map = Map::filled(8, 8, Terrain::Rock);
    map.set(Pos::new(2, 2), Terrain::Grass);
    map.set(Pos::new(3, 2), Terrain::Grass);
    let mut w = World::empty(calendar(), map);
    let body = w.spawn_body(Pos::new(2, 2));
    let branch = w.spawn_item("branch", 1500, Pos::new(2, 2));
    w.set_burning(branch, &rules);
    w.queue(Intention::PickUp { body, item: branch });
    run(&mut w, &rules, 1);
    assert!(w.body(body).unwrap().has(branch), "taken by its cold end");
    let events = run(&mut w, &rules, minutes(20));
    assert_eq!(w.burning(branch), Some(true), "it burns on in the hand");
    assert!(w.fire_log().brands.contains_key(&branch));
    let load = w.body(body).unwrap().load_g();
    assert!(load < 1500, "lighter as it burns: {load}");
    assert!(
        !events.iter().any(|e| matches!(e, Event::Burnt { .. })),
        "held by its cold end, its flames do not burn"
    );
    assert_eq!(w.body(body).unwrap().condition().vitality.points(), 100);
    // At 37 minutes it is embers, carried glowing by its cold end (block
    // 2, lot L4: a real firebrand); the hand is not reached yet.
    let events = run(&mut w, &rules, minutes(30));
    assert_eq!(w.burning(branch), Some(false), "glowing in the hand");
    assert!(w.body(body).unwrap().has(branch));
    assert!(!events.iter().any(|e| matches!(e, Event::Burnt { .. })));
    // Some half hour into its embers, what is left falls to the share the
    // hand holds (15 %): the fire has reached the hand.
    let events = run(&mut w, &rules, minutes(30));
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Burnt { body: b, held: Some(h), flames: false, .. } if *b == body && *h == branch
        )),
        "burnt in the hand"
    );
    assert!(!w.body(body).unwrap().has(branch), "let go");
    assert_eq!(w.item(branch).unwrap().pos(), Some(Pos::new(2, 2)));
    assert_eq!(
        w.body(body).unwrap().pos(),
        Pos::new(3, 2),
        "it stepped off the embers at its feet"
    );
    let vitality = w.body(body).unwrap().condition().vitality.points();
    assert!(vitality < 100 && vitality > 80, "{vitality}");
    assert!(w.fire_log().burns.iter().any(|b| b.body == body && b.held));
}

#[test]
fn a_branch_laid_on_embers_catches_and_feeds_the_fire_past_its_death_and_a_stone_gives_nothing() {
    // The gesture "lay on" (2 December 2026): the world says what comes
    // of it, by the law of catching, over the gesture's ten minutes.
    let rules = rules();
    // Rock cannot be walked: the body stands on grass beside the embers.
    let mut map = Map::filled(8, 8, Terrain::Rock);
    map.set(Pos::new(3, 3), Terrain::Grass);
    let mut w = World::empty(calendar(), map);
    let body = w.spawn_body(Pos::new(3, 3));
    let embers = w.spawn_item("branch", 1500, Pos::new(4, 3));
    w.set_burning(embers, &rules);
    run(&mut w, &rules, minutes(40));
    assert_eq!(w.burning(embers), Some(false), "embers");
    let lay = |w: &mut World, material: &str| {
        let item = w.spawn_item(material, 1500, Pos::new(3, 3));
        w.queue(Intention::PickUp { body, item });
        run(w, &rules, 1);
        w.queue(Intention::LayOn {
            body,
            item,
            on: embers,
        });
        let events = run(w, &rules, minutes(11));
        let gave = events.iter().find_map(|e| match e {
            Event::Gestured {
                gesture: crate::hands::Gesture::LayOn,
                gave,
                ..
            } => Some(*gave),
            _ => None,
        });
        (item, gave.expect("the gesture ended"))
    };
    let (stone, gave) = lay(&mut w, "flint");
    assert_eq!(gave, None, "a stone does not catch");
    assert_eq!(
        w.item(stone).unwrap().pos(),
        Some(Pos::new(4, 3)),
        "laid on them"
    );
    assert_eq!(w.burning(stone), None);
    let (branch, gave) = lay(&mut w, "branch");
    assert_eq!(gave, Some(branch), "the branch caught");
    assert_eq!(w.item(branch).unwrap().pos(), Some(Pos::new(4, 3)));
    assert_eq!(
        w.burning(branch),
        Some(true),
        "it flames: the fire lives on"
    );
    assert!(!w.body(body).unwrap().has(branch));
    // The measures: two layings on the fire, one caught; the fire fed by
    // that body; once the first branch's embers die, the fire lives on
    // by what hands made catch alone, beyond its natural death.
    let log = w.fire_log();
    let lays: Vec<_> = log.lays.iter().map(|l| (l.on_fire, l.caught)).collect();
    assert_eq!(lays, vec![(true, None), (true, Some(1))]);
    assert_eq!(log.fires[0].fed, 1);
    assert!(log.fires[0].fed_by.contains(&body));
    assert_eq!(log.fires[0].wild_out_tick, None);
    assert!(
        log.at_hand.iter().any(|(b, _)| *b == body) && log.at_hand_minutes > 0,
        "it stood within the hands' sight of a burning thing"
    );
    // Its embers, alone, would be ash now; under the branch laid on
    // them they keep in the hearth's one bed (block 2, lot L3).
    run(&mut w, &rules, minutes(60));
    assert_eq!(w.burning(embers), Some(false), "kept in the bed");
    let fire = &w.fire_log().fires[0];
    assert_eq!(fire.out_tick, None, "it burns on, fed");
    // The bed spent, both are ash together.
    run(&mut w, &rules, minutes(13 * 60));
    assert_eq!(w.burning(embers), None, "the first branch is ash");
    assert_eq!(w.burning(branch), None);
}

#[test]
fn a_sleeper_in_flames_is_burnt_wakes_and_steps_off() {
    let rules = rules();
    let mut w = world_of(Terrain::Grass, 8);
    let body = w.spawn_body(Pos::new(4, 4));
    let index = w.index_of(body).unwrap();
    // Tired out: it sleeps on through the day.
    w.bodies[index].condition.asleep = true;
    w.bodies[index].condition.fatigue = crate::Gauge::at(90);
    let branch = w.spawn_item("branch", 1500, Pos::new(4, 4));
    w.set_burning(branch, &rules);
    let events = run(&mut w, &rules, minutes(1));
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Burnt { body: b, flames: true, asleep: true, held: None, .. } if *b == body
        )),
        "{events:?}"
    );
    // The pain woke it (it may sleep again where it stepped).
    assert!(events.iter().any(
        |e| matches!(e, Event::ConditionChanged { body: b, summary } if *b == body && !summary.5)
    ));
    let b = w.body(body).unwrap();
    assert_ne!(b.pos(), Pos::new(4, 4), "it stepped off the fire");
    assert!(b.condition().vitality.points() <= 90);
    // Without the law of the burn, a sleeper lies in a fire unharmed, as
    // before.
    let mut none = rules.clone();
    none.burning.as_mut().unwrap().hurt = None;
    let mut w = world_of(Terrain::Grass, 8);
    let body = w.spawn_body(Pos::new(4, 4));
    let branch = w.spawn_item("branch", 1500, Pos::new(4, 4));
    w.set_burning(branch, &none);
    let events = run(&mut w, &none, minutes(5));
    assert!(!events.iter().any(|e| matches!(e, Event::Burnt { .. })));
    assert_eq!(w.body(body).unwrap().pos(), Pos::new(4, 4));
}

#[test]
fn dry_ground_carries_a_fire_and_wet_ground_does_not() {
    let mut rules = rules();
    // Grass at its most: in summer, 800 a passing, well over the
    // lattice's threshold of 500.
    rules.burning.as_mut().unwrap().most_tiles = 300;
    rules.burning.as_mut().unwrap().grass.spread_permille = 1000;
    let law = rules.burning.clone().unwrap();
    // Winter: the ground is wet, a strike on open grass lights nothing.
    let mut w = world_of(Terrain::Grass, 96);
    to_day(&mut w, &rules, 49);
    w.lightning_strike(Pos::new(48, 48), &law, &rules);
    assert_eq!(w.fire_log().fires.len(), 0);
    assert_eq!(w.fire_log().struck_nothing, 1);
    // Summer, by day: dry grass runs to the fire's bound.
    let mut w = world_of(Terrain::Grass, 96);
    to_day(&mut w, &rules, 20);
    run(&mut w, &rules, minutes(300));
    w.lightning_strike(Pos::new(48, 48), &law, &rules);
    run(&mut w, &rules, minutes(600));
    let fire = &w.fire_log().fires[0];
    assert!(fire.tiles > 20, "{fire:?}");
    assert!(fire.tiles <= 300 && fire.bounded, "{fire:?}");
    assert!(w.burnt(Pos::new(48, 48)));
    // Water stops it: a river across the meadow.
    let mut map = Map::filled(96, 96, Terrain::Grass);
    for y in 0..96 {
        map.set(Pos::new(50, y), Terrain::Water);
    }
    let mut w = World::empty(calendar(), map);
    to_day(&mut w, &rules, 20);
    run(&mut w, &rules, minutes(300));
    w.lightning_strike(Pos::new(40, 48), &law, &rules);
    run(&mut w, &rules, minutes(600));
    assert!((51..96).all(|x| (0..96).all(|y| !w.burnt(Pos::new(x, y)))));
}

#[test]
fn a_burnt_plant_loses_its_crop_of_the_cycle() {
    let (mut w, mut content, chunk, bush) = crate::crops::tests::valley_with("raspberry");
    content = content
        .with_burning(include_str!("../../../../content/burning.ron"))
        .unwrap();
    crate::crops::tests::run_to(&mut w, &content, 20);
    let crop = content
        .crops
        .iter()
        .position(|c| c.gives == "raspberries")
        .unwrap();
    let before = w.ripe_of_crop(chunk, bush.source, bush.at, crop);
    assert!(before.is_some(), "ripe in summer");
    let tile = bush.at.tile();
    assert!(matches!(
        w.map().get(tile),
        Some(Terrain::Grass | Terrain::Forest)
    ));
    let law = content.burning.clone().unwrap();
    let fire = w.new_fire(Cause::Set, tile, false);
    w.ignite_ground(tile, fire, &law, &content);
    assert_eq!(w.ripe_of_crop(chunk, bush.source, bush.at, crop), None);
    assert!(w.fire_log().fires[0].food_g >= u64::from(before.unwrap().1));
}

#[test]
fn lightning_falls_in_the_warm_seasons_and_never_in_winter() {
    let mut rules = rules();
    // Ten thousand times the compression, to count many on a small world.
    rules.burning.as_mut().unwrap().compression = 1_000_000;
    let mut w = world_of(Terrain::Rock, 256);
    w.set_life_seed(7);
    let per_day = w.calendar().ticks_per_day();
    run(&mut w, &rules, 64 * per_day);
    let log = w.fire_log();
    // On rock nothing burns: every strike is struck nothing.
    let strikes: u32 = log.strikes.values().sum();
    assert_eq!(strikes, log.struck_nothing);
    assert!(strikes > 30, "{strikes}");
    // Counted again by season, from the same draws: none in winter.
    let mut w = world_of(Terrain::Rock, 256);
    w.set_life_seed(7);
    let mut by_season = [0_u32; 4];
    for count in &mut by_season {
        let before: u32 = w.fire_log().strikes.values().sum();
        run(&mut w, &rules, 16 * per_day);
        *count = w.fire_log().strikes.values().sum::<u32>() - before;
    }
    assert_eq!(by_season[3], 0, "{by_season:?}");
    assert!(
        by_season[1] > by_season[0] && by_season[1] > by_season[2],
        "{by_season:?}"
    );
}

#[test]
fn a_strike_goes_to_the_tallest_tree_which_smoulders_and_drops_burning_wood() {
    let (mut w, content, _, _) = crate::crops::tests::valley_with("hazel");
    let content = content
        .with_burning(include_str!("../../../../content/burning.ron"))
        .unwrap();
    let law = content.burning.clone().unwrap();
    // A point in the woods: the first forest tile with trees near.
    let pos = (0..256)
        .flat_map(|y| (0..256).map(move |x| Pos::new(x, y)))
        .find(|p| w.map().get(*p) == Some(Terrain::Forest) && w.tallest_near(*p, 30).is_some())
        .unwrap();
    let at = w.tallest_near(pos, 30).unwrap();
    let tallest = |w: &World| -> f32 {
        let mut most = 0.0_f32;
        for cy in -1..=1 {
            for cx in -1..=1 {
                let c = ChunkPos::new(pos.chunk().x + cx, pos.chunk().y + cy);
                for t in w.trees_in(c).iter() {
                    let p = t.at.tile();
                    if (p.x - pos.x).pow(2) + (p.y - pos.y).pow(2) <= 900 {
                        most = most.max(content.species[t.species].height_m);
                    }
                }
            }
        }
        most
    };
    let struck_height = {
        let c = at.chunk();
        w.trees_in(c)
            .iter()
            .find(|t| t.at.tile() == at)
            .map(|t| content.species[t.species].height_m)
            .unwrap()
    };
    assert!((struck_height - tallest(&w)).abs() < f32::EPSILON);
    w.lightning_strike(pos, &law, &content);
    let fire = &w.fire_log().fires[0];
    assert!(fire.tree && fire.at == at);
    assert_eq!(fire.things, law.tree.drops, "burning branches dropped");
    // It smoulders after its hour of flames.
    let per_day = w.calendar().ticks_per_day();
    let mut events = Vec::new();
    w.advance(ticks_of(90, per_day), &content, &mut events);
    assert!(
        w.fires
            .trees
            .iter()
            .any(|t| t.at == at && t.flames_end <= w.tick().0)
    );
}

#[test]
fn a_fire_lights_the_night_by_the_square_of_the_distance() {
    let rules = rules();
    let mut w = world_of(Terrain::Rock, 64);
    // Deep in the night.
    run(&mut w, &rules, minutes(1300));
    assert!(w.is_night(&rules));
    let dark = w.lux_at(Pos::new(30, 20), &rules).unwrap();
    let log = w.spawn_item("log", 25_000, Pos::new(10, 20));
    w.set_burning(log, &rules);
    run(&mut w, &rules, minutes(2));
    let near = w.lux_at(Pos::new(13, 20), &rules).unwrap() - dark;
    let far = w.lux_at(Pos::new(16, 20), &rules).unwrap() - dark;
    assert!(near > 1.0, "{near}");
    let ratio = near / far;
    assert!((3.5..4.5).contains(&ratio), "{ratio}");
    // A body sees it from afar under the open sky.
    assert_ne!(w.burning_seen_from(Pos::new(60, 60), &rules), []);
}

#[test]
fn a_fire_keeps_the_night_cold_off_those_close_to_it() {
    let rules = rules();
    let mut map = Map::filled(32, 8, Terrain::Rock);
    for x in 0..32 {
        map.set(Pos::new(x, 4), Terrain::Grass);
    }
    let mut w = World::empty(calendar(), map);
    let near = w.spawn_body(Pos::new(3, 4));
    let far = w.spawn_body(Pos::new(30, 4));
    // At dusk, a log burning a metre from the first, on rock.
    run(&mut w, &rules, minutes(1000));
    let log = w.spawn_item("log", 25_000, Pos::new(3, 3));
    w.set_burning(log, &rules);
    run(&mut w, &rules, minutes(240));
    let cold = |w: &World, b| w.body(b).unwrap().condition().cold.points();
    assert!(cold(&w, far) > 0, "the night is cold");
    assert!(
        cold(&w, near) * 2 < cold(&w, far),
        "{} {}",
        cold(&w, near),
        cold(&w, far)
    );
    assert!(w.fire_log().warm_nights.iter().any(|(b, _)| *b == near));
    assert!(!w.fire_log().warm_nights.iter().any(|(b, _)| *b == far));
}

#[test]
fn a_burn_leaves_roasted_seeds_and_nuts_and_the_small_animals_it_killed_and_soft_fruit_burns() {
    // Piece 3 of fire (2 December 2026): the burn feeds, as in the real
    // world. A struck hazel's ripe nuts fall roasted beside its trunk,
    // half of them; a burnt cereal's ripe grain lies roasted on its
    // tile; a raspberry burns whole; a tile of grass that burns leaves
    // the small animals it killed by the litter's count a hectare.
    let with_fire = |content: Content| {
        content
            .with_burning(include_str!("../../../../content/burning.ron"))
            .unwrap()
    };
    let lying = |w: &World, material: &str| -> Vec<(Pos, u32)> {
        w.fire_log()
            .left_food
            .keys()
            .filter_map(|id| w.item(*id))
            .filter(|i| i.material() == material)
            .map(|i| (i.pos().unwrap(), i.mass_g()))
            .collect()
    };
    // The hazel, struck in autumn.
    let (mut w, content, chunk, hazel) = crate::crops::tests::valley_with("hazel");
    let content = with_fire(content);
    crate::crops::tests::run_to(&mut w, &content, 30);
    let crop = content
        .crops
        .iter()
        .position(|c| c.gives == "hazelnuts")
        .unwrap();
    let (_, ripe) = w.ripe_of_crop(chunk, hazel.source, hazel.at, crop).unwrap();
    let trunk = hazel.at.tile();
    w.strike_tree(trunk, &content);
    assert_eq!(w.ripe_of_crop(chunk, hazel.source, hazel.at, crop), None);
    let nuts = lying(&w, "hazelnuts");
    assert_eq!(nuts.len(), 1);
    assert_eq!(nuts[0].1, ripe / 2, "half the ripe nuts, roasted");
    let (p, _) = nuts[0];
    assert!((p.x - trunk.x).abs() <= 1 && (p.y - trunk.y).abs() <= 1 && p != trunk);
    assert_eq!(w.fire_log().fires[0].roasted_g, u64::from(ripe / 2));
    // The cereal and the raspberry, ripe, their ground burning.
    for (kind, gives, day, kept) in [
        ("wild_cereal", "grain", 25, true),
        ("raspberry", "raspberries", 20, false),
    ] {
        let (mut w, content, chunk, plant) = crate::crops::tests::valley_with(kind);
        let mut content = with_fire(content);
        let law = content.burning.as_mut().unwrap();
        law.dry_permille.spring = 1000;
        law.dry_permille.summer = 1000;
        law.dry_permille.autumn = 1000;
        law.forest.killed_per_ha_milli = 0;
        law.grass.killed_per_ha_milli = 0;
        crate::crops::tests::run_to(&mut w, &content, day);
        let crop = content.crops.iter().position(|c| c.gives == gives).unwrap();
        let (_, ripe) = w
            .ripe_of_crop(chunk, plant.source, plant.at, crop)
            .expect("ripe");
        let tile = plant.at.tile();
        let law = content.burning.clone().unwrap();
        let fire = w.new_fire(Cause::Set, tile, false);
        w.ignite_ground(tile, fire, &law, &content);
        let left = lying(&w, gives);
        if kept {
            assert_eq!(left, vec![(tile, ripe / 2)], "{gives}");
        } else {
            assert!(left.is_empty(), "{gives} burn whole");
        }
    }
    // Grass that burns, every tile killing (the count raised for the
    // test): a vole of meat lies on it.
    let mut rules = rules();
    let law = rules.burning.as_mut().unwrap();
    law.grass.killed_per_ha_milli = 10_000_000;
    let mut w = world_of(Terrain::Grass, 8);
    let law = rules.burning.clone().unwrap();
    let fire = w.new_fire(Cause::Set, Pos::new(3, 3), false);
    w.ignite_ground(Pos::new(3, 3), fire, &law, &rules);
    let feeds = law.feeds.as_ref().unwrap();
    assert_eq!(
        lying(&w, &feeds.animal_material),
        vec![(Pos::new(3, 3), feeds.animal_g)]
    );
    assert_eq!(w.fire_log().fires[0].animals, 1);
}

/// A wed couple on grass, the wife at (5, 5) and her husband two tiles
/// east, holding their kit fire (block 2, lot L3).
fn a_couple_with_its_kit(rules: &Content) -> (World, BodyId, BodyId) {
    let mut w = world_of(Terrain::Grass, 24);
    let wife = w.spawn_body(Pos::new(5, 5));
    let husband = w.spawn_body(Pos::new(7, 5));
    for (me, other) in [(wife, husband), (husband, wife)] {
        let index = w.index_of(me).unwrap();
        w.bodies[index].spouse = Some(other);
    }
    w.give_kit_fire((wife, husband), rules);
    (w, wife, husband)
}

/// The tiles things burn on now.
fn burning_tiles(w: &World) -> Vec<Pos> {
    w.fires
        .things
        .keys()
        .filter_map(|&id| w.item(id).and_then(crate::Item::pos))
        .collect()
}

#[test]
fn a_couple_lights_its_kit_fire_beside_its_bed_toward_the_spouse_the_first_evening_and_once() {
    let rules = rules();
    let (mut w, wife, husband) = a_couple_with_its_kit(&rules);
    let lone = w.spawn_body(Pos::new(20, 20));
    assert!(w.holds_kit_fire(wife) && w.holds_kit_fire(husband));
    assert!(!w.holds_kit_fire(lone), "the unwed hold none");
    // By day, lying down lights nothing.
    let mut events = Vec::new();
    w.queue(Intention::Sleep { body: wife });
    w.step(&rules, &mut events);
    assert_eq!(burning_tiles(&w), []);
    w.queue(Intention::Wake { body: wife });
    w.step(&rules, &mut events);
    // At nightfall, where she lies, on the tile toward her husband.
    run(&mut w, &rules, minutes(1080));
    assert!(w.is_night(&rules));
    for body in [wife, husband, lone] {
        w.queue(Intention::Sleep { body });
    }
    w.step(&rules, &mut events);
    assert_eq!(burning_tiles(&w), [Pos::new(6, 5)]);
    // The world knows who lit it, as who laid any thing (decision lot 2):
    // the first of the two to lie down.
    let lit: Vec<Option<BodyId>> = w
        .burning_lying_on(Pos::new(6, 5))
        .iter()
        .map(|&(item, _)| w.item(item).and_then(crate::Item::laid_by))
        .collect();
    assert_eq!(lit, [Some(husband)]);
    assert!(!w.holds_kit_fire(wife) && !w.holds_kit_fire(husband));
    assert_eq!(w.fire_log().fires.last().map(|f| f.cause), Some(Cause::Kit));
    // Laid on earth cleared of its grass: the dry grass around it does
    // not catch from it.
    run(&mut w, &rules, minutes(30));
    assert!(w.fires.ground.is_empty() && !w.burnt(Pos::new(6, 5)));
}

#[test]
fn a_fire_warms_by_the_square_of_the_distance() {
    let rules = rules();
    // On grass, the branch on a stone where the ground does not catch.
    let mut map = Map::filled(32, 32, Terrain::Grass);
    map.set(Pos::new(10, 10), Terrain::Rock);
    let mut w = World::empty(calendar(), map);
    let one = w.spawn_body(Pos::new(11, 10));
    let two = w.spawn_body(Pos::new(10, 12));
    let five = w.spawn_body(Pos::new(5, 10));
    run(&mut w, &rules, minutes(1200));
    let branch = w.spawn_item("branch", 1500, Pos::new(10, 10));
    w.set_burning(branch, &rules);
    run(&mut w, &rules, minutes(2));
    let (one, two, five) = (
        w.warmth_permille(one),
        w.warmth_permille(two),
        w.warmth_permille(five),
    );
    // A branch in flames: ~97 W a square metre at a metre, against the
    // 80 W a body needs; a quarter of it at two, a 25th at five.
    assert_eq!(one, 1000);
    assert!((250..=350).contains(&two), "{two}");
    assert!(five * 5 < two && five > 0, "{two} {five}");
}

#[test]
fn a_kit_fire_spares_the_couple_the_night_cold() {
    let rules = rules();
    let (mut w, wife, husband) = a_couple_with_its_kit(&rules);
    let lone = w.spawn_body(Pos::new(20, 20));
    run(&mut w, &rules, minutes(1080));
    let mut events = Vec::new();
    for body in [wife, husband, lone] {
        w.queue(Intention::Sleep { body });
    }
    w.step(&rules, &mut events);
    let cold = |w: &World, b| w.body(b).unwrap().condition().cold.points();
    let (wife_at, lone_at) = (cold(&w, wife), cold(&w, lone));
    // In its 37 minutes of flames, a metre from her.
    run(&mut w, &rules, minutes(30));
    let wife_got = cold(&w, wife) - wife_at;
    let lone_got = cold(&w, lone) - lone_at;
    assert!(lone_got > 0, "the night is cold");
    assert!(wife_got * 2 < lone_got, "{wife_got} {lone_got}");
    assert!(w.fire_log().warmed_nights.iter().any(|(b, _)| *b == wife));
    assert!(!w.fire_log().warmed_nights.iter().any(|(b, _)| *b == lone));
}

#[test]
fn a_hearth_of_two_branches_keeps_its_embers_in_one_bed_till_morning_and_a_lone_branch_does_not() {
    let rules = rules();
    let mut w = world_of(Terrain::Rock, 32);
    run(&mut w, &rules, minutes(1100));
    for at in [Pos::new(5, 5), Pos::new(5, 5), Pos::new(20, 20)] {
        let branch = w.spawn_item("branch", 1500, at);
        w.set_burning(branch, &rules);
    }
    // A lone branch: 37 minutes of flames, 73 of embers.
    run(&mut w, &rules, minutes(180));
    assert_eq!(burning_tiles(&w), [Pos::new(5, 5), Pos::new(5, 5)]);
    // The bed: bed_hours after its last flames.
    run(&mut w, &rules, minutes(9 * 60));
    assert_eq!(burning_tiles(&w).len(), 2);
    run(&mut w, &rules, minutes(4 * 60));
    assert_eq!(burning_tiles(&w), []);
}

#[test]
fn a_burn_wounds_the_foot_fills_the_gauge_of_pain_and_heals_with_it() {
    // Lot D1 (13 December 2026): the world fills the gauge, never the
    // brain. A minute in flames takes 10 points: a blistered foot, pain
    // 70 at its peak (Merck), the gauge the strongest wound, the walk at
    // up to 70 %; then each dawn the pain halves each quarter of its 15
    // journées of healing, and healed, the wound is gone.
    let rules = rules();
    let law = rules.needs.pain.clone().expect("the repository's pain");
    let mut map = Map::filled(8, 8, Terrain::Rock);
    map.set(Pos::new(2, 2), Terrain::Grass);
    map.set(Pos::new(3, 2), Terrain::Grass);
    let mut w = World::empty(calendar(), map);
    let body = w.spawn_body(Pos::new(2, 2));
    let pace = w
        .body(body)
        .unwrap()
        .condition()
        .walk_pace_percent(&rules.needs);
    let branch = w.spawn_item("branch", 1500, Pos::new(2, 2));
    w.set_burning(branch, &rules);
    run(&mut w, &rules, minutes(1));
    let c = w.body(body).unwrap().condition().clone();
    assert_eq!(c.wounds.len(), 1, "{:?}", c.wounds);
    let wound = c.wounds[0];
    assert!(matches!(
        wound.limb,
        crate::Limb::LeftLeg | crate::Limb::RightLeg
    ));
    assert_eq!((wound.burnt, wound.peak, wound.heal_days), (10, 70, 15));
    assert_eq!(c.pain, 70);
    assert_eq!(c.limp_percent(&rules.needs), 100 - 30 * 70 / 100);
    assert!(c.walk_pace_percent(&rules.needs) < pace);
    let log = &w.fire_log().burns;
    assert_eq!((log[0].depth, log[0].peak, log[0].pain), (2, 70, 70));
    // A minute on embers alone would blister too; a single point only
    // reddens (the shallowest depth).
    assert_eq!(law.burn_depth(4).map(|(i, _)| i), Some(1));
    assert_eq!(law.burn_depth(1).map(|(_, d)| d.peak), Some(30));
    assert_eq!(
        law.burn_depth(20).map(|(_, d)| d.peak),
        Some(50),
        "deep hurts less"
    );
    // Healing, dawn by dawn.
    let day = |w: &mut World, d: u64| {
        w.tick = crate::time::Tick(d * w.calendar().ticks_per_day());
        w.heal_wounds(&rules);
        w.body(body).unwrap().condition().pain
    };
    let pains: Vec<u8> = (0..=15).map(|d| day(&mut w, d)).collect();
    assert_eq!(pains[0], 70);
    assert!(pains.windows(2).all(|p| p[1] <= p[0]), "{pains:?}");
    // A quarter of 15 is 3.75 journées: half by then, fast at first,
    // slow at the end.
    assert!((33..=40).contains(&pains[4]), "{pains:?}");
    assert!(pains[0] - pains[4] > pains[8] - pains[12], "{pains:?}");
    assert_eq!(pains[15], 0, "healed");
    assert_eq!(w.body(body).unwrap().condition().wounds, []);
    assert_eq!(
        w.body(body).unwrap().condition().limp_percent(&rules.needs),
        100
    );
}

#[test]
fn the_glow_of_a_fire_is_seen_at_its_distance_by_night_flames_far_embers_close() {
    // Block 2, lot L4: one tile's glow, read as D62's perception reads
    // every fire: by night flames under an open sky far off, under trees
    // as far as the forest lets one see; embers only close.
    let rules = rules();
    let mut w = world_of(Terrain::Rock, 400);
    run(&mut w, &rules, minutes(1300));
    assert!(w.is_night(&rules));
    let at = Pos::new(10, 10);
    let branch = w.spawn_item("branch", 1500, at);
    w.set_burning(branch, &rules);
    run(&mut w, &rules, minutes(2));
    assert!(
        w.glow_seen(Pos::new(390, 390), at, &rules),
        "flames, open sky"
    );
    assert!(
        !w.glow_seen(Pos::new(390, 390), Pos::new(11, 10), &rules),
        "that tile only"
    );
    // Its 37 minutes of flames spent: embers, seen close only.
    run(&mut w, &rules, minutes(40));
    assert_eq!(w.burning(branch), Some(false));
    let reach = i32::try_from(rules.burning.as_ref().unwrap().light.ember_seen_tiles).unwrap();
    assert!(w.glow_seen(Pos::new(10 + reach - 1, 10), at, &rules));
    assert!(!w.glow_seen(Pos::new(10 + reach + 3, 10), at, &rules));
    // Under trees, flames as far as the forest's sight.
    let mut f = world_of(Terrain::Forest, 200);
    run(&mut f, &rules, minutes(1300));
    let branch = f.spawn_item("branch", 1500, at);
    f.set_burning(branch, &rules);
    run(&mut f, &rules, minutes(2));
    let sight = i32::try_from(rules.movement.sight_tiles(Terrain::Forest)).unwrap();
    assert!(f.glow_seen(Pos::new(10 + sight - 2, 10), at, &rules));
    assert!(!f.glow_seen(Pos::new(10 + sight + 10, 10), at, &rules));
}

#[test]
fn the_hand_lets_go_of_every_thing_that_burns_it_at_once() {
    // Block 2, lot L4: the withdrawal reflex lets go of all that burns the
    // hand in one minute (before, one thing a minute, the rest burning on
    // in the arms).
    let rules = rules();
    let mut map = Map::filled(8, 8, Terrain::Rock);
    map.set(Pos::new(2, 2), Terrain::Grass);
    map.set(Pos::new(3, 2), Terrain::Grass);
    let mut w = World::empty(calendar(), map);
    let body = w.spawn_body(Pos::new(2, 2));
    let pieces: Vec<ItemId> = (0..3)
        .map(|_| w.spawn_item("branch", 300, Pos::new(2, 2)))
        .collect();
    for &p in &pieces {
        w.set_burning(p, &rules);
    }
    for &p in &pieces {
        w.queue(Intention::PickUp { body, item: p });
    }
    run(&mut w, &rules, 1);
    assert!(pieces.iter().all(|&p| w.body(body).unwrap().has(p)));
    let events = run(&mut w, &rules, minutes(60));
    let burns = events
        .iter()
        .filter(|e| matches!(e, Event::Burnt { held: Some(_), .. }))
        .count();
    assert_eq!(burns, 1, "one burn, all let go at once");
    assert!(pieces.iter().all(|&p| !w.body(body).unwrap().has(p)));
}

#[test]
fn a_thing_caught_lying_in_a_fire_has_no_cold_end_and_burns_the_hand_that_takes_it_at_once() {
    // Block 2, lot L4, after trial 4: a branch that caught lying where
    // something burns burns along its whole length; one set alight at a
    // point keeps a cold end to hold it by.
    let rules = rules();
    let mut map = Map::filled(8, 8, Terrain::Rock);
    map.set(Pos::new(2, 2), Terrain::Grass);
    map.set(Pos::new(3, 2), Terrain::Grass);
    let mut w = World::empty(calendar(), map);
    let fire = w.spawn_item("branch", 3000, Pos::new(2, 2));
    assert!(w.set_burning(fire, &rules));
    assert!(
        w.hand_end(fire, &rules).is_some(),
        "set at a point: a cold end"
    );
    let lying = w.spawn_item("branch", 300, Pos::new(2, 2));
    let mut waited = 0;
    while w.burning(lying).is_none() {
        assert!(waited < 600, "the branch lying in the fire catches");
        run(&mut w, &rules, minutes(1));
        waited += 1;
    }
    assert_eq!(w.hand_end(lying, &rules), None, "caught lying: no cold end");
    let body = w.spawn_body(Pos::new(2, 2));
    w.queue(Intention::PickUp { body, item: lying });
    run(&mut w, &rules, 1);
    assert!(w.body(body).unwrap().has(lying));
    let events = run(&mut w, &rules, minutes(1));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Burnt { held: Some(_), .. })),
        "the hand burnt at once"
    );
    assert!(!w.body(body).unwrap().has(lying), "and let go");
}

#[test]
fn a_straight_leg_ending_on_a_tile_seen_burning_is_not_walked() {
    let rules = rules();
    // A strip of grass in the rock from `here` to `last`, a fire on its
    // second tile: no way leads to a target in the rock beyond, and the
    // straight walk toward it ends on the last ground before the rock.
    let (here, fire, beyond) = (Pos::new(2, 2), Pos::new(3, 2), Pos::new(7, 2));
    let walked = |last: i32, heed: u32, ticks: u64| {
        let mut map = Map::filled(8, 8, Terrain::Rock);
        for x in here.x..=last {
            map.set(Pos::new(x, here.y), Terrain::Grass);
        }
        let mut w = World::empty(calendar(), map);
        let body = w.spawn_body(here);
        let branch = w.spawn_item("branch", 1500, fire);
        assert!(w.set_burning(branch, &rules));
        w.queue(Intention::MoveTo {
            body,
            target: beyond,
            heed,
        });
        let events = run(&mut w, &rules, ticks);
        let burnt = events
            .iter()
            .any(|e| matches!(e, Event::Burnt { body: b, .. } if *b == body));
        let refused = events
            .iter()
            .any(|e| matches!(e, Event::MoveRefused { body: b, .. } if *b == body));
        (burnt, refused, w.body(body).unwrap().pos())
    };
    // The strip ends on the fire: a walk that heeds what burns gives the
    // leg up where it stands; one that heeds nothing walks into the
    // flames.
    assert_eq!(walked(fire.x, 1000, minutes(2)), (false, true, here));
    assert!(walked(fire.x, 0, minutes(2)).0);
    // The strip goes on two tiles past the fire, which bars it whole: the
    // walk that heeds does not cross what it sees burning.
    assert_eq!(walked(fire.x + 2, 1000, minutes(2)), (false, true, here));
}

#[test]
fn a_straight_walk_to_a_far_target_goes_round_a_fire_seen_on_its_line() {
    let rules = rules();
    // A ford all over, nothing to burn but the branch: a target beyond
    // its sight, a fire two tiles ahead on the straight line to it.
    let (here, fire) = (Pos::new(5, 20), Pos::new(7, 20));
    let walked = |heed: u32| {
        let mut w = world_of(Terrain::Ford, 400);
        let body = w.spawn_body(here);
        let sight = i32::try_from(w.sight_tiles_at(here, &rules)).unwrap();
        let far = Pos::new(here.x + sight + 5, here.y);
        let branch = w.spawn_item("branch", 1500, fire);
        assert!(w.set_burning(branch, &rules));
        w.queue(Intention::MoveTo {
            body,
            target: far,
            heed,
        });
        let mut events = Vec::new();
        let mut on_fire = false;
        for _ in 0..minutes(90) {
            w.step(&rules, &mut events);
            on_fire |= w.body(body).unwrap().pos() == fire;
        }
        (on_fire, w.body(body).unwrap().pos() == far)
    };
    // Heeding what burns, it never stands on the burning tile and
    // arrives; heeding nothing, it walks through it.
    assert_eq!(walked(1000), (false, true));
    assert!(walked(0).0);
}
