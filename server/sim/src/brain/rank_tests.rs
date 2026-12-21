//! The skeleton of the one weighing (study N3, 12 December 2026): the rank
//! is the old cascade's order, and every step of it is reached through its
//! proposer.

use super::objective::Origin;
use super::rank::{RANK, RANK_ORIGIN, Step};

#[test]
fn the_rank_is_the_old_order_and_written() {
    // The old `decide_own`, top to bottom; since lot P1 of the thought,
    // thirst, eating at its hearth or carried and hunger are one group
    // weighed by sequences where thirst stood; since lot 3b, the evening's
    // written steps (the trip, the store, going on, lying down, the ways
    // home) are gone into the weighing; since lot T1, « continue » is the
    // course held by the weighing's step.
    let old = [
        Step::Asleep,
        Step::GoalHeld,
        Step::Weighed,
        Step::PutDown,
        Step::SearchKin,
        Step::Hands,
        Step::FirePlan,
        Step::Stay,
    ];
    assert_eq!(RANK, old);
    assert_eq!(RANK_ORIGIN, Origin::Written);
}
