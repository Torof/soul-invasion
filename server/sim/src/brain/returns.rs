//! The learnt margin of a walk home (step 3 of the core refound, 7
//! December 2026; lot 3b, 22 December 2026: the outing's own hour, the
//! clock a body set itself as it left its camp and that rang to turn it
//! home (`returns::ring`), is gone with the evening it served: its bed is
//! now in its one weighing, [`super::shadow::open`], and its next thought
//! is its course's next act).
//!
//! **The margin is learnt** from its real returns: by how much its walks
//! home overran what it expected, the dark catching it on the way (lost,
//! or lying out where its walk home was) counted as the arrival it would
//! have made walking on. Only its walk toward its camp counts (the way
//! home is the way lived, 17 December 2026; the project lead: « Oui, pour
//! les deux »): a drink on the way is no part of it; its legs home add up,
//! each against what it expected of it as it set off again. Each overrun
//! is kept as a share of the walk it expected (law 3 of the nights out, 16
//! December 2026): the error of an estimated duration grows with its
//! length, its spread a constant share of it (the scalar property of
//! timing, Gibbon 1977, *Psychological Review* 84: 279–325; in humans a
//! coefficient of variation of 0.10 to 0.16, Wearden 1991, *Learning and
//! Motivation* 22: 59–83), so the margin of a walk is a share of that
//! walk, not minutes. Its last [`RETURNS_KEPT`] returns are kept, those
//! home by a way it lived apart from those it guessed (an estimate on
//! ground never walked errs otherwise, more short the longer the walk:
//! Harootonian et al. 2020, *PLOS Computational Biology*); its will picks
//! within them: the cautious the worst, the bold the middle. Founders
//! start with the lived past of the start kit
//! (`trips.lived_overruns_permille`), for both. It is read by its walk
//! home as it believes it ([`Mind::walk_home`]).

use super::{Body, Content, Doing, Mind, Pos, World, light_left_ticks, paced_cm};

/// How many of its last returns a body keeps to read its margin from
/// (thinker A of the wakes, 6 December 2026).
pub(super) const RETURNS_KEPT: usize = 8;

/// The game ticks `body` takes to walk `tiles` at its pace on the
/// reference ground: the walk home it believes, whose `tiles` are the
/// time it lived as a rested body walks the reference ground
/// ([`Mind::walk_home`]), at its body's pace now.
pub(super) fn walk_ticks(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm_per_s = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s).max(1);
    tiles.saturating_mul(100) / cm_per_s * u64::from(world.calendar().ticks_per_second())
}

/// Its margin for a walk of `walk` (ticks, or tiles) home by a way it
/// lived, or by a `guess`: that walk's share its last returns of the kind
/// overran, its will picking within them (0, the cautious: the worst;
/// 100, the bold: the middle); none lived, none.
pub(super) fn margin_ticks(mind: &Mind, walk: u64, guess: bool) -> u64 {
    let kept = if guess { &mind.guessed } else { &mind.overruns };
    let n = kept.len().min(RETURNS_KEPT);
    if n == 0 {
        return 0;
    }
    let mut lived = [0_u64; RETURNS_KEPT];
    lived[..n].copy_from_slice(&kept[kept.len() - n..]);
    let lived = &mut lived[..n];
    lived.sort_unstable();
    let worst = n - 1;
    let middle = worst / 2;
    let bold = usize::from(mind.will.min(100));
    walk.saturating_mul(lived[worst - (worst - middle) * bold / 100]) / 1000
}

/// Its walk home under way, away from its camp ([`homeward`]): its legs
/// toward its camp, a drink or a bite between them no part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Homeward {
    /// The ticks its legs ended walked.
    walked: u64,
    /// The ticks it expected them to take: each leg, the walk it expected
    /// as it set off less the walk it expected where it stopped.
    expected: u64,
    /// The leg under way: the tick it set off, the walk it expected then.
    leg: Option<(u64, u64)>,
    /// A leg of it set off on a walk it guessed (no way it lived).
    guess: bool,
}

impl Homeward {
    /// The leg under way ends, `left` the walk it expects from there.
    fn stop(&mut self, now: u64, left: u64) {
        if let Some((from, walk)) = self.leg.take() {
            self.walked = self.walked.saturating_add(now.saturating_sub(from));
            self.expected = self.expected.saturating_add(walk.saturating_sub(left));
        }
    }
}

