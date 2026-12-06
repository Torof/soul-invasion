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
//!   from the other bank the line crosses nothing it remembers. It fades
//!   by what is lived: standing on its other side, a route walked across
//!   it, the capacity, and its age doubted as D67 doubts one's own memory
//!   (a season unlived, fully doubted: it knows nothing of it now). No
//!   duration is written.
//!
//! Nothing here is told at the fire nor given: everything is lived (lot 4
//! tells routes and obstacles). The capacity (`carte.landmarks`, `carte.routes`) is an
//! innate limit of the memory, a D30 placeholder; past it the landmark or
//! route lived longest ago goes first (lot 4 wears the times and varies
//! the capacity by person).

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

use super::{PlaceKey, clear_line, far, seen_clear};
use crate::Blockage;
use crate::map::{Map, Pos};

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

    /// Whether one of its eyes sees water or rock across the line
    /// `(a, b)`, its age aside.
    fn sees_across(&self, map: &Map, (a, b): (Pos, Pos)) -> bool {
        self.eyes().any(|(at, sight, _)| {
            near_box(at, sight, (a, b)) && !seen_clear(map, &[(at, sight)], (a, b))
        })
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fade {
    /// It stood on the other side of what barred it.
    Beyond,
    /// It walked a route whose line crossed it: it found the way round.
    Route,
    /// Its map was full: lived longest ago, it went first.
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
            Self::Beyond => "beyond",
            Self::Route => "route",
            Self::Room => "room",
            Self::Doubt => "doubt",
        }
    }
}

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
    /// The walk it felt the last time, in thousandths of a game minute at
    /// its pace then (D53, amended 26 November 2026: one clock).
    pub milliminutes: u64,
    /// The times it walked it.
    pub times: u32,
    /// The last journée it did.
    pub day: u32,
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
    /// The walk by the map it walks now.
    pub(super) walk: Option<Walk>,
    /// The obstacles let go since last read, and why, for the measures
    /// ([`Carte::faded`]).
    faded: Vec<Fade>,
    /// Bumped each time an obstacle is kept, lived again or let go: the
    /// answers of [`Carte::bars`] kept in `memo` hold while it holds.
    lived: u32,
    /// The last answers of [`Carte::bars`] (lot 3): a body asks the same
    /// lines again and again while it stands and works; nothing it lived
    /// changed, the answer is the same.
    memo: Memo,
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
}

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
/// landmark the ways start from and each landmark's tiles by its routes,
/// and the learnt detour. A cache, as [`Ways`]: let go by every change of
/// the map.
#[derive(Debug, Clone, Default)]
struct FromMark(RefCell<(Option<FromLandmark>, Option<u64>)>);

/// The tiles from one landmark (its index) to every other.
type FromLandmark = (usize, Arc<Vec<u64>>);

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

/// Answers of [`Carte::bars`], each with the line, the journées it holds
/// for and the map's `lived` count it was given for (a cache: two maps
/// holding the same landmarks are the same whatever they remember of
/// their answers).
#[derive(Debug, Clone, Default)]
struct Memo(RefCell<Vec<Option<Answer>>>);

/// One answer kept by [`Memo`].
#[derive(Debug, Clone, Copy)]
struct Answer {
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
    bars: bool,
}

/// The sets of answers [`Memo`] keeps (the cost study of 6 December 2026:
/// with 64 answers, 3.7 million of 10.6 million were asked again after
/// another line had taken their place, the same journée, the same map).
const MEMO_SETS: usize = 256;

/// The answers of one set: a new answer takes the place of its set's
/// oldest.
const MEMO_WAYS: usize = 4;

impl PartialEq for Memo {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Memo {}

impl Memo {
    /// The first slot of the line's set.
    fn set((a, b): (Pos, Pos)) -> usize {
        let h = [a.x, a.y, b.x, b.y].iter().fold(0x9e37_79b9_u32, |h, &v| {
            (h ^ v.cast_unsigned()).wrapping_mul(0x0100_0193)
        });
        usize::try_from(h >> 16).unwrap_or(0) % MEMO_SETS * MEMO_WAYS
    }

