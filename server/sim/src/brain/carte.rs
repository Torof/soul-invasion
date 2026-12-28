//! The mental map, lot 1: the routes (D53, amended 4 December 2026; the
//! study `content/ai-reserve/review/vivarium/lot-5/fiche-carte-mentale-2026-12-04.md`,
//! validated by the project lead that day: « une mémoire de trajet… des
//! trajets que je connais par cœur… plus je les fais, mieux je les
//! connais… Vraiment un système à part »).
//!
//! One map a mind, apart from what places are worth (the notebook says
//! « hazelnuts in autumn », the map says « there, by the ford »):
//!
//! - **Landmarks**: points of the world a body lived: its home (each home
//!   it lived at), a water it drank at, a place it gathered at, a ford it
//!   crossed. Each with the times it lived it and the last journée.
//! - **Routes**: a way walked between two landmarks, kept as its elbows
//!   (the points where it turns round water or rock, one every few score
//!   tiles on open ground), with its length, the walk it felt at its pace,
//!   the times walked and the last journée. A route serves both ways.
//! - **The day's thread**: the way walked since the last landmark, a point
//!   every [`TRAIL_STEP_TILES`] (the quick memory of the trip, amended 25
//!   November 2026). Arriving at a landmark, the thread becomes a route
//!   from the landmark it started at, kept coarse; walked again, a route
//!   counts one time more and keeps the shorter of its two ways; then the
//!   thread starts again from the landmark it arrived at.
//! - **A walk by the map**: the points to walk to, one after the other,
//!   to reach a landmark: back along the thread to where it started, or
//!   from a landmark it sees on a clear line, then by routes (the shortest
//!   by their lengths), taken up at the point nearest the end that it sees.
//! - **The single query** (lot 3, the study's § 3.4): can it get there,
//!   which way, at what cost. Seen and clear, straight; a way it knows,
//!   that way; an obstacle kept and no way known, out of reach from here;
//!   else unknown, straight. A place it lived is never walked to across
//!   what it does not see while it knows its way there.
//!
//! - **Obstacles** (lot 2, the study's § 3.2.4 and
//!   `fiche-vu-inatteignable-2026-12-04.md` § 3.1): a walk barred leaves
//!   a landmark where the body stood, with what it saw barring its line
//!   there (water or rock in its view; lot 2b: a walk refused with none
//!   in view keeps nothing) and how far it saw from there: « from there,
//!   water and no passage, as far as I saw ». Not the goal: a goal is out
//!   of reach from here when the line to it crosses water or rock within
//!   the sight of an obstacle kept ([`Carte::bars`]). Tied to the spot:
//!   from the other bank the line crosses nothing it remembers. Crossing
//!   it or going round it never erases it (the project lead, 6 December
//!   2026: « on se souvient de l'eau, on se souvient de l'endroit… c'est
//!   renforcé »): standing on its other side or walking a route across
//!   it lives it again, and the route that crossed it is kept with it as
//!   its passage ([`Carte::passages`]). It fades only by the capacity and
//!   by its age doubted as D67 doubts one's own memory (a season unlived,
//!   fully doubted: it knows nothing of it now). No duration is written.
//!
//! - **Seen** (lot C, 21 December 2026): a way it sees another walk, from
//!   a place it knows to a place it knows or a ford it sees it wade, all
//!   in its sight, is a way it knows, by sight only until it walks it, a
//!   use more once a journée it sees it walked; what it sees run on as one
//!   water or one rock is one thing on its map ([`Carte::watch`],
//!   [`Carte::join`]).
//!
//! Nothing here is told at the fire nor given: everything is lived or
//! seen (lot 4 tells routes and obstacles). The capacity (`carte.landmarks`, `carte.routes`) is an
//! innate limit of the memory, a D30 placeholder; past it the landmark or
//! route used least goes first, the one lived longest ago among equals
//! (the project lead, 6 December 2026: « plus un chemin est utilisé, et
//! plus sa priorité est grande »). Forgetting wears the detail before the
//! gist (the project lead: « garder des éléments clés d'un endroit, mais
//! plus se souvenir du chemin dans son ensemble »): a route forgotten
//! leaves its turns round water or rock as landmarks ([`Kind::Turn`]),
//! forgotten in their turn when they are the least used.

use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;
use std::time::Instant;

use super::{PlaceKey, clear_line, far, seen_clear};
use crate::Blockage;
use crate::map::{Map, Pos, Terrain};

/// The way a body came (D53, amended 25 November 2026, the project lead:
/// "the way home is the way it came"): a point of its walk kept each time
/// it stands this many tiles from the last one kept.
pub(super) const TRAIL_STEP_TILES: i64 = 16;

/// The most points of the day's thread a body keeps, the quick memory of
/// its trip (amended 25 November 2026, the lead's "mémoire rapide du
/// voyage"): 1,024 points of eight bytes, 8 KiB a body away at most,
/// some sixteen thousand tiles of way. Past it, the points whose
/// neighbours see each other along a clear line are let go first
/// ([`thin_way`]), never one whose loss would send the way across water
/// or rock.
pub(super) const TRAIL_MAX: usize = 1024;

/// The points of a bank an obstacle keeps besides its own spot (lot 3b):
/// where else along the way it searched it saw what barred it, a sight
/// apart.
pub(super) const BANK_EYES: usize = 6;

/// The most points of a thread skipped between two elbows kept when it
/// becomes a route ([`coarse`]): an elbow at least every 128 tiles
/// (decided alone, 30 November 2026, for the way between homes).
const COARSE_SKIP: usize = 8;

/// What a landmark is (the study, § 3.1; lot 1: the lived ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A home it lived at: its home now, or one it left.
    Home,
    /// A water it drank at.
    Water,
    /// A place it gathered at.
    Gathered,
    /// A ford it crossed.
    Ford,
    /// Where a walk of it was barred (lot 2): what it saw from there.
    Obstacle,
    /// A turn of a way it no longer holds whole (6 December 2026): where
    /// a route it forgot went round water or rock, its gist.
    Turn,
}

impl Kind {
    /// Its name in the measures.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Water => "water",
            Self::Gathered => "gathered",
            Self::Ford => "ford",
            Self::Obstacle => "obstacle",
            Self::Turn => "turn",
        }
    }
}

/// A point of the world a body lived and keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Landmark {
    /// Its number in this map, never given twice.
    pub id: u32,
    /// What it is.
    pub kind: Kind,
    /// Where it stood there.
    pub at: Pos,
    /// The place square it lies in (`thought.place_tiles`): a landmark of
    /// a kind is one a square.
    pub key: PlaceKey,
    /// The times it arrived there.
    pub times: u32,
    /// The last journée it did.
    pub day: u32,
    /// An obstacle's: what it saw barring the walk (water or rock), and
    /// how far it saw from there then (its sight at that hour, the dark
    /// shortening it).
    pub barred: Option<(Blockage, i32)>,
    /// An obstacle's bank (lot 3b, the project lead's case of seed 503,
    /// person 13, journée 14: the same search along the same river, nine
    /// times in a journée, one point of it kept each time): the other
    /// points of the way it searched from which it saw what barred it,
    /// each with its sight then, a sight apart.
    pub bank: [Option<(Pos, i32)>; BANK_EYES],
    /// An obstacle's passage (6 December 2026): the landmarks at the ends
    /// of the last route it walked across it, the way it found past it.
    pub passage: Option<(u32, u32)>,
    /// An obstacle's: it walked a route past it since it was last barred
    /// there, a way past it it knows ([`Carte::passed`]).
    pub over: bool,
    /// Known by sight only (lot C, 21 December 2026): a ford it saw
    /// another wade, never stood on itself ([`Carte::watch`]).
    pub seen: bool,
    /// A ford's or a water's: where it saw that water from there, and how
    /// far (lot C): its eye for « one water » ([`Carte::join`]).
    pub looked: Option<(Pos, i32)>,
    /// The one water or rock it lies on, as it saw it run (lot C): a
    /// label shared by the landmarks whose water or rock it saw joined
    /// within its eyes' sight ([`Carte::join`]); 0, none yet. Labels are
    /// merged, never split.
    pub water: u32,
    /// An obstacle's: barred there again while a way past it or past its
    /// water was known (lot C): it bars, whatever its water's passages,
    /// until a route of it goes past it ([`Landmark::crossed`]).
    pub again: bool,
}

impl Landmark {
    /// An obstacle's eyes: its spot and the points of its bank, each
    /// with its sight then and its last journée; none for another
    /// landmark.
    fn eyes(&self) -> impl Iterator<Item = Obstacle> + '_ {
        self.barred.into_iter().flat_map(move |(_, sight)| {
            std::iter::once((self.at, sight))
                .chain(self.bank.iter().flatten().copied())
                .map(move |(at, sight)| (at, sight, self.day))
        })
    }

    /// Whether `p` stands on its other side: one of its eyes, near
    /// enough, sees water or rock between it and `p`.
    fn beyond(&self, map: &Map, p: Pos) -> bool {
        self.eyes().any(|(at, sight, _)| {
            near_box(at, sight, (p, p)) && !seen_clear(map, &[(at, sight)], (at, p))
        })
    }

    /// Whether one of its eyes sees water or rock across the line
    /// `(a, b)`, its age aside.
    fn sees_across(&self, map: &Map, (a, b): (Pos, Pos)) -> bool {
        self.eyes().any(|(at, sight, _)| {
            near_box(at, sight, (a, b)) && !seen_clear(map, &[(at, sight)], (a, b))
        })
    }

    /// Whether this obstacle is crossed (lot C): a route of its went
    /// past it since it was last barred there (6 December 2026), or it
    /// knows a way past the one water or rock it lies on (`passed`,
    /// [`Carte::passed_waters`]) and was not barred there again since.
    fn crossed(&self, passed: &[u32]) -> bool {
        self.over || (self.water != 0 && !self.again && passed.binary_search(&self.water).is_ok())
    }

    /// What it lies on, for « one water » (lot C): a ford or a water it
    /// drank at lies on water; an obstacle on what barred it, water or
    /// rock; another landmark on nothing.
    fn thing(&self) -> Option<Blockage> {
        match (self.kind, self.barred) {
            (Kind::Ford | Kind::Water, _) => Some(Blockage::Water),
            (Kind::Obstacle, Some((cause @ (Blockage::Water | Blockage::Rock), _))) => Some(cause),
            _ => None,
        }
    }

    /// Where it saw what it lies on from, each with how far (lot C): an
    /// obstacle's eyes, a ford's or a water's look.
    fn looks(&self) -> Vec<(Pos, i32)> {
        if self.barred.is_some() {
            return self.eyes().map(|(at, sight, _)| (at, sight)).collect();
        }
        self.looked.into_iter().collect()
    }
}

/// A map's obstacles, apart from it ([`Carte::obstacles`]).
pub(super) struct Obstacles(Vec<Obstacle>);

/// An obstacle's eye as [`Landmark::eyes`] gives it.
type Obstacle = (Pos, i32, u32);

impl Obstacles {
    /// As [`Carte::bars`].
    pub(super) fn bars(&self, map: &Map, line: (Pos, Pos), when: (u32, u32)) -> bool {
        bars(self.0.iter().copied(), map, line, when)
    }
}

/// Whether the line `(here, to)` crosses water or rock within the sight
/// of one of `obstacles` (spot, sight, last journée) not fully doubted by
/// `today`, a season of `season_days` ([`Carte::bars`]).
fn bars(
    obstacles: impl Iterator<Item = Obstacle>,
    map: &Map,
    line: (Pos, Pos),
    when: (u32, u32),
) -> bool {
    bars_until(obstacles, map, line, when).0
}

/// [`bars`], and the first journée its answer may change: the first an
/// obstacle it read is fully doubted (`u32::MAX`, none). Its other
/// obstacles stay out: fully doubted already, or too far to see the
/// line.
fn bars_until(
    obstacles: impl Iterator<Item = Obstacle>,
    map: &Map,
    (here, to): (Pos, Pos),
    (today, season_days): (u32, u32),
) -> (bool, u32) {
    let mut eyes = Vec::new();
    let mut until = u32::MAX;
    for (at, sight, day) in obstacles {
        if today.saturating_sub(day) >= season_days.max(1) {
            continue;
        }
        // What it saw from there: water or rock across the line, near or
        // farther than what stopped it.
        if near_box(at, sight, (here, to)) {
            eyes.push((at, sight));
            until = until.min(day.saturating_add(season_days.max(1)));
        }
    }
    (
        !eyes.is_empty() && !seen_clear(map, &eyes, (here, to)),
        until,
    )
}

/// Why an obstacle a body kept is let go (lot 2), for the measures.
/// Crossing it or going round it lets nothing go (6 December 2026: before,
/// standing beyond it or walking a route across it erased it, 3,178 of
/// the 4,785 obstacles let go in a run, seed 503).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fade {
    /// Its map was full: used least, it went first.
    Room,
    /// Unlived for a season, fully doubted (D67): it knows nothing of it
    /// now.
    Doubt,
}

impl Fade {
    /// Its name in the measures.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Doubt => "doubt",
        }
    }
}

/// What its map lived besides an obstacle let go (6 December 2026), for
/// the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapNews {
    /// An obstacle crossed or gone round: lived again, kept.
    Crossed,
    /// A route forgotten, leaving `turns` of its turns as landmarks.
    Forgot {
        /// The turns it kept.
        turns: u32,
    },
    /// What it learnt by seeing others walk, or walked of it (lot C).
    Seen(Seen),
}

/// What a map learnt by sight (lot C, 21 December 2026), for the
/// measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Seen {
    /// A route it saw another walk, new to its map.
    RouteNew,
    /// A route it knew, seen walked again on a journée it had not.
    RouteAgain,
    /// A ford it saw another wade, new to its map.
    FordNew,
    /// A ford it knew, seen waded again on a journée it had not.
    FordAgain,
    /// A route or a ford it knew by sight only, walked or stood on.
    Walked,
    /// Two of its waters or rocks known as one.
    Joined,
}

impl Seen {
    /// Every kind, in the order of the measures.
    pub const ALL: [Self; 6] = [
        Self::RouteNew,
        Self::RouteAgain,
        Self::FordNew,
        Self::FordAgain,
        Self::Walked,
        Self::Joined,
    ];

    /// Its name in the measures.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::RouteNew => "route_new",
            Self::RouteAgain => "route_again",
            Self::FordNew => "ford_new",
            Self::FordAgain => "ford_again",
            Self::Walked => "walked",
            Self::Joined => "joined",
        }
    }
}

/// What a map keeps within: at most so many landmarks and routes, its
/// home's square kept whatever its use, its squares so many tiles wide
/// (`thought.place_tiles`).
pub(super) type Keep = ((usize, usize), PlaceKey, i32);

/// What a walk barred made of its map (lot 2), for the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Barred {
    /// What barred it.
    pub cause: Blockage,
    /// The obstacle was new: no obstacle of its in that square before.
    pub new: bool,
}

/// A way walked between two landmarks, kept as its elbows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Route {
    /// The landmarks it joins, by number: the way runs from the first.
    pub ends: (u32, u32),
    /// The elbows between them, from the first end.
    pub elbows: Vec<Pos>,
    /// Its length along the elbows, in tiles.
    pub tiles: u32,
    /// The time it walked it the last time on the way it keeps, as it
    /// lived it (the way home is the way lived, 17 December 2026: before,
    /// its length times its pace, never lived and never read): the
    /// thousandths of the tiles a rested body walks in that time on the
    /// reference ground ([`Carte::walking`]), its stops not counted.
    pub lived: u64,
    /// The times it walked it.
    pub times: u32,
    /// The last journée it did.
    pub day: u32,
    /// Known by sight only (lot C, 21 December 2026): a way it saw
    /// another walk, never walked itself; its uses counted once a
    /// journée it saw it walked ([`Carte::watch`]).
    pub seen: bool,
}

/// Where a walk by the map goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    /// A home, by where it lies.
    Home(Pos),
    /// A place of its notebook.
    Place(PlaceKey),
    /// Any other spot in a square it lived (lot 3): a water it drank
    /// at, food lying, a bush, by where it lies.
    Spot(Pos),
}

/// A walk by the map: the points to walk to, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Walk {
    /// Where it goes.
    pub goal: Goal,
    /// The points, the goal's landmark last.
    pub points: Vec<Pos>,
    /// The point it walks to now.
    pub next: usize,
    /// How many of the first points are points of its thread, walked
    /// back.
    pub thread: usize,
    /// How long it is as its map chose it, in tiles (lot 3c): to its
    /// entry, straight or back along its thread, then each route as long
    /// as it walked it.
    pub tiles: u64,
}

impl Walk {
    /// The point it walks to now, if any is left.
    pub fn point(&self) -> Option<Pos> {
        self.points.get(self.next).copied()
    }
}

/// What an arrival at a landmark made of the thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Learnt {
    /// The landmark's kind.
    pub kind: Kind,
    /// The landmark arrived at was new.
    pub new_landmark: bool,
    /// A route was walked: `Some(true)` one it knew, walked again;
    /// `Some(false)` a new one; `None` none (it came back where it
    /// started, or knew no landmark it started from).
    pub route: Option<bool>,
}

/// The bytes a map takes on the heap, part by part ([`Carte::bytes`], a
/// measure).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct MapBytes {
    /// Its landmarks' room, bank eyes included.
    pub landmarks: u64,
    /// Of them, the bank eyes every landmark carries, an obstacle's or not.
    pub bank: u64,
    /// The landmarks that are obstacles, whose bank eyes serve (a count).
    pub obstacles: u64,
    /// Its routes with their elbows.
    pub routes: u64,
    /// The day's thread and the walk it walks.
    pub thread: u64,
    /// The memos of what it asked.
    pub memos: u64,
}

