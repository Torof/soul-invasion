//! The news of a home left (N8, 3 December 2026; the project lead: "transformer
//! en mémoire et en apprentissage, et plus en souffler"). One who left a
//! home believes those it saw stay there alive, where it saw them last,
//! until it learns otherwise: before, a death there was known at once to
//! the weighing of its ties ([`super::ties_now`]).
//!
//! - **Who has a death to learn**: at a death, each body whose ties weigh
//!   the dead (those it saw stay at the home it left, its spouse, its
//!   child, the mother of its child) and that does not know it yet.
//! - **Who knows it**: who saw the body lying (awake, within its sight,
//!   at the death or from a fire), who found it, who was told it.
//! - **How it is learnt**: by seeing the body, by finding it (the search,
//!   B20), or told at a fire by one who knows it (the channel the
//!   widowed learn by, #408 and #414, opened to every tie: what is told
//!   is heard by all who sit there).
//!
//! Lightness: a few dozen deaths a run, each with its knowers; checked at
//! the turn for those still to learn, and at each fire. A body a beast
//! killed is kept by its chunk and seen by who looks over that chunk
//! ([`beast_dead_in_sight`]): before (7 December 2026), every body awake
//! was asked at every tick whether it saw it, 4.5 % of a sixth cycle for
//! one body nobody passed.

use std::collections::{BTreeMap, BTreeSet};

use super::{Brains, Mind, News, learning, sight_at, within};
use crate::content::Content;
use crate::map::ChunkPos;
use crate::memory::{Clue, Store};
use crate::{Body, BodyId, Death, Event, ItemId, Place, Pos, World};

/// A death learnt by one whose ties weighed the dead (N8): who, the
/// dead, how, and how long after the death.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeathLearnt {
    /// Who learnt it.
    pub body: BodyId,
    /// The dead.
    pub dead: BodyId,
    /// Told at a fire (or by a finder), else seen.
    pub told: bool,
    /// The ticks between the death and the learning.
    pub after: u64,
}

/// The deaths still to learn and who knows each (N8).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Deaths {
    /// (who, the dead, the tick of the death): a death its ties weigh, not
    /// learnt yet.
    pub(super) unheard: Vec<(BodyId, BodyId, u64)>,
    /// By the dead, who knows the death.
    known: BTreeMap<BodyId, BTreeSet<BodyId>>,
    /// The deaths learnt, in order.
    pub(super) learnt: Vec<DeathLearnt>,
    /// The bodies a beast killed still lying (5 December 2026), by the
    /// chunk they lie in (7 December 2026): each one's corpse, what its
    /// death reads as, and who saw it already.
    beast: BTreeMap<ChunkPos, Vec<BeastDead>>,
}

/// A body a beast killed, lying where it died (5 December 2026).
#[derive(Debug, Clone, PartialEq, Eq)]
struct BeastDead {
    /// Its corpse.
    corpse: ItemId,
    /// The scene of that death ([`learning::perceive_beast`]), each
    /// seer's « far » judged when it sees it ([`learning::seer_reads`]).
    clues: Vec<Clue>,
    /// Who saw it: each lives the episode once.
    seen: BTreeSet<BodyId>,
}

impl Deaths {
    /// Its lists that can grow, added to `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("brains/deaths/unheard", self.unheard.len());
        inv.add(
            "brains/deaths/known",
            self.known.values().map(BTreeSet::len).sum(),
        );
        inv.add("brains/deaths/learnt", self.learnt.len());
        inv.add(
            "brains/deaths/beast",
            self.beast.values().map(Vec::len).sum(),
        );
    }

    /// Whether `who` still believes `b` alive: `b` is, or `who` has not
    /// learnt its death.
    pub(super) fn believed_alive(&self, world: &World, who: BodyId, b: BodyId) -> bool {
        world
            .body(b)
            .is_some_and(|x| x.condition().vitality.points() > 0)
            || self.unheard.iter().any(|&(w, d, _)| w == who && d == b)
    }

    fn knows(&mut self, dead: BodyId, who: BodyId) {
        self.known.entry(dead).or_default().insert(who);
    }

    /// Keeps of who knows each death only what is read (keep what is
    /// read, 7 December 2026): a death someone still waits to learn. No
    /// one waits for a death after its tick (who has it to learn is found
    /// then), so the knowers of one no one waits for are never asked
    /// again. Before, every death since the start kept all who knew it
    /// (895 for 13 waiting, journée 192, seed 611).
    fn keep_waited(&mut self) {
        let unheard = &self.unheard;
        self.known
            .retain(|dead, _| unheard.iter().any(|&(_, d, _)| d == *dead));
    }

    /// The dead whose death someone still waits to learn, each once.
    fn waited(&self) -> Vec<BodyId> {
        let mut dead: Vec<BodyId> = self.unheard.iter().map(|&(_, d, _)| d).collect();
        dead.sort_unstable();
        dead.dedup();
        dead
    }
}

