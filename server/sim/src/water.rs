//! Water held in a hollow (D57, amended 29 November 2026; the project
//! lead: carry, keep, serve, rather than bend the map). The world's side
//! only: nothing here tells a body what to do.
//!
//! Water is a thing that weighs, a gram a millilitre, and exists as an
//! item only **in a hollow**: poured out, spilt, its hollow torn, it is
//! gone. The gesture "put in" (D57), done with the water of a drinking
//! place within reach, fills a hollow carried or lying within reach, as
//! far as an open hollow is filled (`hands.water.fill_percent`). A hollow
//! holds it by its **tightness**: the scale of its stuff
//! (`materials.ron`, `tightness`) less what the fold's pleats cost, and
//! loses each journée the share its tightness lacks. A body drinks from a
//! hollow it carries or that lies within its reach, the millilitres its
//! thirst asks (`ml_per_thirst_point`, to its size), as far as the hollow
//! holds. Water kept past `stale_days` is stale: nothing shows it, and who
//! drinks it is likelier to fall ill of the gut on the next draw (D49).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::{Content, Water};
use crate::hands::{Gesture, Making, Part};
use crate::map::{Pos, Terrain};
use crate::{BodyId, Event, GAUGE_SCALE, Item, ItemId, Place, Refusal, Tick, World};

/// How water held in a hollow was lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lost {
    /// It seeped out of its hollow over a journée.
    Leaked,
    /// Its hollow was let go, emptied, taken apart from it, or its
    /// carrier died: it ran out on the ground.
    Spilt,
    /// Its hollow tore.
    Torn,
}

impl Lost {
    /// Every way, in a fixed order.
    pub const ALL: [Lost; 3] = [Lost::Leaked, Lost::Spilt, Lost::Torn];

    /// Its name, as the vivarium writes it.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Lost::Leaked => "leaked",
            Lost::Spilt => "spilt",
            Lost::Torn => "torn",
        }
    }
}

/// The bodies that drank stale water, each with the journée of its last
/// such drink (never stored: a world loaded has forgotten them, as it
/// has the cold nights).
pub(crate) type DrankStale = BTreeMap<BodyId, i64>;

impl World {
    /// Whether `item` is a liquid: a thing only in a hollow.
    pub(crate) fn is_liquid(&self, item: ItemId, rules: &Content) -> bool {
        self.item(item)
            .is_some_and(|i| rules.is_liquid(&i.material))
    }

    /// How tight the hollow `hollow` is, 0 to 10 (0 for a thing with no
    /// hollow): its stuff's tightness, less the fold's seam.
    #[must_use]
    pub fn hollow_tightness(&self, hollow: ItemId, rules: &Content) -> u8 {
        let (Some(water), Some(thing)) = (rules.water(), self.item(hollow)) else {
            return 0;
        };
        if thing.hollow_ml == 0 {
            return 0;
        }
        rules
            .material(&thing.material)
            .map_or(0, |m| water.folded_tightness(m.tightness))
    }

    /// The things lying in `hollow`, wherever it is: on its carrier, or
    /// on its tile.
    fn inside(&self, hollow: ItemId) -> Vec<ItemId> {
        match self.item(hollow).map(|h| h.place) {
            Some(Place::Carried { body }) => self.body(body).map_or_else(Vec::new, |b| {
                b.inventory()
                    .filter(|i| self.item(*i).is_some_and(|i| i.within == Some(hollow)))
                    .collect()
            }),
            Some(Place::Ground { pos }) => self.inside_on_ground(hollow, pos),
            None => Vec::new(),
        }
    }

    /// The water lying in `hollow`, if any: its item.
    #[must_use]
    pub fn water_in(&self, hollow: ItemId, rules: &Content) -> Option<&Item> {
        let water = rules.water()?;
        self.inside(hollow)
            .into_iter()
            .filter_map(|i| self.item(i))
            .find(|i| i.material == water.material)
    }

    /// The millilitres of water `hollow` holds.
    #[must_use]
    pub fn water_ml(&self, hollow: ItemId, rules: &Content) -> u32 {
        self.water_in(hollow, rules).map_or(0, Item::mass_g)
    }

    /// The grams of water lying in the hollow `hollow`, counted as the
    /// loose grams whose room they take ([`World::hollow_room_g`]).
    pub(crate) fn water_room_g(&self, hollow: ItemId, rules: &Content) -> u32 {
        rules.needs.hands.holds_g(self.water_ml(hollow, rules))
    }