/// The ticks `body` expects its walk home from `here` to take, without
/// its doubt, and whether it guesses it: its walk as it lived it
/// ([`Mind::way_home`]) at its pace now, the part past the light at its
/// pace in the dark as it learnt it ([`Mind::night_pace`]).
fn expected(world: &World, rules: &Content, body: &Body, mind: &Mind, here: Pos) -> (u64, bool) {
    let (tiles, guess) = mind.way_home(rules, here);
    let walk = walk_ticks(world, rules, body, tiles);
    let light = world
        .light_left_ticks_at(here, rules)
        .unwrap_or_else(|| light_left_ticks(world, rules));
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    let dark = walk.saturating_sub(light);
    (walk - dark + dark * 1000 / pace, guess)
}

/// Its walk home as it lives it (each tick, no thought): set off home
/// away from its camp, it notes when and the walk it expects; turned to
/// something else on the way (a drink), the leg ends, the return kept;
/// set off again, a new leg; home, it keeps by how much its legs overran
/// what it expected of them (the way home is the way lived, 17 December
/// 2026: before, a drink on the way erased the return, and only its last
/// leg was learnt).
pub(super) fn homeward(world: &World, rules: &Content, body: &Body, mind: &mut Mind, now: u64) {
    let here = body.pos();
    if super::fire::at_home(mind, here) {
        if let Some(mut h) = mind.homeward.take() {
            h.stop(now, 0);
            kept(
                mind,
                (h.walked.saturating_sub(h.expected), h.expected),
                h.guess,
            );
        }
        return;
    }
    let walking = mind.doing == Doing::Home;
    let leg = mind.homeward.as_ref().is_some_and(|h| h.leg.is_some());
    if walking && !leg {
        let (walk, guess) = expected(world, rules, body, mind, here);
        let h = mind.homeward.get_or_insert(Homeward {
            walked: 0,
            expected: 0,
            leg: None,
            guess: false,
        });
        h.leg = Some((now, walk));
        h.guess |= guess;
    } else if !walking && leg && mind.lost_dark.is_none() {
        let left = expected(world, rules, body, mind, here).0;
        if let Some(h) = mind.homeward.as_mut() {
            h.stop(now, left);
        }
    }
}

/// The dark caught `body` away from its camp at `here` (lost, or lying
/// out with its camp too far): the arrival it would have made walking on
/// (its legs, then the walk it expects from here) against what it
/// expected, kept as a return, a share of the walk it expected; out with
/// no walk home set off, its whole walk home was past the light, a share
/// of the walk it has left.
pub(super) fn caught(world: &World, rules: &Content, body: &Body, mind: &mut Mind, here: Pos) {
    let now = world.tick().0;
    let (on, guess) = expected(world, rules, body, mind, here);
    match mind.homeward.take() {
        Some(mut h) => {
            h.stop(now, on);
            kept(
                mind,
                (
                    h.walked.saturating_sub(h.expected),
                    h.expected.saturating_add(on),
                ),
                h.guess,
            );
        }
        None => kept(mind, (on, on), guess),
    }
}

/// One return lived, `ticks` past the `walk` it expected, home by a way
/// it lived or by a `guess`: kept as a share of that walk, in
/// thousandths, with its kind; its last [`RETURNS_KEPT`] of each kept.
fn kept(mind: &mut Mind, (ticks, walk): (u64, u64), guess: bool) {
    let returns = if guess {
        &mut mind.guessed
    } else {
        &mut mind.overruns
    };
    overran(returns, ticks, walk);
}

/// One return, `ticks` past the `walk` it expected, kept in `returns` as
/// a share of that walk, in thousandths; its last [`RETURNS_KEPT`] kept.
pub(super) fn overran(returns: &mut Vec<u64>, ticks: u64, walk: u64) {
    if returns.len() >= RETURNS_KEPT {
        returns.remove(0);
    }
    returns.push(ticks.saturating_mul(1000) / walk.max(1));
}

/// A founder's lived returns (the start kit, `trips.lived_overruns_permille`):
/// the past it brings, as its other learnt lengths, each a share of its
/// walk, home by ways it lived and by guess alike; and the time it took
/// to walk a tile of straight line (`trips.lived_straight_permille`, the
/// Hadza's walks home: [`Mind::straight_permille`]).
pub(super) fn start(rules: &Content, mind: &mut Mind) {
    let Some(trips) = rules.needs.trips.as_ref() else {
        return;
    };
    for &m in &trips.lived_overruns_permille {
        overran(&mut mind.overruns, u64::from(m), 1000);
        overran(&mut mind.guessed, u64::from(m), 1000);
    }
    let (sum, n) = trips
        .lived_straight_permille
        .iter()
        .fold((0_u64, 0_u64), |(s, n), &m| (s + u64::from(m), n + 1));
    mind.straight_kit = sum.checked_div(n);
}
