//! A small child keeps to its carer (D47, amended 1 December 2026): weaned
//! far from its camp, it walks behind its mother, drinks at the water
//! with her and lives; its mother dead, it keeps to nobody; carried to the
//! fire, it is of that hearth the dawn it is weaned; and its mother sees
//! it hungry by her wherever they slept.

use super::{Brains, Decision, Doing, Means, News, ObjectiveStep, Why, pooling, toddler};
use crate::content::{Content, Sex};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Death, Event, Gauge, Intention, Pos, World};

const CAMP: Pos = Pos::new(5, 5);

/// The content's own needs: weaned at two, keeping to its carer until
/// `keeps` (0: never).
fn rules(keeps: u32) -> Content {
    let mut rules = Content::sample();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    rules.needs.ages.keeps_to_carer_years = keeps;
    rules
}

/// A field of grass 256 tiles a side, the camp at (5, 5), a river down
/// column 220; a mother of thirty and her child of two, weaned this very
/// tick, standing at `at`, far from the camp and out of sight of the
/// river; both piloted, both thirsty. She holds the water her camp was
/// born beside; the child holds nothing: it was nursed.
fn mother_and_toddler(rules: &Content, at: Pos) -> (World, Brains, BodyId, BodyId) {
    let mut map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
    for y in 0..256 {
        map.set(Pos::new(220, y), Terrain::Water);
    }
    let mut world = World::empty(
        Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap(),
        map,
    );
    let mother = world.spawn_body(at);
    let child = world.spawn_body(Pos::new(at.x - 1, at.y));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(mother, 30 * per_year, Sex::Female);
    world.set_birth(child, 2 * per_year, Sex::Male);
    world.set_parents(child, Some(mother), None);
    for body in &mut world.bodies {
        body.condition.thirst = Gauge::at(60);
    }
    let mut brains = Brains::new(7);
    for id in [mother, child] {
        brains.adopt_at(&world, rules, id, CAMP);
    }
    brains.start_memory(&world, rules, mother);
    brains.minds.get_mut(&child).unwrap().water.clear();
    (world, brains, mother, child)
}

/// What a run gave: the world's events, each decision, the brain's news.
struct Ran {
    events: Vec<Event>,
    decided: Vec<(BodyId, Decision)>,
    news: Vec<News>,
}

impl Ran {
    /// The means `body`'s objectives took, as told.
    fn means(&self, body: BodyId) -> Vec<Means> {
        self.news
            .iter()
            .filter_map(|n| match n {
                News::Objective {
                    body: b,
                    step: ObjectiveStep::Born { means, .. } | ObjectiveStep::Means { means, .. },
                    ..
                } if *b == body => Some(*means),
                _ => None,
            })
            .collect()
    }

    fn drank(&self, body: BodyId) -> usize {
        self.events
            .iter()
            .filter(|e| matches!(e, Event::BodyDrank { body: b, .. } if *b == body))
            .count()
    }
}

/// Runs `ticks` ticks, the brain piloting every body.
fn run(world: &mut World, rules: &Content, brains: &mut Brains, ticks: u64) -> Ran {
    let mut ran = Ran {
        events: Vec::new(),
        decided: Vec::new(),
        news: Vec::new(),
    };
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.clear();
        world.step(rules, &mut events);
        for (body, decision) in brains.think(world, rules, &events) {
            world.queue(decision.intention.clone());
            ran.decided.push((body, decision));
        }
        ran.news.extend(brains.news());
        ran.events.extend(events.iter().cloned());
    }
    ran
}

fn alive(world: &World, id: BodyId) -> bool {
    world
        .body(id)
        .is_some_and(|b| b.condition().vitality.points() > 0)
}

#[test]
fn a_child_weaned_far_from_its_camp_keeps_to_its_mother_drinks_with_her_and_lives() {
    // 1 December 2026: weaned at dawn far from the camp, children of two
    // went off alone, knew no water and died of thirst two journées later.
    let rules = rules(4);
    let at = Pos::new(120, 120);
    let (mut world, mut brains, mother, child) = mother_and_toddler(&rules, at);
    let day = world.calendar().ticks_per_day();
    let ran = run(&mut world, &rules, &mut brains, day);
    assert!(ran.drank(mother) > 0, "she went to her water");
    assert!(
        ran.drank(child) > 0,
        "it drank at the water with her: {:?}",
        ran.means(child)
    );
    assert!(
        brains
            .mind(child)
            .unwrap()
            .water
            .values()
            .any(|p| p.water.x == 220),
        "it saw the water it drank at"
    );
    let means = ran.means(child);
    assert!(means.contains(&Means::ByCarer), "{means:?}");
    for alone in [
        Means::LookForWater,
        Means::ToKnownWater,
        Means::GatherStore,
        Means::GatherHungry,
        Means::LookForFood,
    ] {
        assert!(!means.contains(&alone), "never alone: {means:?}");
    }
    assert!(
        ran.decided
            .iter()
            .any(|(b, d)| *b == child && d.why == Why::Carer)
    );
    // Two more journées: it lives, and it has stayed by her.
    let ran = run(&mut world, &rules, &mut brains, 2 * day);
    assert!(alive(&world, child) && alive(&world, mother));
    assert!(ran.drank(child) > 0, "it drinks when she drinks");
    let (her, him) = (
        world.body(mother).unwrap().pos(),
        world.body(child).unwrap().pos(),
    );
    assert!(
        (her.x - him.x).abs() <= 60 && (her.y - him.y).abs() <= 60,
        "within its sight of her: {her:?} {him:?}"
    );
    // Without the rule the same child goes its own way: it never keeps to
    // her.
    let rules = rules_off();
    let (mut world, mut brains, _, child) = mother_and_toddler(&rules, at);
    let ran = run(&mut world, &rules, &mut brains, day);
    assert!(!ran.means(child).contains(&Means::ByCarer));
    assert!(ran.decided.iter().all(|(_, d)| d.why != Why::Carer));
}

