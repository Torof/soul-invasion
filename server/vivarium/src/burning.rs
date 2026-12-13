//! Fire in the world, measured (D62, 2 December 2026): the JSON's
//! `burning` block (`docs/10`). The lightning fires by cycle, season and
//! biome, how long each flamed and then smouldered, the ground it burnt
//! and the crops on it, and whether bodies happened to be near one: who
//! saw a fire, who stood in its light at night, whom it warmed, who
//! carried a burning thing. Then what bodies did with it (piece 2, the
//! fire lived): the burns, the things laid on others and what caught, and
//! the fires hands kept beyond their natural death.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::fire::FireAct;
use sim::burning::{Cause, FireLog, FireRecord};
use sim::time::Season;

/// What bodies did for their fire (block 2, lot L3), read from the
/// brain's news: the layings, the branches taken for it, the detours to a
/// place of wood, the wood brought home; and the nights each woke of the
/// cold, by journée, to set against the nights a fire warmed it.
#[derive(Debug, Clone, Default)]
pub struct Hearth {
    /// By act: lay, take, to wood, brought.
    pub acts: [u32; 4],
    /// Who woke of the cold in the night, and the journée of that night.
    pub woke_cold: BTreeSet<(BodyId, u64)>,
    /// The embers set out for (block 2, lot L4): who, when, at its own
    /// fire's tile or not, the fire it burns for, the tiles to carry it.
    pub embers: Vec<(BodyId, u64, bool, u32, u32)>,
    /// The branches brought home: who, when, grams, tiles carried.
    pub brought: Vec<(BodyId, u64, u32, u32)>,
    /// The relays: who, when.
    pub relays: Vec<(BodyId, u64)>,
    /// The fires relit: who, when, the tiles carried.
    pub relit: Vec<(BodyId, u64, u32)>,
    /// The errands broken off and dropped: who, when.
    pub dropped: Vec<(BodyId, u64)>,
    /// The tiles a lying thing burns on at each dawn: journée, count.
    pub dawns: Vec<(u64, usize)>,
}

impl Hearth {
    /// Counts `act` of `body` at tick `at`.
    pub fn act(&mut self, body: BodyId, act: FireAct, at: u64) {
        let i = match act {
            FireAct::Lay => 0,
            FireAct::Take => 1,
            FireAct::ToWood => 2,
            FireAct::Brought { grams, tiles } => {
                self.brought.push((body, at, grams, tiles));
                3
            }
            FireAct::Ember { own, fire, tiles } => {
                self.embers.push((body, at, own, fire, tiles));
                return;
            }
            FireAct::Relay => {
                self.relays.push((body, at));
                return;
            }
            FireAct::Relit { tiles } => {
                self.relit.push((body, at, tiles));
                return;
            }
            FireAct::Dropped => {
                self.dropped.push((body, at));
                return;
            }
        };
        self.acts[i] += 1;
    }
}

/// The fire's name of `cause`.
fn cause_key(cause: Cause) -> &'static str {
    match cause {
        Cause::Lightning => "lightning",
        Cause::Set => "set",
        Cause::Kit => "kit",
    }
}

/// A season's key.
fn season_key(season: Season) -> &'static str {
    match season {
        Season::Spring => "spring",
        Season::Summer => "summer",
        Season::Autumn => "autumn",
        Season::Winter => "winter",
    }
}

/// The minutes fire `f` burnt beyond its natural death, by what hands
/// made catch: from the tick nothing else of it burnt to its end (`end`
/// when it still burns).
fn kept(f: &FireRecord, per_day: u64, end: u64) -> u64 {
    match f.wild_out_tick {
        Some(wild) if f.fed > 0 => {
            f.out_tick.unwrap_or(end).saturating_sub(wild) * 1440 / per_day.max(1)
        }
        _ => 0,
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
#[allow(clippy::too_many_lines, reason = "one key of the block a line")]
pub fn json(
    log: Option<&FireLog>,
    (meals, hearth): (&[(BodyId, u64, u32)], &Hearth),
    per_day: u64,
    days: u64,
    days_per_cycle: u64,
) -> Value {
    let Some(log) = log else {
        return json!({"on": false});
    };
    let minutes = |ticks: u64| ticks * 1440 / per_day.max(1);
    let end = days * per_day;
    let kept = |f: &FireRecord| kept(f, per_day, end);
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
            .or_insert(json!({"fires": 0, "tiles": 0, "strikes": 0}));
        entry["fires"] = json!(entry["fires"].as_u64().unwrap_or(0) + 1);
        entry["tiles"] = json!(entry["tiles"].as_u64().unwrap_or(0) + u64::from(f.tiles));
        list.push(json!({
            "id": f.id,
            "cause": cause_key(f.cause),
            "day": f.lit_tick / per_day.max(1) + 1,
            "lit_tick": f.lit_tick,
            "out_tick": f.out_tick,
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
            "roasted_g": f.roasted_g,
            "animals": f.animals,
            "flared": f.flared,
            "seen_by": f.seen_by.len(),
            "fed": f.fed,
            "fed_by": f.fed_by.iter().map(|b| b.0).collect::<Vec<_>>(),
            "kept_minutes": kept(f),
        }));
    }
    for (biome, strikes) in &log.strikes {
        let entry = by_biome
            .entry(biome.clone())
            .or_insert(json!({"fires": 0, "tiles": 0, "strikes": 0}));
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
        "at_hand": {"body_days": log.at_hand.len(), "bodies": distinct(&log.at_hand), "minutes": log.at_hand_minutes},
        "warmth_minutes_permille": log.warmth_minutes_permille,
        "brands": {
            "things": log.brands.len(),
            "bodies": log.brands.values().collect::<std::collections::BTreeSet<_>>().len(),
        },
        "list": list,
        "per_day": per_day,
        "hearth": {
            "lay": hearth.acts[0],
            "take": hearth.acts[1],
            "to_wood": hearth.acts[2],
            "brought": hearth.acts[3],
            "warmed_nights": log.warmed_nights.iter().map(|(b, d)| [u64::from(b.0), *d]).collect::<Vec<_>>(),
            "woke_cold": hearth.woke_cold.iter().map(|(b, d)| [u64::from(b.0), *d]).collect::<Vec<_>>(),
            "embers": hearth.embers.iter().map(|(b, t, own, f, n)| json!({"body": b.0, "tick": t, "own": own, "fire": f, "tiles": n})).collect::<Vec<_>>(),
            "brought_list": hearth.brought.iter().map(|(b, t, g, n)| [u64::from(b.0), *t, u64::from(*g), u64::from(*n)]).collect::<Vec<_>>(),
            "relays": hearth.relays.iter().map(|(b, t)| [u64::from(b.0), *t]).collect::<Vec<_>>(),
            "dropped": hearth.dropped.iter().map(|(b, t)| [u64::from(b.0), *t]).collect::<Vec<_>>(),
            "relit": hearth.relit.iter().map(|(b, t, n)| [u64::from(b.0), *t, u64::from(*n)]).collect::<Vec<_>>(),
            "alive_at_dawn": hearth.dawns.iter().map(|(d, n)| [*d, *n as u64]).collect::<Vec<_>>(),
        },
        "hands": hands(log, &kept),
        "feeds": feeds(log, meals),
    })
}