/// The farthest any ground lets one see, in tiles: most bodies with a
/// death to learn stand beyond it, read before the ground's own sight.
fn most_sight(rules: &Content) -> i32 {
    rules
        .movement
        .sight_tiles
        .values()
        .copied()
        .max()
        .map_or(i32::MAX, |m| i32::try_from(m).unwrap_or(i32::MAX))
}

impl Brains {
    /// The deaths of this tick (N8): who saw the body fall knows it; each
    /// other body whose ties weigh the dead has it to learn. Then each
    /// still to learn a death learns it if it found the body or was told
    /// it ([`Brains::told_dead`]), or sees the body lying within its sight,
    /// awake.
    pub(super) fn ties_deaths(&mut self, events: &[Event], world: &World, rules: &Content) {
        let now = world.tick().0;
        let most = most_sight(rules);
        if events.iter().any(|e| matches!(e, Event::DayStarted { .. })) {
            // A dead whose corpse and bones are gone is seen lying no
            // more ([`World::lying_dead`]): forgotten, with the world
            // (keep what is read, 7 December 2026: before, every death
            // since the start, 28 of 39 by journée 192, seed 611).
            self.corpses.retain(|&dead, &mut corpse| {
                world.lying_dead(dead, corpse).is_some() || world.item(corpse).is_some()
            });
        }
        for &(who, dead) in &self.told_dead {
            self.deaths.knows(dead, who);
        }
        for event in events {
            let Event::BodyDied { body: dead, .. } = event else {
                continue;
            };
            let dead = *dead;
            // A dead knower tells no one.
            for knowers in self.deaths.known.values_mut() {
                knowers.remove(&dead);
            }
            for b in world.bodies() {
                let id = b.id();
                if id == dead || !self.minds.contains_key(&id) {
                    continue;
                }
                if self.sees_body(world, rules, (id, dead), most) {
                    self.deaths.knows(dead, id);
                    self.learnt_close_dead(world, id, dead);
                    self.saw_own_dead(world, rules, (id, dead));
                    continue;
                }
                // Who holds it (D5, E4, 12 December 2026: never read in the
                // world): one of its notebook (a spouse, a parent, a sister,
                // a friend), its figure, the mother of its child to come,
                // or one who left with it. It believes it alive until it
                // sees the body or is told.
                let mind = &self.minds[&id];
                let tied = mind.joined_left.contains(&dead)
                    || mind.close(dead).is_some()
                    || mind.figure == Some(dead)
                    || mind.expecting.iter().any(|e| e.0 == dead)
                    || mind.known_kin.iter().any(|k| k.0 == dead);
                if tied {
                    self.deaths.unheard.push((id, dead, now));
                }
            }
        }
        if self.deaths.unheard.is_empty() {
            self.deaths.keep_waited();
            return;
        }
        for (id, dead, died) in std::mem::take(&mut self.deaths.unheard) {
            if world
                .body(id)
                .is_none_or(|b| b.condition().vitality.points() == 0)
            {
                continue;
            }
            let told = self.told_dead.contains(&(id, dead));
            let seen = !told && self.sees_body(world, rules, (id, dead), most);
            if seen {
                self.saw_own_dead(world, rules, (id, dead));
            }
            if told || seen {
                self.learnt_close_dead(world, id, dead);
                self.learnt_death(id, dead, (told, now.saturating_sub(died)));
            } else {
                self.deaths.unheard.push((id, dead, died));
            }
        }
        self.deaths.keep_waited();
    }

