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

use super::shadow::Kind;
use super::{
    Lived, Mind, Sense, Told, asks, dwell, far, grove_side, mouth_share, own_food, own_food_now,
    place, place_centre, place_of, place_side, season_view, today_u32, worlds,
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
    /// The place read one way, in shadow ([`PlaceRead`]).
    pub place: PlaceRead,
    /// Those who hold its home with it and the time without them, in
    /// shadow ([`HearthRead`]).
    pub hearth: HearthRead,
    /// The tick.
    pub at: u64,
}

/// A move read with the time without one's own (the hearth, step 1, 26
/// December 2026; the model
/// `content/ai-reserve/review/plan/cerveau/modele-le-foyer-est-le-groupe-2026-12-26.md`,
/// its laws 1, 2 and 4). **In shadow, and a trial: no law validated, read
/// by nothing.** Those it believes hold its home with it
/// (`super::whose::holders`: whoever it saw sleep there), each as the
/// weighing counted it: coming (with it in both worlds, or living at the
/// place weighed: a word said, a hand up, one it carries), within the
/// voice and not coming, or not there. And its ties counted over the time
/// without those who do not come instead of over its stay: no move
/// carries its return, so that time has no end, and is made finite by no
/// bound (`super::place::without_end`: what is lost fades as a memory
/// ages, times its patience). The ties a journée are the weighing's own,
/// all of them at once, gained or lost (those who come weigh nothing in
/// them already): a composition of this measure, named.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HearthRead {
    /// Its patience: the journées ahead at which a journée is worth half.
    pub patience: u64,
    /// The journées without those who do not come, as it counts them
    /// now, in thousandths; `None`: no finite sum (no patience to
    /// discount by).
    pub without: Option<i64>,
    /// Its balance with its ties counted over that time.
    pub balance: Option<i64>,
    /// Of those who hold its home with it: who comes.
    pub came: Vec<BodyId>,
    /// Who was within the voice and does not come.
    pub near: Vec<BodyId>,
    /// Who was not there.
    pub away: Vec<BodyId>,
}

/// The readings of a place one way, in their order in
/// [`PlaceRead::balance`]: what a journée asks of food, a day of need for
/// each mouth (`r5`: the food cap R5, PROVISIONAL, the lot 2 of the place
/// removes it) or what its body takes a journée by its own law (`body`,
/// `super::soi::Soi::takes_a_day`); and what a need unknown from a point
/// is worth, nothing counted (`a`) or what the places it lived at give on
/// average by the same reading (`b`: the land unseen believed as the land
/// known).
pub const PLACE_READS: [&str; 4] = ["r5+a", "r5+b", "body+a", "body+b"];

/// A need as a point answers it in the reading (`super::dwell::Got`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Spot {
    /// The share answered, per mille.
    pub served: u64,
    /// What it costs a journée, per mille of a day of need.
    pub cost: i64,
    /// The minutes it takes a journée.
    pub minutes: u64,
    /// Whether a spot it knows answers it for less than it is worth.
    pub known: bool,
}

/// What the places it lived at give of a need on average: its share
/// served, per mille, and its cost; `None` when none answers it.
pub type Prior = Option<(u64, i64)>;

/// One need of the daily weighing's set in the reading of a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeedRead {
    /// The objective's name (`super::shadow::Kind::name`).
    pub kind: &'static str,
    /// What it is worth answered whole, per mille of a day of need.
    pub worth: i64,
    /// From its home, from the place.
    pub home: Spot,
    /// From the place weighed.
    pub to: Spot,
    /// What the places it lived at give of it on average, by the mouths
    /// of its home and by those of the place: its share served and its
    /// cost; `None` when none of them answers it.
    pub prior: (Prior, Prior),
    /// Unknown from the place by its own memory, a tale's figure stood
    /// for it: what a mouth gets by the tale, per mille.
    pub tale: Option<i64>,
    /// Unknown by its notebook, the tracts would make it known: from its
    /// home, from the place (a count; `r5` only).
    pub beside: (bool, bool),
}

/// A place read one way beside a weighing (the lot 1 of the place, step
/// 1, 25 December 2026; `super::dwell`): in shadow, read by nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlaceRead {
    /// The weighing's balance under each reading ([`PLACE_READS`]).
    pub balance: [i64; 4],
    /// What a journée from its home brings under each, per mille of a day
    /// of need; and from the place.
    pub home: [i64; 4],
    /// From the place weighed.
    pub to: [i64; 4],
    /// The needs read, at `r5` and at `body`.
    pub needs: [Vec<NeedRead>; 2],
    /// The places it lived at, which `b` averages over.
    pub lived: u8,
    /// The places of its notebook that answer a gathering now, and those
    /// whose grove's floor is longer than a visit (`asks::floored`).
    pub spots: (u16, u16),
    /// What it really did (a measure, 25 December 2026): the journée
    /// before's minutes gathering, minutes walking (every walk), food
    /// eaten and food gathered (per mille of a day of its need; the
    /// gathered `u64::MAX` when it kept no such day), then this journée's
    /// minutes gathering and walking so far.
    pub before: [u64; 6],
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
    /// Those within the voice and where each lives in its two worlds, as
    /// the weighing counted them; `None`: a thought, said to nobody.
    pub(super) fire: Option<Fire<'a>>,
}

