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
//!
//! Nothing here is told at the fire nor given: everything is lived (lot 4
//! tells routes). The capacity (`carte.landmarks`, `carte.routes`) is an
//! innate limit of the memory, a D30 placeholder; past it the landmark or
//! route lived longest ago goes first (lot 4 wears the times and varies
//! the capacity by person).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{PlaceKey, clear_line, far, seen_clear};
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
}

/// A walk by the map: the points to walk to, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Walk {
    /// Where it goes.
    pub goal: Goal,
    /// The points, the goal's landmark last.
    pub points: Vec<Pos>,
    /// For each point, the route whose leg leads to it (`None`: a leg of
    /// the thread, or the step to the first landmark).
    pub legs: Vec<Option<(u32, u32)>>,
    /// The point it walks to now.
    pub next: usize,
    /// How many of the first points are points of its thread, walked
    /// back.
    pub thread: usize,
}

impl Walk {
    /// The point it walks to now, if any is left.
    pub fn point(&self) -> Option<Pos> {
        self.points.get(self.next).copied()
    }

    /// The route of the leg it walks now, if it is one.
    pub fn leg(&self) -> Option<(u32, u32)> {
        self.legs.get(self.next).copied().flatten()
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
}

impl Carte {
    fn add(&mut self, kind: Kind, at: Pos, key: PlaceKey, day: u32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.marks.push(Landmark {
            id,
            kind,
            at,
            key,
            times: 0,
            day,
        });
        id
    }

    fn mark(&self, id: u32) -> Option<&Landmark> {
        self.marks.iter().find(|m| m.id == id)
    }

    /// The landmark of `kind` in the square `key`, if it keeps one.
    pub(super) fn landmark(&self, kind: Kind, key: PlaceKey) -> Option<&Landmark> {
        self.marks.iter().find(|m| m.kind == kind && m.key == key)
    }