/// What a map holds, for the measures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Size {
    /// Landmarks.
    pub landmarks: u32,
    /// Of them, obstacles (lot 2).
    pub obstacles: u32,
    /// Routes.
    pub routes: u32,
    /// Routes walked more than once.
    pub redone: u32,
    /// The most times one route was walked.
    pub most_times: u32,
    /// Elbows over all routes.
    pub elbows: u32,
    /// Points of the day's thread.
    pub thread: u32,
    /// Bytes the map takes, its vectors' contents.
    pub bytes: u64,
}

/// A walk of another it watches (lot C, 21 December 2026): from the
/// last landmark of its own map it saw that body arrive at, the points
/// it saw it walk since, a point each [`TRAIL_STEP_TILES`], and the time
/// it saw it walk, as [`Route::lived`] counts it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Watched {
    /// Whom it watches.
    who: u32,
    /// The landmark it saw it arrive at last, if any.
    from: Option<u32>,
    /// The points it saw it walk since.
    points: Vec<Pos>,
    /// The time it saw it walk since.
    walked: u64,
    /// The tick it last saw it step, while it walks.
    last: Option<u64>,
}

/// The map of one mind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Carte {
    marks: Vec<Landmark>,
    routes: Vec<Route>,
    next_id: u32,
    /// The landmark the day's thread started from.
    from: Option<u32>,
    /// The day's thread: the way walked since `from`, a point each
    /// [`TRAIL_STEP_TILES`], its loops cut.
    thread: Vec<Pos>,
    /// The time walked from `from` to each point of the thread, as
    /// [`Route::lived`] counts it (the way home is the way lived, 17
    /// December 2026), its loops cut with their points.
    thread_lived: Vec<u32>,
    /// The time walked along the thread from `from` to where it stands,
    /// as [`Route::lived`] counts it ([`Carte::walking`]), from where it
    /// left the step around `from`.
    walked: u64,
    /// The walk by the map it walks now.
    pub(super) walk: Option<Walk>,
    /// The obstacles let go since last read, and why, for the measures
    /// ([`Carte::faded`]).
    faded: Vec<Fade>,
    /// What else it lived since last read, for the measures
    /// ([`Carte::map_news`]).
    map_news: Vec<MapNews>,
    /// Bumped each time an obstacle is kept, lived again or let go: the
    /// answers of [`Carte::bars`] kept in `memo` hold while it holds.
    lived: u32,
    /// The last answers of [`Carte::bars`] (lot 3): a body asks the same
    /// lines again and again while it stands and works; nothing it lived
    /// changed, the answer is the same.
    memo: Memo<bool, MEMO_SETS>,
    /// The same for [`Carte::knows_water`] (keep what is read, 7 December
    /// 2026).
    memo_water: Memo<bool, WATER_SETS>,
    /// The same for [`Carte::barred_by`] (keep what is read, 7 December
    /// 2026).
    memo_by: Memo<Option<Blockage>, BY_SETS>,
    /// The landmarks its way reaches from where it stood when last asked
    /// ([`Carte::leads_to`]), for that tick and that map.
    leads: Leads,
    /// Its ways from where it stood when last asked ([`Carte::way`]), for
    /// that tick; let go whenever the map changes (lot 3d).
    ways: Ways,
    /// Its ways from one landmark to every other by its routes, and its
    /// learnt detour ([`Carte::between`], [`Carte::detour_permille`]),
    /// kept while the map holds (lot A of the search for food, 5 December
    /// 2026: a choice weighs the walk home from every place it knows).
    from_mark: FromMark,
    /// Bumped by what is new on its map: a landmark or an obstacle it did
    /// not keep, a route it did not know or a shorter one (lot 3e): what
    /// a search given up waits for ([`Carte::news`]).
    news: u32,
    /// The landmark it lived in each square ([`Carte::lived_in`]), kept
    /// while its landmarks hold (the light brain, 5 December 2026: a
    /// choice asks it three times of each place it knows).
    lived_index: LivedIndex,
    /// Bumped by every change of its landmarks, routes or thread: what
    /// the ways kept from where it stood ([`Ways`], [`Leads`]) were found
    /// with (the light brain, 5 December 2026).
    shape: Shape,
    /// Each landmark's routes ([`Carte::neighbours`]), kept while its
    /// landmarks and routes hold.
    neighbours: Neighbours,
    /// The edges of the land it saw ([`Carte::see_edges`]), a bit a side.
    edges: u8,
    /// The walks of others it watches now (lot C, [`Carte::watch`]).
    watched: Vec<Watched>,
    /// The next label of « one water » ([`Landmark::water`]).
    next_water: u32,
    /// Where its landmarks saw what they lie on ([`Seeds`]).
    seeds: Seeds,
    /// What it saw run on from where, the last times asked ([`Runs`]).
    runs: Runs,
    /// What its room and its shortest ways cost (a measure, [`MapCost`]).
    pub(super) cost: MapCost,
}

/// What a map's room and its shortest ways cost (keep what is read, 7
/// December 2026: the audit of what grows saw full maps let a route go
/// about nine times a person-journée, each time throwing away the
/// shortest ways found): a measure, read by no rule, taken by the brains
/// ([`super::Brains`]'s cost). Not cloned with the map, not compared.
#[derive(Debug, Default)]
pub(super) struct MapCost {
    /// Routes and landmarks let go to make room.
    pub evicted: Cell<u64>,
    /// Of the shortest ways found from a landmark and from where it stood,
    /// those held when its landmarks or routes changed, thrown away.
    pub thrown: Cell<u64>,
    /// Of them, those thrown away by making room (the 7 December 2026
    /// run: none, the landmark or route new to it threw them first).
    pub thrown_by_room: Cell<u64>,
    /// Wall time making room, in nanoseconds.
    pub room_ns: Cell<u64>,
    /// Shortest ways searched by its routes.
    pub paths: Cell<u64>,
    /// Wall time searching them, in nanoseconds.
    pub paths_ns: Cell<u64>,
}

impl Clone for MapCost {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for MapCost {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for MapCost {}

impl MapCost {
    /// A search of shortest ways begun: timed until the guard drops.
    fn path(&self) -> PathTimer<'_> {
        self.paths.set(self.paths.get() + 1);
        PathTimer {
            cost: self,
            started: Instant::now(),
        }
    }
}

/// Times a search of shortest ways ([`MapCost::path`]).
struct PathTimer<'a> {
    cost: &'a MapCost,
    started: Instant,
}

impl Drop for PathTimer<'_> {
    fn drop(&mut self) {
        let ns = super::cost::since(self.started);
        self.cost.paths_ns.set(self.cost.paths_ns.get() + ns);
    }
}

/// The side of the land at x = 0 ([`Carte::see_edges`]).
const EDGE_X_LOW: u8 = 1;
/// The side at y = 0.
const EDGE_Y_LOW: u8 = 2;
/// The side at the map's last column.
const EDGE_X_HIGH: u8 = 4;
/// The side at the map's last row.
const EDGE_Y_HIGH: u8 = 8;

/// Each landmark's routes, by index: the route and the landmark at its
/// other end (a cache, as [`Memo`]; the cost study of 6 December 2026:
/// before, read again at every search of its ways, 226,279 times in a
/// run, a landmark looked up at each end of each route).
#[derive(Debug, Clone, Default)]
struct Neighbours(RefCell<Option<(usize, Arc<Routes>)>>);

/// Each landmark's routes, by index ([`Neighbours`]).
type Routes = Vec<Vec<(usize, usize)>>;

impl PartialEq for Neighbours {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Neighbours {}

/// A count of the changes of a map ([`Carte::shape`]): what its caches
/// were found with. Two maps are the same whatever their counts.
#[derive(Debug, Clone, Copy, Default)]
struct Shape(u32);

impl PartialEq for Shape {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Shape {}

/// The landmarks it lived, by square: `(key, kind, id)` sorted, its
/// obstacles out (a cache, as [`Memo`]).
#[derive(Debug, Clone, Default)]
struct LivedIndex(RefCell<Option<Arc<Lived>>>);

/// The landmarks lived, `(key, kind, id)` sorted ([`LivedIndex`]).
type Lived = Vec<(PlaceKey, Kind, u32)>;

impl PartialEq for LivedIndex {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for LivedIndex {}

/// What [`Carte::way`] found from where it stood, seeing that far, while
/// its map holds (lot 3d, for a tick; the light brain, 5 December 2026:
/// for as long as nothing of it changed, the same answer;
/// a thought asking the way to each water it knows read every point of
/// every route and searched its whole map once a water): the entries and
/// the points of routes it saw, and the shortest way to every landmark.
/// A cache, as [`Memo`]: let go by every change of the map.
#[derive(Debug, Clone, Default)]
struct Ways(RefCell<Option<Arc<Reached>>>);

/// One answer kept by [`Ways`].
#[derive(Debug)]
struct Reached {
    here: Pos,
    /// How far it saw from there: what it sees from a spot is its sight
    /// there ([`Carte::way`]'s `sees`).
    view: u64,
    /// The map's [`Carte::shape`] then.
    shape: u32,
    /// The points of routes it saw: the landmark at the end, the tiles to
    /// it, and the route, the elbow and which end.
    onto: Vec<(usize, u64, (usize, usize, bool))>,
    /// Each landmark's shortest way: its tiles, the landmark and route
    /// before it, whether its entry was by the thread.
    cost: Vec<u64>,
    via: Vec<Option<(usize, usize)>>,
    by_thread: Vec<bool>,
}

/// What [`Carte::between`] and [`Carte::detour_permille`] found last: the
/// landmark the ways start from and each landmark's time by its routes,
/// the learnt detour, and the time it lived a tile of straight line
/// ([`Carte::lived_permille`]). A cache, as [`Ways`]: let go by every change of
/// the map.
#[derive(Debug, Clone, Default)]
struct FromMark(RefCell<FromMarkKept>);

/// The ways from a landmark, the learnt detour, the time a tile of
/// straight line took ([`FromMark`]).
type FromMarkKept = (Option<FromLandmark>, Option<u64>, Option<Option<u64>>);

/// The tiles from one landmark (its index) to every other.
type FromLandmark = (usize, Arc<Vec<u64>>);

/// Where a landmark saw what it lies on ([`seed`]), by what that is
/// (water or not), its spot and its reach (the lightening pass, 22
/// December 2026: found anew at each arrival, a twelfth of a run): the
/// land's water and rock never change, the answer holds. Two maps are the
/// same whatever they keep here.
#[derive(Debug, Clone, Default)]
struct Seeds(HashMap<(bool, Pos, i32), Option<Pos>, BuildHasherDefault<TileHash>>);

/// The answers [`Seeds`] keeps before it is emptied.
const SEEDS_KEPT: usize = 4_096;

impl PartialEq for Seeds {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Seeds {}

impl Seeds {
    /// [`seed`] of `thing` around `at` within `sight`, kept.
    fn of(&mut self, map: &Map, thing: Blockage, at: Pos, sight: i32) -> Option<Pos> {
        let key = (thing == Blockage::Water, at, sight);
        if let Some(&found) = self.0.get(&key) {
            return found;
        }
        let found = seed(map, thing, at, sight);
        if self.0.len() >= SEEDS_KEPT {
            self.0.clear();
        }
        self.0.insert(key, found);
        found
    }
}

/// What [`seen_run`] answered the last times it was asked, by what was
/// asked (the lightening pass, 28 December 2026: of 74,705 runs followed
/// in a run of 48 journées, nearly half asked again what one before had,
/// the same water from the same tile under the same looks, a body
/// arriving again where it stood): the land's water and rock never
/// change (terrain is made from the seed and nothing edits it outside
/// tests), the answer holds. Two maps are the same whatever they keep
/// here.
#[derive(Debug, Clone, Default)]
struct Runs(Vec<RunKept>);

/// One question asked of [`seen_run`] and what it answered.
#[derive(Debug, Clone)]
struct RunKept {
    /// Water, or rock.
    water: bool,
    /// The tile it ran from.
    from: Pos,
    /// The looks it ran under, in order, each once: a run is the same
    /// whatever the order its looks are given in.
    eyes: Vec<(Pos, i32)>,
    /// The tiles asked about, and whether each is of the run.
    spots: Vec<(Pos, bool)>,
}

/// The questions [`Runs`] keeps, the oldest dropped first (« réglé »).
const RUNS_KEPT: usize = 16;

impl PartialEq for Runs {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Runs {}

impl Runs {
    /// Whether each of `spots` is of the run of `thing` from `from`
    /// under the looks `region` ([`seen_run`] and [`Run::has`]; none for
    /// no spot), kept: the run is followed only for a question not asked
    /// before, or a spot not asked about.
    fn has(
        &mut self,
        map: &Map,
        thing: Blockage,
        from: Pos,
        region: &[(Pos, i32)],
        spots: &[Option<Pos>],
    ) -> Vec<bool> {
        let water = thing == Blockage::Water;
        let mut eyes = region.to_vec();
        eyes.sort_unstable();
        eyes.dedup();
        let at = self
            .0
            .iter()
            .position(|r| r.water == water && r.from == from && r.eyes == eyes);
        if let Some(kept) = at.map(|i| &self.0[i]) {
            let known: Option<Vec<bool>> = spots
                .iter()
                .map(|spot| match spot {
                    None => Some(false),
                    Some(p) => kept.spots.iter().find(|(q, _)| q == p).map(|&(_, of)| of),
                })
                .collect();
            if let Some(known) = known {
                return known;
            }
        }
        let run = seen_run(map, thing, from, &eyes);
        let found: Vec<bool> = spots
            .iter()
            .map(|spot| spot.is_some_and(|p| run.has(p)))
            .collect();
        let at = at.unwrap_or_else(|| {
            if self.0.len() >= RUNS_KEPT {
                self.0.remove(0);
            }
            self.0.push(RunKept {
                water,
                from,
                eyes,
                spots: Vec::new(),
            });
            self.0.len() - 1
        });
        let kept = &mut self.0[at];
        for (spot, &of) in spots.iter().zip(&found) {
            if let Some(p) = *spot
                && !kept.spots.iter().any(|&(q, _)| q == p)
            {
                kept.spots.push((p, of));
            }
        }
        found
    }
}

impl PartialEq for FromMark {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for FromMark {}

impl PartialEq for Ways {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Ways {}

/// What [`Carte::leads_to`] answered last: where from, the tick, the
/// map's shape then, and each landmark reached (a cache, as [`Memo`]).
#[derive(Debug, Clone, Default)]
struct Leads(RefCell<Option<Led>>);

/// One answer of [`Carte::leads_to`]: where from, how far it saw, the
/// map's shape then ([`Carte::shape`] and its obstacles lived), and each
/// landmark reached.
type Led = (Pos, u64, (u32, u32), Vec<bool>);

impl PartialEq for Leads {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Leads {}

/// Answers of [`Carte::bars`] (and of [`Carte::knows_water`] and
/// [`Carte::barred_by`], keep what is read, 7 December 2026: before,
/// worked out again at each question), each with the line, the journées
/// it holds for and the map's `lived` count it was given for (a cache: two
/// maps holding the same landmarks are the same whatever they remember of
/// their answers), in `SETS` sets.
#[derive(Debug, Clone)]
struct Memo<T, const SETS: usize>(RefCell<Vec<Option<Answer<T>>>>);

impl<T, const SETS: usize> Default for Memo<T, SETS> {
    fn default() -> Self {
        Self(RefCell::new(Vec::new()))
    }
}

/// One answer kept by [`Memo`].
#[derive(Debug, Clone, Copy)]
struct Answer<T> {
    line: (Pos, Pos),
    /// The journées it holds for, `from` to `until` excluded: from the
    /// journée it was given to the first one an obstacle it read is fully
    /// doubted (the cost study of 6 December 2026: before, the answer was
    /// let go each journée, and it changed twice in 250,487 askings).
    from: u32,
    until: u32,
    /// The season, in journées, it was given with.
    season: u32,
    lived: u32,
    value: T,
}

/// The sets of answers of [`Carte::bars`] a [`Memo`] keeps (the cost
/// study of 6 December 2026: with 64 answers, 3.7 million of 10.6 million
/// were asked again after another line had taken their place, the same
/// journée, the same map).
const MEMO_SETS: usize = 256;

/// The sets of answers of [`Carte::knows_water`]: asked after the line is
/// found barred by nothing it keeps, or its known way is longer than the
/// line, fewer lines than [`Carte::bars`].
const WATER_SETS: usize = 64;

/// The sets of answers of [`Carte::barred_by`]: a measure's, asked when a
/// walk is barred.
const BY_SETS: usize = 16;

/// The answers of one set: a new answer takes the place of its set's
/// oldest.
const MEMO_WAYS: usize = 4;

impl<T, const SETS: usize> PartialEq for Memo<T, SETS> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T, const SETS: usize> Eq for Memo<T, SETS> {}

impl<T, const SETS: usize> Memo<T, SETS> {
    /// The bytes its answers take (a measure).
    fn bytes(&self) -> usize {
        self.0.borrow().capacity() * size_of::<Option<Answer<T>>>()
    }
}

impl<T: Copy, const SETS: usize> Memo<T, SETS> {
    /// The first slot of the line's set.
    fn set((a, b): (Pos, Pos)) -> usize {
        let h = [a.x, a.y, b.x, b.y].iter().fold(0x9e37_79b9_u32, |h, &v| {
            (h ^ v.cast_unsigned()).wrapping_mul(0x0100_0193)
        });
        usize::try_from(h >> 16).unwrap_or(0) % SETS * MEMO_WAYS
    }

