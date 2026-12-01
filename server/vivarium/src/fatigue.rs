//! Fatigue, measured (D61; the project lead, 30 November 2026: "la
//! fatigue monte avec l'effort et redescend avec le repos"; 1 December
//! 2026: two fatigues, productivity rising with rest, one effort driving
//! the energy, the thirst and the tiredness). The JSON's `fatigue` block:
//! the grown bodies' need for sleep, short and deep fatigue and
//! productivity in the morning, at noon and at nightfall; the collapses;
//! the trip choices with what the frame weighed; the pauses; the day's
//! effort (walking, gathering, what it burnt and its thirst); and, by
//! periods of 16 journées, the lived ways and the gathering trips. One
//! tool for every run of the gain, cost and risk frame.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::{Brains, News, TripChoice, Way};
use sim::content::Content;
use sim::{Body, BodyId, Event, World};

/// The journées of a period of the drift's measures.
const PERIOD_DAYS: u64 = 16;

/// A trip set off for little: an hour of the best plant it saw there
/// gave less than this, in kilojoules (a tenth of a grown day's need).
const LITTLE_KJ_PER_HOUR: u64 = 1_000;

/// Whether `body` is grown and alive.
fn grown(world: &World, content: &Content, body: &Body) -> bool {
    body.condition().vitality.points() > 0
        && world.age_milli(body) >= 16_000
        && !world.is_infant(body, content)
}

/// The gauges summed at one moment of the day over the grown bodies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Gauges {
    /// The grown bodies counted.
    bodies: u64,
    /// Their need for sleep, summed.
    sleep: u64,
    /// Their short fatigue, summed.
    short: u64,
    /// Their deep fatigue, summed.
    deep: u64,
    /// Their productivity from tiredness alone, in per cent, summed.
    productivity: u64,
    /// Those under 80 per cent of it: worn.
    worn: u64,
}

impl Gauges {
    fn add(&mut self, world: &World, content: &Content) {
        for b in world.bodies() {
            if !grown(world, content, b) {
                continue;
            }
            let c = b.condition();
            self.bodies += 1;
            self.sleep += u64::from(c.fatigue.points());
            self.short += u64::from(c.tiredness.points());
            self.deep += u64::from(c.weariness.points());
            let percent = content
                .needs
                .tiredness
                .as_ref()
                .map_or(100, |t| t.percent(c.spent()));
            self.productivity += u64::from(percent);
            self.worn += u64::from(percent < 80);
        }
    }

    fn json(&self) -> Value {
        let mean = |n: u64| {
            (n * 10)
                .checked_div(self.bodies)
                .map_or(Value::Null, |v| json!(v))
        };
        json!({
            "bodies": self.bodies,
            "sleep_x10": mean(self.sleep),
            "tired_x10": mean(self.short),
            "deep_x10": mean(self.deep),
            "productivity_x10": mean(self.productivity),
            "worn_permille": (self.worn * 1000).checked_div(self.bodies),
        })
    }
}

/// The trip choices of one kind: how many, and the balance and fatigue
/// felt the frame weighed them with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Choices {
    count: u64,
    balance: i64,
    felt: u64,
}

/// The grown bodies' days of effort, summed at each nightfall.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Days {
    /// The grown bodies' days counted.
    grown: u64,
    walking: u64,
    slowed: u64,
    walk_pace: u64,
    gathering: u64,
    gather_pace: u64,
    gathered_g: u64,
    hands: u64,
    idle: u64,
    burnt_j: u64,
    walked_j: u64,
    /// Thirst's rise toiling and idle, in millionths of a point.
    thirst: (u64, u64),
    toil: u64,
}

/// One period of 16 journées: the ways in force and the gathering trips.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Period {
    /// The grown bodies' days, counted at nightfall.
    days: u64,
    /// The ways looked at, once at the period's first noon: how many
    /// bodies, by `worth_half_minutes`, and holding the sleep-out way.
    looked: u64,
    worth_half: BTreeMap<u64, u64>,
    sleep_out: u64,
    /// Gatherings begun by grown bodies, and their tiles from home summed.
    gathers: u64,
    gather_tiles: u64,
    /// Each body's nearest gathering to its home in the period, in tiles.
    nearest: BTreeMap<BodyId, u64>,
    /// Trips set off to gather: how many, their tiles summed, and those
    /// set off for little.
    set_offs: u64,
    set_off_tiles: u64,
    little: u64,
    /// Trials judged, by way: kept and given back; copies, by way.
    tried: BTreeMap<&'static str, (u64, u64)>,
    copied: BTreeMap<&'static str, u64>,
}

