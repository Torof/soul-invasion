//! One clock per outing (step 3 of the core refound, 7 December 2026; the
//! project lead, 6 December: « on ne met pas de minuterie, c'est la
//! personne qui se la met »; the design, the two thinkers' common core,
//! `content/ai-reserve/review/vivarium/lot-5/synthese-reveils-2026-12-06.md`).
//!
//! Setting off from its camp, a body sets its own hour: it will leave
//! when the light left covers no more than its walk home plus its margin
//! (« je rentre quand le soleil touche la crête »), reckoned once, from
//! its walk home by its map ([`Mind::walk_home`]) at its pace. One alarm
//! for the whole outing, whatever it does out there (its corner, a drink,
//! a search for food, a meal). Going elsewhere before it rings (« en
//! fait je vais aller ailleurs ») reckons it again from there. Watching
//! it is a glance at the sky, never a thought ([`ring`]); when it rings,
//! a short thought weighs going home, lying here and going on, the one
//! weighing ([`super::weigh::plans`], [`super::trip_turn`]).
//!
//! **The margin is learnt** from its real returns: by how much its walks
//! home overran what it expected as it set off home, the dark catching it
//! on the way (lost, or forced to lie out) counted as the arrival it
//! would have made walking on. Each overrun is kept as a share of the walk
//! it expected (law 3 of the nights out, 16 December 2026): the error of
//! an estimated duration grows with its length, its spread a constant
//! share of it (the scalar property of timing, Gibbon 1977, *Psychological
//! Review* 84: 279–325; in humans a coefficient of variation of 0.10 to
//! 0.16, Wearden 1991, *Learning and Motivation* 22: 59–83), so the
//! margin of a walk is a share of that walk, not minutes. Its last
//! [`RETURNS_KEPT`] returns are kept; its will picks within them: the
//! cautious the worst, the bold the middle. Founders start with the lived
//! past of the start kit (`trips.lived_overruns_permille`).
//!
//! It replaces the hour a corner held (`Corner.weighed`), the hour an
//! activity expected to leave by (`leave_by`, `back_before_dark`), and
//! the tick of the point of no return watched each tick (`turn_at`,
//! `turn_due`).

use super::{
    Body, Content, Doing, Mind, PlaceKey, Pos, World, light_left_ticks, paced_cm, place_of,
    place_side, today,
};

/// How many of its last returns a body keeps to read its margin from
/// (thinker A of the wakes, 6 December 2026).
pub(super) const RETURNS_KEPT: usize = 8;

/// The hour a body set itself for its outing ([`Mind::clock`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Clock {
    /// The tick it means to leave at.
    pub at: u64,
    /// The place it reckoned it from: going to another reckons it again.
    pub key: PlaceKey,
    /// The day it set it on.
    pub day: u64,
    /// It rang: the glance at the sky saw the hour come.
    pub rung: bool,
    /// Its thought weighed its plans at the hour: it holds what it chose.
    pub answered: bool,
    /// What its last weighing rested on: food in its sight, hungry,
    /// thirsty.
    pub rested: Option<(bool, bool, bool)>,
    /// It weighed again once, a gap from what it expected.
    pub again: bool,
}

/// The game ticks `body` takes to walk `tiles` at its pace on the
/// reference ground.
pub(super) fn walk_ticks(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm_per_s = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s).max(1);
    tiles.saturating_mul(100) / cm_per_s * u64::from(world.calendar().ticks_per_second())
}

/// Its margin for a walk of `walk` ticks: that walk's share its last
/// returns overran, its will picking within them (0, the cautious: the
/// worst; 100, the bold: the middle); none lived, none.
pub(super) fn margin_ticks(mind: &Mind, walk: u64) -> u64 {
    let mut lived = mind.overruns.clone();
    if lived.is_empty() {
        return 0;
    }
    lived.sort_unstable();
    let worst = lived.len() - 1;
    let middle = worst / 2;
    let bold = usize::from(mind.will.min(100));
    walk.saturating_mul(lived[worst - (worst - middle) * bold / 100]) / 1000
}

