//! Where one lies (D70, step b of the campement; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-campement-2026-12-02.md`
//! § b): the spot as a thing held with its count (D66).
//!
//! The world holds the laws: a body does not lie on a tile where another
//! lies, and a sleeper near one who lies down or gets up may wake
//! (`World::lying_on`, `World::stir`). The mind holds nothing written
//! about distance: no 4 to 8 m, no hut of a family, no child by its
//! parents. It lies within its home's reach (the spot it lay on last),
//! as near as it finds room to the fire where it sits in the evening and
//! lays its food (the walk is what a spot costs, the study's § b.3); what
//! followed its nights moves it:
//!
//! - **A bit farther**: woken by one who lay down or got up `d` tiles
//!   from it, it keeps from then on a room of `d + 1` tiles around itself
//!   when it lies down ("doing otherwise" after a bad night, D66). Its
//!   count: nights it kept its room (done) or could not (not done),
//!   followed by a good night or a bad one (woken, or a cold dawn).
//! - **Away from one seen sick**: falling ill within the content's window
//!   of nights lain `d` tiles from one it saw sick, it keeps `d + 1`
//!   tiles from those it sees sick. Its count: nights by a sick one seen,
//!   lain away or not, followed by its illness or not.
//! - **Nearer the fire**: a cold dawn after a night with a flame in its
//!   sight that it did not lie towards, it lies as near the flames as it
//!   finds room. Its count: nights with a flame seen, lain towards it or
//!   not, followed by a cold dawn or not.
//!
//! - **By its own, in the night's alarm** (amended 3 December 2026, the
//!   project lead: « les familles, ça vit et dort ensemble », by causes
//!   in one mind): its alarm whole (the dark among it, D69), a body seeks
//!   the ones it is bound to (Bowlby 1969: the attachment system's set
//!   goal is nearness, strongest at night; Hazan and Shaver 1987: the
//!   mate as an attachment figure; the caregiving system answers the
//!   young's alarm): its spouse, its person by its count (who fed it
//!   most), the ones it fed lately. The nearest of them it sees lying is
//!   where it seeks its spot, before the flames and its fire. No distance
//!   is written: the nearest free tile to them.
//! - **Its own wake it, unheld**: its room is kept from the others, not
//!   from its own, and a waking by one of its own is not held against
//!   the night (Pankhurst and Horne 1994: partners' movements in one bed
//!   are coupled, yet the nights together are the ones they rate better;
//!   Mosko et al. 1997: a mother and her infant sleeping side by side wake
//!   together). The room was learnt from the others' wakings.
//! - **By its spouse, felt** (amended 4 December 2026, the project lead:
//!   no whisper, an innate drive and a count): its innate pair bond
//!   (`Mind::bond`, drawn skewed at birth; Hazan and Shaver 1987, Fisher
//!   1998, Young and Wang 2004) makes a night apart from its spouse felt
//!   as missing the partner's presence on that share of its nights
//!   (Diamond, Hicks and Otter-Henderson 2008). Missing it, its spouse
//!   is one of its own every night (the nearest of its own lying is
//!   sought, no one of them first). Its count: nights lain by it
//!   (side by side, the felt reach) or not, felt good (nothing woke it,
//!   its own neither; no cold; not missed) or bad; by a spouse seen sick,
//!   judged by the cough caught within the window. A spouse who wakes it,
//!   a bond weak enough, a sick spouse make it fall, couple by couple.
//!
//! Each falls as D66's deeds do: both sides counted `each_side` times,
//! the difference shown by the count's size, and doing it worse. Its cost
//! (a walk of a few metres) is counted as nothing, said. The dirty ground
//! at one's feet waits for a finer fouling than the 16 m square (D49): no
//! lever reads it. A newborn takes its mother's ways of lying and her
//! counts at `heard_percent` (tradition), then counts its own.

use std::collections::BTreeSet;

use super::causes::Tally;
use super::{Decision, HOME_TILES, Mind, Why, sight_at, within};
use crate::content::Content;
use crate::map::Pos;
use crate::{BodyId, Intention, World};

/// Tally cells (D66's order).
const DONE_GOOD: usize = 0;
const DONE_BAD: usize = 1;
const NOT_GOOD: usize = 2;
const NOT_BAD: usize = 3;

/// How far, in tiles, a body lying away from home looks for a free tile
/// next to it when its own is taken.
const OUT_TILES: i32 = 2;

/// A night as the body lay down (what it did, for the count).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "what one night was, each a yes or no of the count"
)]
pub(super) struct Lay {
    /// It held a room (its count of lying farther runs).
    room_on: bool,
    /// Nobody lay within its room when it lay down.
    kept: bool,
    /// The nearest one it saw sick, in tiles, if any in its sight.
    sick_tiles: Option<u8>,
    /// It lay at least its keeping-away from them.
    away: bool,
    /// A flame was in its sight.
    glow: bool,
    /// It lay towards the flames.
    toward: bool,
    /// Its spouse showed signs of an illness as it lay down, in its sight.
    mate_sick: bool,
}

/// Its spouse at dawn (D70, amended 4 December 2026): lying within the
/// felt reach of it (`by`), or apart and missed (`missed`, at the chance
/// of its innate bond).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Mate {
    pub(super) by: bool,
    pub(super) missed: bool,
}

/// A night lain near one seen sick, judged when an illness shows or when
/// its window passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending {
    day: u32,
    tiles: u8,
    away: bool,
}

/// Where a mind lies, and the counts of its spot (D70).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "its levers and what its night was, each a yes or no"
)]
pub(super) struct Bed {
    /// The room it keeps around itself when it lies down, in tiles (no
    /// other sleeper nearer); 0, none.
    pub(super) room: u8,
    /// How far it keeps from one it sees sick, in tiles; 0, it does not.
    pub(super) shun: u8,
    /// It lies towards the flames it sees.
    pub(super) warms: bool,
    /// It lies by its spouse when it sees it lying (D70, amended 4
    /// December 2026).
    pub(super) mate: bool,
    /// The count of keeping its room.
    pub(super) apart: Tally,
    /// The count of keeping away from the sick seen.
    pub(super) sick: Tally,
    /// The count of lying towards the flames.
    pub(super) warm: Tally,
    /// The count of the nights by its spouse: lain by it or not, felt
    /// good or bad.
    pub(super) together: Tally,
    /// Tonight, as it lay down.
    tonight: Option<Lay>,
    /// The nearest who woke it tonight, in tiles.
    woken: Option<u32>,
    /// The nights lain near one seen sick, not judged yet.
    pending: Vec<Pending>,
    /// The nights lain by its spouse seen sick, not judged yet: the
    /// journée, and whether the night was felt good.
    mate_pending: Vec<(u32, bool)>,
    /// Anybody woke it tonight, its own too.
    stirred: bool,
    /// Tonight, the ones it is bound to (its spouse, its person, the
    /// ones it fed lately), sought in the night's alarm.
    own: Vec<BodyId>,
    /// It showed an illness at the last dawn.
    was_sick: bool,
    /// What it saw tonight (9 December 2026): each one it saw lying or
    /// sick, where it saw it. The ones lying do not move in the night: its
    /// own and the sick are read from what it saw, not from the metre it
    /// sees in the dark. One seen again is seen where it is now; forgotten
    /// at dawn.
    saw: Vec<Saw>,
    /// The spot it chose tonight, whether its levers were kept there when
    /// it chose it, and what it sought it by (its own lying, its carer
    /// seen, the flames, its fire): kept until something new seen says
    /// otherwise; forgotten at dawn.
    spot: Option<(Pos, bool, Pos)>,
    /// Tonight's bed is a goal it holds (B, 15 December 2026): its
    /// evening's plan chose to sleep there, or it chose its spot there;
    /// lying elsewhere loses what it expects of it, at its aversion to a
    /// loss ([`super::weigh::plans`]). Forgotten at dawn.
    pub(super) held: bool,
    /// Tonight's bed as an idea (B, 15 December 2026): the place it chose
    /// to lie at for its reasons ([`choose_tonight`]), before it chose its
    /// spot there; forgotten at dawn.
    pub(super) idea: Option<Pos>,
}

