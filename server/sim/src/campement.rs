//! The campements (D64): the homes chained within a reach of each other,
//! numbered, born, fused, split and dead by the homes alone.
//!
//! A campement is the world's, and ours: nobody is told its number. A body
//! knows its campement as the circle it sleeps in and the faces it sees
//! there (D55's `at_fire`); the number serves the world (the hearth, the
//! reserve, the weddings, the contagion) and the vivarium's measures.
//!
//! - **The chain**: two homes within `chain_tiles` of each other (a straight
//!   line, in tiles) are of one campement, from one to the next. Recomputed
//!   only when a home moves, on a grid of cells `chain_tiles` wide: each
//!   home is compared with those of the nine cells around its own, so the
//!   cost grows with the homes, not with their square.
//! - **The number**: a campement is born when a home is set far from every
//!   other; when two chains touch, the older keeps its number (a fusion);
//!   when a chain splits, the part holding most people keeps it and the
//!   other gets a new one (a fission); it dies when its last home leaves.
//!   A number is carried by the homes that stayed: a campement whose every
//!   home moved away died, and the homes set elsewhere make a new one.
//! - **The fire**: the evening circle and the common reserve are at the
//!   home of the oldest resident, the one who slept most nights in the
//!   campement; it keeps it while it lives there, then it passes to the
//!   next. No computed point.
//! - **A home set**: one whose new home lies within the chain's reach of
//!   others joins them, and sets its hut on a free tile `hut_tiles` (4 to 8
//!   by default) from the nearest home there; one alone keeps the tile it
//!   chose (where it slept, drank or gathered). A new mind (a founder, a
//!   newborn) keeps the home it is given.

use std::collections::{BTreeMap, BTreeSet};

use crate::BodyId;
use crate::content::Camps;
use crate::map::{Map, Pos};

/// A campement's number.
pub type CampId = u32;

/// What a home's change asks of its placing ([`Campements::sync`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Settle {
    /// Kept as given: a child sharing its parent's hut, a new mind.
    Fixed,
    /// Chose its tile itself (a caller, one going alone): placed first.
    Leads,
    /// Followed another there: placed after those who lead.
    Joins,
}

/// A home as the minds hold it, told to [`Campements::sync`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Home {
    /// Whose home.
    pub body: BodyId,
    /// The tile its mind holds.
    pub at: Pos,
    /// How it is placed, if it moved.
    pub settle: Settle,
}

/// One campement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camp {
    /// Its number.
    pub id: CampId,
    /// The day it was born.
    pub born: u32,
    /// The oldest resident, at whose home the fire is.
    pub holder: BodyId,
    /// The fire: the holder's home.
    pub fire: Pos,
    /// Who lives there, by id.
    pub members: Vec<BodyId>,
    /// Its homes' tiles, in order, each once.
    pub homes: Vec<Pos>,
}

/// What happened to the campements, with its day (a measure, D64).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampEvent {
    /// A campement was born; `from` is the campement its people came from
    /// when that one died meanwhile (a whole campement gone elsewhere).
    Born {
        /// The new campement.
        camp: CampId,
        /// Where its people came from, if that one died.
        from: Option<CampId>,
        /// The day.
        day: u32,
    },
    /// `from` touched `camp`, older, and is now of it.
    Fused {
        /// The one that keeps its number.
        camp: CampId,
        /// The one fused into it.
        from: CampId,
        /// The day.
        day: u32,
    },
    /// One person left `camp` alone to live with no other home within the
    /// chain's reach, and is now `new`: a solitaire, not a fission (the
    /// project lead, 2 December 2026).
    LeftAlone {
        /// The one left.
        camp: CampId,
        /// The solitaire's campement.
        new: CampId,
        /// The day.
        day: u32,
    },
    /// A part of more than one person went apart from `camp` and is now
    /// `new`.
    Split {
        /// The one that keeps its number.
        camp: CampId,
        /// The part gone apart.
        new: CampId,
        /// The day.
        day: u32,
    },
    /// Its last home left.
    Died {
        /// The campement gone.
        camp: CampId,
        /// The day.
        day: u32,
    },
}

