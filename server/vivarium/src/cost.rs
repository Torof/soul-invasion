//! What a run cost, part by part (the light brain's step 0, 5 December
//! 2026): the one measuring tool of the light brain's lots. The brain's
//! thoughts by what woke them and by the thinker's age, per
//! person-journée, and the wall time of the brain's parts, the world's
//! step and its walks' searches, and the vivarium's own probes. Written
//! in the report's timing (`meta.timing.brain`, `docs/10-vivarium-data.md`)
//! and told in one line at the end of a run. It changes nothing in the
//! run: the counts are read, the times taken around the calls.

use serde_json::{Value, json};
use sim::World;
use sim::brain::{AGES, BeliefHolder, Cost, DONE, NEWS, NEWS_KINDS, PIECES, ShadowKind, Wake};

/// The run's cost, gathered tick by tick.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostProbe {
    /// The living by age group ([`AGES`]), summed at each journée's
    /// first tick: person-journées.
    pub person_days: [u64; 4],
    /// The brain's own count and times, read at the end.
    pub brain: Cost,
    /// The world's steps, in nanoseconds.
    pub step_ns: u64,
    /// Of which its walks' searches.
    pub path_ns: u64,
    /// The brain's turns, in nanoseconds.
    pub think_ns: u64,
    /// The whole loop over the ticks, in nanoseconds.
    pub loop_ns: u64,
}

