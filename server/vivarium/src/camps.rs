//! The campements (D64, 2 December 2026): the homes chained within 30 m,
//! numbered by the world. The JSON's `campements` block: at each cycle's
//! end, each campement (its number, its fire, its homes, its people, by
//! tribe), and every birth, fusion, fission, solitaire's departure and death
//! of a campement with its day. A measure: no rule reads it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Value, json};
use sim::BodyId;
use sim::brain::Brains;
use sim::campement::CampEvent;
use sim::map::Pos;

use crate::Person;

/// One campement at a cycle's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampRow {
    /// Its number.
    pub id: u32,
    /// Its fire: its oldest resident's home.
    pub fire: Pos,
    /// Its homes, each tile once.
    pub homes: Vec<Pos>,
    /// Who lives there.
    pub people: Vec<BodyId>,
    /// Its people by tribe.
    pub by_tribe: [u32; 2],
}

/// The campements probe ([`crate::Report::campements`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Camps {
    /// Each cycle's end: the cycle, the campements.
    cycles: Vec<(u64, Vec<CampRow>)>,
    /// Every event, in order.
    events: Vec<CampEvent>,
    /// How many times the chain was rebuilt, at the run's end.
    rebuilds: u64,
}

fn tribe_of(people: &BTreeMap<BodyId, Person>, id: BodyId) -> usize {
    people.get(&id).map_or(0, |p| usize::from(p.tribe.min(1)))
}

impl Camps {
    /// The events of the brains' last turn.
    pub fn tick(&mut self, brains: &mut Brains) {
        self.events.extend(brains.take_camp_events());
    }

    /// A cycle's end: every campement.
    pub fn cycle_end(&mut self, brains: &Brains, people: &BTreeMap<BodyId, Person>, cycle: u64) {
        let camps = brains.campements();
        self.rebuilds = camps.rebuilds();
        let rows = camps
            .camps()
            .map(|c| {
                let mut by_tribe = [0; 2];
                for &m in &c.members {
                    by_tribe[tribe_of(people, m)] += 1;
                }
                CampRow {
                    id: c.id,
                    fire: c.fire,
                    homes: c.homes.clone(),
                    people: c.members.clone(),
                    by_tribe,
                }
            })
            .collect();
        if let Some(last) = self.cycles.last_mut().filter(|(y, _)| *y == cycle) {
            last.1 = rows;
        } else {
            self.cycles.push((cycle, rows));
        }
    }

    /// The counts of each kind of event: born, fused, split, left alone,
    /// died.
    fn counts(&self) -> [u32; 5] {
        let mut n = [0; 5];
        for e in &self.events {
            n[match e {
                CampEvent::Born { .. } => 0,
                CampEvent::Fused { .. } => 1,
                CampEvent::Split { .. } => 2,
                CampEvent::LeftAlone { .. } => 3,
                CampEvent::Died { .. } => 4,
            }] += 1;
        }
        n
    }

    /// The block as JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        let pos = |p: Pos| json!([p.x, p.y]);
        let cycles: Vec<Value> = self
            .cycles
            .iter()
            .map(|(cycle, rows)| {
                json!({
                    "cycle": cycle,
                    "camps": rows.iter().map(|r| json!({
                        "id": r.id,
                        "fire": pos(r.fire),
                        "homes": r.homes.iter().map(|&h| pos(h)).collect::<Vec<_>>(),
                        "people": r.people.iter().map(|b| b.0).collect::<Vec<_>>(),
                        "by_tribe": r.by_tribe,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let events: Vec<Value> = self
            .events
            .iter()
            .map(|e| {
                let (kind, camp, other, day) = match *e {
                    CampEvent::Born { camp, from, day } => ("born", camp, from, day),
                    CampEvent::Fused { camp, from, day } => ("fused", camp, Some(from), day),
                    CampEvent::Split { camp, new, day } => ("split", camp, Some(new), day),
                    CampEvent::LeftAlone { camp, new, day } => ("left_alone", camp, Some(new), day),
                    CampEvent::Died { camp, day } => ("died", camp, None, day),
                };
                json!({"day": day, "kind": kind, "camp": camp, "other": other})
            })
            .collect();
        let [born, fused, split, left_alone, died] = self.counts();
        json!({
            "cycles": cycles,
            "events": events,
            "counts": {
                "born": born, "fused": fused, "split": split,
                "left_alone": left_alone, "died": died,
            },
            "rebuilds": self.rebuilds,
        })
    }

    /// The page's short section: the campements at each cycle's end, by
    /// tribe, and the births, fusions, fissions, solitaires and deaths.
    #[must_use]
    pub fn section(&self) -> String {
        if self.cycles.is_empty() {
            return String::new();
        }
        let mut rows = String::new();
        for (cycle, camps) in &self.cycles {
            let mut sizes: Vec<usize> = camps.iter().map(|c| c.people.len()).collect();
            sizes.sort_unstable_by(|a, b| b.cmp(a));
            let tribe = |t: usize| camps.iter().filter(|c| c.by_tribe[t] > 0).count();
            let shown: Vec<String> = sizes.iter().take(8).map(ToString::to_string).collect();
            let _ = write!(
                rows,
                "<tr><td>{cycle}</td><td>{}</td><td>{}</td><td>{}</td><td>{}{}</td></tr>",
                camps.len(),
                tribe(0),
                tribe(1),
                shown.join(", "),
                if sizes.len() > 8 { ", …" } else { "" }
            );
        }
        let [born, fused, split, left_alone, died] = self.counts();
        format!(
            "<h2>Campements</h2><p>Homes chained within 30 m are one campement (D64), its fire at its oldest resident's home. Over the run: <b>{born}</b> born, <b>{fused}</b> fusions, <b>{split}</b> fissions, <b>{left_alone}</b> left alone (a solitaire, not a fission), <b>{died}</b> died (the chain rebuilt {} times).</p>\
             <table><tr><th>cycle</th><th>campements</th><th>with tribe 1</th><th>with tribe 2</th><th>people in each, largest first</th></tr>{rows}</table>",
            self.rebuilds
        )
    }
}
