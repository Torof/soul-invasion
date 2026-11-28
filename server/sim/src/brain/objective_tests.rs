//! The objective slot in the cascade (D60): what a thought tells of its
//! objective, and thirst the new way (`objective.thirst`): water seen
//! drunk by reflex, a place where its thirst ceased walked to, walking on
//! and looking with no memory, a child learning by drinking, the
//! objective interrupted and resumed, given up by its cost; and the
//! switch off, the written way bit for bit.

use super::{
    Brains, COLLAPSED, Decision, DrinkingPlace, Means, News, ObjectiveEnd, ObjectiveStep, Origin,
    PARCHED, Root, Want, Why,
};
use crate::content::{Content, ObjectiveSlot};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Event, Gauge, Intention, Pos, Sex, World};

/// The sample rules with the objective slot, thirst the new way or not.
fn rules(thirst: bool) -> Content {
    let mut rules = Content::sample();
    rules.needs.objective = Some(ObjectiveSlot {
        thirst,
        ..ObjectiveSlot::placeholders()
    });
    rules
}

/// A field `side` tiles of grass, the camp at (5, 5), a river down
/// column `river` (none when it is off the map), one body at `at`.
fn field(side: u32, river: i32, at: Pos) -> World {
    let mut map = Map::filled(side, side, Terrain::Grass).with_camp(5, 5);
    for y in 0..i32::try_from(side).unwrap() {
        map.set(Pos::new(river, y), Terrain::Water);
    }
    let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
    world.spawn_body(at);
    world
}

fn piloted(world: &World, rules: &Content) -> Brains {
    let mut brains = Brains::new(7);
    for body in world.bodies() {
        brains.adopt(world, rules, body.id());
    }
    brains
}

/// What a run gave: the world's events, the decisions, the brain's news.
struct Ran {
    events: Vec<Event>,
    decided: Vec<(BodyId, Decision)>,
    news: Vec<News>,
}

impl Ran {
    /// The steps of `body`'s objectives, in order.
    fn steps(&self, body: BodyId) -> Vec<(u32, ObjectiveStep)> {
        self.news
            .iter()
            .filter_map(|n| match n {
                News::Objective {
                    body: b, id, step, ..
                } if *b == body => Some((*id, *step)),
                _ => None,
            })
            .collect()
    }

    /// The objectives of `body` born of thirst: their number, the means
    /// first taken and where it comes from.
    fn thirsts(&self, body: BodyId) -> Vec<(u32, Means, Origin)> {
        self.steps(body)
            .into_iter()
            .filter_map(|(id, step)| match step {
                ObjectiveStep::Born {
                    want: Want::Cease,
                    root: Root::Thirst,
                    means,
                    source,
                    ..
                } => Some((id, means, source)),
                _ => None,
            })
            .collect()
    }

