//! The skeleton of the one weighing (study N3, 12 December 2026): the rank
//! is the old cascade's order, and every step of it is reached through its
//! proposer.

use super::objective::Origin;
use super::rank::{RANK, RANK_ORIGIN, Step};

#[test]
fn the_rank_is_the_old_order_and_written() {
    // The old `decide_own`, top to bottom; since lot P1 of the thought,
    // thirst, eating at its hearth or carried and hunger are one group
    // weighed by sequences where thirst stood.
    let old = [
        Step::Trip,
        Step::Continue,
        Step::Asleep,
        Step::GoalHeld,
        Step::Weighed,
        Step::FeedYoung,
        Step::PutDown,
        Step::Carer,
        Step::SearchKin,
        Step::Hands,
        Step::FirePlan,
        Step::GatherStore,
        Step::TripOn,
        Step::LieDown,
        Step::WayHome,
        Step::HomeByDay,
        Step::Stay,
    ];
    assert_eq!(RANK, old);
    assert_eq!(RANK_ORIGIN, Origin::Written);
}