/// One it saw tonight, lying or sick, and where (9 December 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Saw {
    who: BodyId,
    at: Pos,
    lying: bool,
    sick: bool,
}

/// Tonight's bed and the warmth it believes there (B, 15 December 2026):
/// one idea read by the weighing, the evening's plans and the lying down.
/// The spot it chose there tonight ([`place`]), else the place it chose
/// for its reasons ([`choose_tonight`]), else its bed by the fire it
/// believes alive nearest its home ([`super::fire::camp_bed`]); warmed as
/// it believes by the fires it knows ([`super::fire::warmth_at`]). Before,
/// the weighing read that camp bed while [`place`] laid it by the flames
/// it saw or by its own, a few metres off: two beds for one night, and a
/// drink or a meal « on the way » to the one it was not going to.
pub(super) fn tonight(mind: &Mind) -> (Pos, u32) {
    let camp = super::fire::camp_bed(mind);
    let at = mind.bed.idea.unwrap_or(camp.0);
    let spot = mind
        .bed
        .spot
        .map(|(s, ..)| s)
        .filter(|&s| within(s, at, HOME_TILES));
    match (spot, mind.bed.idea) {
        (Some(s), _) => (s, super::fire::warmth_at(mind, s)),
        (None, Some(i)) => (i, super::fire::warmth_at(mind, i)),
        (None, None) => camp,
    }
}

/// Tonight's bed chosen for its reasons and held (B, 15 December 2026;
/// the project lead: « Si je suis à 60 mètres de mon conjoint, je rejoins
/// mon conjoint, je dors avec »): among its camp bed, its home, and where
/// it sees its figure and the children of its own it cares for (E1 and E2
/// of the cell) within its campement's reach (`camps.chain_tiles` of its
/// camp bed or its home, D64), the
/// place whose night is worth most: the night's cold the fires it knows
/// spare it there ([`super::fire::warmth_at`], priced as D66 prices the
/// cold felt, [`super::weigh::night_cold_ahead`]), and the company and
/// family it would lack lying there (D61's weights,
/// [`super::worth::night_ties`] of [`super::worth::night_here`]). The
/// place it holds is left only for one better by more than what it
/// expects of it over its home, at its aversion to a loss
/// (`moving.loss_percent`, Tversky and Kahneman 1992), as the weighing
/// by sequences holds a goal. Its spot is then sought there ([`place`]).
pub(super) fn choose_tonight(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
) {
    let Some(body) = world.body(id) else {
        return;
    };
    let cold = super::weigh::night_cold_ahead(world, rules, mind);
    let worth = |c: Pos| -> i64 {
        let warm = i64::from(super::fire::warmth_at(mind, c).min(1000));
        let night = super::worth::night_here(world, rules, (id, mind), c);
        let ties = super::worth::night_ties(rules, mind.sociable, night);
        -(cold * (1000 - warm) / 1000) - i64::try_from(ties).unwrap_or(i64::MAX)
    };
    let camp = super::fire::camp_bed(mind).0;
    let home = mind.ways.home;
    let chain = i32::try_from(rules.needs.camps.chain_tiles).unwrap_or(i32::MAX);
    let sight = sight_at(world, rules, here);
    // Its own whose night it weighs (E1 and E2 of the cell, 16 December
    // 2026): its figure and the children of its own it cares for, as its
    // notebook holds them (D6; before, its spouse and the young read in
    // the world's register).
    let figure = mind.attachment(world, rules, body, &|_| true).figure;
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    let cared = |b: &crate::Body| {
        mind.close(b.id()).is_some_and(|c| {
            c.child
                && super::care_permille(
                    rules,
                    mind,
                    u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year,
                ) > 0
        })
    };
    let mut places = vec![camp, home];
    places.extend(
        world
            .bodies()
            .iter()
            .filter(|b| {
                b.id() != id
                    && b.condition().vitality.points() > 0
                    && b.carried_by().is_none()
                    && (Some(b.id()) == figure || cared(b))
                    && within(b.pos(), here, sight)
                    && (within(b.pos(), camp, chain) || within(b.pos(), home, chain))
            })
            .map(crate::Body::pos),
    );
    let Some((best, best_worth)) = places.iter().map(|&c| (c, worth(c))).fold(
        None,
        |acc: Option<(Pos, i64)>, (c, w)| match acc {
            Some((_, bw)) if bw >= w => acc,
            _ => Some((c, w)),
        },
    ) else {
        return;
    };
    let chosen = match mind.bed.idea {
        Some(held) => {
            let kept = worth(held);
            let expected = (kept - worth(home)).max(0);
            let loss = i64::from(rules.needs.moving.loss_percent);
            if best_worth - kept > expected * loss / 100 {
                best
            } else {
                held
            }
        }
        None => best,
    };
    mind.bed.idea = Some(chosen);
}

impl Bed {
    /// The spot it chose tonight, if any (block 2, lot L3: its fire is
    /// the one nearest its bed).
    pub(super) fn spot_at(&self) -> Option<Pos> {
        self.spot.map(|(at, ..)| at)
    }

    /// Its lists that can grow, summed into `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("mind/bed/pending", self.pending.len());
        inv.add("mind/bed/mate_pending", self.mate_pending.len());
        inv.add("mind/bed/own", self.own.len());
        inv.add("mind/bed/saw", self.saw.len());
    }

    /// A newborn's ways of lying, from its mother's (tradition): her
    /// levers, and her lived counts as heard at `percent`.
    pub(super) fn tradition(&self, percent: u32) -> Self {
        let heard = |t: &Tally| Tally {
            lived: [0; 4],
            seen: [0; 4],
            seasons: [[0; 4]; 4],
            heard: std::array::from_fn(|i| {
                u16::try_from(u32::from(t.lived[i]) * percent).unwrap_or(u16::MAX)
            }),
            felt: 0,
            gained: 0,
            around: Default::default(),
        };
        Self {
            room: self.room,
            shun: self.shun,
            warms: self.warms,
            mate: self.mate,
            apart: heard(&self.apart),
            sick: heard(&self.sick),
            warm: heard(&self.warm),
            together: heard(&self.together),
            ..Self::default()
        }
    }

    /// Woken tonight by `by`, `tiles` away (`World`'s `WokenBy`): by one
    /// of its own, nothing held against the night.
    pub(super) fn woken_by(&mut self, by: BodyId, tiles: u32) {
        self.stirred = true;
        if self.own.contains(&by) {
            return;
        }
        self.woken = Some(self.woken.map_or(tiles, |t| t.min(tiles)));
    }
}