    /// Its thread laid as `thread` (a test's shortcut for a walk).
    #[cfg(test)]
    pub(super) fn set_thread(&mut self, thread: Vec<Pos>) {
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

    /// Whether it knows a route to the place `key` it gathered at.
    pub(super) fn knows_way_to(&self, key: PlaceKey) -> bool {
        self.landmark(Kind::Gathered, key).is_some_and(|m| {
            self.routes
                .iter()
                .any(|r| r.ends.0 == m.id || r.ends.1 == m.id)
        })
    }

    /// It stands at `to` (D53, amended 25 November 2026): the thread
    /// keeps a point each [`TRAIL_STEP_TILES`] from the last; back near
    /// the landmark it started from it starts again. A loop is cut back
    /// to an earlier point only when that point lies within a step along
    /// a clear line (`map`), never across water or rock.
    pub(super) fn walked(&mut self, map: &Map, to: Pos) {
        let Some(start) = self.start().map(|m| m.at) else {
            return;
        };
        extend_way(map, &mut self.thread, (start, to));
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
        let found = self.landmark(kind, key).map(|m| m.id);
        let new_landmark = found.is_none();
        let id = found.unwrap_or_else(|| self.add(kind, at, key, day));
        if kind == Kind::Home
            && let Some(m) = self.marks.iter_mut().find(|m| m.id == id)
        {
            // A home is where one lies: it may shift within its square.
            m.at = at;
        }
        let route = match self.from.and_then(|f| self.mark(f).map(|m| (f, m.at))) {
            Some((from, start)) if from != id => {
                let mut way = Vec::with_capacity(self.thread.len() + 2);
                way.push(start);
                way.extend_from_slice(&self.thread);
                way.push(at);
                let way = coarse(map, sight, &way);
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
            if tiles < route.tiles {
                route.ends = ends;
                route.elbows = elbows;
                route.tiles = tiles;
            }
            route.milliminutes = u64::from(route.tiles).saturating_mul(tile_umin) / 1000;
            return true;
        }
        self.routes.push(Route {
            ends,
            elbows,
            tiles,
            milliminutes,
            times: 1,
            day,
        });
        false
    }

    /// Past its capacity, the landmark or route lived longest ago goes
    /// first, the fewer times walked first among those of a journée; a
    /// landmark takes its routes with it. Its home and the landmark its
    /// thread started from stay.
    fn make_room(&mut self, (landmarks, routes): (usize, usize), home: PlaceKey) {
        while self.marks.len() > landmarks.max(1) {
            let keep =
                |m: &Landmark| (m.kind == Kind::Home && m.key == home) || Some(m.id) == self.from;
            let Some(i) = (0..self.marks.len())
                .filter(|&i| !keep(&self.marks[i]))
                .min_by_key(|&i| (self.marks[i].day, self.marks[i].times, self.marks[i].id))
            else {
                break;
            };
            let gone = self.marks.remove(i).id;
            self.routes.retain(|r| r.ends.0 != gone && r.ends.1 != gone);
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
        if let Some(i) = self.thread.iter().position(|&t| t == p) {
            self.thread.truncate(i);
        }
    }

    /// Forgets the route `ends`: walked, it did not lead (as a passage did
    /// not, D53 amended 26 November 2026).
    pub(super) fn forget_route(&mut self, ends: (u32, u32)) {
        self.routes.retain(|r| r.ends != ends);
    }

    /// The way by its map from `here` to the landmark `to` (the study,
    /// § 3.4, its step « connu » without the obstacles of lot 2), for
    /// `goal`: from
    /// the landmark its thread started at, back along the thread, or from
    /// a landmark it `sees` (within its sight, on a clear line), then by
    /// routes, the shortest by their lengths in tiles; taken up at the
    /// point nearest the end that it sees, the points before let go.
    /// `None`: no way it knows.
    pub(super) fn way(
        &self,
        (here, to, goal): (Pos, u32, Goal),
        sees: &dyn Fn(Pos) -> bool,
    ) -> Option<Walk> {
        let n = self.marks.len();
        let index = |id: u32| self.marks.iter().position(|m| m.id == id);
        let target = index(to)?;
        // Entries: by the thread to its start, or straight to a landmark
        // seen.
        let mut cost = vec![u64::MAX; n];
        let mut via: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut by_thread = vec![false; n];
        let mut heap = BinaryHeap::new();
        if let Some(i) = self.from.and_then(index) {
            let mut back = vec![here];
            back.extend(self.thread.iter().rev());
            back.push(self.marks[i].at);
            cost[i] = u64::from(length(&back));
            by_thread[i] = true;
            heap.push(Reverse((cost[i], i)));
        }
        for (i, m) in self.marks.iter().enumerate() {
            if sees(m.at) {
                let c = u64::from(dist(here, m.at));
                if c < cost[i] {
                    cost[i] = c;
                    by_thread[i] = false;
                    heap.push(Reverse((c, i)));
                }
            }
        }
        while let Some(Reverse((c, i))) = heap.pop() {
            if c > cost[i] || i == target {
                continue;
            }
            let id = self.marks[i].id;
            for (r, route) in self.routes.iter().enumerate() {
                let other = if route.ends.0 == id {
                    route.ends.1
                } else if route.ends.1 == id {
                    route.ends.0
                } else {
                    continue;
                };
                let Some(j) = index(other) else {
                    continue;
                };
                let next = c.saturating_add(u64::from(route.tiles));
                if next < cost[j] {
                    cost[j] = next;
                    via[j] = Some((i, r));
                    heap.push(Reverse((next, j)));
                }
            }
        }
        if cost[target] == u64::MAX {
            return None;
        }
        // The chain of routes, from the entry to the target.
        let mut chain = Vec::new();
        let mut at = target;
        while let Some((before, r)) = via[at] {
            chain.push((before, r, at));
            at = before;
        }
        chain.reverse();
        let mut points = Vec::new();
        let mut legs = Vec::new();
        if by_thread[at] {
            points.extend(self.thread.iter().rev());
            legs.extend(std::iter::repeat_n(None, self.thread.len()));
        }
        let thread = points.len();
        points.push(self.marks[at].at);
        legs.push(None);
        for (from, r, to) in chain {
            let route = &self.routes[r];
            let leg = Some(route.ends);
            if route.ends.0 == self.marks[from].id {
                points.extend(route.elbows.iter().copied());
            } else {
                points.extend(route.elbows.iter().rev().copied());
            }
            legs.extend(std::iter::repeat_n(leg, route.elbows.len()));
            points.push(self.marks[to].at);
            legs.push(leg);
        }
        // Taken up at the point nearest the end it sees.
        let first = (0..points.len())
            .rev()
            .find(|&i| sees(points[i]))
            .unwrap_or(0);
        Some(Walk {
            goal,
            points: points.split_off(first),
            legs: legs.split_off(first),
            next: 0,
            thread: thread.saturating_sub(first),
        })
    }

    /// What it holds, for the measures.
    #[must_use]
    pub fn size(&self) -> Size {
        let elbows: usize = self.routes.iter().map(|r| r.elbows.len()).sum();
        let bytes = self.marks.len() * std::mem::size_of::<Landmark>()
            + self.routes.len() * std::mem::size_of::<Route>()
            + (elbows + self.thread.len()) * std::mem::size_of::<Pos>()
            + self.walk.as_ref().map_or(0, |w| {
                w.points.len() * std::mem::size_of::<Pos>()
                    + w.legs.len() * std::mem::size_of::<Option<(u32, u32)>>()
            });
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Size {
            landmarks: count(self.marks.len()),
            routes: count(self.routes.len()),
            redone: count(self.routes.iter().filter(|r| r.times > 1).count()),
            most_times: self.routes.iter().map(|r| r.times).max().unwrap_or(0),
            elbows: count(elbows),
            thread: count(self.thread.len()),
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
        }
    }

    /// Its landmarks by kind, for the measures: home, water, gathered,
    /// ford.
    #[must_use]
    pub fn kinds(&self) -> [u32; 4] {
        let mut k = [0; 4];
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
            .way((Pos::new(5, 5), to, Goal::Place((12, 12))), &|p| {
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
