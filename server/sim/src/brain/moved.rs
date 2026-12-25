//! The move traced, and its shadow readings (D56 amended, 25 December
//! 2026; the study
//! `content/ai-reserve/review/plan/cerveau/demenagement-etude-2026-12-25.md`,
//! its § A5 and its lot 0; the project lead: « je pense que le problème
//! c'est les lois du déménagement… à étudier, à voir »).
//!
//! **A measure, in shadow.** Nothing here is read by any weighing: a
//! [`MoveRead`] is made only when the vivarium asks
//! ([`super::Brains::trace_moves`]), after the weighing it tells of, from
//! the same minds, and goes out as news. The world is the same with and
//! without it.
//!
//! **The trace** (§ A5): at each nightfall's thought of a move and each
//! hand weighed at a fire, which reading of « home » and of « there » the
//! weighing used ([`HomeRead`], [`ThereRead`]), with its figure, its
//! mouths and the share it saw missing; the food term, the ties, what
//! counts once, the belief (its chance and its draw), the balance.
//!
//! **The shadow readings**, each weighing redone at first order (the
//! hands as they stood; what the rounds would have become is not known):
//!
//! - **(a) one measure** (the study's law 2): a place it has a note of is
//!   read by that note wherever it stands, the groves it knows within
//!   reach with the walk taken off (`groves`, as
//!   `super::fare_detail` sums them), for its home and for elsewhere
//!   alike; only with no note of its home, what it heard at its fire. A
//!   place with neither note nor tale stays as the weighing read it,
//!   counted apart ([`MoveRead::unknown`]): what the truly unknown is
//!   worth is not chosen here.
//! - **(b) food worth what it feeds** (the study's law 1), two variants:
//!   **b1**, a mouth's food counts up to a day of its need; **b2**, up to
//!   what its body can still take a journée as its head knows it
//!   (`super::soi::Soi::takes_a_day`: a day of need and the fat it
//!   lacks, within what its gut passes a journée). In both the walk to
//!   the groves that feed it stays counted past the bound
//!   (`fed_within`). The hands' hours and what could be set aside for a
//!   far moment are not counted: no quantity of the mind gives them for a
//!   place (named in the lot's card).
//! - **(c) the belief at its mean**: its chance instead of its draw
//!   (`super::belief::drawn`).
//!
//! Compositions of this measure, named: the bound of b2 (the fat lacking
//! beside what the gut passes), and the order the groves are taken in to
//! feed a mouth (the best net of its walk first, until the bound is met).

use super::{
    Lived, Mind, Sense, Told, far, grove_side, mouth_share, own_food, own_food_now, place,
    place_centre, place_of, place_side, season_view, worlds,
};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// Which reading of its home's food a weighing used (`stay_share`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeRead {
    /// Its own notes of its home this season.
    Now,
    /// What a mouth got there lately, heard at its fire.
    Heard,
    /// Its own notes of another season.
    Other,
    /// Nothing known: a full day.
    Nothing,
}

/// Which reading of the food of the place weighed a weighing used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThereRead {
    /// Its own notes of the place this season.
    OwnNow,
    /// Its own notes, of another season.
    Own,
    /// A tale alone.
    Tale,
    /// Its own notes and a tale, each at its weight.
    Mixed,
    /// Nothing known of its food: weighed as home's.
    Unknown,
}

/// One side of a weighing (home, or the place weighed) as it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Side {
    /// The figure read, per mille of a day of need: what one gathers
    /// there a journée (what a mouth got, when heard); `None`: unknown.
    pub raw: Option<i64>,
    /// The mouths it counted there.
    pub heads: u64,
    /// Of them, those too young to gather.
    pub young: u64,
    /// The share of the land around it saw missing, per mille.
    pub missing: u64,
    /// What a mouth gets there as the weighing counted it, per mille.
    pub share: i64,
}

/// The readings switched for one shadow balance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switch {
    /// (a) one measure.
    pub one: bool,
    /// (b) food worth what it feeds: 0 off, 1 the bound at a day of need
    /// (b1), 2 the body's own bound (b2).
    pub feeds: u8,
    /// (c) the belief at its mean.
    pub mean: bool,
}