/// A fire that moved, for the hearth and the reserve keyed by it: the
/// nights and the food of `from` are now `to`'s (moved), or the nights of
/// `from` are also `to`'s (copied: the part that split away keeps the
/// memory of the nights it lived).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rekey {
    /// The nights and the food of `from` are now `to`'s.
    Moved {
        /// The fire before.
        from: Pos,
        /// The fire now.
        to: Pos,
    },
    /// The nights of `from` are also `to`'s.
    Copied {
        /// The fire of the campement left.
        from: Pos,
        /// The fire of the part that left it.
        to: Pos,
    },
}

/// What a sync changed: the homes it placed elsewhere than asked, and the
/// fires that moved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Synced {
    /// The homes set elsewhere than their minds asked, and where.
    pub placed: Vec<(BodyId, Pos)>,
    /// The fires that moved.
    pub rekeys: Vec<Rekey>,
}

/// Every campement of the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Campements {
    /// The homes as of the last sync.
    homes: BTreeMap<BodyId, Pos>,
    /// Each body's campement.
    of: BTreeMap<BodyId, CampId>,
    camps: BTreeMap<CampId, Camp>,
    /// The nights each body slept at its campement.
    nights: BTreeMap<BodyId, u32>,
    /// The campement of each home, by the home's tile.
    at: BTreeMap<Pos, CampId>,
    next: CampId,
    /// The events since the last [`Campements::take_events`].
    events: Vec<CampEvent>,
    /// How many syncs rebuilt the chain (a measure of the cost).
    rebuilds: u64,
}

/// A grid cell of `side` tiles.
fn cell(at: Pos, side: i32) -> (i32, i32) {
    (at.x.div_euclid(side), at.y.div_euclid(side))
}

/// The square of the straight distance between two tiles.
fn dist2(a: Pos, b: Pos) -> i64 {
    let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
    dx * dx + dy * dy
}

/// The homes placed so far, on a grid of the chain's reach.
struct Grid {
    side: i32,
    cells: BTreeMap<(i32, i32), Vec<Pos>>,
}

impl Grid {
    fn new(side: i32) -> Self {
        Self {
            side,
            cells: BTreeMap::new(),
        }
    }

    fn add(&mut self, at: Pos) {
        self.cells.entry(cell(at, self.side)).or_default().push(at);
    }

    /// The homes within `reach` tiles of `at` (`reach` at most the side).
    fn near(&self, at: Pos, reach: i32) -> impl Iterator<Item = Pos> + '_ {
        let (cx, cy) = cell(at, self.side);
        let r2 = i64::from(reach) * i64::from(reach);
        (cy - 1..=cy + 1)
            .flat_map(move |y| (cx - 1..=cx + 1).map(move |x| (x, y)))
            .filter_map(|c| self.cells.get(&c))
            .flatten()
            .copied()
            .filter(move |&p| dist2(p, at) <= r2)
    }

    /// The nearest home within `reach` of `at`.
    fn nearest(&self, at: Pos, reach: i32) -> Option<Pos> {
        self.near(at, reach).min_by_key(|&p| (dist2(p, at), p))
    }
}

/// The tiles at `r` tiles on each axis around `centre` (a square ring).
fn ring(centre: Pos, r: i32) -> impl Iterator<Item = Pos> {
    (-r..=r).flat_map(move |dy| {
        (-r..=r)
            .filter(move |dx| dx.abs() == r || dy.abs() == r)
            .map(move |dx| Pos::new(centre.x + dx, centre.y + dy))
    })
}

impl Campements {
    /// The campement of `body`, if it has a home.
    #[must_use]
    pub fn of(&self, body: BodyId) -> Option<CampId> {
        self.of.get(&body).copied()
    }

    /// One campement.
    #[must_use]
    pub fn camp(&self, id: CampId) -> Option<&Camp> {
        self.camps.get(&id)
    }

    /// Every campement, by number.
    pub fn camps(&self) -> impl Iterator<Item = &Camp> {
        self.camps.values()
    }

    /// The fire of the campement a home at `home` is of; `None` for a
    /// tile no home of the last sync stands on.
    #[must_use]
    pub fn fire_of_home(&self, home: Pos) -> Option<Pos> {
        self.camp_of_home(home).map(|c| c.fire)
    }

