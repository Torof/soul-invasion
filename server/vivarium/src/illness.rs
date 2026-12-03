//! Illness under glass (D49, amended 26 November 2026): the episodes by
//! ailment, season and age, how they ended by age and thinness, the sick
//! body-days, the share caught from a hearth's sick, the fouling of each
//! hearth's place day by day, and the camps moved while a hearth had sick
//! members: what the lead will read to see whether a fouled camp makes
//! people sick, and whether those who leave it fare better. Since D68
//! (3 December 2026): by what road each episode was caught, from whom by
//! the breath, after how many nights and hours near, at what distance;
//! the episodes a person; the thirst and fatigue of the sick against the
//! healthy, and of each death at its last dawn. Section `illness` of the
//! JSON (`docs/10`), new keys only; `on` false and nothing else under the
//! old rule.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::content::Content;
use sim::{Ailment, BodyId, Event, HearthCount, Route, Source, World};

/// A hearth's place: the square of `thought.place_tiles` it lies in.
type Place = (i32, i32);

/// The age bands of the counts, from their first age in years.
const BANDS: [(u64, &str); 6] = [
    (0, "0-1"),
    (2, "2-4"),
    (5, "5-14"),
    (15, "15-39"),
    (40, "40-59"),
    (60, "60+"),
];

/// The thinness bands of the ends.
const THINNESS: [&str; 3] = ["fat", "thin", "weak"];

/// The seasons' names, in the calendar's order.
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];

fn band(age_milli: u64) -> usize {
    BANDS
        .iter()
        .rposition(|&(from, _)| age_milli / 1000 >= from)
        .unwrap_or(0)
}

fn season_index(season: sim::Season) -> usize {
    match season {
        sim::Season::Spring => 0,
        sim::Season::Summer => 1,
        sim::Season::Autumn => 2,
        sim::Season::Winter => 3,
    }
}

fn name(ailment: Ailment) -> &'static str {
    match ailment {
        Ailment::Gut => "gut",
        Ailment::Chest => "chest",
    }
}

fn route_name(route: Route) -> &'static str {
    match route {
        Route::Swallowed => "swallowed",
        Route::Carried => "carried",
        Route::Breath => "breath",
    }
}

/// Where an episode began: its hearth that day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Began {
    members: u32,
    fouling: u64,
}

/// A catch by the breath (D68).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreathRow {
    /// The day it was caught (the draw), not the day its signs showed.
    pub day: u64,
    /// Who caught it.
    pub body: BodyId,
    /// Its age band.
    pub band: usize,
    /// Whom from, how long near, how near.
    pub source: Source,
    /// Whether the two had one home (one hut: one family's sleeping place).
    pub one_home: bool,
}

/// A body's state at a dawn, for the sick against the healthy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Gauges {
    /// Body-dawns counted.
    n: u64,
    /// Thirst summed, in points.
    thirst: u64,
    /// Fatigue (the need of sleep) summed, in points.
    fatigue: u64,
}

/// A death of illness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeathRow {
    /// The day.
    pub day: u64,
    /// Of what.
    pub ailment: Ailment,
    /// Its age band.
    pub band: usize,
    /// Its thinness band.
    pub thinness: usize,
    /// Its reserve left, in percent.
    pub reserve_percent: u32,
    /// Its hearth's members the day it fell ill.
    pub members: u32,
    /// Its hearth's fouling that day, in body-nights.
    pub fouling: u64,
    /// Its thirst at its last dawn, in points.
    pub thirst: u32,
    /// The road it caught it by.
    pub route: Option<Route>,
}

/// A camp moved: the homes of a hearth's members moved, the same dawn,
/// from one place to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveRow {
    /// The dawn the homes were told moved.
    pub day: u64,
    /// The place left.
    pub from: (i32, i32),
    /// The place reached.
    pub to: (i32, i32),
    /// Bodies whose home moved so.
    pub movers: u32,
    /// The place left as counted the dawn before: members, sick of each.
    pub before: HearthCount,
    /// Its fouling the dawn before, in body-nights.
    pub fouling_left: u64,
    /// The place reached's fouling the dawn before, in body-nights.
    pub fouling_reached: u64,
}

