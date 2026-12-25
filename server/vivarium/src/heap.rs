//! The heap measured (25 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-possession-et-valeur-2026-12-25.md`,
//! its lot 1): one measuring tool, four readings, by season.
//!
//! 1. **Who eats each heap.** Every gram of food laid where its layer
//!    sleeps is followed by who laid it (a heap several laid into is
//!    mixed: what leaves it leaves each one's share in proportion, a
//!    simplification, named). What is eaten off it, or taken up from it,
//!    goes to the layer, to one the layer feeds
//!    ([`Brains::feeds`]), to one of the layer's campement, or to
//!    anyone else; and whether the eater had seen a laying into it (the
//!    provisional rule's own memory). What rots too. What is taken up
//!    from a heap is followed into the arms with its shares: eaten there
//!    it is eaten of the heap, laid again it is no new laying.
//! 2. **« What I left, I find again »**, the expectation in shadow
//!    ([`sim::brain::heap`]): each grown mind's lived gaps at each
//!    season's end.
//! 3. **What is carried.** Each grown body's kilograms at dawn and at
//!    dusk, by class (loose food in its arms, food in a hollow, whole
//!    things), and its minutes awake under its load, still and walking,
//!    by bands of five kilograms. A baby on its back is no load of the
//!    world's yet.
//! 4. **What the weighing would have counted with the true load**
//!    ([`Brains::load_weighed`]).
//!
//! It reads the world's truth, the brains and the events: a run gives
//! the same world with it as without it, and nothing here is given to a
//! mind.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::brain::heap::LoadWeighed;
use sim::content::Content;
use sim::{BodyId, Event, ItemId, World};

use crate::Person;

/// The classes of who eats a heap, against who laid it.
const CLASSES: [&str; 5] = ["layer", "fed_by_layer", "same_camp", "other", "layer_dead"];
/// Whether the eater had seen a laying into the heap.
const SEEN: [&str; 3] = ["remembers_seeing", "saw_once", "never_saw"];
/// The bands of load, in kilograms.
const BANDS: [&str; 6] = ["0", "0-5", "5-10", "10-15", "15-20", "20+"];

/// A heap lying where its layers sleep.
#[derive(Debug, Clone, Default)]
struct Heap {
    material: String,
    /// The grams of it by who laid them.
    shares: Vec<(BodyId, u64)>,
    /// Who ever remembered seeing another lay into it.
    saw: BTreeSet<BodyId>,
}

/// What became of the food laid, in kilojoules.
#[derive(Debug, Clone, Copy, Default)]
struct Flow {
    layings: u64,
    laid: u64,
    /// Eaten off the heap, by class and by what the eater had seen.
    eaten: [[u64; 3]; 5],
    /// Taken up from it, by class.
    taken: [u64; 5],
    rotted: u64,
    /// Gone otherwise (the world's own).
    other: u64,
}

impl Flow {
    fn add(&mut self, o: &Flow) {
        self.layings += o.layings;
        self.laid += o.laid;
        for (a, b) in self.eaten.iter_mut().zip(o.eaten) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
        for (x, y) in self.taken.iter_mut().zip(o.taken) {
            *x += y;
        }
        self.rotted += o.rotted;
        self.other += o.other;
    }

    fn json(&self) -> Value {
        let eaten: u64 = self.eaten.iter().flatten().sum();
        let named = |row: &[u64], names: &[&str]| {
            names
                .iter()
                .zip(row)
                .map(|(n, v)| ((*n).to_owned(), json!(v)))
                .collect::<serde_json::Map<String, Value>>()
        };
        let by_class: Vec<u64> = self.eaten.iter().map(|r| r.iter().sum()).collect();
        let mut seen = [0_u64; 3];
        for row in self.eaten.iter().skip(1) {
            for (s, v) in seen.iter_mut().zip(row) {
                *s += v;
            }
        }
        json!({
            "layings": self.layings,
            "laid_kj": self.laid,
            "eaten_kj": eaten,
            "eaten_by_kj": named(&by_class, &CLASSES),
            "eaten_by_others_seen_kj": named(&seen, &SEEN),
            "eaten_detail_kj": CLASSES.iter().zip(self.eaten).map(|(c, row)| {
                ((*c).to_owned(), Value::Object(named(&row, &SEEN)))
            }).collect::<serde_json::Map<String, Value>>(),
            "taken_up_kj": self.taken.iter().sum::<u64>(),
            "taken_up_by_kj": named(&self.taken, &CLASSES),
            "rotted_kj": self.rotted,
            "gone_otherwise_kj": self.other,
        })
    }
}

