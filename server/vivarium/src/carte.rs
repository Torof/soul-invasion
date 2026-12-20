//! The mental map, lot 1: the routes (D53, amended 26 November 2026 for
//! the passages, then 4 December 2026): measures only, read from the
//! brain's news, the gathers and the minds at noon. A body keeps the
//! landmarks it lived (homes, waters drunk at, places gathered at, fords
//! crossed) and the routes it walked between them; a walk whose straight
//! line crosses water or rock it saw goes by its map.
//!
//! - **Water**: the dawns (body-days) on which a walk was barred by water.
//! - **Obstacles** (lot 2, 4 December 2026): the walks barred that kept
//!   an obstacle on the map, by cause, new or renewed; the obstacles let
//!   go, by why; the obstacles held, read at noon.
//! - **Landmarks and routes**: the arrivals at a landmark, by kind; the
//!   landmarks new; the routes learnt new and walked again, in all and by
//!   person.
//! - **Walks by the map** to a place it did not see on a clear line,
//!   begun, reached, and failed (stopped short of the place).
//! - **The map's size**, read on the living at each noon: landmarks,
//!   routes, elbows, bytes; and at the run's last noon, how many times
//!   each route held was walked.
//! - **Beyond**: the places of their notebooks the living stood on, the
//!   first time a day, that a straight walk from their home could not
//!   reach (body-days, and the distinct places); the food gathered where a
//!   straight walk from the gatherer's home could not reach, against all it
//!   gathered; each by the home (the camp); and the farthest place reached
//!   by the map, in game minutes of the walker's walk from its home in a
//!   straight line.
//!
//! It only reads: a run gives the same world with it as without it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::Blockage;
use sim::BodyId;
use sim::brain::{
    Brains, DetourStep, Fade, LandmarkKind, MapSeen as Seen, News, PlaceKey, RouteStep,
};
use sim::map::{Map, Pos, line_clear};

/// What one home's people reached and gathered beyond water or rock.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampBeyond {
    /// Body-days standing on a place of the notebook beyond.
    pub days: u64,
    /// The distinct places beyond stood on.
    pub places: BTreeSet<PlaceKey>,
    /// Gathers ended, and those beyond.
    pub gathers: (u64, u64),
    /// Kilojoules gathered, and those beyond.
    pub kj: (u64, u64),
}

/// The map's size summed over the living at the noons.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeSums {
    /// Minds read (a mind a noon).
    pub samples: u64,
    /// Landmarks, summed.
    pub landmarks: u64,
    /// Routes, summed.
    pub routes: u64,
    /// Routes walked more than once, summed.
    pub redone: u64,
    /// Elbows of the routes, summed.
    pub elbows: u64,
    /// Points of the day's threads, summed.
    pub thread: u64,
    /// Obstacles held, summed.
    pub obstacles: u64,
    /// Bytes, summed.
    pub bytes: u64,
    /// The most bytes one map took.
    pub bytes_max: u64,
    /// The most times one route was walked.
    pub most_times: u32,
}

/// The run's map counters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CarteProbe {
    /// Body-days a walk was barred by water.
    pub water_dawns: u64,
    /// Walks barred, by what the body saw barring its line: water, rock
    /// (an obstacle kept), none in its view (nothing kept, lot 2b).
    pub obstacles_kept: [u64; 3],
    /// Of them, a new obstacle.
    pub obstacles_new: u64,
    /// Obstacles let go, by why (room, doubt).
    pub obstacles_faded: [u64; 2],
    /// Obstacles crossed or gone round, lived again and kept (6 December
    /// 2026).
    pub obstacles_crossed: u64,
    /// What the maps learnt by sight, walked of it, and the waters known
    /// as one (lot C, 21 December 2026), by [`Seen::ALL`].
    pub seen: [u64; 6],
    /// Routes forgotten, and the turns they left as landmarks (6 December
    /// 2026).
    pub routes_forgotten: u64,
    /// Turns kept by the routes forgotten.
    pub turns_kept: u64,
    /// Bodies lost off their way in the dark that saw a way they knew
    /// and took it (6 December 2026).
    pub found_again: u64,
    /// The searches of a way round, by step ([`DetourStep::ALL`], lot 2b).
    pub detours: [u64; 4],
    /// Arrivals at a landmark, by kind (home, water, gathered, ford,
    /// turn).
    pub arrivals: [u64; 5],
    /// Landmarks new, by kind.
    pub new_landmarks: [u64; 5],
    /// By person: routes learnt new, and routes walked again.
    pub people: BTreeMap<BodyId, (u64, u64)>,
    /// Walks by the map to a place begun.
    pub begun: u64,
    /// Of them, those that stood on the place at the end.
    pub reached: u64,
    /// Walks by the map to a place stopped short of it.
    pub failed: u64,
    /// Places stood on, first a day, beyond water or rock from the home.
    pub beyond: u64,
    /// The farthest place reached by the map, in thousandths of a game
    /// minute of the walker's walk from its home.
    pub farthest_milliminutes: u64,
    /// The beyond, by home.
    pub camps: BTreeMap<Pos, CampBeyond>,
    /// The map's size at the noons.
    pub size: SizeSums,
    /// At the last noon: the routes held, by the times walked (1, 2, 3 to
    /// 5, 6 to 10, more).
    pub times_last: [u64; 5],
    /// The living read at the last noon.
    pub people_last: u64,
    /// Whether the straight line from a home to a place gathered at is
    /// clear, by the two tiles (the light brain, lot 4): the map does not
    /// change in a run, so each line is traced once. A measure's memo.
    pub lines: BTreeMap<(Pos, Pos), bool>,
}

