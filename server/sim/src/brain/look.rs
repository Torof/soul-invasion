//! A look (lot 2 of « apprendre », 17 December 2026: L4, the far sight
//! used, and the body's trial; the project lead: « Monter sur la colline
//! permet de voir plus loin… c'est juste un apprentissage technique qui
//! doit être compris »).
//!
//! **A look** is an act of the body like a gesture of the hands: it stands
//! [`LOOK_MINUTES`] and looks far ([`crate::far`]): what the relief and
//! the woods do not hide of the large, open water and woods, by day. Its
//! eye is at its own height over the ground, so from above the plain it
//! sees farther: nothing here names a height.
//!
//! **What it is worth** (L4, Howard 1966; Stephens and Krebs 1986): the
//! walk what it learnt spares, over the stay it expects, at the weighing's
//! prices. A water seen nearer its home than every water it knew spares
//! the difference there and back, at its own trips to water a journée
//! (its lived count, [`super::Walk`]), over its stay discounted as a move
//! counts it ([`super::place::discounted`]). A wood seen far is known by
//! its kind, its state unknown until seen near; it spares nothing priced
//! at the look (a simplification, named: no lived count of its trips to a
//! wood). A look that learns nothing brings 0. That is the outcome a look
//! puts in its count, the same unit as every way of doing
//! ([`super::causes::Counted`], `Act::Look`, of no problem), noted with
//! the same perceived circumstances. Its count is one-sided (not looking
//! learns nothing): it is read by the mean of what its looks brought in
//! the circumstances of a place ([`super::causes::Tally::mean_done_in`]),
//! and it falls when that mean is under what a look costs.
//!
//! **Where it looks from**: the weighing is offered a look where it stands
//! and at the point in view whose circumstances its count reads best,
//! « go there, then look », the same offer; the walk there is paid by the
//! weighing (the slope's law, D32 amended). The trial's draw opens to it
//! beside the hands' gestures: here or a point in view, drawn as a thing.
//! A place it looked from shows it nothing new: a look there is worth
//! nothing to it (it saw that).
//! **Where it comes from**: the spiral's look at each leg's end is a look,
//! and a look drawn in a trial; a look chosen by the weighing once its
//! count holds.
//! **How a place was known** (D67): a water seen only from afar is kept
//! so ([`Looks::far_water`]), until it stands near it and sees it.

use std::collections::{BTreeSet, VecDeque};

use super::causes::{self, Act, Cause, Counted, DONE_BAD, DONE_GOOD, Tally};
use super::{Decision, DrinkingPlace, Mind, News, READING, Why, far, place_of, place_side};
use crate::content::Content;
use crate::{BodyId, ChunkPos, Intention, Pos, World};

/// The minutes a look takes, standing (« réglé »: a scan of the horizon).
pub(super) const LOOK_MINUTES: u64 = 1;

/// The places looked from a mind keeps (« réglé »), the oldest forgotten
/// first.
const STANDPOINTS: usize = 16;

/// The woods it did not know a look reads for their kinds, the nearest
/// its home first (« réglé »: what a look takes in).
const WOODS_A_LOOK: usize = 1;

/// The points in view read for a look elsewhere, one every so many tiles
/// (« réglé »: the large only).
const IN_VIEW_STEP: i32 = 8;

/// How a look came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// At a leg's end of its spiral, looking for what it needs.
    Leg,
    /// Its weighing chose it.
    Chosen,
    /// Drawn in a trial.
    Drawn,
}

/// What happened to a look ([`News::Look`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookStep {
    /// It looked.
    Looked {
        /// How the look came.
        how: How,
        /// The land around it as its eye saw it: 0 rising all around, 1
        /// neither, 2 falling all around.
        height: u8,
        /// The chunks of water it saw far that it did not know.
        waters: u16,
        /// The kinds of wood it saw far it did not know there.
        woods: u16,
        /// What it learnt is worth, per mille of a day of need (L4).
        gain: i64,
    },
    /// Its weighing chose to look, where it stands or at a point in view
    /// `tiles` off, for `worth` per mille of a day of need.
    Chosen {
        /// The tiles to the point.
        tiles: u32,
        /// What its count says the look is worth there.
        worth: i64,
    },
    /// Its count of looks fell (or faded), after `looks` looks.
    Fell {
        /// The looks it counted.
        looks: u32,
    },
}