/// What the grown carried over a season.
#[derive(Debug, Clone, Copy, Default)]
struct Carried {
    /// At dawn and at dusk: the grown counted, their grams loose in
    /// arms, in a hollow, of whole things, and those over ten kilograms.
    at: [[u64; 5]; 2],
    /// The most carried by one of them at dawn or dusk, in grams.
    most: u64,
    /// Ticks awake under load, still and walking, by band.
    ticks: [[u64; 6]; 2],
}

/// One line of the story of a layer's heaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Line {
    day: u64,
    /// 0 laid, 1 eaten, 2 taken up, 3 rotted.
    what: u8,
    who: BodyId,
}

/// The measure of a run.
#[derive(Debug, Clone, Default)]
pub struct HeapProbe {
    heaps: BTreeMap<ItemId, Heap>,
    /// By (season from 0, tribe of the layer).
    flows: BTreeMap<(u64, u8), Flow>,
    /// By layer, the whole run.
    layers: BTreeMap<BodyId, Flow>,
    /// By layer: kilojoules by day, what and who, with the first minute
    /// after dawn it happened.
    lines: BTreeMap<BodyId, BTreeMap<Line, (u64, u64)>>,
    carried: BTreeMap<u64, Carried>,
    /// Seasons closed: its number, its day, and what was read then.
    left: Vec<Value>,
    load: Vec<(u64, LoadWeighed)>,
    season: u64,
    dawn_tick: u64,
    last_day: u64,
    /// By grown body, at each dawn: the journée, the food it remembers
    /// laid as it last saw it, and what it saw missing of it since its
    /// birth, kilojoules.
    seen: BTreeMap<BodyId, Vec<(u64, u64, u64)>>,
    /// The season each journée sampled was of.
    seen_seasons: BTreeMap<u64, u64>,
}

fn kj(content: &Content, material: &str, grams: u64) -> u64 {
    content
        .material(material)
        .and_then(|m| m.food)
        .map_or(0, |f| {
            u64::from(f.energy_kj(u32::try_from(grams).unwrap_or(u32::MAX)))
        })
}

/// `grams` leaving `heap`, each layer's share in proportion.
fn leave(heap: &mut Heap, grams: u64) -> Vec<(BodyId, u64)> {
    let total: u64 = heap.shares.iter().map(|s| s.1).sum();
    let grams = grams.min(total);
    if total == 0 || grams == 0 {
        return Vec::new();
    }
    let mut out: Vec<(BodyId, u64)> = heap
        .shares
        .iter()
        .map(|&(who, g)| (who, grams * g / total))
        .collect();
    // What the whole divisions left goes to the largest share.
    let rest = grams - out.iter().map(|o| o.1).sum::<u64>();
    if let Some(i) = (0..out.len()).max_by_key(|&i| (heap.shares[i].1, usize::MAX - i)) {
        out[i].1 = (out[i].1 + rest).min(heap.shares[i].1);
    }
    for (share, o) in heap.shares.iter_mut().zip(&out) {
        share.1 -= o.1.min(share.1);
    }
    out.retain(|o| o.1 > 0);
    out
}