    /// The deaths told at a fire (N8): who sits there and sees a body
    /// lying knows its death; each present still to learn a death learns
    /// it when another present knows it, and all who sit there hear it.
    pub(super) fn deaths_told(&mut self, world: &World, rules: &Content, present: &[BodyId]) {
        // Only a death someone waits to learn is worth knowing (keep what
        // is read, 7 December 2026: before, every death since the start,
        // each evening, at each fire).
        let lying = self.deaths.waited();
        let most = most_sight(rules);
        for &id in present {
            for &dead in &lying {
                if self.sees_body(world, rules, (id, dead), most) {
                    self.deaths.knows(dead, id);
                }
            }
        }
        let now = world.tick().0;
        let waiting: Vec<(BodyId, BodyId, u64)> = self
            .deaths
            .unheard
            .iter()
            .copied()
            .filter(|(id, ..)| present.contains(id))
            .collect();
        for (id, dead, died) in waiting {
            let knower = self.deaths.known.get(&dead).is_some_and(|k| {
                present
                    .iter()
                    .any(|t| self.ears.hears(id, *t) && k.contains(t))
            });
            if !knower {
                continue;
            }
            self.deaths
                .unheard
                .retain(|&(w, d, _)| !(w == id && d == dead));
            self.learnt_close_dead(world, id, dead);
            self.learnt_death(id, dead, (true, now.saturating_sub(died)));
            // A spouse or a kin told grieves, or is widowed, at the next
            // turn (D49, D59).
            self.told_dead.push((id, dead));
            // Who heard it said learns it too (F1): those within earshot
            // of the one told, and the teller.
            for &p in present {
                if p == id || self.ears.hears(p, id) {
                    self.deaths.knows(dead, p);
                }
            }
        }
        self.deaths.keep_waited();
    }

    /// `id` saw the body of `dead` lying (lot D1 of the moves, law 3): one
    /// of its own, its place kept with what the tie weighed, once
    /// ([`super::own_tie`]); a told death has no place.
    fn saw_own_dead(&mut self, world: &World, rules: &Content, (id, dead): (BodyId, BodyId)) {
        let Some(at) = self
            .corpses
            .get(&dead)
            .and_then(|c| world.lying_dead(dead, *c))
        else {
            return;
        };
        let Some(mind) = self.minds.get_mut(&id) else {
            return;
        };
        let weight = super::own_tie(world, rules, (id, mind), dead);
        if weight == 0 {
            return;
        }
        if mind.deaths_seen.len() >= super::place::DEATHS_KEPT {
            mind.deaths_seen.remove(0);
        }
        mind.deaths_seen
            .push(super::place::DeathSeen { at, weight });
    }

    /// `id` learnt `dead` died, `told` or seen, `after` ticks after.
    fn learnt_death(&mut self, id: BodyId, dead: BodyId, (told, after): (bool, u64)) {
        self.deaths.knows(dead, id);
        self.deaths.learnt.push(DeathLearnt {
            body: id,
            dead,
            told,
            after,
        });
    }

    /// Whether `id`, awake, sees the body of `dead` lying within its
    /// sight, `most` the farthest any ground lets one see ([`most_sight`]).
    fn sees_body(
        &self,
        world: &World,
        rules: &Content,
        (id, dead): (BodyId, BodyId),
        most: i32,
    ) -> bool {
        let Some(me) = world.body(id) else {
            return false;
        };
        !me.condition().asleep
            && self
                .corpses
                .get(&dead)
                .and_then(|c| world.lying_dead(dead, *c))
                .is_some_and(|pos| {
                    within(pos, me.pos(), most)
                        && within(pos, me.pos(), sight_at(world, rules, me.pos()))
                })
    }

    /// The deaths learnt by those whose ties weighed the dead (N8), in
    /// order.
    #[must_use]
    pub fn deaths_learnt(&self) -> &[DeathLearnt] {
        &self.deaths.learnt
    }

    /// The deaths not learnt yet: (who, the dead, the tick of the death).
    #[must_use]
    pub fn deaths_unheard(&self) -> &[(BodyId, BodyId, u64)] {
        &self.deaths.unheard
    }

    /// The bodies a beast killed (5 December 2026): each death of this
    /// tick is read as its place shows it and kept by the chunk it lies
    /// in; a corpse gone (rotted, 7 December 2026) is forgotten. Who sees
    /// one is found as it looks ([`beast_dead_in_sight`]).
    pub(super) fn beasts_seen(&mut self, events: &[Event], world: &World, rules: &Content) {
        for event in events {
            if let Event::BodyDied {
                body,
                cause: Death::Beast,
                at,
                corpse,
            } = event
            {
                self.deaths
                    .beast
                    .entry(at.chunk())
                    .or_default()
                    .push(BeastDead {
                        corpse: *corpse,
                        clues: learning::perceive_beast(world, rules, (*body, *at)),
                        seen: BTreeSet::new(),
                    });
            }
        }
        if self.deaths.beast.is_empty() {
            return;
        }
        self.deaths.beast.retain(|_, lying| {
            lying.retain(|dead| lying_at(world, dead.corpse).is_some());
            !lying.is_empty()
        });
    }