/// What a mind keeps of its looks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Looks {
    /// Where it looked from, the latest last.
    from: VecDeque<Pos>,
    /// The waters it saw only from afar (D67: how a place was known).
    pub(super) far_water: BTreeSet<ChunkPos>,
    /// The point its weighing was offered a look at, and the worth.
    pub(super) offered: Option<(Pos, i64)>,
    /// The point the look its course holds goes to, until it is made.
    pub(super) held: Option<Pos>,
    /// The point a look of its trial goes to.
    pub(super) going: Option<Pos>,
    /// The point of a look its trial's draw just drew, for its hands'
    /// turn to take.
    pub(super) drawn: Option<Pos>,
    /// The news of its looks not yet told to the brains.
    pub(super) news: Vec<News>,
}

impl Looks {
    /// It looked from within `sight` of `at` already: the view from there
    /// is the one it took (lot 2 of « apprendre »).
    pub(super) fn looked_from(&self, at: Pos, sight: i32) -> bool {
        self.from.iter().any(|p| super::within(*p, at, sight))
    }

    /// It looked from `at` already: a look there is made.
    fn made_at(&self, at: Pos) -> bool {
        self.from.iter().any(|p| super::within(*p, at, 1))
    }

    fn remember(&mut self, at: Pos) {
        self.from.retain(|p| *p != at);
        self.from.push_back(at);
        while self.from.len() > STANDPOINTS {
            self.from.pop_front();
        }
    }
}

/// Its count of looks, if it holds one.
fn count(mind: &Mind) -> Option<&Counted> {
    mind.counts
        .held
        .iter()
        .find(|c| c.cause == Cause::Act(Act::Look))
}

/// What its count says a look at `at` is worth, per mille of a day of
/// need, the light `light` and the sight `sight` where it stands (a point
/// in view seen under the same sky): nothing within its sight of a place
/// it looked from (it took that view).
fn worth_at(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &Mind),
    at: Pos,
    (light, sight): (u8, i32),
) -> i64 {
    if mind.far_looks.looked_from(at, sight) {
        return 0;
    }
    count(mind).map_or(0, |c| {
        c.tally.mean_done_in(&causes::perceived_seen(
            world,
            rules,
            id,
            (at, Some(light), Some(sight)),
        ))
    })
}

/// The looks its weighing is offered (lot 2 of « apprendre »): where it
/// stands, and at the point in view its count reads best, each with what
/// its count says it is worth there; nothing without a count of looks.
/// The points in view are read only when its count says some
/// circumstance brings more than here. A point it sees out of its reach
/// (water or rock across the line with no way round it sees, or a goal
/// it gave up, [`Mind::barred_seeing`], what every choice of a goal by
/// its position asks) is not one it goes to (21 December 2026: before,
/// a body by a river mouth was offered the far bank, its walk refused
/// there, 414 times a journée, seed 733, person 31).
pub(super) fn offers(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &Mind,
) -> Vec<(Pos, i64)> {
    let Some(c) = count(mind) else {
        return Vec::new();
    };
    let light = super::light_seen(world, rules, here);
    let sight = super::sight_at(world, rules, here);
    let mut out = Vec::new();
    let at_here = worth_at(world, rules, (id, mind), here, (light, sight));
    if at_here > 0 {
        out.push((here, at_here));
    }
    if c.tally.mean_done_best() <= at_here.max(0) {
        return out;
    }
    let mut best: Option<(i64, i64, Pos)> = None;
    for at in in_view(world, here, sight) {
        let w = worth_at(world, rules, (id, mind), at, (light, sight));
        if w <= at_here.max(0) {
            continue;
        }
        let key = (w, -super::far(at, here));
        if best.is_none_or(|(bw, bd, _)| key > (bw, bd))
            && !mind.barred_seeing(world, rules, (here, at))
        {
            best = Some((key.0, key.1, at));
        }
    }
    if let Some((w, _, at)) = best {
        out.push((at, w));
    }
    out
}