impl HeapProbe {
    fn class(brains: &Brains, world: &World, layer: BodyId, eater: BodyId) -> usize {
        if eater == layer {
            return 0;
        }
        let alive = world
            .body(layer)
            .is_some_and(|b| b.condition().vitality.points() > 0);
        let (Some(l), true) = (brains.mind(layer), alive) else {
            return 4;
        };
        if brains.feeds(layer, eater) {
            return 1;
        }
        let camp = brains.hearth_camp(l.home());
        if brains
            .mind(eater)
            .is_some_and(|e| brains.hearth_camp(e.home()) == camp)
        {
            2
        } else {
            3
        }
    }

    fn note(
        &mut self,
        (layer, tribe): (BodyId, u8),
        line: Line,
        minute: u64,
        kj: u64,
        f: impl Fn(&mut Flow),
    ) {
        f(self.flows.entry((self.season, tribe)).or_default());
        f(self.layers.entry(layer).or_default());
        let l = self
            .lines
            .entry(layer)
            .or_default()
            .entry(line)
            .or_insert((minute, 0));
        l.1 += kj;
    }

    /// A tick's events, after the brains thought.
    #[allow(clippy::too_many_lines)]
    pub fn tick(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        events: &[Event],
        people: &BTreeMap<BodyId, Person>,
    ) {
        let tick = world.tick().0;
        let per_day = world.calendar().ticks_per_day().max(1);
        let day = tick / per_day;
        self.last_day = day;
        let tribe = |b: BodyId| people.get(&b).map_or(0, |p| p.tribe);
        let ate: BTreeSet<(BodyId, ItemId)> = events
            .iter()
            .filter_map(|e| match e {
                Event::BodyAte { body, item, .. } => Some((*body, *item)),
                _ => None,
            })
            .collect();
        let mut moved: BTreeSet<BodyId> = BTreeSet::new();
        let (mut dawn, mut dusk) = (false, false);
        let mut eaten_out: Vec<ItemId> = Vec::new();
        // What rots is told gone, then told spoiled: read at its spoiling.
        let spoiled: BTreeSet<ItemId> = events
            .iter()
            .filter_map(|e| match e {
                Event::Spoiled { item, .. } => Some(*item),
                _ => None,
            })
            .collect();
        for event in events {
            let minute = (tick.saturating_sub(self.dawn_tick)) * 1440 / per_day;
            match event {
                Event::DayStarted { .. } => {
                    self.dawn_tick = tick;
                    dawn = true;
                }
                Event::NightFell { .. } => dusk = true,
                Event::BodyMoved { body, .. } => {
                    moved.insert(*body);
                }
                Event::ItemAdded {
                    item,
                    material,
                    mass_g,
                    by: Some(by),
                    ..
                } if !self.heaps.contains_key(item) && brains.laid_heap(*by, *item) => {
                    let grams = u64::from(*mass_g);
                    let heap = self.heaps.entry(*item).or_default();
                    heap.material.clone_from(material);
                    heap.shares.push((*by, grams));
                    heap.saw
                        .extend(people.keys().filter(|&&p| brains.saw_laid(p, *item)));
                    let e = kj(content, material, grams);
                    let line = Line {
                        day,
                        what: 0,
                        who: *by,
                    };
                    self.note((*by, tribe(*by)), line, minute, e, |f| {
                        f.layings += 1;
                        f.laid += e;
                    });
                }
                // Laid again, what was taken up from a heap keeps the
                // shares of who first laid it: no new laying.
                Event::ItemAdded {
                    item, by: Some(_), ..
                } => {
                    if let Some(heap) = self.heaps.get_mut(item) {
                        heap.saw
                            .extend(people.keys().filter(|&&p| brains.saw_laid(p, *item)));
                    }
                }
                Event::Joined {
                    item,
                    into,
                    material,
                    laid_g,
                    by,
                    ..
                } => {
                    let gone = self.heaps.remove(item);
                    if gone.is_none()
                        && !self.heaps.contains_key(into)
                        && !brains.laid_heap(*by, *into)
                    {
                        continue;
                    }
                    let heap = self.heaps.entry(*into).or_default();
                    heap.material.clone_from(material);
                    heap.saw
                        .extend(people.keys().filter(|&&p| brains.saw_laid(p, *into)));
                    if let Some(gone) = gone {
                        // A heap poured into another: its shares follow.
                        heap.shares.extend(gone.shares);
                        heap.saw.extend(gone.saw);
                        continue;
                    }
                    let grams = u64::from(*laid_g);
                    if let Some(s) = heap.shares.iter_mut().find(|s| s.0 == *by) {
                        s.1 += grams;
                    } else {
                        heap.shares.push((*by, grams));
                    }
                    let e = kj(content, material, grams);
                    let line = Line {
                        day,
                        what: 0,
                        who: *by,
                    };
                    self.note((*by, tribe(*by)), line, minute, e, |f| {
                        f.layings += 1;
                        f.laid += e;
                    });
                }
                Event::BodyAte {
                    body, item, grams, ..
                } => {
                    let Some(heap) = self.heaps.get_mut(item) else {
                        continue;
                    };
                    let seen = if brains.saw_laid(*body, *item) {
                        heap.saw.insert(*body);
                        0
                    } else if heap.saw.contains(body) {
                        1
                    } else {
                        2
                    };
                    let material = heap.material.clone();
                    for (layer, g) in leave(heap, u64::from(*grams)) {
                        let class = Self::class(brains, world, layer, *body);
                        let e = kj(content, &material, g);
                        let line = Line {
                            day,
                            what: 1,
                            who: *body,
                        };
                        self.note((layer, tribe(layer)), line, minute, e, |f| {
                            f.eaten[class][seen] += e;
                        });
                    }
                }
                Event::ItemChanged {
                    item, lost_g, by, ..
                } => {
                    if by.is_some_and(|b| ate.contains(&(b, *item))) {
                        continue;
                    }
                    self.gone(
                        (world, brains, content),
                        (*item, Some(u64::from(*lost_g))),
                        *by,
                        (day, minute),
                        &tribe,
                    );
                }
                Event::ItemRemoved { item, by: None, .. } if spoiled.contains(item) => {}
                Event::ItemRemoved { item, by, .. } => {
                    if world.item(*item).is_none() && by.is_some_and(|b| ate.contains(&(b, *item)))
                    {
                        // Eaten to the last of it: the world tells its
                        // last bite after this, so it leaves the ledger
                        // once the tick's events are read.
                        eaten_out.push(*item);
                    } else {
                        // Taken up (a bite of it eaten the same tick or
                        // not), or gone by the world's own.
                        self.gone(
                            (world, brains, content),
                            (*item, None),
                            *by,
                            (day, minute),
                            &tribe,
                        );
                    }
                }
                Event::Spoiled { item, grams, .. } => {
                    let Some(mut heap) = self.heaps.remove(item) else {
                        continue;
                    };
                    let material = heap.material.clone();
                    for (layer, g) in leave(&mut heap, u64::from(*grams)) {
                        let e = kj(content, &material, g);
                        let line = Line {
                            day,
                            what: 3,
                            who: layer,
                        };
                        self.note((layer, tribe(layer)), line, minute, e, |f| f.rotted += e);
                    }
                }
                _ => {}
            }
        }
        for item in eaten_out {
            self.heaps.remove(&item);
        }
        self.loads(world, &moved, (dawn, dusk));
        if dawn {
            self.seen_seasons.insert(day, self.season);
            for b in world.bodies() {
                if b.condition().vitality.points() == 0 || world.age_milli(b) < 16_000 {
                    continue;
                }
                if let Some(m) = brains.left_measure(content, b.id()) {
                    self.seen
                        .entry(b.id())
                        .or_default()
                        .push((day, m.heaps_kj, m.melt_kj));
                }
            }
        }
    }

