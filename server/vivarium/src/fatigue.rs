//! Fatigue, measured (D61; the project lead, 30 November 2026: "la
//! fatigue monte avec l'effort et redescend avec le repos"). The JSON's
//! `fatigue` block: the grown bodies' need for sleep and tiredness at noon
//! and at nightfall, the collapses, and the trip choices with what the
//! frame weighed. One tool for every run of the gain, cost and risk frame.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use sim::brain::{News, TripChoice};
use sim::content::Content;
use sim::{BodyId, Event, World};

/// The gauges summed at one moment of the day over the grown bodies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Gauges {
    /// The grown bodies counted.
    bodies: u64,
    /// Their need for sleep, summed.
    sleep: u64,
    /// Their tiredness, summed.
    tired: u64,
    /// Those at 80 points of tiredness or more.
    worn: u64,
}

impl Gauges {
    fn add(&mut self, world: &World, content: &Content) {
        for b in world.bodies() {
            let c = b.condition();
            if c.vitality.points() == 0
                || world.age_milli(b) < 16_000
                || world.is_infant(b, content)
            {
                continue;
            }
            self.bodies += 1;
            self.sleep += u64::from(c.fatigue.points());
            let tired = c.tiredness.points();
            self.tired += u64::from(tired);
            self.worn += u64::from(tired >= 80);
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
            "tired_x10": mean(self.tired),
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

/// The fatigue probe ([`crate::Report::fatigue`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FatigueProbe {
    noon: Gauges,
    dusk: Gauges,
    /// Bodies collapsed asleep of fatigue: the need for sleep full.
    collapses: u64,
    /// Those lying collapsed, until their need for sleep falls.
    down: BTreeSet<BodyId>,
    /// The trip choices by kind: home, stay, on.
    choices: [Choices; 3],
    /// The rests taken on a walk (D61), near home (within the fire's
    /// reach of it) and away: how many, their minutes summed.
    rests: [(u64, u64); 2],
    /// The grown bodies' ticks walked over the days, and of them slowed by
    /// tiredness, counted at each nightfall.
    walked: (u64, u64),
}

impl FatigueProbe {
    /// A tick's events: the collapses, and the gauges at nightfall.
    pub fn tick(&mut self, (world, content): (&World, &Content), events: &[Event]) {
        for event in events {
            match event {
                Event::ConditionChanged { body, summary } => {
                    let (fatigue, asleep) = (summary.4, summary.5);
                    if asleep && fatigue >= 100 {
                        if self.down.insert(*body) {
                            self.collapses += 1;
                        }
                    } else if fatigue < 100 {
                        self.down.remove(body);
                    }
                }
                Event::NightFell { .. } => {
                    self.dusk.add(world, content);
                    for b in world.bodies() {
                        if world.age_milli(b) >= 16_000 && !world.is_infant(b, content) {
                            let e = world.effort_today(b.id());
                            self.walked.0 += u64::from(e.walking);
                            self.walked.1 += u64::from(e.slowed);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The gauges at noon.
    pub fn noon(&mut self, world: &World, content: &Content) {
        self.noon.add(world, content);
    }

    /// The brain's news: the trip choices and the rests.
    pub fn news(&mut self, content: &Content, news: &[News]) {
        let reach = content.needs.trials.imitate_tiles;
        for n in news {
            if let News::Rested {
                minutes,
                home_tiles,
                ..
            } = n
            {
                let r = &mut self.rests[usize::from(*home_tiles > reach)];
                r.0 += 1;
                r.1 += u64::from(*minutes);
            }
            if let News::Turned {
                choice,
                balance,
                felt,
                ..
            } = n
            {
                let c = &mut self.choices[match choice {
                    TripChoice::Home => 0,
                    TripChoice::Stay => 1,
                    TripChoice::On => 2,
                }];
                c.count += 1;
                c.balance += balance;
                c.felt += u64::from(*felt);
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
        json!({
            "noon": self.noon.json(),
            "dusk": self.dusk.json(),
            "collapses": self.collapses,
            "rests": {
                "near_home": self.rests[0].0,
                "near_home_minutes_mean": self.rests[0].1.checked_div(self.rests[0].0),
                "away": self.rests[1].0,
                "away_minutes_mean": self.rests[1].1.checked_div(self.rests[1].0),
            },
            "walked_ticks": self.walked.0,
            "walked_slowed_permille": (self.walked.1 * 1000).checked_div(self.walked.0),
            "turns": {
                "home": choice(&self.choices[0]),
                "stay": choice(&self.choices[1]),
                "on": choice(&self.choices[2]),
            },
        })
    }
}