/// One occasion lived in `t`, in the season `season` (D66, its
/// circumstance).
fn count(t: &mut Tally, season: usize, done: bool, good: bool) {
    let i = match (done, good) {
        (true, true) => DONE_GOOD,
        (true, false) => DONE_BAD,
        (false, true) => NOT_GOOD,
        (false, false) => NOT_BAD,
    };
    t.live(i, season);
}

/// Whether a lever falls by its count (D66): both sides counted
/// `each_side` times, a difference the count can show, and doing it
/// worse. Its cost, a walk of a few metres, is counted as nothing.
fn falls(t: &Tally, each_side: u32) -> bool {
    let (done, not) = t.sides();
    let need = u64::from(each_side) * 100;
    done >= need && not >= need && !t.mixed() && t.effect_permille() < 0
}

/// The greater distance on either axis, in tiles.
pub(super) fn tiles(a: Pos, b: Pos) -> u32 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

/// The tiles at `r` on either axis around `centre`, turned by `turn`.
fn ring(centre: Pos, r: i32, turn: u32) -> Vec<Pos> {
    let mut v: Vec<Pos> = (-r..=r)
        .flat_map(|dy| {
            (-r..=r)
                .filter(move |dx| dx.abs() == r || dy.abs() == r)
                .map(move |dx| Pos::new(centre.x + dx, centre.y + dy))
        })
        .collect();
    if !v.is_empty() {
        let k = usize::try_from(turn).unwrap_or(0) % v.len();
        v.rotate_left(k);
    }
    v
}

/// What a body knows around `here` as it lies down: the others lying
/// (and the tiles claimed this turn), those not its own among them, the
/// nearest of its own it saw lying tonight, the sick it saw tonight.
struct Around {
    lying: Vec<Pos>,
    others: Vec<Pos>,
    own: Option<Pos>,
    sick: Vec<Pos>,
}

/// What it knows around `here` (9 December 2026): what it sees now, within
/// its sight, goes into what it saw tonight (`saw`), and its own lying and
/// the sick are read from that. Before, from its sight alone: in the dark
/// it sees about a metre, so from one tile it saw one of its own lying, or
/// one sick, and from the next tile not, and each tile chose the other
/// (seed 733: 6,770 walks back and forth, a woman 993 between two tiles
/// in one evening).
fn around(
    world: &World,
    rules: &Content,
    (id, here, own): (BodyId, Pos, &[BodyId]),
    claimed: &BTreeSet<Pos>,
    saw: &mut Vec<Saw>,
) -> Around {
    let sight = u32::try_from(sight_at(world, rules, here)).unwrap_or(0);
    let mut lying: Vec<Pos> = claimed.iter().copied().collect();
    let mut others = lying.clone();
    for b in world.bodies() {
        if b.id() == id || b.carried_by().is_some() || b.condition().vitality.points() == 0 {
            continue;
        }
        if b.is_lying() {
            lying.push(b.pos());
            if !own.contains(&b.id()) {
                others.push(b.pos());
            }
        }
        if tiles(b.pos(), here) <= sight {
            let now = Saw {
                who: b.id(),
                at: b.pos(),
                lying: b.is_lying(),
                sick: b.condition().sick.is_some_and(|s| !s.symptoms().is_empty()),
            };
            let known = saw.iter().position(|s| s.who == now.who);
            match (known, now.lying || now.sick) {
                (Some(i), true) => saw[i] = now,
                (Some(i), false) => {
                    saw.swap_remove(i);
                }
                (None, true) => saw.push(now),
                (None, false) => {}
            }
        }
    }
    let own_at = saw
        .iter()
        .filter(|s| s.lying && own.contains(&s.who))
        .map(|s| (tiles(s.at, here), s.at))
        .min()
        .map(|n| n.1);
    Around {
        lying,
        others,
        own: own_at,
        sick: saw.iter().filter(|s| s.sick).map(|s| s.at).collect(),
    }
}

/// The ones `body` is bound to at night (D70, amended 3 December 2026),
/// its alarm whole (the dark among it, D69): its spouse, its person by
/// its count, the ones it fed lately; none when its alarm is not whole.
fn own_ones(world: &World, rules: &Content, body: &crate::Body, mind: &Mind) -> Vec<BodyId> {
    let dark = super::too_dark(world, rules, body.pos());
    if super::alarm_permille(world, rules, (body, mind), dark) < 1000 {
        return Vec::new();
    }
    let mut own: Vec<BodyId> = body.spouse().into_iter().collect();
    if rules.needs.dependence.decides() {
        own.extend(
            mind.dependence
                .person(super::need_kj_per_day(rules, body))
                .filter(|p| *p != body.id()),
        );
        own.extend(
            world
                .bodies()
                .iter()
                .filter(|b| b.id() != body.id() && mind.dependence.given_to(b.id()) > 0)
                .map(crate::Body::id),
        );
    }
    own.sort_unstable();
    own.dedup();
    own
}

impl Around {
    /// Nobody lies there, and it is walkable: no trunk stands there (6
    /// December 2026: a spot on a trunk was turned to the trunk's foot
    /// where it stood, [`super::beside_trunk`], and it asked the same
    /// walk to where it stood at each tick of the night, 3,205 thoughts on
    /// seed 503 × 30; as [`super::on_foot`] refuses a trunk).
    fn free(&self, world: &World, p: Pos) -> bool {
        world.map().is_passable(p) && !world.is_trunk(p) && !self.lying.contains(&p)
    }

    /// Nobody but its own lies within `room` tiles of `p` (0: always).
    fn room_ok(&self, p: Pos, room: u8) -> bool {
        room == 0 || self.others.iter().all(|&o| tiles(o, p) >= u32::from(room))
    }

    /// Nobody seen sick within `shun` tiles of `p` (0: always).
    fn shun_ok(&self, p: Pos, shun: u8) -> bool {
        shun == 0 || self.sick.iter().all(|&o| tiles(o, p) >= u32::from(shun))
    }

    /// Its levers kept at `p`.
    fn serves(&self, world: &World, p: Pos, bed: &Bed) -> bool {
        self.free(world, p) && self.room_ok(p, bed.room) && self.shun_ok(p, bed.shun)
    }
}

/// The spot at home its levers choose: the nearest tile to `anchor`
/// (its fire as it saw it, or the flames) within its home's reach, free, its room and
/// its keeping-away kept; where it stands if that serves as well; else
/// the nearest free tile.
fn home_spot(
    world: &World,
    seen: &Around,
    bed: &Bed,
    (id, here, home, anchor): (BodyId, Pos, Pos, Pos),
    open: &dyn Fn(Pos) -> bool,
) -> Option<Pos> {
    let mut first_free = None;
    let mut best = None;
    'rings: for r in 0..=HOME_TILES {
        for p in ring(anchor, r, id.0) {
            if !within(p, home, HOME_TILES) || !seen.free(world, p) || !open(p) {
                continue;
            }
            first_free.get_or_insert(p);
            if seen.serves(world, p, bed) {
                best = Some(p);
                break 'rings;
            }
        }
    }
    // Where it stands, if it serves as well: no step for nothing.
    match best {
        Some(b)
            if within(here, home, HOME_TILES)
                && seen.serves(world, here, bed)
                && tiles(here, anchor) <= tiles(b, anchor) =>
        {
            Some(here)
        }
        Some(b) => Some(b),
        None => first_free,
    }
}

