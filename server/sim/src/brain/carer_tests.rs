//! A young child keeps to its carer it sees (O16, amended 1 December
//! 2026): it walks behind her, keeps within its sight of her, lies down by
//! her in the dark, and looks for her where it last saw her.

use super::carer;
use super::objective::Means;
use super::{Brains, Decision, News, Turn, Why};
use crate::content::{Content, Sex};
use crate::map::{Map, Terrain};
use crate::{BodyId, Calendar, Intention, Pos, World};

const CAMP: Pos = Pos::new(5, 5);

/// A field of grass, the camp at (5, 5); a mother of thirty and her
/// child of `years` (its father none), both at the camp, with the
/// content's own needs.
fn mother_and_child(years: u64) -> (World, Content, Brains, BodyId, BodyId) {
    let map = Map::filled(256, 256, Terrain::Grass).with_camp(5, 5);
    let mut world = World::empty(
        Calendar::new(1, 7200).unwrap().with_cycle(50, 1).unwrap(),
        map,
    );
    let mother = world.spawn_body(Pos::new(6, 5));
    let child = world.spawn_body(Pos::new(5, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(mother, 30 * per_year, Sex::Female);
    world.set_birth(child, years * per_year, Sex::Female);
    world.set_parents(child, Some(mother), None);
    let mut rules = Content::sample();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    let mut brains = Brains::new(7);
    for id in [mother, child] {
        brains.adopt_at(&world, &rules, id, CAMP);
    }
    // The dependence count (D69, step 2): a young child fed by its mother
    // these last journées (four fifths of its need), an older one feeding
    // itself.
    let dep = rules.needs.dependence.clone();
    let need = super::need_kj_per_day(&rules, world.body(child).unwrap());
    let count = &mut brains.minds.get_mut(&child).unwrap().dependence;
    // The world's start gave it its mother's care (D69, step 3): set anew.
    *count = super::DependenceCount::default();
    if years < 12 {
        count.fed_by(&dep, need, mother, need * 8 * 4 / 5);
        count.fed_self(need * 8 / 5);
    } else {
        count.fed_self(need * 8);
    }
    // Its attachment (D69, amended 8 December 2026): its leash follows its
    // figure, its mother, by the curve at its age; a fond child.
    let mind = brains.minds.get_mut(&child).unwrap();
    mind.figure = Some(mother);
    mind.attach = 120;
    (world, rules, brains, mother, child)
}

fn put(world: &mut World, rules: &Content, id: BodyId, at: Pos) {
    world.teleport(id, at, rules, &mut Vec::new());
}

/// `id` asked to walk to `to`, one tick of the world.
fn walk(world: &mut World, rules: &Content, id: BodyId, to: Pos) {
    world.queue(Intention::MoveTo {
        body: id,
        target: to,
    });
    world.step(rules, &mut Vec::new());
}

/// The child's turn with its carer, `fed` or not by its hearth, and its
/// news: `None` when it lives on by its own rules.
#[allow(clippy::option_option, reason = "a turn's three cases, read plainly")]
fn turn(
    world: &World,
    rules: &Content,
    brains: &mut Brains,
    child: BodyId,
    fed: bool,
) -> (Option<Option<Decision>>, Vec<News>) {
    let body = world.body(child).unwrap();
    let mind = brains.minds.get_mut(&child).unwrap();
    let mut news = Vec::new();
    let in_camp = super::pooling::camp_reach(rules, &brains.reserves, mind);
    let turn = carer::turn(
        world,
        rules,
        (child, body, body.pos(), CAMP),
        &in_camp,
        mind,
        fed,
        &mut news,
    );
    let turn = match turn {
        Turn::Decide(decision) => Some(decision),
        Turn::Go | Turn::Home => None,
    };
    (turn, news)
}

fn walk_to(target: Pos) -> Decision {
    Decision {
        intention: Intention::MoveTo {
            body: BodyId(0),
            target,
        },
        why: Why::Gather,
    }
}

#[test]
fn a_young_child_walks_behind_its_carer_and_keeps_within_its_sight_of_her() {
    let (mut world, rules, mut brains, mother, child) = mother_and_child(9);
    put(&mut world, &rules, child, Pos::new(30, 30));
    put(&mut world, &rules, mother, Pos::new(32, 30));
    // She walks away: it walks behind her, as it sees her.
    walk(&mut world, &rules, mother, Pos::new(120, 30));
    assert!(world.body(mother).unwrap().is_walking());
    let (decided, _) = turn(&world, &rules, &mut brains, child, false);
    let decision = decided.expect("its carer decides").expect("a walk");
    assert!(
        matches!(decision.intention, Intention::Follow { leader, .. } if leader == mother),
        "{decision:?}"
    );
    assert_eq!(decision.why, Why::Carer);
    // At its camp with nobody grown there, fed by its hearth or not, it
    // goes behind her (D69, amended 8 December 2026).
    put(&mut world, &rules, child, CAMP);
    put(&mut world, &rules, mother, Pos::new(8, 5));
    walk(&mut world, &rules, mother, Pos::new(120, 5));
    let (decided, _) = turn(&world, &rules, &mut brains, child, true);
    assert!(
        matches!(
            decided,
            Some(Some(Decision {
                intention: Intention::Follow { .. },
                ..
            }))
        ),
        "{decided:?}"
    );
    // A grown one at the camp besides her: it lets her go, left in camp,
    // and stays within its sight of the camp.
    let elder = world.spawn_body(Pos::new(6, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(elder, 50 * per_year, Sex::Female);
    put(&mut world, &rules, child, CAMP);
    put(&mut world, &rules, mother, Pos::new(8, 5));
    walk(&mut world, &rules, mother, Pos::new(120, 5));
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
    assert_eq!(brains.minds[&child].carer.leash, Some(CAMP));
    put(&mut world, &rules, elder, Pos::new(200, 200));
    // She stands in its sight: it lives its own day, but no walk of its
    // own takes it out of its sight of her, but for thirst.
    put(&mut world, &rules, child, Pos::new(30, 30));
    put(&mut world, &rules, mother, Pos::new(34, 30));
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
    let here = Pos::new(30, 30);
    let mind = brains.minds.get_mut(&child).unwrap();
    let far = walk_to(Pos::new(200, 200));
    assert_eq!(
        carer::leashed(&world, &rules, (here, mind), Some(far.clone())),
        None
    );
    let near = walk_to(Pos::new(36, 32));
    assert_eq!(
        carer::leashed(&world, &rules, (here, mind), Some(near.clone())),
        Some(near)
    );
    let thirst = Decision {
        why: Why::Thirst,
        ..far
    };
    assert_eq!(
        carer::leashed(&world, &rules, (here, mind), Some(thirst.clone())),
        Some(thirst)
    );
    // A child of twelve keeps to nobody: its own day.
    let (mut world, rules, mut brains, mother, child) = mother_and_child(12);
    walk(&mut world, &rules, mother, Pos::new(120, 5));
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
}

#[test]
fn out_of_its_sight_it_looks_where_it_last_saw_her_and_there_it_has_lost_her() {
    let (mut world, rules, mut brains, mother, child) = mother_and_child(9);
    put(&mut world, &rules, child, Pos::new(30, 30));
    let last = Pos::new(36, 30);
    put(&mut world, &rules, mother, last);
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
    // She is gone out of its sight: it walks to where it last saw her.
    put(&mut world, &rules, mother, Pos::new(220, 220));
    let (decided, _) = turn(&world, &rules, &mut brains, child, false);
    let decision = decided.expect("it looks").expect("a walk");
    assert!(
        matches!(decision.intention, Intention::MoveTo { target, .. } if target == last),
        "{decision:?}"
    );
    assert_eq!(
        brains.minds[&child].slot.said.map(|s| s.means),
        Some(Means::LookForCarer)
    );
    // There, not seeing her: lost, and its own day again.
    put(&mut world, &rules, child, last);
    let (decided, news) = turn(&world, &rules, &mut brains, child, false);
    assert_eq!(decided, None);
    assert!(news.iter().any(
        |n| matches!(n, News::CarerLost { body, carer, .. } if *body == child && *carer == mother)
    ));
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
    // Seen too long ago, it does not look: the content's minutes.
    put(&mut world, &rules, mother, Pos::new(36, 30));
    put(&mut world, &rules, child, Pos::new(30, 30));
    let _ = turn(&world, &rules, &mut brains, child, false);
    put(&mut world, &rules, mother, Pos::new(220, 220));
    world.tick.0 += 7 * world.calendar().ticks_per_day() / 24;
    assert_eq!(turn(&world, &rules, &mut brains, child, false).0, None);
}

#[test]
fn in_the_dark_it_lies_down_by_its_carer_it_sees() {
    let (mut world, rules, mut brains, mother, child) = mother_and_child(9);
    let per_day = world.calendar().ticks_per_day();
    world.tick.0 = per_day - per_day / 50;
    put(&mut world, &rules, child, Pos::new(30, 30));
    put(&mut world, &rules, mother, Pos::new(31, 30));
    assert!(super::too_dark(&world, &rules, Pos::new(30, 30)), "night");
    let (decided, _) = turn(&world, &rules, &mut brains, child, false);
    assert_eq!(
        decided.flatten().map(|d| d.intention),
        Some(Intention::Sleep { body: child })
    );
    // At its camp with grown ones there, it still goes to lie by her in
    // the dark (D69, amended 8 December 2026: left in camp is by day).
    let elder = world.spawn_body(Pos::new(6, 6));
    let per_year = u64::from(world.calendar().days_per_age_year());
    world.set_birth(elder, 50 * per_year, Sex::Female);
    put(&mut world, &rules, child, CAMP);
    put(&mut world, &rules, mother, Pos::new(8, 5));
    let (decided, _) = turn(&world, &rules, &mut brains, child, true);
    assert!(
        matches!(
            decided.clone().flatten().map(|d| d.intention),
            Some(Intention::MoveTo { .. })
        ),
        "{decided:?}"
    );
}

/// Being at the fire is being at one's camp at night, however one comes
/// to sleep (D55, amended 2 December 2026): a child of nine that lies
/// down by its mother at their camp sits in the camp's circle with her.
/// Before, only a mind's decision "to sleep for the night" joined it, and
/// a child lying by its carer never did.
#[test]
fn a_child_lying_by_its_mother_at_camp_is_at_the_fire() {
    let (mut world, rules, mut brains, mother, child) = mother_and_child(9);
    put(&mut world, &rules, mother, Pos::new(6, 5));
    put(&mut world, &rules, child, Pos::new(5, 5));
    let per_day = world.calendar().ticks_per_day();
    let (mut events, mut news, mut night) = (Vec::new(), Vec::new(), false);
    for _ in 0..2 * per_day {
        events.clear();
        world.step(&rules, &mut events);
        // Fed and watered: the fire is what is tested.
        for body in &mut world.bodies {
            body.condition.thirst = crate::Gauge::at(0);
            body.condition.hunger = crate::Gauge::at(0);
            body.condition.cold = crate::Gauge::at(0);
            body.condition.deficit_j = 0;
        }
        night |= events
            .iter()
            .any(|e| matches!(e, crate::Event::NightFell { .. }));
        let dawn = night
            && events
                .iter()
                .any(|e| matches!(e, crate::Event::DayStarted { .. }));
        for (_, decision) in brains.think(&world, &rules, &events) {
            world.queue(decision.intention);
        }
        news.extend(brains.news());
        if dawn {
            break;
        }
    }
    let at_fire = |id: BodyId| {
        news.iter()
            .any(|n| matches!(n, News::Company { body, at_fire: true, .. } if *body == id))
    };
    assert!(at_fire(mother), "the mother at her fire");
    assert!(at_fire(child), "the child by her, at the fire");
}

#[test]
fn its_walk_into_a_wood_where_it_would_lose_her_is_not_taken() {
    // Lot 3d of the mental map: the leash weighs the way as far as the
    // child sees it, each tile with the sight it will have there. Grass,
    // a wood from x 30 to 35; the child at (40, 10), its carer standing
    // at (70, 10). Its walk west to (20, 10) ends within its sight of her
    // (50 tiles, it sees 60 on the grass), but in the wood it sees 25
    // and she is 35 away: not taken. With no wood, taken.
    for wood in [true, false] {
        let mut map = Map::filled(128, 20, Terrain::Grass).with_camp(5, 5);
        if wood {
            for x in 30..=35 {
                for y in 0..20 {
                    map.set(Pos::new(x, y), Terrain::Forest);
                }
            }
        }
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let here = Pos::new(40, 10);
        let child = world.spawn_body(here);
        let rules = Content::sample();
        let mut brains = Brains::new(7);
        brains.adopt_at(&world, &rules, child, CAMP);
        let mind = brains.minds.get_mut(&child).unwrap();
        mind.carer.leash = Some(Pos::new(70, 10));
        let walk = Decision {
            intention: Intention::MoveTo {
                body: child,
                target: Pos::new(20, 10),
            },
            why: Why::Gather,
        };
        let kept = carer::leashed(&world, &rules, (here, mind), Some(walk));
        assert_eq!(kept.is_some(), !wood, "wood {wood}");
    }
}

#[test]
fn near_its_carer_who_sets_off_again_it_walks_behind_her_with_no_thought() {
    // The light brain, lot 3: walking behind her is the following its
    // thought chose; she sets off again in its sight, it follows with no
    // new thought. Out of its sight, it thinks.
    for seen in [true, false] {
        let (mut world, rules, mut brains, mother, child) = mother_and_child(5);
        put(&mut world, &rules, child, Pos::new(30, 30));
        let far = if seen { 32 } else { 200 };
        put(&mut world, &rules, mother, Pos::new(far, 30));
        world.tick.0 = world.calendar().ticks_per_day() / 5;
        for mind in brains.minds.values_mut() {
            (mind.due, mind.wake_at) = (false, None);
        }
        brains.minds.get_mut(&child).unwrap().carer.watch = Some((mother, carer::Watch::Near));
        walk(&mut world, &rules, mother, Pos::new(far + 90, 30));
        let before = brains.cost.total();
        let decided = brains.think(&world, &rules, &[]);
        let its: Vec<_> = decided.iter().filter(|(b, _)| *b == child).collect();
        let pieces = brains.cost.pieces[super::going::Going::Follow.index()];
        if seen {
            assert_eq!(pieces, 1);
            assert_eq!(brains.cost.total(), before, "no thought");
            assert!(
                matches!(its[..], [(_, Decision { intention: Intention::Follow { leader, .. }, why: Why::Carer })] if *leader == mother),
                "{its:?}"
            );
        } else {
            assert_eq!(pieces, 0);
            assert!(brains.cost.total() > before, "it thinks");
        }
    }
}