    /// The millilitres of water `hollow` can still take: what an open
    /// hollow of its volume is filled to, less what lies in it, water by
    /// its millilitres and the rest by the room it takes.
    #[must_use]
    pub fn water_room_ml(&self, hollow: ItemId, rules: &Content) -> u32 {
        let (Some(water), Some(thing)) = (rules.water(), self.item(hollow)) else {
            return 0;
        };
        let per_litre = u64::from(rules.needs.hands.loose_g_per_litre.max(1));
        let used: u64 = self
            .inside(hollow)
            .into_iter()
            .filter_map(|i| self.item(i))
            .map(|i| {
                if i.material == water.material {
                    u64::from(i.mass_g)
                } else {
                    u64::from(i.mass_g) * 1000 / per_litre
                }
            })
            .sum();
        u32::try_from(u64::from(water.fills_ml(thing.hollow_ml)).saturating_sub(used))
            .unwrap_or(u32::MAX)
    }

    /// Whether water kept since `made` is stale now.
    fn stale(&self, water: &Water, made: Tick) -> bool {
        self.tick.0 >= made.0 + u64::from(water.stale_days) * self.calendar.ticks_per_day()
    }

    /// Whether the water `hollow` holds is stale: kept longer than the
    /// content's journées. Nothing shows it to who drinks.
    #[must_use]
    pub fn water_is_stale(&self, hollow: ItemId, rules: &Content) -> bool {
        rules.water().is_some_and(|water| {
            self.water_in(hollow, rules)
                .is_some_and(|w| self.stale(water, w.made))
        })
    }

    /// Whether the body at `index` reaches `hollow`: it carries it, or it
    /// lies on its tile or next to it. `Some(true)` when carried.
    fn hollow_at_hand(&self, index: usize, hollow: ItemId) -> Result<bool, Refusal> {
        match self.reach(index, hollow)? {
            Place::Carried { .. } => Ok(true),
            Place::Ground { .. } => Ok(false),
        }
    }

    /// The acts on water held: a put-in of water, a drink from a hollow.
    pub(crate) fn on_water(
        &mut self,
        intention: &crate::Intention,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        match *intention {
            crate::Intention::PutWater { body, from, into } => {
                self.put_water(body, (from, into), rules, events);
            }
            crate::Intention::DrinkFrom { body, hollow } => {
                self.drink_from(body, hollow, rules, events);
            }
            _ => {}
        }
    }

    /// `id` puts the water of the drinking place `from` in `into` (the
    /// gesture "put in" of D57, done with water: amended 29 November
    /// 2026): `from` on its tile or next to it, `into` carried or lying
    /// within its reach; busy the content's minutes, whatever comes of
    /// it. Refused where water is no thing (the content has no
    /// `hands.water`).
    pub(crate) fn put_water(
        &mut self,
        id: BodyId,
        (from, into): (Pos, ItemId),
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let refuse = |events: &mut Vec<Event>, reason| {
            events.push(Event::GestureRefused {
                body: id,
                gesture: Gesture::PutIn,
                reason,
            });
        };
        let (Some(index), Some(_)) = (self.index_of(id), rules.water()) else {
            return refuse(events, Refusal::Unknown);
        };
        let here = self.bodies[index].pos();
        if from.x.abs_diff(here.x) > 1 || from.y.abs_diff(here.y) > 1 {
            return refuse(events, Refusal::OutOfReach);
        }
        if !self.map.get(from).is_some_and(Terrain::is_drinkable) {
            return refuse(events, Refusal::NotWater);
        }
        if let Err(reason) = self.hollow_at_hand(index, into) {
            return refuse(events, reason);
        }
        if self.in_the_way(id, &[into]).is_some() {
            return refuse(events, Refusal::HandsFull);
        }
        let until = Tick(self.tick.0 + self.gesture_ticks(index, rules));
        self.begin(
            index,
            Making {
                gesture: Gesture::PutIn,
                item: into,
                into: Some(into),
                tree: None,
                part: Part::Trunk,
                water: Some(from),
                until,
            },
            events,
        );
    }