impl CostProbe {
    /// A journée starts: its living counted by age.
    pub fn day(&mut self, world: &World) {
        let living = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0);
        for body in living {
            self.person_days[sim::brain::age_group(world.age_milli(body))] += 1;
        }
    }

    /// Person-journées over the run, all ages.
    #[must_use]
    pub fn person_days_all(&self) -> u64 {
        self.person_days.iter().sum()
    }

    /// The probes' time: the loop less the world and the brain.
    #[must_use]
    pub fn probes_ns(&self) -> u64 {
        self.loop_ns
            .saturating_sub(self.step_ns)
            .saturating_sub(self.think_ns)
    }

    /// The held list's measure (weighing step 2, 23 December 2026;
    /// [`sim::brain::Chain`]).
    fn held_list(&self) -> Value {
        json!({
            "activity_done": DONE
                .iter()
                .zip(self.brain.chain.done)
                .map(|(name, [weighed, next])| {
                    ((*name).to_owned(), json!({ "weighed": weighed, "next_went": next }))
                })
                .collect::<serde_json::Map<String, Value>>(),
            "need_ceased": {
                "weighed": self.brain.chain.ceased[0],
                "next_went": self.brain.chain.ceased[1],
            },
            "gathering_on": {
                "in_its_grove": self.brain.chain.grove[0],
                "elsewhere_or_nothing": self.brain.chain.grove[1],
                "other_news_first": self.brain.chain.grove[2],
            },
            "came_back": self.brain.chain.recalled,
        })
    }

    /// The expectation every objective holds (23 December 2026): the news
    /// of a far worse result by kind of objective, the corrections by
    /// holder of the belief, and the weighings after one that changed
    /// what it does first.
    fn expectation(&self) -> Value {
        let e = self.brain.expected;
        json!({
            "far_worse_by_objective": ShadowKind::ALL
                .iter()
                .zip(e.news)
                .map(|(kind, k)| (kind.name().to_owned(), json!(k)))
                .collect::<serde_json::Map<String, Value>>(),
            "corrections_by_holder": BeliefHolder::ALL
                .iter()
                .zip(e.corrected)
                .map(|(by, k)| (by.name().to_owned(), json!(k)))
                .collect::<serde_json::Map<String, Value>>(),
            "changed_after": e.changed,
        })
    }

    /// The plant look's four parts, in seconds (the looks' stopwatch
    /// split, D75, 25 December 2026): `look_plants_parts`.
    #[allow(
        clippy::cast_precision_loss,
        clippy::float_arithmetic,
        reason = "a measure in seconds for the reader, never the simulation"
    )]
    fn plants_parts(&self) -> Value {
        let [placing, bearing, places, remembering] =
            self.brain.nanos.look_plants_parts.map(|ns| ns as f64 / 1e9);
        json!({
            "placing": placing,
            "bearing": bearing,
            "places": places,
            "remembering": remembering,
        })
    }

    /// The report's `meta.timing.brain`.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::float_arithmetic,
        reason = "a measure in seconds and rates for the reader, never the simulation"
    )]
    pub fn json(&self) -> Value {
        let s = |ns: u64| ns as f64 / 1e9;
        let total = self.brain.total();
        let days = self.person_days_all().max(1) as f64;
        let by_wake: serde_json::Map<String, Value> = Wake::ALL
            .iter()
            .map(|w| {
                let n: u64 = self.brain.thoughts[*w as usize].iter().sum();
                (w.name().to_owned(), json!(n))
            })
            .collect();
        let changed: serde_json::Map<String, Value> = Wake::ALL
            .iter()
            .map(|w| (w.name().to_owned(), json!(self.brain.changed[*w as usize])))
            .collect();
        let same: serde_json::Map<String, Value> = Wake::ALL
            .iter()
            .map(|w| (w.name().to_owned(), json!(self.brain.same[*w as usize])))
            .collect();
        let by_age: serde_json::Map<String, Value> = AGES
            .iter()
            .enumerate()
            .map(|(a, name)| {
                let n: u64 = self.brain.thoughts.iter().map(|row| row[a]).sum();
                let pd = self.person_days[a];
                (
                    (*name).to_owned(),
                    json!({
                        "thoughts": n,
                        "person_days": pd,
                        "per_person_day": n as f64 / pd.max(1) as f64,
                    }),
                )
            })
            .collect();
        let pieces: serde_json::Map<String, Value> = PIECES
            .iter()
            .zip(self.brain.pieces)
            .map(|(name, k)| ((*name).to_owned(), json!(k)))
            .collect();
        let pieces_all: u64 = self.brain.pieces.iter().sum();
        let weighings: serde_json::Map<String, Value> = NEWS_KINDS
            .iter()
            .map(|&(name, from, to)| {
                let k: u64 = self.brain.weighings[from..to].iter().sum();
                (name.to_owned(), json!(k))
            })
            .collect();
        let weighings_detail: serde_json::Map<String, Value> = NEWS
            .iter()
            .zip(self.brain.weighings)
            .map(|(name, k)| ((*name).to_owned(), json!(k)))
            .collect();
        let weighings_all: u64 = self.brain.weighings.iter().sum();
        let n = self.brain.nanos;
        json!({
            // An act's end tested with no weighing is no thought: counted
            // apart (the rows by wake and by age count both).
            "thoughts": total - self.brain.held.min(total),
            "wakes": total,
            "act_ends_no_weighing_per_person_day": self.brain.held as f64 / days,
            "pieces": pieces,
            "pieces_per_person_day": pieces_all as f64 / days,
            "weighings": weighings_all,
            "weighings_per_person_day": weighings_all as f64 / days,
            "weighings_by_news": weighings,
            "weighings_by_news_detail": weighings_detail,
            "held_act_ends": self.brain.held,
            "held_list": self.held_list(),
            "expectation": self.expectation(),
            "person_days": self.person_days_all(),
            "thoughts_per_person_day": (total - self.brain.held.min(total)) as f64 / days,
            "by_wake": by_wake,
            "by_wake_changed": changed,
            "by_wake_same": same,
            "explore_arrivals": self.brain.explore_arrivals,
            "map": {
                "evicted": self.brain.map_evicted,
                "thrown": self.brain.map_thrown,
                "thrown_by_room": self.brain.map_thrown_by_room,
                "paths": self.brain.map_paths,
            },
            "by_age": by_age,
            "seconds": {
                "look": s(n.look),
                "look_water": s(n.look_water),
                "look_food": s(n.look_food),
                "look_plants": s(n.look_plants),
                "look_plants_parts": self.plants_parts(),
                "decide": s(n.decide),
                "sweep": s(n.sweep),
                "think_rest": s(n.think.saturating_sub(n.look + n.decide + n.sweep)),
                "map_room": s(n.map_room),
                "map_paths": s(n.map_paths),
                "think": s(self.think_ns),
                "world_step": s(self.step_ns),
                "path_search": s(self.path_ns),
                "probes": s(self.probes_ns()),
                "loop": s(self.loop_ns),
            },
            "us_per_thought": n.think as f64 / 1e3 / (total.max(1) as f64),
            "ms_per_person_day": self.think_ns as f64 / 1e6 / days,
        })
    }

    /// One line for the end of a run.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::float_arithmetic,
        reason = "a measure in seconds and rates for the reader, never the simulation"
    )]
    pub fn line(&self) -> String {
        let s = |ns: u64| ns as f64 / 1e9;
        let total = self.brain.total();
        let days = self.person_days_all().max(1) as f64;
        let n = self.brain.nanos;
        let mut wakes: Vec<(u64, &str)> = Wake::ALL
            .iter()
            .map(|w| (self.brain.thoughts[*w as usize].iter().sum(), w.name()))
            .collect();
        wakes.sort_by_key(|w| std::cmp::Reverse(w.0));
        let top: Vec<String> = wakes
            .iter()
            .take(5)
            .map(|(k, name)| format!("{name} {:.0}", *k as f64 / days))
            .collect();
        format!(
            "cost: {} thoughts, {:.0} a person-journée, and {:.0} act ends with no weighing (by wake, both: {}); {:.0} pieces with no thought a person-journée; think {:.1} s (look {:.1}: water {:.1}, food {:.1}, plants {:.1}; decide {:.1}, sweep {:.1}), world {:.1} s (paths {:.1}), probes {:.1} s",
            total - self.brain.held.min(total),
            (total - self.brain.held.min(total)) as f64 / days,
            self.brain.held as f64 / days,
            top.join(", "),
            self.brain.pieces.iter().sum::<u64>() as f64 / days,
            s(self.think_ns),
            s(n.look),
            s(n.look_water),
            s(n.look_food),
            s(n.look_plants),
            s(n.decide),
            s(n.sweep),
            s(self.step_ns),
            s(self.path_ns),
            s(self.probes_ns()),
        )
    }
}
