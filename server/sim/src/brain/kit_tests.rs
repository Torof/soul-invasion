//! What one knows without having seen it (O66, N8; 3 December 2026): the
//! founders' waters are a memory of their own, varied by person; a death
//! at a home left is learnt by seeing the body or told at a fire.

use super::{Brains, Sky, day_walk_tiles, far};
use crate::content::{Content, Sex};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Death, Pos, World};

const CAMP: Pos = Pos::new(40, 40);

/// Grass 256 tiles a side, the camp at (40, 40), a river down column 60
/// and another along row 200; `n` founders of thirty at the camp.
fn camp(n: usize) -> (World, Content, Vec<BodyId>) {
    let mut map = Map::filled(256, 256, Terrain::Grass).with_camp(40, 40);
    for i in 0..256 {
        map.set(Pos::new(60, i), Terrain::Water);
        map.set(Pos::new(i, 200), Terrain::Water);
    }
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    let per_year = u64::from(world.calendar().days_per_age_year());
    let ids = (0..n)
        .map(|_| {
            let id = world.spawn_body(CAMP);
            world.set_birth(id, 30 * per_year, Sex::Female);
            id
        })
        .collect();
    (world, Content::sample(), ids)
}

#[test]
fn each_founder_remembers_its_own_waters_real_ones_within_its_days_walk() {
    let (world, rules, ids) = camp(12);
    let mut brains = Brains::new(7);
    let mut sets = Vec::new();
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
        let mind = brains.mind(id).unwrap();
        let reach = day_walk_tiles(
            &world,
            &rules,
            world.body(id).unwrap(),
            Sky::recalled(&world, &rules, 7, id),
        );
        let mut held: Vec<Pos> = mind.drinking_places().map(|p| p.stand).collect();
        assert!(!held.is_empty(), "the river by the camp, remembered");
        for p in mind.drinking_places() {
            assert_eq!(
                world.map().get(p.water),
                Some(Terrain::Water),
                "a real water"
            );
            assert!(far(p.stand, CAMP) <= reach * reach, "within its day's walk");
        }
        held.sort_by_key(|p| (p.x, p.y));
        sets.push(held);
    }
    assert!(
        sets.iter().any(|s| *s != sets[0]),
        "two founders of one camp do not all hold the same waters"
    );
}

#[test]
fn a_newborn_and_a_founder_beyond_any_water_remember_none() {
    let (mut world, rules, ids) = camp(1);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, ids[0], CAMP);
    let born = world.spawn_body(CAMP);
    brains.adopt_born(&world, &rules, born, ids[0]);
    assert_eq!(brains.mind(born).unwrap().drinking_places().count(), 0);
    // A land without water: nothing to remember, it will look for it.
    let dry = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), dry);
    let id = world.spawn_body(Pos::new(5, 5));
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
    assert_eq!(brains.mind(id).unwrap().drinking_places().count(), 0);
}

#[test]
fn a_death_at_the_home_left_is_believed_alive_until_told_at_a_fire_or_seen() {
    for told in [true, false] {
        let (mut world, rules, ids) = camp(3);
        let (joiner, friend, knower) = (ids[0], ids[1], ids[2]);
        let mut brains = Brains::new(7);
        for &id in &ids {
            brains.adopt_at(&world, &rules, id, CAMP);
        }
        brains.minds.get_mut(&joiner).unwrap().joined_left = vec![friend];
        // The friend dies far from the joiner, in the knower's sight.
        let far_off = Pos::new(200, 40);
        world.teleport(friend, far_off, &rules, &mut Vec::new());
        world.teleport(knower, Pos::new(198, 40), &rules, &mut Vec::new());
        let mut events = Vec::new();
        world.die(friend, Death::Dehydrated, &rules, &mut events);
        brains.search_events(&events, &rules);
        brains.ties_deaths(&events, &world, &rules);
        assert!(
            brains.deaths.believed_alive(&world, joiner, friend),
            "the tie still pulls the evening of the death"
        );
        assert!(!brains.deaths.believed_alive(&world, knower, friend));
        if told {
            // Told at a fire where both sit.
            brains.sit_among_ids(&[joiner, knower]);
            brains.deaths_told(&world, &rules, &[joiner, knower]);
        } else {
            // It walks by and sees the body.
            world.teleport(joiner, Pos::new(199, 41), &rules, &mut Vec::new());
            brains.ties_deaths(&[], &world, &rules);
        }
        assert!(!brains.deaths.believed_alive(&world, joiner, friend));
        let learnt = brains.deaths_learnt();
        assert_eq!(learnt.len(), 1);
        assert_eq!(
            (learnt[0].body, learnt[0].dead, learnt[0].told),
            (joiner, friend, told)
        );
    }
}