    fn get(&self, line: (Pos, Pos), (today, season): (u32, u32), lived: u32) -> Option<T> {
        let memo = self.0.borrow();
        let set = Self::set(line);
        memo.get(set..set + MEMO_WAYS)?
            .iter()
            .flatten()
            .find(|a| {
                a.line == line
                    && a.lived == lived
                    && a.season == season
                    && (a.from..a.until).contains(&today)
            })
            .map(|a| a.value)
    }

    fn put(&self, answer: Answer<T>) {
        let mut memo = self.0.borrow_mut();
        if memo.is_empty() {
            memo.resize(SETS * MEMO_WAYS, None);
        }
        let set = Self::set(answer.line);
        let ways = &mut memo[set..set + MEMO_WAYS];
        // An answer of the same line, out of date, gives its place;
        // else the oldest goes.
        let end = ways
            .iter()
            .position(|a| a.is_some_and(|a| a.line == answer.line))
            .unwrap_or(MEMO_WAYS - 1);
        ways[..=end].rotate_right(1);
        ways[0] = Some(answer);
    }
}

impl Carte {
    /// Its lists that can grow, summed into `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    /// The bytes it takes on the heap, part by part (a measure, the
    /// well's lot 1, 9 December 2026): its landmarks (of them, the bank
    /// eyes every landmark carries), its routes with their elbows, the
    /// day's thread and the walk, and the memos it keeps of what it asked
    /// ([`Carte::bars`], [`Carte::knows_water`], [`Carte::barred_by`],
    /// the leads, the ways, the ways from a landmark, the lived index and
    /// the neighbours).
    pub(super) fn bytes(&self) -> MapBytes {
        let pos = size_of::<Pos>();
        let landmarks = self.marks.capacity() * size_of::<Landmark>();
        let bank = self.marks.capacity() * size_of::<[Option<(Pos, i32)>; BANK_EYES]>();
        let routes = self.routes.capacity() * size_of::<Route>()
            + self
                .routes
                .iter()
                .map(|r| r.elbows.capacity() * pos)
                .sum::<usize>();
        let thread = self.thread.capacity() * pos
            + self.thread_lived.capacity() * size_of::<u32>()
            + self.walk.as_ref().map_or(0, |w| w.points.capacity() * pos);
        let arc = 2 * size_of::<usize>();
        let memos = self.memo.bytes()
            + self.memo_water.bytes()
            + self.memo_by.bytes()
            + self
                .leads
                .0
                .borrow()
                .as_ref()
                .map_or(0, |led| led.3.capacity())
            + self.ways.0.borrow().as_ref().map_or(0, |r| {
                arc + size_of::<Reached>()
                    + r.onto.capacity() * size_of::<(usize, u64, (usize, usize, bool))>()
                    + r.cost.capacity() * size_of::<u64>()
                    + r.via.capacity() * size_of::<Option<(usize, usize)>>()
                    + r.by_thread.capacity()
            })
            + self.from_mark.0.borrow().0.as_ref().map_or(0, |(_, v)| {
                arc + size_of::<Vec<u64>>() + v.capacity() * size_of::<u64>()
            })
            + self.lived_index.0.borrow().as_ref().map_or(0, |l| {
                arc + size_of::<Lived>() + l.capacity() * size_of::<(PlaceKey, Kind, u32)>()
            })
            + self.neighbours.0.borrow().as_ref().map_or(0, |(_, r)| {
                arc + size_of::<Routes>()
                    + r.capacity() * size_of::<Vec<(usize, usize)>>()
                    + r.iter()
                        .map(|n| n.capacity() * size_of::<(usize, usize)>())
                        .sum::<usize>()
            });
        let n = |b: usize| u64::try_from(b).unwrap_or(u64::MAX);
        MapBytes {
            landmarks: n(landmarks),
            bank: n(bank),
            obstacles: n(self.marks.iter().filter(|m| m.barred.is_some()).count()),
            routes: n(routes),
            thread: n(thread),
            memos: n(memos),
        }
    }

    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        let obstacles = self
            .marks
            .iter()
            .filter(|m| m.kind == Kind::Obstacle)
            .count();
        inv.add("mind/carte/landmarks", self.marks.len() - obstacles);
        inv.add("mind/carte/obstacles", obstacles);
        inv.add("mind/carte/routes", self.routes.len());
        inv.add(
            "mind/carte/route_elbows",
            self.routes.iter().map(|r| r.elbows.len()).sum(),
        );
        inv.add("mind/carte/thread", self.thread.len());
        inv.add("events/mind/carte/faded", self.faded.len());
        inv.add("events/mind/carte/map_news", self.map_news.len());
    }

    /// The land's edge seen from `at`, `sight` tiles around it, on a map
    /// whose last tile is `last` (lot C of the wakes, 6 December 2026):
    /// land it sees it cannot enter, kept like an obstacle it never
    /// crosses, and never let go (the land does not move). Before, a body
    /// looking for food the way it knew least aimed beyond the edge again
    /// and again, its leg cut at the edge: it went to and fro along it
    /// (map C′, seed 520, person 24, journée 65).
    pub(super) fn see_edges(&mut self, at: Pos, sight: i32, last: Pos) {
        let sides = [
            (at.x - sight <= 0, EDGE_X_LOW),
            (at.y - sight <= 0, EDGE_Y_LOW),
            (at.x + sight >= last.x, EDGE_X_HIGH),
            (at.y + sight >= last.y, EDGE_Y_HIGH),
        ];
        for (seen, side) in sides {
            if seen {
                self.edges |= side;
            }
        }
    }

    /// Whether `aim` lies beyond an edge of the land it saw, on a map
    /// whose last tile is `last` ([`Carte::see_edges`]).
    pub(super) fn beyond_edge(&self, aim: Pos, last: Pos) -> bool {
        (self.edges & EDGE_X_LOW != 0 && aim.x < 0)
            || (self.edges & EDGE_Y_LOW != 0 && aim.y < 0)
            || (self.edges & EDGE_X_HIGH != 0 && aim.x > last.x)
            || (self.edges & EDGE_Y_HIGH != 0 && aim.y > last.y)
    }

    /// The map changed: the ways found from where it stood are let go
    /// (lot 3d).
    fn changed(&mut self) {
        let held = self.held_ways();
        self.cost.thrown.set(self.cost.thrown.get() + held);
        self.moved();
        *self.from_mark.0.get_mut() = (None, None, None);
        *self.lived_index.0.get_mut() = None;
        *self.neighbours.0.get_mut() = None;
    }

    /// How many shortest ways it holds found: from a landmark, from where
    /// it stood (a measure, [`MapCost`]).
    fn held_ways(&mut self) -> u64 {
        u64::from(self.from_mark.0.get_mut().0.is_some())
            + u64::from(self.ways.0.get_mut().is_some())
    }

    /// Its thread changed, its landmarks and routes did not (the light
    /// brain, 5 December 2026): the ways from where it stood are let go,
    /// the ways between its landmarks ([`Carte::between`]) and the
    /// landmark of each square kept. Before, each step it walked let them
    /// all go.
    fn moved(&mut self) {
        *self.ways.0.get_mut() = None;
        *self.leads.0.get_mut() = None;
        self.shape = Shape(self.shape.0.wrapping_add(1));
    }

    /// How long the way by its routes from the landmark `from` to the
    /// landmark `to` took it, as it lived each route ([`Route::lived`]),
    /// with where each stands (lot A of the search for food, 5 December
    /// 2026: the walk home from a place, the routes walked either way; by
    /// their time lived since 17 December 2026, the shortest in time).
    /// The ways from `from` to every landmark are found once while the
    /// map holds. `None`: no way it knows.
    pub(super) fn between(&self, from: u32, to: u32) -> Option<(u64, Pos, Pos)> {
        let (a, b) = (self.index(from)?, self.index(to)?);
        let kept = self
            .from_mark
            .0
            .borrow()
            .0
            .as_ref()
            .filter(|(at, _)| *at == a)
            .map(|(_, cost)| Arc::clone(cost));
        let cost = kept.unwrap_or_else(|| {
            let cost = Arc::new(self.shortest_all(&[(a, 0, false)], |r| r.lived).0);
            self.from_mark.0.borrow_mut().0 = Some((a, Arc::clone(&cost)));
            cost
        });
        let tiles = cost[b];
        (tiles != u64::MAX).then(|| (tiles, self.marks[a].at, self.marks[b].at))
    }

    /// Its ways from `here` at the tick `now`, by what it `sees` (lot 3d,
    /// [`Carte::way`]): found once a tick and a place while the map holds,
    /// the shortest way to every landmark at once.
    fn reached(&self, (here, view): (Pos, u64), sees: &dyn Fn(Pos) -> bool) -> Arc<Reached> {
        if let Some(r) = self.ways.0.borrow().as_ref()
            && (r.here, r.view, r.shape) == (here, view, self.shape.0)
        {
            return Arc::clone(r);
        }
        let reached = Arc::new(self.reach_all((here, view), sees, true));
        *self.ways.0.borrow_mut() = Some(Arc::clone(&reached));
        reached
    }

    /// Its ways from `here` by what it `sees`, and back along its thread
    /// when `thread` ([`Carte::reached`], uncached).
    fn reach_all(
        &self,
        (here, view): (Pos, u64),
        sees: &dyn Fn(Pos) -> bool,
        thread: bool,
    ) -> Reached {
        // Entries: by the thread to its start, or straight to a landmark
        // seen.
        let mut entries = Vec::new();
        if thread && let Some(i) = self.from.and_then(|id| self.index(id)) {
            let mut back = vec![here];
            back.extend(self.thread.iter().rev());
            back.push(self.marks[i].at);
            entries.push((i, u64::from(length(&back)), true));
        }
        for (i, m) in self.marks.iter().enumerate() {
            if m.barred.is_none() && sees(m.at) {
                entries.push((i, u64::from(dist(here, m.at)), false));
            }
        }
        // A point of a route it sees: along the route to each end, the
        // way the route was walked.
        let mut onto: Vec<(usize, u64, (usize, usize, bool))> = Vec::new();
        for (r, route) in self.routes.iter().enumerate() {
            let (Some(a), Some(b)) = (self.index(route.ends.0), self.index(route.ends.1)) else {
                continue;
            };
            let mut along = 0_u64;
            let mut before = self.marks[a].at;
            for (k, &e) in route.elbows.iter().enumerate() {
                along += u64::from(dist(before, e));
                before = e;
                if sees(e) {
                    let to_a = along.min(u64::from(route.tiles));
                    let to_b = u64::from(route.tiles) - to_a;
                    let near = u64::from(dist(here, e));
                    onto.push((a, near + to_a, (r, k, false)));
                    onto.push((b, near + to_b, (r, k, true)));
                }
            }
        }
        entries.extend(onto.iter().map(|&(i, c, _)| (i, c, false)));
        let (cost, via, by_thread) = self.shortest_all(&entries, |r| u64::from(r.tiles));
        Reached {
            here,
            view,
            shape: self.shape.0,
            onto,
            cost,
            via,
            by_thread,
        }
    }

    /// How long the way by its map from `here` at the tick `now` to the
    /// landmark `to` is, as [`Carte::way`] measures it (its `tiles`), and
    /// where that landmark stands; `None`: no way it knows (lot 3d: the
    /// same answer, the search made once for every water it weighs).
    pub(super) fn way_tiles(
        &self,
        (here, view, to): (Pos, u64, u32),
        sees: &dyn Fn(Pos) -> bool,
    ) -> Option<(u64, Pos)> {
        let target = self.index(to)?;
        let reached = self.reached((here, view), sees);
        let tiles = reached.cost[target];
        (tiles != u64::MAX).then(|| (tiles, self.marks[target].at))
    }

    fn add(&mut self, kind: Kind, at: Pos, key: PlaceKey, day: u32) -> u32 {
        self.changed();
        self.news = self.news.wrapping_add(1);
        let id = self.next_id;
        self.next_id += 1;
        self.marks.push(Landmark {
            id,
            kind,
            at,
            key,
            times: 0,
            day,
            barred: None,
            bank: [None; BANK_EYES],
            passage: None,
            over: false,
            seen: false,
            looked: None,
            water: 0,
            again: false,
        });
        id
    }

    fn mark(&self, id: u32) -> Option<&Landmark> {
        self.index(id).map(|i| &self.marks[i])
    }

    /// The landmark it lived in the square `key` (lot 3): its home
    /// first, then a water, a place gathered at, a ford; never an
    /// obstacle.
    pub(super) fn lived_in(&self, key: PlaceKey) -> Option<u32> {
        // The first of the square's in the index sorted by square, kind
        // and id: the least by (kind, id), as a search of every landmark
        // finds it.
        let index = self.lived_index.0.borrow().as_ref().map(Arc::clone);
        let index = index.unwrap_or_else(|| {
            let mut all: Vec<(PlaceKey, Kind, u32)> = self
                .marks
                .iter()
                .filter(|m| m.barred.is_none())
                .map(|m| (m.key, m.kind, m.id))
                .collect();
            all.sort_unstable();
            let all = Arc::new(all);
            *self.lived_index.0.borrow_mut() = Some(Arc::clone(&all));
            all
        });
        let first = index.partition_point(|&(k, _, _)| k < key);
        index.get(first).filter(|(k, _, _)| *k == key).map(|e| e.2)
    }

    /// Where the turn of a forgotten way it keeps in the square `key`
    /// lies, if any ([`Kind::Turn`]; the index of [`Carte::lived_in`]).
    pub(super) fn turn_in(&self, key: PlaceKey) -> Option<Pos> {
        self.lived_in(key)?;
        let index = self.lived_index.0.borrow().as_ref().map(Arc::clone)?;
        let first = index.partition_point(|&(k, kind, _)| (k, kind) < (key, Kind::Turn));
        let &(k, kind, id) = index.get(first)?;
        (k == key && kind == Kind::Turn)
            .then(|| self.mark(id).map(|m| m.at))
            .flatten()
    }

    /// How much it has learnt that is new on its map (lot 3e of the
    /// mental map): a landmark or an obstacle it did not keep, a route it
    /// did not know or a shorter one. It changes when, and only when, it
    /// has learnt something a search could use.
    pub(super) fn news(&self) -> u32 {
        self.news
    }

    /// The landmark of `kind` in the square `key`, if it keeps one.
    pub(super) fn landmark(&self, kind: Kind, key: PlaceKey) -> Option<&Landmark> {
        self.marks.iter().find(|m| m.kind == kind && m.key == key)
    }

    /// Its thread laid as `thread` (a test's shortcut for a walk), walked
    /// rested on the reference ground: each point's time its length from
    /// the landmark it started at.
    #[cfg(test)]
    pub(super) fn set_thread(&mut self, thread: Vec<Pos>) {
        self.changed();
        let mut before = self.start().map(|m| m.at);
        let mut walked = 0_u64;
        self.thread_lived = thread
            .iter()
            .map(|&p| {
                walked += u64::from(before.map_or(0, |b| dist(b, p))) * 1000;
                before = Some(p);
                u32::try_from(walked).unwrap_or(u32::MAX)
            })
            .collect();
        self.walked = walked;
        self.thread = thread;
    }

    /// It walked a tick along its thread, `step` of the time
    /// [`Route::lived`] counts (the way home is the way lived, 17
    /// December 2026: a duration remembered, Wearden 1991, *Learning and
    /// Motivation* 22: 59–83; the project lead: « on fait une estimation
    /// du temps de marche que ça nous a pris pour venir là où on en est »).
    pub(super) fn walking(&mut self, step: u64) {
        if self.from.is_some() {
            self.walked = self.walked.saturating_add(step);
        }
    }

    /// The time it walked along its thread from the landmark it started
    /// at to where it stands, and where that landmark stands ([`Route::lived`]).
    pub(super) fn thread_back(&self) -> Option<(u64, u32, Pos)> {
        let start = self.start()?;
        Some((self.walked, start.id, start.at))
    }

    /// Its routes.
    #[cfg(test)]
    pub(super) fn routes(&self) -> &[Route] {
        &self.routes
    }

    /// Its landmarks.
    pub(super) fn landmarks(&self) -> impl Iterator<Item = &Landmark> {
        self.marks.iter()
    }

    /// The landmark the day's thread started from.
    pub(super) fn start(&self) -> Option<&Landmark> {
        self.from.and_then(|id| self.mark(id))
    }

    /// The day's thread.
    pub(super) fn thread(&self) -> &[Pos] {
        &self.thread
    }

    /// It stands at `to` (D53, amended 25 November 2026): the thread
    /// keeps a point each [`TRAIL_STEP_TILES`] from the last; back near
    /// the landmark it started from it starts again. A loop is cut back
    /// to an earlier point only when that point lies within a step along
    /// a clear line (`map`), never across water or rock. At each point
    /// kept, on `day`, an obstacle it stands beyond is lived again
    /// ([`Carte::stood_beyond`]).
    pub(super) fn walked(&mut self, map: &Map, to: Pos, day: u32) {
        self.moved();
        let Some(start) = self.start().map(|m| m.at) else {
            return;
        };
        let before = self.thread.last().copied();
        extend_way(
            map,
            (&mut self.thread, &mut self.thread_lived, &mut self.walked),
            (start, to),
        );
        if self.thread.last() == Some(&to) && before != Some(to) {
            self.stood_beyond(map, to, day);
        }
    }