fn rules_off() -> Content {
    rules(0)
}

#[test]
fn its_mother_dead_a_small_child_keeps_to_nobody_and_nobody_takes_it_up() {
    // An orphan's fate, not a rescue: nobody is named to take it, and it
    // walks to no one. Its father stands by: it does not keep to him.
    let rules = rules(4);
    let at = Pos::new(120, 120);
    let (mut world, mut brains, mother, child) = mother_and_toddler(&rules, at);
    let father = world.spawn_body(Pos::new(at.x, at.y + 2));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(father, 30 * per_year, Sex::Male);
    world.set_parents(child, Some(mother), Some(father));
    brains.adopt_at(&world, &rules, father, CAMP);
    let mut events = Vec::new();
    world.die(mother, Death::Dehydrated, &rules, &mut events);
    brains.note_carers(&world, &rules);
    let body = world.body(child).unwrap();
    assert_eq!(
        toddler::carer(&world, &rules, body, brains.mind(child).unwrap()),
        None
    );
    assert!(
        brains.reserves.kept.is_empty(),
        "{:?}",
        brains.reserves.kept
    );
    let ran = run(&mut world, &rules, &mut brains, 600);
    assert!(!ran.means(child).contains(&Means::ByCarer));
    assert!(ran.decided.iter().all(|(_, d)| d.why != Why::Carer));
    assert_eq!(world.body(child).unwrap().carried_by(), None);
}

#[test]
fn out_of_its_sight_it_walks_to_where_it_saw_her_last_then_is_lost() {
    let rules = rules(4);
    let (mut world, mut brains, mother, child) = mother_and_toddler(&rules, Pos::new(120, 120));
    // It saw her by it; she is now far beyond its sight. Not thirsty.
    world.bodies[1].condition.thirst = Gauge::at(0);
    let mut events = Vec::new();
    world.teleport(mother, Pos::new(10, 240), &rules, &mut events);
    let seen = Pos::new(100, 120);
    brains.minds.get_mut(&child).unwrap().kept.seen = Some(seen);
    let ran = run(&mut world, &rules, &mut brains, 5);
    let walk = ran
        .decided
        .iter()
        .find(|(b, _)| *b == child)
        .map(|(_, d)| d.clone());
    assert_eq!(
        walk,
        Some(Decision {
            intention: Intention::MoveTo {
                body: child,
                target: seen
            },
            why: Why::Carer
        })
    );
    // There, still not seeing her, it is lost: it keeps to her no more
    // until it sees her, and lives as a child its hearth feeds.
    world.teleport(child, seen, &rules, &mut events);
    let mind = brains.minds.get_mut(&child).unwrap();
    mind.stopped = true;
    mind.due = true;
    let body = world.body(child).unwrap();
    let turn = toddler::turn(&world, &rules, (child, body, seen), mind, false);
    assert!(matches!(turn, super::Turn::Go));
    assert_eq!(mind.kept.seen, None);
    assert_eq!(mind.doing, Doing::Nothing);
}

