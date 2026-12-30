//! Whose the things are by the effort seen, and what each expects of
//! what another brings, in shadow (D80, 26 December 2026): the JSON's
//! `belonging` block. At each dawn, for each living body with a living
//! partner ([`Observed::partner`], the other of its latest observed
//! pair; lot 9, step 2), what its mind holds ([`Brains::belonging`]): the
//! things it put effort into or saw effort put into, with its own
//! effort, its partner's and the others', and what it expects of what
//! each one brings. Read by no choice; nothing here is recomputed.
//!
//! **The world's truth, read here only and named so**: who lies within
//! thirty tiles of it at dawn (`near`), and, at the run's end, the
//! things lying that a hand laid (`end.laid`) beside those of them some
//! living mind holds a name for (`end.named`); and, since a heap takes
//! what any hand lays on it (D80 amended 27 December 2026), the hands
//! that truly laid into each heap of food lying: the heaps two hands or
//! more fed (`heaps`), each laying of food by how near a heap of the
//! same food another hand fed lay (`layings_near_another_s`: whether
//! the tile is what keeps two hands apart), and the bites a body
//! ate off a lying heap its partner fed (`bites_off_partner_fed`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::brain::belong::Thing;
use sim::content::Content;
use sim::{BodyId, Event, ItemId, Place, Pos, World};

use crate::observed::Observed;

/// How far a body lying counts as near at dawn, in tiles (the measure's
/// own: the grain of a campement in the probes of the moves).
const NEAR_TILES: i32 = 30;

/// The belonging probe ([`crate::Report::belonging`]).
#[derive(Debug, Clone, Default)]
pub struct BelongProbe {
    rows: Vec<Value>,
    /// The hands that laid into each heap of food lying (the truth).
    hands: BTreeMap<ItemId, BTreeSet<BodyId>>,
    /// The heaps two hands or more fed, ever, and the layings that
    /// joined a heap another hand had fed.
    many: BTreeSet<ItemId>,
    joined_another_s: u64,
    /// The layings of food: all, then those with a heap of the same
    /// food another hand fed on the very tile, within one tile, within
    /// three (each counted in the wider ones too).
    near: [u64; 4],
    /// The bites a body ate off a lying heap its partner fed,
    /// their grams, and those of them off a heap it fed too.
    bites: [u64; 3],
}

/// How far the nearest heap of the same food another hand fed is looked
/// for around a laying, in tiles (the measure's own).
const HEAP_TILES: i32 = 3;

fn alive(world: &World, id: BodyId) -> bool {
    world
        .body(id)
        .is_some_and(|b| b.condition().vitality.points() > 0)
}

impl BelongProbe {
    /// A tick's events, after the brains thought: at dawn, one row a
    /// body with a partner.
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        observed: &Observed,
        events: &[Event],
    ) {
        self.hands_of((world, content), observed, events);
        let Some(day) = events.iter().find_map(|e| match e {
            Event::DayStarted { day } => Some(*day),
            _ => None,
        }) else {
            return;
        };
        for body in world.bodies() {
            let (id, Some(partner)) = (body.id(), observed.partner(body.id())) else {
                continue;
            };
            if !alive(world, id) || !alive(world, partner) {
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
                "partner": partner.0,
                "near": near,
                "things": things,
                "expects": held.expects.iter().map(|&(who, chance)| json!([who.0, chance])).collect::<Vec<_>>(),
            }));
        }
    }

    /// The hands of each heap of food, followed from the tick's events:
    /// a thing set down is its layer's, a laying onto what lies there
    /// (a heap joined, a pile told gone and there again as it grew) one
    /// more hand of it; taken up or gone, it is no heap any more.
    fn hands_of(
        &mut self,
        (world, content): (&World, &Content),
        observed: &Observed,
        events: &[Event],
    ) {
        let food = |material: &str| content.material(material).is_some_and(|m| m.food.is_some());
        let mut lifted: BTreeMap<(ItemId, BodyId), BTreeSet<BodyId>> = BTreeMap::new();
        for event in events {
            match event {
                Event::ItemRemoved { item, by, .. } => {
                    if let (Some(hands), Some(by)) = (self.hands.remove(item), by) {
                        lifted.insert((*item, *by), hands);
                    }
                }
                Event::ItemAdded {
                    item,
                    material,
                    at,
                    by: Some(by),
                    ..
                } if food(material) => {
                    let grew = lifted.remove(&(*item, *by));
                    if grew.is_none() {
                        self.laying(world, (*item, material, *at), *by);
                    }
                    let hands = self.hands.entry(*item).or_insert(grew.unwrap_or_default());
                    hands.insert(*by);
                    if hands.len() > 1 {
                        self.many.insert(*item);
                    }
                }
                Event::Joined {
                    into,
                    material,
                    at,
                    by,
                    ..
                } => {
                    self.laying(world, (*into, material, *at), *by);
                    let hands = self.hands.entry(*into).or_default();
                    if hands.iter().any(|h| h != by) {
                        self.joined_another_s += 1;
                    }
                    hands.insert(*by);
                    if hands.len() > 1 {
                        self.many.insert(*into);
                    }
                }
                Event::BodyAte {
                    body, item, grams, ..
                } => {
                    let lying = world
                        .item(*item)
                        .is_none_or(|i| matches!(i.place(), Place::Ground { .. }));
                    let partner = observed.partner(*body);
                    if let (true, Some(partner), Some(hands)) =
                        (lying, partner, self.hands.get(item))
                        && hands.contains(&partner)
                    {
                        self.bites[0] += 1;
                        self.bites[1] += u64::from(*grams);
                        self.bites[2] += u64::from(hands.contains(body));
                    }
                }
                _ => {}
            }
        }
    }

    /// One laying of the food `material` by `by`, as or into `item` at
    /// `at`: counted, and by how near the nearest heap of the same food
    /// another hand fed lies (the heap it joined, if another fed it).
    fn laying(&mut self, world: &World, (item, material, at): (ItemId, &str, Pos), by: BodyId) {
        self.near[0] += 1;
        let another_s = |id: ItemId| {
            self.hands
                .get(&id)
                .is_some_and(|hands| hands.iter().any(|h| *h != by))
        };
        let (low, high) = (
            Pos::new(at.x - HEAP_TILES, at.y - HEAP_TILES).chunk(),
            Pos::new(at.x + HEAP_TILES, at.y + HEAP_TILES).chunk(),
        );
        let mut nearest: Option<i32> = another_s(item).then_some(0);
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                for heap in world.food_laid_in(sim::ChunkPos::new(x, y)) {
                    let Some(pos) = heap.pos() else {
                        continue;
                    };
                    let far = (pos.x - at.x).abs().max((pos.y - at.y).abs());
                    if heap.id() != item
                        && heap.material() == material
                        && far <= HEAP_TILES
                        && nearest.is_none_or(|n| far < n)
                        && another_s(heap.id())
                    {
                        nearest = Some(far);
                    }
                }
            }
        }
        if let Some(far) = nearest {
            self.near[1] += u64::from(far == 0);
            self.near[2] += u64::from(far <= 1);
            self.near[3] += 1;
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
            "heaps": {
                "of_many_hands": self.many.len(),
                "layings_onto_another_s": self.joined_another_s,
            },
            "layings_near_another_s": {
                "food_layings": self.near[0],
                "same_tile": self.near[1],
                "within_1": self.near[2],
                "within_3": self.near[3],
            },
            "bites_off_partner_fed": {
                "bites": self.bites[0],
                "grams": self.bites[1],
                "of_a_heap_it_fed_too": self.bites[2],
            },
            "rows": self.rows,
        })
    }
}
