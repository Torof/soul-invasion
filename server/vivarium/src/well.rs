//! The well, lot 1 (9 December 2026; the project lead, 8 December: « prendre
//! des métriques… réfléchir au fonctionnement actuel »): what was not
//! counted, counted at each season's end with `--count-well`
//! ([`sim::brain::counted`]). The brains' layer by chunk in bytes part by
//! part, the bearers' lists the brains hold alone, the chunks the minds read
//! in the season, the maps' bytes, and how often a mind judges a place again
//! on the same inputs. It changes nothing in the run: without the flag
//! nothing is noted and the report has no `well`.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::World;
use sim::brain::{Brains, counted};

/// One count taken at a season's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// The journées elapsed by then.
    pub day: u64,
    /// The bodies alive.
    pub alive: u64,
    /// Each figure, by name ([`Brains::well_count`]).
    pub figures: BTreeMap<String, u64>,
}

/// The counts of a run, in order; none when the well is not counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WellProbe {
    /// Whether the run counts the well.
    pub on: bool,
    /// Each count taken, the first season's end first.
    pub taken: Vec<Taken>,
}

impl WellProbe {
    /// A probe counting the well if `on`: the noting turned on or off on
    /// this thread, the first season counted.
    #[must_use]
    pub fn new(on: bool) -> Self {
        counted::count(on);
        Self {
            on,
            taken: Vec::new(),
        }
    }

    /// The season `season` (from 1) ended at journée `day`: counted, and
    /// the next season's reads noted from now on. The world's picks are
    /// counted with the brains' layer: what the world keeps of what men
    /// picked (the world by level of detail, lot 2, 9 December 2026).
    pub fn season_ended(
        &mut self,
        (world, brains): (&World, &Brains),
        (day, alive): (u64, u64),
        season: u32,
    ) {
        if !self.on {
            return;
        }
        let mut figures = brains.well_count();
        let (picks, bytes) = world.picks_held();
        figures.insert("world/picks".to_owned(), picks);
        figures.insert("bytes/world/picks".to_owned(), bytes);
        self.taken.push(Taken {
            day,
            alive,
            figures,
        });
        counted::season(season + 1);
    }

    /// The `well` block: each count with its journée and the bodies alive.
    #[must_use]
    pub fn json(&self) -> Value {
        Value::Array(
            self.taken
                .iter()
                .map(|t| json!({"day": t.day, "alive": t.alive, "figures": t.figures}))
                .collect(),
        )
    }
}
