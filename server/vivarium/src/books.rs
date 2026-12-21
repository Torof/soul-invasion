//! The food books' lying food (N1, 10 December 2026): every thing that
//! moves names the person ([`Event::ItemAdded`], [`Event::Joined`],
//! [`Event::ItemChanged`], [`Event::ItemRemoved`]), so the food lying is
//! counted, from those events alone, in the stock of the tribe of whom laid
//! it, until it is taken, eaten or spoils. A thing a body of another tribe
//! takes or eats where it lies passes from one stock to the other; food
//! nobody laid (a fire's) comes into the stock of who takes it.

use std::collections::BTreeMap;

use sim::{BodyId, Content, Event, ItemId, World};

/// A flow of food between the stocks, in joules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    /// It left the stock of a tribe for another's.
    Given(u8, u64),
    /// It came into the stock of a tribe from another's, or from nobody's.
    Taken(u8, u64),
    /// It spoiled where a body of the tribe laid it.
    Spoiled(u8, u64),
}

/// The food lying, laid by a body: by item, its layer's tribe, its
/// food's kilojoules a kilogram and its grams.
#[derive(Debug, Clone, Default)]
pub(crate) struct Lying {
    laid: BTreeMap<ItemId, (u8, u32, u32)>,
    /// The food in a body's hands at the last tick, by item: who held it.
    in_hands: BTreeMap<ItemId, BodyId>,
}

impl Lying {
    /// The joules each tribe has lying, laid by its people (the dead's
    /// too).
    pub(crate) fn held(&self) -> [u64; 2] {
        let mut out = [0; 2];
        for &(tribe, per_kg, grams) in self.laid.values() {
            out[usize::from(tribe.min(1))] += u64::from(grams) * u64::from(per_kg);
        }
        out
    }

    /// A tick's events: what was laid, joined, lightened, taken away or
    /// spoiled where it lay; the flows between the stocks they make.
    #[allow(
        clippy::too_many_lines,
        reason = "one reading of a tick's events, flow by flow, top to bottom"
    )]
    pub(crate) fn tick(
        &mut self,
        events: &[Event],
        (world, content): (&World, &Content),
        tribe: impl Fn(BodyId) -> u8,
    ) -> Vec<Flow> {
        let per_kg = |material: &str| {
            content
                .material(material)
                .and_then(|m| m.food)
                .map(|f| f.energy_kj_per_kg)
        };
        let mut flows = Vec::new();
        let mut gone: BTreeMap<ItemId, (u8, u64)> = BTreeMap::new();
        let move_to = |flows: &mut Vec<Flow>, from: Option<u8>, to: u8, j: u64| {
            if from == Some(to) || j == 0 {
                return;
            }
            if let Some(from) = from {
                flows.push(Flow::Given(from, j));
            }
            flows.push(Flow::Taken(to, j));
        };
        for event in events {
            match event {
                Event::ItemAdded {
                    item,
                    material,
                    mass_g,
                    by: Some(by),
                    ..
                }
                | Event::Joined {
                    into: item,
                    material,
                    mass_g,
                    by,
                    ..
                } => {
                    let by: BodyId = *by;
                    if let Some(k) = per_kg(material) {
                        self.laid.insert(*item, (tribe(by), k, *mass_g));
                    }
                }
                Event::ItemChanged {
                    item,
                    material,
                    mass_g,
                    lost_g,
                    by,
                    ..
                } => {
                    let Some(k) = per_kg(material) else {
                        continue;
                    };
                    let from = self.laid.get_mut(item).map(|entry| {
                        entry.2 = *mass_g;
                        entry.0
                    });
                    if let Some(by) = by {
                        move_to(
                            &mut flows,
                            from,
                            tribe(*by),
                            u64::from(*lost_g) * u64::from(k),
                        );
                    }
                }
                Event::ItemRemoved { item, by, .. } => {
                    let entry = self.laid.remove(item);
                    match (entry, by) {
                        (Some((from, k, grams)), Some(by)) => {
                            let j = u64::from(grams) * u64::from(k);
                            move_to(&mut flows, Some(from), tribe(*by), j);
                        }
                        (Some((from, k, grams)), None) => {
                            gone.insert(*item, (from, u64::from(grams) * u64::from(k)));
                        }
                        (None, Some(by)) => {
                            // Nobody's food taken up: it is its taker's.
                            if let Some(j) = nobody_s_j(events, world, &per_kg, *item) {
                                move_to(&mut flows, None, tribe(*by), j);
                            }
                        }
                        (None, None) => {}
                    }
                }
                // Fed from another's hands (lot 4b's gift): from the
                // holder's tribe to the eater's (the block's loops, 22
                // December 2026: before, a gift across tribes was food
                // come from nowhere to the eater's).
                Event::BodyAte {
                    body,
                    item,
                    material,
                    grams,
                    ..
                } => {
                    if let (Some(&holder), Some(k)) = (self.in_hands.get(item), per_kg(material))
                        && holder != *body
                    {
                        move_to(
                            &mut flows,
                            Some(tribe(holder)),
                            tribe(*body),
                            u64::from(*grams) * u64::from(k),
                        );
                    }
                }
                Event::Spoiled {
                    item, holder: None, ..
                } => {
                    if let Some((from, j)) = gone.remove(item) {
                        flows.push(Flow::Spoiled(from, j));
                    }
                }
                _ => {}
            }
        }
        self.see_hands(world, content);
        flows
    }

    /// The food in each body's hands now, by item: who holds it.
    fn see_hands(&mut self, world: &World, content: &Content) {
        self.in_hands.clear();
        for b in world.bodies() {
            for item in b.inventory() {
                if world.item(item).is_some_and(|i| {
                    content
                        .material(i.material())
                        .and_then(|m| m.food)
                        .is_some()
                }) {
                    self.in_hands.insert(item, b.id());
                }
            }
        }
    }
}

/// The joules of `item`, laid by nobody, taken up or eaten where it lay
/// this tick: what is now carried, or else what was eaten of it.
fn nobody_s_j(
    events: &[Event],
    world: &World,
    per_kg: &impl Fn(&str) -> Option<u32>,
    item: ItemId,
) -> Option<u64> {
    let found = world
        .item(item)
        .and_then(|i| Some(u64::from(i.mass_g()) * u64::from(per_kg(i.material())?)));
    found.or_else(|| {
        events.iter().find_map(|e| match e {
            Event::BodyAte {
                item: ate,
                material,
                grams,
                ..
            } if *ate == item => Some(u64::from(*grams) * u64::from(per_kg(material)?)),
            _ => None,
        })
    })
}