#[test]
fn a_fire_with_nobody_who_knows_tells_nothing() {
    let (mut world, rules, ids) = camp(3);
    let (joiner, friend, other) = (ids[0], ids[1], ids[2]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    brains.minds.get_mut(&joiner).unwrap().joined_left = vec![friend];
    world.teleport(friend, Pos::new(200, 40), &rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(friend, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    brains.ties_deaths(&events, &world, &rules);
    brains.sit_among_ids(&[joiner, other]);
    brains.deaths_told(&world, &rules, &[joiner, other]);
    assert!(brains.deaths.believed_alive(&world, joiner, friend));
    assert_eq!(brains.deaths_learnt().len(), 0);
}

#[test]
fn a_sister_or_a_figure_dead_away_is_believed_alive_where_last_seen_until_seen_or_told() {
    // D5 and E4 (the whisper audit, 12 December 2026): one held in its
    // notebook, its sister here, or its figure, dies away: believed alive
    // until it sees the body or is told by one within earshot.
    let (mut world, rules, ids) = camp(4);
    let (me, sister, knower, deaf) = (ids[0], ids[1], ids[2], ids[3]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    let mind = brains.minds.get_mut(&me).unwrap();
    mind.learn_kin(sister, super::circle::Kinship::Sibling, 0);
    mind.figure = Some(sister);
    mind.figure_seen = Some(CAMP);
    world.teleport(sister, Pos::new(200, 40), &rules, &mut Vec::new());
    world.teleport(knower, Pos::new(198, 40), &rules, &mut Vec::new());
    let mut events = Vec::new();
    world.die(sister, Death::Dehydrated, &rules, &mut events);
    brains.search_events(&events, &rules);
    brains.ties_deaths(&events, &world, &rules);
    assert!(brains.deaths.believed_alive(&world, me, sister));
    // Its figure still, believed where it last saw her.
    let mind = brains.mind(me).unwrap();
    assert_eq!((mind.figure, mind.figure_seen), (Some(sister), Some(CAMP)));
    // One out of its earshot tells it nothing.
    world.teleport(knower, CAMP, &rules, &mut Vec::new());
    brains.sit_among(&[(CAMP, vec![me]), (Pos::new(100, 100), vec![knower, deaf])]);
    brains.deaths_told(&world, &rules, &[me, knower, deaf]);
    assert!(brains.deaths.believed_alive(&world, me, sister));
    // Told within earshot: learnt, and the figure let go.
    brains.sit_among_ids(&[me, knower]);
    brains.deaths_told(&world, &rules, &[me, knower]);
    assert!(!brains.deaths.believed_alive(&world, me, sister));
    assert_eq!(brains.mind(me).unwrap().figure, None);
}

#[test]
fn a_hearth_is_unknown_until_seen() {
    // A6 (12 December 2026): no mind is given every hearth of the world.
    let (mut world, rules, ids) = camp(2);
    let (near, far_one) = (ids[0], ids[1]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    world.teleport(far_one, Pos::new(40, 190), &rules, &mut Vec::new());
    // The fake fire's campement at its home (D64, provisional).
    brains.sync_camps(&world, &rules);
    brains.know_hearths(&world, &rules);
    assert!(brains.mind(near).unwrap().whose.at_hearth(CAMP));
    assert!(!brains.mind(far_one).unwrap().whose.at_hearth(CAMP));
}

#[test]
fn kin_are_known_by_a_birth_lived_and_by_being_told_within_earshot() {
    // D6 (12 December 2026): the mother knows her newborn borne; its
    // elder sister, told by her mother at the talk, knows it her sister;
    // nobody reads the world's parents.
    let (mut world, rules, ids) = camp(3);
    let (mother, elder, stranger) = (ids[0], ids[1], ids[2]);
    let mut brains = Brains::new(7);
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    world.set_parents(elder, Some(mother), None);
    brains
        .minds
        .get_mut(&mother)
        .unwrap()
        .learn_kin(elder, super::circle::Kinship::Child, 0);
    let born = world.spawn_body(CAMP);
    world.set_parents(born, Some(mother), None);
    brains.adopt_born(&world, &rules, born, mother);
    let m = brains.mind(mother).unwrap();
    assert!(m.knows_kin(born, super::circle::Kinship::Child));
    // The elder, not told yet, knows nothing of it, nor of her mother.
    assert_eq!(brains.mind(elder).unwrap().known_kin, vec![]);
    brains.sit_among_ids(&[mother, elder]);
    brains.kin_told(&world);
    let e = brains.mind(elder).unwrap();
    assert!(e.knows_kin(mother, super::circle::Kinship::Parent));
    assert!(e.knows_kin(born, super::circle::Kinship::Sibling));
    // Kin, but weighing only what was lived: nothing yet.
    assert_eq!(e.close(born).map(|c| (c.kin, c.weight)), Some((true, 0)));
    assert_eq!(brains.mind(stranger).unwrap().known_kin, vec![]);
}