    fn get(&self, line: (Pos, Pos), (today, season): (u32, u32), lived: u32) -> Option<bool> {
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
            .map(|a| a.bars)
    }

    fn put(&self, answer: Answer) {
        let mut memo = self.0.borrow_mut();
        if memo.is_empty() {
            memo.resize(MEMO_SETS * MEMO_WAYS, None);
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
    /// The map changed: the ways found from where it stood are let go
    /// (lot 3d).
    fn changed(&mut self) {
        self.moved();
        *self.from_mark.0.get_mut() = (None, None);
        *self.lived_index.0.get_mut() = None;
        *self.neighbours.0.get_mut() = None;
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
    /// landmark `to` is, in tiles, with where each stands (lot A of the
    /// search for food, 5 December 2026: the walk home from a place, the
    /// routes walked either way). The ways from `from` to every landmark
    /// are found once while the map holds. `None`: no way it knows.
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
            let cost = Arc::new(self.shortest_all(&[(a, 0, false)]).0);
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
        // Entries: by the thread to its start, or straight to a landmark
        // seen.
        let mut entries = Vec::new();
        if let Some(i) = self.from.and_then(|id| self.index(id)) {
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
        let (cost, via, by_thread) = self.shortest_all(&entries);
        let reached = Arc::new(Reached {
            here,
            view,
            shape: self.shape.0,
            onto,
            cost,
            via,
            by_thread,
        });
        *self.ways.0.borrow_mut() = Some(Arc::clone(&reached));
        reached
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

    /// Its thread laid as `thread` (a test's shortcut for a walk).
    #[cfg(test)]
    pub(super) fn set_thread(&mut self, thread: Vec<Pos>) {
        self.changed();
        self.thread = thread;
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
    /// kept, an obstacle it stands beyond is let go (lot 2, [`Fade::Beyond`]).
    pub(super) fn walked(&mut self, map: &Map, to: Pos) {
        self.moved();
        let Some(start) = self.start().map(|m| m.at) else {
            return;
        };
        let before = self.thread.last().copied();
        extend_way(map, &mut self.thread, (start, to));
        if self.thread.last() == Some(&to) && before != Some(to) {
            self.stood_beyond(map, to);
        }
    }

    /// It stands at `here`: an obstacle whose sight the line from it to
    /// here crosses water or rock in stands behind it, and it came round
    /// (lot 2): the memory « no way past there » is lived false.
    fn stood_beyond(&mut self, map: &Map, here: Pos) {
        let gone: Vec<u32> = self
            .marks
            .iter()
            .filter(|m| {
                m.eyes().any(|(at, sight, _)| {
                    near_box(at, sight, (here, here))
                        && !seen_clear(map, &[(at, sight)], (at, here))
                })
            })
            .map(|m| m.id)
            .collect();
        self.let_obstacles_go(&gone, Fade::Beyond);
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
    /// lived again if it held one. At most `cap` landmarks (`home` kept
    /// whatever its age).
    /// `bank`, the other points of its way it saw it from (lot 3b): kept
    /// with it, before what it kept there already, a sight apart, at
    /// most [`BANK_EYES`].
    pub(super) fn barred(
        &mut self,
        (at, key, day): (Pos, PlaceKey, u32),
        (cause, sight): (Blockage, i32),
        bank: &[(Pos, i32)],
        (cap, home): ((usize, usize), PlaceKey),
    ) -> Barred {
        self.changed();
        let found = self
            .marks
            .iter()
            .find(|m| m.kind == Kind::Obstacle && m.key == key)
            .map(|m| m.id);
        let new = found.is_none();
        let id = found.unwrap_or_else(|| self.add(Kind::Obstacle, at, key, day));
        if let Some(m) = self.marks.iter_mut().find(|m| m.id == id) {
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
            m.barred = Some((cause, sight));
            m.bank = [None; BANK_EYES];
            for (slot, &eye) in m.bank.iter_mut().zip(&kept[1..]) {
                *slot = Some(eye);
            }
        }
        self.lived = self.lived.wrapping_add(1);
        self.make_room(cap, home);
        Barred { cause, new }
    }

    /// Whether the line from `here` to `to` crosses water or rock within
    /// the sight of an obstacle it keeps (lot 2; the study's § 3.4, step
    /// « barré »): out of reach from here, as far as it knows. One fully
    /// doubted by its age (`today`, a season of `season_days`) bars
    /// nothing: it knows nothing of it now.
    /// The answer is kept until something lived changes the obstacles,
    /// or one it read is fully doubted (lot 3: a body standing at its work
    /// asked the same lines at each thought, 132 million times in a run;
    /// the cost study of 6 December 2026: before, until the journée
    /// turned).
    pub(super) fn bars(&self, map: &Map, line: (Pos, Pos), when: (u32, u32)) -> bool {
        if let Some(bars) = self.memo.get(line, when, self.lived) {
            return bars;
        }
        let (bars, until) = bars_until(self.marks.iter().flat_map(Landmark::eyes), map, line, when);
        self.memo.put(Answer {
            line,
            from: when.0,
            until,
            season: when.1,
            lived: self.lived,
            bars,
        });
        bars
    }

    /// What bars the line from `here` to `to`, as [`Carte::bars`]: the
    /// cause kept with the newest obstacle that, alone, sees it barred.
    pub(super) fn barred_by(
        &self,
        map: &Map,
        line: (Pos, Pos),
        when: (u32, u32),
    ) -> Option<Blockage> {
        self.marks
            .iter()
            .filter(|m| m.barred.is_some())
            .filter(|m| bars(m.eyes(), map, line, when))
            .max_by_key(|m| m.day)
            .and_then(|m| m.barred.map(|(cause, _)| cause))
    }

    /// Its obstacles, apart from the map (to ask [`Obstacles::bars`] while
    /// the map changes).
    pub(super) fn obstacles(&self) -> Obstacles {
        Obstacles(self.marks.iter().flat_map(Landmark::eyes).collect())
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

    /// It arrived at a landmark of `kind` at `at`, in the square `key`,
    /// on `day` (the study, § 3.2.1): the thread from the landmark it
    /// started at becomes a route, kept coarse ([`coarse`], `sight` the
    /// day's sight at a point); a route it knew is walked again: one time
    /// more, the shorter of its two ways kept, the walk felt now
    /// (`tile_umin`, its pace). The thread starts again from here. At
    /// most `cap` landmarks and routes (`home` kept whatever its age).
    pub(super) fn arrive(
        &mut self,
        map: &Map,
        sight: &dyn Fn(Pos) -> i32,
        (kind, at, key, day): (Kind, Pos, PlaceKey, u32),
        (tile_umin, cap, home): (u64, (usize, usize), PlaceKey),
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
        let route = match self.from.and_then(|f| self.mark(f).map(|m| (f, m.at))) {
            Some((from, start)) if from != id => {
                let mut way = Vec::with_capacity(self.thread.len() + 2);
                way.push(start);
                way.extend_from_slice(&self.thread);
                way.push(at);
                let way = coarse(map, sight, &way);
                // A route whose line crosses an obstacle it kept: it
                // found the way round (lot 2, [`Fade::Route`]).
                let gone: Vec<u32> = self
                    .marks
                    .iter()
                    .filter(|m| m.sees_across(map, (start, at)))
                    .map(|m| m.id)
                    .collect();
                self.let_obstacles_go(&gone, Fade::Route);
                Some(self.walked_route((from, id), &way, (tile_umin, day)))
            }
            _ => None,
        };
        if let Some(m) = self.marks.iter_mut().find(|m| m.id == id) {
            m.times = m.times.saturating_add(1);
            m.day = day;
        }
        self.from = Some(id);
        self.thread.clear();
        self.moved();
        self.make_room(cap, home);
        Learnt {
            kind,
            new_landmark,
            route,
        }
    }

    /// The route `ends` walked along `way` (its ends included): a new
    /// one, or one it knew walked again (`true`).
    fn walked_route(
        &mut self,
        ends: (u32, u32),
        way: &[Pos],
        (tile_umin, day): (u64, u32),
    ) -> bool {
        let tiles = length(way);
        let milliminutes = u64::from(tiles).saturating_mul(tile_umin) / 1000;
        let elbows = way[1..way.len() - 1].to_vec();
        let known = self
            .routes
            .iter_mut()
            .find(|r| r.ends == ends || r.ends == (ends.1, ends.0));
        if let Some(route) = known {
            route.times = route.times.saturating_add(1);
            route.day = day;
            route.milliminutes = u64::from(tiles.min(route.tiles)).saturating_mul(tile_umin) / 1000;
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
            milliminutes,
            times: 1,
            day,
        });
        self.news = self.news.wrapping_add(1);
        false
    }

    /// Past its capacity, the landmark or route lived longest ago goes
    /// first, the fewer times walked first among those of a journée; a
    /// landmark takes its routes with it. Its home and the landmark its
    /// thread started from stay.
    fn make_room(&mut self, (landmarks, routes): (usize, usize), home: PlaceKey) {
        if self.marks.len() > landmarks.max(1) || self.routes.len() > routes {
            self.changed();
        }
        while self.marks.len() > landmarks.max(1) {
            let keep =
                |m: &Landmark| (m.kind == Kind::Home && m.key == home) || Some(m.id) == self.from;
            let Some(i) = (0..self.marks.len())
                .filter(|&i| !keep(&self.marks[i]))
                .min_by_key(|&i| (self.marks[i].day, self.marks[i].times, self.marks[i].id))
            else {
                break;
            };
            let gone = self.marks.remove(i);
            if gone.barred.is_some() {
                self.faded.push(Fade::Room);
                self.lived = self.lived.wrapping_add(1);
            }
            self.routes
                .retain(|r| r.ends.0 != gone.id && r.ends.1 != gone.id);
        }
        while self.routes.len() > routes {
            let Some(i) = (0..self.routes.len()).min_by_key(|&i| {
                let r = &self.routes[i];
                (r.day, r.times, r.ends)
            }) else {
                break;
            };
            self.routes.remove(i);
        }
    }

    /// The point `p` of its thread walked back to, there or barred short
    /// of it: the thread let go from it on.
    pub(super) fn let_go(&mut self, p: Pos) {
        self.moved();
        if let Some(i) = self.thread.iter().position(|&t| t == p) {
            self.thread.truncate(i);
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
    /// [`Carte::shortest`]) to every landmark at once (lot 3d): each
    /// landmark's tiles (`u64::MAX` unreached), its route and landmark
    /// before it, and whether its entry was by the thread. The same ways
    /// as [`Carte::shortest`] to each: a landmark's way is settled before
    /// the search goes on from it.
    #[allow(clippy::type_complexity)]
    fn shortest_all(
        &self,
        entries: &[(usize, u64, bool)],
    ) -> (Vec<u64>, Vec<Option<(usize, usize)>>, Vec<bool>) {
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
                let next = c.saturating_add(u64::from(self.routes[r].tiles));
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
    /// ford, obstacle.
    #[must_use]
    pub fn kinds(&self) -> [u32; 5] {
        let mut k = [0; 5];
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

/// Whether the sight `sight` around `at` reaches the box the line from
/// `a` to `b` spans: an obstacle that may lie on that line.
pub(super) fn near_box(at: Pos, sight: i32, (a, b): (Pos, Pos)) -> bool {
    at.x + sight >= a.x.min(b.x)
        && at.x - sight <= a.x.max(b.x)
        && at.y + sight >= a.y.min(b.y)
        && at.y - sight <= a.y.max(b.y)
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
fn extend_way(map: &Map, way: &mut Vec<Pos>, (start, to): (Pos, Pos)) {
    let step = TRAIL_STEP_TILES * TRAIL_STEP_TILES;
    if far(to, start) < step {
        way.clear();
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
        return;
    }
    way.push(to);
    if way.len() > TRAIL_MAX {
        thin_way(map, way);
    }
}

/// A way grown past [`TRAIL_MAX`]: the points whose two neighbours see
/// each other along a clear line are let go, the oldest first, until a
/// quarter of the way is gone; if that is not enough, the oldest points.
fn thin_way(map: &Map, way: &mut Vec<Pos>) {
    let keep = TRAIL_MAX * 3 / 4;
    let mut i = 1;
    while way.len() > keep && i + 1 < way.len() {
        if clear_line(map, way[i - 1], way[i + 1]) {
            way.remove(i);
        }
        i += 1;
    }
    if way.len() > keep {
        let cut = way.len() - keep;
        way.drain(..cut);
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
        let caps = (100, (8, 8), home);
        let mut acts: Vec<Act> = vec![
            Box::new(|c| {
                c.arrive(&map, &sight, (Kind::Home, Pos::new(5, 5), (0, 0), 1), caps);
            }),
            Box::new(|c| c.walked(&map, Pos::new(100, 5))),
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
                    c.walked(&map, Pos::new(200, y));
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
            Box::new(|c| c.walked(&map, Pos::new(100, 150))),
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
            Box::new(|c| c.make_room((2, 8), home)),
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
            (100, (8, 8), home),
        );
        carte.walked(&map, Pos::new(100, 5));
        carte.arrive(
            &map,
            &sight,
            (Kind::Water, Pos::new(200, 5), (12, 0), 1),
            (100, (8, 8), home),
        );
        for y in 20..=200 {
            carte.walked(&map, Pos::new(200, y));
        }
        let grove = carte.arrive(
            &map,
            &sight,
            (Kind::Gathered, Pos::new(200, 200), (12, 12), 2),
            (100, (8, 8), home),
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
        carte.make_room((2, 8), home);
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
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0)),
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
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0)),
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
    fn many_lines_asked_keep_their_answers_each_its_own() {
        let mut map = Map::filled(100, 100, Terrain::Grass);
        for y in 0..100 {
            map.set(Pos::new(50, y), Terrain::Water);
        }
        let mut carte = Carte::default();
        carte.barred(
            (Pos::new(48, 50), (3, 3), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0)),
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
            (Pos::new(48, 150), (3, 9), 1),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0)),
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
            (Pos::new(48, 150), (3, 9), 1),
            (Blockage::Water, 10),
            &bank,
            ((128, 128), (0, 0)),
        );
        assert!(carte.bars(&map, north, (1, 30)));
        assert!(carte.bars(&map, (Pos::new(40, 150), Pos::new(60, 150)), (1, 30)));
        // Lived again in the same square from its stop alone: the bank
        // it kept stays.
        carte.barred(
            (Pos::new(47, 152), (3, 9), 2),
            (Blockage::Water, 10),
            &[],
            ((128, 128), (0, 0)),
        );
        assert!(carte.bars(&map, north, (2, 30)));
        // Stood beyond the river within sight of a point of the bank: the
        // memory « no way past there » is lived false.
        carte.stood_beyond(&map, Pos::new(52, 70));
        assert!(!carte.bars(&map, north, (2, 30)));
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
            milliminutes: 0,
            times: 1,
            day: 1,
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
        for (ends, tiles) in [((home, ford), 310), ((place, ford), 320)] {
            carte.routes.push(Route {
                ends,
                elbows: Vec::new(),
                tiles,
                milliminutes: 0,
                times: 1,
                day: 1,
            });
        }
        // Round by the ford, not the 100 tiles straight.
        assert_eq!(
            carte.between(home, place),
            Some((630, Pos::new(0, 0), Pos::new(100, 0)))
        );
        assert_eq!(
            carte.between(place, home),
            Some((630, Pos::new(100, 0), Pos::new(0, 0)))
        );
        // A route walked straight: the map changed, the way is the new one.
        carte.walked_route(
            (home, place),
            &[Pos::new(0, 0), Pos::new(100, 0)],
            (1000, 2),
        );
        assert_eq!(carte.between(home, place).map(|w| w.0), Some(100));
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
                milliminutes: 0,
                times: 1,
                day: 1,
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
        carte.make_room((3, 1), (0, 0));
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
        thin_way(&map, &mut long);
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
        thin_way(&rows, &mut wide);
        assert_eq!(wide.len(), TRAIL_MAX * 3 / 4);
        assert_eq!(wide.last(), zigzag.last());
        assert!(wide.windows(2).all(|w| w[0].y != w[1].y));
    }
}