    /// It stands at `here` on `day`: an obstacle whose sight the line
    /// from it to here crosses water or rock in stands behind it, and it
    /// came round. The water is still there: it is lived again, its age
    /// renewed, a use more once a journée (the project lead, 6 December
    /// 2026: « on se souvient de l'eau… c'est renforcé »; before, lot 2
    /// let it go). It still bars: standing on a bank of a winding water is
    /// no way past it to everything beyond (the first tour of 6 December
    /// 2026: lifted there, a body walked again and again at food across
    /// the same stream, 337 walks barred in a journée, seed 503, person
    /// 39). The way past it is the route its thread becomes
    /// ([`Carte::passed`]).
    fn stood_beyond(&mut self, map: &Map, here: Pos, day: u32) {
        let mut renewed = false;
        for m in &mut self.marks {
            if m.barred.is_none() || m.day == day || !m.beyond(map, here) {
                continue;
            }
            m.times = m.times.saturating_add(1);
            m.day = day;
            renewed = true;
        }
        if renewed {
            self.lived = self.lived.wrapping_add(1);
        }
    }

    /// The obstacles `gone` let go, for `why`.
    fn let_obstacles_go(&mut self, gone: &[u32], why: Fade) {
        if gone.is_empty() {
            return;
        }
        self.changed();
        self.marks.retain(|m| !gone.contains(&m.id));
        self.faded.extend(std::iter::repeat_n(why, gone.len()));
        self.lived = self.lived.wrapping_add(1);
    }

    /// A walk of it was barred where it stands, `at` in the square `key`,
    /// on `day`, seeing `sight` tiles, by the `cause` it saw on its line
    /// (water or rock, lot 2, amended by lot 2b: what is in its view,
    /// never the goal itself): an obstacle is kept there, one a square,
    /// lived again if it held one. Within `keep` ([`Keep`]).
    /// `bank`, the other points of its way it saw it from (lot 3b): kept
    /// with it, before what it kept there already, a sight apart, at
    /// most [`BANK_EYES`].
    pub(super) fn barred(
        &mut self,
        map: &Map,
        (at, key, day): (Pos, PlaceKey, u32),
        (cause, sight): (Blockage, i32),
        bank: &[(Pos, i32)],
        keep: Keep,
    ) -> Barred {
        self.changed();
        let found = self
            .marks
            .iter()
            .find(|m| m.kind == Kind::Obstacle && m.key == key)
            .map(|m| m.id);
        let new = found.is_none();
        let id = found.unwrap_or_else(|| self.add(Kind::Obstacle, at, key, day));
        // Barred again where it knew a way past, its own or its water's:
        // that way did not lead from here (lot C).
        let passed = self.passed_waters();
        let was = self.mark(id).is_some_and(|m| !new && m.crossed(&passed));
        if let Some(m) = self.marks.iter_mut().find(|m| m.id == id) {
            m.again = was;
            let before: Vec<(Pos, i32)> = m.eyes().map(|(p, s, _)| (p, s)).collect();
            let sight = sight.max(1);
            let mut kept = vec![(at, sight)];
            for &(p, s) in bank.iter().chain(&before) {
                if kept.len() > BANK_EYES {
                    break;
                }
                if !kept.iter().any(|&(k, ks)| within_sight(k, p, ks.min(s))) {
                    kept.push((p, s.max(1)));
                }
            }
            m.at = at;
            m.times = m.times.saturating_add(1);
            m.day = day;
            m.over = false;
            m.barred = Some((cause, sight));
            m.bank = [None; BANK_EYES];
            for (slot, &eye) in m.bank.iter_mut().zip(&kept[1..]) {
                *slot = Some(eye);
            }
        }
        self.lived = self.lived.wrapping_add(1);
        if let Some(i) = self.index(id) {
            self.join(map, &[i], &[]);
        }
        self.make_room(map, keep, day);
        Barred { cause, new }
    }

    /// Whether the line from `here` to `to` crosses water or rock within
    /// the sight of an obstacle it keeps (lot 2; the study's § 3.4, step
    /// « barré »): out of reach from here, as far as it knows. One fully
    /// doubted by its age (`today`, a season of `season_days`) bars
    /// nothing: it knows nothing of it now. One it crossed or went round
    /// since it was last barred there bars nothing either (6 December
    /// 2026): « no way past there » was lived false; the water it knows
    /// is [`Carte::knows_water`], the way past it [`Carte::passages`].
    /// The answer is kept until something lived changes the obstacles,
    /// or one it read is fully doubted (lot 3: a body standing at its work
    /// asked the same lines at each thought, 132 million times in a run;
    /// the cost study of 6 December 2026: before, until the journée
    /// turned).
    pub(super) fn bars(&self, map: &Map, line: (Pos, Pos), when: (u32, u32)) -> bool {
        if let Some(bars) = self.memo.get(line, when, self.lived) {
            return bars;
        }
        let passed = self.passed_waters();
        let barring = self
            .marks
            .iter()
            .filter(|m| !m.crossed(&passed))
            .flat_map(Landmark::eyes);
        let (bars, until) = bars_until(barring, map, line, when);
        self.memo.put(Answer {
            line,
            from: when.0,
            until,
            season: when.1,
            lived: self.lived,
            value: bars,
        });
        bars
    }

    /// The passages it knows past what bars the line from `here` to `to`
    /// (6 December 2026): the landmarks at the ends of the routes it
    /// walked past the obstacles whose sight reaches that line (not fully
    /// doubted by `when`), from which the line to `to` crosses nothing it
    /// keeps, barring or known. The water is known, and so is the way
    /// past it.
    pub(super) fn passages(&self, map: &Map, (here, to): (Pos, Pos), when: (u32, u32)) -> Vec<u32> {
        let (today, season_days) = when;
        let passed = self.passed_waters();
        let mut ends: Vec<u32> = Vec::new();
        for m in self
            .marks
            .iter()
            .filter(|m| today.saturating_sub(m.day) < season_days.max(1))
            .filter(|m| {
                m.eyes()
                    .any(|(at, sight, _)| near_box(at, sight, (here, to)))
            })
        {
            if let Some(passage) = m.passage {
                ends.extend([passage.0, passage.1]);
            }
            // The ways past its water, wherever it knows one (lot C):
            // the passages of what it saw as that one water, its fords.
            if m.water != 0 && !m.again && passed.binary_search(&m.water).is_ok() {
                for k in self.marks.iter().filter(|k| k.water == m.water) {
                    if k.kind == Kind::Ford {
                        ends.push(k.id);
                    } else if let Some(passage) = k.passage.filter(|_| k.over) {
                        ends.extend([passage.0, passage.1]);
                    }
                }
            }
        }
        ends.sort_unstable();
        ends.dedup();
        // An end on the goal's side: from it, the line to the goal crosses
        // nothing it keeps, barring or known (lot C: a water known as one
        // and crossed bars no line, so the water it knows must tell the
        // side too).
        ends.retain(|&e| {
            self.mark(e).is_some_and(|m| {
                !self.bars(map, (m.at, to), when) && !self.knows_water(map, (m.at, to), when)
            })
        });
        ends
    }

    /// What bars the line from `here` to `to`, as [`Carte::bars`]: the
    /// cause kept with the newest obstacle that, alone, sees it barred.
    pub(super) fn barred_by(
        &self,
        map: &Map,
        line: (Pos, Pos),
        when: (u32, u32),
    ) -> Option<Blockage> {
        if let Some(by) = self.memo_by.get(line, when, self.lived) {
            return by;
        }
        // Each obstacle alone: the answer holds until the first that sees
        // the line is fully doubted, as [`Carte::bars`]'s.
        let mut until = u32::MAX;
        let passed = self.passed_waters();
        let by = self
            .marks
            .iter()
            .filter(|m| m.barred.is_some() && !m.crossed(&passed))
            .filter(|m| {
                let (bars, by_then) = bars_until(m.eyes(), map, line, when);
                until = until.min(by_then);
                bars
            })
            .max_by_key(|m| m.day)
            .and_then(|m| m.barred.map(|(cause, _)| cause));
        self.memo_by.put(Answer {
            line,
            from: when.0,
            until,
            season: when.1,
            lived: self.lived,
            value: by,
        });
        by
    }

    /// Its obstacles, apart from the map (to ask [`Obstacles::bars`] while
    /// the map changes).
    pub(super) fn obstacles(&self) -> Obstacles {
        Obstacles({
            let passed = self.passed_waters();
            self.marks
                .iter()
                .filter(|m| !m.crossed(&passed))
                .flat_map(Landmark::eyes)
                .collect()
        })
    }

    /// Whether the line from `here` to `to` crosses water or rock within
    /// the sight of an obstacle it crossed or went round (6 December
    /// 2026): water it knows, and a way past it it found; not out of
    /// reach ([`Carte::bars`]), but its known way or the passage is taken
    /// rather than the straight line. Not fully doubted by `when`.
    pub(super) fn knows_water(&self, map: &Map, line: (Pos, Pos), when: (u32, u32)) -> bool {
        if let Some(knows) = self.memo_water.get(line, when, self.lived) {
            return knows;
        }
        let passed = self.passed_waters();
        let crossed = self
            .marks
            .iter()
            .filter(|m| m.crossed(&passed))
            .flat_map(Landmark::eyes);
        let (knows, until) = bars_until(crossed, map, line, when);
        self.memo_water.put(Answer {
            line,
            from: when.0,
            until,
            season: when.1,
            lived: self.lived,
            value: knows,
        });
        knows
    }

    /// The obstacles unlived for a season by `today` (a season of
    /// `season_days`) are let go (lot 2, [`Fade::Doubt`]): fully doubted
    /// by their age, as D67 doubts one's own memory of a place.
    pub(super) fn doubt_obstacles(&mut self, (today, season_days): (u32, u32)) {
        self.changed();
        let gone: Vec<u32> = self
            .marks
            .iter()
            .filter(|m| m.barred.is_some() && today.saturating_sub(m.day) >= season_days.max(1))
            .map(|m| m.id)
            .collect();
        self.let_obstacles_go(&gone, Fade::Doubt);
    }

    /// The obstacles let go since last asked, and why (for the measures).
    pub(super) fn faded(&mut self) -> Vec<Fade> {
        std::mem::take(&mut self.faded)
    }

    /// What else it lived since last asked (for the measures).
    pub(super) fn map_news(&mut self) -> Vec<MapNews> {
        std::mem::take(&mut self.map_news)
    }

    /// It arrived at a landmark of `kind` at `at`, in the square `key`,
    /// on `day` (the study, § 3.2.1): the thread from the landmark it
    /// started at becomes a route, kept coarse ([`coarse`], `sight` the
    /// day's sight at a point), with the time it walked it
    /// ([`Route::lived`]); a route it knew is walked again: one time
    /// more, the shorter of its two ways kept, with the time it lived on
    /// it. An obstacle the route went past is lived
    /// again and keeps it as its passage. The thread starts again from
    /// here. A landmark arrived at from another counts one use more.
    /// Within `keep` ([`Keep`]).
    pub(super) fn arrive(
        &mut self,
        map: &Map,
        sight: &dyn Fn(Pos) -> i32,
        (kind, at, key, day): (Kind, Pos, PlaceKey, u32),
        keep: Keep,
    ) -> Learnt {
        // Its thread ends here; its landmarks and routes change only by
        // what follows, each change letting its caches go (the light
        // brain, 5 December 2026: before, every arrival let them go).
        self.moved();
        let found = self.landmark(kind, key).map(|m| m.id);
        let new_landmark = found.is_none();
        let id = found.unwrap_or_else(|| self.add(kind, at, key, day));
        if kind == Kind::Home
            && let Some(m) = self.marks.iter_mut().find(|m| m.id == id)
        {
            // A home is where one lies: it may shift within its square.
            if m.at != at {
                m.at = at;
                self.changed();
            }
        }
        // Known by sight, now lived (lot C); a ford or a water keeps where
        // it saw that water from, for « one water ».
        let mut walked_seen = false;
        if let Some(m) = self.marks.iter_mut().find(|m| m.id == id) {
            walked_seen = std::mem::take(&mut m.seen);
            if matches!(kind, Kind::Ford | Kind::Water) && m.looked.is_none() {
                m.looked = Some((at, sight(at).max(1)));
            }
        }
        if walked_seen {
            self.map_news.push(MapNews::Seen(Seen::Walked));
        }
        let start_at = self.from.and_then(|f| self.mark(f).map(|m| m.at));
        // The water or rock it saw along its way, from the points it
        // walked, each with its sight by day (as its way is kept,
        // [`coarse`]): what it followed is one thing (lot C).
        let eyes: Vec<(Pos, i32)> = start_at
            .into_iter()
            .chain(self.thread.iter().copied())
            .chain(std::iter::once(at))
            .map(|p| (p, sight(p).max(1)))
            .collect();
        let things = self.things_seen_from(&eyes);
        if !things.is_empty() {
            self.join(map, &things, &eyes);
        }
        let route = match self.from.and_then(|f| self.mark(f).map(|m| (f, m.at))) {
            Some((from, start)) if from != id => {
                let mut way = Vec::with_capacity(self.thread.len() + 2);
                way.push(start);
                way.extend_from_slice(&self.thread);
                way.push(at);
                let way = coarse(map, sight, &way);
                self.passed((from, id), map, (start, at), day);
                Some(self.walked_route((from, id), &way, (self.walked, day)))
            }
            _ => None,
        };
        let again = self.from == Some(id);
        if let Some(m) = self.marks.iter_mut().find(|m| m.id == id) {
            // Lived again where it stood already (a bite after a bite),
            // not a use more.
            if !again {
                m.times = m.times.saturating_add(1);
            }
            m.day = day;
        }
        self.from = Some(id);
        self.thread.clear();
        self.thread_lived.clear();
        self.walked = 0;
        self.moved();
        self.make_room(map, keep, day);
        Learnt {
            kind,
            new_landmark,
            route,
        }
    }

    /// The route `ends`, from `start` to `at`, walked on `day`: an
    /// obstacle whose line it crossed, or with one end beyond it and the
    /// other not, it went past (lot 2; 6 December 2026). The obstacle is
    /// lived again, a use more, and keeps the route as its passage
    /// (before, lot 2 let it go: « it found the way round »).
    fn passed(&mut self, ends: (u32, u32), map: &Map, (start, at): (Pos, Pos), day: u32) {
        let (mut crossed, mut touched) = (0, false);
        for m in &mut self.marks {
            if m.barred.is_some()
                && (m.sees_across(map, (start, at)) || m.beyond(map, start) != m.beyond(map, at))
            {
                m.passage = Some(ends);
                m.times = m.times.saturating_add(1);
                m.day = m.day.max(day);
                crossed += usize::from(!m.over);
                m.over = true;
                m.again = false;
                touched = true;
            }
        }
        if touched {
            self.lived = self.lived.wrapping_add(1);
        }
        self.map_news
            .extend(std::iter::repeat_n(MapNews::Crossed, crossed));
    }

    /// The route `ends` walked along `way` (its ends included) in the
    /// time `lived` ([`Route::lived`]): a new one, or one it knew walked
    /// again (`true`). Walked again by the way it keeps or a shorter one,
    /// its time is this walk's; by a longer one, the time it lived on the
    /// way it keeps stays.
    fn walked_route(&mut self, ends: (u32, u32), way: &[Pos], (lived, day): (u64, u32)) -> bool {
        let tiles = length(way);
        let elbows = way[1..way.len() - 1].to_vec();
        let known = self
            .routes
            .iter_mut()
            .find(|r| r.ends == ends || r.ends == (ends.1, ends.0));
        if let Some(route) = known {
            route.times = route.times.saturating_add(1);
            route.day = day;
            if std::mem::take(&mut route.seen) {
                self.map_news.push(MapNews::Seen(Seen::Walked));
            }
            if tiles <= route.tiles && route.lived != lived {
                route.lived = lived;
                // Its ways by time between landmarks change with it.
                *self.from_mark.0.get_mut() = (None, None, None);
            }
            if tiles < route.tiles {
                route.ends = ends;
                route.elbows = elbows;
                route.tiles = tiles;
                self.news = self.news.wrapping_add(1);
                self.changed();
            }
            return true;
        }
        self.changed();
        self.routes.push(Route {
            ends,
            elbows,
            tiles,
            lived,
            times: 1,
            day,
            seen: false,
        });
        self.news = self.news.wrapping_add(1);
        false
    }

    /// Past its capacity on `today`, the landmark or route used least
    /// goes first (the project lead, 6 December 2026: « quand la mémoire
    /// doit vider des trajets, elle vide celle qu'on utilise le moins »),
    /// by its hold ([`hold`]): its uses, worn by the time since its last
    /// (before, the one lived longest ago, whatever its use). Its home
    /// and the landmark its thread started from stay. A route forgotten,
    /// alone or with a landmark at its end, leaves its turns
    /// ([`Carte::forget_route`]).
    fn make_room(&mut self, map: &Map, ((landmarks, routes), home, side): Keep, today: u32) {
        if self.marks.len() <= landmarks.max(1) && self.routes.len() <= routes {
            return;
        }
        let started = Instant::now();
        let held = self.held_ways();
        self.cost
            .thrown_by_room
            .set(self.cost.thrown_by_room.get() + held);
        self.changed();
        let evicted = self.make_room_now(map, ((landmarks, routes), home, side), today);
        self.cost.evicted.set(self.cost.evicted.get() + evicted);
        self.cost
            .room_ns
            .set(self.cost.room_ns.get() + super::cost::since(started));
    }