impl CarteProbe {
    /// What the maps forgot and found again (6 December 2026): routes
    /// forgotten, the turns they left, the ways found again in the dark;
    /// and what they learnt by sight (lot C, 21 December 2026).
    fn memory_json(&self) -> Value {
        json!({
            "routes_forgotten": self.routes_forgotten,
            "turns_kept": self.turns_kept,
            "found_again": self.found_again,
            "seen": self.seen_json(),
        })
    }

    /// What the maps learnt by sight (lot C, 21 December 2026): ways and
    /// fords seen, new or again, walked since, waters known as one.
    fn seen_json(&self) -> Value {
        Seen::ALL
            .iter()
            .zip(self.seen)
            .map(|(k, n)| (k.name().to_owned(), json!(n)))
            .collect::<serde_json::Map<_, _>>()
            .into()
    }

    /// Reads one piece of the brain's news.
    pub fn news(&mut self, news: &News, brains: &Brains) {
        match news {
            News::ObstacleKept { cause, new, .. } => {
                self.obstacles_kept[match cause {
                    Blockage::Water => 0,
                    Blockage::Rock => 1,
                    Blockage::NoWay => 2,
                }] += 1;
                self.obstacles_new += u64::from(*new);
            }
            News::Detour { step, .. } => {
                self.detours[DetourStep::ALL.iter().position(|s| s == step).unwrap_or(0)] += 1;
            }
            News::ObstacleFaded { why, .. } => {
                self.obstacles_faded[FADES.iter().position(|f| f == why).unwrap_or(0)] += 1;
            }
            News::ObstacleCrossed { .. } => self.obstacles_crossed += 1,
            News::MapSeen { what, .. } => {
                self.seen[Seen::ALL.iter().position(|s| s == what).unwrap_or(0)] += 1;
            }
            News::RouteForgotten { turns, .. } => {
                self.routes_forgotten += 1;
                self.turns_kept += u64::from(*turns);
            }
            News::WayFoundAgain { .. } => self.found_again += 1,
            News::Route {
                step, body, place, ..
            } => match *step {
                RouteStep::WaterDay => self.water_dawns += 1,
                RouteStep::Beyond => {
                    self.beyond += 1;
                    if let Some(mind) = brains.mind(*body) {
                        let camp = self.camps.entry(mind.home()).or_default();
                        camp.days += 1;
                        camp.places.insert(*place);
                    }
                }
                RouteStep::Arrived {
                    kind,
                    new_landmark,
                    route,
                } => {
                    let k = kind_index(kind);
                    self.arrivals[k] += 1;
                    self.new_landmarks[k] += u64::from(new_landmark);
                    if let Some(again) = route {
                        let p = self.people.entry(*body).or_default();
                        if again {
                            p.1 += 1;
                        } else {
                            p.0 += 1;
                        }
                    }
                }
                RouteStep::Begun => self.begun += 1,
                RouteStep::Reached { milliminutes } => {
                    self.reached += 1;
                    self.farthest_milliminutes = self.farthest_milliminutes.max(milliminutes);
                }
                RouteStep::Failed => self.failed += 1,
            },
            _ => {}
        }
    }

    /// A gather of `kj` ended at `at` by a body whose home is `home`:
    /// beyond when the straight line between them crosses water or rock
    /// (the brain's own clear line).
    pub fn gathered(&mut self, map: &Map, (home, at): (Pos, Pos), kj: u64) {
        let beyond = !*self
            .lines
            .entry((home, at))
            .or_insert_with(|| line_clear(home.centre(), at.centre(), |p| map.is_passable(p)));
        let camp = self.camps.entry(home).or_default();
        camp.gathers.0 += 1;
        camp.kj.0 += kj;
        if beyond {
            camp.gathers.1 += 1;
            camp.kj.1 += kj;
        }
    }