/// Those within a voice, and where each lives in the two worlds weighed.
pub(super) type Fire<'a> = (&'a [BodyId], &'a dyn Fn(BodyId) -> Option<worlds::Lives>);

/// [`HearthRead`] of a weighing.
fn hearth_read(
    world: &World,
    rules: &Content,
    mind: &Mind,
    to: Pos,
    w: &Weighing<'_>,
) -> HearthRead {
    let season = super::season_days(world).max(1);
    let patience = mind.half_days(rules, season);
    let without = place::without_end(patience, u64::from(season));
    let per_day = w.ties.per_day;
    let balance = without.map(|t| {
        (w.balance - w.frame.ties(per_day)).saturating_add(per_day.saturating_mul(t) / 1000)
    });
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let mut read = HearthRead {
        patience,
        without,
        balance,
        ..HearthRead::default()
    };
    for who in super::whose::holders(rules, mind, (today_u32(world), season), mind.ways.home) {
        let (present, lives) = match w.fire {
            Some((present, lives)) => (present.contains(&who), lives(who)),
            None => (false, None),
        };
        let comes = match lives {
            Some(worlds::Lives::With) => true,
            Some(worlds::Lives::At(q)) => super::within(q, to, chain),
            None => false,
        };
        if comes {
            read.came.push(who);
        } else if present {
            read.near.push(who);
        } else {
            read.away.push(who);
        }
    }
    read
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

/// The place `to` read one way beside the weighing `w` ([`PlaceRead`]):
/// every need of the daily weighing's set answered from a spot its memory
/// keeps ([`asks::asked`]), from its home and from the place alike
/// ([`dwell::read`]); a need its own memory does not know from the place,
/// by the tale's figure when another told one (food alone is told today);
/// else unknown. The food's share served is raised by its urgency and its
/// children's care as the weighing raises it (`raise`, per mille); the
/// belief's draw and the frame are the weighing's own.
#[allow(
    clippy::too_many_lines,
    reason = "one place read in order: what is asked, each side, the unknown, the balances"
)]
fn place_read(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    to: Pos,
    w: &Weighing<'_>,
    (raise, takes): (i64, i64),
) -> PlaceRead {
    let home = mind.ways.home;
    let ties = w.ties;
    let sides = (place_side(rules), grove_side(rules));
    let walk = |a: Pos, b: Pos| asks::walk(world, rules, mind, (a, b));
    let ground = dwell::Ground {
        walk: &walk,
        light: asks::light(world, rules),
    };
    let mut lived: Vec<Pos> = mind
        .lived
        .iter()
        .filter(|l| !l.grove && l.lived() > 0)
        .map(|l| l.stand.unwrap_or_else(|| place_centre(l.place, sides.0)))
        .collect();
    lived.sort_unstable_by_key(|p| (p.y, p.x));
    lived.dedup_by_key(|p| place_of(*p, sides.0));
    let beside = mind.tracts.holding();
    let today = today_u32(world);
    let spot = |g: &dwell::Got| Spot {
        served: g.served,
        cost: g.cost,
        minutes: g.minutes,
        known: g.known,
    };
    let mut out = PlaceRead {
        lived: u8::try_from(lived.len()).unwrap_or(u8::MAX),
        spots: asks::floored(rules, (body, mind), today),
        before: {
            let per_day = world.calendar().ticks_per_day().max(1);
            let need = super::need_kj_per_day(rules, body).max(1);
            let e = &mind.effort;
            let walk = |tiles: u64| mind.walk_milliminutes(tiles) / 1000;
            [
                e.last.1 * 1440 / per_day,
                walk(e.last.0),
                e.last.2 * 1000 / need,
                mind.yesterday
                    .filter(|y| u64::from(y.day) + 1 == u64::from(today))
                    .map_or(u64::MAX, |y| y.gathered),
                e.gather_ticks * 1440 / per_day,
                walk(e.tiles),
            ]
        },
        ..PlaceRead::default()
    };
    for (c, want) in [1000, u64::try_from(takes).unwrap_or(0)]
        .into_iter()
        .enumerate()
    {
        let mouths = [(ties.heads_home, ties.young_home), (ties.heads, ties.young)];
        // What is asked at each side, its mouths its own; and the same
        // with the tracts' places beside the notebook's (a count).
        let asked = mouths.map(|m| asks::asked(rules, (body, mind), (want, m), (&[], today)));
        let wide = mouths.map(|m| asks::asked(rules, (body, mind), (want, m), (&beside, today)));
        let bare = |list: &[(Kind, dwell::Asked)]| -> Vec<dwell::Asked> {
            list.iter().map(|a| a.1.clone()).collect()
        };
        let at = [home, to];
        let got = [0, 1].map(|i| dwell::read(at[i], &bare(&asked[i]), &ground));
        let seen = [0, 1].map(|i| dwell::read(at[i], &bare(&wide[i]), &ground));
        // The places it lived at, read the same way: what `b` believes of
        // a need unknown from a point.
        let prior = [0, 1].map(|i| {
            let reads: Vec<Vec<dwell::Got>> = lived
                .iter()
                .map(|&p| dwell::read(p, &bare(&asked[i]), &ground))
                .collect();
            (0..asked[i].len())
                .map(|n| {
                    let known: Vec<&dwell::Got> =
                        reads.iter().map(|r| &r[n]).filter(|g| g.known).collect();
                    let count = u64::try_from(known.len()).unwrap_or(0);
                    (count > 0).then(|| {
                        (
                            known.iter().map(|g| g.served).sum::<u64>() / count,
                            known.iter().map(|g| g.cost).sum::<i64>()
                                / i64::try_from(count).unwrap_or(1),
                        )
                    })
                })
                .collect::<Vec<_>>()
        });
        let mut needs = Vec::new();
        let mut gain = [0_i64; 2];
        let mut value = [[0_i64; 2]; 2];
        for (n, (kind, a)) in asked[1].iter().enumerate() {
            let food = kind.need() == Some(1);
            // A tale's figure of the food there, when its own memory
            // knows none from the place: what a mouth gets by it, up to
            // what it wants.
            let tale = (food && !got[1][n].known)
                .then(|| w.tale.and_then(|t| t.0))
                .flatten()
                .map(|f| fed(f, mouths[1], 0).min(a.worth));
            for (u, _) in ["a", "b"].iter().enumerate() {
                let side = |i: usize| {
                    let g = &got[i][n];
                    match (g.known, tale.filter(|_| i == 1), prior[i][n]) {
                        (true, ..) => (
                            a.worth * i64::try_from(g.served).unwrap_or(0) / 1000,
                            g.cost,
                        ),
                        (false, Some(t), _) => (t, 0),
                        (false, None, Some((served, cost))) if u == 1 => {
                            (a.worth * i64::try_from(served).unwrap_or(0) / 1000, cost)
                        }
                        (false, None, _) => (0, 0),
                    }
                };
                let (here, there) = (side(0), side(1));
                let d = there.0 - here.0;
                gain[u] += if food { d * raise / 1000 } else { d } - (there.1 - here.1);
                value[u][0] += here.0 - here.1;
                value[u][1] += there.0 - there.1;
            }
            needs.push(NeedRead {
                kind: kind.name(),
                worth: a.worth,
                home: spot(&got[0][n]),
                to: spot(&got[1][n]),
                prior: (prior[0][n], prior[1][n]),
                tale,
                beside: (
                    !got[0][n].known && seen[0][n].known,
                    !got[1][n].known && seen[1][n].known,
                ),
            });
        }
        for u in 0..2 {
            out.balance[c * 2 + u] = w
                .frame
                .worth(gain[u] * i64::from(w.drawn) / 1000)
                .saturating_add(w.frame.ties(ties.per_day));
            out.home[c * 2 + u] = value[u][0];
            out.to[c * 2 + u] = value[u][1];
        }
        out.needs[c] = needs;
    }
    out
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
        place: place_read(
            world,
            rules,
            (body, mind),
            to,
            w,
            (1000 + urgency + care, takes),
        ),
        hearth: hearth_read(world, rules, mind, to, w),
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

    /// The guard of the shadow (the hearth, step 1): no weighing reads who
    /// holds a home nor the time without them; they are named by this
    /// trace alone, beside where each is written.
    #[test]
    fn no_weighing_reads_who_holds_a_home_nor_the_time_without_them() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![dir.join("brain.rs")];
        files.extend(
            std::fs::read_dir(dir.join("brain"))
                .expect("the brain's sources")
                .map(|e| e.expect("a file").path()),
        );
        assert!(files.len() > 60, "{}", files.len());
        let words = [
            ["without", "end"].join("_"),
            ["Hearth", "Read"].join(""),
            ["hearth", "read"].join("_"),
            ["whose", "holders"].join("::"),
        ];
        for path in files {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let text = std::fs::read_to_string(&path).expect("a source");
            let whole = text.split("#[cfg(test)]").next().expect("the module");
            let allowed = |word: &str| match name.as_str() {
                "moved.rs" => true,
                // Where the time is written, and read by nothing there.
                "place.rs" => word == words[0] && whole.matches(word).count() == 1,
                _ => false,
            };
            for word in &words {
                assert!(
                    !whole.contains(word.as_str()) || allowed(word),
                    "{name} reads {word}"
                );
            }
        }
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