/// The probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IllnessProbe {
    /// Whether the run lives by illness as episodes.
    pub on: bool,
    /// Episodes begun (their signs shown) by ailment, season and age band:
    /// (all, caught by the breath).
    pub episodes: BTreeMap<(Ailment, usize, usize), (u32, u32)>,
    /// Catches (D68) by ailment and road.
    pub caught: BTreeMap<(Ailment, Route), u32>,
    /// The catches by the breath, in order.
    pub breaths: Vec<BreathRow>,
    /// Episodes shown by body, over every body seen at a dawn.
    pub per_body: BTreeMap<BodyId, u32>,
    /// The gauges at dawn: [healthy, sick of the gut, sick of the chest].
    gauges: [Gauges; 3],
    /// Each body's thirst at its last dawn.
    thirst: BTreeMap<BodyId, u32>,
    /// The road of each catch not yet ended.
    roads: BTreeMap<BodyId, Route>,
    /// The grown's days at their last tick, [healthy, sick whose signs
    /// show]: (body-days, ticks walked, joules walked) — the study's test
    /// (c), how far the sick walk.
    walks: [(u64, u64, u64); 2],
    /// Episodes ended dried (D68, amended 3 December 2026): (healed, died).
    dried: (u32, u32),
    /// Episodes ended by ailment, age band and thinness: (healed, died).
    pub ends: BTreeMap<(Ailment, usize, usize), (u32, u32)>,
    /// The deaths of illness, in order.
    pub deaths: Vec<DeathRow>,
    /// Sick body-days by ailment, counted once a day.
    pub sick_days: [u64; 2],
    /// Body-days counted.
    pub body_days: u64,
    /// By hearth place with two members or more, each dawn: (day, place,
    /// count, fouling in body-nights).
    pub hearths: Vec<(u64, (i32, i32), HearthCount, u64)>,
    /// The camps moved, in order.
    pub moves: Vec<MoveRow>,
    /// The episodes under way, by body: where they began.
    open: BTreeMap<BodyId, Began>,
    /// Each body's hearth place at the dawn before.
    places: BTreeMap<BodyId, (i32, i32)>,
    /// Each hearth place's count and fouling at the dawn before.
    counts: BTreeMap<(i32, i32), (HearthCount, u64)>,
}

impl IllnessProbe {
    /// A probe for a run on `content`.
    #[must_use]
    pub fn new(content: &Content) -> Self {
        Self {
            on: content.needs.illness.is_some(),
            ..Self::default()
        }
    }

    /// A tick's events, read after the world's step.
    pub fn tick(&mut self, (world, content): (&World, &Content), events: &[Event]) {
        if !self.on {
            return;
        }
        let day = world.time().day;
        for event in events {
            match *event {
                Event::Infected {
                    body,
                    ailment,
                    route,
                    source,
                    ..
                } => self.infected(world, body, (ailment, route), source, day),
                Event::FellIll { body, ailment, .. } => {
                    let caught = self.roads.get(&body) == Some(&Route::Breath);
                    *self.per_body.entry(body).or_default() += 1;
                    let age = world.body(body).map_or(0, |b| world.age_milli(b));
                    let season = season_index(world.time().season);
                    let e = self
                        .episodes
                        .entry((ailment, season, band(age)))
                        .or_default();
                    e.0 += 1;
                    e.1 += u32::from(caught);
                    let began = world.body(body).map_or(
                        Began {
                            members: 0,
                            fouling: 0,
                        },
                        |b| {
                            let place = world.hearth_place(b, content);
                            Began {
                                members: world.hearth_count(world.hearth_of(b, content)).members,
                                fouling: world.fouling(place) / 1000,
                            }
                        },
                    );
                    self.open.insert(body, began);
                }
                Event::IllnessEnded {
                    body,
                    ailment,
                    died,
                    reserve_percent,
                    age_milli,
                    dry,
                } => {
                    if dry {
                        if died {
                            self.dried.1 += 1;
                        } else {
                            self.dried.0 += 1;
                        }
                    }
                    let needs = &content.needs;
                    let thinness = if reserve_percent < needs.weak_percent {
                        2
                    } else {
                        usize::from(reserve_percent < needs.thin_percent)
                    };
                    let e = self
                        .ends
                        .entry((ailment, band(age_milli), thinness))
                        .or_default();
                    let began = self.open.remove(&body);
                    let route = self.roads.remove(&body);
                    if died {
                        e.1 += 1;
                        self.deaths.push(DeathRow {
                            day,
                            ailment,
                            band: band(age_milli),
                            thinness,
                            reserve_percent,
                            members: began.map_or(0, |b| b.members),
                            fouling: began.map_or(0, |b| b.fouling),
                            thirst: self.thirst.get(&body).copied().unwrap_or(0),
                            route,
                        });
                    } else {
                        e.0 += 1;
                    }
                }
                Event::BodyDied { body, .. } => {
                    self.open.remove(&body);
                    self.roads.remove(&body);
                    self.thirst.remove(&body);
                }
                Event::DayStarted { .. } => self.dawn((world, content), day),
                _ => {}
            }
        }
        if (world.tick().0 + 1).is_multiple_of(world.calendar().ticks_per_day()) {
            self.walked((world, content));
        }
    }