/// The points in view a look elsewhere may go to: a grid of
/// [`IN_VIEW_STEP`] within `sight`, on the map and walkable ground, not
/// where it stands, in reading order. The grid is the land's, not the
/// body's (its points the same from wherever it is seen: their reading
/// held, a cost).
fn in_view(world: &World, here: Pos, sight: i32) -> Vec<Pos> {
    let map = world.map();
    let mut out = Vec::new();
    let step = IN_VIEW_STEP;
    let n = sight / step;
    let (x0, y0) = (
        here.x.div_euclid(step) * step,
        here.y.div_euclid(step) * step,
    );
    for j in -n..=n {
        for i in -n..=n {
            let at = Pos::new(x0 + i * step, y0 + j * step);
            if at == here {
                continue;
            }
            if map
                .get(at)
                .is_some_and(|t| !t.is_drinkable() && t != crate::map::Terrain::Rock)
            {
                out.push(at);
            }
        }
    }
    out
}

/// A look its trial draws (the body's trial, lot 2 of « apprendre »):
/// where it stands or a point in view, drawn as the hands draw a thing
/// (`pick` among `n`).
pub(super) fn drawn_point(
    world: &World,
    rules: &Content,
    here: Pos,
    pick: impl Fn(usize) -> usize,
) -> Pos {
    let sight = super::sight_at(world, rules, here);
    let mut points = vec![here];
    points.extend(in_view(world, here, sight));
    points[pick(points.len()).min(points.len() - 1)]
}

/// The look its weighing chose ([`Looks::offered`]): there, it looks now
/// and stands its minutes; else it walks there. The look its course holds
/// is the look that was weighed (23 December 2026): its place is kept
/// ([`Looks::held`]) for as long as its course holds it, `entry` the place
/// of a look of its list come back to its mind; the act ends when the
/// look is made (`None`), or when its walk there stopped short. Before,
/// the offer was taken at its first step and its course, going on with
/// no weighing, found none: every thought of a walk to a look was a
/// weighing (seed 611, one person, 12,427 times in 73 journées).
pub(super) fn chosen(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
    entry: Option<Pos>,
) -> Option<Decision> {
    let fresh = mind.far_looks.offered.take();
    let (at, worth) = match (entry, fresh) {
        (Some(at), Some((offered, worth))) if offered == at => (at, Some(worth)),
        (None, Some((at, worth))) => (at, Some(worth)),
        (Some(at), _) => (at, None),
        (None, None) => (mind.far_looks.held?, None),
    };
    let worth = match worth {
        Some(worth) => worth,
        // Going on: looked from there, its look is made; stopped short
        // of it, it gives it up.
        None => {
            let on = mind.far_looks.held == Some(at);
            if mind.far_looks.made_at(at) || (on && mind.stopped && !super::within(here, at, 1)) {
                mind.far_looks.held = None;
                return None;
            }
            if on {
                return Some(Decision {
                    intention: Intention::move_to(id, at),
                    why: Why::Explore,
                });
            }
            let sight = super::sight_at(world, rules, here);
            let light = super::light_seen(world, rules, here);
            worth_at(world, rules, (id, mind), at, (light, sight))
        }
    };
    news.push(News::Look {
        body: id,
        step: LookStep::Chosen {
            tiles: u32::try_from(super::far(at, here).isqrt()).unwrap_or(u32::MAX),
            worth,
        },
        at: world.tick().0,
    });
    if super::within(here, at, 1) {
        mind.far_looks.held = None;
        news.extend(look(world, rules, (id, here), mind, How::Chosen));
        return Some(stand(world, id, here, mind));
    }
    mind.far_looks.held = Some(at);
    Some(Decision {
        intention: Intention::move_to(id, at),
        why: Why::Explore,
    })
}

