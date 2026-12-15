//! Thirst spells (15 December 2026, the thought chantier's thirst gate):
//! from each person's gauges, sampled 24 times a journée, each spell of
//! felt thirst — from the first sample at or above the threshold felt
//! (the content's `worth.thirst_felt_from`, about 1 % of body mass; 29
//! for a content without it, main's before lot S1) to the first sample
//! under it — with its peak and its length. The peak is also given in
//! hundredths of a per cent of body mass, by the content's millilitres a
//! point (`ml_per_thirst_point`: 25 mL, 100 points about 3.5 %, before
//! lot S1; 75 since, 100 points the loss that kills). A spell still open
//! at a death or the run's end is counted apart, its peak kept. Grown
//! bodies (16 and over at the spell's start) apart from the young.
//! Display only, never simulation.

use serde_json::{Value, json};

/// Thirst points felt from when the content says none.
const FELT_FROM: u32 = 29;
/// The peak counted as past real life's line: 3 % of body mass.
const PAST_HUNDREDTHS: u32 = 300;

impl crate::Report {
    /// The `thirst_spells` JSON.
    pub(crate) fn thirst_spells_json(&self) -> Value {
        let felt = if self.thirst_scale.0 > 0 {
            self.thirst_scale.0
        } else {
            FELT_FROM
        };
        // Thousandths of a per cent of an adult's body mass a point (D57:
        // 25 mL a point, 100 points about 3.5 %).
        let per_point = self.thirst_scale.1 * 35 / 25;
        let per_day = self.ticks_per_day().max(1);
        // (peak points, length in ticks, closed), grown then young.
        let mut spells: [Vec<(u32, u64, bool)>; 2] = [Vec::new(), Vec::new()];
        // The spells past the line, one by one: (person, start, peak's tick, end, peak).
        let mut past: Vec<(u32, u64, u64, u64, u32)> = Vec::new();
        for (id, person) in &self.people {
            let mut open: Option<(u64, u32, u64)> = None;
            for g in &person.gauges {
                let (tick, thirst) = (g.0, g.3);
                match (&mut open, thirst >= felt) {
                    (None, true) => open = Some((tick, thirst, tick)),
                    (Some(o), true) => {
                        if thirst > o.1 {
                            o.1 = thirst;
                            o.2 = tick;
                        }
                    }
                    (Some(o), false) => {
                        let day = i64::try_from(o.0 / per_day).unwrap_or(0);
                        let band = usize::from(self.age_milli(person, day) < 16_000);
                        spells[band].push((o.1, tick - o.0, true));
                        if o.1 * per_point > PAST_HUNDREDTHS * 10 {
                            past.push((id.0, o.0, o.2, tick, o.1));
                        }
                        open = None;
                    }
                    (None, false) => {}
                }
            }
            if let (Some(o), Some(last)) = (open, person.gauges.last()) {
                let day = i64::try_from(o.0 / per_day).unwrap_or(0);
                let band = usize::from(self.age_milli(person, day) < 16_000);
                spells[band].push((o.1, last.0 - o.0, false));
            }
        }
        let hour = per_day / 24;
        let summary = |list: &[(u32, u64, bool)]| {
            let mut peaks: Vec<u32> = list.iter().map(|s| s.0).collect();
            let mut hours: Vec<u64> = list.iter().map(|s| s.1 / hour.max(1)).collect();
            peaks.sort_unstable();
            hours.sort_unstable();
            let at = |n: usize, permille: usize| (n * permille / 1000).min(n.saturating_sub(1));
            let quant = |permille: usize| peaks.get(at(peaks.len(), permille)).copied();
            let hq = |permille: usize| hours.get(at(hours.len(), permille)).copied();
            let body = |p: Option<u32>| p.map(|p| p * per_point / 10);
            json!({
                "spells": list.len(),
                "open_at_death_or_end": list.iter().filter(|s| !s.2).count(),
                "peak_points": {"median": quant(500), "p90": quant(900), "max": peaks.last()},
                "peak_body_hundredths_percent": {
                    "median": body(quant(500)), "p90": body(quant(900)), "max": body(peaks.last().copied()),
                },
                "past_3_percent": list.iter().filter(|s| s.0 * per_point > PAST_HUNDREDTHS * 10).count(),
                "hours": {"median": hq(500), "p90": hq(900), "max": hours.last()},
            })
        };
        json!({
            "felt_from": felt,
            "samples_a_journee": 24,
            "grown": summary(&spells[0]),
            "young": summary(&spells[1]),
            "past_3_percent_spells": past,
        })
    }
}