    /// A catch (D68): its road, and from whom by the breath.
    fn infected(
        &mut self,
        world: &World,
        body: BodyId,
        (ailment, route): (Ailment, Route),
        source: Option<Source>,
        day: u64,
    ) {
        *self.caught.entry((ailment, route)).or_default() += 1;
        self.roads.insert(body, route);
        if let (Some(source), Some(b)) = (source, world.body(body)) {
            let home = |id| world.home_of(id);
            self.breaths.push(BreathRow {
                day,
                body,
                band: band(world.age_milli(b)),
                source,
                one_home: home(body).is_some() && home(body) == home(source.from),
            });
        }
    }

    /// The day's walking of the grown, read at its last tick.
    fn walked(&mut self, (world, content): (&World, &Content)) {
        for b in world.bodies() {
            if world.age_milli(b) < 16_000 || world.is_infant(b, content) {
                continue;
            }
            let e = world.effort_today(b.id());
            let w = &mut self.walks[usize::from(b.condition().showing().is_some())];
            w.0 += 1;
            w.1 += u64::from(e.walking);
            w.2 += e.walked_j;
        }
    }

    /// A dawn: the sick counted, each hearth's place and fouling kept, the
    /// camps moved since the dawn before.
    fn dawn(&mut self, (world, content): (&World, &Content), day: u64) {
        let mut places = BTreeMap::new();
        let mut counts = BTreeMap::new();
        for b in world.bodies() {
            let c = b.condition();
            let shown = c.sick.filter(|s| s.showing);
            if let Some(sick) = shown {
                self.sick_days[sick.ailment.index()] += 1;
            }
            self.body_days += 1;
            self.per_body.entry(b.id()).or_default();
            let g = &mut self.gauges[shown.map_or(0, |s| 1 + s.ailment.index())];
            g.n += 1;
            g.thirst += u64::from(c.thirst.points());
            g.fatigue += u64::from(c.fatigue.points());
            self.thirst.insert(b.id(), c.thirst.points());
            // The hearth where its fire is (D64: its campement's, at the
            // home of the oldest resident; a body of none, its home's
            // place), one place a hearth.
            let place = sim::illness::place_of(content, world.hearth_tile(b));
            places.insert(b.id(), place);
            counts.entry(place).or_insert_with(|| {
                (
                    world.hearth_count(world.hearth_of(b, content)),
                    world.fouling(place) / 1000,
                )
            });
        }
        for (&place, &(count, fouling)) in &counts {
            if count.members >= 2 {
                self.hearths.push((day, place, count, fouling));
            }
        }
        let mut moved: BTreeMap<(Place, Place), u32> = BTreeMap::new();
        for (id, &to) in &places {
            if let Some(&from) = self.places.get(id)
                && from != to
            {
                *moved.entry((from, to)).or_default() += 1;
            }
        }
        let fouled_before = |place| {
            self.counts
                .get(&place)
                .map_or(0, |c: &(HearthCount, u64)| c.1)
        };
        let mut rows = Vec::new();
        for ((from, to), movers) in moved {
            let (before, fouling_left) = self.counts.get(&from).copied().unwrap_or_default();
            rows.push(MoveRow {
                day,
                from,
                to,
                movers,
                before,
                fouling_left,
                fouling_reached: fouled_before(to),
            });
        }
        self.moves.extend(rows);
        self.places = places;
        self.counts = counts;
    }

