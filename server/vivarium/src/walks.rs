//! The walks as they were (4 December 2026), so that the lab can draw a
//! person's real line over a journée: the noon samples (`positions`) drew
//! straight lines from noon to noon that no one walked.
//!
//! For each body, its turning points: where it set off on a walk and why
//! (the `Why` of the brain's order and the means its objective took), each
//! waypoint of its route it passed (a turn of its way), where it arrived
//! or stopped, where it walked on after looking again or along an
//! obstacle, where the world refused or stopped it and what barred it,
//! where it sat a while, where it lay down to sleep, and where it stood
//! at each dawn. The line through them is the walk: a route is straight
//! from waypoint to waypoint, and a new walk sets off from where the body
//! stands. Written beside the run's JSON, one line a journée
//! (`NAME.walks.jsonl`), the lab reads one journée at a time.
//!
//! With them, the JSON's `walks` block: the share of the map seen by at
//! least one person (its chunks within a body's sight), the walks the
//! world planned and those whose search found no way, and the metres the
//! grown (sixteen and more) walked along those lines. A measure: no rule
//! reads it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Value, json};
use sim::brain::{Brains, Decision};
use sim::content::Content;
use sim::map::{CHUNK_SIZE, FinePos, Pos};
use sim::{BodyId, Event, Intention, Thought, World};

/// The age from which a body counts as grown here, in thousandths of a
/// year: the vivarium's sixteen.
const GROWN_MILLI: u64 = 16_000;

/// One turning point: the journée, the tick in it, the tile, the code.
type Point = (u64, u32, i32, i32, u16);

/// What a body is about, for its line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Track {
    points: Vec<Point>,
    /// The code of the order it was last given and has not set off on.
    order: Option<u16>,
    /// The waypoints of the route it walks, as tiles, and how many it
    /// passed.
    route: Vec<Pos>,
    passed: usize,
    /// The chunk it last stood in, for what it sees.
    chunk: Option<(i32, i32)>,
    /// Grown at the last dawn.
    grown: bool,
}

/// The codes every run has, first in `codes`, in this order.
const FIXED: [&str; 7] = ["dawn", "turn", "arrive", "stop", "again", "skirt", "noway"];
const DAWN: u16 = 0;
const TURN: u16 = 1;
const ARRIVE: u16 = 2;
const STOP: u16 = 3;
const AGAIN: u16 = 4;
const SKIRT: u16 = 5;
const NOWAY: u16 = 6;

/// The walks of a run, and what they saw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalksProbe {
    ticks_per_day: u64,
    night_from_percent: [u32; 4],
    map_chunks: (i32, i32),
    codes: Vec<String>,
    code_of: BTreeMap<String, u16>,
    /// By body id.
    tracks: Vec<Track>,
    /// By chunk, row after row: the journée it was first seen, 0 unseen.
    seen: Vec<u32>,
    grown_days: u64,
    grown_walked_mm: u64,
    path_searches: [u64; 4],
    /// The walks planned, by kind of walk (lesson 6 of the paths, 8
    /// December 2026): the why of the order it set off on, `again` for a
    /// look again ([`PlanTally`]).
    plans: BTreeMap<String, PlanTally>,
    /// The searches asked of the answers kept and those answered, by
    /// asker (`World::ways_asked`).
    ways_asked: [[u64; 2]; 3],
}

/// The walks of one kind planned (lesson 6 of the paths), counted by
/// [`PLAN_TALLY`]'s names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct PlanTally([u64; PLAN_TALLY.len()]);

/// What a [`PlanTally`] counts: the walks planned; their target in
/// sight; under 10 tiles away; how each was had (the straight step, read
/// back, searched); what it set off on; the tiles the searches expanded.
const PLAN_TALLY: [&str; 12] = [
    "plans", "in_sight", "under_10", "step", "kept", "searched", "path", "past", "skirt",
    "straight", "give_up", "work",
];

/// A fieldless enum's name in snake case (`GoHome` → `go_home`).
fn snake(debug: &impl std::fmt::Debug) -> String {
    let name = format!("{debug:?}");
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            break;
        }
    }
    out
}

/// The side of a chunk, in tiles.
fn side() -> i32 {
    i32::try_from(CHUNK_SIZE).unwrap_or(32)
}

