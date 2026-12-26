//! Whose the things are by the effort seen, and what each expects of
//! what another brings, in shadow (D80, 26 December 2026): the JSON's
//! `belonging` block. At each dawn, for each living body the world wrote
//! a living spouse to, what its mind holds ([`Brains::belonging`]): the
//! things it put effort into or saw effort put into, with its own
//! effort, its spouse's and the others', and what it expects of what
//! each one brings. Read by no choice; nothing here is recomputed.
//!
//! **The world's truth, read here only and named so**: who lies within
//! thirty tiles of it at dawn (`near`), and, at the run's end, the
//! things lying that a hand laid (`end.laid`) beside those of them some
//! living mind holds a name for (`end.named`).

use std::collections::BTreeSet;

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::brain::belong::Thing;
use sim::content::Content;
use sim::{BodyId, Event, ItemId, Place, World};

/// How far a body lying counts as near at dawn, in tiles (the measure's
/// own: the grain of a campement in the probes of the moves).
const NEAR_TILES: i32 = 30;

/// The belonging probe ([`crate::Report::belonging`]).
#[derive(Debug, Clone, Default)]
pub struct BelongProbe {
    rows: Vec<Value>,
}

fn alive(world: &World, id: BodyId) -> bool {
    world
        .body(id)
        .is_some_and(|b| b.condition().vitality.points() > 0)
}

impl BelongProbe {
    /// A tick's events, after the brains thought: at dawn, one row a
    /// married body.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
    ) {
        let Some(day) = events.iter().find_map(|e| match e {
            Event::DayStarted { day } => Some(*day),
            _ => None,
        }) else {
            return;
        };
        for body in world.bodies() {
            let (id, Some(spouse)) = (body.id(), body.spouse()) else {
                continue;
            };
            if !alive(world, id) || !alive(world, spouse) {
                continue;
            }
            let Some(held) = brains.belonging(world, content, id) else {
                continue;
            };
            let here = body.pos();
            let near: Vec<u32> = world
                .bodies()
                .iter()
                .filter(|o| o.id() != id && alive(world, o.id()))
                .filter(|o| {
                    let p = o.pos();
                    (p.x - here.x).abs().max((p.y - here.y).abs()) <= NEAR_TILES
                })
                .map(|o| o.id().0)
                .collect();
            let things: Vec<Value> = held
                .things
                .iter()
                .map(|t| {
                    let kind = match t.thing {
                        Thing::Fire(_) => "fire".to_owned(),
                        Thing::Item(item) => world
                            .item(item)
                            .map_or_else(|| "gone".to_owned(), |i| i.material().to_owned()),
                    };
                    json!({
                        "kind": kind,
                        "mine": t.mine,
                        "others": t.others.iter().map(|&(who, micro)| json!([who.0, micro])).collect::<Vec<_>>(),
                    })
                })
                .collect();
            self.rows.push(json!({
                "day": day,
                "body": id.0,
                "spouse": spouse.0,
                "near": near,
                "things": things,
                "expects": held.expects.iter().map(|&(who, chance)| json!([who.0, chance])).collect::<Vec<_>>(),
            }));
        }
    }

    /// The JSON's `belonging` block, the run ended.
    pub fn json(&self, (world, brains, content): (&World, &Brains, &Content)) -> Value {
        let mut named: BTreeSet<ItemId> = BTreeSet::new();
        for body in world.bodies() {
            let Some(held) = brains.belonging(world, content, body.id()) else {
                continue;
            };
            for t in &held.things {
                if let (Thing::Item(item), true) = (t.thing, t.mine > 0 || !t.others.is_empty()) {
                    named.insert(item);
                }
            }
        }
        let laid: Vec<ItemId> = world
            .items()
            .filter(|i| i.laid_by().is_some() && matches!(i.place(), Place::Ground { .. }))
            .map(sim::Item::id)
            .collect();
        let tally = brains.belong_tally();
        json!({
            "unit": "millionths of a day of the body's need",
            "layings": {
                "own": tally.own,
                "seen_sized": tally.sized,
                "seen_unknown": tally.unknown,
            },
            "brought": { "served": tally.served, "unserved": tally.unserved },
            "end": {
                "laid": laid.len(),
                "named": laid.iter().filter(|i| named.contains(i)).count(),
            },
            "rows": self.rows,
        })
    }
}