fn way_name(way: Way) -> &'static str {
    match way {
        Way::WorthHalfMinutes => "worth_half_minutes",
        Way::SleepOut => "sleep_out",
        Way::StockKj => "stock_kj",
        Way::Home => "home",
        Way::Hands => "hands",
    }
}

/// The fatigue probe ([`crate::Report::fatigue`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FatigueProbe {
    morning: Gauges,
    noon: Gauges,
    dusk: Gauges,
    /// Bodies collapsed asleep of fatigue: the need for sleep full.
    collapses: u64,
    /// Those lying collapsed, until their need for sleep falls.
    down: BTreeSet<BodyId>,
    /// The trip choices by kind: home, stay, on.
    choices: [Choices; 3],
    /// The rests chosen (D61), near home (within the fire's reach of it)
    /// and away: how many, their minutes meant summed; and of them, those
    /// sat from gathering.
    rests: [(u64, u64); 2],
    rests_gathering: u64,
    /// The rests got up from, by the minutes sat: under 10, 10 to 60,
    /// over 60; and the minutes sat summed.
    stood: [u64; 3],
    stood_minutes: u64,
    /// The grown bodies' days of effort.
    days: Days,
    /// The periods of 16 journées.
    periods: Vec<Period>,
    /// The grown bodies asleep, since which tick (D34, amended 1 December
    /// 2026: the law of sleep, the same by day and by night).
    asleep_since: BTreeMap<BodyId, u64>,
    /// Their sleeps ended, begun by day and by night: how many, their
    /// minutes summed, and by the hour after dawn they began.
    sleeps: [(u64, u64, [u64; 24]); 2],
    /// The day whose noon last looked at the ways.
    day: u64,
}

impl FatigueProbe {
    fn period(&mut self, day: u64) -> &mut Period {
        let at = usize::try_from(day.saturating_sub(1) / PERIOD_DAYS).unwrap_or(0);
        if self.periods.len() <= at {
            self.periods.resize(at + 1, Period::default());
        }
        &mut self.periods[at]
    }

    /// A body's sleep begun or ended: by day (begun before nightfall) or
    /// by night, its length and the hour after dawn it began.
    fn sleep_turn(&mut self, world: &World, content: &Content, id: BodyId, asleep: bool) {
        let now = world.tick().0;
        if asleep {
            if !self.asleep_since.contains_key(&id)
                && world.body(id).is_some_and(|b| grown(world, content, b))
            {
                self.asleep_since.insert(id, now);
            }
        } else if let Some(since) = self.asleep_since.remove(&id) {
            let per_day = world.calendar().ticks_per_day();
            let of_day = since % per_day;
            let night_from = u64::from(content.needs.night_from_percent.get(world.time().season))
                * per_day
                / 100;
            let by = usize::from(of_day >= night_from);
            let minutes = (now - since) * 1_440 / per_day;
            let hour = usize::try_from(of_day * 24 / per_day).unwrap_or(0).min(23);
            let s = &mut self.sleeps[by];
            s.0 += 1;
            s.1 += minutes;
            s.2[hour] += 1;
        }
    }