    /// Grams left a heap otherwise than eaten: taken up by `by`, or the
    /// world's own (`grams`: none, all of it). What is taken up is
    /// followed into the arms with the shares of who laid it.
    fn gone(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        (item, grams): (ItemId, Option<u64>),
        by: Option<BodyId>,
        (day, minute): (u64, u64),
        tribe: &impl Fn(BodyId) -> u8,
    ) {
        let Some(heap) = self.heaps.get_mut(&item) else {
            return;
        };
        let material = heap.material.clone();
        let saw = heap.saw.clone();
        let held = by.is_some()
            && world
                .item(item)
                .is_some_and(|i| matches!(i.place(), sim::Place::Carried { .. }));
        // Taken up whole, it is the same thing in the arms: its shares
        // stay with it.
        let shares = if held && grams.is_none() {
            heap.shares.clone()
        } else {
            leave(heap, grams.unwrap_or(u64::MAX))
        };
        if grams.is_none() && !held {
            self.heaps.remove(&item);
        }
        // A handful taken is a new thing in the taker's arms: the one of
        // that food not followed yet, else one followed already.
        if let (Some(b), Some(_)) = (by, grams) {
            let carried: Vec<ItemId> = world
                .body(b)
                .map(|body| {
                    body.inventory()
                        .filter(|i| world.item(*i).is_some_and(|it| it.material() == material))
                        .collect()
                })
                .unwrap_or_default();
            let part = carried
                .iter()
                .find(|i| !self.heaps.contains_key(i))
                .or(carried.first());
            if let Some(&part) = part {
                let into = self.heaps.entry(part).or_default();
                into.material.clone_from(&material);
                into.saw.extend(saw);
                for &(who, g) in &shares {
                    if let Some(s) = into.shares.iter_mut().find(|s| s.0 == who) {
                        s.1 += g;
                    } else {
                        into.shares.push((who, g));
                    }
                }
            }
        }
        for (layer, g) in shares {
            let e = kj(content, &material, g);
            let class = by.map(|b| Self::class(brains, world, layer, b));
            // Taken up by someone; else gone by the world's own, told
            // with what rots.
            let line = Line {
                day,
                what: if by.is_some() { 2 } else { 3 },
                who: by.unwrap_or(layer),
            };
            self.note((layer, tribe(layer)), line, minute, e, |f| match class {
                Some(c) => f.taken[c] += e,
                None => f.other += e,
            });
        }
    }