    /// The campement a home at `home` is of.
    #[must_use]
    pub fn camp_of_home(&self, home: Pos) -> Option<&Camp> {
        self.at.get(&home).and_then(|c| self.camps.get(c))
    }

    /// The nights `body` slept at its campement.
    #[must_use]
    pub fn nights(&self, body: BodyId) -> u32 {
        self.nights.get(&body).copied().unwrap_or(0)
    }

    /// `body` slept a night at its campement.
    pub fn slept(&mut self, body: BodyId) {
        if self.of.contains_key(&body) {
            let n = self.nights.entry(body).or_default();
            *n = n.saturating_add(1);
        }
    }

    /// The events since the last call.
    pub fn take_events(&mut self) -> Vec<CampEvent> {
        std::mem::take(&mut self.events)
    }

    /// How many syncs rebuilt the chain.
    #[must_use]
    pub fn rebuilds(&self) -> u64 {
        self.rebuilds
    }

    /// Takes the homes the minds hold now, on `day`. Nothing happens when
    /// none moved since the last sync. Otherwise each moved home is placed
    /// ([`Settle`]: within the chain's reach of others, on a free tile
    /// `hut_tiles` from the nearest of them), the homes are chained again,
    /// the campements numbered by the homes that stayed, and each fire set
    /// at its oldest resident's home. What changed, for the minds to take
    /// the homes placed and the hearths their fires.
    pub fn sync(&mut self, rules: &Camps, map: &Map, homes: &[Home], day: u32) -> Option<Synced> {
        if homes.len() == self.homes.len()
            && homes.iter().all(|h| self.homes.get(&h.body) == Some(&h.at))
        {
            return None;
        }
        self.rebuilds += 1;
        let reach = i32::try_from(rules.chain_tiles).unwrap_or(i32::MAX).max(1);
        let mut synced = Synced::default();
        // The homes that stayed, or are kept as given, first; then those
        // who lead, then those who follow, each by id.
        let mut grid = Grid::new(reach);
        let mut placed: BTreeMap<BodyId, Pos> = BTreeMap::new();
        let mut moving: Vec<Home> = Vec::new();
        for h in homes {
            let stayed = self.homes.get(&h.body) == Some(&h.at);
            if stayed || h.settle == Settle::Fixed || !self.homes.contains_key(&h.body) {
                grid.add(h.at);
                placed.insert(h.body, h.at);
            } else {
                moving.push(*h);
            }
        }
        moving.sort_by_key(|h| (h.settle, h.body));
        for h in moving {
            let at = settle(rules, map, &grid, (h.body, h.at), reach);
            if at != h.at {
                synced.placed.push((h.body, at));
            }
            grid.add(at);
            placed.insert(h.body, at);
        }
        let parts = chain(&placed, reach);
        self.number(&placed, &parts, day, &mut synced);
        self.homes = placed;
        self.at = self
            .camps
            .values()
            .flat_map(|c| c.homes.iter().map(|&h| (h, c.id)))
            .collect();
        Some(synced)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "one numbering read in order: given, kept, fused, split, born, died"
    )]
    /// Numbers the chained `parts` (bodies sorted, the parts by their
    /// first body), from the numbers the homes that stayed held, and
    /// sets each fire.
    fn number(
        &mut self,
        placed: &BTreeMap<BodyId, Pos>,
        parts: &[Vec<BodyId>],
        day: u32,
        synced: &mut Synced,
    ) {
        let old_of = std::mem::take(&mut self.of);
        let old_camps = std::mem::take(&mut self.camps);
        let stayed = |b: &BodyId| self.homes.get(b).is_some_and(|h| placed.get(b) == Some(h));
        // Each old number goes to the part holding most of its homes that
        // stayed (the first part at a tie).
        let mut best: BTreeMap<CampId, (usize, usize)> = BTreeMap::new();
        for (i, part) in parts.iter().enumerate() {
            let mut count: BTreeMap<CampId, usize> = BTreeMap::new();
            for b in part.iter().filter(|b| stayed(b)) {
                if let Some(&c) = old_of.get(b) {
                    *count.entry(c).or_default() += 1;
                }
            }
            for (c, n) in count {
                let e = best.entry(c).or_insert((n, i));
                if n > e.0 {
                    *e = (n, i);
                }
            }
        }
        let mut given: BTreeMap<usize, Vec<CampId>> = BTreeMap::new();
        for (&c, &(_, i)) in &best {
            given.entry(i).or_default().push(c);
        }
        // Each part's number: the oldest given, the others fused into it;
        // or a new one, with the camp most of its people came from.
        let mut ids: Vec<CampId> = Vec::with_capacity(parts.len());
        let mut fused: Vec<(CampId, CampId)> = Vec::new();
        let mut fresh: Vec<(usize, Option<CampId>)> = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            if let Some(given) = given.get(&i) {
                let keep = given
                    .iter()
                    .copied()
                    .min_by_key(|c| (old_camps[c].born, *c))
                    .unwrap_or(given[0]);
                fused.extend(given.iter().filter(|&&c| c != keep).map(|&c| (keep, c)));
                ids.push(keep);
            } else {
                ids.push(self.next);
                self.next += 1;
                let mut from: BTreeMap<CampId, usize> = BTreeMap::new();
                for b in part {
                    if let Some(&c) = old_of.get(b) {
                        *from.entry(c).or_default() += 1;
                    }
                }
                let parent = from
                    .iter()
                    .max_by_key(|(c, n)| (**n, std::cmp::Reverse(**c)))
                    .map(|(c, _)| *c);
                fresh.push((i, parent));
            }
        }
        for (part, &id) in parts.iter().zip(&ids) {
            for &b in part {
                self.of.insert(b, id);
                // A body whose home moved to another campement starts its
                // nights there again.
                if !stayed(&b) && old_of.get(&b) != Some(&id) {
                    self.nights.insert(b, 0);
                }
            }
            let holder = old_camps
                .get(&id)
                .map(|c| c.holder)
                .filter(|h| part.contains(h))
                .unwrap_or_else(|| {
                    *part
                        .iter()
                        .max_by_key(|b| {
                            (
                                self.nights.get(b).copied().unwrap_or(0),
                                std::cmp::Reverse(**b),
                            )
                        })
                        .unwrap_or(&part[0])
                });
            self.camps.insert(
                id,
                Camp {
                    id,
                    born: old_camps.get(&id).map_or(day, |c| c.born),
                    holder,
                    fire: placed[&holder],
                    members: part.clone(),
                    homes: part
                        .iter()
                        .map(|b| placed[b])
                        .collect::<BTreeSet<Pos>>()
                        .into_iter()
                        .collect(),
                },
            );
        }
        // The fires: a kept one that moved, a fused one into its keeper's,
        // the nights of a parent copied to the part that left it.
        for (id, old) in &old_camps {
            if let Some(now) = self.camps.get(id)
                && now.fire != old.fire
            {
                synced.rekeys.push(Rekey::Moved {
                    from: old.fire,
                    to: now.fire,
                });
            }
        }
        for &(keep, from) in &fused {
            self.events.push(CampEvent::Fused {
                camp: keep,
                from,
                day,
            });
            synced.rekeys.push(Rekey::Moved {
                from: old_camps[&from].fire,
                to: self.camps[&keep].fire,
            });
        }
        for (i, parent) in fresh {
            let new = ids[i];
            let to = self.camps[&new].fire;
            match parent {
                Some(parent) if self.camps.contains_key(&parent) => {
                    self.events.push(if self.camps[&new].members.len() == 1 {
                        CampEvent::LeftAlone {
                            camp: parent,
                            new,
                            day,
                        }
                    } else {
                        CampEvent::Split {
                            camp: parent,
                            new,
                            day,
                        }
                    });
                }
                _ => self.events.push(CampEvent::Born {
                    camp: new,
                    from: parent,
                    day,
                }),
            }
            if let Some(old) = parent.and_then(|p| old_camps.get(&p)) {
                synced.rekeys.push(Rekey::Copied { from: old.fire, to });
            }
        }
        for &id in old_camps.keys() {
            if !self.camps.contains_key(&id) && !fused.iter().any(|&(_, f)| f == id) {
                self.events.push(CampEvent::Died { camp: id, day });
            }
        }
        // The nights of bodies gone.
        self.nights.retain(|b, _| self.of.contains_key(b));
    }
}