#[test]
fn an_infant_carried_to_the_fire_is_of_that_hearth_the_dawn_it_is_weaned() {
    let rules = rules(4);
    assert!(rules.needs.fire.on() && pooling::on(&rules));
    let mut world = World::empty(
        Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap(),
        Map::filled(64, 64, Terrain::Grass).with_camp(5, 5),
    );
    let mother = world.spawn_body(CAMP);
    let infant = world.spawn_body(CAMP);
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(mother, 30 * per_year, Sex::Female);
    world.set_birth(infant, 2 * per_year - 1, Sex::Female);
    world.set_parents(infant, Some(mother), None);
    assert!(world.carry(mother, infant));
    let mut brains = Brains::new(7);
    for id in [mother, infant] {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    // Nightfall: she carries it; she lies down at the camp.
    brains.children_follow(&world, &[mother, infant]);
    brains.note_carers(&world, &rules);
    assert_eq!(brains.mind(infant).unwrap().kept.carer, Some(mother));
    brains.join_fire(&world, &rules, mother);
    // Dawn: it is weaned, set down where she lies.
    world.set_birth(infant, 2 * per_year, Sex::Female);
    for body in &mut world.bodies {
        if body.id() == infant {
            body.carried_by = None;
        }
    }
    brains.vigil(&world, &rules);
    let body = world.body(infant).unwrap();
    assert!(
        pooling::fed_by_hearth(&world, &rules, &brains.reserves, body),
        "of her hearth"
    );
    assert_eq!(brains.reserves.kept.get(&mother), Some(&vec![infant]));
}

#[test]
fn a_mother_sees_her_small_child_hungry_by_her_though_they_slept_out() {
    let rules = rules(4);
    let at = Pos::new(120, 120);
    let (mut world, mut brains, mother, child) = mother_and_toddler(&rules, at);
    // A dawn passed, and they lay at no fire: of no hearth.
    brains.see_hearths(&world, &rules, &[]);
    brains.note_carers(&world, &rules);
    let item = world.spawn_item("berries", 400, at);
    world.queue(Intention::PickUp { body: mother, item });
    world.step(&rules, &mut Vec::new());
    for body in &mut world.bodies {
        if body.id() == child {
            body.condition.deficit_j = 70 * u64::from(rules.needs.kj_per_hunger_point) * 1000;
            body.condition.hunger = Gauge::at(70);
        }
    }
    let body = world.body(child).unwrap();
    assert!(!pooling::fed_by_hearth(
        &world,
        &rules,
        &brains.reserves,
        body
    ));
    let here = world.body(mother).unwrap().pos();
    let body = world.body(mother).unwrap();
    let mind = brains.minds.get_mut(&mother).unwrap();
    mind.care = 100;
    let gives = pooling::feed_young(
        &world,
        &rules,
        &mut brains.reserves,
        (mother, body, here),
        mind,
        7,
    );
    assert!(
        gives.is_some_and(
            |d| matches!(d.intention, Intention::Feed { young, .. } if young == child)
        ),
        "she feeds it"
    );
}

#[test]
fn a_mother_walks_at_the_pace_of_her_small_child_until_it_is_four() {
    let rules = rules(4);
    let (mut world, _, mother, child) = mother_and_toddler(&rules, Pos::new(120, 120));
    let per_year = u64::from(world.calendar().days_per_age_year());
    let pace = |w: &World, id: BodyId| w.body(id).unwrap().condition().age_pace_percent;
    world.grow_due = true;
    world.step(&rules, &mut Vec::new());
    assert_eq!(pace(&world, child), rules.needs.ages.slow_pace_percent);
    assert_eq!(pace(&world, mother), pace(&world, child), "at its pace");
    // Four: it goes its own way, and she at her own pace.
    world.set_birth(child, 4 * per_year, Sex::Male);
    world.grow_due = true;
    world.step(&rules, &mut Vec::new());
    assert_eq!(pace(&world, mother), 100);
    // Without the rule, never.
    let rules = rules_off();
    let (mut world, _, mother, _) = mother_and_toddler(&rules, Pos::new(120, 120));
    world.grow_due = true;
    world.step(&rules, &mut Vec::new());
    assert_eq!(pace(&world, mother), 100);
}

#[test]
fn by_its_mother_at_the_water_it_goes_to_her_side_parched_it_walks_to_water_it_sees() {
    // 1 December 2026, the first runs of the rule: a child stood by its
    // mother, eleven tiles off, while she drank at the water by the camp,
    // and died of thirst there.
    let rules = rules(4);
    let (mut world, _, mother, child) = mother_and_toddler(&rules, Pos::new(219, 120));
    let mut events = Vec::new();
    world.teleport(child, Pos::new(210, 120), &rules, &mut events);
    world.bodies[0].condition.thirst = Gauge::at(0);
    world.bodies[1].condition.thirst = Gauge::at(30);
    // Only the child is piloted: she stands at the water.
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, child, CAMP);
    brains.minds.get_mut(&child).unwrap().water.clear();
    let ran = run(&mut world, &rules, &mut brains, 400);
    assert!(ran.drank(child) > 0, "{:?}", ran.means(child));
    let at = world.body(child).unwrap().pos();
    assert!((at.x - 219).abs() <= 1, "by her side: {at:?}");
    // She stands far from any water; the child, parched, sees the river
    // it saw before and walks there, a reflex.
    let (mut world, _, mother2, child2) = mother_and_toddler(&rules, Pos::new(150, 120));
    assert_eq!((mother2, child2), (mother, child));
    world.teleport(child2, Pos::new(190, 120), &rules, &mut events);
    world.bodies[0].condition.thirst = Gauge::at(0);
    world.bodies[1].condition.thirst = Gauge::at(super::PARCHED);
    let mut brains = Brains::new(7);
    brains.adopt_at(&world, &rules, child2, CAMP);
    let ran = run(&mut world, &rules, &mut brains, 2000);
    assert!(ran.drank(child2) > 0, "{:?}", ran.means(child2));
}