    /// What a put-in of water gives: nothing when the drinking place or
    /// the thing is no longer at hand, when the thing has no hollow, when
    /// its hollow is not tight at all (the water runs through), or when
    /// it has no room left; else the water now in the hollow, as far as
    /// its room and the body's load allow, one with the water that lay
    /// there and as old as the older of the two.
    pub(crate) fn water_gives(
        &mut self,
        index: usize,
        (from, into): (Pos, ItemId),
        rules: &Content,
        events: &mut Vec<Event>,
    ) -> Option<ItemId> {
        let water = rules.water()?;
        let body = &self.bodies[index];
        let (id, here) = (body.id, body.pos());
        if from.x.abs_diff(here.x) > 1
            || from.y.abs_diff(here.y) > 1
            || !self.map.get(from).is_some_and(Terrain::is_drinkable)
        {
            return None;
        }
        let carried = self.hollow_at_hand(index, into).ok()?;
        if self.hollow_tightness(into, rules) == 0 {
            return None;
        }
        let mut goes = self.water_room_ml(into, rules);
        if carried {
            let body = &self.bodies[index];
            goes = goes.min(body.capacity_g(&rules.movement).saturating_sub(body.load_g));
        }
        if goes == 0 {
            return None;
        }
        let place = self.item(into)?.place;
        let put = if let Some(there) = self.water_in(into, rules).map(Item::id) {
            let there_item = self.items.get_mut(&there)?;
            there_item.mass_g = there_item.mass_g.saturating_add(goes);
            there
        } else {
            let new = ItemId(self.next_item);
            self.next_item += 1;
            self.items.insert(
                new,
                Item {
                    id: new,
                    material: water.material.clone(),
                    mass_g: goes,
                    made: self.tick,
                    place,
                    hollow_ml: 0,
                    within: Some(into),
                    laid_by: None,
                },
            );
            match place {
                Place::Carried { .. } => self.bodies[index].carried.push(new),
                Place::Ground { pos } => {
                    self.lay(new, pos.chunk());
                    events.push(Event::ItemAdded {
                        item: new,
                        material: water.material.clone(),
                        mass_g: goes,
                        at: pos,
                        version: self.chunk_version(pos.chunk()),
                        by: Some(self.bodies[index].id),
                    });
                }
            }
            new
        };
        if carried {
            self.inventory_changed(index, rules, events);
        }
        events.push(Event::WaterFilled {
            body: id,
            hollow: into,
            ml: goes,
            carried,
        });
        Some(put)
    }