/// Where a home asked at `at` is set: alone, there; within `reach` of
/// others, there if the nearest stands `hut_tiles` from it and none
/// nearer than their least, else on the first such free tile around the
/// nearest (a ring turned by the body's id, so that huts spread), else
/// where it was asked.
fn settle(rules: &Camps, map: &Map, grid: &Grid, (body, at): (BodyId, Pos), reach: i32) -> Pos {
    let Some(anchor) = grid.nearest(at, reach) else {
        return at;
    };
    let (least, most) = (
        i32::try_from(rules.hut_tiles.0).unwrap_or(4),
        i32::try_from(rules.hut_tiles.1).unwrap_or(8),
    );
    let (l2, m2) = (
        i64::from(least) * i64::from(least),
        i64::from(most) * i64::from(most),
    );
    let free = |p: Pos| map.is_passable(p) && grid.near(p, least).all(|o| dist2(o, p) >= l2);
    let d = dist2(anchor, at);
    if (l2..=m2).contains(&d) && free(at) {
        return at;
    }
    for r in least..=most {
        let tiles: Vec<Pos> = ring(anchor, r).collect();
        let turn = usize::try_from(body.0).unwrap_or(0) % tiles.len().max(1);
        if let Some(p) = tiles
            .iter()
            .cycle()
            .skip(turn)
            .take(tiles.len())
            .copied()
            .find(|&p| (l2..=m2).contains(&dist2(anchor, p)) && free(p))
        {
            return p;
        }
    }
    at
}