impl Switch {
    /// Every combination, in the order of [`MoveRead::shadow`].
    pub const ALL: [Switch; 12] = [
        Switch::of(false, 0, false),
        Switch::of(false, 0, true),
        Switch::of(false, 1, false),
        Switch::of(false, 1, true),
        Switch::of(false, 2, false),
        Switch::of(false, 2, true),
        Switch::of(true, 0, false),
        Switch::of(true, 0, true),
        Switch::of(true, 1, false),
        Switch::of(true, 1, true),
        Switch::of(true, 2, false),
        Switch::of(true, 2, true),
    ];

    const fn of(one: bool, feeds: u8, mean: bool) -> Switch {
        Switch { one, feeds, mean }
    }
}

/// One weighing of a move, traced, with its shadow readings (the module's
/// text).
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "what the weighing was, each a fact of its own: a trace"
)]
pub struct MoveRead {
    /// Who weighed.
    pub body: BodyId,
    /// Who told the place (itself: its own thought, or its own proposal).
    pub caller: BodyId,
    /// Its home.
    pub home: Pos,
    /// The place weighed.
    pub to: Pos,
    /// Its nightfall's thought of a move, else a hand at a fire.
    pub thought: bool,
    /// Weighed alone at no fire.
    pub alone: bool,
    /// Its hand up for the place (its thought: worth proposing).
    pub joined: bool,
    /// Its balance, per mille of a day of need over its stay.
    pub balance: i64,
    /// How its home's food was read.
    pub home_read: HomeRead,
    /// Its home as read.
    pub here: Side,
    /// How the place's food was read.
    pub there_read: ThereRead,
    /// The place as read.
    pub there: Side,
    /// What the place gives beside its food over home, a journée.
    pub rest: i64,
    /// The food term, a journée: the mouth's share there less at home,
    /// raised by its urgency and its children's care.
    pub food: i64,
    /// Its urgency, per mille (its thinness and its fever).
    pub urgency: i64,
    /// Its ties, a journée.
    pub ties: i64,
    /// The chance its belief holds, per mille.
    pub held: u32,
    /// The share its draw read, per mille.
    pub drawn: u32,
    /// The journées it expects to stay, discounted, in thousandths.
    pub stay: i64,
    /// The place lived, there less here, a journée.
    pub attach: i64,
    /// What counts once (the walk, settling, fears, deaths, what it
    /// leaves), going against staying.
    pub once: i64,
    /// Of it, the walk and settling, unweighed.
    pub cost: i64,
    /// Of it, what it leaves of its own, weighed.
    pub left: i64,
    /// The share of its fat it has left, per cent, as it feels it.
    pub fat: u64,
    /// What its body can still take a journée, per mille of a day of its
    /// need (b2's bound).
    pub takes: i64,
    /// What a mouth would get there and at home with no bound, per mille,
    /// by the weighing's own reading: what a surplus term could at most
    /// bring back.
    pub unbound: (i64, i64),
    /// Under (a), a side with neither note nor tale: left as weighed.
    pub unknown: bool,
    /// Under (a), whether each side's reading changed: home, the place.
    pub reread: (bool, bool),
    /// Its balance under each combination of the readings
    /// ([`Switch::ALL`]); the first is the weighing's own.
    pub shadow: [i64; 12],
    /// The tick.
    pub at: u64,
}

/// What a weighing hands the trace: its frame, its ties, what it believed
/// of the place (and the tale as it was told, from another), how sure and
/// its draw.
pub(super) struct Weighing<'a> {
    pub(super) frame: &'a place::Frame,
    pub(super) ties: &'a worlds::Ties,
    pub(super) told: Told,
    /// The tale's own figure and whether its own notes stood beside it,
    /// when another told the place.
    pub(super) tale: Option<(Option<i64>, bool)>,
    pub(super) sure: u32,
    pub(super) drawn: u32,
    pub(super) balance: i64,
    pub(super) joined: bool,
}