    /// Every body with a mind looks over its sight for the bodies a beast
    /// killed ([`beast_dead_in_sight`]), as at a thought: for the tests.
    #[cfg(test)]
    pub(super) fn beasts_looked(&mut self, world: &World, rules: &Content) {
        let seed = self.seed;
        for body in world.bodies() {
            if let Some(mind) = self.minds.get_mut(&body.id()) {
                beast_dead_in_sight(
                    &mut self.deaths,
                    world,
                    rules,
                    seed,
                    (body.id(), body, mind),
                    (&mut self.memory, &mut self.news),
                );
            }
        }
    }
}

/// Where `corpse` lies, if it lies on the ground.
fn lying_at(world: &World, corpse: ItemId) -> Option<Pos> {
    world.item(corpse).and_then(|item| match item.place() {
        Place::Ground { pos } => Some(pos),
        Place::Carried { .. } => None,
    })
}

/// The body `id`, awake, looks over the chunks in its sight (7 December
/// 2026): each body a beast killed lying within its sight that it never
/// saw makes it live the episode « killed by a beast, here »
/// ([`learning::beast_mark`]), « far from its camp » judged from its own
/// camp. Nothing when none lies, which is nearly always.
pub(super) fn beast_dead_in_sight(
    deaths: &mut Deaths,
    world: &World,
    rules: &Content,
    seed: u64,
    (id, body, mind): (BodyId, &Body, &mut Mind),
    (memory, news): (&mut Store, &mut Vec<News>),
) {
    if deaths.beast.is_empty() || body.condition().asleep {
        return;
    }
    let here = body.pos();
    let sight = sight_at(world, rules, here);
    let (low, high) = (
        Pos::new(here.x - sight, here.y - sight).chunk(),
        Pos::new(here.x + sight, here.y + sight).chunk(),
    );
    for (_, lying) in deaths
        .beast
        .range_mut(ChunkPos::new(low.x, i32::MIN)..=ChunkPos::new(high.x, i32::MAX))
    {
        for dead in lying.iter_mut() {
            let Some(at) = lying_at(world, dead.corpse) else {
                continue;
            };
            let chunk = at.chunk();
            if chunk.y < low.y
                || chunk.y > high.y
                || !within(at, here, sight)
                || !dead.seen.insert(id)
            {
                continue;
            }
            let clues = learning::seer_reads(world, rules, (body, &*mind), at, &dead.clues);
            learning::beast_mark(world, rules, seed, (id, body, mind), clues, (memory, news));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Map, Terrain};
    use crate::{Calendar, Death};

    #[test]
    fn a_death_no_one_waits_for_keeps_no_knower_and_is_forgotten_with_its_bones() {
        // Keep what is read (7 December 2026).
        let map = Map::filled(16, 16, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(10, 100).unwrap(), map);
        let (seer, dead) = (
            world.spawn_body(Pos::new(5, 5)),
            world.spawn_body(Pos::new(6, 6)),
        );
        let mut rules = Content::sample();
        rules.materials = Content::from_ron(
            include_str!("../../../../content/materials.ron"),
            crate::content::SAMPLE_SPAWNS,
            crate::content::SAMPLE_MOVEMENT,
            crate::content::SAMPLE_NEEDS,
        )
        .unwrap()
        .materials;
        let mut brains = Brains::new(7);
        for id in [seer, dead] {
            brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
        }
        let mut events = Vec::new();
        world.die(dead, Death::Starved, &rules, &mut events);
        brains.search_events(&events, &rules);
        brains.ties_deaths(&events, &world, &rules);
        // It saw the body fall; no one has it to learn: kept by no one.
        assert_eq!(brains.deaths.unheard, Vec::new());
        assert!(brains.deaths.known.is_empty());
        let dawn = |world: &mut World, days: u64| {
            let mut events = Vec::new();
            world.advance(days * world.calendar().ticks_per_day(), &rules, &mut events);
            events.retain(|e| matches!(e, Event::DayStarted { .. }));
            events
        };
        // Rotted, its bones lie there: still seen lying.
        let events = dawn(&mut world, 4);
        brains.ties_deaths(&events, &world, &rules);
        assert!(brains.corpses.contains_key(&dead));
        // A cycle on, its bones gone: forgotten.
        let per_cycle = u64::from(world.calendar().days_per_cycle());
        let events = dawn(&mut world, per_cycle);
        brains.ties_deaths(&events, &world, &rules);
        assert!(brains.corpses.is_empty());
    }
}
