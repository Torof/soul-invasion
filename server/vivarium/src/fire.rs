//! Who is at the evening fire (D55; 2 December 2026, the study of the
//! tradition: "a journal line present at the fire, by age band"). The
//! JSON's `fire_presence` block: at each dawn, each living body past
//! infancy by its age band, whether it was in its camp's circle that
//! night (the brain's own list, told by [`News::Company`]), whether it
//! lay at its camp (within the fire's reach of its home at dawn), and of
//! those at camp but out of the circle, whether it was already asleep
//! when the night fell. A measure: no rule reads it.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use sim::brain::{Brains, News};
use sim::content::Content;
use sim::{BodyId, Event, World};

/// The age bands, in years: under 8 (past infancy), 8 to 12, 12 to 16,
/// grown.
const BANDS: [&str; 4] = ["under_8", "8_12", "12_16", "grown"];

/// One age band's dawns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Band {
    /// Dawns of the living past infancy.
    dawns: u64,
    /// Of them, in its camp's circle that night.
    present: u64,
    /// Lying at its camp at dawn: within the fire's reach of its home.
    at_camp: u64,
    /// At its camp but out of the circle.
    missed: u64,
    /// Of those, already asleep when the night fell.
    missed_asleep_at_dusk: u64,
}

/// The fire presence probe ([`crate::Report::fire_presence`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirePresence {
    bands: [Band; 4],
    /// The dawns that told a night.
    nights: BTreeSet<u32>,
    /// Who was asleep when the night last fell.
    asleep_at_dusk: BTreeSet<BodyId>,
}

impl FirePresence {
    /// A tick's events: at nightfall, who is already asleep.
    pub fn tick(&mut self, world: &World, events: &[Event]) {
        if events.iter().any(|e| matches!(e, Event::NightFell { .. })) {
            self.asleep_at_dusk = world
                .bodies()
                .iter()
                .filter(|b| b.condition().asleep && b.condition().vitality.points() > 0)
                .map(sim::Body::id)
                .collect();
        }
    }

    /// The brain's news: each body's night at dawn.
    pub fn news(&mut self, world: &World, brains: &Brains, content: &Content, news: &[News]) {
        let reach = content.needs.trials.imitate_tiles;
        for n in news {
            let News::Company {
                body, day, at_fire, ..
            } = n
            else {
                continue;
            };
            let Some(b) = world.body(*body) else {
                continue;
            };
            let years = world.age_milli(b) / 1000;
            let band = &mut self.bands[match years {
                0..8 => 0,
                8..12 => 1,
                12..16 => 2,
                _ => 3,
            }];
            self.nights.insert(*day);
            band.dawns += 1;
            band.present += u64::from(*at_fire);
            let home = brains.mind(*body).map_or(b.pos(), sim::brain::Mind::home);
            let here = b.pos();
            let apart = (here.x - home.x)
                .unsigned_abs()
                .max((here.y - home.y).unsigned_abs());
            if apart <= reach {
                band.at_camp += 1;
                if !*at_fire {
                    band.missed += 1;
                    band.missed_asleep_at_dusk += u64::from(self.asleep_at_dusk.contains(body));
                }
            }
        }
    }

    /// The JSON's `fire_presence` block.
    pub fn json(&self) -> Value {
        let by_age: serde_json::Map<String, Value> = BANDS
            .iter()
            .zip(&self.bands)
            .map(|(name, b)| {
                (
                    (*name).to_owned(),
                    json!({
                        "dawns": b.dawns,
                        "present": b.present,
                        "at_camp": b.at_camp,
                        "missed": b.missed,
                        "missed_asleep_at_dusk": b.missed_asleep_at_dusk,
                    }),
                )
            })
            .collect();
        json!({
            "nights": self.nights.len(),
            "by_age": by_age,
        })
    }
}