/// The groves `mind`'s notes know within reach of the note of `at` (its
/// place, else its grove), each as what it gives a journée less its walk
/// there and back, and that walk, the best first ([`super::fare_detail`]'s
/// food, grove by grove); and whether that note gathered nothing in its
/// own square. This season's notes, else (`any`) every season's. `None`:
/// no note of `at`.
fn groves(rules: &Content, mind: &Mind, at: Pos, any: bool) -> Option<(Vec<(u64, u64)>, bool)> {
    let sides = (place_side(rules), grove_side(rules));
    let notes = mind.known(rules);
    let walk = mind.walk(rules);
    let food = Sense::Food as usize;
    [
        (place_of(at, sides.0), false),
        (place_of(at, sides.1), true),
    ]
    .into_iter()
    .find_map(|(key, grove)| {
        let has = |v: &[Lived]| v.iter().any(|l| l.place == key && l.grove == grove);
        let mut view = season_view(&notes, Some(mind.season));
        if !has(&view) && any {
            view = season_view(&notes, None);
        }
        let l = *view.iter().find(|l| l.place == key && l.grove == grove)?;
        let centre = |n: &Lived| place_centre(n.place, if n.grove { sides.1 } else { sides.0 });
        let here = centre(&l);
        let mut got: Vec<(u64, u64)> = view
            .iter()
            .filter(|n| n.gains[food] > 0)
            .filter_map(|n| {
                let tiles = u64::try_from(far(here, centre(n)).isqrt()).unwrap_or(u64::MAX);
                let cost = walk.round_trip(tiles);
                n.per_day(n.gains[food])
                    .checked_sub(cost)
                    .filter(|&v| v > 0)
                    .map(|v| (v, cost))
            })
            .collect();
        got.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        Some((got, l.gains[food] == 0))
    })
}

/// The sum a list of groves gives, their walks taken off.
fn net(list: &[(u64, u64)]) -> i64 {
    i64::try_from(list.iter().map(|g| g.0).sum::<u64>()).unwrap_or(i64::MAX)
}

/// How a side's food is known to a shadow reading.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Known {
    /// Grove by grove, by its own notes.
    Groves(Vec<(u64, u64)>),
    /// One figure of what one gathers there (a tale, or notes mixed).
    Figure(i64),
    /// What a mouth got there, heard.
    Mouth(i64),
    /// Nothing.
    Nothing,
}

/// What `returns` a journée feed a mouth among `heads` (`young` of them
/// gathering nothing), less the share seen `missing`, with no bound
/// ([`super::mouth_share`] before its ceiling).
fn fed(returns: i64, (heads, young): (u64, u64), missing: u64) -> i64 {
    let heads = heads.max(1);
    let gatherers = heads - young.min(heads - 1);
    let fed =
        returns.max(0) * i64::try_from(gatherers).unwrap_or(1) / i64::try_from(heads).unwrap_or(1);
    fed * i64::try_from(1000 - missing.min(1000)).unwrap_or(0) / 1000
}

/// What a mouth is fed of `list` up to `bound`, the walk to the groves
/// that feed it taken off: the groves in their order (the best net of
/// its walk first) until the bound is met, the last one for the part it
/// needs. Under the bound, the list's net, as the weighing counts it.
fn fed_within(list: &[(u64, u64)], mouths: (u64, u64), missing: u64, bound: i64) -> i64 {
    let (mut got, mut walked) = (0_i64, 0_i64);
    for &(v, cost) in list {
        let part = |x: u64| fed(i64::try_from(x).unwrap_or(i64::MAX), mouths, missing);
        let (gross, walk) = (part(v.saturating_add(cost)), part(cost));
        if got + gross <= bound {
            got += gross;
            walked += walk;
        } else {
            let need = (bound - got).max(0);
            walked += walk * need / gross.max(1);
            got = bound;
            break;
        }
    }
    got - walked
}

/// What a mouth gets of a side known as `known`, under the bound `feeds`
/// (`None`: as the weighing counts it, [`super::mouth_share`]).
fn share(known: &Known, mouths: (u64, u64), missing: u64, feeds: Option<i64>) -> Option<i64> {
    Some(match (known, feeds) {
        (Known::Nothing, _) => return None,
        (Known::Groves(list), None) => mouth_share(net(list), mouths, missing),
        (Known::Figure(f), None) => mouth_share(*f, mouths, missing),
        (Known::Mouth(m), None) => *m,
        (Known::Groves(list), Some(bound)) => fed_within(list, mouths, missing, bound),
        (Known::Figure(f), Some(bound)) => fed(*f, mouths, missing).min(bound),
        (Known::Mouth(m), Some(bound)) => (*m).min(bound),
    })
}