    /// [`Carte::make_room`], the map over its room: how many routes and
    /// landmarks it let go.
    fn make_room_now(
        &mut self,
        map: &Map,
        ((landmarks, routes), home, side): Keep,
        today: u32,
    ) -> u64 {
        let mut evicted = 0;
        loop {
            if self.routes.len() > routes
                && let Some(i) = (0..self.routes.len()).min_by_key(|&i| {
                    let r = &self.routes[i];
                    (hold(r.times, r.day, today), r.day, r.ends)
                })
            {
                let gone = self.routes.remove(i);
                evicted += 1;
                self.forget_route(map, &gone, side);
                continue;
            }
            if self.marks.len() <= landmarks.max(1) {
                break;
            }
            let keep =
                |m: &Landmark| (m.kind == Kind::Home && m.key == home) || Some(m.id) == self.from;
            let Some(i) = (0..self.marks.len())
                .filter(|&i| !keep(&self.marks[i]))
                .min_by_key(|&i| {
                    let m = &self.marks[i];
                    (hold(m.times, m.day, today), m.day, m.id)
                })
            else {
                break;
            };
            let gone = self.marks.remove(i);
            evicted += 1;
            if gone.barred.is_some() {
                self.faded.push(Fade::Room);
            }
            if gone.barred.is_some() || gone.water != 0 || gone.kind == Kind::Ford {
                self.lived = self.lived.wrapping_add(1);
            }
            let (lost, kept): (Vec<Route>, Vec<Route>) = std::mem::take(&mut self.routes)
                .into_iter()
                .partition(|r| r.ends.0 == gone.id || r.ends.1 == gone.id);
            self.routes = kept;
            evicted += lost.len() as u64;
            for route in &lost {
                self.forget_route(map, route, side);
            }
        }
        evicted
    }

    /// The route `gone` forgotten (6 December 2026, the project lead: «
    /// garder des éléments clés d'un endroit, mais plus se souvenir du
    /// chemin dans son ensemble »): its turns round water or rock (an
    /// elbow whose neighbours along it do not see each other on a clear
    /// line) stay as landmarks ([`Kind::Turn`]), with the route's uses and
    /// last journée, one a square; the way between them is gone. They
    /// are forgotten in their turn when they are the least used.
    fn forget_route(&mut self, map: &Map, gone: &Route, side: i32) {
        let ends = (
            self.mark(gone.ends.0).map(|m| m.at),
            self.mark(gone.ends.1).map(|m| m.at),
        );
        let mut way = Vec::with_capacity(gone.elbows.len() + 2);
        way.extend(ends.0);
        way.extend_from_slice(&gone.elbows);
        way.extend(ends.1);
        let side = side.max(1);
        let mut turns = 0;
        for w in way.windows(3) {
            let (before, at, after) = (w[0], w[1], w[2]);
            // A turn a step from a landmark it keeps is that landmark's
            // place already (before, a turn kept by a home was arrived at
            // and the home again at each step around the camp, 500 times
            // a journée, seed 503, person 45).
            let near = self.marks.iter().any(|m| {
                m.barred.is_none()
                    && within_sight(
                        m.at,
                        at,
                        i32::try_from(TRAIL_STEP_TILES).unwrap_or(i32::MAX),
                    )
            });
            if near || clear_line(map, before, after) || !gone.elbows.contains(&at) {
                continue;
            }
            let key = (at.x.div_euclid(side), at.y.div_euclid(side));
            if let Some(m) = self
                .marks
                .iter_mut()
                .find(|m| m.kind == Kind::Turn && m.key == key)
            {
                m.times = m.times.max(gone.times);
                m.day = m.day.max(gone.day);
                continue;
            }
            // What it kept of a way it knew is nothing new: no search
            // given up waits for it ([`Carte::news`]; 6 December 2026, a
            // route forgotten each journée let a search begin again).
            let news = self.news;
            let id = self.add(Kind::Turn, at, key, gone.day);
            self.news = news;
            if let Some(m) = self.marks.last_mut().filter(|m| m.id == id) {
                m.times = gone.times;
            }
            turns += 1;
        }
        self.map_news.push(MapNews::Forgot { turns });
    }

    /// The point `p` of its thread walked back to, there or barred short
    /// of it: the thread let go from it on.
    pub(super) fn let_go(&mut self, p: Pos) {
        self.moved();
        if let Some(i) = self.thread.iter().position(|&t| t == p) {
            self.walked = self.thread_lived.get(i).map_or(0, |&t| u64::from(t));
            self.thread.truncate(i);
            self.thread_lived.truncate(i);
        }
    }

    /// The way by its map from `here` to the landmark `to` (the study,
    /// § 3.4, its step « connu »), for `goal`: from the landmark its
    /// thread started at, back along the thread, or from a landmark it
    /// `sees` (within its sight, on a clear line), or from a point of a
    /// route it sees, along that route to either end (lot 3c: walking a
    /// route out of sight of its landmarks, its way went back along its
    /// thread, and a nearer water became the nearer, at each step, seed
    /// 503), then by routes, the shortest by their lengths in tiles;
    /// taken up at the point nearest the end that it sees, the points
    /// before let go. `None`: no way it knows.
    pub(super) fn way(
        &self,
        (here, view, to, goal): (Pos, u64, u32, Goal),
        sees: &dyn Fn(Pos) -> bool,
    ) -> Option<Walk> {
        let target = self.index(to)?;
        let reached = self.reached((here, view), sees);
        self.walk_by(&reached, (here, target, goal), sees)
    }

    /// The way by its map from `here` to the landmark `to`, for `goal`,
    /// only from what it `sees` now, never back along its thread (6
    /// December 2026; the project lead: « si je suis perdu la nuit et que
    /// je retrouve des repères, hop, je reprends le même chemin »): from a
    /// landmark it sees, or a point of a route it sees, then by its
    /// routes, as [`Carte::way`]. Asked by a body lost off its way, which
    /// no longer knows where its thread lies; not kept.
    pub(super) fn way_seen(
        &self,
        (here, view, to, goal): (Pos, u64, u32, Goal),
        sees: &dyn Fn(Pos) -> bool,
    ) -> Option<Walk> {
        let target = self.index(to)?;
        let reached = self.reach_all((here, view), sees, false);
        self.walk_by(&reached, (here, target, goal), sees)
    }

    /// The walk `reached` gives from `here` to the landmark of index
    /// `target`, for `goal` ([`Carte::way`]).
    fn walk_by(
        &self,
        reached: &Reached,
        (here, target, goal): (Pos, usize, Goal),
        sees: &dyn Fn(Pos) -> bool,
    ) -> Option<Walk> {
        if reached.cost[target] == u64::MAX {
            return None;
        }
        let (via, at, tiles) = (
            &reached.via,
            reached.by_thread[target],
            reached.cost[target],
        );
        let onto = &reached.onto;
        // The chain of routes, from the entry to the target.
        let mut chain = Vec::new();
        let mut node = target;
        while let Some((before, r)) = via[node] {
            chain.push((before, r, node));
            node = before;
        }
        chain.reverse();
        let mut points = Vec::new();
        if at {
            points.extend(self.thread.iter().rev());
        } else if let Some(&(_, _, (r, k, ahead))) = onto
            .iter()
            .filter(|(i, _, _)| *i == node)
            .min_by_key(|(_, c, _)| *c)
            .filter(|(_, c, _)| {
                // Entered by the route only when the landmark itself, seen,
                // is not as near (the order `shortest` takes its entries).
                let m = &self.marks[node];
                m.barred.is_some() || !sees(m.at) || *c < u64::from(dist(here, m.at))
            })
        {
            let elbows = &self.routes[r].elbows;
            if ahead {
                points.extend(elbows[k..].iter().copied());
            } else {
                points.extend(elbows[..=k].iter().rev().copied());
            }
        }
        let thread = points.len();
        points.push(self.marks[node].at);
        for (from, r, to) in chain {
            let route = &self.routes[r];
            if route.ends.0 == self.marks[from].id {
                points.extend(route.elbows.iter().copied());
            } else {
                points.extend(route.elbows.iter().rev().copied());
            }
            points.push(self.marks[to].at);
        }
        // Taken up at the point nearest the end it sees.
        let first = (0..points.len())
            .rev()
            .find(|&i| sees(points[i]))
            .unwrap_or(0);
        Some(Walk {
            goal,
            points: points.split_off(first),
            next: 0,
            thread: thread.saturating_sub(first),
            tiles,
        })
    }

    /// Whether a way it knows leads from `here` to the landmark `to` (lot
    /// 3): back along its thread or from a landmark it `sees`, then by its
    /// routes, as [`Carte::way`] walks it. Every landmark's answer is
    /// found at once and kept for the tick `now` while the map keeps its
    /// shape: a choice asks it of many places from where it stands.
    pub(super) fn leads_to(
        &self,
        (here, view): (Pos, u64),
        to: u32,
        sees: &dyn Fn(Pos) -> bool,
    ) -> bool {
        let Some(target) = self.index(to) else {
            return false;
        };
        let shape = (self.shape.0, self.lived);
        if let Some((at, seen, was, reached)) = self.leads.0.borrow().as_ref()
            && (*at, *seen, *was) == (here, view, shape)
        {
            return reached.get(target).copied().unwrap_or(false);
        }
        let n = self.marks.len();
        let mut reached = vec![false; n];
        let mut queue: Vec<usize> = Vec::new();
        if let Some(i) = self.from.and_then(|id| self.index(id)) {
            queue.push(i);
        }
        queue.extend(
            self.marks
                .iter()
                .enumerate()
                .filter(|(_, m)| m.barred.is_none() && sees(m.at))
                .map(|(i, _)| i),
        );
        for &i in &queue {
            reached[i] = true;
        }
        let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];
        for route in &self.routes {
            if let (Some(a), Some(b)) = (self.index(route.ends.0), self.index(route.ends.1)) {
                out[a].push(b);
                out[b].push(a);
            }
        }
        while let Some(i) = queue.pop() {
            for &j in &out[i] {
                if !reached[j] {
                    reached[j] = true;
                    queue.push(j);
                }
            }
        }
        let answer = reached[target];
        *self.leads.0.borrow_mut() = Some((here, view, shape, reached));
        answer
    }

    /// How much longer than the straight line its walks between two
    /// landmarks turned out, in thousandths (lot 3, the study's § 3.4,
    /// « le détour appris »: one who always had to go round lakes expects
    /// to go round): its routes' lengths over the straight lines between
    /// their ends; a thousand, the straight line, with none.
    pub(super) fn detour_permille(&self) -> u64 {
        if let Some(kept) = self.from_mark.0.borrow().1 {
            return kept;
        }
        let (walked, straight) = self
            .routes
            .iter()
            .filter_map(|r| {
                let (a, b) = (self.mark(r.ends.0)?, self.mark(r.ends.1)?);
                Some((u64::from(r.tiles), u64::from(dist(a.at, b.at))))
            })
            .fold((0, 0), |(w, s), (t, d)| (w + t, s + d));
        let detour = (walked * 1000)
            .checked_div(straight)
            .map_or(1000, |d| d.max(1000));
        self.from_mark.0.borrow_mut().1 = Some(detour);
        detour
    }

    /// How long it took it to walk a tile of straight line, by its
    /// routes as it lived them (the way home is the way lived, 17
    /// December 2026): the time it walked them ([`Route::lived`]) over
    /// the straight lines between their ends, in thousandths of the time
    /// a rested body walks a tile of the reference ground; `None` with
    /// none lived. Its estimate of a way on ground it never walked, as
    /// [`Carte::detour_permille`] is its estimate of a way's length.
    pub(super) fn lived_permille(&self) -> Option<u64> {
        if let Some(kept) = self.from_mark.0.borrow().2 {
            return kept;
        }
        let (walked, straight) = self
            .routes
            .iter()
            .filter(|r| r.lived > 0)
            .filter_map(|r| {
                let (a, b) = (self.mark(r.ends.0)?, self.mark(r.ends.1)?);
                Some((r.lived, u64::from(dist(a.at, b.at))))
            })
            .fold((0_u64, 0_u64), |(w, s), (t, d)| {
                (w.saturating_add(t), s.saturating_add(d))
            });
        // Rounded up: the straight line at it is never less than the
        // time it walked a route.
        let lived = (walked > 0)
            .then(|| walked.div_ceil(straight.max(1)))
            .filter(|_| straight > 0);
        self.from_mark.0.borrow_mut().2 = Some(lived);
        lived
    }

    /// Whether its routes join the landmarks `from` and `to` (lot 3): a
    /// way it knows between them, whatever lies on the straight line.
    pub(super) fn joined(&self, from: u32, to: u32) -> bool {
        match (self.index(from), self.index(to)) {
            (Some(a), Some(b)) => a == b || self.shortest(&[(a, 0, false)], b).is_some(),
            _ => false,
        }
    }

    /// The index of the landmark `id` (the landmarks are kept in the
    /// order of their numbers).
    fn index(&self, id: u32) -> Option<usize> {
        self.marks.binary_search_by_key(&id, |m| m.id).ok()
    }

    /// Each landmark's routes, read once while its landmarks and routes
    /// hold ([`Neighbours`]).
    fn neighbours(&self) -> Arc<Routes> {
        let n = self.marks.len();
        if let Some((routes, out)) = self.neighbours.0.borrow().as_ref()
            && (out.len(), *routes) == (n, self.routes.len())
        {
            return Arc::clone(out);
        }
        let mut out: Routes = vec![Vec::new(); n];
        for (r, route) in self.routes.iter().enumerate() {
            if let (Some(a), Some(b)) = (self.index(route.ends.0), self.index(route.ends.1)) {
                out[a].push((r, b));
                out[b].push((r, a));
            }
        }
        let out = Arc::new(out);
        *self.neighbours.0.borrow_mut() = Some((self.routes.len(), Arc::clone(&out)));
        out
    }

    /// The shortest way by its routes from `entries` (a landmark's index,
    /// the tiles to reach it, whether by the thread) to the landmark of
    /// index `target`: each landmark's route and landmark before it, and
    /// whether its entry was by the thread. An obstacle is no landmark of
    /// a way.
    #[allow(clippy::type_complexity)]
    fn shortest(
        &self,
        entries: &[(usize, u64, bool)],
        target: usize,
    ) -> Option<(Vec<Option<(usize, usize)>>, bool, u64)> {
        let _timer = self.cost.path();
        let n = self.marks.len();
        let mut cost = vec![u64::MAX; n];
        let mut via: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut by_thread = vec![false; n];
        let mut heap = BinaryHeap::new();
        for &(i, c, thread) in entries {
            if c < cost[i] {
                cost[i] = c;
                by_thread[i] = thread;
                heap.push(Reverse((c, i)));
            }
        }
        let out = self.neighbours();
        while let Some(Reverse((c, i))) = heap.pop() {
            if c > cost[i] || i == target {
                continue;
            }
            for &(r, j) in &out[i] {
                let next = c.saturating_add(u64::from(self.routes[r].tiles));
                if next < cost[j] {
                    cost[j] = next;
                    via[j] = Some((i, r));
                    by_thread[j] = by_thread[i];
                    heap.push(Reverse((next, j)));
                }
            }
        }
        if cost[target] == u64::MAX {
            return None;
        }
        Some((via, by_thread[target], cost[target]))
    }

    /// The shortest ways by its routes from `entries` (as
    /// [`Carte::shortest`]) to every landmark at once (lot 3d), each
    /// route weighing its `weight` (its tiles, or its time lived): each
    /// landmark's cost (`u64::MAX` unreached), its route and landmark
    /// before it, and whether its entry was by the thread. The same ways
    /// as [`Carte::shortest`] to each by tiles: a landmark's way is
    /// settled before the search goes on from it.
    #[allow(clippy::type_complexity)]
    fn shortest_all(
        &self,
        entries: &[(usize, u64, bool)],
        weight: impl Fn(&Route) -> u64,
    ) -> (Vec<u64>, Vec<Option<(usize, usize)>>, Vec<bool>) {
        let _timer = self.cost.path();
        let n = self.marks.len();
        let mut cost = vec![u64::MAX; n];
        let mut via: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut by_thread = vec![false; n];
        let mut heap = BinaryHeap::new();
        for &(i, c, thread) in entries {
            if c < cost[i] {
                cost[i] = c;
                by_thread[i] = thread;
                heap.push(Reverse((c, i)));
            }
        }
        let out = self.neighbours();
        while let Some(Reverse((c, i))) = heap.pop() {
            if c > cost[i] {
                continue;
            }
            for &(r, j) in &out[i] {
                let next = c.saturating_add(weight(&self.routes[r]));
                if next < cost[j] {
                    cost[j] = next;
                    via[j] = Some((i, r));
                    by_thread[j] = by_thread[i];
                    heap.push(Reverse((next, j)));
                }
            }
        }
        (cost, via, by_thread)
    }

    /// What it holds, for the measures.
    #[must_use]
    pub fn size(&self) -> Size {
        let elbows: usize = self.routes.iter().map(|r| r.elbows.len()).sum();
        let bytes = self.marks.len() * std::mem::size_of::<Landmark>()
            + self.routes.len() * std::mem::size_of::<Route>()
            + (elbows + self.thread.len()) * std::mem::size_of::<Pos>()
            + self
                .walk
                .as_ref()
                .map_or(0, |w| w.points.len() * std::mem::size_of::<Pos>());
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Size {
            landmarks: count(self.marks.len()),
            obstacles: count(self.marks.iter().filter(|m| m.barred.is_some()).count()),
            routes: count(self.routes.len()),
            redone: count(self.routes.iter().filter(|r| r.times > 1).count()),
            most_times: self.routes.iter().map(|r| r.times).max().unwrap_or(0),
            elbows: count(elbows),
            thread: count(self.thread.len()),
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
        }
    }

    /// Its landmarks by kind, for the measures: home, water, gathered,
    /// ford, obstacle, turn.
    #[must_use]
    pub fn kinds(&self) -> [u32; 6] {
        let mut k = [0; 6];
        for m in &self.marks {
            k[m.kind as usize] += 1;
        }
        k
    }