    fn drank(&self) -> bool {
        self.events
            .iter()
            .any(|e| matches!(e, Event::BodyDrank { .. }))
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

fn thirst(world: &mut World, body: usize, points: u32) {
    world.bodies[body].condition.thirst = Gauge::at(points);
}

/// The place by the river of column `river` nearest (5, 5), as a body
/// that drank there would hold it.
fn by_the_river(river: i32) -> DrinkingPlace {
    DrinkingPlace {
        stand: Pos::new(river - 1, 5),
        water: Pos::new(river, 5),
    }
}

/// `body` lived its thirst ceasing at `place`.
fn lived(brains: &mut Brains, body: BodyId, place: DrinkingPlace) {
    brains
        .minds
        .get_mut(&body)
        .unwrap()
        .slot
        .quenched_at(place, 0, 6);
}

#[test]
fn a_decision_of_the_cascade_as_written_enters_the_slot_with_its_root_and_its_source() {
    // The written way: born at the camp it knows where the camp drinks,
    // the river 150 tiles east, out of its sight.
    let rules = rules(false);
    let mut world = field(200, 150, Pos::new(5, 5));
    thirst(&mut world, 0, 60);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    let ran = run(&mut world, &rules, &mut brains, 3000);
    assert!(ran.drank(), "it walked to the water it knows and drank");
    let steps = ran.steps(id);
    assert_eq!(
        steps[0],
        (
            0,
            ObjectiveStep::Born {
                want: Want::Cease,
                whom: id,
                root: Root::Thirst,
                parent: None,
                means: Means::ToKnownWater,
                source: Origin::Written,
            }
        ),
        "born of the thirst felt, its means written by us"
    );
    assert!(steps.contains(&(
        0,
        ObjectiveStep::Means {
            means: Means::DrinkHere,
            source: Origin::Reflex
        }
    )));
    assert!(
        steps.iter().any(|(id, s)| *id == 0
            && matches!(
                s,
                ObjectiveStep::Ended {
                    how: ObjectiveEnd::Ceased,
                    ..
                }
            )),
        "judged by the one judge, the thirst ceased: {steps:?}"
    );
    assert!(
        !ran.news.iter().any(|n| matches!(
            n,
            News::Objective {
                step: ObjectiveStep::Born {
                    means: Means::Unlabelled,
                    ..
                },
                ..
            }
        )),
        "no decision without a name"
    );
}

#[test]
fn the_slot_changes_nothing_and_the_switch_off_is_the_written_way() {
    // Two bodies, the river out of sight: without the slot, and with the
    // slot and thirst the written way, the same events and decisions.
    let lives = |rules: &Content| {
        let mut world = field(200, 150, Pos::new(5, 5));
        world.spawn_body(Pos::new(6, 5));
        thirst(&mut world, 0, 60);
        let mut brains = piloted(&world, rules);
        let ran = run(&mut world, rules, &mut brains, 4000);
        (ran.events, ran.decided, ran.news)
    };
    let (events, decided, news) = lives(&Content::sample());
    assert!(
        !news.iter().any(|n| matches!(n, News::Objective { .. })),
        "without the content's section, no slot"
    );
    let (events_off, decided_off, news_off) = lives(&rules(false));
    assert_eq!(events, events_off);
    assert_eq!(decided, decided_off);
    assert!(news_off.iter().any(|n| matches!(n, News::Objective { .. })));
    // The new way is another life: nothing is known at birth.
    let (_, decided_on, _) = lives(&rules(true));
    assert_ne!(decided, decided_on);
    // And the starting memory is nothing without the new way.
    let off = rules(false);
    let world = field(200, 150, Pos::new(5, 5));
    let mut brains = piloted(&world, &off);
    brains.start_memory(&world, &off, BodyId(1));
    assert_eq!(brains.mind(BodyId(1)).unwrap().water_memory(), []);
}

#[test]
fn water_seen_is_drunk_by_reflex_and_the_objective_is_born_of_the_thirst() {
    // The river three tiles east of it, in its sight; nothing given.
    let rules = rules(true);
    let mut world = field(64, 20, Pos::new(17, 5));
    thirst(&mut world, 0, 60);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    assert_eq!(brains.mind(id).unwrap().water_memory(), []);
    let ran = run(&mut world, &rules, &mut brains, 200);
    assert_eq!(
        ran.thirsts(id),
        vec![(0, Means::ToSeenWater, Origin::Reflex)],
        "one objective, born of its thirst, its means a reflex: {:?}",
        ran.steps(id)
    );
    assert!(ran.drank());
    assert!(ran.steps(id).contains(&(
        0,
        ObjectiveStep::Means {
            means: Means::DrinkHere,
            source: Origin::Reflex
        }
    )));
    // "Here my thirst ceased": the record it made by living it.
    let memory = brains.mind(id).unwrap().water_memory();
    assert_eq!(memory.len(), 1);
    assert_eq!(memory[0].place.water.x, 20);
    assert_eq!((memory[0].times, memory[0].given), (1, false));
}

#[test]
fn the_place_where_its_thirst_ceased_is_walked_to_out_of_sight() {
    let rules = rules(true);
    let mut world = field(200, 150, Pos::new(5, 5));
    thirst(&mut world, 0, 60);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    assert_eq!(
        brains.mind(id).unwrap().drinking_places().count(),
        0,
        "the camp's water is not known at birth any more"
    );
    lived(&mut brains, id, by_the_river(150));
    let ran = run(&mut world, &rules, &mut brains, 3000);
    assert_eq!(
        ran.thirsts(id),
        vec![(0, Means::ToRememberedWater, Origin::OwnMemory)]
    );
    assert!(matches!(
        ran.decided[0].1,
        Decision {
            intention: Intention::MoveTo { target, .. },
            why: Why::Thirst
        } if target == by_the_river(150).stand
    ));
    assert!(ran.drank(), "it drank there again");
    assert_eq!(brains.mind(id).unwrap().water_memory()[0].times, 2);
}

#[test]
fn a_founder_starts_with_the_memory_of_its_camps_water_and_makes_it_its_own_by_drinking() {
    let rules = rules(true);
    let mut world = field(200, 150, Pos::new(5, 5));
    thirst(&mut world, 0, 60);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    brains.start_memory(&world, &rules, id);
    let memory = brains.mind(id).unwrap().water_memory().to_vec();
    assert_eq!(memory.len(), 1);
    assert!(memory[0].given && memory[0].times == 0);
    let ran = run(&mut world, &rules, &mut brains, 3000);
    assert_eq!(
        ran.thirsts(id),
        vec![(0, Means::ToStartWater, Origin::StartingMemory)]
    );
    assert!(ran.drank());
    let memory = brains.mind(id).unwrap().water_memory();
    assert!(
        memory.iter().any(|q| !q.given && q.times == 1),
        "lived, it is its own memory: {memory:?}"
    );
}

#[test]
fn a_child_given_nothing_learns_a_water_place_by_drinking_at_its_mothers_side() {
    // The mother, a founder, and her child of five, three tiles from the
    // river: the child is given nothing, sees the water, drinks, and
    // holds the place from then on.
    let rules = rules(true);
    let mut world = field(64, 20, Pos::new(17, 5));
    let mother = world.bodies()[0].id();
    let child = world.spawn_body(Pos::new(17, 6));
    let year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(child, 5 * year, Sex::Female);
    world.set_parents(child, Some(mother), None);
    thirst(&mut world, 1, 60);
    let mut brains = piloted(&world, &rules);
    brains.start_memory(&world, &rules, mother);
    assert_eq!(brains.mind(mother).unwrap().water_memory().len(), 1);
    assert_eq!(
        brains.mind(child).unwrap().water_memory(),
        [],
        "nothing is given to a child"
    );
    let ran = run(&mut world, &rules, &mut brains, 200);
    assert_eq!(
        ran.thirsts(child),
        vec![(0, Means::ToSeenWater, Origin::Reflex)]
    );
    let learnt = brains.mind(child).unwrap().water_memory().to_vec();
    assert_eq!(learnt.len(), 1, "learnt by living it");
    assert!(!learnt[0].given && learnt[0].place.water.x == 20);
    // Far from the water later, a place learnt so is walked back to.
    let mut far = field(200, 150, Pos::new(5, 5));
    thirst(&mut far, 0, 60);
    let mut minds = piloted(&far, &rules);
    let id = far.bodies()[0].id();
    lived(&mut minds, id, by_the_river(150));
    let ran = run(&mut far, &rules, &mut minds, 5);
    assert_eq!(
        ran.thirsts(id),
        vec![(0, Means::ToRememberedWater, Origin::OwnMemory)]
    );
}

#[test]
fn with_no_memory_it_walks_on_and_looks_and_never_goes_back_to_its_camp_for_the_way() {
    // The river out of sight, nothing given, nothing lived.
    let rules = rules(true);
    let mut world = field(200, 150, Pos::new(5, 5));
    thirst(&mut world, 0, 60);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    let ran = run(&mut world, &rules, &mut brains, 5);
    assert_eq!(
        ran.thirsts(id),
        vec![(0, Means::LookForWater, Origin::Reflex)]
    );
    assert_eq!(ran.decided[0].1.why, Why::Explore, "it goes looking");
    let more = run(&mut world, &rules, &mut brains, 3000);
    let means: Vec<Means> = more
        .steps(id)
        .into_iter()
        .filter_map(|(_, step)| match step {
            ObjectiveStep::Born { means, .. } | ObjectiveStep::Means { means, .. } => Some(means),
            _ => None,
        })
        .collect();
    assert!(
        !means.contains(&Means::CampForWater) && !means.contains(&Means::ToKnownWater),
        "the written means are out: {means:?}"
    );
}

#[test]
fn the_thirst_objective_is_interrupted_by_the_sleep_of_the_exhausted_and_resumed() {
    // Parched and a point short of collapsing, it sets off for the place
    // it remembers, collapses on its way, sleeps, rises and drinks: one
    // objective all along, set to wait while it slept.
    let rules = rules(true);
    let mut world = field(140, 130, Pos::new(5, 5));
    thirst(&mut world, 0, PARCHED + 5);
    world.bodies[0].condition.fatigue = Gauge::at(99);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    lived(&mut brains, id, by_the_river(130));
    let first = run(&mut world, &rules, &mut brains, 70);
    let c = world.body(id).unwrap().condition();
    assert!(c.asleep && c.fatigue.points() >= COLLAPSED, "collapsed");
    assert_eq!(first.thirsts(id).len(), 1);
    let rest = run(&mut world, &rules, &mut brains, 900);
    assert!(rest.drank(), "risen, it walked on and drank");
    let steps: Vec<_> = first.steps(id).into_iter().chain(rest.steps(id)).collect();
    assert!(
        steps.iter().any(|(_, s)| matches!(
            s,
            ObjectiveStep::Born {
                root: Root::Fatigue,
                means: Means::FellAsleep,
                source: Origin::Reflex,
                ..
            }
        )),
        "the sleep of the exhausted took the slot: {steps:?}"
    );
    let at = |wanted: &dyn Fn(&ObjectiveStep) -> bool| {
        steps
            .iter()
            .position(|(i, s)| *i == 0 && wanted(s))
            .unwrap_or(usize::MAX)
    };
    let interrupted = at(&|s| matches!(s, ObjectiveStep::Interrupted { .. }));
    let resumed = at(&|s| matches!(s, ObjectiveStep::Resumed));
    let ceased = at(&|s| {
        matches!(
            s,
            ObjectiveStep::Ended {
                how: ObjectiveEnd::Ceased,
                ..
            }
        )
    });
    assert!(
        interrupted < resumed && resumed < ceased && ceased < usize::MAX,
        "interrupted, resumed, then ceased: {steps:?}"
    );
    assert_eq!(
        first.thirsts(id).len() + rest.thirsts(id).len(),
        1,
        "the same objective, held across its sleep"
    );
}

#[test]
fn a_thirst_unanswered_is_given_up_by_its_cost_then_looked_for_again_when_parched() {
    // No water anywhere, nothing known. Given up after an hour of the
    // game (300 ticks): it bears its thirst; parched (1,800 ticks on), it
    // walks on and looks again, a reflex, whatever it cost.
    let mut rules = rules(true);
    rules
        .needs
        .objective
        .as_mut()
        .unwrap()
        .give_up_minutes_by_will = vec![(0, 60), (100, 60)];
    let mut world = field(200, 500, Pos::new(5, 5));
    thirst(&mut world, 0, 55);
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    let before = run(&mut world, &rules, &mut brains, 1700);
    assert_eq!(
        before.thirsts(id),
        vec![(0, Means::LookForWater, Origin::Reflex)],
        "one objective, and none born again while it bears it"
    );
    let given_up = before.steps(id).into_iter().find_map(|(i, s)| match s {
        ObjectiveStep::Ended {
            how: ObjectiveEnd::Cost,
            cost_minutes,
        } if i == 0 => Some(cost_minutes),
        _ => None,
    });
    assert!(
        given_up.is_some_and(|m| (60..200).contains(&m)),
        "given up for what it cost: {given_up:?}"
    );
    assert!(world.body(id).unwrap().condition().thirst.points() < PARCHED);
    assert_ne!(
        brains.mind(id).unwrap().objective().map(|o| o.root),
        Some(Root::Thirst),
        "it bears its thirst"
    );
    let after = run(&mut world, &rules, &mut brains, 600);
    assert!(world.body(id).unwrap().condition().thirst.points() >= PARCHED);
    assert_eq!(
        after.thirsts(id).first().map(|t| (t.1, t.2)),
        Some((Means::LookForWater, Origin::Reflex)),
        "parched, it looks again"
    );
}

#[test]
fn it_remembers_one_place_a_chunk_and_forgets_the_least_lately_lived() {
    let rules = rules(true);
    let world = field(64, 20, Pos::new(17, 5));
    let mut brains = piloted(&world, &rules);
    let id = world.bodies()[0].id();
    let slot = &mut brains.minds.get_mut(&id).unwrap().slot;
    let place = |x: i32| DrinkingPlace {
        stand: Pos::new(x, 5),
        water: Pos::new(x + 1, 5),
    };
    // Two drinks in the same chunk are one place, the latest.
    slot.quenched_at(place(3), 1, 2);
    slot.quenched_at(place(8), 2, 2);
    assert_eq!(slot.quenched().len(), 1);
    assert_eq!(
        (slot.quenched()[0].place, slot.quenched()[0].times),
        (place(8), 2)
    );
    // A third place beyond the two it may hold: the least lately lived
    // goes.
    slot.quenched_at(place(100), 3, 2);
    slot.quenched_at(place(200), 4, 2);
    let held: Vec<i32> = slot.quenched().iter().map(|q| q.place.stand.x).collect();
    assert_eq!(held, vec![100, 200]);
    // Water that refused a drink is no place any more.
    slot.hears(&Event::DrinkRefused {
        body: id,
        at: Pos::new(101, 5),
        reason: crate::Refusal::NotWater,
    });
    assert_eq!(slot.quenched().len(), 1);
}

#[test]
fn a_slot_weighs_little_and_is_bounded() {
    use super::objective::{Objective, Quenched, Slot};
    // One active and `waiting` waiting, `water_places` places: with the
    // placeholders (3 and 6), under 600 bytes a mind, whatever the map.
    let (slot, objective, place) = (
        size_of::<Slot>(),
        size_of::<Objective>(),
        size_of::<Quenched>(),
    );
    println!("slot {slot} bytes, objective {objective}, place {place}");
    let p = ObjectiveSlot::placeholders();
    let heap = objective * p.waiting as usize + place * p.water_places as usize;
    assert!(slot + heap <= 600, "{slot} + {heap}");
}
