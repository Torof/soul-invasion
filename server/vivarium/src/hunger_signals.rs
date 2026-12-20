//! The hunger's two signals (lot S2, 16 December 2026), read from each
//! person's signals sampled 24 times a journée: the hours by tenths of its
//! day's hunger felt and of its exhaustion felt, the hours in ketosis (half
//! or more), and its fasts: each spell from the first sample with its
//! liver's sugar spent (0 %) to the first sample with some back, with its
//! length, the peak of its day's hunger felt and its ketosis at its end. A
//! spell still open at a death or the run's end is counted, its figures
//! kept. The hours it felt full (lot 1a: all it can hold eaten today),
//! and of them those with its fat spent felt. Grown bodies (16 and over
//! at the sample) apart from the young.
//! Display only, never simulation.

use serde_json::{Value, json};

impl crate::Report {
    /// The `hunger_signals` JSON.
    pub(crate) fn hunger_signals_json(&self) -> Value {
        let per_day = self.ticks_per_day().max(1);
        let hour = (per_day / 24).max(1);
        // By band: day's hunger tenths, exhaustion tenths, ketosis hours,
        // and the fasts (hours, peak felt, ketosis at end).
        let mut day = [[0_u64; 11]; 2];
        let mut exhausted = [[0_u64; 11]; 2];
        let mut ketotic = [0_u64; 2];
        let mut full = [[0_u64; 2]; 2];
        let mut fasts: [Vec<(u64, u32, u32)>; 2] = [Vec::new(), Vec::new()];
        // The fasts of a journée or more, one by one: (person, start, end).
        let mut long: Vec<(u32, u64, u64)> = Vec::new();
        for (id, person) in &self.people {
            let mut open: Option<(u64, u32, u32, usize)> = None;
            for &(tick, felt, exh, ketosis, liver, sated) in &person.hunger_signals {
                let d = i64::try_from(tick / per_day).unwrap_or(0);
                let band = usize::from(self.age_milli(person, d) < 16_000);
                day[band][(felt / 10).min(10) as usize] += 1;
                exhausted[band][(exh / 10).min(10) as usize] += 1;
                ketotic[band] += u64::from(ketosis >= 50);
                full[band][0] += u64::from(sated);
                full[band][1] += u64::from(sated && exh > 0);
                match (&mut open, liver == 0) {
                    (None, true) => open = Some((tick, felt, ketosis, band)),
                    (Some(o), true) => {
                        o.1 = o.1.max(felt);
                        o.2 = ketosis;
                    }
                    (Some(o), false) => {
                        fasts[o.3].push(((tick - o.0) / hour, o.1, o.2));
                        if tick - o.0 >= per_day {
                            long.push((id.0, o.0, tick));
                        }
                        open = None;
                    }
                    (None, false) => {}
                }
            }
            if let (Some(o), Some(last)) = (open, person.hunger_signals.last()) {
                fasts[o.3].push(((last.0 - o.0) / hour, o.1, o.2));
                if last.0 - o.0 >= per_day {
                    long.push((id.0, o.0, last.0));
                }
            }
        }
        let band = |b: usize| {
            let list = &fasts[b];
            let mut hours: Vec<u64> = list.iter().map(|f| f.0).collect();
            let mut peaks: Vec<u32> = list.iter().map(|f| f.1).collect();
            let mut keto: Vec<u32> = list.iter().map(|f| f.2).collect();
            hours.sort_unstable();
            peaks.sort_unstable();
            keto.sort_unstable();
            let at = |n: usize, permille: usize| (n * permille / 1000).min(n.saturating_sub(1));
            json!({
                "hours_by_day_hunger_tenths": day[b].to_vec(),
                "hours_by_exhaustion_tenths": exhausted[b].to_vec(),
                "hours_in_ketosis": ketotic[b],
                "hours_full": full[b][0],
                "hours_full_fat_spent": full[b][1],
                "fasts": {
                    "n": list.len(),
                    "over_a_journee": hours.iter().filter(|&&h| h >= 24).count(),
                    "hours": {"median": hours.get(at(hours.len(), 500)), "p90": hours.get(at(hours.len(), 900)), "max": hours.last()},
                    "peak_day_hunger": {"median": peaks.get(at(peaks.len(), 500)), "max": peaks.last()},
                    "ketosis_at_end_percent": {"median": keto.get(at(keto.len(), 500)), "max": keto.last()},
                },
            })
        };
        json!({
            "samples_a_journee": 24,
            "stomach": self.stomach_json(per_day),
            "grown": band(0),
            "young": band(1),
            "fasts_over_a_journee": long,
        })
    }

    /// Lot 1b (22 December 2026): kJ eaten a grown person-journée with a
    /// meal, the meals ending full (by the stomach), and the women's
    /// refills, from thin (half its fat spent) to 80 % of its reserve, in
    /// tenths of a journée.
    fn stomach_json(&self, per_day: u64) -> Value {
        let mut eaten: Vec<u64> = Vec::new();
        let (mut meals, mut full_meals, mut by_stomach) = (0_u64, 0_u64, 0_u64);
        let mut refills: Vec<u64> = Vec::new();
        let mut refills_open = 0_u64;
        for person in self.people.values() {
            for (&d, &kj) in &person.eaten_by_day {
                if self.age_milli(person, i64::try_from(d).unwrap_or(0)) >= 16_000 {
                    eaten.push(kj);
                }
            }
            meals += u64::from(person.meals.0);
            full_meals += u64::from(person.meals_full.0);
            by_stomach += u64::from(person.meals_full.1);
            if person.sex != Some(sim::Sex::Female) {
                continue;
            }
            let mut thin: Option<u64> = None;
            for &(tick, _, exh, _, _, _) in &person.hunger_signals {
                let d = i64::try_from(tick / per_day).unwrap_or(0);
                if self.age_milli(person, d) < 16_000 {
                    continue;
                }
                match thin {
                    None if exh >= 50 => thin = Some(tick),
                    Some(t) if exh <= 20 => {
                        refills.push((tick - t) * 10 / per_day);
                        thin = None;
                    }
                    _ => {}
                }
            }
            refills_open += u64::from(thin.is_some());
        }
        eaten.sort_unstable();
        refills.sort_unstable();
        let at = |n: usize, permille: usize| (n * permille / 1000).min(n.saturating_sub(1));
        json!({
            "grown_kj_a_journee": {"n": eaten.len(), "median": eaten.get(at(eaten.len(), 500)), "p90": eaten.get(at(eaten.len(), 900)), "max": eaten.last()},
            "meals": meals,
            "meals_ending_full": full_meals,
            "meals_ending_stomach_full": by_stomach,
            "women_refills_tenths_of_journee": {"n": refills.len(), "open": refills_open, "median": refills.get(at(refills.len(), 500)), "max": refills.last()},
        })
    }
}