/// What bodies did with fire (2 December 2026): the burns, the things
/// laid on others and what caught, the fires fed by hands and the minutes
/// they burnt beyond their natural death (`kept`, a fire's).
fn hands(log: &FireLog, kept: &dyn Fn(&FireRecord) -> u64) -> Value {
    json!({
    "burns": {
        "count": log.burns.len(),
        "bodies": log.burns.iter().map(|b| b.body).collect::<std::collections::BTreeSet<_>>().len(),
        "flames": log.burns.iter().filter(|b| b.flames).count(),
        "held": log.burns.iter().filter(|b| b.held).count(),
        "asleep": log.burns.iter().filter(|b| b.asleep).count(),
        "dead": log.burnt_dead.len(),
        // Lot D1: by the depth of its deepest wound (0 none, 1 the
        // shallowest of `pain.burns`), and the gauge's highest.
        "by_depth": (0..=3u8).map(|d| log.burns.iter().filter(|b| b.depth == d).count()).collect::<Vec<_>>(),
        "pain_most": log.burns.iter().map(|b| b.pain).max().unwrap_or(0),
        "list": log.burns.iter().map(|b| json!({
            "body": b.body.0, "day": b.day, "flames": b.flames, "held": b.held, "asleep": b.asleep,
            "depth": b.depth, "peak": b.peak, "pain": b.pain,
            "tick": b.at.0, "x": b.at.1.x, "y": b.at.1.y,
        })).collect::<Vec<_>>(),
    },
    "lays": {
        "count": log.lays.len(),
        "bodies": log.lays.iter().map(|l| l.body).collect::<std::collections::BTreeSet<_>>().len(),
        "on_fire": log.lays.iter().filter(|l| l.on_fire).count(),
        "caught": log.lays.iter().filter(|l| l.caught.is_some()).count(),
        "against_trees": log.lays.iter().filter(|l| l.tree).count(),
        "against_burning_trees": log.lays.iter().filter(|l| l.tree && l.on_fire).count(),
        "caught_from_trees": log.lays.iter().filter(|l| l.tree && l.caught.is_some()).count(),
        "list": log.lays.iter().filter(|l| l.on_fire).map(|l| json!({
            "body": l.body.0, "day": l.day, "caught": l.caught, "tree": l.tree,
        })).collect::<Vec<_>>(),
    },
    "breaks": {
        "count": log.breaks.len(),
        "bodies": log.breaks.iter().map(|b| b.body).collect::<std::collections::BTreeSet<_>>().len(),
        "on_fire": log.breaks.iter().filter(|b| b.on_fire).count(),
        "brands": log.breaks.iter().filter(|b| b.gave).count(),
        "list": log.breaks.iter().filter(|b| b.on_fire).map(|b| json!({
            "body": b.body.0, "day": b.day, "gave": b.gave,
        })).collect::<Vec<_>>(),
    },
    "fed_fires": log.fires.iter().filter(|f| f.fed > 0).count(),
    "kept_fires": log.fires.iter().filter(|f| kept(f) > 0).count(),
    "kept_minutes": {
        "sum": log.fires.iter().map(kept).sum::<u64>(),
        "most": log.fires.iter().map(kept).max().unwrap_or(0),
    },
    })
}

/// What burns left to eat and who ate it (piece 3 of fire, 2 December
/// 2026): the roasted seeds and nuts and the small animals killed, and
/// the meals of them, the bodies drawn to eat there.
fn feeds(log: &FireLog, meals: &[(BodyId, u64, u32)]) -> Value {
    let eaters: std::collections::BTreeSet<BodyId> = meals.iter().map(|m| m.0).collect();
    json!({
        "roasted_g": log.fires.iter().map(|f| f.roasted_g).sum::<u64>(),
        "animals": log.fires.iter().map(|f| f.animals).sum::<u32>(),
        "things": log.left_food.len(),
        "meals": meals.len(),
        "eaten_g": meals.iter().map(|m| u64::from(m.2)).sum::<u64>(),
        "eaters": eaters.len(),
        "eater_days": meals.iter().map(|m| (m.0, m.1)).collect::<std::collections::BTreeSet<_>>().len(),
    })
}