    /// The times each route was walked, for the measures.
    pub fn route_times(&self) -> impl Iterator<Item = u32> + '_ {
        self.routes.iter().map(|r| r.times)
    }
}

/// The landmarks a watcher may see another arrive at (lot C): a place it
/// knows, its home within a step on a clear line, a water, a place
/// gathered at or a ford within the reach of an elbow.
fn arrived_at(map: &Map, m: &Landmark, to: Pos, elbow: i32) -> bool {
    match m.kind {
        Kind::Home => {
            within_sight(
                m.at,
                to,
                i32::try_from(TRAIL_STEP_TILES).unwrap_or(i32::MAX),
            ) && clear_line(map, to, m.at)
        }
        Kind::Water | Kind::Gathered | Kind::Ford => within_sight(m.at, to, elbow),
        Kind::Obstacle | Kind::Turn => false,
    }
}

/// Whether the sights `(p, s)` and `(q, t)` see a tile in common.
fn boxes_meet((p, s): (Pos, i32), (q, t): (Pos, i32)) -> bool {
    (p.x - q.x).abs() <= s + t && (p.y - q.y).abs() <= s + t
}

/// Whether the tile `p` is of the thing `thing`: water (the river and
/// its fords) or rock.
fn of_thing(map: &Map, thing: Blockage, p: Pos) -> bool {
    matches!(
        (thing, map.get(p)),
        (Blockage::Water, Some(Terrain::Water | Terrain::Ford))
            | (Blockage::Rock, Some(Terrain::Rock))
    )
}

/// The tile of `thing` nearest `at` within `sight`, ring by ring: what a
/// landmark saw of what it lies on.
fn seed(map: &Map, thing: Blockage, at: Pos, sight: i32) -> Option<Pos> {
    for r in 0..=sight.max(0) {
        for dy in -r..=r {
            let edge = dy.abs() == r;
            let mut dx = -r;
            while dx <= r {
                let p = Pos::new(at.x + dx, at.y + dy);
                if of_thing(map, thing, p) {
                    return Some(p);
                }
                dx += if edge { 1 } else { 2 * r.max(1) };
            }
        }
    }
    None
}

/// The tiles of `thing` joined to `from` by tiles of it, each within one
/// of `eyes`' sight: what the body saw run on from there (lot C).
/// Its tiles are kept on a grid over its eyes' sight, each tile read
/// once (the lightening pass, 22 December 2026: in an ordered set,
/// searched again from each neighbour, it was a fifth of a run), what
/// the eyes cover marked on it first; by a hash, each tile asked of
/// every eye, when that grid would be too wide or `from` lies outside it.
fn seen_run(map: &Map, thing: Blockage, from: Pos, eyes: &[(Pos, i32)]) -> Run {
    let seen = |p: Pos| {
        eyes.iter()
            .any(|&(e, s)| (p.x - e.x).abs() <= s && (p.y - e.y).abs() <= s)
    };
    let (lo, hi) = eyes.iter().fold(
        (Pos::new(i32::MAX, i32::MAX), Pos::new(i32::MIN, i32::MIN)),
        |(lo, hi), &(e, s)| {
            (
                Pos::new(lo.x.min(e.x - s), lo.y.min(e.y - s)),
                Pos::new(hi.x.max(e.x + s), hi.y.max(e.y + s)),
            )
        },
    );
    let (wide, high) = (
        i64::from(hi.x) - i64::from(lo.x) + 1,
        i64::from(hi.y) - i64::from(lo.y) + 1,
    );
    let inside = |p: Pos| (lo.x..=hi.x).contains(&p.x) && (lo.y..=hi.y).contains(&p.y);
    if wide <= 0 || high <= 0 || wide * high > RUN_GRID_MOST || !inside(from) {
        let mut filled = Tiles::default();
        let mut ahead = vec![from];
        filled.insert((from.x, from.y));
        while let Some(p) = ahead.pop() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let q = Pos::new(p.x + dx, p.y + dy);
                    if filled.contains(&(q.x, q.y)) || !of_thing(map, thing, q) || !seen(q) {
                        continue;
                    }
                    filled.insert((q.x, q.y));
                    ahead.push(q);
                }
            }
        }
        return Run::Tiles(filled);
    }
    let wide = usize::try_from(wide).unwrap_or(0);
    let cell = |p: Pos| {
        usize::try_from(p.y - lo.y).unwrap_or(0) * wide + usize::try_from(p.x - lo.x).unwrap_or(0)
    };
    // What its eyes cover, marked once: a tile is read only there (the
    // lightening pass, 25 December 2026: asked of every eye in turn for
    // each tile of the run, it was 15 % of a run's instructions and 6 %
    // of its time).
    let mut cells = vec![Spot::Out; wide * usize::try_from(high).unwrap_or(0)];
    for &(e, s) in eyes {
        for y in e.y - s..=e.y + s {
            let row = cell(Pos::new(e.x - s, y));
            let across = usize::try_from(2 * i64::from(s) + 1).unwrap_or(0);
            cells[row..row + across].fill(Spot::Unread);
        }
    }
    let mut ahead = vec![from];
    cells[cell(from)] = Spot::In;
    while let Some(p) = ahead.pop() {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let q = Pos::new(p.x + dx, p.y + dy);
                if !inside(q) {
                    continue;
                }
                // Outside every eye's sight, or read already.
                let c = cell(q);
                if cells[c] != Spot::Unread {
                    continue;
                }
                if !of_thing(map, thing, q) {
                    cells[c] = Spot::Out;
                    continue;
                }
                cells[c] = Spot::In;
                ahead.push(q);
            }
        }
    }
    Run::Grid { lo, wide, cells }
}

/// The widest grid [`seen_run`] keeps its tiles on, in tiles (« réglé »:
/// a few megabytes).
const RUN_GRID_MOST: i64 = 1 << 22;

/// A tile of [`seen_run`]'s grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// Not read yet.
    Unread,
    /// Of the run.
    In,
    /// Not of the run: out of every eye's sight, or read and not of the
    /// thing.
    Out,
}

/// The tiles [`seen_run`] found.
enum Run {
    /// On a grid from `lo`, `wide` tiles a row.
    Grid {
        lo: Pos,
        wide: usize,
        cells: Vec<Spot>,
    },
    /// By a hash.
    Tiles(Tiles),
}

impl Run {
    /// Whether `p` is of the run.
    fn has(&self, p: Pos) -> bool {
        match self {
            Run::Tiles(tiles) => tiles.contains(&(p.x, p.y)),
            Run::Grid { lo, wide, cells } => {
                let (Ok(x), Ok(y)) = (usize::try_from(p.x - lo.x), usize::try_from(p.y - lo.y))
                else {
                    return false;
                };
                x < *wide && cells.get(y * wide + x) == Some(&Spot::In)
            }
        }
    }
}

/// A set of tiles found by a hash ([`seen_run`]).
type Tiles = HashSet<(i32, i32), BuildHasherDefault<TileHash>>;

/// A tile's hash: its two coordinates multiplied and folded in; the
/// order of a set of tiles is never read, so any spread will do.
#[derive(Default)]
struct TileHash(u64);