    /// What the grown carry this tick, and at dawn and dusk.
    fn loads(&mut self, world: &World, moved: &BTreeSet<BodyId>, (dawn, dusk): (bool, bool)) {
        let season = self.carried.entry(self.season).or_default();
        for b in world.bodies() {
            let c = b.condition();
            if c.vitality.points() == 0 || world.age_milli(b) < 16_000 {
                continue;
            }
            let load = u64::from(b.load_g());
            for (k, now) in [dawn, dusk].into_iter().enumerate() {
                if !now {
                    continue;
                }
                let (food, stowed) = (u64::from(b.food_g()), u64::from(b.stowed_g()));
                let at = &mut season.at[k];
                at[0] += 1;
                at[1] += food.saturating_sub(stowed);
                at[2] += stowed;
                at[3] += load.saturating_sub(food);
                at[4] += u64::from(load > 10_000);
                season.most = season.most.max(load);
            }
            if c.asleep {
                continue;
            }
            let band = if load == 0 {
                0
            } else {
                usize::try_from(load / 5000).unwrap_or(4).min(4) + 1
            };
            season.ticks[usize::from(moved.contains(&b.id()))][band] += 1;
        }
    }

    /// A season ended on `day`: what each grown mind lived of what it
    /// left, and what the weighings would have counted.
    pub fn season_ended(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        day: u64,
        people: &BTreeMap<BodyId, Person>,
    ) {
        let mut persons = Vec::new();
        let (mut with, mut shares) = (0_u64, Vec::new());
        let mut found = [0_u64; 3];
        for b in world.bodies() {
            if b.condition().vitality.points() == 0 || world.age_milli(b) < 16_000 {
                continue;
            }
            let Some(m) = brains.left_measure(content, b.id()) else {
                continue;
            };
            found[0] += u64::from(m.found.whole);
            found[1] += u64::from(m.found.less);
            found[2] += u64::from(m.found.gone);
            // The mean of its last gaps a thing (lot 1's display).
            let n = u64::try_from(m.items.len()).unwrap_or(0);
            let share = (n > 0).then(|| 1000 - m.items.iter().sum::<u64>().min(n * 1000) / n);
            if let Some(share) = share {
                with += 1;
                shares.push(share);
            }
            let outcomes: Vec<Value> = m
                .outcomes
                .iter()
                .map(|o| {
                    json!([
                        o.day,
                        o.counted_kj,
                        o.there_kj,
                        o.came,
                        o.since,
                        o.thing.0,
                        o.thing.1
                    ])
                })
                .collect();
            persons.push(json!({
                "id": b.id().0,
                "name": people.get(&b.id()).map_or("", |p| p.name.as_str()),
                "tribe": people.get(&b.id()).map_or(0, |p| p.tribe),
                "will": m.will,
                "gaps_permille": m.items,
                "found_share_permille": share,
                "worst_gap_permille": m.items.iter().max(),
                "found_whole": m.found.whole,
                "found_less": m.found.less,
                "found_gone": m.found.gone,
                "return_gaps_permille": m.gaps,
                "return_gaps_where_it_sleeps_permille": m.places[0],
                "return_gaps_elsewhere_permille": m.places[1],
                "returns": [m.returns.whole, m.returns.less, m.returns.gone],
                "hope_a_things_by_the_usual_permille": m.hope[3],
                "hope_b_things_mean_permille": share,
                "hope_c_returns_by_the_usual_permille": m.hope[0],
                "hope_c_where_it_sleeps_permille": m.hope[1],
                "hope_c_elsewhere_permille": m.hope[2],
                "counted_gaps_permille": m.counted_gaps,
                "hope_counted_by_the_usual_permille": m.counted_hope,
                "moments_lived": m.moments_lived,
                "moments_held_counted": m.moments_held.0,
                "moments_held_most_kj": m.moments_held.1,
                "outcomes_day_counted_there_came_since_thing": outcomes,
            }));
        }
        shares.sort_unstable();
        let at = |q: usize| {
            shares
                .get((shares.len().saturating_sub(1)) * q / 100)
                .copied()
        };
        let bands = [0, 250, 500, 750, 900, 1000, 1001];
        let hist: Vec<u64> = bands
            .windows(2)
            .map(|w| {
                u64::try_from(shares.iter().filter(|&&s| s >= w[0] && s < w[1]).count())
                    .unwrap_or(0)
            })
            .collect();
        self.left.push(json!({
            "season": self.season,
            "day": day,
            "grown": persons.len(),
            "with_a_finding": with,
            "found_share_permille": {
                "tenth": at(10), "median": at(50), "ninth": at(90),
                "under_250": hist[0], "250_to_500": hist[1], "500_to_750": hist[2],
                "750_to_900": hist[3], "900_to_1000": hist[4], "whole": hist[5],
            },
            "findings_since_birth_of_the_living": {
                "whole": found[0], "less": found[1], "gone": found[2],
            },
            "persons": persons,
        }));
        self.load.push((self.season, brains.load_weighed()));
        self.season += 1;
    }