/// The hour `body` sets itself, its activity at `from`: the light's end
/// there (under a wood's canopy, sooner), less its walk home from there
/// and its margin (at the earliest now);
/// `None` without trips, in the dark (it sets it in the light), or `from`
/// at its camp.
pub(super) fn reckon(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &Mind,
    from: Pos,
) -> Option<Clock> {
    if rules.needs.trips.is_none()
        || light_left_ticks(world, rules) == 0
        || super::fire::at_home(mind, from)
    {
        return None;
    }
    let now = world.tick().0;
    // The light where it will be: under a wood's canopy the dark comes
    // sooner than on open ground.
    let light = world
        .light_left_ticks_at(from, rules)
        .unwrap_or_else(|| light_left_ticks(world, rules));
    let walk = walk_ticks(world, rules, body, mind.walk_home(rules, from));
    let dusk = now.saturating_add(light);
    Some(Clock {
        at: dusk
            .saturating_sub(walk.saturating_add(margin_ticks(mind, walk)))
            .max(now),
        key: place_of(from, place_side(rules)),
        day: today(world),
        rung: false,
        answered: false,
        rested: None,
        again: false,
    })
}

/// It goes to `to` (an activity there, step 3 of the core refound):
/// with no hour set today, or before its hour rang and away from where
/// it reckoned it, it reckons it from there. Its walk home chosen today,
/// a goal leading it, or the walk of its search for its kin, sets none.
pub(super) fn going_to(world: &World, rules: &Content, body: &Body, mind: &mut Mind, to: Pos) {
    let day = today(world);
    // As its turn reads it ([`super::trip_turn`]): no hour of the outing
    // while a goal leads it or it walks its search for its kin, nor
    // walking home.
    if mind
        .out
        .is_some_and(|(d, c)| d == day && c == super::TripChoice::Home)
        || mind.goal.is_some()
        || super::search::walking(mind)
        || super::fire::at_home(mind, to)
    {
        return;
    }
    let key = place_of(to, place_side(rules));
    let again = match mind.clock {
        None => true,
        Some(c) => c.day != day || (!c.answered && !c.rung && c.key != key),
    };
    if again {
        mind.clock = reckon(world, rules, body, mind, to);
    }
}

/// The glance at the sky (each tick, no thought): its hour come, and not
/// yet seen, it rings once.
pub(super) fn ring(mind: &mut Mind, now: u64) -> bool {
    match mind.clock.as_mut() {
        Some(c) if !c.rung && !c.answered && now >= c.at => {
            c.rung = true;
            true
        }
        _ => false,
    }
}

/// Its walk home as it lives it (each tick, no thought): set off home
/// away from its camp, it notes when and the walk it expects; home, it
/// keeps by how much its walk overran. Turned to something else on the
/// way, the walk is no return: forgotten.
pub(super) fn homeward(world: &World, rules: &Content, body: &Body, mind: &mut Mind, now: u64) {
    let here = body.pos();
    match mind.homeward {
        None if mind.doing == Doing::Home && !super::fire::at_home(mind, here) => {
            let walk = walk_ticks(world, rules, body, mind.walk_home(rules, here));
            mind.homeward = Some((now, walk));
        }
        Some((from, walk)) if super::fire::at_home(mind, here) => {
            mind.homeward = None;
            overran(mind, now.saturating_sub(from.saturating_add(walk)), walk);
        }
        Some(_) if mind.doing != Doing::Home && mind.lost_dark.is_none() => {
            mind.homeward = None;
        }
        _ => {}
    }
}

/// The dark caught `body` away from its camp at `here` (lost, or lying
/// out with its camp too far): the arrival it would have made walking on
/// against the one it expected, kept as a return, a share of the walk it
/// expected; out with no walk home set off, its whole walk home was past
/// the light, a share of the walk it has left.
pub(super) fn caught(world: &World, rules: &Content, body: &Body, mind: &mut Mind, here: Pos) {
    let now = world.tick().0;
    let on = walk_ticks(world, rules, body, mind.walk_home(rules, here));
    let (expected, walk) = mind
        .homeward
        .take()
        .map_or((now, on), |(from, walk)| (from + walk, walk));
    overran(mind, now.saturating_add(on).saturating_sub(expected), walk);
}

/// One return lived, `ticks` past the `walk` it expected: kept as a share
/// of that walk, in thousandths; its last [`RETURNS_KEPT`] kept.
pub(super) fn overran(mind: &mut Mind, ticks: u64, walk: u64) {
    if mind.overruns.len() >= RETURNS_KEPT {
        mind.overruns.remove(0);
    }
    mind.overruns.push(ticks.saturating_mul(1000) / walk.max(1));
}

/// A founder's lived returns (the start kit, `trips.lived_overruns_permille`):
/// the past it brings, as its other learnt lengths, each a share of its
/// walk.
pub(super) fn start(rules: &Content, mind: &mut Mind) {
    let Some(trips) = rules.needs.trips.as_ref() else {
        return;
    };
    for &m in &trips.lived_overruns_permille {
        overran(mind, u64::from(m), 1000);
    }
}
