//! One clock per outing (step 3 of the core refound, 7 December 2026; the
//! project lead, 6 December: « on ne met pas de minuterie, c'est la
//! personne qui se la met »; the design, the two thinkers' common core,
//! `content/ai-reserve/review/vivarium/lot-5/synthese-reveils-2026-12-06.md`).
//!
//! Setting off from its camp, a body sets its own hour: it will leave
//! when the light left covers no more than its walk home with its doubt
//! (« je rentre quand le soleil touche la crête »), reckoned once, from
//! its walk home as it lived it ([`Mind::walk_home`]) at its pace. One alarm
//! for the whole outing, whatever it does out there (its corner, a drink,
//! a search for food, a meal). Going elsewhere before it rings (« en
//! fait je vais aller ailleurs ») reckons it again from there. Watching
//! it is a glance at the sky, never a thought ([`ring`]); when it rings,
//! a thought comes: its walk home is due if its list sleeps home (the
//! bed is the last objective of its list, weighing step 3, 23 December
//! 2026, [`super::trip_chosen`]; before, the evening's idea, weighed
//! apart at each thought). [`leave_at`] prices a minute more out there
//! against its fear and its cold: a second pricing beside the weighing,
//! which only moves the hour earlier; named, bound to go when the
//! weighing's own lists foresee it.
//!
//! **The margin is learnt** from its real returns: by how much its walks
//! home overran what it expected, the dark catching it on the way (lost,
//! or forced to lie out) counted as the arrival it would have made
//! walking on. Only its walk toward its camp counts (the way home is the
//! way lived, 17 December 2026; the project lead: « Oui, pour les deux »):
//! a drink on the way is no part of it, and no longer erases the return
//! under way; its legs home add up, each against what it expected of it
//! as it set off again. Each overrun is kept as a share of the walk
//! it expected (law 3 of the nights out, 16 December 2026): the error of
//! an estimated duration grows with its length, its spread a constant
//! share of it (the scalar property of timing, Gibbon 1977, *Psychological
//! Review* 84: 279–325; in humans a coefficient of variation of 0.10 to
//! 0.16, Wearden 1991, *Learning and Motivation* 22: 59–83), so the
//! margin of a walk is a share of that walk, not minutes. Its last
//! [`RETURNS_KEPT`] returns are kept, those home by a way it lived apart
//! from those it guessed (an estimate on ground never walked errs
//! otherwise, more short the longer the walk: Harootonian et al. 2020,
//! *PLOS Computational Biology*); its will picks within them: the
//! cautious the worst, the bold the middle. Founders start with the lived
//! past of the start kit (`trips.lived_overruns_permille`), for both.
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
    /// A thought saw its hour come: tonight's idea home, its walk home is
    /// due ([`super::Mind::turned_home`]).
    pub answered: bool,
}

/// The game ticks `body` takes to walk `tiles` at its pace on the
/// reference ground: the walk home it believes, whose `tiles` are the
/// time it lived as a rested body walks the reference ground
/// ([`Mind::walk_home`]), at its body's pace now.
pub(super) fn walk_ticks(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm_per_s = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s).max(1);
    tiles.saturating_mul(100) / cm_per_s * u64::from(world.calendar().ticks_per_second())
}

/// What it usually lives of the gaps `kept` (each a share, in
/// thousandths, its last [`RETURNS_KEPT`]), its `will` picking within
/// them (0, the cautious: the worst; 100, the bold: the middle); none
/// lived, none. The one reader of a usual: a walk's margin
/// ([`margin_ticks`]) and, in shadow, what it expects to find again of
/// what it left ([`super::heap`], 25 December 2026).
pub(super) fn usual(kept: &[u64], will: u8) -> Option<u64> {
    let n = kept.len().min(RETURNS_KEPT);
    if n == 0 {
        return None;
    }
    let mut lived = [0_u64; RETURNS_KEPT];
    lived[..n].copy_from_slice(&kept[kept.len() - n..]);
    let lived = &mut lived[..n];
    lived.sort_unstable();
    let worst = n - 1;
    let middle = worst / 2;
    let bold = usize::from(will.min(100));
    Some(lived[worst - (worst - middle) * bold / 100])
}