    /// What each grown mind saw its heaps lose, journée by journée (a
    /// display): by season, the journées of a grown body that woke
    /// remembering food laid, those it saw some missing on, and the share
    /// missing of what it remembered at dawn; and each body's journées.
    fn seen_json(&self, people: &BTreeMap<BodyId, Person>) -> Value {
        // By season: the shares lost, in thousandths, and
        // the kilojoules remembered at dawn and seen missing.
        let mut seasons: BTreeMap<u64, (Vec<u64>, u64, u64)> = BTreeMap::new();
        let mut persons = Vec::new();
        for (id, dawns) in &self.seen {
            let mut days = Vec::new();
            for w in dawns.windows(2) {
                let ((day, held, before), (_, _, after)) = (w[0], w[1]);
                let lost = after.saturating_sub(before);
                days.push(json!([day, held, lost]));
                if held == 0 {
                    continue;
                }
                let of = self.seen_seasons.get(&day).copied().unwrap_or(0);
                let season = seasons.entry(of).or_default();
                season.0.push((lost * 1000 / held).min(1000));
                season.1 += held;
                season.2 += lost;
            }
            persons.push(json!({
                "id": id.0,
                "name": people.get(id).map_or("", |p| p.name.as_str()),
                "tribe": people.get(id).map_or(0, |p| p.tribe),
                "days_day_remembered_kj_seen_missing_kj": days,
            }));
        }
        let by_season: Vec<Value> = seasons
            .into_iter()
            .map(|(season, (mut shares, held, lost))| {
                shares.sort_unstable();
                let at = |q: usize| {
                    shares
                        .get((shares.len().saturating_sub(1)) * q / 100)
                        .copied()
                };
                json!({
                    "season": season,
                    "body_days_remembering_food_laid": shares.len(),
                    "body_days_seeing_some_missing": shares.iter().filter(|&&s| s > 0).count(),
                    "share_missing_permille": {
                        "median": at(50), "three_quarters": at(75), "ninth": at(90),
                    },
                    "remembered_at_dawn_kj": held,
                    "seen_missing_kj": lost,
                })
            })
            .collect();
        json!({ "by_season": by_season, "persons": persons })
    }