    /// A tick's events: the collapses, the gatherings begun, and the
    /// gauges and the day's effort at nightfall.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let day = world.time().day;
        for event in events {
            match event {
                Event::ConditionChanged { body, summary } => {
                    let (fatigue, asleep) = (summary.4, summary.5);
                    self.sleep_turn(world, content, *body, asleep);
                    if asleep && fatigue >= 100 {
                        if self.down.insert(*body) {
                            self.collapses += 1;
                        }
                    } else if fatigue < 100 {
                        self.down.remove(body);
                    }
                }
                Event::WorkStarted { body, .. } => {
                    let (Some(b), Some(mind)) = (world.body(*body), brains.mind(*body)) else {
                        continue;
                    };
                    if !grown(world, content, b) {
                        continue;
                    }
                    let (here, home) = (b.pos(), mind.home());
                    let tiles = (i64::from(here.x) - i64::from(home.x))
                        .unsigned_abs()
                        .max((i64::from(here.y) - i64::from(home.y)).unsigned_abs());
                    let p = self.period(day);
                    p.gathers += 1;
                    p.gather_tiles += tiles;
                    let near = p.nearest.entry(*body).or_insert(tiles);
                    *near = (*near).min(tiles);
                }
                Event::NightFell { .. } => self.dusk.add(world, content),
                _ => {}
            }
        }
        // The day's effort, read at its last tick: the night's rest burnt
        // and drunk too.
        let per_day = world.calendar().ticks_per_day();
        if (world.tick().0 + 1).is_multiple_of(per_day) {
            let mut counted = 0;
            for b in world.bodies() {
                if !grown(world, content, b) {
                    continue;
                }
                counted += 1;
                let e = world.effort_today(b.id());
                let d = &mut self.days;
                d.grown += 1;
                d.walking += u64::from(e.walking);
                d.slowed += u64::from(e.slowed);
                d.walk_pace += e.walk_pace;
                d.gathering += u64::from(e.gathering);
                d.gather_pace += e.gather_pace;
                d.gathered_g += e.gathered_g;
                d.hands += u64::from(e.hands);
                d.idle += u64::from(e.idle);
                d.burnt_j += e.burnt_j;
                d.walked_j += e.walked_j;
                d.thirst.0 += e.thirst.0;
                d.thirst.1 += e.thirst.1;
                d.toil += u64::from(e.ticks);
            }
            self.period(day).days += counted;
        }
    }

    /// The gauges in the morning.
    pub fn morning(&mut self, world: &World, content: &Content) {
        self.morning.add(world, content);
    }

    /// The gauges at noon, and the ways in force at a period's first.
    pub fn noon(&mut self, world: &World, brains: &Brains, content: &Content) {
        self.noon.add(world, content);
        let day = world.time().day;
        if day == self.day || !day.saturating_sub(1).is_multiple_of(PERIOD_DAYS) {
            return;
        }
        self.day = day;
        let (mut looked, mut sleep_out) = (0, 0);
        let mut worth_half = BTreeMap::new();
        for b in world.bodies() {
            let Some(mind) = brains.mind(b.id()) else {
                continue;
            };
            if !grown(world, content, b) {
                continue;
            }
            let ways = mind.ways();
            looked += 1;
            *worth_half.entry(ways.worth_half_minutes).or_default() += 1;
            sleep_out += u64::from(ways.sleep_out);
        }
        let p = self.period(day);
        (p.looked, p.worth_half, p.sleep_out) = (looked, worth_half, sleep_out);
    }

    /// The brain's news: the trip choices, the rests, the trips set off,
    /// the trials judged and the copies.
    pub fn news(&mut self, world: &World, content: &Content, news: &[News]) {
        let reach = content.needs.trials.imitate_tiles;
        let day = world.time().day;
        for n in news {
            match n {
                News::Rested {
                    minutes,
                    home_tiles,
                    gathering,
                    ..
                } => {
                    let r = &mut self.rests[usize::from(*home_tiles > reach)];
                    r.0 += 1;
                    r.1 += u64::from(*minutes);
                    self.rests_gathering += u64::from(*gathering);
                }
                News::Stood { minutes, .. } => {
                    let m = u64::from(*minutes);
                    self.stood[usize::from(m >= 10) + usize::from(m > 60)] += 1;
                    self.stood_minutes += m;
                }
                News::Turned {
                    choice,
                    balance,
                    felt,
                    ..
                } => {
                    let c = &mut self.choices[match choice {
                        TripChoice::Home => 0,
                        TripChoice::Stay => 1,
                        TripChoice::On => 2,
                    }];
                    c.count += 1;
                    c.balance += balance;
                    c.felt += u64::from(*felt);
                }
                News::SetOff {
                    body,
                    tiles,
                    kj_per_hour,
                    ..
                } => {
                    if world.body(*body).is_some_and(|b| grown(world, content, b)) {
                        let p = self.period(day);
                        p.set_offs += 1;
                        p.set_off_tiles += u64::from(*tiles);
                        p.little += u64::from(*kj_per_hour < LITTLE_KJ_PER_HOUR);
                    }
                }
                News::Tried { way, kept, .. } => {
                    let t = self.period(day).tried.entry(way_name(*way)).or_default();
                    if *kept {
                        t.0 += 1;
                    } else {
                        t.1 += 1;
                    }
                }
                News::Copied { way, .. } => {
                    *self.period(day).copied.entry(way_name(*way)).or_default() += 1;
                }
                _ => {}
            }
        }
    }

    /// The JSON's `fatigue` block.
    pub fn json(&self) -> Value {
        let choice = |c: &Choices| {
            let n = i64::try_from(c.count).unwrap_or(i64::MAX);
            json!({
                "count": c.count,
                "balance_mean": c.balance.checked_div(n),
                "felt_mean": c.felt.checked_div(c.count),
            })
        };
        let d = &self.days;
        let periods: Vec<Value> = self
            .periods
            .iter()
            .zip((1..).step_by(16))
            .map(|(p, from_day): (&Period, u64)| {
                let nearest: u64 = p.nearest.values().sum();
                let by = |m: &BTreeMap<&'static str, (u64, u64)>| {
                    m.iter()
                        .map(|(k, v)| ((*k).to_owned(), json!({"kept": v.0, "back": v.1})))
                        .collect::<serde_json::Map<_, _>>()
                };
                json!({
                    "from_day": from_day,
                    "grown_days": p.days,
                    "looked": p.looked,
                    "worth_half_minutes": p.worth_half.iter()
                        .map(|(k, v)| (k.to_string(), json!(v)))
                        .collect::<serde_json::Map<_, _>>(),
                    "sleep_out": p.sleep_out,
                    "gathers": p.gathers,
                    "gather_tiles_mean": p.gather_tiles.checked_div(p.gathers),
                    "nearest_tiles_mean": nearest.checked_div(p.nearest.len() as u64),
                    "set_offs": p.set_offs,
                    "set_off_tiles_mean": p.set_off_tiles.checked_div(p.set_offs),
                    "little": p.little,
                    "tried": by(&p.tried),
                    "copied": p.copied.iter()
                        .map(|(k, v)| ((*k).to_owned(), json!(v)))
                        .collect::<serde_json::Map<_, _>>(),
                })
            })
            .collect();
        json!({
            "morning": self.morning.json(),
            "noon": self.noon.json(),
            "dusk": self.dusk.json(),
            "collapses": self.collapses,
            "sleeps": {
                "by_day": self.sleeps[0].0,
                "by_day_minutes_mean": self.sleeps[0].1.checked_div(self.sleeps[0].0),
                "by_day_from_dawn_hour": self.sleeps[0].2.to_vec(),
                "by_night": self.sleeps[1].0,
                "by_night_minutes_mean": self.sleeps[1].1.checked_div(self.sleeps[1].0),
                "by_night_from_dawn_hour": self.sleeps[1].2.to_vec(),
            },
            "rests": {
                "near_home": self.rests[0].0,
                "near_home_minutes_mean": self.rests[0].1.checked_div(self.rests[0].0),
                "away": self.rests[1].0,
                "away_minutes_mean": self.rests[1].1.checked_div(self.rests[1].0),
                "from_gathering": self.rests_gathering,
                "stood_under_10": self.stood[0],
                "stood_10_to_60": self.stood[1],
                "stood_over_60": self.stood[2],
                "stood_minutes": self.stood_minutes,
            },
            "walked_ticks": d.walking,
            "walked_slowed_permille": (d.slowed * 1000).checked_div(d.walking),
            "effort": {
                "grown_days": d.grown,
                "walking_ticks": d.walking,
                "walk_pace_x10": (d.walk_pace * 10).checked_div(d.walking),
                "gathering_ticks": d.gathering,
                "gather_pace_x10": (d.gather_pace * 10).checked_div(d.gathering),
                "gathered_g": d.gathered_g,
                "hands_ticks": d.hands,
                "idle_ticks": d.idle,
                "toil_ticks": d.toil,
                "burnt_kj": d.burnt_j / 1000,
                "walked_kj": d.walked_j / 1000,
                "thirst_toil_upt": d.thirst.0,
                "thirst_idle_upt": d.thirst.1,
            },
            "turns": {
                "home": choice(&self.choices[0]),
                "stay": choice(&self.choices[1]),
                "on": choice(&self.choices[2]),
            },
            "periods": periods,
        })
    }
}