/// The root of `i` in the union `up`, its path halved.
fn root(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

/// The homes chained within `reach` of each other: the parts, each its
/// bodies by id, the parts by their first body.
fn chain(homes: &BTreeMap<BodyId, Pos>, reach: i32) -> Vec<Vec<BodyId>> {
    // One node a tile: bodies sharing a hut are one.
    let tiles: Vec<Pos> = homes
        .values()
        .copied()
        .collect::<BTreeSet<Pos>>()
        .into_iter()
        .collect();
    let index: BTreeMap<Pos, usize> = tiles.iter().enumerate().map(|(i, &p)| (p, i)).collect();
    let mut cells: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (i, &p) in tiles.iter().enumerate() {
        cells.entry(cell(p, reach)).or_default().push(i);
    }
    let mut up: Vec<usize> = (0..tiles.len()).collect();
    let r2 = i64::from(reach) * i64::from(reach);
    for (i, &p) in tiles.iter().enumerate() {
        let (cx, cy) = cell(p, reach);
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                for &j in cells.get(&(x, y)).into_iter().flatten() {
                    if j > i && dist2(p, tiles[j]) <= r2 {
                        let (a, b) = (root(&mut up, i), root(&mut up, j));
                        if a != b {
                            up[a.max(b)] = a.min(b);
                        }
                    }
                }
            }
        }
    }
    let mut parts: BTreeMap<usize, Vec<BodyId>> = BTreeMap::new();
    for (&b, p) in homes {
        let r = root(&mut up, index[p]);
        parts.entry(r).or_default().push(b);
    }
    let mut parts: Vec<Vec<BodyId>> = parts.into_values().collect();
    parts.sort_by_key(|p| p[0]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;

    fn map() -> Map {
        Map::filled(400, 400, Terrain::Grass)
    }

    fn home(body: u32, x: i32, y: i32, settle: Settle) -> Home {
        Home {
            body: BodyId(body),
            at: Pos::new(x, y),
            settle,
        }
    }

    fn sync(c: &mut Campements, homes: &[Home], day: u32) -> Option<Synced> {
        c.sync(&Camps::default(), &map(), homes, day)
    }

    #[test]
    fn homes_within_the_chain_are_one_campement_from_one_to_the_next() {
        let mut c = Campements::default();
        // 0 - 1 at 25 tiles, 1 - 2 at 25: one chain 50 long; 3 at 40 of 2.
        let homes = [
            home(0, 10, 10, Settle::Fixed),
            home(1, 35, 10, Settle::Fixed),
            home(2, 60, 10, Settle::Fixed),
            home(3, 100, 10, Settle::Fixed),
        ];
        sync(&mut c, &homes, 1).unwrap();
        assert_eq!(c.of(BodyId(0)), c.of(BodyId(2)));
        assert_ne!(c.of(BodyId(2)), c.of(BodyId(3)));
        assert_eq!(c.camps().count(), 2);
        assert_eq!(
            c.take_events(),
            vec![
                CampEvent::Born {
                    camp: 0,
                    from: None,
                    day: 1
                },
                CampEvent::Born {
                    camp: 1,
                    from: None,
                    day: 1
                }
            ]
        );
        // Nothing moved: nothing done, the chain not rebuilt.
        assert!(sync(&mut c, &homes, 2).is_none());
        assert_eq!(c.rebuilds(), 1);
    }

    #[test]
    fn the_fire_is_at_the_oldest_residents_home_and_passes_on_when_it_leaves() {
        let mut c = Campements::default();
        let mut homes = vec![
            home(0, 10, 10, Settle::Fixed),
            home(1, 16, 10, Settle::Fixed),
            home(2, 22, 10, Settle::Fixed),
        ];
        sync(&mut c, &homes, 1);
        for _ in 0..3 {
            c.slept(BodyId(2));
        }
        c.slept(BodyId(1));
        // Nobody had slept at the first sync: the lower id holds it.
        let camp = c.camp(c.of(BodyId(0)).unwrap()).unwrap();
        assert_eq!((camp.holder, camp.fire), (BodyId(0), Pos::new(10, 10)));
        // It leaves far away: the fire goes to who slept most there.
        homes[0].at = Pos::new(300, 300);
        homes[0].settle = Settle::Leads;
        let synced = sync(&mut c, &homes, 2).unwrap();
        let camp = c.camp(c.of(BodyId(2)).unwrap()).unwrap();
        assert_eq!((camp.holder, camp.fire), (BodyId(2), Pos::new(22, 10)));
        assert!(synced.rekeys.contains(&Rekey::Moved {
            from: Pos::new(10, 10),
            to: Pos::new(22, 10)
        }));
        // The one gone alone made a campement of its own, its nights there
        // counted from nothing.
        assert_ne!(c.of(BodyId(0)), c.of(BodyId(2)));
        assert_eq!(c.nights(BodyId(0)), 0);
    }

    #[test]
    fn two_chains_that_touch_fuse_and_the_older_keeps_its_number() {
        let mut c = Campements::default();
        let mut homes = vec![
            home(0, 10, 10, Settle::Fixed),
            home(1, 70, 10, Settle::Fixed),
        ];
        sync(&mut c, &homes[..1], 1);
        sync(&mut c, &homes, 2);
        let (old, young) = (c.of(BodyId(0)).unwrap(), c.of(BodyId(1)).unwrap());
        c.take_events();
        // A third home between them, within the chain of both.
        homes.push(home(2, 40, 10, Settle::Fixed));
        let synced = sync(&mut c, &homes, 3).unwrap();
        assert_eq!(c.of(BodyId(1)), Some(old));
        assert_eq!(c.camps().count(), 1);
        assert_eq!(
            c.take_events(),
            vec![CampEvent::Fused {
                camp: old,
                from: young,
                day: 3
            }]
        );
        assert!(synced.rekeys.contains(&Rekey::Moved {
            from: Pos::new(70, 10),
            to: Pos::new(10, 10)
        }));
    }

    #[test]
    fn a_chain_that_splits_keeps_its_number_where_most_live() {
        let mut c = Campements::default();
        // 0, 1, 2 at one end, 3 in the middle, 4 and 5 at the other end.
        let mut homes = vec![
            home(0, 10, 10, Settle::Fixed),
            home(1, 14, 10, Settle::Fixed),
            home(2, 18, 10, Settle::Fixed),
            home(3, 40, 10, Settle::Fixed),
            home(4, 65, 10, Settle::Fixed),
            home(5, 69, 10, Settle::Fixed),
        ];
        sync(&mut c, &homes, 1);
        let camp = c.of(BodyId(0)).unwrap();
        assert_eq!(c.of(BodyId(4)), Some(camp));
        c.take_events();
        // The middle home goes far alone: two parts, three people and two,
        // and a solitaire.
        homes[3] = home(3, 300, 300, Settle::Leads);
        let synced = sync(&mut c, &homes, 5).unwrap();
        assert_eq!(c.of(BodyId(0)), Some(camp));
        let new = c.of(BodyId(4)).unwrap();
        assert_ne!(new, camp);
        let alone = c.of(BodyId(3)).unwrap();
        let events = c.take_events();
        assert!(events.contains(&CampEvent::Split { camp, new, day: 5 }));
        assert!(events.contains(&CampEvent::LeftAlone {
            camp,
            new: alone,
            day: 5
        }));
        assert_eq!(events.len(), 2, "a solitaire is not a fission: {events:?}");
        assert!(synced.rekeys.contains(&Rekey::Copied {
            from: Pos::new(10, 10),
            to: Pos::new(65, 10)
        }));
    }

    #[test]
    fn a_campement_dies_when_its_last_home_leaves() {
        let mut c = Campements::default();
        let mut homes = vec![home(0, 10, 10, Settle::Fixed)];
        sync(&mut c, &homes, 1);
        let camp = c.of(BodyId(0)).unwrap();
        c.take_events();
        homes[0] = home(0, 200, 200, Settle::Leads);
        sync(&mut c, &homes, 2);
        let events = c.take_events();
        assert!(events.contains(&CampEvent::Died { camp, day: 2 }));
        assert!(events.contains(&CampEvent::Born {
            camp: c.of(BodyId(0)).unwrap(),
            from: Some(camp),
            day: 2
        }));
        // And a body gone (dead) takes its home with it.
        sync(&mut c, &[], 3);
        assert_eq!(c.camps().count(), 0);
    }

    #[test]
    fn one_who_joins_sets_its_hut_four_to_eight_tiles_from_the_nearest_home() {
        let mut c = Campements::default();
        let mut homes = vec![
            home(0, 100, 100, Settle::Fixed),
            home(1, 50, 50, Settle::Fixed),
            home(2, 52, 50, Settle::Fixed),
        ];
        sync(&mut c, &homes, 1);
        // Two follow a caller onto its very tile, the caller leads.
        homes[1] = home(1, 100, 100, Settle::Joins);
        homes[2] = home(2, 100, 100, Settle::Joins);
        let synced = sync(&mut c, &homes, 2).unwrap();
        assert_eq!(synced.placed.len(), 2, "{synced:?}");
        let all: Vec<Pos> = [Pos::new(100, 100)]
            .into_iter()
            .chain(synced.placed.iter().map(|&(_, at)| at))
            .collect();
        for &(_, at) in &synced.placed {
            let nearest = all
                .iter()
                .filter(|&&o| o != at)
                .map(|&o| dist2(o, at))
                .min()
                .unwrap();
            assert!((16..=64).contains(&nearest), "{at:?} at {nearest}");
        }
        assert_eq!(c.of(BodyId(1)), c.of(BodyId(0)));
        // The minds take the huts placed.
        for (body, at) in synced.placed {
            homes[usize::try_from(body.0).unwrap()].at = at;
        }
        // One alone keeps the tile it chose; a child its parent's hut.
        homes.push(home(3, 300, 300, Settle::Fixed));
        sync(&mut c, &homes, 3);
        homes[3] = home(3, 250, 300, Settle::Leads);
        homes.push(home(4, 100, 100, Settle::Fixed));
        let synced = sync(&mut c, &homes, 4).unwrap();
        assert!(synced.placed.is_empty(), "{synced:?}");
    }

    #[test]
    fn the_chain_costs_what_the_homes_are() {
        // Ten thousand homes in a line 20 tiles apart: one campement, and
        // each home compared with the nine cells around it only.
        let mut c = Campements::default();
        let homes: Vec<Home> = (0..10_000)
            .map(|i| home(i, i32::try_from(i).unwrap() * 20, 0, Settle::Fixed))
            .collect();
        sync(&mut c, &homes, 1);
        assert_eq!(c.camps().count(), 1);
    }
}
