//! Fire in the world, measured (D62, 2 December 2026): the JSON's
//! `burning` block (`docs/10`). The lightning fires by cycle, season and
//! biome, how long each flamed and then smouldered, the ground it burnt
//! and the crops on it, and whether bodies happened to be near one: who
//! saw a fire, who stood in its light at night, whom it warmed, who
//! carried a burning thing. The brain does not use fire yet: these count
//! what the world alone did.

use serde_json::{Value, json};
use sim::burning::{Cause, FireLog};
use sim::time::Season;

/// A season's key.
fn season_key(season: Season) -> &'static str {
    match season {
        Season::Spring => "spring",
        Season::Summer => "summer",
        Season::Autumn => "autumn",
        Season::Winter => "winter",
    }
}

/// The median of `values`, 0 when none.
fn median(values: &mut [u64]) -> u64 {
    values.sort_unstable();
    values.get(values.len() / 2).copied().unwrap_or(0)
}

/// The block: `on` false and nothing else when the content has no fire.
/// `per_day` is the calendar's ticks a journée, `days` the journées run,
/// `days_per_cycle` the cycle's.
#[must_use]
pub fn json(log: Option<&FireLog>, per_day: u64, days: u64, days_per_cycle: u64) -> Value {
    let Some(log) = log else {
        return json!({"on": false});
    };
    let minutes = |ticks: u64| ticks * 1440 / per_day.max(1);
    let mut flames = Vec::new();
    let mut smoulder = Vec::new();
    let mut by_season = serde_json::Map::new();
    let mut by_biome = serde_json::Map::new();
    let mut list = Vec::new();
    let (mut tiles, mut food, mut things, mut bounded, mut flared) = (0_u64, 0_u64, 0_u64, 0, 0);
    let mut seen_fires = 0;
    for f in &log.fires {
        let flame = minutes(f.last_flame_tick - f.lit_tick);
        let glow = f.out_tick.map(|out| minutes(out - f.last_flame_tick));
        if f.out_tick.is_some() {
            flames.push(flame);
        }
        if let Some(g) = glow {
            smoulder.push(g);
        }
        tiles += u64::from(f.tiles);
        food += f.food_g;
        things += u64::from(f.things);
        bounded += u32::from(f.bounded);
        flared += u32::from(f.flared);
        seen_fires += u32::from(!f.seen_by.is_empty());
        let key = season_key(f.season);
        let n = by_season.get(key).and_then(Value::as_u64).unwrap_or(0) + 1;
        by_season.insert(key.to_owned(), json!(n));
        let entry = by_biome
            .entry(f.biome.clone())
            .or_insert(json!({"fires": 0, "tiles": 0}));
        entry["fires"] = json!(entry["fires"].as_u64().unwrap_or(0) + 1);
        entry["tiles"] = json!(entry["tiles"].as_u64().unwrap_or(0) + u64::from(f.tiles));
        list.push(json!({
            "id": f.id,
            "cause": match f.cause { Cause::Lightning => "lightning", Cause::Set => "set" },
            "day": f.lit_tick / per_day.max(1) + 1,
            "at": [f.at.x, f.at.y],
            "biome": f.biome,
            "tree": f.tree,
            "season": season_key(f.season),
            "cycle": f.cycle,
            "flame_minutes": flame,
            "smoulder_minutes": glow,
            "tiles": f.tiles,
            "bounded": f.bounded,
            "things": f.things,
            "food_g": f.food_g,
            "flared": f.flared,
            "seen_by": f.seen_by.len(),
        }));
    }
    for (biome, strikes) in &log.strikes {
        let entry = by_biome
            .entry(biome.clone())
            .or_insert(json!({"fires": 0, "tiles": 0}));
        entry["strikes"] = json!(strikes);
    }
    let fires = log.fires.len();
    let distinct = |set: &std::collections::BTreeSet<(sim::BodyId, u64)>| {
        set.iter()
            .map(|(b, _)| *b)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    json!({
        "on": true,
        "fires": fires,
        "per_cycle_milli": u64::try_from(fires).unwrap_or(u64::MAX) * days_per_cycle * 1000 / days.max(1),
        "struck_nothing": log.struck_nothing,
        "by_season": by_season,
        "by_biome": by_biome,
        "flame_minutes": {"median": median(&mut flames), "most": flames.iter().max().copied().unwrap_or(0)},
        "smoulder_minutes": {"median": median(&mut smoulder), "most": smoulder.iter().max().copied().unwrap_or(0)},
        "tiles": tiles,
        "bounded": bounded,
        "food_g": food,
        "things": things,
        "flared": flared,
        "fires_seen": seen_fires,
        "seen": {"body_days": log.seen.len(), "bodies": distinct(&log.seen)},
        "lit_nights": {"body_nights": log.lit_nights.len(), "bodies": distinct(&log.lit_nights)},
        "warm_nights": {"body_nights": log.warm_nights.len(), "bodies": distinct(&log.warm_nights)},
        "warmth_minutes_permille": log.warmth_minutes_permille,
        "brands": {
            "things": log.brands.len(),
            "bodies": log.brands.values().collect::<std::collections::BTreeSet<_>>().len(),
        },
        "list": list,
    })
}