    /// The section as JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        if !self.on {
            return json!({ "on": false });
        }
        let episodes: Vec<Value> = self
            .episodes
            .iter()
            .map(|(&(a, season, b), &(all, caught))| {
                json!({
                    "ailment": name(a),
                    "season": SEASONS[season],
                    "age": BANDS[b].1,
                    "episodes": all,
                    "caught": caught,
                })
            })
            .collect();
        let ends: Vec<Value> = self
            .ends
            .iter()
            .map(|(&(a, b, t), &(healed, died))| {
                json!({
                    "ailment": name(a),
                    "age": BANDS[b].1,
                    "thinness": THINNESS[t],
                    "healed": healed,
                    "died": died,
                })
            })
            .collect();
        let deaths: Vec<Value> = self
            .deaths
            .iter()
            .map(|d| {
                json!([
                    d.day,
                    name(d.ailment),
                    BANDS[d.band].1,
                    THINNESS[d.thinness],
                    d.reserve_percent,
                    d.members,
                    d.fouling,
                    d.thirst,
                    d.route.map(route_name)
                ])
            })
            .collect();
        let hearths: Vec<Value> = self
            .hearths
            .iter()
            .map(|(day, (x, y), c, fouling)| {
                json!([day, x, y, c.members, c.sick[0], c.sick[1], fouling])
            })
            .collect();
        let moves: Vec<Value> = self
            .moves
            .iter()
            .map(|m| {
                json!([
                    m.day,
                    m.from.0,
                    m.from.1,
                    m.to.0,
                    m.to.1,
                    m.movers,
                    m.before.members,
                    m.before.sick[0],
                    m.before.sick[1],
                    m.fouling_left,
                    m.fouling_reached
                ])
            })
            .collect();
        let with_sick = self
            .moves
            .iter()
            .filter(|m| m.before.sick.iter().sum::<u32>() > 0)
            .count();
        let caught: u32 = self.episodes.values().map(|e| e.1).sum();
        let all: u32 = self.episodes.values().map(|e| e.0).sum();
        let places: BTreeSet<(i32, i32)> = self.hearths.iter().map(|h| h.1).collect();
        let mut section = json!({
            "on": true,
            "body_days": self.body_days,
            "sick_body_days": { "gut": self.sick_days[0], "chest": self.sick_days[1] },
            "episodes_all": all,
            "episodes_caught": caught,
            "episodes": episodes,
            "ends": ends,
            "deaths_columns": ["day", "ailment", "age", "thinness", "reserve_percent", "hearth_members", "hearth_fouling", "thirst", "route"],
            "deaths": deaths,
            "hearth_places": places.len(),
            "hearths_columns": ["day", "x", "y", "members", "sick_gut", "sick_chest", "fouling"],
            "hearths": hearths,
            "moves_all": self.moves.len(),
            "moves_with_sick": with_sick,
            "moves_columns": ["day", "from_x", "from_y", "to_x", "to_y", "movers", "members_before", "sick_gut_before", "sick_chest_before", "fouling_left", "fouling_reached"],
            "moves": moves,
        });
        Self::extend(&mut section, self.roads_json());
        section
    }

    fn extend(section: &mut Value, more: Value) {
        if let (Value::Object(section), Value::Object(more)) = (section, more) {
            section.extend(more);
        }
    }

    /// The roads of D68: the catches by road, the breaths, the episodes a
    /// person, the gauges of the sick and the healthy at dawn.
    fn roads_json(&self) -> Value {
        let caught_by: Vec<Value> = self
            .caught
            .iter()
            .map(|(&(a, r), &n)| json!({ "ailment": name(a), "route": route_name(r), "caught": n }))
            .collect();
        let breaths: Vec<Value> = self
            .breaths
            .iter()
            .map(|b| {
                json!([
                    b.day,
                    b.body.0,
                    BANDS[b.band].1,
                    b.source.from.0,
                    b.source.nights,
                    b.source.hours,
                    b.source.tiles,
                    b.one_home
                ])
            })
            .collect();
        let mut per_person: BTreeMap<u32, u32> = BTreeMap::new();
        for &n in self.per_body.values() {
            *per_person.entry(n).or_default() += 1;
        }
        let per_person: Vec<Value> = per_person.iter().map(|(n, b)| json!([n, b])).collect();
        let mean = |g: &Gauges, of: u64| {
            (of * 100)
                .checked_div(g.n)
                .map_or(Value::Null, |m| json!(m))
        };
        let gauges: Vec<Value> = ["healthy", "gut", "chest"]
            .iter()
            .zip(&self.gauges)
            .map(|(who, g)| {
                json!({
                    "who": who,
                    "body_dawns": g.n,
                    "thirst_hundredths": mean(g, g.thirst),
                    "fatigue_hundredths": mean(g, g.fatigue),
                })
            })
            .collect();
        let walks: Vec<Value> = ["healthy", "sick"]
            .iter()
            .zip(&self.walks)
            .map(|(who, w)| json!({ "who": who, "body_days": w.0, "walking_ticks": w.1, "walked_kj": w.2 / 1000 }))
            .collect();
        json!({
            "walks_grown": walks,
            "dried_healed": self.dried.0,
            "dried_died": self.dried.1,
            "caught_by": caught_by,
            "breaths_columns": ["day", "body", "age", "from", "nights", "hours", "tiles", "one_home"],
            "breaths": breaths,
            "episodes_per_person": per_person,
            "gauges_at_dawn": gauges,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_read_the_age_in_years() {
        assert_eq!(BANDS[band(0)].1, "0-1");
        assert_eq!(BANDS[band(1_999)].1, "0-1");
        assert_eq!(BANDS[band(2_000)].1, "2-4");
        assert_eq!(BANDS[band(14_999)].1, "5-14");
        assert_eq!(BANDS[band(39_500)].1, "15-39");
        assert_eq!(BANDS[band(59_999)].1, "40-59");
        assert_eq!(BANDS[band(80_000)].1, "60+");
    }

    #[test]
    fn off_it_says_so_alone() {
        let probe = IllnessProbe::default();
        assert_eq!(probe.json(), json!({ "on": false }));
    }
}