/// A look its trial drew: at `at` where it stands, it looks now; else it
/// walks there and looks on arrival ([`trial_arrived`]).
pub(super) fn drawn(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    at: Pos,
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Decision {
    if super::within(here, at, 1) {
        mind.far_looks.going = None;
        news.extend(look(world, rules, (id, here), mind, How::Drawn));
        return stand(world, id, here, mind);
    }
    mind.far_looks.going = Some(at);
    Decision {
        intention: Intention::move_to(id, at),
        why: Why::Explore,
    }
}

/// Its trial's look under way: arrived, it looks; stopped short, it gives
/// it up; walking, it goes on (`Some(None)`). `None`: no look under way.
#[allow(
    clippy::option_option,
    reason = "the hands' turn's own `Decide(Option<Decision>)`, under way or not"
)]
pub(super) fn trial_arrived(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Option<Decision>> {
    let at = mind.far_looks.going?;
    if super::within(here, at, 1) {
        return Some(Some(drawn(world, rules, (id, here), at, mind, news)));
    }
    if mind.stopped {
        mind.far_looks.going = None;
        return None;
    }
    Some(None)
}

/// It stands where it is for its look's minutes.
pub(super) fn stand(world: &World, id: BodyId, here: Pos, mind: &mut Mind) -> Decision {
    let per_minute = (world.calendar().ticks_per_day() / 1440).max(1);
    let until = world.tick().0 + LOOK_MINUTES * per_minute;
    mind.wake_at = Some(mind.wake_at.map_or(until, |w| w.min(until)));
    Decision {
        intention: Intention::move_to(id, here),
        why: Why::Explore,
    }
}

/// The number the brains give the kind `name` bearing food, as
/// [`super::Food`] numbers them (the content's crops in order).
fn kind_number(rules: &Content, name: &str) -> Option<u16> {
    let mut seen: Vec<&str> = Vec::new();
    for crop in &rules.crops {
        if !super::is_food(rules, &crop.gives) || seen.contains(&crop.on.as_str()) {
            continue;
        }
        if crop.on == name {
            return u16::try_from(seen.len()).ok();
        }
        seen.push(&crop.on);
    }
    None
}

/// What `here` shows far in the light `light` (by day only: [`crate::far`]).
fn far_seen(world: &World, rules: &Content, here: Pos, light: u8) -> Vec<crate::far::Seen> {
    match world.height_dm(here) {
        Some(ground) if light <= 1 => {
            let eye = i32::from(ground) + crate::far::EYE_DM;
            let sight = super::sight_at(world, rules, here);
            // The ground around at its sight's edge: how far a flat thing
            // shows from where it stands.
            let around: Vec<i32> = [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ]
            .into_iter()
            .filter_map(|(dx, dy)| {
                world.height_dm(Pos::new(here.x + dx * sight, here.y + dy * sight))
            })
            .map(i32::from)
            .collect();
            let n = i32::try_from(around.len()).unwrap_or(1).max(1);
            let mean = around.iter().sum::<i32>() / n;
            let reach = crate::far::flat_reach_tiles(eye - mean.min(i32::from(ground)));
            crate::far::view(here, eye, reach, |c| world.far_summary(c))
        }
        _ => Vec::new(),
    }
}

/// `id` at `here` looks far now ([`crate::far`]): what it sees enters its
/// memory, what it learnt is priced (L4) and put in its count of looks.
/// The news.
pub(super) fn look(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    how: How,
) -> Vec<News> {
    let now = world.tick().0;
    mind.far_looks.remember(here);
    let map = world.map();
    let light = super::light_seen(world, rules, here);
    let seen = far_seen(world, rules, here, light);
    // Its water before the look: the nearest to its home.
    let home = mind.ways.home;
    let nearest_before = mind.water.values().map(|p| far(p.stand, home)).min();
    let mut waters: Vec<DrinkingPlace> = Vec::new();
    let mut woods = 0u16;
    let side = place_side(rules);
    let day = super::today_u32(world);
    let centre = |c: ChunkPos| {
        let half = i32::try_from(crate::map::CHUNK_SIZE / 2).unwrap_or(16);
        Pos::new(c.origin().x + half, c.origin().y + half)
    };
    // Of the waters it did not know, the one nearest its home is kept (a
    // simplification, named: the large it sees is one water for its
    // memory, as its memory keeps the waters nearest home).
    let water_chunk = seen
        .iter()
        .filter(|s| s.water && !mind.water.contains_key(&s.chunk))
        .min_by_key(|s| (far(centre(s.chunk), home), s.chunk.y, s.chunk.x))
        .map(|s| s.chunk);
    if let Some(chunk) = water_chunk {
        let best = super::shores_in(map, rules, chunk)
            .into_iter()
            .min_by_key(|sh| (far(sh.stand, home), sh.stand.y, sh.stand.x));
        if let Some(shore) = best
            && let Some(water) = READING
                .iter()
                .enumerate()
                .filter(|(bit, _)| shore.water & (1 << bit) != 0)
                .map(|(_, (dx, dy))| Pos::new(shore.stand.x + dx, shore.stand.y + dy))
                .next()
        {
            let place = DrinkingPlace {
                stand: shore.stand,
                water,
            };
            mind.water.insert(chunk, place);
            mind.far_looks.far_water.insert(chunk);
            if !mind.water_found.iter().any(|(c, _)| *c == chunk) {
                mind.water_found.push((chunk, day));
            }
            waters.push(place);
        }
    }
    // The woods it did not know there, the nearest its home first, a few
    // a look (« réglé »: [`WOODS_A_LOOK`]).
    let mut new_woods: Vec<(i64, ChunkPos)> = seen
        .iter()
        .filter(|s| s.wood && !mind.places.contains_key(&place_of(centre(s.chunk), side)))
        .map(|s| (far(centre(s.chunk), home), s.chunk))
        .collect();
    new_woods.sort_by_key(|&(d, c)| (d, c.y, c.x));
    for &(_, chunk) in new_woods.iter().take(WOODS_A_LOOK) {
        let mut kinds: Vec<(u16, u16)> = Vec::new();
        for tree in world.trees_in(chunk).iter() {
            let Some(species) = world.tree_kind_name(tree.species) else {
                continue;
            };
            let Some(kind) = kind_number(rules, species) else {
                continue;
            };
            match kinds.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, n)) => *n = n.saturating_add(1),
                None => kinds.push((kind, 1)),
            }
        }
        if kinds.is_empty() {
            continue;
        }
        let place = mind
            .places
            .entry(place_of(centre(chunk), side))
            .or_default();
        for (kind, plants) in kinds {
            // Seen from afar: its kind and its crowns, its state unknown
            // (none seen holding, never looked at near).
            place.saw(kind, plants, 0, 0);
            woods = woods.saturating_add(1);
        }
    }
    let gain = water_gain(world, rules, mind, nearest_before, &waters);
    let around = causes::perceived_at(world, rules, id, (here, Some(light)));
    let height = around
        .around
        .iter()
        .find_map(|c| match c {
            causes::Circumstance::Height(h) => Some(*h),
            _ => None,
        })
        .unwrap_or(1);
    let mut out = vec![News::Look {
        body: id,
        step: LookStep::Looked {
            how,
            height,
            waters: u16::try_from(waters.len()).unwrap_or(u16::MAX),
            woods,
            gain,
        },
        at: now,
    }];
    out.extend(counted(world, rules, (id, mind), (gain, &around)));
    out
}