/// The spot it chose tonight, kept while nothing new seen says otherwise
/// (9 December 2026): still free and open to it, and, at home, within its
/// home's reach, sought by the same (`anchor`: no one of its own seen
/// lying since, its carer not moved), with its levers kept there if they
/// were when it chose it (one lain on by another, or by one seen sick
/// since, is chosen again); away, still by it. Before, chosen again at
/// each step from what that step showed.
fn kept_spot(
    world: &World,
    seen: &Around,
    bed: &Bed,
    (here, home, anchor): (Pos, Pos, Option<Pos>),
    open: &dyn Fn(Pos) -> bool,
) -> Option<Pos> {
    let out_tiles = u32::try_from(OUT_TILES).unwrap_or(0);
    bed.spot
        .filter(|&(s, served, by)| {
            open(s)
                && seen.free(world, s)
                && match anchor {
                    Some(a) => {
                        a == by
                            && within(s, home, HOME_TILES)
                            && (!served || seen.serves(world, s, bed))
                    }
                    None => tiles(s, here) <= out_tiles,
                }
        })
        .map(|(s, ..)| s)
}

/// The place law and the spot, on a decision (D70): a body ordered to
/// lie down where another lies walks first to a free tile; at home (its
/// home within `HOME_TILES`), to the spot its levers choose around its
/// home; the night it lies down is noted for its count. Nothing without
/// the content's `place`.
#[allow(
    clippy::too_many_lines,
    reason = "one lying down read in order: its own, what it saw, its spot, its night"
)]
pub(super) fn place(
    world: &World,
    rules: &Content,
    (id, here, lying): (BodyId, Pos, bool),
    (mind, memory): (&mut Mind, &crate::memory::Store),
    decision: Option<Decision>,
    claimed: &mut BTreeSet<Pos>,
) -> Option<Decision> {
    let d = decision?;
    if rules.needs.place.is_none() || !matches!(d.intention, Intention::Sleep { .. }) || lying {
        // Woken where it lay, it lies on there.
        return Some(d);
    }
    // Its bed at its camp is by the fire it believes alive nearest its
    // home, any fire of its campement (D70 amended 15 December 2026, the
    // project lead: « tout feu réchauffe »), else its home: its home's
    // reach around it.
    let home = mind
        .bed
        .idea
        .unwrap_or_else(|| super::fire::camp_bed(mind).0);
    let by_carer = mind
        .carer
        .watch
        .is_some_and(|(_, w)| w == super::carer::Watch::Near);
    let at_home = !by_carer && mind.blocked.is_none() && super::fire::at_home(mind, here);
    mind.bed.own = world
        .body(id)
        .map(|b| own_ones(world, rules, b, mind))
        .unwrap_or_default();
    // Its spouse, one of its own tonight when its lever says so (amended
    // 4 December 2026), the nearest of its own sought as in the alarm: no
    // one of them before another. Seen sick or not.
    let sight = u32::try_from(sight_at(world, rules, here)).unwrap_or(0);
    let spouse = world
        .body(id)
        .and_then(crate::Body::spouse)
        .and_then(|s| world.body(s))
        .filter(|s| {
            s.is_lying()
                && s.carried_by().is_none()
                && s.condition().vitality.points() > 0
                && tiles(s.pos(), here) <= sight
        });
    let mate_sick =
        spouse.is_some_and(|s| s.condition().sick.is_some_and(|k| !k.symptoms().is_empty()));
    if let Some(s) = spouse.filter(|_| mind.bed.mate)
        && !mind.bed.own.contains(&s.id())
    {
        mind.bed.own.push(s.id());
    }
    let seen = {
        let bed = &mut mind.bed;
        around(world, rules, (id, here, &bed.own), claimed, &mut bed.saw)
    };
    // A spot beyond what its map keeps barred from here is not one it
    // walks to (lot 2 of the mental map, 4 December 2026: before, refused
    // there, it asked the same spot again at each tick of the night).
    //
    // A tile it sees burning is not one it lies on when it learnt what a
    // night lain on something burning costs (lot D2, 13 December 2026:
    // #576's lever, [`super::off_flames`], with the circumstances of lying
    // down asleep): the tile that costs it least, as where it stands.
    let learnt = super::fears::underfoot_cost(world, rules, (mind, memory), true);
    let open = |p: Pos| {
        (p == here || !mind.barred(world, rules, (here, p)))
            && (learnt == 0 || super::fears::burning_seen(world, rules, here, p).is_none())
    };
    // The flames in its sight, the nearest within its home's reach.
    let glow = if at_home {
        world
            .burning_seen_from(here, rules)
            .into_iter()
            .filter(|g| g.flames && within(g.at, home, HOME_TILES))
            .min_by_key(|g| (tiles(g.at, here), g.at))
            .map(|g| g.at)
    } else {
        None
    };
    // The nearest of its own it sees lying, sought first (amended 3
    // December 2026).
    let by_own = seen.own.filter(|_| at_home);
    // What the spot costs is the walk (the study, § b.3): from the fire
    // where it sits in the evening and lays its food, as it last saw it,
    // the nearest tile of its home's reach; or the flames; or, before
    // both, its own lying; or, before all, the carer it keeps to, seen
    // now (9 December 2026: D69's law, the young child lies by its figure;
    // before, sought by the fire while she stood elsewhere, it walked to
    // her in the dark from its spot and back).
    let anchor = at_home.then(|| {
        let reach = |p: Pos| {
            Pos::new(
                p.x.clamp(home.x - HOME_TILES, home.x + HOME_TILES),
                p.y.clamp(home.y - HOME_TILES, home.y + HOME_TILES),
            )
        };
        let now = world.tick().0;
        let carer = mind
            .carer
            .seen
            .filter(|&(_, _, t)| t == now)
            .map(|(_, at, _)| at);
        let fire = reach(mind.fire_seen.unwrap_or(home));
        carer
            .or(by_own)
            .map(reach)
            .or(glow.filter(|_| mind.bed.warms))
            .unwrap_or(fire)
    });
    let kept = kept_spot(world, &seen, &mind.bed, (here, home, anchor), &open);
    let target = if kept.is_some() {
        kept
    } else if let Some(anchor) = anchor {
        home_spot(world, &seen, &mind.bed, (id, here, home, anchor), &open)
    } else if seen.free(world, here) {
        Some(here)
    } else {
        (1..=OUT_TILES)
            .flat_map(|r| ring(here, r, id.0))
            .find(|&p| seen.free(world, p) && open(p))
    };
    let Some(spot) = target else {
        // Nowhere free near: it stands (the world refuses it lying).
        return Some(d);
    };
    claimed.insert(spot);
    if kept.is_none() {
        let served = at_home && seen.serves(world, spot, &mind.bed);
        mind.bed.spot = Some((spot, served, anchor.unwrap_or(here)));
        mind.bed.held = at_home;
    }
    if spot != here {
        return Some(Decision {
            intention: Intention::move_to(id, spot),
            why: Why::Night,
        });
    }
    // It lies down here: what it did, for its count.
    let bed = &mind.bed;
    let (done, not) = bed.apart.sides();
    mind.bed.tonight = at_home.then(|| Lay {
        room_on: bed.room > 0 || done + not > 0,
        kept: bed.room > 0 && seen.room_ok(here, bed.room),
        sick_tiles: seen
            .sick
            .iter()
            .map(|&o| u8::try_from(tiles(o, here)).unwrap_or(u8::MAX))
            .min(),
        away: bed.shun > 0 && seen.shun_ok(here, bed.shun),
        glow: glow.is_some(),
        toward: bed.warms && glow.is_some() && by_own.is_none(),
        mate_sick,
    });
    Some(d)
}