/// Its margin for a walk of `walk` (ticks, or tiles) home by a way it
/// lived, or by a `guess`: that walk's share its last returns of the kind
/// overran, its will picking within them (0, the cautious: the worst;
/// 100, the bold: the middle; [`usual`]); none lived, none.
pub(super) fn margin_ticks(mind: &Mind, walk: u64, guess: bool) -> u64 {
    let kept = if guess { &mind.guessed } else { &mind.overruns };
    usual(kept, mind.will).map_or(0, |share| walk.saturating_mul(share) / 1000)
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
    /// The leg under way ends, `left` the walk it expects from there. An
    /// expectation is set only against the walk it was the expectation
    /// of (22 December 2026): a leg that ends with the way home it
    /// believes no shorter than as it set off was no part of its walk
    /// home, neither its time nor what it expected counted (before, its
    /// whole time counted against nothing expected).
    fn stop(&mut self, now: u64, left: u64) {
        if let Some((from, walk)) = self.leg.take()
            && left < walk
        {
            self.walked = self.walked.saturating_add(now.saturating_sub(from));
            self.expected = self.expected.saturating_add(walk - left);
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
    let last = dusk.saturating_sub(walk).max(now);
    Some(Clock {
        at: leave_at(world, rules, (body, mind), from, (now, last, walk)),
        key: place_of(from, place_side(rules)),
        day: today(world),
        rung: false,
        answered: false,
    })
}

/// The tick it means to leave `from` at, `last` the latest its walk home
/// of `walk` ticks ends before its dark (the falling light, 17 December
/// 2026; Charnov 1976: a forager leaves a patch when what the next minute
/// gives falls under what that minute costs): the first minute from `now`
/// at which a minute more gathering there gives less than what it costs,
/// the minute it then arrives home walked rather than rested by its bed,
/// its fear of the falling light and its cold there more than by the fire
/// it believes at its bed ([`super::weigh::dread_tenths`]). Without a fire
/// at its bed, that minute costs it the same walking or resting: `last`.
fn leave_at(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    from: Pos,
    (now, last, walk): (u64, u64, u64),
) -> u64 {
    let (bed_at, warmth) = super::bed::tonight(mind);
    if warmth == 0 || last <= now {
        return last;
    }
    let burn = i64::try_from(mind.effort_j.1 / 1000).unwrap_or(0);
    let rate = super::best_in_sight_kj(world, rules, from, mind)
        .and_then(|kj| i64::try_from(kj).ok())
        .unwrap_or(0);
    let net = (rate - burn).max(0);
    let need = i128::from(super::need_kj_per_day(rules, body).max(1));
    let gain = i128::from(net) * 1000 * 10_000_000_000 / 60 / need;
    let caution = super::weigh::caution_percent(rules, mind.will);
    let dread = super::weigh::dread_tenths(world, rules, body, mind, caution);
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let camp = mind.ways.home;
    let mut t = now;
    while t < last {
        let a = t - now + walk;
        let fear = i128::from(world.dark_fear_ahead(camp, rules, (a, a + per_minute), false))
            - i128::from(world.dark_fear_ahead(bed_at, rules, (a, a + per_minute), true));
        let night = world.night_ticks_ahead(rules, (a, a + per_minute));
        let cold = super::weigh::cold_ticks_tenths(world, rules, night) * i128::from(warmth) / 1000;
        if gain < fear * dread + cold {
            return t;
        }
        t += per_minute;
    }
    last
}

/// It goes to `to` (an activity there, step 3 of the core refound):
/// with no hour set today, or before its hour rang and away from where
/// it reckoned it, it reckons it from there. Its walk home chosen today,
/// a goal leading it, or the walk of its search for its kin, sets none.
pub(super) fn going_to(world: &World, rules: &Content, body: &Body, mind: &mut Mind, to: Pos) {
    let day = today(world);
    // As its turn reads it ([`super::trip_chosen`]): no hour of the outing
    // while a goal leads it or it walks its search for its kin, nor
    // walking home.
    if mind.turned_home(day)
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
/// A return with no walk expected is a share of nothing: not kept (22
/// December 2026; before, its ticks were kept as a share of one tick).
pub(super) fn overran(returns: &mut Vec<u64>, ticks: u64, walk: u64) {
    if walk == 0 {
        return;
    }
    if returns.len() >= RETURNS_KEPT {
        returns.remove(0);
    }
    returns.push(ticks.saturating_mul(1000) / walk);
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
    // The same past for every walk it expects (every objective holds its
    // expectation, 23 December 2026, [`super::expect`]): the overruns of
    // an estimated duration, whatever the walk was for.
    let lived: Vec<u64> = trips
        .lived_overruns_permille
        .iter()
        .map(|&m| u64::from(m))
        .collect();
    mind.expect.kit(&lived);
    let (sum, n) = trips
        .lived_straight_permille
        .iter()
        .fold((0_u64, 0_u64), |(s, n), &m| (s + u64::from(m), n + 1));
    mind.straight_kit = sum.checked_div(n);
}
