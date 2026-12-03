//! The objective slot in the cascade (D60): what a thought tells of its
//! objective, and thirst the new way (`objective.thirst`): water seen
//! drunk by reflex, a place where its thirst ceased walked to, walking on
//! and looking with no memory, a child learning by walking behind its
//! mother it sees and drinking, the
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
    assert!(!memory.is_empty(), "its own waters, remembered (O66)");
    assert!(memory.iter().all(|m| m.given && m.times == 0));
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

/// The means `body`'s objectives took, in order.
fn means_of(ran: &Ran, body: BodyId) -> Vec<(Means, Origin)> {
    ran.steps(body)
        .into_iter()
        .filter_map(|(_, step)| match step {
            ObjectiveStep::Born { means, source, .. } | ObjectiveStep::Means { means, source } => {
                Some((means, source))
            }
            _ => None,
        })
        .collect()
}

/// A founder at the camp, the river of column 150 out of every sight,
/// and a thirsty child of five beside her: hers when `hers`, a stranger's
/// otherwise. Both thirsty; she holds her camp's water, the child holds
/// nothing.
fn woman_and_child(rules: &Content, hers: bool) -> (World, Brains, BodyId, BodyId) {
    let mut world = field(200, 150, Pos::new(5, 5));
    let woman = world.bodies()[0].id();
    let child = world.spawn_body(Pos::new(5, 6));
    let year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(child, 5 * year, Sex::Female);
    if hers {
        world.set_parents(child, Some(woman), None);
    }
    thirst(&mut world, 0, 60);
    thirst(&mut world, 1, 60);
    let mut brains = piloted(&world, rules);
    brains.start_memory(&world, rules, woman);
    (world, brains, woman, child)
}

/// Runs until `body` drinks, `most` ticks at most: what the run gave, and
/// the ticks it took (`None`: it did not drink).
fn until_it_drinks(
    world: &mut World,
    rules: &Content,
    brains: &mut Brains,
    body: BodyId,
    most: u64,
) -> (Ran, Option<u64>) {
    let mut all = Ran {
        events: Vec::new(),
        decided: Vec::new(),
        news: Vec::new(),
    };
    for tick in 1..=most {
        let ran = run(world, rules, brains, 1);
        let drank = ran
            .events
            .iter()
            .any(|e| matches!(e, Event::BodyDrank { body: b, .. } if *b == body));
        all.events.extend(ran.events);
        all.decided.extend(ran.decided);
        all.news.extend(ran.news);
        if drank {
            return (all, Some(tick));
        }
    }
    (all, None)
}