/// What the waters `new` spare `mind`, its nearest water to home before
/// at `before` (squared tiles), in per mille of a day of need (L4): the
/// walk there and back each trip to water a journée its days ask
/// ([`super::Walk::water_trips`]), over its stay discounted. 0 when none
/// is nearer, or before it lived a day to price it by.
fn water_gain(
    world: &World,
    rules: &Content,
    mind: &Mind,
    before: Option<i64>,
    new: &[DrinkingPlace],
) -> i64 {
    let home = mind.ways.home;
    let Some(nearest) = new.iter().map(|p| far(p.stand, home)).min() else {
        return 0;
    };
    let walk = mind.walk(rules);
    let Some(trips) = walk.water_trips else {
        return 0;
    };
    // With no water known before, the walk it lived to its drinks.
    let old = before.map_or_else(
        || u64::try_from(mind.recent.mean(mind.recent.drink)).unwrap_or(0),
        |b| u64::try_from(b.isqrt()).unwrap_or(0),
    );
    let new = u64::try_from(nearest.isqrt()).unwrap_or(u64::MAX);
    let spared = old.saturating_sub(new);
    if spared == 0 {
        return 0;
    }
    let per_day = walk.round_trip(spared) * trips / 1000;
    let season = (world.calendar().days_per_cycle() / 4).max(1);
    let stay = mind.stay.expected(super::today_u32(world), season);
    let stay = super::place::discounted(stay, mind.half_days(rules, season));
    i64::try_from(per_day)
        .unwrap_or(i64::MAX)
        .saturating_mul(stay)
        / 1000
}