    /// `id` drinks from `hollow` (amended 29 November 2026), one it
    /// carries or that lies within its reach: the millilitres its thirst
    /// asks, as far as the hollow holds, its thirst relieved by as much.
    /// A drink takes no time, as at a bank. Refused out of reach, or
    /// where no water is.
    pub(crate) fn drink_from(
        &mut self,
        id: BodyId,
        hollow: ItemId,
        rules: &Content,
        events: &mut Vec<Event>,
    ) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        let here = self.bodies[index].pos();
        let at = self.item(hollow).and_then(Item::pos).unwrap_or(here);
        let refuse = |events: &mut Vec<Event>, reason| {
            events.push(Event::DrinkRefused {
                body: id,
                at,
                reason,
            });
        };
        let Some(water) = rules.water() else {
            return refuse(events, Refusal::Unknown);
        };
        let carried = match self.hollow_at_hand(index, hollow) {
            Ok(carried) => carried,
            Err(reason) => return refuse(events, reason),
        };
        let Some((drunk, held, made)) = self
            .water_in(hollow, rules)
            .map(|w| (w.id, w.mass_g, w.made))
        else {
            return refuse(events, Refusal::NotWater);
        };
        self.wake(index, events);
        let body = &mut self.bodies[index];
        let before = body.condition.summary();
        let size = body.condition.size_permille.clamp(1, 1000);
        // What its thirst asks, in millilitres, counted finely: a body
        // barely thirsty still takes a sip.
        let per_point = u64::from(water.ml_per_thirst_point) * u64::from(size);
        let asked = (u128::from(body.condition.thirst.0) * u128::from(per_point))
            .div_ceil(u128::from(GAUGE_SCALE) * 1000);
        let ml = u32::try_from(asked).unwrap_or(u32::MAX).min(held);
        if ml == 0 {
            return refuse(events, Refusal::Sated);
        }
        let relief = u64::from(ml) * 1000 * GAUGE_SCALE / per_point.max(1);
        body.condition.thirst.lower(relief);
        let summary = body.condition.summary();
        let stale = self.stale(water, made);
        if stale {
            self.drank_stale.insert(id, self.today());
        }
        if ml >= held {
            self.take_water(drunk);
        } else if let Some(left) = self.items.get_mut(&drunk) {
            left.mass_g -= ml;
        }
        if carried {
            self.inventory_changed(index, rules, events);
        }
        events.push(Event::BodyDrank { body: id, at });
        events.push(Event::DrankFrom {
            body: id,
            hollow,
            at,
            ml,
            carried,
            stale,
        });
        if summary != before {
            events.push(Event::ConditionChanged { body: id, summary });
        }
    }

    /// The water item `id` leaves the world: off its carrier, off its
    /// tile. Its grams, if it was there.
    fn take_water(&mut self, id: ItemId) -> Option<u32> {
        let item = self.remove_item(id)?;
        if let Place::Carried { body } = item.place
            && let Some(index) = self.index_of(body)
        {
            self.bodies[index].let_go(id);
        }
        Some(item.mass_g)
    }

    /// The liquid `item` runs out and is gone (`why`): water does not lie
    /// on the ground. The caller weighs its carrier's load again.
    pub(crate) fn run_out(&mut self, item: ItemId, why: Lost, events: &mut Vec<Event>) {
        let place = self.item(item).map(|i| i.place);
        if let Some(ml) = self.take_water(item) {
            if let Some(Place::Ground { pos }) = place {
                events.push(Event::ItemRemoved {
                    item,
                    at: pos,
                    version: self.chunk_version(pos.chunk()),
                    by: None,
                });
            }
            events.push(Event::WaterLost { ml, why });
        }
    }

    /// The journée's toll on the water held (done as each day starts,
    /// after what tears has torn): water whose hollow is gone is gone;
    /// each hollow loses the share its tightness lacks; water that
    /// passed the content's journées since yesterday is told stale.
    pub(crate) fn water_day(&mut self, rules: &Content, events: &mut Vec<Event>) {
        let Some(water) = rules.water() else {
            return;
        };
        let today = self.today();
        self.drank_stale.retain(|_, day| *day + 1 >= today);
        let held: Vec<(ItemId, Option<ItemId>, Place)> = self
            .items
            .values()
            .filter(|i| i.material == water.material)
            .map(|i| (i.id, i.within, i.place))
            .collect();
        let day = self.calendar.ticks_per_day();
        let mut lighter: Vec<BodyId> = Vec::new();
        for (id, within, place) in held {
            if let Place::Carried { body } = place {
                lighter.push(body);
            }
            let hollow = within.filter(|h| {
                self.item(*h)
                    .is_some_and(|h| h.hollow_ml > 0 && h.place == place)
            });
            let Some(hollow) = hollow else {
                self.run_out(id, Lost::Torn, events);
                continue;
            };
            let permille = u64::from(water.leak_permille(self.hollow_tightness(hollow, rules)));
            let Some(item) = self.items.get_mut(&id) else {
                continue;
            };
            let leak = u32::try_from((u64::from(item.mass_g) * permille).div_ceil(1000))
                .unwrap_or(u32::MAX);
            if leak >= item.mass_g {
                self.run_out(id, Lost::Leaked, events);
                continue;
            }
            if leak > 0 {
                item.mass_g -= leak;
                events.push(Event::WaterLost {
                    ml: leak,
                    why: Lost::Leaked,
                });
            }
            let stale_at = item.made.0 + u64::from(water.stale_days) * day;
            if stale_at <= self.tick.0 && stale_at + day > self.tick.0 {
                events.push(Event::WaterStale {
                    hollow,
                    ml: item.mass_g,
                });
            }
        }
        lighter.sort_unstable();
        lighter.dedup();
        for body in lighter {
            if let Some(index) = self.index_of(body) {
                self.inventory_changed(index, rules, events);
            }
        }
    }

    /// Pours `ml` of water, made now, in the hollow `hollow` where it is,
    /// as a put-in of water ended would: for the tests.
    #[cfg(test)]
    pub(crate) fn pour_now(&mut self, hollow: ItemId, ml: u32, rules: &Content) -> ItemId {
        let water = rules.water().expect("water is a thing");
        let place = self.item(hollow).expect("the hollow").place;
        let new = ItemId(self.next_item);
        self.next_item += 1;
        self.items.insert(
            new,
            Item {
                id: new,
                material: water.material.clone(),
                mass_g: ml,
                made: self.tick,
                place,
                hollow_ml: 0,
                within: Some(hollow),
                laid_by: None,
            },
        );
        match place {
            Place::Carried { body } => {
                let index = self.index_of(body).expect("its carrier");
                self.bodies[index].carried.push(new);
                self.refresh_load(index, rules);
            }
            Place::Ground { pos } => self.lay(new, pos.chunk()),
        }
        new
    }

    /// Whether `id` drank stale water yesterday or today: what the gut's
    /// draw reads (D49).
    pub(crate) fn drank_stale(&self, id: BodyId) -> bool {
        self.drank_stale
            .get(&id)
            .is_some_and(|day| *day + 1 >= self.today())
    }

    /// The millilitres of water in the hollows carried and in those
    /// lying on the ground, now: for the vivarium's count.
    #[must_use]
    pub fn water_held_ml(&self, rules: &Content) -> (u64, u64) {
        let Some(water) = rules.water() else {
            return (0, 0);
        };
        let mut held = (0, 0);
        for item in self.items.values().filter(|i| i.material == water.material) {
            match item.place {
                Place::Carried { .. } => held.0 += u64::from(item.mass_g),
                Place::Ground { .. } => held.1 += u64::from(item.mass_g),
            }
        }
        held
    }

    /// The hollows holding water that lie within `tiles` of `pos` on each
    /// axis, each with its tile, nearest first (ties by id): what a body
    /// there sees as water to drink.
    #[must_use]
    pub fn water_lying_near(&self, pos: Pos, tiles: i32, rules: &Content) -> Vec<(ItemId, Pos)> {
        let Some(water) = rules.water() else {
            return Vec::new();
        };
        let (low, high) = (
            Pos::new(pos.x - tiles, pos.y - tiles).chunk(),
            Pos::new(pos.x + tiles, pos.y + tiles).chunk(),
        );
        let mut out = Vec::new();
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                for i in self.laid_in(crate::map::ChunkPos::new(x, y)) {
                    if i.material != water.material {
                        continue;
                    }
                    if let (Some(at), Some(hollow)) = (i.pos(), i.within)
                        && (at.x - pos.x).abs() <= tiles
                        && (at.y - pos.y).abs() <= tiles
                        && self
                            .item(hollow)
                            .is_some_and(|h| h.hollow_ml > 0 && h.pos() == Some(at))
                    {
                        out.push((hollow, at));
                    }
                }
            }
        }
        out.sort_unstable_by_key(|&(hollow, at)| {
            ((at.x - pos.x).abs().max((at.y - pos.y).abs()), hollow)
        });
        out
    }

    /// The hollows `id` carries that hold water, the lowest id first.
    #[must_use]
    pub fn water_carried(&self, id: BodyId, rules: &Content) -> Vec<ItemId> {
        let (Some(water), Some(body)) = (rules.water(), self.body(id)) else {
            return Vec::new();
        };
        let mut out: Vec<ItemId> = body
            .inventory()
            .filter_map(|i| self.item(i))
            .filter(|i| i.material == water.material)
            .filter_map(|i| i.within)
            .filter(|h| body.has(*h))
            .collect();
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{Hands, SAMPLE_MOVEMENT, SAMPLE_NEEDS, SAMPLE_SPAWNS};
    use crate::map::Map;
    use crate::time::Calendar;
    use crate::{Gauge, Intention, ItemAct};

    /// The materials of the content, the hands' and the water's
    /// placeholders.
    fn rules() -> Content {
        let mut rules = Content::from_ron(
            include_str!("../../../content/materials.ron"),
            SAMPLE_SPAWNS,
            SAMPLE_MOVEMENT,
            SAMPLE_NEEDS,
        )
        .unwrap();
        rules.needs.hands = Hands::placeholders();
        rules.needs.hands.water = Some(Water::placeholders());
        rules.needs.thirst_per_day = 0;
        rules.validate().unwrap();
        rules
    }

    /// Minute ticks; a river along x = 2, a body standing beside it at
    /// (1, 1), grass everywhere else.
    fn by_the_river() -> (World, BodyId) {
        let mut map = Map::filled(32, 8, Terrain::Grass);
        for y in 0..8 {
            map.set(Pos::new(2, y), Terrain::Water);
        }
        let mut world = World::empty(Calendar::new(1, 1440).unwrap(), map);
        let id = world.spawn_body(Pos::new(1, 1));
        (world, id)
    }

    fn act(world: &mut World, rules: &Content, intention: Intention) -> Vec<Event> {
        let mut events = Vec::new();
        world.queue(intention);
        world.advance(1, rules, &mut events);
        events
    }

    /// A hollow folded of `material` in the hands of `id`.
    fn hollow(world: &mut World, rules: &Content, id: BodyId, material: &str) -> ItemId {
        let pos = world.body(id).unwrap().pos();
        let grams = rules.material(material).unwrap().mass_g();
        let item = world.spawn_hollow(material, grams, pos, rules);
        act(world, rules, Intention::PickUp { body: id, item });
        assert!(world.body(id).unwrap().has(item));
        item
    }

    /// `id` puts the river's water in `into`: the gesture's events.
    fn fill(world: &mut World, rules: &Content, id: BodyId, into: ItemId) -> Vec<Event> {
        let mut events = act(
            world,
            rules,
            Intention::PutWater {
                body: id,
                from: Pos::new(2, 1),
                into,
            },
        );
        world.advance(
            u64::from(rules.needs.hands.gesture_minutes),
            rules,
            &mut events,
        );
        events
    }

    /// What a put-in of water among `events` gave: `Err` when none
    /// ended there.
    fn gave(events: &[Event]) -> Result<Option<ItemId>, ()> {
        events
            .iter()
            .find_map(|e| match e {
                Event::Gestured {
                    gesture: Gesture::PutIn,
                    on,
                    gave,
                    ..
                } if on == "water" => Some(*gave),
                _ => None,
            })
            .ok_or(())
    }

    fn thirst(world: &mut World, id: BodyId, points: u32) {
        let index = world.index_of(id).unwrap();
        world.bodies[index].condition.thirst = Gauge::at(points);
    }

    fn drank(events: &[Event]) -> Option<(u32, bool, bool)> {
        events.iter().find_map(|e| match e {
            Event::DrankFrom {
                ml, carried, stale, ..
            } => Some((*ml, *carried, *stale)),
            _ => None,
        })
    }

    #[test]
    fn put_in_with_water_at_a_bank_fills_a_hollow_to_what_an_open_box_carries() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        assert_eq!(world.item(bark).unwrap().hollow_ml(), 4740);
        let events = fill(&mut world, &rules, id, bark);
        let water = gave(&events).unwrap().expect("water in the hollow");
        // Three quarters of 4.74 litres, a gram a millilitre, in the
        // hollow, on the body's load with the bark's 200 g.
        let held = world.item(water).unwrap();
        assert_eq!((held.material(), held.mass_g()), ("water", 3555));
        assert_eq!(held.within(), Some(bark));
        assert_eq!(world.water_ml(bark, &rules), 3555);
        assert_eq!(world.body(id).unwrap().load_g(), 200 + 3555);
        // Water is no food in the arms.
        assert_eq!(world.body(id).unwrap().food_g(), 0);
        // Full: a second put-in gives nothing.
        let events = fill(&mut world, &rules, id, bark);
        assert_eq!(gave(&events), Ok(None));
        assert_eq!(world.water_ml(bark, &rules), 3555);
        // A big leaf's hollow takes a litre and a half.
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: bark,
            },
        );
        let leaf = hollow(&mut world, &rules, id, "butterbur_leaf");
        fill(&mut world, &rules, id, leaf);
        assert_eq!(world.water_ml(leaf, &rules), 1500);
    }

    #[test]
    fn water_goes_in_no_flat_sheet_and_in_no_hollow_that_is_not_tight() {
        let mut rules = rules();
        let (mut world, id) = by_the_river();
        // A bark not folded has no hollow.
        let flat = world.spawn_item("birch_bark", 200, Pos::new(1, 1));
        act(
            &mut world,
            &rules,
            Intention::PickUp {
                body: id,
                item: flat,
            },
        );
        let events = fill(&mut world, &rules, id, flat);
        assert_eq!(gave(&events), Ok(None));
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: flat,
            },
        );
        // A hollow of a stuff the fold leaves with no tightness: the
        // water runs through.
        rules
            .materials
            .iter_mut()
            .find(|m| m.id == "birch_bark")
            .unwrap()
            .tightness = 1;
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        assert_eq!(world.hollow_tightness(bark, &rules), 0);
        let events = fill(&mut world, &rules, id, bark);
        assert_eq!(gave(&events), Ok(None));
        assert_eq!(world.water_ml(bark, &rules), 0);
    }

    #[test]
    fn a_fill_is_refused_away_from_water_with_other_things_in_the_arms_or_where_water_is_no_thing()
    {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        let refused = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::GestureRefused {
                    gesture: Gesture::PutIn,
                    reason,
                    ..
                } => Some(*reason),
                _ => None,
            })
        };
        let put = |from: Pos| Intention::PutWater {
            body: id,
            from,
            into: bark,
        };
        // Grass is no water; the river three tiles off is out of reach.
        assert_eq!(
            refused(&act(&mut world, &rules, put(Pos::new(0, 1)))),
            Some(Refusal::NotWater)
        );
        assert_eq!(
            refused(&act(&mut world, &rules, put(Pos::new(2, 5)))),
            Some(Refusal::OutOfReach)
        );
        // A stone in the arms beside the hollow: the hands are not free.
        let stone = world.spawn_item("pebble", 600, Pos::new(1, 1));
        act(
            &mut world,
            &rules,
            Intention::PickUp {
                body: id,
                item: stone,
            },
        );
        assert_eq!(
            refused(&act(&mut world, &rules, put(Pos::new(2, 1)))),
            Some(Refusal::HandsFull)
        );
        // The stone laid down, and the hollow too: lying within reach, it
        // is filled where it lies.
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: stone,
            },
        );
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: bark,
            },
        );
        let events = fill(&mut world, &rules, id, bark);
        assert!(gave(&events).unwrap().is_some());
        assert_eq!(world.water_ml(bark, &rules), 3555);
        assert_eq!(world.body(id).unwrap().load_g(), 0);
        // Without the content's section, water is no thing.
        let mut dry = rules.clone();
        dry.needs.hands.water = None;
        assert_eq!(
            refused(&act(&mut world, &dry, put(Pos::new(2, 1)))),
            Some(Refusal::Unknown)
        );
    }

    #[test]
    fn water_weighs_on_the_load_and_no_more_goes_in_than_the_body_can_carry() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        // A body that can carry 1.2 kg in all: the bark's 200 g and a
        // litre of water, no more.
        let index = world.index_of(id).unwrap();
        world.bodies[index].condition.size_permille = 60;
        let events = fill(&mut world, &rules, id, bark);
        assert!(gave(&events).unwrap().is_some());
        let body = world.body(id).unwrap();
        assert_eq!(body.capacity_g(&rules.movement), 1200);
        assert_eq!((world.water_ml(bark, &rules), body.load_g()), (1000, 1200));
    }

    #[test]
    fn water_is_a_thing_only_in_its_hollow() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        fill(&mut world, &rules, id, bark);
        let water = world.water_in(bark, &rules).unwrap().id();
        // Laid down, the hollow keeps its water; the water alone is not
        // taken up, nor taken out with the hands.
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: bark,
            },
        );
        assert_eq!(world.item(water).unwrap().pos(), Some(Pos::new(1, 1)));
        assert_eq!(world.water_ml(bark, &rules), 3555);
        assert_eq!(world.water_held_ml(&rules), (0, 3555));
        let events = act(
            &mut world,
            &rules,
            Intention::PickUp {
                body: id,
                item: water,
            },
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Event::ActRefused {
                act: ItemAct::PickUp,
                ..
            }
        )));
        // Taken up, the hollow takes its water along.
        act(
            &mut world,
            &rules,
            Intention::PickUp {
                body: id,
                item: bark,
            },
        );
        assert_eq!(world.body(id).unwrap().load_g(), 3755);
        assert_eq!(world.water_held_ml(&rules), (3555, 0));
        let mut events = act(
            &mut world,
            &rules,
            Intention::TakeOut {
                body: id,
                item: water,
            },
        );
        world.advance(10, &rules, &mut events);
        assert_eq!(world.item(water).unwrap().within(), Some(bark));
        // Poured out, it is gone: nothing lies on the ground.
        let events = act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: water,
            },
        );
        assert!(events.contains(&Event::WaterLost {
            ml: 3555,
            why: Lost::Spilt
        }));
        assert!(world.item(water).is_none());
        assert_eq!(world.body(id).unwrap().load_g(), 200);
        assert!(
            world
                .items_near(Pos::new(1, 1), 2)
                .iter()
                .all(|i| i.material() != "water")
        );
    }

    #[test]
    fn a_body_drinks_from_a_hollow_what_its_thirst_asks_as_far_as_it_holds() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        fill(&mut world, &rules, id, bark);
        // 60 points of thirst, 25 ml a point: a litre and a half.
        thirst(&mut world, id, 60);
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: id,
                hollow: bark,
            },
        );
        assert_eq!(drank(&events), Some((1500, true, false)));
        assert!(events.contains(&Event::BodyDrank {
            body: id,
            at: Pos::new(1, 1)
        }));
        let body = world.body(id).unwrap();
        assert_eq!(body.condition().thirst.points(), 0);
        assert_eq!(body.load_g(), 200 + 2055);
        // Laid down, it is anybody's within reach: a child of 40 % of a
        // grown body drinks 40 % of the millilitres for the same thirst.
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: bark,
            },
        );
        let child = world.spawn_body(Pos::new(1, 2));
        let index = world.index_of(child).unwrap();
        world.bodies[index].condition.size_permille = 400;
        thirst(&mut world, child, 50);
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: child,
                hollow: bark,
            },
        );
        assert_eq!(drank(&events), Some((500, false, false)));
        assert_eq!(world.body(child).unwrap().condition().thirst.points(), 0);
        // 1,555 ml left for a body parched: it empties the hollow and
        // stays thirsty of the rest.
        thirst(&mut world, id, 100);
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: id,
                hollow: bark,
            },
        );
        assert_eq!(drank(&events), Some((1555, false, false)));
        assert_eq!(world.body(id).unwrap().condition().thirst.points(), 37);
        assert_eq!(world.water_ml(bark, &rules), 0);
        assert!(world.water_in(bark, &rules).is_none());
        // Empty: refused. And out of reach: refused.
        let refused = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::DrinkRefused { reason, .. } => Some(*reason),
                _ => None,
            })
        };
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: id,
                hollow: bark,
            },
        );
        assert_eq!(refused(&events), Some(Refusal::NotWater));
        let far = world.spawn_body(Pos::new(20, 5));
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: far,
                hollow: bark,
            },
        );
        assert!(refused(&events).is_some());
    }

    #[test]
    fn a_hollow_loses_water_by_its_tightness_each_journee_and_a_leaf_tears_with_its_water() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        fill(&mut world, &rules, id, bark);
        act(
            &mut world,
            &rules,
            Intention::Drop {
                body: id,
                item: bark,
            },
        );
        let leaf = hollow(&mut world, &rules, id, "butterbur_leaf");
        fill(&mut world, &rules, id, leaf);
        assert_eq!(world.hollow_tightness(bark, &rules), 8);
        assert_eq!(world.hollow_tightness(leaf, &rules), 4);
        // The next journée starts: the bark lost 8 % (two points short of
        // 10, 40 thousandths each).
        let mut events = Vec::new();
        let to_dawn = 1440 - world.tick().0 % 1440;
        world.advance(to_dawn, &rules, &mut events);
        assert_eq!(world.water_ml(bark, &rules), 3555 - 285);
        assert!(events.contains(&Event::WaterLost {
            ml: 285,
            why: Lost::Leaked
        }));
        // The leaf, in the arms: 24 % gone; a journée later it has torn,
        // and its water is gone with it.
        assert_eq!(world.water_ml(leaf, &rules), 1500 - 360);
        assert_eq!(world.body(id).unwrap().load_g(), 50 + 1140);
        events.clear();
        world.advance(1440, &rules, &mut events);
        assert!(world.item(leaf).is_none());
        assert!(events.contains(&Event::WaterLost {
            ml: 1140,
            why: Lost::Torn
        }));
        assert_eq!(world.body(id).unwrap().load_g(), 0);
        assert_eq!(world.water_held_ml(&rules), (0, 3270 - 262));
    }

    #[test]
    fn water_kept_two_journees_is_stale_and_fresh_water_poured_on_it_is_as_old() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        fill(&mut world, &rules, id, bark);
        assert!(!world.water_is_stale(bark, &rules));
        let mut events = Vec::new();
        world.advance(2 * 1440, &rules, &mut events);
        assert!(world.water_is_stale(bark, &rules));
        // Told once, at the start of the first journée that finds it so.
        world.advance(2 * 1440, &rules, &mut events);
        let told = events
            .iter()
            .filter(|e| matches!(e, Event::WaterStale { hollow, .. } if *hollow == bark))
            .count();
        assert_eq!(told, 1);
        // Fresh water on top: one water, still stale.
        let events = fill(&mut world, &rules, id, bark);
        assert!(gave(&events).unwrap().is_some());
        assert_eq!(world.water_ml(bark, &rules), 3555);
        assert!(world.water_is_stale(bark, &rules));
        // Drunk, it is told stale to the world alone, and remembered of
        // the body for today's and tomorrow's draws.
        thirst(&mut world, id, 40);
        let events = act(
            &mut world,
            &rules,
            Intention::DrinkFrom {
                body: id,
                hollow: bark,
            },
        );
        assert_eq!(drank(&events), Some((1000, true, true)));
        assert!(world.drank_stale(id));
        world.advance(1440, &rules, &mut Vec::new());
        assert!(world.drank_stale(id));
        world.advance(1440, &rules, &mut Vec::new());
        assert!(!world.drank_stale(id));
    }

    #[test]
    fn food_and_water_share_a_hollows_room() {
        let rules = rules();
        let (mut world, id) = by_the_river();
        let bark = hollow(&mut world, &rules, id, "birch_bark");
        // Empty, the hollow keeps 2,370 g of loose food; with its water,
        // what the quarter left of its volume keeps.
        assert_eq!(world.hollow_room_g(bark, &rules), 2370);
        fill(&mut world, &rules, id, bark);
        assert_eq!(world.hollow_room_g(bark, &rules), 2370 - 1777);
        assert_eq!(world.water_room_ml(bark, &rules), 0);
    }
}
