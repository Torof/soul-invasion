//! The skeleton of the one weighing (study N3, 12 December 2026): the rank
//! is the old cascade's order, and every step of it is reached through its
//! proposer.

use super::objective::Origin;
use super::rank::{RANK, RANK_ORIGIN, Step};

#[test]
fn the_rank_is_the_old_order_and_written() {
    // The old `decide_own`, top to bottom.
    let old = [
        Step::Trip,
        Step::Continue,
        Step::Asleep,
        Step::GoalHeld,
        Step::Thirst,
        Step::FeedYoung,
        Step::EatAtHearth,
        Step::EatCarried,
        Step::PutDown,
        Step::Carer,
        Step::Hunger,
        Step::SearchKin,
        Step::Hands,
        Step::FirePlan,
        Step::GatherStore,
        Step::NothingWorth,
        Step::LieDown,
        Step::WayHome,
        Step::HomeByDay,
    ];
    assert_eq!(RANK, old);
    assert_eq!(RANK_ORIGIN, Origin::Written);
}

/// The proposers read in a thought: the rank from its first, up to the one
/// that answered.
fn thoughts(trace: &[(Step, bool)]) -> Vec<&[(Step, bool)]> {
    let starts: Vec<usize> = trace
        .iter()
        .enumerate()
        .filter(|(_, (step, _))| *step == RANK[0])
        .map(|(i, _)| i)
        .collect();
    starts
        .iter()
        .zip(starts.iter().skip(1).chain([&trace.len()]))
        .map(|(&a, &b)| &trace[a..b])
        .collect()
}

#[test]
fn every_step_of_the_old_cascade_is_reached_through_its_proposer() {
    use super::{Brains, rank::trace};
    use crate::content::Sex;
    use crate::crops::tests::{calendar, content};
    use crate::{Pos, World};
    let mut rules = content();
    rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
    let mut world = World::with_valley(calendar(), &rules, 256);
    let mut brains = Brains::new(7);
    let camp = Pos::new(128, 128);
    let per_year = u64::from(world.calendar().days_per_age_year());
    let ids: Vec<_> = (0..10)
        .map(|_| world.spawn_at_camp().expect("grass by the camp"))
        .collect();
    // Two couples, each with a child of 4 and one of 9.
    for family in ids.chunks(5) {
        let [mother, father, small, older, _] = family else {
            unreachable!()
        };
        world.set_birth(*mother, 30 * per_year, Sex::Female);
        world.set_birth(*father, 32 * per_year, Sex::Male);
        world.set_birth(*small, 4 * per_year, Sex::Female);
        world.set_birth(*older, 9 * per_year, Sex::Male);
        for child in [small, older] {
            world.set_parents(*child, Some(*mother), Some(*father));
        }
    }
    for &id in &ids {
        brains.adopt_at(&world, &rules, id, camp);
    }
    trace::take();
    let mut events = Vec::new();
    // By the step's place in the rank: read, answered.
    let mut counts = [(0_u32, 0_u32); RANK.len()];
    for _ in 0..8000 {
        events.clear();
        world.step(&rules, &mut events);
        for (_, decision) in brains.think(&world, &rules, &events) {
            world.queue(decision.intention.clone());
        }
        let trace = trace::take();
        for thought in thoughts(&trace) {
            // Read in the rank's order from its first, none skipped, and
            // only the last may have answered.
            let steps: Vec<Step> = thought.iter().map(|r| r.0).collect();
            assert_eq!(steps, RANK[..steps.len()]);
            assert!(thought[..thought.len() - 1].iter().all(|r| !r.1));
            for (i, (_, did)) in thought.iter().enumerate() {
                counts[i].0 += 1;
                counts[i].1 += u32::from(*did);
            }
        }
    }
    // Two families at a camp of the valley, 80 journées: every proposer is
    // read, and every one answers but the two that only read (the trip
    // weighed, a goal ended), which the steps after them act on.
    for (step, (read, answered)) in RANK.iter().zip(counts) {
        assert!(read > 0, "{step:?} never read");
        if matches!(step, Step::Trip | Step::GoalHeld) {
            assert_eq!(answered, 0, "{step:?} answers nothing");
        } else {
            assert!(answered > 0, "{step:?} never answered: {counts:?}");
        }
    }
}