impl Hasher for TileHash {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }

    fn write_i32(&mut self, n: i32) {
        self.write_u64(u64::from(n.cast_unsigned()));
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(26) ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

/// The walks of others seen (lot C, 21 December 2026): what a body sees
/// another do lives in its memory as lived, on its seen side (Bandura
/// 1977; the law of « seeing is learning », [`super::seeing`]). A way it
/// sees another take, from a place it knows to a place it knows or a
/// ford it sees it wade, all in its sight, is a way it knows; and what
/// it sees as one water or one rock is one thing on its map.
impl Carte {
    /// It sees `who` step onto `to` at the tick `now` (lot C), standing
    /// at `here` and seeing `sight` tiles, on `day`: `per_tick` the
    /// thousandths of a tile a rested body walks in a tick on the
    /// reference ground. Seen arrive at a place it knows, or wade a ford,
    /// the way it saw it walk there from the last such place, all in its
    /// sight, is a way it knows ([`Carte::seen_route`]); a ford it saw
    /// waded is a ford it knows ([`Carte::seen_ford`]). `elbow`, the
    /// reach of an arrival at a place; `by_day`, the sight by day a way
    /// is kept by ([`coarse`]). Within `keep` ([`Keep`]).
    pub(super) fn watch(
        &mut self,
        map: &Map,
        by_day: &dyn Fn(Pos) -> i32,
        (who, to, now, per_tick): (u32, Pos, u64, u64),
        (here, sight, day, elbow): (Pos, i32, u32, i32),
        keep: Keep,
    ) {
        let i = if let Some(i) = self.watched.iter().position(|w| w.who == who) {
            i
        } else {
            self.watched.push(Watched {
                who,
                from: None,
                points: Vec::new(),
                walked: 0,
                last: None,
            });
            self.watched.len() - 1
        };
        {
            let w = &mut self.watched[i];
            if let Some(t) = w.last {
                w.walked = w
                    .walked
                    .saturating_add(now.saturating_sub(t).saturating_mul(per_tick));
            }
            w.last = Some(now);
        }
        let key = super::place_of(to, keep.2);
        let arrived = if map.get(to) == Some(Terrain::Ford) {
            Some(self.seen_ford(map, (to, key, day), (here, sight), keep))
        } else {
            self.lived_in(key)
                .filter(|&id| self.mark(id).is_some_and(|m| arrived_at(map, m, to, elbow)))
        };
        let from_at = self.watched[i]
            .from
            .and_then(|f| self.mark(f))
            .map(|m| m.at);
        let Some(w) = self.watched.get_mut(i).filter(|w| w.who == who) else {
            return;
        };
        if let Some(x) = arrived {
            let from = w.from.replace(x);
            let points = std::mem::take(&mut w.points);
            let walked = std::mem::take(&mut w.walked);
            if let Some(a) = from.filter(|&a| a != x) {
                self.seen_route(map, by_day, ((a, x), &points, walked), day, keep);
            }
            return;
        }
        let Some(start) = from_at else {
            return;
        };
        let last = w.points.last().copied().unwrap_or(start);
        if far(last, to) >= TRAIL_STEP_TILES * TRAIL_STEP_TILES {
            w.points.push(to);
            if w.points.len() > TRAIL_MAX {
                (w.from, w.walked) = (None, 0);
                w.points.clear();
            }
        }
    }

    /// `who` stopped walking in its sight (lot C): the time it stands is
    /// not a time it walked.
    pub(super) fn watch_stopped(&mut self, who: u32) {
        if let Some(w) = self.watched.iter_mut().find(|w| w.who == who) {
            w.last = None;
        }
    }

    /// The walks it watches, only those of the bodies `sees` still sees
    /// (lot C): one gone out of its sight, what it walked there is not
    /// seen.
    pub(super) fn watching(&mut self, sees: impl Fn(u32) -> bool) {
        self.watched.retain(|w| sees(w.who));
    }

    /// The ford at `at`, in the square `key`, it saw another wade on
    /// `day` from `here`, seeing `sight` tiles (lot C): a ford it knows,
    /// by sight only if it never stood on it, a use more once a journée
    /// it sees it waded. Its number.
    fn seen_ford(
        &mut self,
        map: &Map,
        (at, key, day): (Pos, PlaceKey, u32),
        (here, sight): (Pos, i32),
        keep: Keep,
    ) -> u32 {
        if let Some(m) = self
            .marks
            .iter_mut()
            .find(|m| m.kind == Kind::Ford && m.key == key)
        {
            let id = m.id;
            if m.looked.is_none() {
                m.looked = Some((here, sight.max(1)));
            }
            if m.day != day {
                m.times = m.times.saturating_add(1);
                m.day = day;
                self.map_news.push(MapNews::Seen(Seen::FordAgain));
            }
            return id;
        }
        let id = self.add(Kind::Ford, at, key, day);
        if let Some(i) = self.index(id) {
            let m = &mut self.marks[i];
            m.seen = true;
            m.times = 1;
            m.looked = Some((here, sight.max(1)));
            self.join(map, &[i], &[]);
        }
        // A ford is a way past its water: what bars may change.
        self.lived = self.lived.wrapping_add(1);
        self.map_news.push(MapNews::Seen(Seen::FordNew));
        self.make_room(map, keep, day);
        id
    }

    /// The way `ends` it saw another walk along `points` in the time
    /// `walked` on `day` (lot C): a route it knows, by sight only if new,
    /// a use more once a journée it sees it walked. Its time: what it saw
    /// it take, never less than a rested body takes on the reference
    /// ground along it (its first step after a stop is not seen walked).
    /// An obstacle it goes past keeps it as its passage, as a route
    /// walked ([`Carte::passed`]).
    fn seen_route(
        &mut self,
        map: &Map,
        by_day: &dyn Fn(Pos) -> i32,
        (ends, points, walked): ((u32, u32), &[Pos], u64),
        day: u32,
        keep: Keep,
    ) {
        let (Some(start), Some(end)) = (
            self.mark(ends.0).map(|m| m.at),
            self.mark(ends.1).map(|m| m.at),
        ) else {
            return;
        };
        if let Some(route) = self
            .routes
            .iter_mut()
            .find(|r| r.ends == ends || r.ends == (ends.1, ends.0))
        {
            if route.day == day {
                return;
            }
            route.times = route.times.saturating_add(1);
            route.day = day;
            self.map_news.push(MapNews::Seen(Seen::RouteAgain));
        } else {
            let mut way = Vec::with_capacity(points.len() + 2);
            way.push(start);
            way.extend_from_slice(points);
            way.push(end);
            let way = coarse(map, by_day, &way);
            let tiles = length(&way);
            self.changed();
            self.routes.push(Route {
                ends,
                elbows: way[1..way.len() - 1].to_vec(),
                tiles,
                lived: walked.max(u64::from(tiles) * 1000),
                times: 1,
                day,
                seen: true,
            });
            self.news = self.news.wrapping_add(1);
            self.map_news.push(MapNews::Seen(Seen::RouteNew));
        }
        self.passed(ends, map, (start, end), day);
        self.make_room(map, keep, day);
    }

    /// The landmarks on water or rock that one of `eyes` saw (lot C):
    /// whose look meets one of them.
    fn things_seen_from(&self, eyes: &[(Pos, i32)]) -> Vec<usize> {
        if eyes.is_empty() {
            return Vec::new();
        }
        let reach = eyes.iter().map(|e| e.1).max().unwrap_or(0);
        let (lo, hi) = eyes.iter().fold(
            (Pos::new(i32::MAX, i32::MAX), Pos::new(i32::MIN, i32::MIN)),
            |(lo, hi), (p, _)| {
                (
                    Pos::new(lo.x.min(p.x), lo.y.min(p.y)),
                    Pos::new(hi.x.max(p.x), hi.y.max(p.y)),
                )
            },
        );
        (0..self.marks.len())
            .filter(|&i| {
                let m = &self.marks[i];
                m.thing().is_some()
                    && m.looks().into_iter().any(|(p, s)| {
                        near_box(p, s.saturating_add(reach), (lo, hi))
                            && eyes.iter().any(|&e| boxes_meet((p, s), e))
                    })
            })
            .collect()
    }

    /// One water, one rock (lot C, 21 December 2026; the project lead's
    /// validated plan: « berge = même eau »): the landmarks of the marks
    /// `from` and those on the same kind of thing whose looks meet theirs
    /// or `eyes` (the points of a way it walked) are one thing when what
    /// each saw is joined by tiles of it all within the sight of those
    /// looks and eyes: it saw it run from one to the other. One label for
    /// all, theirs merged, never split (what was seen joined stays known
    /// joined while any of it is kept).
    fn join(&mut self, map: &Map, from: &[usize], eyes: &[(Pos, i32)]) {
        let mut joined_any = false;
        let seeds = &mut self.seeds;
        let mut seed_of = |marks: &[Landmark], thing: Blockage, k: usize| {
            let m = &marks[k];
            let reach = m.looks().iter().map(|l| l.1).max().unwrap_or(0);
            seeds.of(map, thing, m.at, reach)
        };
        for &i in from {
            let Some(start) = self.marks.get(i).copied() else {
                continue;
            };
            let Some(thing) = start.thing() else {
                continue;
            };
            let mut region = start.looks();
            region.extend_from_slice(eyes);
            let others: Vec<usize> = (0..self.marks.len())
                .filter(|&k| k != i && self.marks[k].thing() == Some(thing))
                .filter(|&k| {
                    self.marks[k]
                        .looks()
                        .into_iter()
                        .any(|l| region.iter().any(|&e| boxes_meet(l, e)))
                })
                .collect();
            if others.is_empty()
                || (start.water != 0 && others.iter().all(|&k| self.marks[k].water == start.water))
            {
                continue;
            }
            let Some(from_tile) = seed_of(&self.marks, thing, i) else {
                continue;
            };
            for &k in &others {
                region.extend(self.marks[k].looks());
            }
            let spots: Vec<Option<Pos>> = others
                .iter()
                .map(|&k| seed_of(&self.marks, thing, k))
                .collect();
            let of_run = self.runs.has(map, thing, from_tile, &region, &spots);
            let mut one: Vec<usize> = others
                .into_iter()
                .zip(of_run)
                .filter(|&(_, of)| of)
                .map(|(k, _)| k)
                .collect();
            if one.is_empty() {
                continue;
            }
            one.push(i);
            let mut labels: Vec<u32> = one
                .iter()
                .map(|&k| self.marks[k].water)
                .filter(|&w| w != 0)
                .collect();
            labels.sort_unstable();
            labels.dedup();
            let label = if let Some(&first) = labels.first() {
                first
            } else {
                self.next_water = self.next_water.wrapping_add(1).max(1);
                self.next_water
            };
            let mut changed = false;
            for (k, m) in self.marks.iter_mut().enumerate() {
                if m.water != label
                    && ((m.water != 0 && labels.binary_search(&m.water).is_ok())
                        || one.contains(&k))
                {
                    m.water = label;
                    changed = true;
                }
            }
            if changed {
                joined_any = true;
                self.map_news.push(MapNews::Seen(Seen::Joined));
            }
        }
        if joined_any {
            self.lived = self.lived.wrapping_add(1);
        }
    }

    /// The labels of the waters and rocks it knows a way past (lot C): a
    /// ford on it, or an obstacle of it crossed by a route, its passage.
    fn passed_waters(&self) -> Vec<u32> {
        let mut passed: Vec<u32> = self
            .marks
            .iter()
            .filter(|m| m.water != 0 && (m.kind == Kind::Ford || (m.over && m.passage.is_some())))
            .map(|m| m.water)
            .collect();
        passed.sort_unstable();
        passed.dedup();
        passed
    }
}

/// Whether the sight `sight` around `at` reaches the box the line from
/// `a` to `b` spans: an obstacle that may lie on that line.
pub(super) fn near_box(at: Pos, sight: i32, (a, b): (Pos, Pos)) -> bool {
    at.x + sight >= a.x.min(b.x)
        && at.x - sight <= a.x.max(b.x)
        && at.y + sight >= a.y.min(b.y)
        && at.y - sight <= a.y.max(b.y)
}

/// How strongly a memory used `times` times, last on `day`, holds on
/// `today` (6 December 2026): its uses, worn by the time since the last,
/// as the strength of a memory grows with each use and wanes as a power
/// of the time since (the base-level activation of ACT-R, Anderson and
/// Schooler 1991, its decay 0.5: n / √(1 + age); simplified, said: the
/// age of its last use stands for the ages of all its uses). Squared, in
/// millionths, to stay in whole numbers. A memory used once today holds
/// more than one used three times ten journées ago, less than one used
/// fifty times a month ago (before 6 December 2026's first tour, the
/// uses alone: every new route or obstacle, used once, went first and
/// the full maps forgot all they learnt, 58,087 routes in a run).
pub(super) fn hold(times: u32, day: u32, today: u32) -> u64 {
    let age = u64::from(today.saturating_sub(day));
    u64::from(times).pow(2).saturating_mul(1_000_000) / (1 + age)
}

/// Whether `a` and `b` lie within `tiles` of each other.
fn within_sight(a: Pos, b: Pos, tiles: i32) -> bool {
    far(a, b) <= i64::from(tiles) * i64::from(tiles)
}

/// The straight distance between `a` and `b`, in whole tiles.
fn dist(a: Pos, b: Pos) -> u32 {
    u32::try_from(far(a, b).isqrt()).unwrap_or(u32::MAX)
}

/// The length of a way along its points, in whole tiles.
fn length(way: &[Pos]) -> u32 {
    way.windows(2)
        .map(|w| dist(w[0], w[1]))
        .fold(0, u32::saturating_add)
}

/// `way`, the thread from `start`: it stands at `to`. Near `start` it
/// starts again; a point is kept each [`TRAIL_STEP_TILES`] from the last;
/// a loop is cut back to an earlier point only when that point lies
/// within a step along a clear line, never across water or rock.
/// Each point keeps the time `walked` to it (`lived`): a loop cut, the
/// time walked is the point's it was cut back to.
fn extend_way(
    map: &Map,
    (way, lived, walked): (&mut Vec<Pos>, &mut Vec<u32>, &mut u64),
    (start, to): (Pos, Pos),
) {
    let step = TRAIL_STEP_TILES * TRAIL_STEP_TILES;
    if far(to, start) < step {
        way.clear();
        lived.clear();
        *walked = 0;
        return;
    }
    // Not a step from the last point yet: nothing new.
    if way.last().is_some_and(|&p| far(p, to) < step) {
        return;
    }
    if let Some(i) = way
        .iter()
        .position(|&p| far(p, to) < step && clear_line(map, p, to))
    {
        way.truncate(i + 1);
        lived.truncate(i + 1);
        *walked = lived.get(i).map_or(*walked, |&t| u64::from(t));
        return;
    }
    way.push(to);
    lived.push(u32::try_from(*walked).unwrap_or(u32::MAX));
    if way.len() > TRAIL_MAX {
        thin_way(map, (way, lived));
    }
}

/// A way grown past [`TRAIL_MAX`]: the points whose two neighbours see
/// each other along a clear line are let go, the oldest first, until a
/// quarter of the way is gone; if that is not enough, the oldest points.
/// Each point's time (`lived`) goes with it.
fn thin_way(map: &Map, (way, lived): (&mut Vec<Pos>, &mut Vec<u32>)) {
    let keep = TRAIL_MAX * 3 / 4;
    let mut i = 1;
    while way.len() > keep && i + 1 < way.len() {
        if clear_line(map, way[i - 1], way[i + 1]) {
            way.remove(i);
            if i < lived.len() {
                lived.remove(i);
            }
        }
        i += 1;
    }
    if way.len() > keep {
        let cut = way.len() - keep;
        way.drain(..cut);
        lived.drain(..cut.min(lived.len()));
    }
}

/// A way walked kept coarse (D53, amended 30 November 2026, then 4
/// December 2026 for every route): from each point kept, the farthest
/// point ahead it saw on a clear line, no water nor rock that it saw from
/// the points walked between ([`seen_clear`], each with its day's
/// `sight`), at most [`COARSE_SKIP`] points ahead; the points between
/// are let go. The ends stay.
fn coarse(map: &Map, sight: &dyn Fn(Pos) -> i32, way: &[Pos]) -> Vec<Pos> {
    if way.len() < 3 {
        return way.to_vec();
    }
    let eyes: Vec<(Pos, i32)> = way.iter().map(|&p| (p, sight(p))).collect();
    let mut kept = vec![way[0]];
    let mut i = 0;
    while i + 1 < way.len() {
        let mut j = i + 1;
        while j + 1 < way.len()
            && j + 1 - i <= COARSE_SKIP
            && seen_clear(map, &eyes[i..=j + 1], (way[i], way[j + 1]))
        {
            j += 1;
        }
        kept.push(way[j]);
        i = j;
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;

    fn sight(_: Pos) -> i32 {
        60
    }

    /// What `carte` answers, every cache let go first: the same map found
    /// afresh.
    fn afresh(carte: &Carte) -> Carte {
        let mut fresh = carte.clone();
        fresh.changed();
        fresh
    }

    /// Every answer its caches give: the ways from `here` and between its
    /// landmarks, the landmark of each square, its detour.
    fn answers(carte: &Carte, here: Pos) -> Vec<Option<u64>> {
        let sees = |p: Pos| within_sight(here, p, 60);
        let ids: Vec<u32> = carte.marks.iter().map(|m| m.id).collect();
        let mut out = vec![Some(carte.detour_permille())];
        for &a in &ids {
            out.push(carte.way_tiles((here, 60, a), &sees).map(|w| w.0));
            out.push(carte.leads_to((here, 60), a, &sees).then_some(1));
            for &b in &ids {
                out.push(carte.between(a, b).map(|w| w.0));
            }
        }
        for m in &carte.marks {
            out.push(carte.lived_in(m.key).map(u64::from));
        }
        out
    }

    #[test]
    fn its_caches_give_what_its_map_found_afresh_gives() {
        // The light brain (5 December 2026): the ways between landmarks
        // and the landmark of each square are kept across its steps and
        // its arrivals where nothing of its landmarks and routes changed;
        // after each act, they answer as the same map found afresh.
        type Act<'a> = Box<dyn Fn(&mut Carte) + 'a>;
        let map = Map::filled(400, 400, Terrain::Grass);
        let mut carte = Carte::default();
        let home = (0, 0);
        let caps = ((8, 8), home, 16);
        let mut acts: Vec<Act> = vec![
            Box::new(|c| {
                c.arrive(&map, &sight, (Kind::Home, Pos::new(5, 5), (0, 0), 1), caps);
            }),
            Box::new(|c| c.walked(&map, Pos::new(100, 5), 1)),
            Box::new(|c| {
                c.arrive(
                    &map,
                    &sight,
                    (Kind::Water, Pos::new(200, 5), (12, 0), 1),
                    caps,
                );
            }),
            Box::new(|c| {
                for y in (20..=200).step_by(10) {
                    c.walked(&map, Pos::new(200, y), 1);
                }
            }),
            Box::new(|c| {
                c.arrive(
                    &map,
                    &sight,
                    (Kind::Gathered, Pos::new(200, 200), (12, 12), 2),
                    caps,
                );
            }),
            // Back home the long way, then again the same landmark.
            Box::new(|c| c.walked(&map, Pos::new(100, 150), 1)),
            Box::new(|c| {
                c.arrive(&map, &sight, (Kind::Home, Pos::new(6, 5), (0, 0), 2), caps);
            }),
            Box::new(|c| {
                c.arrive(&map, &sight, (Kind::Home, Pos::new(6, 5), (0, 0), 2), caps);
            }),
            // A shorter way to the grove: its route is shortened.
            Box::new(|c| {
                c.arrive(
                    &map,
                    &sight,
                    (Kind::Gathered, Pos::new(200, 200), (12, 12), 3),
                    caps,
                );
            }),
            // A route walked again by a shorter way: shortened.
            Box::new(|c| {
                let (grove, home) = (c.marks[2].id, c.marks[0].id);
                let way = [Pos::new(200, 200), Pos::new(150, 150), Pos::new(100, 100)];
                assert!(c.walked_route((grove, home), &way, (100, 3)));
            }),
            Box::new(|c| c.let_go(Pos::new(100, 150))),
            Box::new(|c| c.make_room(&map, ((2, 8), home, 16), 9)),
        ];
        for (i, act) in acts.drain(..).enumerate() {
            for here in [Pos::new(5, 5), Pos::new(150, 100)] {
                // Asked before and after the act: the kept answers are
                // those of the map as it is.
                let _ = answers(&carte, here);
            }
            act(&mut carte);
            for here in [Pos::new(5, 5), Pos::new(150, 100), Pos::new(200, 200)] {
                assert_eq!(
                    answers(&carte, here),
                    answers(&afresh(&carte), here),
                    "act {i}"
                );
            }
        }
        assert_eq!(
            carte.routes.iter().map(|r| r.tiles).collect::<Vec<_>>(),
            vec![140]
        );
    }

    #[test]
    fn routes_chain_landmarks_into_a_way_and_the_capacity_lets_the_oldest_go() {
        let map = Map::filled(400, 400, Terrain::Grass);
        let mut carte = Carte::default();
        let home = (0, 0);
        // Home, then a water, then a grove: two routes.
        carte.arrive(
            &map,
            &sight,
            (Kind::Home, Pos::new(5, 5), (0, 0), 1),
            ((8, 8), home, 16),
        );
        carte.walked(&map, Pos::new(100, 5), 1);
        carte.arrive(
            &map,
            &sight,
            (Kind::Water, Pos::new(200, 5), (12, 0), 1),
            ((8, 8), home, 16),
        );
        for y in 20..=200 {
            carte.walked(&map, Pos::new(200, y), 1);
        }
        let grove = carte.arrive(
            &map,
            &sight,
            (Kind::Gathered, Pos::new(200, 200), (12, 12), 2),
            ((8, 8), home, 16),
        );
        assert_eq!((grove.new_landmark, grove.route), (true, Some(false)));
        assert_eq!(carte.size().routes, 2);
        // From home, seen only where it stands, the way to the grove goes
        // by the water.
        carte.from = carte.landmark(Kind::Home, home).map(|m| m.id);
        carte.thread.clear();
        let to = carte.landmark(Kind::Gathered, (12, 12)).unwrap().id;
        let walk = carte
            .way((Pos::new(5, 5), 0, to, Goal::Place((12, 12))), &|p| {
                p == Pos::new(5, 5)
            })
            .unwrap();
        assert_eq!(walk.points.first(), Some(&Pos::new(5, 5)));
        assert!(walk.points.contains(&Pos::new(200, 5)), "{:?}", walk.points);
        assert_eq!(walk.points.last(), Some(&Pos::new(200, 200)));
        assert_eq!(walk.thread, 0);
        // Full: the landmark lived longest ago goes, with its routes; its
        // home stays.
        carte.from = Some(to);
        carte.make_room(&map, ((2, 8), home, 16), 9);
        assert!(carte.landmark(Kind::Water, (12, 0)).is_none());
        assert!(carte.landmark(Kind::Home, home).is_some());
        assert_eq!(carte.size().routes, 0);
    }

    #[test]
    fn the_answers_of_bars_hold_until_an_obstacle_is_kept_or_let_go() {
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 0..100 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut carte = Carte::default();
        let line = (Pos::new(40, 50), Pos::new(60, 50));
        assert!(!carte.bars(&map, line, (1, 30)), "nothing kept");
        // Kept: answered anew, barred.
        carte.barred(
            &map,
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        assert!(carte.bars(&map, line, (1, 30)));
        assert!(carte.bars(&map, line, (1, 30)), "the same answer");
        // Doubted out a season on: answered anew, open.
        carte.doubt_obstacles((40, 30));
        assert!(!carte.bars(&map, line, (40, 30)));
    }

    #[test]
    fn a_barred_answer_holds_across_journees_until_its_obstacle_is_fully_doubted() {
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 0..100 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut carte = Carte::default();
        carte.barred(
            &map,
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        let line = (Pos::new(40, 50), Pos::new(60, 50));
        // Its obstacles apart from the map: asked without its memo.
        let fresh = |today: u32| carte.obstacles().bars(&map, line, (today, 30));
        // Kept on journée 1, asked again each journée: the same answer as
        // a map that never answered, until the season is out (journée 31)
        // and the obstacle, unlived since journée 1, bars nothing.
        for today in [1, 2, 15, 30, 31, 40] {
            assert_eq!(carte.bars(&map, line, (today, 30)), fresh(today), "{today}");
        }
        assert!(carte.bars(&map, line, (30, 30)));
        assert!(!carte.bars(&map, line, (31, 30)));
        // Another season length: answered anew.
        assert!(!carte.bars(&map, line, (30, 20)));
    }

    #[test]
    fn its_water_known_and_what_bars_hold_as_a_map_that_never_answered_gives_them() {
        // Keep what is read (7 December 2026): `knows_water` and
        // `barred_by` keep their answers as `bars` does.
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 0..100 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let never_answered = |c: &Carte| Carte {
            memo: Memo::default(),
            memo_water: Memo::default(),
            memo_by: Memo::default(),
            ..c.clone()
        };
        let mut carte = Carte::default();
        carte.barred(
            &map,
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        let line = (Pos::new(40, 50), Pos::new(60, 50));
        let check = |carte: &Carte, days: &[u32]| {
            for &today in days {
                let fresh = never_answered(carte);
                for _ in 0..2 {
                    assert_eq!(
                        carte.barred_by(&map, line, (today, 30)),
                        fresh.barred_by(&map, line, (today, 30)),
                        "{today}"
                    );
                    assert_eq!(
                        carte.knows_water(&map, line, (today, 30)),
                        fresh.knows_water(&map, line, (today, 30)),
                        "{today}"
                    );
                }
            }
        };
        check(&carte, &[1, 2, 15]);
        assert_eq!(carte.barred_by(&map, line, (2, 30)), Some(Blockage::Water));
        assert!(!carte.knows_water(&map, line, (2, 30)));
        // Crossed on journée 3: water it knows, barring nothing, until
        // the season is out.
        carte.passed((0, 1), &map, line, 3);
        check(&carte, &[3, 15, 32, 33, 40]);
        assert_eq!(carte.barred_by(&map, line, (4, 30)), None);
        assert!(carte.knows_water(&map, line, (32, 30)));
        assert!(!carte.knows_water(&map, line, (33, 30)));
    }

    #[test]
    fn many_lines_asked_keep_their_answers_each_its_own() {
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 0..100 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut carte = Carte::default();
        carte.barred(
            &map,
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        // More lines than the memo holds, asked twice: each answer as a
        // map that never answered gives it.
        let lines: Vec<(Pos, Pos)> = (0..40)
            .flat_map(|y| {
                (0..40).map(move |x| (Pos::new(30 + x / 4, 30 + y), Pos::new(55 + x % 4, 40 + y)))
            })
            .collect();
        for _ in 0..2 {
            for &line in &lines {
                assert_eq!(
                    carte.bars(&map, line, (2, 30)),
                    carte.obstacles().bars(&map, line, (2, 30)),
                    "{line:?}"
                );
            }
        }
    }

    #[test]
    fn the_bank_it_searched_along_bars_the_lines_across_it_not_one_point() {
        // A river along x = 50; stopped at its south end after walking
        // its bank: the line across its north end is barred too.
        let mut map = Map::filled(100, 200, Terrain::Grass);
        for y in 0..200 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let north = (Pos::new(40, 30), Pos::new(60, 30));
        let mut alone = Carte::default();
        alone.barred(
            &map,
            (Pos::new(48, 150), (3, 9), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        assert!(
            !alone.bars(&map, north, (1, 30)),
            "one point sees its own stretch only"
        );
        let mut carte = Carte::default();
        let bank = [
            (Pos::new(48, 110), 10),
            (Pos::new(48, 70), 10),
            (Pos::new(48, 32), 10),
        ];
        carte.barred(
            &map,
            (Pos::new(48, 150), (3, 9), 1),
            (Blockage::Water, 10),
            &bank,
            ((128, 128), (0, 0), 16),
        );
        assert!(carte.bars(&map, north, (1, 30)));
        assert!(carte.bars(&map, (Pos::new(40, 150), Pos::new(60, 150)), (1, 30)));
        // Lived again in the same square from its stop alone: the bank
        // it kept stays.
        carte.barred(
            &map,
            (Pos::new(47, 152), (3, 9), 2),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        assert!(carte.bars(&map, north, (2, 30)));
        // Stood beyond the river within sight of a point of the bank: the
        // water is still there, lived again on the journée it stood there
        // (6 December 2026: before, lot 2 let it go).
        carte.stood_beyond(&map, Pos::new(52, 70), 40);
        assert!(carte.landmarks().any(|m| m.barred.is_some() && m.day == 40));
        assert!(
            carte.bars(&map, north, (40, 30)),
            "the water is still there"
        );
        // A route walked past it: a way past it lived, out of reach no
        // more, the water known.
        let a = carte.add(Kind::Water, Pos::new(40, 32), (2, 2), 40);
        let b = carte.add(Kind::Gathered, Pos::new(60, 32), (3, 2), 40);
        carte.passed((a, b), &map, (Pos::new(40, 32), Pos::new(60, 32)), 40);
        assert_eq!(carte.map_news(), vec![MapNews::Crossed]);
        assert!(!carte.bars(&map, north, (40, 30)), "a way past it lived");
        assert!(carte.knows_water(&map, north, (40, 30)));
        // Barred there again: out of reach again from there.
        carte.barred(
            &map,
            (Pos::new(47, 152), (3, 9), 41),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0), 16),
        );
        assert!(carte.bars(&map, north, (41, 30)));
    }

    #[test]
    fn a_way_seen_taken_is_known_and_the_water_it_follows_is_one_water() {
        // A river along x = 50, a ford at (50, 100). The watcher knows a
        // place it gathered at on the west bank and its home on the east
        // one; it was barred by the river far north, out of its sight now.
        let mut map = Map::filled(100, 200, Terrain::Grass);
        for y in 0..200 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        map.set(Pos::new(50, 100), Terrain::Ford);
        let keep: Keep = ((128, 128), (4, 6), 16);
        let key = |p: Pos| super::super::place_of(p, 16);
        let mut carte = Carte::default();
        let (g, h) = (Pos::new(40, 100), Pos::new(70, 100));
        let gathered = carte.add(Kind::Gathered, g, key(g), 1);
        let home = carte.add(Kind::Home, h, key(h), 1);
        carte.barred(
            &map,
            (Pos::new(48, 30), key(Pos::new(48, 30)), 1),
            (Blockage::Water, 20),
            &[],
            keep,
        );
        let north = (Pos::new(40, 30), Pos::new(60, 30));
        assert!(carte.bars(&map, north, (2, 30)));
        // Another walks from the place to the ford, wades it, and walks
        // home, all in the sight of the watcher at (45, 90).
        let day_sight = |_: Pos| 20;
        let watch = |carte: &mut Carte, who: u32, day: u32| {
            for (n, x) in (40..=70).enumerate() {
                let now = u64::from(day) * 1000 + n as u64 * 5;
                carte.watch(
                    &map,
                    &day_sight,
                    (who, Pos::new(x, 100), now, 200),
                    (Pos::new(45, 90), 30, day, 4),
                    keep,
                );
            }
        };
        watch(&mut carte, 7, 2);
        let news = carte.map_news();
        assert!(news.contains(&MapNews::Seen(Seen::FordNew)), "{news:?}");
        let ford = carte.landmark(Kind::Ford, key(Pos::new(50, 100))).unwrap();
        assert!(ford.seen, "a ford known by sight");
        let ford = ford.id;
        let seen: Vec<_> = carte.routes().iter().filter(|r| r.seen).collect();
        assert_eq!(seen.len(), 2, "the place to the ford, the ford home");
        assert!(
            seen.iter()
                .all(|r| [gathered, home].contains(&r.ends.0)
                    || [gathered, home].contains(&r.ends.1))
        );
        // Seen again the same journée by another: no use more; the next
        // journée, one.
        watch(&mut carte, 8, 2);
        assert!(!carte.map_news().contains(&MapNews::Seen(Seen::RouteAgain)));
        watch(&mut carte, 8, 3);
        assert!(carte.map_news().contains(&MapNews::Seen(Seen::RouteAgain)));
        // The ford's water and the water that barred it up north are not
        // yet one: nothing it saw joins them.
        assert!(
            carte.bars(&map, north, (3, 30)),
            "two waters as far as it knows"
        );
        // It walks up its bank from the place to a water by the barred
        // stretch: the river it followed is one water, and the ford a way
        // past it there too.
        carte.arrive(&map, &day_sight, (Kind::Gathered, g, key(g), 3), keep);
        carte.set_thread((0..4).map(|i| Pos::new(45, 84 - 16 * i)).collect());
        let w = Pos::new(49, 36);
        carte.arrive(&map, &day_sight, (Kind::Water, w, key(w), 3), keep);
        assert!(carte.map_news().contains(&MapNews::Seen(Seen::Joined)));
        assert!(!carte.bars(&map, north, (3, 30)), "a way past its water");
        assert!(carte.knows_water(&map, north, (3, 30)));
        assert!(carte.passages(&map, north, (3, 30)).contains(&ford));
        // Waded by itself, the ford is lived.
        carte.arrive(
            &map,
            &day_sight,
            (Kind::Ford, Pos::new(50, 100), key(Pos::new(50, 100)), 4),
            keep,
        );
        assert!(
            !carte
                .landmark(Kind::Ford, key(Pos::new(50, 100)))
                .unwrap()
                .seen
        );
        assert!(carte.map_news().contains(&MapNews::Seen(Seen::Walked)));
    }

    #[test]
    fn on_a_route_out_of_sight_of_its_landmarks_its_way_goes_on_along_the_route() {
        // Two landmarks joined by a route with elbows; it stands by the
        // middle elbow and sees only that one: its way goes on along the
        // route to the far landmark, as long as what is left of it.
        let mut carte = Carte::default();
        let a = carte.add(Kind::Water, Pos::new(0, 0), (0, 0), 1);
        let b = carte.add(Kind::Water, Pos::new(300, 0), (9, 0), 1);
        carte.routes.push(Route {
            ends: (a, b),
            elbows: vec![Pos::new(100, 0), Pos::new(200, 0)],
            tiles: 300,
            lived: 0,
            times: 1,
            day: 1,
            seen: false,
        });
        let here = Pos::new(100, 5);
        let sees = |p: Pos| within_sight(here, p, 20);
        let walk = carte
            .way((here, 0, b, Goal::Spot(Pos::new(300, 0))), &sees)
            .expect("the way along the route");
        assert_eq!(
            walk.points,
            vec![Pos::new(100, 0), Pos::new(200, 0), Pos::new(300, 0)]
        );
        assert_eq!(walk.tiles, 5 + 200);
        // Farther on, what is left is shorter by what it walked.
        let here = Pos::new(200, 5);
        let sees = |p: Pos| within_sight(here, p, 20);
        let walk = carte
            .way((here, 0, b, Goal::Spot(Pos::new(300, 0))), &sees)
            .expect("the way along the route");
        assert_eq!(walk.tiles, 5 + 100);
    }

    #[test]
    fn the_way_between_two_landmarks_is_its_routes_either_way_kept_till_the_map_changes() {
        // Lot A of the search for food (5 December 2026): the walk home
        // from a place is its routes from its home's landmark, walked
        // either way; found once, let go when the map changes.
        let mut carte = Carte::default();
        let home = carte.add(Kind::Home, Pos::new(0, 0), (0, 0), 1);
        let ford = carte.add(Kind::Ford, Pos::new(0, 300), (0, 9), 1);
        let place = carte.add(Kind::Gathered, Pos::new(100, 0), (3, 0), 1);
        // Each walked rested on the reference ground: its time its tiles.
        for (ends, tiles) in [((home, ford), 310), ((place, ford), 320)] {
            carte.routes.push(Route {
                ends,
                elbows: Vec::new(),
                tiles,
                lived: u64::from(tiles) * 1000,
                times: 1,
                day: 1,
                seen: false,
            });
        }
        // Round by the ford, not the 100 tiles straight: the time it
        // lived on its routes (17 December 2026).
        assert_eq!(
            carte.between(home, place),
            Some((630_000, Pos::new(0, 0), Pos::new(100, 0)))
        );
        assert_eq!(
            carte.between(place, home),
            Some((630_000, Pos::new(100, 0), Pos::new(0, 0)))
        );
        // A route walked straight: the map changed, the way is the new one.
        carte.walked_route(
            (home, place),
            &[Pos::new(0, 0), Pos::new(100, 0)],
            (100_000, 2),
        );
        assert_eq!(carte.between(home, place).map(|w| w.0), Some(100_000));
        // No route to a landmark: no way known.
        let alone = carte.add(Kind::Water, Pos::new(900, 900), (28, 28), 2);
        assert_eq!(carte.between(home, alone), None);
    }

    #[test]
    fn its_ways_from_where_it_stands_are_found_once_and_let_go_when_its_map_changes() {
        // Lot 3d: the ways from one place at one tick are found once; each
        // landmark's length is the one `way` gives; a change of the map
        // lets them go.
        let mut carte = Carte::default();
        let a = carte.add(Kind::Water, Pos::new(0, 0), (0, 0), 1);
        let b = carte.add(Kind::Water, Pos::new(300, 0), (9, 0), 1);
        let c = carte.add(Kind::Water, Pos::new(300, 300), (9, 9), 1);
        for (ends, elbows, tiles) in [
            ((a, b), vec![Pos::new(100, 0), Pos::new(200, 0)], 300),
            ((b, c), vec![Pos::new(300, 150)], 320),
        ] {
            carte.routes.push(Route {
                ends,
                elbows,
                tiles,
                lived: 0,
                times: 1,
                day: 1,
                seen: false,
            });
        }
        let here = Pos::new(5, 5);
        let sees = |p: Pos| within_sight(here, p, 20);
        for to in [a, b, c] {
            let walk = carte
                .way((here, 7, to, Goal::Spot(Pos::new(0, 0))), &sees)
                .expect("a way");
            let (tiles, at) = carte.way_tiles((here, 7, to), &sees).expect("a way");
            assert_eq!(tiles, walk.tiles);
            assert_eq!(Some(&at), walk.points.last());
        }
        let to_a = u64::from(dist(here, Pos::new(0, 0)));
        assert_eq!(
            carte.way_tiles((here, 7, c), &sees).map(|w| w.0),
            Some(to_a + 300 + 320)
        );
        // Its map changes (a route let go to make room): found again.
        carte.make_room(
            &Map::filled(400, 400, Terrain::Grass),
            ((3, 1), (0, 0), 16),
            9,
        );
        assert_eq!(carte.way_tiles((here, 7, c), &sees), None);
    }

    #[test]
    fn a_thread_past_its_bound_is_thinned_only_along_clear_lines() {
        let mut map = Map::filled(200, 200, Terrain::Grass);
        for y in 0..190 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        // Past its bound, the points whose neighbours see each other go
        // first, never one whose loss would cross the river.
        let mut long: Vec<Pos> = (0..=TRAIL_MAX)
            .map(|i| {
                let i = i32::try_from(i).unwrap();
                Pos::new(if i % 2 == 0 { 42 } else { 45 }, 1 + (i % 180))
            })
            .collect();
        let mut times = vec![0; long.len()];
        thin_way(&map, (&mut long, &mut times));
        assert_eq!(times.len(), long.len());
        assert!(long.len() <= TRAIL_MAX * 3 / 4);
        // A zigzag between two rows of water, each point dry: no point's
        // neighbours see each other, so the oldest go, the latest kept.
        let n = i32::try_from(TRAIL_MAX).unwrap() + 1;
        let mut rows = Map::filled(u32::try_from(3 * n + 20).unwrap(), 30, Terrain::Grass);
        for x in 0..3 * n + 20 {
            rows.set(Pos::new(x, 10), Terrain::Water);
            rows.set(Pos::new(x, 20), Terrain::Water);
        }
        let zigzag: Vec<Pos> = (0..n)
            .map(|i| Pos::new(10 + 3 * i, if i % 2 == 0 { 10 } else { 20 }))
            .collect();
        for &p in &zigzag {
            rows.set(p, Terrain::Grass);
        }
        let mut wide = zigzag.clone();
        let mut times = vec![0; wide.len()];
        thin_way(&rows, (&mut wide, &mut times));
        assert_eq!(times.len(), wide.len());
        assert_eq!(wide.len(), TRAIL_MAX * 3 / 4);
        assert_eq!(wide.last(), zigzag.last());
        assert!(wide.windows(2).all(|w| w[0].y != w[1].y));
    }

    /// A route `ends` walked `times` times, last on `day`, along
    /// `elbows`.
    fn route(ends: (u32, u32), elbows: Vec<Pos>, (times, day): (u32, u32)) -> Route {
        Route {
            ends,
            elbows,
            tiles: 100,
            lived: 0,
            times,
            day,
            seen: false,
        }
    }

    #[test]
    fn a_full_map_forgets_the_route_used_least_not_the_oldest() {
        // 6 December 2026, the project lead: « quand la mémoire doit vider
        // des trajets, elle vide celle qu'on utilise le moins ». A route
        // walked three times long ago outlasts one walked once since; a
        // memory's uses are worn by the time since the last ([`hold`]).
        let map = Map::filled(400, 400, Terrain::Grass);
        let mut carte = Carte::default();
        let home = carte.add(Kind::Home, Pos::new(5, 5), (0, 0), 1);
        let water = carte.add(Kind::Water, Pos::new(200, 5), (12, 0), 1);
        let grove = carte.add(Kind::Gathered, Pos::new(200, 200), (12, 12), 1);
        carte.routes.push(route((home, water), vec![], (3, 1)));
        carte.routes.push(route((home, grove), vec![], (1, 5)));
        carte.from = Some(home);
        carte.make_room(&map, ((8, 1), (0, 0), 16), 9);
        assert_eq!(carte.routes.len(), 1);
        assert_eq!(
            carte.routes[0].ends,
            (home, water),
            "the oldest, used most, stays"
        );
        // A landmark too: arrived at again and again (a bite after a bite
        // counts once), the water used more than a grove lived lately
        // goes last.
        let mut carte = Carte::default();
        let keep = ((3, 8), (0, 0), 16);
        carte.arrive(&map, &sight, (Kind::Home, Pos::new(5, 5), (0, 0), 1), keep);
        for day in 1..4 {
            carte.arrive(
                &map,
                &sight,
                (Kind::Water, Pos::new(200, 5), (12, 0), day),
                keep,
            );
            carte.arrive(
                &map,
                &sight,
                (Kind::Water, Pos::new(200, 6), (12, 0), day),
                keep,
            );
            carte.arrive(
                &map,
                &sight,
                (Kind::Home, Pos::new(5, 5), (0, 0), day),
                keep,
            );
        }
        assert_eq!(
            carte.landmark(Kind::Water, (12, 0)).map(|m| m.times),
            Some(3)
        );
        carte.arrive(
            &map,
            &sight,
            (Kind::Gathered, Pos::new(200, 200), (12, 12), 9),
            keep,
        );
        carte.arrive(&map, &sight, (Kind::Home, Pos::new(5, 5), (0, 0), 9), keep);
        carte.arrive(
            &map,
            &sight,
            (Kind::Gathered, Pos::new(300, 300), (18, 18), 10),
            keep,
        );
        let landmarks: Vec<(Kind, PlaceKey)> = carte.landmarks().map(|m| (m.kind, m.key)).collect();
        assert_eq!(
            landmarks,
            vec![
                (Kind::Home, (0, 0)),
                (Kind::Water, (12, 0)),
                (Kind::Gathered, (18, 18))
            ]
        );
    }

    #[test]
    fn a_route_forgotten_leaves_its_turns_round_water_as_landmarks() {
        // 6 December 2026, the project lead: « garder des éléments clés
        // d'un endroit, mais plus se souvenir du chemin dans son ensemble
        // ». A lake between home and a grove: the route went round its
        // end. Forgotten, the turn round the lake stays a landmark, with
        // the route's uses; an elbow on open ground does not.
        let mut map = Map::filled(400, 400, Terrain::Grass);
        for x in 20..180 {
            for y in 90..110 {
                map.set(Pos::new(x, y), Terrain::Water);
            }
        }
        let mut carte = Carte::default();
        let home = carte.add(Kind::Home, Pos::new(100, 20), (6, 1), 1);
        let grove = carte.add(Kind::Gathered, Pos::new(100, 180), (6, 11), 1);
        let (turn, open) = (Pos::new(200, 100), Pos::new(150, 160));
        carte
            .routes
            .push(route((home, grove), vec![turn, open], (5, 3)));
        carte.from = Some(home);
        carte.make_room(&map, ((8, 0), (6, 1), 16), 9);
        assert_eq!(carte.routes.len(), 0);
        let kept: Vec<(Kind, Pos, u32, u32)> = carte
            .landmarks()
            .filter(|m| m.kind == Kind::Turn)
            .map(|m| (m.kind, m.at, m.times, m.day))
            .collect();
        assert_eq!(kept, vec![(Kind::Turn, turn, 5, 3)]);
        assert_eq!(carte.map_news(), vec![MapNews::Forgot { turns: 1 }]);
        assert_eq!(carte.turn_in((12, 6)), Some(turn));
        // Its ends stay landmarks. Room needed, the least used goes
        // first: the grove, never arrived at, before the turn of a way
        // walked five times; then the turn.
        assert!(carte.mark(home).is_some() && carte.mark(grove).is_some());
        carte.make_room(&map, ((2, 0), (6, 1), 16), 9);
        assert!(carte.mark(grove).is_none() && carte.turn_in((12, 6)).is_some());
        carte.make_room(&map, ((1, 0), (6, 1), 16), 9);
        assert!(carte.landmarks().all(|m| m.kind != Kind::Turn));
    }
}
