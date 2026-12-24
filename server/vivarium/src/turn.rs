//! One turn of a world under glass: the glue between the world and the
//! minds, in one place (the theatre, D74, 24 December 2026).
//!
//! A run's state is its [`World`] and its [`Brains`]; between the two a
//! turn makes a few gestures, in this order: a couple undone when one
//! believes the other dead, the homes and the camps told to the world
//! before a dawn, the world's step (with the lightning asked by hand and
//! the food without limit), the newborn adopted by the minds, the
//! thought, the widowed told to the world, and the decisions queued. The
//! run ([`crate::run_watched`]) and a scene's fork ([`crate::theatre`])
//! both make them through the functions here, so a fork cannot drift
//! from the run: what the run adds between them only reads.
//!
//! The one thing of a turn kept outside the world and the minds is
//! whether the camps were told once ([`Turn`] holds it and is copied
//! with them).

use std::collections::BTreeMap;

use sim::brain::{Brains, Decision, News, NightTold};
use sim::{BodyId, Content, Event, Pos, World};

/// What is shown a turn's end ([`Turn::play`]): the world and the minds
/// after the decisions are queued, the step's events, the decisions, the
/// news.
pub type Seen<'a> = dyn FnMut(&World, &Brains, &[Event], &[(BodyId, Decision)], &[News]) + 'a;

/// What a turn holds beside the world and the minds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    /// Ticks a game day.
    ticks_per_day: u64,
    /// Whether the camps were told to the world once.
    camps_told: bool,
    /// Whether the minds adopt the newborn (off with `--no-brain`).
    brain: bool,
    /// Food without limit (`--fed`).
    fed: bool,
    /// The journées of the lightning asked by hand (`--strike`).
    strikes: Vec<u32>,
    /// Where it falls when no mind holds a home: the first camp.
    first_camp: Pos,
}

impl Turn {
    /// A run's turns, from its first.
    #[must_use]
    pub fn new(settings: &crate::Settings, ticks_per_day: u64, first_camp: Pos) -> Self {
        Self {
            ticks_per_day,
            camps_told: false,
            brain: settings.brain,
            fed: settings.fed,
            strikes: settings.strikes.clone(),
            first_camp,
        }
    }

    /// Before the step: a spouse believed dead, or one back who finds
    /// itself so (D49, amended 7 December 2026), its link undone and told
    /// as a parting in `events`; and the homes the minds hold, told
    /// before each dawn (D49, amended 24 November 2026: spouses part by
    /// their homes, not by where they slept), with their campements and
    /// fires (D64) and the things they remember (block 2, lot B1: a piece
    /// of dead wood none remembers goes back into the ground at dawn).
    pub fn open(&mut self, world: &mut World, brains: &mut Brains, events: &mut Vec<Event>) {
        for (a, b) in brains.take_unlinked() {
            if world.unlink(a, b) {
                events.push(Event::Parted { a, b });
            }
        }
        let first_camps = !self.camps_told && brains.campements().camps().next().is_some();
        if (world.tick().0 + 1).is_multiple_of(self.ticks_per_day) || first_camps {
            self.camps_told = true;
            let homes: Vec<(BodyId, Pos)> = world
                .bodies()
                .iter()
                .filter_map(|b| brains.mind(b.id()).map(|m| (b.id(), m.home())))
                .collect();
            world.set_homes(homes);
            let camps: Vec<(BodyId, u32, Pos)> = brains
                .campements()
                .camps()
                .flat_map(|c| c.members.iter().map(move |&m| (m, c.id, c.fire)))
                .collect();
            world.set_camps(camps);
            world.set_remembered(brains.remembered_things());
        }
    }

    /// Lightning placed by hand (`--strike`), at mid-afternoon of the
    /// journées asked, by the home most of the people hold (the camp may
    /// have moved since the start).
    pub fn strike(&self, world: &mut World, brains: &Brains, content: &Content) {
        let Some(law) = content.burning.as_ref() else {
            return;
        };
        let next = world.tick().0 + 1;
        let afternoon = self.ticks_per_day * 15 / 24;
        if next % self.ticks_per_day == afternoon
            && self
                .strikes
                .iter()
                .any(|d| u64::from(*d) == next / self.ticks_per_day + 1)
        {
            let mut homes: BTreeMap<Pos, u32> = BTreeMap::new();
            for b in world.bodies() {
                if let Some(m) = brains.mind(b.id()) {
                    *homes.entry(m.home()).or_default() += 1;
                }
            }
            let home = homes
                .iter()
                .max_by_key(|(p, n)| (**n, std::cmp::Reverse((p.y, p.x))))
                .map_or(self.first_camp, |(p, _)| *p);
            world.lightning_strike(home, law, content);
        }
    }

    /// The world's step, and the reserves filled again with food without
    /// limit (`--fed`).
    pub fn step(&self, world: &mut World, content: &Content, events: &mut Vec<Event>) {
        world.step(content, events);
        if self.fed {
            let ids: Vec<BodyId> = world.bodies().iter().map(sim::Body::id).collect();
            for id in ids {
                world.set_reserve_percent(id, 100, content);
            }
        }
    }

    /// One event of the step, read for the minds: a newborn is adopted,
    /// its home its mother's.
    pub fn born(&self, world: &World, brains: &mut Brains, content: &Content, event: &Event) {
        if self.brain
            && let Event::BodyBorn { body, mother, .. } = event
        {
            brains.adopt_born(world, content, *body, *mother);
        }
    }

    /// After the thought: the nights held at the fires (D55, amended 7
    /// December 2026) and the news, drained; a spouse who learnt the death
    /// widowed in the world (D49, amended 1 December 2026).
    pub fn settle(world: &mut World, brains: &mut Brains) -> (Vec<NightTold>, Vec<News>) {
        let nights = brains.take_nights();
        for id in brains.take_widowed() {
            world.widow(id);
        }
        (nights, brains.news())
    }

    /// The decisions of the thought, queued in the world for its next
    /// step: the end of a turn, where a scene forks.
    pub fn queue(world: &mut World, decisions: Vec<(BodyId, Decision)>) {
        for (_, decision) in decisions {
            world.queue(decision.intention);
        }
    }

    /// One whole turn with nothing between its gestures: a scene's fork.
    /// `seen` is shown the turn's end (the world and the minds after the
    /// decisions are queued, the step's events, the decisions, the news).
    pub fn play(
        &mut self,
        (world, brains): (&mut World, &mut Brains),
        content: &Content,
        events: &mut Vec<Event>,
        seen: &mut Seen<'_>,
    ) {
        events.clear();
        self.open(world, brains, events);
        self.strike(world, brains, content);
        self.step(world, content, events);
        for event in events.iter() {
            self.born(world, brains, content, event);
        }
        let decisions = brains.think(world, content, events);
        let (_, news) = Self::settle(world, brains);
        // The camps' events are a measure the run drains each turn.
        brains.take_camp_events();
        let told = decisions.clone();
        Self::queue(world, decisions);
        seen(world, brains, events, &told, &news);
    }
}