    /// The living's maps at noon.
    pub fn noon(&mut self, brains: &Brains, living: impl Iterator<Item = BodyId>) {
        let mut times = [0; 5];
        let mut people = 0;
        for id in living {
            let Some(carte) = brains.mind(id).map(sim::brain::Mind::carte) else {
                continue;
            };
            let size = carte.size();
            let s = &mut self.size;
            s.samples += 1;
            s.landmarks += u64::from(size.landmarks);
            s.routes += u64::from(size.routes);
            s.redone += u64::from(size.redone);
            s.elbows += u64::from(size.elbows);
            s.thread += u64::from(size.thread);
            s.obstacles += u64::from(size.obstacles);
            s.bytes += size.bytes;
            s.bytes_max = s.bytes_max.max(size.bytes);
            s.most_times = s.most_times.max(size.most_times);
            for t in carte.route_times() {
                times[match t {
                    0 | 1 => 0,
                    2 => 1,
                    3..=5 => 2,
                    6..=10 => 3,
                    _ => 4,
                }] += 1;
            }
            people += 1;
        }
        self.times_last = times;
        self.people_last = people;
    }

    /// The JSON's `carte` (`docs/10-vivarium-data.md`).
    #[must_use]
    pub fn json(&self) -> Value {
        let places: BTreeSet<PlaceKey> = self
            .camps
            .values()
            .flat_map(|c| c.places.iter().copied())
            .collect();
        let (kj, kj_beyond) = self
            .camps
            .values()
            .fold((0, 0), |(a, b), c| (a + c.kj.0, b + c.kj.1));
        let by_kind = |v: &[u64; 5]| {
            let mut o = serde_json::Map::new();
            for (i, kind) in KINDS.iter().enumerate() {
                o.insert(kind.name().to_owned(), json!(v[i]));
            }
            Value::Object(o)
        };
        let s = &self.size;
        let mean_x10 = |sum: u64| (s.samples > 0).then(|| sum * 10 / s.samples);
        let (learnt, redone): (u64, u64) = self
            .people
            .values()
            .fold((0, 0), |(a, b), p| (a + p.0, b + p.1));
        json!({
            "dawns_stopped_by_water": self.water_dawns,
            "obstacles": {
                "kept": {
                    "water": self.obstacles_kept[0],
                    "rock": self.obstacles_kept[1],
                },
                "none_seen": self.obstacles_kept[2],
                "new": self.obstacles_new,
                "faded": FADES
                    .iter()
                    .zip(self.obstacles_faded)
                    .map(|(f, n)| (f.name().to_owned(), json!(n)))
                    .collect::<serde_json::Map<_, _>>(),
                "crossed": self.obstacles_crossed,
            },
            "memory": self.memory_json(),
            "detours": DetourStep::ALL
                .iter()
                .zip(self.detours)
                .map(|(s, n)| (s.name().to_owned(), json!(n)))
                .collect::<serde_json::Map<_, _>>(),
            "arrivals": by_kind(&self.arrivals),
            "landmarks_new": by_kind(&self.new_landmarks),
            "routes": {
                "learnt": learnt,
                "redone": redone,
                "people": self.people.len(),
                "by_person": self
                    .people
                    .iter()
                    .map(|(id, p)| json!([id.0, p.0, p.1]))
                    .collect::<Vec<_>>(),
            },
            "walks": {"begun": self.begun, "reached": self.reached, "failed": self.failed},
            "size": {
                "samples": s.samples,
                "landmarks_x10": mean_x10(s.landmarks),
                "routes_x10": mean_x10(s.routes),
                "redone_x10": mean_x10(s.redone),
                "elbows_x10": mean_x10(s.elbows),
                "thread_x10": mean_x10(s.thread),
                "obstacles_x10": mean_x10(s.obstacles),
                "bytes": (s.samples > 0).then(|| s.bytes / s.samples),
                "bytes_max": s.bytes_max,
                "most_times": s.most_times,
            },
            "last_noon": {
                "people": self.people_last,
                "routes_by_times": {
                    "1": self.times_last[0],
                    "2": self.times_last[1],
                    "3-5": self.times_last[2],
                    "6-10": self.times_last[3],
                    "11+": self.times_last[4],
                },
            },
            "beyond_reached": self.beyond,
            "beyond_places": places.len(),
            "gathered_kj": kj,
            "gathered_kj_beyond": kj_beyond,
            "farthest_by_map_minutes_x10": self.farthest_milliminutes / 100,
            "camps": self
                .camps
                .iter()
                .map(|(home, c)| {
                    json!({
                        "home": [home.x, home.y],
                        "beyond_reached": c.days,
                        "beyond_places": c.places.len(),
                        "gathers": c.gathers.0,
                        "gathers_beyond": c.gathers.1,
                        "gathered_kj": c.kj.0,
                        "gathered_kj_beyond": c.kj.1,
                    })
                })
                .collect::<Vec<_>>(),
        })
    }
}