/// What a dawn tells a mind of its spot (D70): the night counted, the
/// levers moved, the home where it lay. `cold`: its dawn cold as it felt
/// it; `showing`: an illness shows on it; `lay`: where it lay, if it lay
/// within its home's reach and its campement's; `mate`: its
/// living spouse's presence, felt or missed. The new home, if it moved.
pub(super) fn dawn(
    rules: &Content,
    mind: &mut Mind,
    (day, season): (u32, usize),
    (cold, showing, lay): (bool, bool, Option<Pos>),
    mate: Option<Mate>,
) -> Option<Pos> {
    let place = rules.needs.place.as_ref()?;
    let each_side = rules.needs.causes.as_ref().map_or(3, |c| c.each_side);
    let window = place.sick_window_nights;
    let bed = &mut mind.bed;
    // A new day: what it saw last night, and its spot, are of last night.
    bed.saw.clear();
    bed.spot = None;
    bed.held = false;
    bed.idea = None;
    let tonight = bed.tonight.take();
    let woken = bed.woken.take();
    let stirred = std::mem::take(&mut bed.stirred);
    let onset = showing && !bed.was_sick;
    bed.was_sick = showing;
    if let Some(l) = tonight {
        let bad = woken.is_some() || cold;
        if l.room_on {
            count(&mut bed.apart, season, l.kept, !bad);
        }
        if l.glow {
            count(&mut bed.warm, season, l.toward, !cold);
        }
        if let Some(t) = l.sick_tiles {
            bed.pending.push(Pending {
                day,
                tiles: t,
                away: l.away,
            });
        }
        // A bit farther: woken from `d`, it keeps `d + 1` (doing
        // otherwise), unless its count says it serves nothing.
        if let Some(d) = woken
            && u32::from(bed.room) <= d
            && !falls(&bed.apart, each_side)
        {
            bed.room = u8::try_from(d + 1).unwrap_or(u8::MAX);
        }
        // Nearer the fire: cold by a flame it did not lie towards.
        if l.glow && cold && !l.toward && !falls(&bed.warm, each_side) {
            bed.warms = true;
        }
        // By its spouse (amended 4 December 2026): the night felt good
        // when nothing harmed it (no waking, its own's too; no cold) and
        // the partner's presence was not missed; by a spouse seen sick,
        // judged when the window passes or an illness shows.
        if let Some(m) = mate.filter(|_| !place.bond_innate.is_empty()) {
            let good = !stirred && !cold && !m.missed;
            if m.by && l.mate_sick {
                bed.mate_pending.push((day, good));
            } else {
                count(&mut bed.together, season, m.by, good);
            }
            // Missing it, it does otherwise: it lies by it, unless its
            // count says that serves nothing.
            if m.missed && !bed.mate && !falls(&bed.together, each_side) {
                bed.mate = true;
            }
        }
    }
    // The nights by a spouse seen sick: a cough caught, or the window
    // passed.
    bed.mate_pending.retain(|&(d, good)| {
        if onset {
            count(&mut bed.together, season, true, false);
            false
        } else if day.saturating_sub(d) >= window {
            count(&mut bed.together, season, true, good);
            false
        } else {
            true
        }
    });
    // The nights near the sick: its illness shows, or their window passed.
    let mut near_ill: Option<u8> = None;
    bed.pending.retain(|p| {
        if onset {
            count(&mut bed.sick, season, p.away, false);
            if !p.away {
                near_ill = Some(near_ill.map_or(p.tiles, |t| t.min(p.tiles)));
            }
            false
        } else if day.saturating_sub(p.day) >= window {
            count(&mut bed.sick, season, p.away, true);
            false
        } else {
            true
        }
    });
    if let Some(t) = near_ill
        && bed.shun <= t
        && !falls(&bed.sick, each_side)
    {
        bed.shun = t.saturating_add(1);
    }
    // A lever its count makes fall.
    if bed.room > 0 && falls(&bed.apart, each_side) {
        bed.room = 0;
    }
    if bed.shun > 0 && falls(&bed.sick, each_side) {
        bed.shun = 0;
    }
    if bed.warms && falls(&bed.warm, each_side) {
        bed.warms = false;
    }
    if bed.mate && falls(&bed.together, each_side) {
        bed.mate = false;
    }
    // Its home is where it lay (D70): nothing places it.
    let at = lay?;
    (at != mind.ways.home).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Place;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;

    fn rules() -> Content {
        let mut rules = Content::sample();
        rules.needs.place = Some(Place::placeholders());
        rules
    }

    fn night() -> Lay {
        Lay {
            room_on: false,
            kept: false,
            sick_tiles: None,
            away: false,
            glow: false,
            toward: false,
            mate_sick: false,
        }
    }

    #[test]
    fn no_spot_to_lie_on_a_trunk() {
        // 6 December 2026: a trunk's tile is passable ground on the map,
        // but no body stands in it; taken for a spot, the walk to it was
        // turned to the trunk's foot where the body stood, and it asked
        // the same walk at each tick of the night.
        let rules = Content::from_ron(
            include_str!("../../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .expect("repository materials parse")
        .with_species(include_str!("../../../../content/species.ron"))
        .expect("species.ron parses");
        let world = World::with_valley(Calendar::new(10, 1_000_000).unwrap(), &rules, 768);
        let side = i32::try_from(world.map().width()).unwrap();
        let trunk = (0..side * side)
            .map(|i| Pos::new(i % side, i / side))
            .find(|&p| world.is_trunk(p) && world.map().is_passable(p))
            .expect("a trunk on passable ground in the valley");
        let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .map(|(dx, dy)| Pos::new(trunk.x + dx, trunk.y + dy))
            .into_iter()
            .find(|&p| world.map().is_passable(p) && !world.is_trunk(p))
            .expect("open ground beside it");
        let seen = around(
            &world,
            &rules,
            (BodyId(1), beside, &[]),
            &BTreeSet::new(),
            &mut Vec::new(),
        );
        assert!(!seen.free(&world, trunk), "{trunk:?} is a trunk");
        assert!(seen.free(&world, beside));
    }

    #[test]
    fn learnt_in_a_burn_asleep_it_lies_beside_the_flames_not_on_them() {
        // Lot D2 (13 December 2026): the spot to lie on is a place to
        // stand, weighed by #576's lever with the circumstances of lying
        // down asleep. One that never learnt it lies on the flames.
        let mut rules = crate::crops::tests::content()
            .with_burning(include_str!("../../../../content/burning.ron"))
            .unwrap();
        rules.needs.place = Some(Place::placeholders());
        let mut w = World::empty(
            Calendar::new(1, 1440).unwrap(),
            Map::filled(24, 24, Terrain::Grass),
        );
        let (fire, here) = (Pos::new(8, 8), Pos::new(10, 8));
        let me = w.spawn_body(here);
        let branch = w.spawn_item("branch", 1500, fire);
        assert!(w.set_burning(branch, &rules));
        let mut mind = Mind::new(fire);
        mind.fire_seen = Some(fire);
        let spot = |mind: &mut Mind, memory: &crate::memory::Store| {
            let d = place(
                &w,
                &rules,
                (me, here, false),
                (mind, memory),
                Some(Decision {
                    intention: Intention::Sleep { body: me },
                    why: Why::Night,
                }),
                &mut BTreeSet::new(),
            )
            .unwrap();
            mind.bed.spot = None;
            match d.intention {
                Intention::MoveTo { target, .. } => target,
                _ => here,
            }
        };
        let mut memory = crate::memory::Store::new();
        assert_eq!(spot(&mut mind, &memory), fire, "not learnt: on the hearth");
        // Burnt once asleep on something burning, at a price felt.
        let kind = rules.needs.problems.kind_of("burnt").unwrap();
        let suspects = [crate::memory::Clue::Underfoot, crate::memory::Clue::Asleep]
            .map(|clue| crate::memory::Suspect { clue, kind: 0 })
            .to_vec();
        let record =
            super::super::learning::hold_own(&mut mind, (me, 0, kind), (suspects, 30), &mut memory);
        let held = mind.learner.beliefs.last_mut().unwrap();
        assert_eq!(held.access.record, record);
        held.count
            .live_bad(super::super::causes::DONE_BAD, 0, 60_000);
        let chosen = spot(&mut mind, &memory);
        assert_ne!(chosen, fire);
        assert_eq!(tiles(chosen, fire), 1, "beside it, still warm");
    }

    #[test]
    fn woken_from_a_tile_it_keeps_two_and_lies_where_nobody_lies_that_near() {
        let rules = rules();
        let home = Pos::new(8, 8);
        let mut mind = Mind::new(home);
        mind.bed.tonight = Some(night());
        mind.bed.woken_by(BodyId(90), 2);
        mind.bed.woken_by(BodyId(91), 1);
        assert_eq!(
            dawn(&rules, &mut mind, (1, 0), (false, false, Some(home)), None),
            None
        );
        assert_eq!(mind.bed.room, 2, "the nearest who woke it, plus one");
        // Its home taken by a sleeper, another one tile from it: it walks to
        // the nearest tile with nobody within its room, around its home.
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(20, 20, Terrain::Grass),
        );
        let other = w.spawn_body(home);
        let me = w.spawn_body(Pos::new(9, 8));
        w.bodies[0].lying = true;
        let sleep = || Decision {
            intention: Intention::Sleep { body: me },
            why: Why::Night,
        };
        let mut claimed = BTreeSet::new();
        let d = place(
            &w,
            &rules,
            (me, Pos::new(9, 8), false),
            (&mut mind, &crate::memory::Store::new()),
            Some(sleep()),
            &mut claimed,
        )
        .unwrap();
        let Intention::MoveTo { target, .. } = d.intention else {
            panic!("{d:?}");
        };
        assert_eq!(tiles(target, home), 2, "{target:?}");
        assert!(claimed.contains(&target));
        assert_ne!(other, me);
        // Without a room, the nearest free tile next to its home (another
        // night: the spot of the last one forgotten at dawn).
        mind.bed.room = 0;
        mind.bed.spot = None;
        let d = place(
            &w,
            &rules,
            (me, Pos::new(12, 8), false),
            (&mut mind, &crate::memory::Store::new()),
            Some(sleep()),
            &mut BTreeSet::new(),
        )
        .unwrap();
        let Intention::MoveTo { target, .. } = d.intention else {
            panic!("{d:?}");
        };
        assert_eq!(tiles(target, home), 1, "{target:?}");
        // On a free tile at home with its room kept, it lies there, the
        // night noted.
        mind.bed.room = 2;
        mind.bed.spot = None;
        let d = place(
            &w,
            &rules,
            (me, Pos::new(10, 8), false),
            (&mut mind, &crate::memory::Store::new()),
            Some(sleep()),
            &mut BTreeSet::new(),
        );
        let _ = d;
        assert!(mind.bed.tonight.is_some_and(|l| l.room_on));
    }

    #[test]
    fn in_the_dark_it_lies_by_its_spouse_its_room_kept_from_the_others_only() {
        let rules = rules();
        let home = Pos::new(8, 8);
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(20, 20, Terrain::Grass),
        );
        let me = w.spawn_body(home);
        let spouse = w.spawn_body(Pos::new(11, 8));
        let other = w.spawn_body(Pos::new(8, 9));
        w.bodies[0].spouse = Some(spouse);
        w.bodies[1].spouse = Some(me);
        w.bodies[1].lying = true;
        w.bodies[2].lying = true;
        let per_day = w.calendar().ticks_per_day();
        w.tick.0 = per_day - per_day / 50;
        assert!(super::super::too_dark(&w, &rules, home), "night");
        let mut mind = Mind::new(home);
        mind.fire_seen = Some(home);
        mind.bed.room = 2;
        let d = place(
            &w,
            &rules,
            (me, home, false),
            (&mut mind, &crate::memory::Store::new()),
            Some(Decision {
                intention: Intention::Sleep { body: me },
                why: Why::Night,
            }),
            &mut BTreeSet::new(),
        )
        .unwrap();
        let Intention::MoveTo { target, .. } = d.intention else {
            panic!("{d:?}");
        };
        assert_eq!(
            tiles(target, Pos::new(11, 8)),
            1,
            "by its spouse: {target:?}"
        );
        assert!(
            tiles(target, Pos::new(8, 9)) >= 2,
            "its room from the other"
        );
        // Woken by its spouse, nothing held; by the other, its room grows.
        mind.bed.tonight = Some(night());
        mind.bed.woken_by(spouse, 1);
        dawn(&rules, &mut mind, (1, 0), (false, false, None), None);
        assert_eq!(mind.bed.room, 2);
        mind.bed.tonight = Some(night());
        mind.bed.woken_by(other, 2);
        dawn(&rules, &mut mind, (2, 0), (false, false, None), None);
        assert_eq!(mind.bed.room, 3);
    }

    #[test]
    fn in_the_dark_it_keeps_the_spot_it_chose_by_its_own_seen_lying_till_one_lies_there() {
        // 9 December 2026: in the dark it sees about a metre. Its spouse
        // lying, seen from one tile and not from the next, made each tile
        // choose the other (seed 733: a woman walked 993 times between two
        // tiles in one evening). It remembers who it saw lie down, and
        // where, and keeps its spot till something new is seen there.
        let mut rules = rules();
        rules.movement.light = Some(crate::content::Light::placeholders());
        let home = Pos::new(10, 10);
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(30, 30, Terrain::Forest),
        );
        let me = w.spawn_body(home);
        let mut events = Vec::new();
        let dusk = 24 * u64::from(rules.needs.night_from_percent.get(w.time().season));
        w.advance(dusk, &rules, &mut events);
        let left = w.open_light_left_ticks(&rules).unwrap();
        w.advance(left + 60, &rules, &mut events);
        assert!(super::super::too_dark(&w, &rules, home), "night");
        let sight = sight_at(&w, &rules, home);
        assert!(sight < HOME_TILES, "the dark: {sight}");
        let at = Pos::new(home.x + sight, home.y);
        let spouse = w.spawn_body(at);
        w.bodies[0].spouse = Some(spouse);
        w.bodies[1].spouse = Some(me);
        w.bodies[1].lying = true;
        let mut mind = Mind::new(home);
        mind.fire_seen = Some(Pos::new(home.x - 3, home.y));
        let sleep = || {
            Some(Decision {
                intention: Intention::Sleep { body: me },
                why: Why::Night,
            })
        };
        let target = |d: Option<Decision>| match d.map(|d| d.intention) {
            Some(Intention::MoveTo { target, .. }) => Some(target),
            _ => None,
        };
        // From its home it sees its spouse lying: its spot is by it.
        place(
            &w,
            &rules,
            (me, home, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        );
        let first = mind.bed.spot.expect("a spot").0;
        assert!(tiles(first, at) <= 1, "by its spouse: {first:?}");
        // A step towards the fire, its spouse out of its sight: the same
        // spot, kept.
        let back = Pos::new(home.x - 1, home.y);
        assert!(tiles(back, at) > u32::try_from(sight).unwrap());
        let again = place(
            &w,
            &rules,
            (me, back, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        );
        assert_eq!(target(again), Some(first));
        // Chosen again from there, it knows where its spouse lay.
        mind.bed.spot = None;
        let chosen = target(place(
            &w,
            &rules,
            (me, back, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        ))
        .expect("a walk");
        assert!(tiles(chosen, at) <= 1, "by its spouse still: {chosen:?}");
        // One lies on its spot: chosen again, still by its spouse.
        let other = w.spawn_body(chosen);
        w.bodies[2].lying = true;
        let moved = target(place(
            &w,
            &rules,
            (me, back, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        ))
        .expect("a walk");
        assert_ne!(moved, chosen);
        assert!(tiles(moved, at) <= 1, "{moved:?}");
        assert_ne!(other, me);
        // A new day: last night is forgotten.
        dawn(&rules, &mut mind, (1, 0), (false, false, None), None);
        assert!(mind.bed.saw.is_empty() && mind.bed.spot.is_none());
    }

    #[test]
    fn its_home_is_where_it_lay_and_a_room_that_serves_nothing_falls() {
        let rules = rules();
        let home = Pos::new(8, 8);
        let mut mind = Mind::new(home);
        mind.bed.room = 2;
        // Its room kept three nights, each broken; not kept five, all good.
        for _ in 0..3 {
            count(&mut mind.bed.apart, 0, true, false);
        }
        for _ in 0..4 {
            count(&mut mind.bed.apart, 0, false, true);
        }
        mind.bed.tonight = Some(Lay {
            room_on: true,
            ..night()
        });
        let lay = Pos::new(10, 9);
        assert_eq!(
            dawn(&rules, &mut mind, (1, 0), (false, false, Some(lay)), None),
            Some(lay)
        );
        assert_eq!(mind.bed.room, 0, "{:?}", mind.bed.apart);
        // A newborn takes its mother's ways, her counts heard.
        mind.bed.shun = 3;
        let child = mind.bed.tradition(30);
        assert_eq!(child.shun, 3);
        assert_eq!(child.apart.lived, [0; 4]);
        assert_eq!(child.apart.heard[DONE_BAD], 90);
    }

    #[test]
    fn missing_its_spouse_it_lies_by_it_in_daylight_and_a_spouse_who_wakes_it_parts_them() {
        let rules = rules();
        let home = Pos::new(8, 8);
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(20, 20, Terrain::Grass),
        );
        let me = w.spawn_body(home);
        let spouse = w.spawn_body(Pos::new(11, 8));
        let other = w.spawn_body(Pos::new(11, 9));
        w.bodies[0].spouse = Some(spouse);
        w.bodies[1].spouse = Some(me);
        w.bodies[1].lying = true;
        w.bodies[2].lying = true;
        w.tick.0 = w.calendar().ticks_per_day() / 2;
        assert!(!super::super::too_dark(&w, &rules, home), "day");
        let mut mind = Mind::new(home);
        mind.fire_seen = Some(home);
        mind.bed.room = 2;
        let sleep = || {
            Some(Decision {
                intention: Intention::Sleep { body: me },
                why: Why::Night,
            })
        };
        // Its alarm not whole and its lever off: it lies by its fire.
        let d = place(
            &w,
            &rules,
            (me, home, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        )
        .unwrap();
        assert!(matches!(d.intention, Intention::Sleep { .. }), "{d:?}");
        // A night apart felt as missing it: it does otherwise.
        let apart = Some(Mate {
            by: false,
            missed: true,
        });
        dawn(&rules, &mut mind, (1, 0), (false, false, None), apart);
        assert!(mind.bed.mate);
        assert_eq!(mind.bed.together.lived[NOT_BAD], 1);
        let d = place(
            &w,
            &rules,
            (me, home, false),
            (&mut mind, &crate::memory::Store::new()),
            sleep(),
            &mut BTreeSet::new(),
        )
        .unwrap();
        let Intention::MoveTo { target, .. } = d.intention else {
            panic!("{d:?}");
        };
        assert_eq!(tiles(target, Pos::new(11, 8)), 1, "by it: {target:?}");
        assert!(
            tiles(target, Pos::new(11, 9)) >= 2,
            "its room from the other"
        );
        // Its spouse wakes it night after night, its nights apart good: the
        // count says lying by it serves nothing, and it falls.
        for day in 2..6 {
            mind.bed.tonight = Some(night());
            mind.bed.woken_by(spouse, 1);
            let by = Some(Mate {
                by: true,
                missed: false,
            });
            dawn(&rules, &mut mind, (day, 0), (false, false, None), by);
            assert_eq!(mind.bed.room, 2, "its own's waking not held on its room");
        }
        for day in 6..10 {
            mind.bed.tonight = Some(night());
            let apart = Some(Mate {
                by: false,
                missed: false,
            });
            dawn(&rules, &mut mind, (day, 0), (false, false, None), apart);
        }
        assert!(!mind.bed.mate, "{:?}", mind.bed.together);
        assert_ne!(other, me);
    }

    #[test]
    fn a_night_by_a_spouse_seen_sick_is_judged_by_the_cough_caught() {
        let rules = rules();
        let mut mind = Mind::new(Pos::new(8, 8));
        mind.bed.tonight = Some(Lay {
            mate_sick: true,
            ..night()
        });
        let by = Some(Mate {
            by: true,
            missed: false,
        });
        dawn(&rules, &mut mind, (1, 0), (false, false, None), by);
        assert_eq!(mind.bed.together.lived, [0; 4], "not judged yet");
        dawn(&rules, &mut mind, (2, 0), (false, true, None), None);
        assert_eq!(mind.bed.together.lived[DONE_BAD], 1);
    }

    #[test]
    fn the_bond_is_drawn_skewed_and_absent_without_a_table() {
        let p = Place::placeholders();
        assert_eq!(p.bond_at(0), 5);
        assert_eq!(p.bond_at(250), 20);
        assert_eq!(p.bond_at(1000), 100);
        assert!(p.bond_at(500) < 50);
        let none = Place {
            bond_innate: Vec::new(),
            ..Place::placeholders()
        };
        assert_eq!(none.bond_at(900), 0);
        // Without a table, no night by a spouse is counted.
        let mut rules = rules();
        rules.needs.place = Some(none);
        let mut mind = Mind::new(Pos::new(8, 8));
        mind.bed.tonight = Some(night());
        let apart = Some(Mate {
            by: false,
            missed: true,
        });
        dawn(&rules, &mut mind, (1, 0), (false, false, None), apart);
        assert!(!mind.bed.mate);
        assert_eq!(mind.bed.together.lived, [0; 4]);
    }

    #[test]
    fn ill_after_nights_by_one_seen_sick_it_keeps_away_from_the_sick() {
        let rules = rules();
        let mut mind = Mind::new(Pos::new(8, 8));
        mind.bed.tonight = Some(Lay {
            sick_tiles: Some(1),
            ..night()
        });
        dawn(&rules, &mut mind, (1, 0), (false, false, None), None);
        assert_eq!(mind.bed.shun, 0);
        dawn(&rules, &mut mind, (3, 0), (false, true, None), None);
        assert_eq!(mind.bed.shun, 2, "one tile from the sick, then two");
        assert_eq!(mind.bed.sick.lived[NOT_BAD], 1);
    }

    #[test]
    fn tonight_it_beds_by_its_figure_seen_within_its_campement_and_holds_that_bed() {
        // B (15 December 2026, the project lead: « Si je suis à 60 mètres de
        // mon conjoint, je rejoins mon conjoint, je dors avec »), its spouse
        // its figure (E2 of the cell, 16 December 2026: the one whose help
        // it saw most, read in its notebook): seen 20 m off, within its
        // campement's reach, its night there lacks it nothing of its own; no
        // fire anywhere, the cold the same. Its figure then out of its
        // sight, nowhere is better than the bed it holds.
        let mut rules = crate::crops::tests::content();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let home = Pos::new(10, 10);
        let there = Pos::new(30, 10);
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(64, 64, Terrain::Grass),
        );
        w.tick.0 = w.calendar().ticks_per_day() / 2;
        let me = w.spawn_body(home);
        let spouse = w.spawn_body(there);
        w.bodies[0].spouse = Some(spouse);
        w.bodies[1].spouse = Some(me);
        let mut mind = Mind::new(home);
        mind.attach = 100;
        mind.own.push(super::super::circle::Close {
            who: spouse,
            weight: 50_000,
            peak: 50_000,
            help: 16_000,
            help_peak: 16_000,
            kin: true,
            child: false,
            born: 0,
            at: Some(there),
        });
        choose_tonight(&w, &rules, (me, home), &mut mind);
        assert_eq!(mind.bed.idea, Some(there), "by its figure");
        assert_eq!(tonight(&mind), (there, 0), "no fire it knows");
        w.bodies[1].at = Pos::new(63, 63).centre();
        choose_tonight(&w, &rules, (me, home), &mut mind);
        assert_eq!(mind.bed.idea, Some(there), "held");
        // A, one reach of « at home », read everywhere: its home, and the
        // bed it chose tonight.
        assert!(
            super::super::fire::at_home(&mind, Pos::new(31, 10)),
            "by tonight's bed"
        );
        assert!(
            super::super::fire::at_home(&mind, Pos::new(11, 10)),
            "by its home"
        );
        assert!(
            !super::super::fire::at_home(&mind, Pos::new(20, 30)),
            "neither"
        );
    }

    #[test]
    fn home_is_where_its_own_sleep_and_the_margin_home_a_share_of_the_walk() {
        // The lot of the nights out (16 December 2026). Law 1: a man lies
        // by his figure, 34 m from the tile his home trial set; he lies
        // with his own, so his home follows him there at dawn
        // (`Brains::bed_at_dawn`). His figure gone out of his sight, he
        // believes her where she lives: still with his own. Told she lives
        // elsewhere now, he is not. With no figure, nobody of its own.
        // Law 3: the margin home is a share of the walk, the same share
        // for a walk twice as long, twice as long.
        let mut rules = crate::crops::tests::content();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let tile = Pos::new(10, 10);
        let fire = Pos::new(44, 10);
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(64, 64, Terrain::Grass),
        );
        let me = w.spawn_body(Pos::new(43, 10));
        let figure = w.spawn_body(fire);
        let mut mind = Mind::new(tile);
        mind.attach = 100;
        mind.own.push(super::super::circle::Close {
            who: figure,
            weight: 50_000,
            peak: 50_000,
            help: 16_000,
            help_peak: 16_000,
            kin: true,
            child: false,
            born: 0,
            at: Some(fire),
        });
        let with = |w: &World, mind: &Mind| {
            super::super::worth::with_own(w, &rules, (w.body(me).unwrap(), mind))
        };
        assert!(with(&w, &mind), "lying by its figure seen");
        w.bodies[1].at = Pos::new(63, 63).centre();
        assert!(with(&w, &mind), "believed where she lives");
        mind.own[0].at = Some(Pos::new(60, 60));
        assert!(!with(&w, &mind), "told she lives elsewhere");
        mind.own.clear();
        assert!(!with(&w, &mind), "no figure, nobody of its own");
        // Law 3.
        let mut mind = Mind::new(tile);
        mind.will = 0;
        for over in [0, 50, 100, 200] {
            super::super::clock::overran(&mut mind, over, 1000);
        }
        assert_eq!(super::super::clock::margin_ticks(&mind, 600), 120);
        assert_eq!(super::super::clock::margin_ticks(&mind, 1200), 240);
    }

    #[test]
    fn a_fire_warms_by_the_inverse_square_of_its_distance() {
        // P3 (15 December 2026): the warmth a believed fire gives a place
        // is what it felt by flames over the square of the distance, the
        // world's law of warmth; the nearest fire counts.
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.fire.felt = Some(800);
        mind.fire.alive = vec![(Pos::new(10, 10), 0), (Pos::new(40, 10), 0)];
        assert_eq!(super::super::fire::warmth_at(&mind, Pos::new(11, 10)), 800);
        assert_eq!(super::super::fire::warmth_at(&mind, Pos::new(12, 10)), 200);
        assert_eq!(
            super::super::fire::warmth_at(&mind, Pos::new(10, 10)),
            800,
            "on it"
        );
        mind.fire.alive.clear();
        assert_eq!(
            super::super::fire::warmth_at(&mind, Pos::new(11, 10)),
            0,
            "none believed"
        );
    }
}