impl WalksProbe {
    /// A probe for `world`.
    #[must_use]
    pub fn new(world: &World, content: &Content) -> Self {
        let map = world.map();
        let n = content.needs.night_from_percent;
        let chunks = |tiles: u32| (i32::try_from(tiles).unwrap_or(i32::MAX) - 1) / side() + 1;
        let map_chunks = (chunks(map.width()), chunks(map.height()));
        let mut probe = Self {
            ticks_per_day: world.calendar().ticks_per_day().max(1),
            night_from_percent: [n.spring, n.summer, n.autumn, n.winter],
            map_chunks,
            seen: vec![0; usize::try_from(map_chunks.0.max(0) * map_chunks.1.max(0)).unwrap_or(0)],
            ..Self::default()
        };
        for text in FIXED {
            probe.code(text.to_owned());
        }
        probe
    }

    fn code(&mut self, text: String) -> u16 {
        if let Some(&c) = self.code_of.get(&text) {
            return c;
        }
        let c = u16::try_from(self.codes.len()).unwrap_or(u16::MAX);
        self.codes.push(text.clone());
        self.code_of.insert(text, c);
        c
    }

    fn track(&mut self, body: BodyId) -> &mut Track {
        let i = usize::try_from(body.0).unwrap_or(usize::MAX);
        if i >= self.tracks.len() {
            self.tracks.resize_with(i + 1, Track::default);
        }
        &mut self.tracks[i]
    }

    fn when(&self, world: &World) -> (u64, u32) {
        let tick = world.tick().0;
        (
            world.time().day,
            u32::try_from(tick % self.ticks_per_day).unwrap_or(u32::MAX),
        )
    }

    /// Adds a point to a body's line: a turn or an arrival on the tile of
    /// the last point is no turn; a point of the same tick and tile
    /// replaces the last, but for a dawn's.
    fn push(&mut self, world: &World, body: BodyId, at: Pos, code: u16, turn: bool) {
        let (day, t) = self.when(world);
        let track = self.track(body);
        let mut walked = 0;
        if let Some(last) = track.points.last_mut() {
            let same_tile = last.2 == at.x && last.3 == at.y;
            if same_tile && turn {
                return;
            }
            if same_tile && last.0 == day && last.1 == t && last.4 != DAWN {
                last.4 = code;
                return;
            }
            if track.grown {
                let (dx, dy) = (i64::from(at.x - last.2), i64::from(at.y - last.3));
                let sq = u64::try_from(dx * dx + dy * dy).unwrap_or(0);
                walked = (sq * 1_000_000).isqrt();
            }
        }
        track.points.push((day, t, at.x, at.y, code));
        self.grown_walked_mm += walked;
    }