/// The weighing `w` of `body` for the place `to` told by `caller`,
/// traced, with its shadow readings (the module's text).
#[allow(
    clippy::too_many_lines,
    reason = "one weighing read again in order: home, the place, each shadow reading, the trace"
)]
pub(super) fn read(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    (caller, to): (BodyId, Pos),
    w: &Weighing<'_>,
) -> MoveRead {
    let home = mind.ways.home;
    let (ties, frame) = (w.ties, w.frame);
    let mouths_home = (ties.heads_home, ties.young_home);
    let mouths = (ties.heads, ties.young);
    let missing_home = super::missing_near(rules, mind, home);
    let missing = super::missing_near(rules, mind, to);
    // Home as the weighing read it ([`super::stay_share`]).
    let now = own_food_now(rules, mind, home);
    let heard = match mind.home_share {
        (sum, weight, at) if weight > 0 && at == home => i64::try_from(sum / weight).ok(),
        _ => None,
    };
    let other = own_food(rules, mind, home);
    let (home_read, home_raw) = match (now, heard, other) {
        (Some(f), ..) => (HomeRead::Now, Some(f)),
        (None, Some(h), _) => (HomeRead::Heard, Some(h)),
        (None, None, Some(f)) => (HomeRead::Other, Some(f)),
        (None, None, None) => (HomeRead::Nothing, None),
    };
    let stay = super::stay_share(rules, mind, mouths_home);
    // The place as the weighing read it ([`super::place_delta`]).
    let own_now = own_food_now(rules, mind, to).is_some();
    let there_read = match (w.told.holds, w.tale) {
        (None, _) => ThereRead::Unknown,
        (Some(_), None) if own_now => ThereRead::OwnNow,
        (Some(_), None) => ThereRead::Own,
        (Some(_), Some((tale, own))) if own && (own_now || tale.is_none()) => ThereRead::Mixed,
        (Some(_), Some(_)) => ThereRead::Tale,
    };
    let there = w
        .told
        .holds
        .map_or(stay, |holds| mouth_share(holds, mouths, missing));
    // Each side as a shadow reading knows it. As weighed: grove by grove
    // when its own notes give the very figure the weighing read, else the
    // figure.
    let listed = |at: Pos, figure: i64| {
        [false, true]
            .into_iter()
            .filter_map(|any| groves(rules, mind, at, any))
            .map(|g| g.0)
            .find(|list| net(list) == figure)
            .map_or(Known::Figure(figure), Known::Groves)
    };
    let home_as = match (home_read, home_raw) {
        (HomeRead::Heard, Some(h)) => Known::Mouth(h),
        (HomeRead::Now | HomeRead::Other, Some(f)) => listed(home, f),
        // Nothing known: the weighing counts a full day.
        _ => Known::Mouth(1000),
    };
    let there_as = match (w.told.holds, w.tale) {
        (None, _) => Known::Nothing,
        (Some(f), None) => listed(to, f),
        (Some(f), Some(_)) => Known::Figure(f),
    };
    // (a) one measure: its note of the place, wherever it stands; for its
    // home, with no note, what it heard; for the place, what was told.
    let noted = |at: Pos| groves(rules, mind, at, true).map(|g| Known::Groves(g.0));
    let home_one = noted(home)
        .or(heard.map(Known::Mouth))
        .unwrap_or(Known::Nothing);
    let there_one = match &there_as {
        Known::Nothing => noted(to).unwrap_or(Known::Nothing),
        known => known.clone(),
    };
    let unknown = home_one == Known::Nothing || there_one == Known::Nothing;
    let reread = (
        !unknown && home_one != home_as,
        !unknown && there_one != there_as,
    );
    let urgency = super::urgency(world, rules, (body.id(), &mind.soi));
    let care = i64::try_from(ties.care_going).unwrap_or(0);
    let takes = mind.soi.takes_a_day(rules, body);
    let held = frame.ties(ties.per_day);
    let balance_of = |s: Switch| {
        let feeds = match s.feeds {
            0 => None,
            1 => Some(1000),
            _ => Some(takes),
        };
        let (h, t) = if s.one && !unknown {
            (&home_one, &there_one)
        } else {
            (&home_as, &there_as)
        };
        let stays = share(h, mouths_home, missing_home, feeds).unwrap_or(1000);
        let d = share(t, mouths, missing, feeds).map_or(0, |there| there - stays);
        let gain = w.told.rest + d * (1000 + urgency) / 1000 + d * care / 1000;
        let read = if s.mean { w.sure } else { w.drawn };
        frame
            .worth(gain * i64::from(read) / 1000)
            .saturating_add(held)
    };
    let mut shadow = [0; 12];
    for (out, s) in shadow.iter_mut().zip(Switch::ALL) {
        *out = balance_of(s);
    }
    let d = there - stay;
    MoveRead {
        body: body.id(),
        caller,
        home,
        to,
        thought: false,
        alone: false,
        joined: w.joined,
        balance: w.balance,
        home_read,
        here: Side {
            raw: home_raw,
            heads: mouths_home.0,
            young: mouths_home.1,
            missing: missing_home,
            share: stay,
        },
        there_read,
        there: Side {
            raw: w.told.holds,
            heads: mouths.0,
            young: mouths.1,
            missing,
            share: there,
        },
        rest: w.told.rest,
        food: d * (1000 + urgency) / 1000 + d * care / 1000,
        urgency,
        ties: ties.per_day,
        held: w.sure,
        drawn: w.drawn,
        stay: frame.stay(),
        attach: frame.attach,
        once: frame.once,
        cost: frame.cost,
        left: frame.left,
        fat: mind.soi.fat_left_percent(rules, body),
        takes,
        unbound: (
            share(&there_as, mouths, missing, Some(i64::MAX)).unwrap_or(0),
            share(&home_as, mouths_home, missing_home, Some(i64::MAX)).unwrap_or(1000),
        ),
        unknown,
        reread,
        shadow,
        at: world.tick().0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edges a run cannot show apart: under its bound a mouth's food
    /// is the groves' net, as the weighing counts it; past it, the bound
    /// less the walk to the groves that feed it, the best first; a figure
    /// with no groves stops at the bound.
    #[test]
    fn food_counts_to_the_bound_and_the_walk_stays_counted() {
        let one = (1, 0);
        // Two groves: 3,000 net at a walk of 100, 800 net at a walk of 400.
        let list = [(3000, 100), (800, 400)];
        // No bound in reach: the net of both.
        assert_eq!(fed_within(&list, one, 0, 100_000), 3800);
        // A day of need: the first grove feeds it, a third of its walk.
        assert_eq!(fed_within(&list, one, 0, 1000), 1000 - 100 * 1000 / 3100);
        // Two days and a half: still the first grove alone.
        assert_eq!(fed_within(&list, one, 0, 2500), 2500 - 100 * 2500 / 3100);
        // Past the first: the second for the part it needs.
        assert_eq!(
            fed_within(&list, one, 0, 3400),
            3400 - 100 - 400 * 300 / 1200
        );
        // Two mouths, one too young to gather: each gets half.
        assert_eq!(fed_within(&list, (2, 1), 0, 100_000), 1500 + 400);
        assert_eq!(fed(3000, (2, 1), 500), 750);
        assert_eq!(share(&Known::Figure(3000), one, 0, Some(1000)), Some(1000));
        assert_eq!(share(&Known::Mouth(400), one, 0, Some(1000)), Some(400));
        assert_eq!(share(&Known::Nothing, one, 0, None), None);
    }

    #[test]
    fn the_twelve_readings_are_each_switch_once_and_the_first_is_the_weighings_own() {
        let all = Switch::ALL;
        assert_eq!(
            all[0],
            Switch {
                one: false,
                feeds: 0,
                mean: false
            }
        );
        for (i, a) in all.iter().enumerate() {
            assert!(all.iter().skip(i + 1).all(|b| a != b));
        }
        assert!(all[11].one && all[11].feeds == 2 && all[11].mean);
    }
}