/// The look is an occasion of its count of looks (born at its first),
/// worth `gain`, in the circumstances `around`; its count falls when a
/// look brings less than it costs. The news.
fn counted(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &mut Mind),
    (gain, around): (i64, &causes::Perceived),
) -> Vec<News> {
    let Some(rules_causes) = &rules.needs.causes else {
        return Vec::new();
    };
    let day = super::today_u32(world);
    let now = world.tick().0;
    let held = mind
        .counts
        .held
        .iter()
        .position(|c| c.cause == Cause::Act(Act::Look));
    let i = if let Some(i) = held {
        i
    } else {
        mind.counts.held.push(Counted {
            cause: Cause::Act(Act::Look),
            problem: None,
            tally: Tally::default(),
            heard_from: None,
            credit: 0,
            last_done: None,
            spent_since: 0,
            done_since: false,
            spent: 0,
            renewed: day,
            counted: day,
            fresh: false,
        });
        mind.counts.held.len() - 1
    };
    let c = &mut mind.counts.held[i];
    let season = around.season;
    if gain > 0 {
        c.tally
            .live_good(DONE_GOOD, season, u32::try_from(gain).unwrap_or(u32::MAX));
        c.tally.note(DONE_GOOD, around);
    } else {
        // It learnt nothing: an occasion that brought 0.
        c.tally.live_bad(DONE_BAD, season, 0);
        c.tally.note(DONE_BAD, around);
    }
    c.last_done = Some(now);
    c.spent = c
        .spent
        .saturating_add(u32::try_from(LOOK_MINUTES).unwrap_or(u32::MAX));
    (c.renewed, c.counted) = (day, day);
    let c = mind.counts.held[i];
    // Its minutes cost something, never nothing: the currency's grain (a
    // per mille of a day of need, some minutes) rounded up.
    let cost = causes::minutes_permille(world, rules, mind, c.cost_minutes())
        .max(u32::from(c.cost_minutes() > 0));
    if causes::falls_alone(rules_causes, &c.tally, cost) {
        mind.counts.held.remove(i);
        return vec![News::Look {
            body: id,
            step: LookStep::Fell {
                looks: u32::from(c.tally.lived[DONE_GOOD]) + u32::from(c.tally.lived[DONE_BAD]),
            },
            at: now,
        }];
    }
    Vec::new()
}

/// A water it saw only from afar, seen near now (D67: the first use
/// confirms): kept as its own.
pub(super) fn seen_near(mind: &mut Mind, chunk: ChunkPos) {
    mind.far_looks.far_water.remove(&chunk);
}