    /// Marks the chunks a body standing on `at` sees.
    fn see(&mut self, world: &World, content: &Content, at: Pos) {
        let sight = i32::try_from(world.sight_tiles_at(at, content)).unwrap_or(1);
        let day = u32::try_from(world.time().day).unwrap_or(u32::MAX);
        let (w, h) = self.map_chunks;
        let (x0, x1) = (
            (at.x - sight).div_euclid(side()).max(0),
            (at.x + sight).div_euclid(side()).min(w - 1),
        );
        let (y0, y1) = (
            (at.y - sight).div_euclid(side()).max(0),
            (at.y + sight).div_euclid(side()).min(h - 1),
        );
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let i = usize::try_from(cy * w + cx).unwrap_or(usize::MAX);
                if let Some(first) = self.seen.get_mut(i)
                    && *first == 0
                {
                    *first = day;
                }
            }
        }
    }

    /// Everyone standing, at dawn and at noon: a dawn point on their line
    /// (at dawn), and what they see.
    fn everyone(&mut self, world: &World, content: &Content, dawn: bool) {
        let standing: Vec<(BodyId, Pos, bool)> = world
            .bodies()
            .iter()
            .filter(|b| b.carried_by().is_none() && b.condition().vitality.points() > 0)
            .map(|b| (b.id(), b.pos(), world.age_milli(b) >= GROWN_MILLI))
            .collect();
        if dawn {
            for track in &mut self.tracks {
                track.grown = false;
            }
            for &(id, at, grown) in &standing {
                self.track(id).grown = grown;
                self.grown_days += u64::from(grown);
                self.push(world, id, at, DAWN, false);
            }
        }
        for &(_, at, _) in &standing {
            self.see(world, content, at);
        }
    }

    /// At the run's start, the first dawn: its event came before the
    /// first tick.
    pub fn start(&mut self, world: &World, content: &Content) {
        self.everyone(world, content, true);
    }

    /// At noon: what everyone sees.
    pub fn noon(&mut self, world: &World, content: &Content) {
        self.everyone(world, content, false);
    }

    /// The walks the world planned in a tick, each by the kind of walk:
    /// the why of the order it set off on (still held: its walk is told
    /// among this tick's events), `again` for a look again.
    fn plans(&mut self, world: &World) {
        for note in world.plan_notes() {
            let kind = if note.ordered {
                let track = self.track(note.body);
                track
                    .order
                    .and_then(|c| self.codes.get(usize::from(c)))
                    .and_then(|code| code.split(':').nth(1))
                    .unwrap_or("unnamed")
                    .to_owned()
            } else {
                "again".to_owned()
            };
            let tally = &mut self.plans.entry(kind).or_default().0;
            let named = |name: &str| PLAN_TALLY.iter().position(|n| *n == name);
            for name in [
                Some("plans"),
                note.in_sight.then_some("in_sight"),
                (note.tiles < 10).then_some("under_10"),
                Some(note.how),
                Some(note.plan),
            ]
            .into_iter()
            .flatten()
            {
                if let Some(i) = named(name) {
                    tally[i] += 1;
                }
            }
            if let Some(i) = named("work") {
                tally[i] += u64::from(note.work);
            }
        }
    }

    /// The world's events of a tick.
    pub fn events(&mut self, world: &World, content: &Content, events: &[Event]) {
        self.plans(world);
        for event in events {
            match event {
                Event::DayStarted { .. } => self.everyone(world, content, true),
                Event::BodyWalks {
                    body, from, route, ..
                } => self.walks(world, *body, *from, route),
                Event::BodyMoved {
                    body,
                    to,
                    remaining,
                    ..
                } => self.moved(world, content, *body, *to, *remaining),
                Event::BodyStopped { body, at } => self.stopped(world, *body, *at),
                Event::MoveRefused { body, reason, .. } => {
                    let code = self.code(format!("refused:{}", snake(reason)));
                    self.track(*body).order = None;
                    if let Some(at) = world.body(*body).map(sim::Body::pos) {
                        self.push(world, *body, at, code, false);
                    }
                }
                Event::BodyBlocked {
                    body, at, reason, ..
                } => {
                    let code = self.code(format!("blocked:{}", snake(reason)));
                    self.push(world, *body, at.tile(), code, false);
                }
                Event::BodyThinks {
                    body, thought, at, ..
                } => {
                    let code = match thought {
                        Thought::Skirting { .. } => SKIRT,
                        Thought::WaySeen => continue,
                        Thought::NoWay => NOWAY,
                    };
                    self.push(world, *body, at.tile(), code, false);
                }
                _ => {}
            }
        }
    }

    fn walks(&mut self, world: &World, body: BodyId, from: FinePos, route: &[FinePos]) {
        let order = self.track(body).order.take();
        self.push(
            world,
            body,
            from.tile(),
            order.unwrap_or(AGAIN),
            order.is_none(),
        );
        let track = self.track(body);
        track.route.clear();
        track.route.extend(route.iter().map(|p| p.tile()));
        track.passed = 0;
    }

    fn moved(&mut self, world: &World, content: &Content, body: BodyId, to: Pos, remaining: usize) {
        let here = (to.x.div_euclid(side()), to.y.div_euclid(side()));
        let track = self.track(body);
        let new_chunk = track.chunk != Some(here);
        track.chunk = Some(here);
        let (from, reached) = (track.passed, track.route.len().saturating_sub(remaining));
        if reached > from {
            track.passed = reached;
            let last = track.route.len();
            for i in from..reached {
                let p = self.tracks[usize::try_from(body.0).unwrap_or(0)].route[i];
                let code = if i + 1 == last { ARRIVE } else { TURN };
                self.push(world, body, p, code, code == TURN);
            }
        }
        if new_chunk {
            self.see(world, content, to);
        }
    }

    fn stopped(&mut self, world: &World, body: BodyId, at: FinePos) {
        let tile = at.tile();
        let track = self.track(body);
        let end = track.route.last().copied();
        if track.points.last().map(|p| (p.2, p.3)) == Some((tile.x, tile.y)) {
            return;
        }
        let code = if end == Some(tile) { ARRIVE } else { STOP };
        self.push(world, body, tile, code, false);
    }

    /// The brains' decisions of a turn, before the world is told them: an
    /// order to walk is noted for the walk it starts (its why and the
    /// means its objective took); an order to stay where it stands, a
    /// pause; lying down, a point where it lies.
    pub fn decisions(&mut self, world: &World, brains: &Brains, decisions: &[(BodyId, Decision)]) {
        for (body, decision) in decisions {
            let here = world.body(*body).map(sim::Body::pos);
            let (kind, stays) = match &decision.intention {
                Intention::MoveTo { target, .. } if here == Some(*target) => ("pause", true),
                Intention::MoveTo { .. } => ("walk", false),
                Intention::Sleep { .. } => ("sleep", true),
                _ => continue,
            };
            let means = brains
                .mind(*body)
                .and_then(|m| m.objective())
                .map_or_else(String::new, |o| snake(&o.means));
            let code = self.code(format!("{kind}:{}:{means}", snake(&decision.why)));
            if stays {
                if let Some(at) = here {
                    self.push(world, *body, at, code, false);
                }
                if kind == "pause" {
                    self.track(*body).order = None;
                }
            } else {
                self.track(*body).order = Some(code);
            }
        }
    }

    /// At the run's end: the world's count of the walks planned.
    pub fn finish(&mut self, world: &World) {
        self.path_searches = world.path_searches();
        self.ways_asked = world.ways_asked();
    }

    /// How many turning points were kept.
    #[must_use]
    pub fn points(&self) -> usize {
        self.tracks.iter().map(|t| t.points.len()).sum()
    }

    /// The JSON's `walks` block.
    #[must_use]
    pub fn json(&self) -> Value {
        let mut by_day: BTreeMap<u32, u64> = BTreeMap::new();
        for &d in self.seen.iter().filter(|&&d| d > 0) {
            *by_day.entry(d).or_default() += 1;
        }
        let mut total = 0;
        let seen_by_day: Vec<[u64; 2]> = by_day
            .into_iter()
            .map(|(d, n)| {
                total += n;
                [u64::from(d), total]
            })
            .collect();
        let [planned, no_way, in_sight, in_sight_no_way] = self.path_searches;
        json!({
            "chunk_tiles": CHUNK_SIZE,
            "chunks": self.seen.len(),
            "seen_chunks": total,
            "seen_by_day": seen_by_day,
            "path_searches": planned,
            // The searches made that found no way (step 0 of gathering by
            // patch, 7 December 2026): a target out of sight is never
            // searched for, and was counted failed before; that count is
            // kept as the walks set off with no way found.
            "path_searches_failed": in_sight_no_way,
            "walks_with_no_way": no_way,
            "path_searches_in_sight": in_sight,
            "path_searches_in_sight_failed": in_sight_no_way,
            // Lesson 6 of the paths (8 December 2026): the walks planned
            // by kind of walk, and the searches read back.
            "plans_by_kind": self.plans.iter().map(|(kind, tally)| {
                let counts: serde_json::Map<String, Value> = PLAN_TALLY
                    .iter()
                    .zip(tally.0)
                    .map(|(name, n)| ((*name).to_owned(), json!(n)))
                    .collect();
                (kind.clone(), Value::Object(counts))
            }).collect::<serde_json::Map<String, Value>>(),
            "ways_asked": {
                "walk": self.ways_asked[0],
                "look": self.ways_asked[1],
                "leash": self.ways_asked[2],
            },
            "grown_days": self.grown_days,
            "grown_walked_m": self.grown_walked_mm / 1000,
            "trace_points": self.points(),
        })
    }

    /// The trace file, one line a journée after a first line that says
    /// how to read them: `{"format", "ticks_per_day",
    /// "night_from_percent", "codes"}`, then `{"day", "people": {id:
    /// [tick, x, y, code, …]}}` for each journée with a point.
    #[must_use]
    pub fn lines(&self) -> String {
        let mut out = json!({
            "format": 1,
            "ticks_per_day": self.ticks_per_day,
            "night_from_percent": self.night_from_percent,
            "codes": self.codes,
        })
        .to_string();
        out.push('\n');
        let mut days: BTreeMap<u64, BTreeMap<usize, Vec<&Point>>> = BTreeMap::new();
        for (id, track) in self.tracks.iter().enumerate() {
            for p in &track.points {
                days.entry(p.0).or_default().entry(id).or_default().push(p);
            }
        }
        for (day, people) in days {
            let _ = write!(out, "{{\"day\":{day},\"people\":{{");
            for (i, (id, points)) in people.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "\"{id}\":[");
                for (j, p) in points.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    let _ = write!(out, "{},{},{},{}", p.1, p.2, p.3, p.4);
                }
                out.push(']');
            }
            out.push_str("}}\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_snake_case() {
        assert_eq!(snake(&sim::brain::Why::Night), "night");
        assert_eq!(snake(&sim::brain::Means::GoHome), "go_home");
        assert_eq!(snake(&sim::Blockage::NoWay), "no_way");
    }
}