#[test]
fn a_thirsty_child_with_no_memory_walks_behind_its_mother_it_sees_and_learns_the_water() {
    // The mother walks to the water she remembers, far out of sight. The
    // child is given nothing and sees no water: it sees its mother walk
    // away, walks behind her, sees the water she goes to, drinks, and
    // holds the place as its own from then on.
    let rules = rules(true);
    let (mut world, mut brains, mother, child) = woman_and_child(&rules, true);
    assert_ne!(brains.mind(mother).unwrap().water_memory().len(), 0);
    assert_eq!(
        brains.mind(child).unwrap().water_memory(),
        [],
        "nothing is given to a child"
    );
    let (ran, took) = until_it_drinks(&mut world, &rules, &mut brains, child, 6000);
    let took = took.expect("the child drinks");
    let means = means_of(&ran, child);
    assert!(
        means.contains(&(Means::BehindOwn, Origin::Reflex)),
        "it walked behind its mother, a reflex: {means:?}"
    );
    assert!(
        means.contains(&(Means::ToSeenWater, Origin::Reflex)),
        "then it saw the water itself: {means:?}"
    );
    assert_eq!(ran.thirsts(child).len(), 1, "one objective, born of thirst");
    let learnt = brains.mind(child).unwrap().water_memory().to_vec();
    assert_eq!(learnt.len(), 1, "learnt by living it");
    assert!(!learnt[0].given && learnt[0].place.water.x == 150);
    // The mother is the cause: beside a woman who is not one of its own,
    // walking to the same water, the same child follows nobody, walks on
    // and looks, and has not drunk in that time.
    let (mut world, mut brains, _, child) = woman_and_child(&rules, false);
    let (ran, drank) = until_it_drinks(&mut world, &rules, &mut brains, child, took);
    let means = means_of(&ran, child);
    assert_eq!(means, vec![(Means::LookForWater, Origin::Reflex)]);
    assert_eq!(drank, None, "alone, it is still looking");
    assert_eq!(brains.mind(child).unwrap().water_memory(), []);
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
fn a_child_seeing_water_drinks_by_itself_whoever_stands_by() {
    // Three tiles from the river, the water is in its sight: the reflex
    // of water seen comes before walking behind anyone.
    let rules = rules(true);
    let mut world = field(64, 20, Pos::new(17, 5));
    let mother = world.bodies()[0].id();
    let child = world.spawn_body(Pos::new(17, 6));
    let year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(child, 5 * year, Sex::Female);
    world.set_parents(child, Some(mother), None);
    thirst(&mut world, 1, 60);
    let mut brains = piloted(&world, &rules);
    let ran = run(&mut world, &rules, &mut brains, 200);
    assert_eq!(
        ran.thirsts(child),
        vec![(0, Means::ToSeenWater, Origin::Reflex)]
    );
    let learnt = brains.mind(child).unwrap().water_memory().to_vec();
    assert_eq!(learnt.len(), 1, "learnt by living it");
    assert!(!learnt[0].given && learnt[0].place.water.x == 20);
}

#[test]
fn an_adult_walks_behind_its_spouse_seen_leaving_and_not_behind_a_stranger_or_one_unseen() {
    // Only the thirsty one is piloted; the others are walked by hand.
    let rules = rules(true);
    let lives = |spouse_at: Option<Pos>| {
        let mut world = field(200, 150, Pos::new(5, 5));
        let id = world.bodies()[0].id();
        // A stranger beside it, walking away.
        let stranger = world.spawn_body(Pos::new(6, 5));
        world.queue(Intention::MoveTo {
            body: stranger,
            target: Pos::new(60, 5),
        });
        if let Some(at) = spouse_at {
            let spouse = world.spawn_body(at);
            world.bodies[0].spouse = Some(spouse);
            world.bodies[2].spouse = Some(id);
            world.queue(Intention::MoveTo {
                body: spouse,
                target: Pos::new(at.x, 190),
            });
        }
        thirst(&mut world, 0, 60);
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, id);
        let ran = run(&mut world, &rules, &mut brains, 20);
        (means_of(&ran, id), ran.decided)
    };
    // Nobody of its own: it walks on and looks.
    let (means, decided) = lives(None);
    assert_eq!(means, vec![(Means::LookForWater, Origin::Reflex)]);
    assert_eq!(decided[0].1.why, Why::Explore, "it goes looking");
    // Its spouse walking away beyond its sight (sixty tiles on grass):
    // not seen, not followed.
    let (means, _) = lives(Some(Pos::new(5, 80)));
    assert_eq!(means, vec![(Means::LookForWater, Origin::Reflex)]);
    // Its spouse seen walking away: it walks behind it, to where it sees
    // it, not to where the spouse is going.
    let (means, decided) = lives(Some(Pos::new(5, 30)));
    assert!(
        means.contains(&(Means::BehindOwn, Origin::Reflex)),
        "{means:?}"
    );
    let behind = decided
        .iter()
        .find_map(|(_, d)| match d.intention {
            Intention::MoveTo { target, .. } if d.why == Why::Thirst => Some(target),
            _ => None,
        })
        .expect("a walk behind");
    assert!(
        behind.x == 5 && (30..60).contains(&behind.y),
        "where the spouse was seen: {behind:?}"
    );
}

#[test]
fn two_of_a_couple_with_no_water_do_not_walk_to_each_other_and_stand_there() {
    // Both thirsty, neither holds a place, each sees the other: one
    // coming is not one leaving. They walk on and look, and one may walk
    // behind the other, never both.
    let rules = rules(true);
    let mut world = field(200, 150, Pos::new(5, 5));
    let a = world.bodies()[0].id();
    let b = world.spawn_body(Pos::new(8, 5));
    world.bodies[0].spouse = Some(b);
    world.bodies[1].spouse = Some(a);
    thirst(&mut world, 0, 60);
    thirst(&mut world, 1, 60);
    let mut brains = piloted(&world, &rules);
    let ran = run(&mut world, &rules, &mut brains, 1000);
    let drank = |body: BodyId| {
        ran.events
            .iter()
            .any(|e| matches!(e, Event::BodyDrank { body: b, .. } if *b == body))
    };
    assert!(drank(a) && drank(b), "both find the water");
    let behind = |body: BodyId| {
        means_of(&ran, body)
            .iter()
            .any(|(m, _)| *m == Means::BehindOwn)
    };
    assert!(behind(a) != behind(b), "one walks behind the other");
    // A few steps behind, it lets the other walk on: not a thought a
    // step.
    assert!(ran.decided.len() < 100, "{} decisions", ran.decided.len());
}

#[test]
fn the_switch_off_nobody_walks_behind_its_own() {
    // The same mother and child with thirst the written way: the same
    // life as without the slot, and no walk behind.
    let lives = |rules: &Content| {
        let (mut world, mut brains, _, child) = woman_and_child(rules, true);
        let ran = run(&mut world, rules, &mut brains, 4000);
        (means_of(&ran, child), ran.events, ran.decided)
    };
    let (_, events, decided) = lives(&Content::sample());
    let (means, events_off, decided_off) = lives(&rules(false));
    assert_eq!(events, events_off);
    assert_eq!(decided, decided_off);
    assert!(
        !means.iter().any(|(m, _)| *m == Means::BehindOwn),
        "{means:?}"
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