    /// The run ended: a season under way is read as it stands.
    pub fn finish(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        people: &BTreeMap<BodyId, Person>,
    ) {
        let open = self.flows.keys().any(|k| k.0 == self.season)
            || self
                .carried
                .get(&self.season)
                .is_some_and(|c| c.at[0][0] > 0);
        if open {
            self.season_ended((world, brains, content), self.last_day, people);
        }
    }

    /// Its block of the JSON.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn json(&self, people: &BTreeMap<BodyId, Person>, ticks_per_day: u64) -> Value {
        let name = |b: BodyId| people.get(&b).map_or("", |p| p.name.as_str()).to_owned();
        let mut total = Flow::default();
        let mut tribes: BTreeMap<u8, Flow> = BTreeMap::new();
        let mut seasons = Vec::new();
        for (&(season, tribe), f) in &self.flows {
            total.add(f);
            tribes.entry(tribe).or_default().add(f);
            let mut v = f.json();
            v["season"] = json!(season);
            v["tribe"] = json!(tribe);
            seasons.push(v);
        }
        let minutes = |ticks: u64| ticks * 1440 / ticks_per_day.max(1);
        let carried: Vec<Value> = self
            .carried
            .iter()
            .map(|(season, c)| {
                let at = |k: usize| {
                    json!({
                        "grown": c.at[k][0],
                        "loose_food_in_arms_g": c.at[k][1],
                        "food_in_a_hollow_g": c.at[k][2],
                        "whole_things_g": c.at[k][3],
                        "over_10_kg": c.at[k][4],
                    })
                };
                let band = |k: usize| {
                    BANDS
                        .iter()
                        .zip(c.ticks[k])
                        .map(|(b, t)| ((*b).to_owned(), json!(minutes(t))))
                        .collect::<serde_json::Map<String, Value>>()
                };
                json!({
                    "season": season,
                    "at_dawn": at(0),
                    "at_dusk": at(1),
                    "most_g": c.most,
                    "still_minutes_by_kg": band(0),
                    "walking_minutes_by_kg": band(1),
                })
            })
            .collect();
        let mut before = LoadWeighed::default();
        let load: Vec<Value> = self
            .load
            .iter()
            .map(|&(season, l)| {
                let v = json!({
                    "season": season,
                    "weighings": l.lists - before.lists,
                    "carrying": l.carrying - before.carrying,
                    "winner_as_counted_millionths": l.counted - before.counted,
                    "winner_under_its_load_millionths": l.loaded - before.loaded,
                    "another_list_wins_under_its_load": l.flips - before.flips,
                });
                before = l;
                v
            })
            .collect();
        // The layers, the most laid first, each with who ate its heaps.
        let mut layers: Vec<(&BodyId, &Flow)> = self.layers.iter().collect();
        layers.sort_by_key(|(id, f)| (std::cmp::Reverse(f.laid), **id));
        let layers: Vec<Value> = layers
            .iter()
            .take(12)
            .map(|(id, f)| {
                let mut v = f.json();
                v["id"] = json!(id.0);
                v["name"] = json!(name(**id));
                v["tribe"] = json!(people.get(id).map_or(0, |p| p.tribe));
                let mut by: BTreeMap<(u8, BodyId), u64> = BTreeMap::new();
                let lines = self.lines.get(id);
                for (line, &(_, kj)) in lines.into_iter().flatten() {
                    *by.entry((line.what, line.who)).or_default() += kj;
                }
                v["by_whom_kj"] = by
                    .iter()
                    .filter(|((what, _), _)| *what == 1 || *what == 2)
                    .map(|(&(what, who), kj)| {
                        json!({
                            "what": if what == 1 { "eaten" } else { "taken_up" },
                            "who": who.0, "name": name(who), "kj": kj,
                        })
                    })
                    .collect();
                v
            })
            .collect();
        // The story: the layer that laid the most, its heaps line by line.
        let story = self
            .layers
            .iter()
            .max_by_key(|(id, f)| (f.laid, std::cmp::Reverse(**id)))
            .and_then(|(id, _)| self.lines.get(id).map(|l| (id, l)))
            .map(|(id, lines)| {
                json!({
                    "id": id.0,
                    "name": name(*id),
                    "lines": lines.iter().map(|(l, &(minute, kj))| {
                        let what = ["laid", "eaten", "taken_up", "rotted_or_gone"][usize::from(l.what.min(3))];
                        json!([l.day, minute, what, l.who.0, name(l.who), kj])
                    }).collect::<Vec<Value>>(),
                })
            });
        json!({
            "note": "kJ laid where its layer sleeps, followed by who laid them; eaten_by: against the layer; seen: whether the eater had seen a laying into the heap; minutes: game minutes of a 24-hour journée; millionths: of a day of need",
            "total": total.json(),
            "by_tribe": tribes.iter().map(|(t, f)| {
                let mut v = f.json();
                v["tribe"] = json!(t);
                v
            }).collect::<Vec<Value>>(),
            "by_season_and_tribe": seasons,
            "left_found_again": self.left,
            "heaps_seen": self.seen_json(people),
            "carried": carried,
            "load_weighed": load,
            "layers": layers,
            "story": story,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edge the runs cannot show: what leaves a mixed heap leaves
    /// each layer's share in proportion, to the gram, and never more than
    /// it holds.
    #[test]
    fn what_leaves_a_mixed_heap_leaves_each_share_in_proportion() {
        let mut heap = Heap {
            material: "berries".to_owned(),
            shares: vec![(BodyId(1), 300), (BodyId(2), 100)],
            saw: BTreeSet::new(),
        };
        assert_eq!(leave(&mut heap, 101), [(BodyId(1), 76), (BodyId(2), 25)]);
        assert_eq!(heap.shares, [(BodyId(1), 224), (BodyId(2), 75)]);
        let all = leave(&mut heap, u64::MAX);
        assert_eq!(all, [(BodyId(1), 224), (BodyId(2), 75)]);
        assert_eq!(leave(&mut heap, 5), []);
    }
}