/// The kinds of landmark, in the order of the counters.
const KINDS: [LandmarkKind; 5] = [
    LandmarkKind::Home,
    LandmarkKind::Water,
    LandmarkKind::Gathered,
    LandmarkKind::Ford,
    LandmarkKind::Turn,
];

/// Why an obstacle is let go, in the order of the counters.
const FADES: [Fade; 2] = [Fade::Room, Fade::Doubt];

fn kind_index(kind: LandmarkKind) -> usize {
    KINDS.iter().position(|&k| k == kind).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::map::Terrain;

    #[test]
    fn the_news_count_into_the_map() {
        let mut probe = CarteProbe::default();
        let brains = Brains::new(1);
        let step = |step| News::Route {
            body: BodyId(1),
            place: (0, 0),
            step,
            at: 0,
        };
        let arrived = |route: Option<bool>| RouteStep::Arrived {
            kind: LandmarkKind::Water,
            new_landmark: route.is_none(),
            route,
        };
        for s in [
            RouteStep::WaterDay,
            arrived(None),
            arrived(Some(false)),
            arrived(Some(true)),
            arrived(Some(true)),
            RouteStep::Begun,
            RouteStep::Reached {
                milliminutes: 12_345,
            },
            RouteStep::Reached {
                milliminutes: 2_000,
            },
            RouteStep::Failed,
        ] {
            probe.news(&step(s), &brains);
        }
        let json = probe.json();
        assert_eq!(json["dawns_stopped_by_water"], 1);
        assert_eq!(json["arrivals"]["water"], 4);
        assert_eq!(json["landmarks_new"]["water"], 1);
        assert_eq!(json["routes"]["learnt"], 1);
        assert_eq!(json["routes"]["redone"], 2);
        assert_eq!(json["routes"]["by_person"], json!([[1, 1, 2]]));
        assert_eq!(json["walks"]["reached"], 2);
        assert_eq!(json["walks"]["failed"], 1);
        assert_eq!(json["farthest_by_map_minutes_x10"], 123);
    }

    #[test]
    fn the_obstacles_kept_and_let_go_are_counted() {
        let mut probe = CarteProbe::default();
        let brains = Brains::new(1);
        let at = 0;
        for (cause, new) in [
            (Blockage::Water, true),
            (Blockage::Water, false),
            (Blockage::NoWay, true),
        ] {
            let news = News::ObstacleKept {
                body: BodyId(1),
                cause,
                new,
                at,
            };
            probe.news(&news, &brains);
        }
        for step in [DetourStep::Began, DetourStep::Walked, DetourStep::Walked] {
            probe.news(
                &News::Detour {
                    body: BodyId(1),
                    step,
                    at,
                },
                &brains,
            );
        }
        for why in [Fade::Room, Fade::Doubt, Fade::Doubt] {
            probe.news(
                &News::ObstacleFaded {
                    body: BodyId(1),
                    why,
                    at,
                },
                &brains,
            );
        }
        let json = probe.json();
        assert_eq!(json["obstacles"]["kept"]["water"], 2);
        assert_eq!(json["obstacles"]["none_seen"], 1);
        assert_eq!(json["obstacles"]["new"], 2);
        assert_eq!(json["obstacles"]["faded"]["room"], 1);
        assert_eq!(json["obstacles"]["faded"]["doubt"], 2);
        assert_eq!(json["detours"]["walked"], 2);
        assert_eq!(json["detours"]["gave_up"], 0);
    }

    #[test]
    fn a_gather_across_water_counts_beyond_by_home() {
        let (dry, wet) = (
            Map::filled(40, 40, Terrain::Grass),
            Map::filled(40, 40, Terrain::Water),
        );
        let mut probe = CarteProbe::default();
        let home = Pos::new(5, 5);
        probe.gathered(&dry, (home, Pos::new(10, 30)), 100);
        probe.gathered(&wet, (home, Pos::new(30, 30)), 40);
        let json = probe.json();
        assert_eq!(json["gathered_kj"], 140);
        assert_eq!(json["gathered_kj_beyond"], 40);
        assert_eq!(json["camps"][0]["home"], json!([5, 5]));
        assert_eq!(json["camps"][0]["gathers_beyond"], 1);
    }
}
