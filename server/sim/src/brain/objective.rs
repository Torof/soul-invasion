//! The objective slot (D60; the project lead, 28 November 2026: "le
//! principe d'objectif dans une case du cerveau, la case objectif, et
//! tout le reste rentre dedans. Et ce sont des objectifs qui ont été
//! créés par les personnes, non pas par nous").
//!
//! A mind holds **one objective active and a few waiting**
//! (`objective.waiting`). An objective, in its smallest form: **what**
//! (a wanted state it can perceive: a feeling ceased, a thing had, a
//! place stood on, [`Want`]), **for whom**, **because of what** (the felt
//! thing at its root, [`Root`], or the objective it serves, its parent),
//! **since when**, and **what it cost so far** (the time it was the
//! active one).
//!
//! **First step: the slot stands around the brain as it is.** The
//! cascade of `decide` still decides everything; each branch
//! says which means it took ([`Means`]), and the slot reads from it what
//! is wanted, its root, and **where the means comes from** ([`Origin`]):
//! a reflex, written by us, a deed its hands keep, a trial. Where a
//! decision answers no felt thing the root says so
//! ([`Root::NoneFound`]): nothing is invented. The slot decides nothing,
//! wakes no mind, draws nothing from the random stream; it only tells,
//! on change, when an objective is born, changes means, is interrupted,
//! resumed or ended ([`super::News::Objective`]), and once a day which
//! felt things stayed unanswered ([`super::News::Unanswered`]).
//!
//! The innate line is drawn at the level of a beetle: a reflex is a
//! feeling present, a thing perceived, an act or two. Everything else
//! the cascade does is a thought written in a person's place, and wears
//! the label [`Origin::Written`] until it is replaced, one behaviour at
//! a time.
//!
//! **Second step: thirst the new way**, behind the content's
//! `objective.thirst` (off: the written way, bit for bit). The objective
//! is born of the thirst felt. Its means, the cheapest door first: the
//! **reflex** (at the water it drinks; water in its sight, it walks
//! there); its **own memory** of a place where it lived its thirst
//! ceasing, written when it drank there and by nothing else (a child
//! holds none until it drank); else, **one of its own seen walking away,
//! it walks behind it**, a reflex ([`own_leaving`]); else it **walks on
//! and looks**. Nobody is
//! born knowing its camp's water, and nobody walks back to its camp to
//! find the way to water. Held from thought to thought, interrupted and
//! resumed as any objective; **given up by its cost**, the time it was
//! the active one, sooner for the timid: then it bears its thirst until
//! it grows to its next notch, and parched it walks on and looks, a
//! reflex, its memory left aside. Judged by the one judge: the thirst
//! ceased.

use super::{
    Decision, Doing, DrinkingPlace, Glance, Mind, News, Turn, Why, far, go_looking, sight_at,
    water_by, within,
};
use crate::content::{Content, ObjectiveSlot};
use crate::map::{ChunkPos, Pos};
use crate::{Body, BodyId, Event, Intention, World};

/// What an objective wants: one of three forms, no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Want {
    /// That the felt thing at its root cease.
    Cease,
    /// To have a kind of thing.
    Have(Thing),
    /// To be at a place.
    BeAt(Spot),
}

/// A kind of thing wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thing {
    /// Food on it: its store, and its share for its hearth.
    Food,
    /// Food laid at its hearth's reserve.
    HearthFood,
    /// What a deed of its hands gives.
    Made,
}

/// A place wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot {
    /// Its camp.
    Camp,
    /// Its camp, lying down for the night (or where it stands, out).
    Bed,
    /// Its new home.
    NewHome,
    /// The place its group of the day goes to.
    GroupPlace,
    /// Farther than it knows: a look at the country.
    Farther,
    /// Where it stands, out by its choice.
    Here,
    /// Nowhere named: a decision no branch named.
    Unnamed,
    /// By its carer, for a young child (O16, amended 1 December 2026).
    ByCarer,
}

/// The felt thing an objective answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
    /// Thirst past its threshold.
    Thirst,
    /// Hunger past its threshold.
    Hunger,
    /// Fatigue: the body fell asleep where it stood.
    Fatigue,
    /// A young one of its hearth seen hungry.
    YoungHungry,
    /// A close one absent from the fire.
    KinAbsent,
    /// A refusal of the world it remembers as a problem.
    Refusal,
    /// None found: the decision answers no felt thing of the moment.
    NoneFound,
    /// A young child's carer seen walking away, or out of its sight
    /// (O16, amended 1 December 2026): perceived, never a feeling added.
    CarerAway,
}

impl Root {
    /// Whether the slot can read, at a thought, that it ceased.
    fn judged(self) -> bool {
        matches!(self, Root::Thirst | Root::Hunger | Root::Fatigue)
    }
}

/// Where a means comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// A feeling present, a thing perceived, an act or two.
    Reflex,
    /// Written by us in the cascade, in the person's place.
    Written,
    /// A deed its hands keep.
    KeptDeed,
    /// Seen done by another (no means comes from it yet).
    Seen,
    /// Heard at the fire (no means is told apart as such yet).
    Heard,
    /// A trial of its hands.
    Trial,
    /// A belief it acts on (no means is told apart as such yet).
    Belief,
    /// Its own memory of what it lived: here this feeling ceased.
    OwnMemory,
    /// The same record, held from the start and not lived yet: a
    /// founder's memory of the water its camp was born beside.
    StartingMemory,
}

/// The means a branch of the cascade took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Means {
    /// At the water: it drinks.
    DrinkHere,
    /// It walks to water in its sight.
    ToSeenWater,
    /// It walks to the nearest water it knows, out of sight: the camp's,
    /// given at birth, one it saw before or one it heard of.
    ToKnownWater,
    /// Stopped short of the water far from its camp, it walks back to its
    /// camp to take the way it knows from there.
    CampForWater,
    /// Nothing seen, nothing known: it walks on and looks for water.
    LookForWater,
    /// No water seen, none remembered: it walks behind one of its own it
    /// sees walking away.
    BehindOwn,
    /// It walks to a place where it lived its thirst ceasing.
    ToRememberedWater,
    /// It walks to the place of its starting memory, not lived yet.
    ToStartWater,
    /// It hands the food it holds to a young one seen hungry beside it.
    FeedYoung,
    /// It walks to the young one, or to its hearth's reserve for it.
    ToFeedYoung,
    /// It puts down at its hearth's reserve.
    PutDown,
    /// It eats at its hearth's reserve, or walks to it, the young first.
    EatAtHearth,
    /// It eats the food it carries.
    EatCarried,
    /// It eats food lying beside it.
    EatSeen,
    /// It walks to food it sees lying.
    ToFoodSeen,
    /// Hungry, it goes to gather where its reckoning says.
    GatherHungry,
    /// Hungry, nothing known: it walks on and looks for food.
    LookForFood,
    /// It looks for a close one absent from the fire, or carries home the
    /// infant it found.
    SearchKin,
    /// A young child walks behind its carer it sees walking away (O16).
    BehindCarer,
    /// A young child walks to its carer it sees, in the dark (O16).
    ToCarer,
    /// A young child stays, or lies down, by its carer it sees (O16).
    ByCarer,
    /// A young child walks to where it last saw its carer (O16).
    LookForCarer,
    /// A gesture of a trial of its hands begun from a problem it lived.
    HandsProblem,
    /// A gesture of another trial of its hands.
    HandsTrial,
    /// A deed its hands keep, done for what it gives.
    HandsKept,
    /// It walks to its new home, alone or with those who move.
    Move,
    /// Its turn in the day's group said at the fire.
    Group,
    /// It goes to look at the country, as it said at the fire.
    LookOut,
    /// It gathers for its store and its hearth, not hungry.
    GatherStore,
    /// Out on a trip, it goes on looking farther.
    TripOn,
    /// Out by its choice, it stays where it stands until the night.
    StayOut,
    /// It lies down for the night.
    Sleep,
    /// It walks home, by the way it came.
    GoHome,
    /// Exhausted, it fell asleep where it stood.
    FellAsleep,
    /// A decision no branch named: a hole in the trace, to be mended.
    Unlabelled,
    /// Nothing to do: no objective.
    Idle,
}

impl Means {
    /// What it is for, the felt thing it answers and where it comes
    /// from.
    #[must_use]
    pub fn reading(self) -> (Want, Root, Origin) {
        use Means as M;
        use Origin as S;
        use Root as R;
        use Want as W;
        match self {
            M::DrinkHere | M::ToSeenWater | M::BehindOwn | M::LookForWater => {
                (W::Cease, R::Thirst, S::Reflex)
            }
            M::ToKnownWater | M::CampForWater => (W::Cease, R::Thirst, S::Written),
            M::ToRememberedWater => (W::Cease, R::Thirst, S::OwnMemory),
            M::ToStartWater => (W::Cease, R::Thirst, S::StartingMemory),
            M::FeedYoung => (W::Cease, R::YoungHungry, S::Reflex),
            M::ToFeedYoung => (W::Cease, R::YoungHungry, S::Written),
            M::EatCarried | M::EatSeen | M::ToFoodSeen | M::LookForFood => {
                (W::Cease, R::Hunger, S::Reflex)
            }
            M::EatAtHearth | M::GatherHungry => (W::Cease, R::Hunger, S::Written),
            M::SearchKin => (W::Cease, R::KinAbsent, S::Written),
            M::BehindCarer | M::ToCarer => (W::BeAt(Spot::ByCarer), R::CarerAway, S::Reflex),
            M::ByCarer => (W::BeAt(Spot::ByCarer), R::NoneFound, S::Reflex),
            M::LookForCarer => (W::BeAt(Spot::ByCarer), R::CarerAway, S::OwnMemory),
            M::HandsProblem => (W::Have(Thing::Made), R::Refusal, S::Trial),
            M::HandsTrial => (W::Have(Thing::Made), R::NoneFound, S::Trial),
            M::HandsKept => (W::Have(Thing::Made), R::NoneFound, S::KeptDeed),
            M::PutDown => (W::Have(Thing::HearthFood), R::NoneFound, S::Written),
            M::GatherStore => (W::Have(Thing::Food), R::NoneFound, S::Written),
            M::Move => (W::BeAt(Spot::NewHome), R::NoneFound, S::Written),
            M::Group => (W::BeAt(Spot::GroupPlace), R::NoneFound, S::Written),
            M::LookOut | M::TripOn => (W::BeAt(Spot::Farther), R::NoneFound, S::Written),
            M::StayOut => (W::BeAt(Spot::Here), R::NoneFound, S::Written),
            M::Sleep => (W::BeAt(Spot::Bed), R::NoneFound, S::Written),
            M::GoHome => (W::BeAt(Spot::Camp), R::NoneFound, S::Written),
            M::Unlabelled | M::Idle => (W::BeAt(Spot::Unnamed), R::NoneFound, S::Written),
            M::FellAsleep => (W::Cease, R::Fatigue, S::Reflex),
        }
    }
}

/// How an objective ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObjectiveEnd {
    /// The felt thing at its root ceased: the one judge.
    Ceased,
    /// The wanted state came, for the one want read without a root: lying
    /// down for the night, it sleeps.
    Reached,
    /// Given up: it cost more than its root weighs.
    Cost,
    /// Pushed out of the waiting ones by something more pressing.
    Replaced,
    /// The world refused its means, and it was let go at that thought.
    Refused,
    /// Let go by the cascade as written, with no root to judge it by.
    Dropped,
}

/// A step of an objective's life, told on change only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveStep {
    /// Born.
    Born {
        /// What it wants.
        want: Want,
        /// For whom.
        whom: BodyId,
        /// Because of what.
        root: Root,
        /// The objective it serves, if any: its number.
        parent: Option<u32>,
        /// The means first taken.
        means: Means,
        /// Where that means comes from.
        source: Origin,
    },
    /// Another means taken for it, the first time it is: a means taken
    /// again later is not told again.
    Means {
        /// The means.
        means: Means,
        /// Where it comes from.
        source: Origin,
    },
    /// Set to wait, something else taking the slot.
    Interrupted {
        /// The game minutes it was the active one so far.
        cost_minutes: u64,
    },
    /// Active again.
    Resumed,
    /// Over.
    Ended {
        /// How.
        how: ObjectiveEnd,
        /// The game minutes it was the active one.
        cost_minutes: u64,
    },
}

/// An objective held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Objective {
    /// Its number in its mind's life.
    pub id: u32,
    /// What it wants.
    pub want: Want,
    /// For whom.
    pub whom: BodyId,
    /// Because of what.
    pub root: Root,
    /// The objective it serves, if any.
    pub parent: Option<u32>,
    /// The tick it was born.
    pub since: u64,
    /// The ticks it was the active one, before its last taking the slot.
    pub cost: u64,
    /// The means it goes by.
    pub means: Means,
    /// The tick it last took the slot.
    from: u64,
    /// The means it took so far, a bit each: one taken again is not told
    /// again.
    taken: u64,
}

impl Objective {
    fn key(&self) -> (Want, BodyId, Root) {
        (self.want, self.whom, self.root)
    }

    /// It goes by `means` from now on: whether it is the first time.
    fn takes(&mut self, means: Means) -> bool {
        let bit = 1u64 << (means as u8);
        let first = self.taken & bit == 0;
        self.taken |= bit;
        self.means = means;
        first
    }
}

/// What the body feels at a thought, for the slot's judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "four gauges past their thresholds or not, read together"
)]
pub(super) struct Felt {
    pub thirsty: bool,
    pub hungry: bool,
    pub asleep: bool,
    pub cold: bool,
}

impl Felt {
    fn has(self, root: Root) -> bool {
        match root {
            Root::Thirst => self.thirsty,
            Root::Hunger => self.hungry,
            Root::Fatigue => self.asleep,
            _ => true,
        }
    }
}

/// The moment of a thought: its tick, its day, and the ticks of a day.
#[derive(Debug, Clone, Copy)]
pub(super) struct Moment {
    pub now: u64,
    pub day: u32,
    pub per_day: u64,
}

/// A mind's slot: its active objective, those waiting, and what the
/// thought under way said.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Slot {
    /// The active one.
    active: Option<Objective>,
    /// Those waiting, the oldest first.
    waiting: Vec<Objective>,
    /// What the thought under way said: the means, and for whom when not
    /// for itself.
    pub(super) said: Option<(Means, Option<BodyId>)>,
    /// The number of its next objective.
    next: u32,
    /// The tick it fell asleep with no thought, if it did since its last
    /// thought.
    dozed: Option<u64>,
    /// The world refused it something since its last thought.
    refused: bool,
    /// It sleeps as it wanted: lain down for the night, asleep since.
    abed: bool,
    /// The places where its thirst ceased (the new way of thirst).
    quenched: Vec<Quenched>,
    /// Its thirst given up by its cost: whether it was parched then.
    /// Only the reflexes answer it until it grows to its next notch.
    thirst_borne: Option<bool>,
    /// The thought under way gave its thirst up.
    gives_up: bool,
    /// The felt things left unanswered on a day: the day, thirst, hunger,
    /// cold.
    borne: (u32, [bool; 3]),
}

impl Slot {
    /// The thought under way takes `means`.
    pub(super) fn say(&mut self, means: Means) {
        self.said = Some((means, None));
    }

    /// The thought under way takes `means` for `whom`.
    pub(super) fn say_for(&mut self, means: Means, whom: Option<BodyId>) {
        self.said = Some((means, whom));
    }

    /// A thought begins: nothing said yet.
    pub(super) fn begin(&mut self) {
        self.said = None;
    }

    /// The body is asleep, since `now` if not noted before.
    pub(super) fn asleep(&mut self, now: u64) {
        self.dozed.get_or_insert(now);
    }

    /// The world refused it something.
    pub(super) fn refuse(&mut self) {
        self.refused = true;
    }

    /// An event of its body is heard: a refusal of the world is noted.
    pub(super) fn hears(&mut self, event: &Event) {
        if matches!(
            event,
            Event::BodyBlocked { .. }
                | Event::MoveRefused { .. }
                | Event::DrinkRefused { .. }
                | Event::ActRefused { .. }
                | Event::GatherRefused { .. }
                | Event::GestureRefused { .. }
        ) {
            self.refuse();
        }
        if let Event::DrinkRefused { at, .. } = event {
            self.not_water(*at);
        }
    }

    /// The active objective.
    pub(super) fn active(&self) -> Option<&Objective> {
        self.active.as_ref()
    }

    /// Those waiting, the oldest first.
    pub(super) fn waiting(&self) -> &[Objective] {
        &self.waiting
    }

    /// The thought is over: what it said is set in the slot. `decided`:
    /// it asked its body something; `cap`: the content's
    /// `objective.waiting`.
    pub(super) fn settle(
        &mut self,
        id: BodyId,
        (felt, decided): (Felt, bool),
        cap: usize,
        at: Moment,
        news: &mut Vec<News>,
    ) {
        let mut tell = Teller { id, at, news };
        if self.borne.0 != at.day {
            let (day, [thirst, hunger, cold]) = self.borne;
            if thirst || hunger || cold {
                tell.news.push(News::Unanswered {
                    body: id,
                    day,
                    thirst,
                    hunger,
                    cold,
                    at: at.now,
                });
            }
            self.borne = (at.day, [false; 3]);
        }
        let refused = std::mem::take(&mut self.refused);
        if !felt.thirsty {
            self.thirst_borne = None;
        }
        // Given up at this thought, for what it cost.
        if std::mem::take(&mut self.gives_up) {
            if let Some(mut o) = self.active.take_if(|o| o.root == Root::Thirst) {
                o.cost += at.now.saturating_sub(o.from);
                tell.end(o, ObjectiveEnd::Cost, at.now);
            }
            self.waiting.retain(|o| {
                let other = o.root != Root::Thirst;
                if !other {
                    tell.end(*o, ObjectiveEnd::Cost, at.now);
                }
                other
            });
        }
        // Fallen asleep with no thought, at that tick.
        self.abed &= felt.asleep;
        if let Some(when) = self.dozed.take() {
            if let Some(mut o) = self.active.take_if(|o| o.means == Means::Sleep) {
                // Lain down for the night, it sleeps: what it wanted came.
                o.cost += when.saturating_sub(o.from);
                tell.end(o, ObjectiveEnd::Reached, when);
                self.abed = felt.asleep;
            } else if !self.abed && self.active.is_none_or(|o| o.means != Means::FellAsleep) {
                self.take((Means::FellAsleep, id), (when, false), cap, &mut tell);
            }
        }
        // The one judge: the felt thing at the root ceased.
        if let Some(mut o) = self
            .active
            .take_if(|o| o.root.judged() && !felt.has(o.root))
        {
            o.cost += at.now.saturating_sub(o.from);
            tell.end(o, ObjectiveEnd::Ceased, at.now);
        }
        self.waiting.retain(|o| {
            let holds = felt.has(o.root);
            if !holds {
                tell.end(*o, ObjectiveEnd::Ceased, at.now);
            }
            holds
        });
        let said = match (self.said.take(), decided) {
            (None, true) => Some((Means::Unlabelled, None)),
            (said, _) => said,
        };
        if let Some((means, whom)) = said {
            self.take(
                (means, whom.unwrap_or(id)),
                (at.now, refused),
                cap,
                &mut tell,
            );
        }
        // Left unanswered: awake, and after something else; asleep it
        // sleeps on them, which is not counted, but for the cold.
        let root = self.active.map(|o| o.root);
        let awake = !felt.asleep && self.active.is_none_or(|o| o.means != Means::Sleep);
        self.borne.1[0] |= awake && felt.thirsty && root != Some(Root::Thirst);
        self.borne.1[1] |=
            awake && felt.hungry && !matches!(root, Some(Root::Hunger | Root::Thirst));
        self.borne.1[2] |= felt.cold;
    }

    /// `means`, for `whom`, takes the slot at `now`: the same objective
    /// goes on, a waiting one is resumed, or one is born; the one it
    /// takes the slot from waits, or ends.
    fn take(
        &mut self,
        (means, whom): (Means, BodyId),
        (now, refused): (u64, bool),
        cap: usize,
        tell: &mut Teller<'_>,
    ) {
        let (want, root, source) = means.reading();
        let key = (want, whom, root);
        let idle = means == Means::Idle;
        if let Some(o) = self.active.as_mut()
            && o.key() == key
            && !idle
        {
            if o.takes(means) {
                tell.step(o.id, ObjectiveStep::Means { means, source }, now);
            }
            return;
        }
        // The one that leaves the slot: refused by the world, it ends;
        // pushed aside by a felt thing, or itself a felt thing still
        // there, it waits; otherwise the cascade let it go.
        if let Some(mut o) = self.active.take() {
            o.cost += now.saturating_sub(o.from);
            o.from = now;
            if refused && !o.root.judged() {
                tell.end(o, ObjectiveEnd::Refused, now);
            } else if (root.judged() && !idle) || o.root.judged() {
                tell.step(
                    o.id,
                    ObjectiveStep::Interrupted {
                        cost_minutes: tell.minutes(o.cost),
                    },
                    now,
                );
                self.waiting.push(o);
            } else {
                tell.end(o, ObjectiveEnd::Dropped, now);
            }
        }
        // The cascade moved on to something no felt thing asks: what
        // waited with no root to judge it by is let go.
        if idle || !root.judged() {
            self.waiting.retain(|o| {
                let keeps = o.root.judged() || (!idle && o.key() == key);
                if !keeps {
                    tell.end(*o, ObjectiveEnd::Dropped, now);
                }
                keeps
            });
        }
        if idle {
            return;
        }
        if let Some(i) = self.waiting.iter().position(|o| o.key() == key) {
            let mut o = self.waiting.remove(i);
            o.from = now;
            tell.step(o.id, ObjectiveStep::Resumed, now);
            if o.takes(means) {
                tell.step(o.id, ObjectiveStep::Means { means, source }, now);
            }
            self.active = Some(o);
        } else {
            let id = self.next;
            self.next = self.next.wrapping_add(1);
            tell.step(
                id,
                ObjectiveStep::Born {
                    want,
                    whom,
                    root,
                    parent: None,
                    means,
                    source,
                },
                now,
            );
            self.active = Some(Objective {
                id,
                want,
                whom,
                root,
                parent: None,
                since: now,
                cost: 0,
                means,
                from: now,
                taken: 1 << (means as u8),
            });
        }
        while self.waiting.len() > cap {
            let o = self.waiting.remove(0);
            tell.end(o, ObjectiveEnd::Replaced, now);
        }
    }
}

/// A place where a mind's thirst ceased: "here my thirst ceased". The
/// record a body makes by drinking, and nothing else makes it but a
/// founder's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quenched {
    /// Where it stood, and the water.
    pub place: DrinkingPlace,
    /// The times it lived it there.
    pub times: u16,
    /// The day it last did (the day its world began, for a starting
    /// memory not lived yet).
    pub last_day: u32,
    /// Held from the start and not lived yet.
    pub given: bool,
    /// The day its walk there was last barred: left alone that day.
    barred_day: Option<u32>,
}

impl Slot {
    /// The places where its thirst ceased.
    pub(super) fn quenched(&self) -> &[Quenched] {
        &self.quenched
    }

    /// Its thirst ceased at `place` on `day`: lived, it is its own
    /// memory. One place a chunk, `cap` places at most, the least lately
    /// lived forgotten first.
    pub(super) fn quenched_at(&mut self, place: DrinkingPlace, day: u32, cap: usize) {
        let chunk = place.stand.chunk();
        if let Some(q) = self
            .quenched
            .iter_mut()
            .find(|q| q.place.stand.chunk() == chunk)
        {
            *q = Quenched {
                place,
                times: q.times.saturating_add(1),
                last_day: day,
                given: false,
                barred_day: None,
            };
        } else {
            self.quenched.push(Quenched {
                place,
                times: 1,
                last_day: day,
                given: false,
                barred_day: None,
            });
        }
        while self.quenched.len() > cap.max(1) {
            let oldest = self
                .quenched
                .iter()
                .enumerate()
                .min_by_key(|(_, q)| (q.last_day, q.place.stand.y, q.place.stand.x))
                .map_or(0, |(i, _)| i);
            self.quenched.remove(oldest);
        }
    }

    /// A founder's starting memory: "here my thirst ceased", at `place`,
    /// as if lived before the world began.
    pub(super) fn start_with(&mut self, place: DrinkingPlace, day: u32) {
        if self.quenched.iter().all(|q| q.place != place) {
            self.quenched.push(Quenched {
                place,
                times: 0,
                last_day: day,
                given: true,
                barred_day: None,
            });
        }
    }

    /// The water at `water` refused a drink: no place of it is kept.
    fn not_water(&mut self, water: Pos) {
        self.quenched.retain(|q| q.place.water != water);
    }

    /// What its thirst objective cost so far at `now`, in ticks: its time
    /// as the active one.
    fn thirst_cost(&self, now: u64) -> u64 {
        self.active
            .filter(|o| o.root == Root::Thirst)
            .map_or(0, |o| o.cost + now.saturating_sub(o.from))
    }
}

/// Thirst the new way (D60, second step): what a thirsty body does
/// (`Turn::Decide`), or `Turn::Go` when it bears its thirst, given up,
/// and the cascade goes on.
///
/// The reflexes first, always: at the water it drinks; water in its
/// sight, it walks there. Then, unless given up: the nearest place where
/// it lived its thirst ceasing, not barred today; else one of its own
/// seen walking away, it walks behind it ([`own_leaving`]); else it walks
/// on and looks. Given up, it bears its thirst; parched, it walks behind
/// its own or walks on and looks all the same, reflexes. A walk stopped
/// short of the water forgets the place seen, and leaves the place
/// remembered for the day.
pub(super) fn thirst(
    world: &World,
    rules: &Content,
    slot: &ObjectiveSlot,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    (seed, comings): (u64, u32),
    parched: bool,
) -> Turn {
    let map = world.map();
    let walk = |target| {
        Turn::Decide(Some(Decision {
            intention: Intention::MoveTo { body: id, target },
            why: Why::Thirst,
        }))
    };
    if let Some(water) = water_by(map, here) {
        mind.doing = Doing::Nothing;
        mind.slot.say(Means::DrinkHere);
        return Turn::Decide(Some(Decision {
            intention: Intention::Drink {
                body: id,
                at: water,
            },
            why: Why::Thirst,
        }));
    }
    let day = super::today_u32(world);
    if let Doing::ToDrink(place) = mind.doing
        && mind.stopped
    {
        // Stopped short of it: the world refused the way.
        mind.water.retain(|_, p| *p != place);
        for q in &mut mind.slot.quenched {
            if q.place == place {
                q.barred_day = Some(day);
            }
        }
        mind.doing = Doing::Nothing;
    }
    let sight = sight_at(world, rules, here);
    let in_sight = mind
        .water
        .values()
        .filter(|p| within(p.stand, here, sight) && within(p.water, here, sight))
        .min_by_key(|p| (far(p.stand, here), p.stand.y, p.stand.x))
        .copied();
    if let Some(place) = in_sight {
        mind.doing = Doing::ToDrink(place);
        mind.slot.say(Means::ToSeenWater);
        return walk(place.stand);
    }
    // Given up, it bears its thirst until it grows to its next notch;
    // parched, it presses too much to be borne: walking on and looking
    // is a reflex, whatever it cost.
    let mut borne = match mind.slot.thirst_borne {
        Some(was_parched) => was_parched || !parched,
        None => false,
    };
    if !borne {
        mind.slot.thirst_borne = None;
        let now = world.tick().0;
        let limit = slot.give_up_minutes(mind.will) * world.calendar().ticks_per_day() / 1440;
        if mind.slot.thirst_cost(now) > limit {
            mind.slot.thirst_borne = Some(parched);
            mind.slot.gives_up = true;
            borne = true;
        }
    }
    if borne && !parched {
        if matches!(
            mind.doing,
            Doing::ToDrink(_) | Doing::Exploring(Why::Thirst) | Doing::Behind(_)
        ) {
            mind.doing = Doing::Nothing;
        }
        return Turn::Go;
    }
    let remembered = mind
        .slot
        .quenched
        .iter()
        .filter(|q| !borne && q.barred_day != Some(day))
        .min_by_key(|q| (far(q.place.stand, here), q.place.stand.y, q.place.stand.x))
        .copied();
    if let Some(q) = remembered {
        mind.doing = Doing::ToDrink(q.place);
        mind.slot.say(if q.given {
            Means::ToStartWater
        } else {
            Means::ToRememberedWater
        });
        return walk(q.place.stand);
    }
    // No water in its sight, no place of its own: one of its own seen
    // walking away, it walks behind it, to where it sees it now.
    let steps = slot.behind();
    if let Some((own, at)) = own_leaving(world, (id, here), (sight, steps), mind) {
        mind.doing = Doing::Behind(own);
        mind.set_off_from = Some(here);
        mind.slot.say(Means::BehindOwn);
        if within(at, here, steps) {
            // A few steps behind it: it lets it walk on, and walks again
            // when it sees it farther, or stopped.
            mind.glance = Some(Glance::Lead(own));
            return Turn::Decide(None);
        }
        return walk(at);
    }
    if matches!(mind.doing, Doing::Behind(_)) {
        mind.doing = Doing::Nothing;
    }
    let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Thirst);
    // Looking, it keeps an eye on its mother, its father and its spouse:
    // it thinks again when it sees one of them set off.
    mind.glance = Some(Glance::Own);
    Turn::Decide(mind.says(looks, Means::LookForWater))
}

/// Whether a body standing on `here` sees `b`: within its sight, alive,
/// awake, on its own feet.
fn sees(b: &Body, here: Pos, sight: i32) -> bool {
    let c = b.condition();
    c.vitality.points() > 0 && !c.asleep && b.carried_by().is_none() && within(b.pos(), here, sight)
}

/// Whether `b` is seen from `here` walking away: it walks, and its next
/// step does not bring it nearer.
fn walks_away(b: &Body, here: Pos) -> bool {
    b.route()
        .next()
        .is_some_and(|next| far(next.tile(), here) > far(b.pos(), here))
}

/// The mother, the father and the spouse of `me`, those who live.
fn nearest_own<'a>(world: &'a World, me: &Body) -> impl Iterator<Item = &'a Body> {
    [me.mother(), me.father(), me.spouse()]
        .into_iter()
        .flatten()
        .filter_map(|k| world.body(k))
}

/// Walking on and looking for water, a body sees its mother, its father
/// or its spouse set off (D60, amended 28 November 2026): what its eyes
/// give between two thoughts, so that it thinks then
/// ([`super::Glance::Own`]) and walks behind ([`own_leaving`]).
pub(super) fn own_sets_off(world: &World, rules: &Content, me: &Body) -> bool {
    let here = me.pos();
    let sight = sight_at(world, rules, here);
    nearest_own(world, me).any(|b| b.id() != me.id() && sees(b, here, sight) && walks_away(b, here))
}

/// A few steps behind `own`, a body lets it walk on: whether it should
/// think again ([`super::Glance::Lead`]), `own` being out of its sight,
/// stopped, or farther than the content's `objective.behind_tiles`.
pub(super) fn lead_calls(world: &World, rules: &Content, me: &Body, own: BodyId) -> bool {
    let here = me.pos();
    let steps = rules
        .needs
        .objective
        .as_ref()
        .map_or(0, ObjectiveSlot::behind);
    world.body(own).is_none_or(|b| {
        !sees(b, here, sight_at(world, rules, here))
            || !b.is_walking()
            || !within(b.pos(), here, steps)
    })
}

/// One of `id`'s own that it sees walking away, and where it sees it now
/// (D60, amended 28 November 2026): a reflex of a thirsty body with no
/// water in its sight and no place of its own, a felt thing present and
/// an act on what is perceived. It walks to where the other stands, not
/// to where the other means to go: nothing of the other's mind is read.
///
/// **Its own**, by what the bodies say (as the hearth's "own" and the
/// kin of the sick): its mother, its father, its spouse, a child of its
/// body, one born of the same mother or father; in that order, the
/// nearest first.
///
/// **Seen**: within its sight (`sight` tiles on each axis, the ground's
/// under its feet, as water is seen), alive, awake, on its own feet.
///
/// **Walking away**: it walks, and its next step does not bring it
/// nearer. One coming to it is not followed: two with no water who see
/// each other would walk to each other and stand there.
///
/// The one it walks behind already is kept while seen and walking away,
/// or standing farther than `steps` tiles (the content's
/// `objective.behind_tiles`): where it stopped may be the water. Reached
/// and standing, it is let go; and so is it when the walk behind it ended
/// where it began (barred).
fn own_leaving(
    world: &World,
    (id, here): (BodyId, Pos),
    (sight, steps): (i32, i32),
    mind: &Mind,
) -> Option<(BodyId, Pos)> {
    let me = world.body(id)?;
    let seen = |b: &Body| b.id() != id && sees(b, here, sight);
    let leaving = |b: &Body| walks_away(b, here);
    if let Doing::Behind(kept) = mind.doing
        && let Some(b) = world.body(kept)
        && seen(b)
        && (leaving(b) || !within(b.pos(), here, steps))
        && !(mind.stopped && mind.set_off_from == Some(here))
    {
        return Some((kept, b.pos()));
    }
    // Its mother, its father, its spouse: known by their bodies.
    if let Some(b) = nearest_own(world, me).find(|b| seen(b) && leaving(b)) {
        return Some((b.id(), b.pos()));
    }
    // A child of its body, then one born of the same mother or father,
    // among the bodies in its sight.
    let rank = |b: &Body| {
        let born_of_it = |p: Option<BodyId>| p == Some(id);
        let shared = |a: Option<BodyId>, b: Option<BodyId>| a.is_some() && a == b;
        if born_of_it(b.mother()) || born_of_it(b.father()) {
            Some(0)
        } else if shared(b.mother(), me.mother()) || shared(b.father(), me.father()) {
            Some(1)
        } else {
            None
        }
    };
    let (low, high) = (
        Pos::new(here.x - sight, here.y - sight).chunk(),
        Pos::new(here.x + sight, here.y + sight).chunk(),
    );
    let mut best: Option<((u8, i64, BodyId), Pos)> = None;
    for cy in low.y..=high.y {
        for cx in low.x..=high.x {
            for b in world.bodies_in(ChunkPos::new(cx, cy)) {
                if let Some(rank) = rank(b).filter(|_| seen(b) && leaving(b)) {
                    let key = (rank, far(b.pos(), here), b.id());
                    if best.is_none_or(|(k, _)| key < k) {
                        best = Some((key, b.pos()));
                    }
                }
            }
        }
    }
    best.map(|((_, _, own), at)| (own, at))
}

/// Who tells the steps, and when.
struct Teller<'a> {
    id: BodyId,
    at: Moment,
    news: &'a mut Vec<News>,
}

impl Teller<'_> {
    /// Ticks as game minutes, a day 1,440 of them.
    fn minutes(&self, ticks: u64) -> u64 {
        ticks.saturating_mul(1440) / self.at.per_day.max(1)
    }

    fn step(&mut self, id: u32, step: ObjectiveStep, at: u64) {
        self.news.push(News::Objective {
            body: self.id,
            id,
            step,
            at,
        });
    }

    /// `o` ends at `now`, its cost counted.
    fn end(&mut self, o: Objective, how: ObjectiveEnd, now: u64) {
        self.step(
            o.id,
            ObjectiveStep::Ended {
                how,
                cost_minutes: self.minutes(o.cost),
            },
            now,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: BodyId = BodyId(7);
    const AT: Moment = Moment {
        now: 0,
        day: 0,
        per_day: 1440,
    };

    fn at(now: u64) -> Moment {
        Moment { now, ..AT }
    }

    fn steps(news: &[News]) -> Vec<(u32, ObjectiveStep)> {
        news.iter()
            .filter_map(|n| match n {
                News::Objective { id, step, .. } => Some((*id, *step)),
                _ => None,
            })
            .collect()
    }

    const THIRSTY: Felt = Felt {
        thirsty: true,
        hungry: false,
        asleep: false,
        cold: false,
    };

    #[test]
    fn a_decision_enters_the_slot_with_its_root_and_its_source() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.begin();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(10), &mut news);
        assert_eq!(
            steps(&news),
            vec![(
                0,
                ObjectiveStep::Born {
                    want: Want::Have(Thing::Food),
                    whom: ME,
                    root: Root::NoneFound,
                    parent: None,
                    means: Means::GatherStore,
                    source: Origin::Written,
                }
            )]
        );
        // The same means at the next thought: nothing is told.
        news.clear();
        slot.begin();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(20), &mut news);
        assert!(news.is_empty(), "told on change only");
        // A thought that asks nothing and says nothing: it holds.
        slot.begin();
        slot.settle(ME, (Felt::default(), false), 3, at(30), &mut news);
        assert!(news.is_empty(), "it holds, untold");
        assert_eq!(slot.active().map(|o| o.means), Some(Means::GatherStore));
    }

    #[test]
    fn a_felt_thing_interrupts_and_what_waited_is_resumed_with_its_cost() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(0), &mut news);
        slot.say(Means::ToKnownWater);
        slot.settle(ME, (THIRSTY, true), 3, at(100), &mut news);
        assert_eq!(slot.waiting().len(), 1);
        slot.say(Means::DrinkHere);
        slot.settle(ME, (THIRSTY, true), 3, at(130), &mut news);
        // It drank: the root ceased, and the gathering is resumed.
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(131), &mut news);
        let told = steps(&news);
        assert_eq!(
            told[1],
            (0, ObjectiveStep::Interrupted { cost_minutes: 100 })
        );
        assert!(matches!(
            told[2],
            (
                1,
                ObjectiveStep::Born {
                    root: Root::Thirst,
                    source: Origin::Written,
                    ..
                }
            )
        ));
        assert_eq!(
            told[3],
            (
                1,
                ObjectiveStep::Means {
                    means: Means::DrinkHere,
                    source: Origin::Reflex
                }
            )
        );
        assert_eq!(
            told[4],
            (
                1,
                ObjectiveStep::Ended {
                    how: ObjectiveEnd::Ceased,
                    cost_minutes: 31
                }
            )
        );
        assert_eq!(told[5], (0, ObjectiveStep::Resumed));
        assert_eq!(slot.active().map(|o| (o.id, o.cost)), Some((0, 100)));
        assert!(slot.waiting().is_empty(), "nothing waits any more");
    }

    #[test]
    fn the_cascade_moving_on_drops_what_no_root_judges_and_idle_empties_the_slot() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(0), &mut news);
        slot.say(Means::GoHome);
        slot.settle(ME, (Felt::default(), true), 3, at(60), &mut news);
        slot.say(Means::Idle);
        slot.settle(ME, (Felt::default(), false), 3, at(90), &mut news);
        let ends: Vec<_> = steps(&news)
            .into_iter()
            .filter_map(|(id, s)| match s {
                ObjectiveStep::Ended { how, cost_minutes } => Some((id, how, cost_minutes)),
                _ => None,
            })
            .collect();
        assert_eq!(
            ends,
            vec![
                (0, ObjectiveEnd::Dropped, 60),
                (1, ObjectiveEnd::Dropped, 30)
            ]
        );
        assert!(slot.active().is_none() && slot.waiting().is_empty());
    }

    #[test]
    fn one_more_waiting_than_the_content_allows_pushes_the_oldest_out() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        let hungry = Felt {
            hungry: true,
            ..THIRSTY
        };
        slot.say(Means::GatherHungry);
        slot.settle(ME, (hungry, true), 1, at(0), &mut news);
        slot.say(Means::ToKnownWater);
        slot.settle(ME, (hungry, true), 1, at(10), &mut news);
        // Exhausted, it falls asleep on its way, with no thought.
        slot.asleep(20);
        slot.settle(
            ME,
            (
                Felt {
                    asleep: true,
                    ..hungry
                },
                false,
            ),
            1,
            at(50),
            &mut news,
        );
        assert_eq!(slot.active().map(|o| o.means), Some(Means::FellAsleep));
        assert_eq!(slot.waiting().len(), 1, "the oldest was pushed out");
        assert!(steps(&news).contains(&(
            0,
            ObjectiveStep::Ended {
                how: ObjectiveEnd::Replaced,
                cost_minutes: 10
            }
        )));
        // The thirst waited from the tick it fell asleep, not from the
        // thought that noticed it.
        assert_eq!(slot.waiting()[0].cost, 10);
    }

    #[test]
    fn lain_down_for_the_night_it_sleeps_and_the_want_is_reached() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        let asleep = Felt {
            asleep: true,
            ..Felt::default()
        };
        slot.say(Means::Sleep);
        slot.settle(ME, (Felt::default(), true), 3, at(0), &mut news);
        // Asleep at the next tick with no thought; a gauge moves in its
        // sleep; it thinks again at dawn.
        slot.asleep(1);
        slot.asleep(300);
        slot.settle(ME, (asleep, false), 3, at(400), &mut news);
        slot.asleep(500);
        slot.settle(ME, (asleep, false), 3, at(600), &mut news);
        assert_eq!(
            steps(&news)[1..],
            [(
                0,
                ObjectiveStep::Ended {
                    how: ObjectiveEnd::Reached,
                    cost_minutes: 1
                }
            )]
        );
        assert!(slot.active().is_none(), "asleep, it is after nothing");
    }

    #[test]
    fn a_refusal_of_the_world_ends_what_the_cascade_then_lets_go() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), 3, at(0), &mut news);
        slot.refuse();
        slot.say(Means::GoHome);
        slot.settle(ME, (Felt::default(), true), 3, at(40), &mut news);
        assert!(steps(&news).contains(&(
            0,
            ObjectiveStep::Ended {
                how: ObjectiveEnd::Refused,
                cost_minutes: 40
            }
        )));
    }

    #[test]
    fn a_decision_no_branch_named_is_told_as_a_hole_and_the_unanswered_once_a_day() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.begin();
        let cold = Felt {
            hungry: true,
            cold: true,
            ..Felt::default()
        };
        slot.settle(ME, (cold, true), 3, at(0), &mut news);
        assert_eq!(slot.active().map(|o| o.means), Some(Means::Unlabelled));
        slot.settle(ME, (cold, false), 3, at(5), &mut news);
        assert!(!news.iter().any(|n| matches!(n, News::Unanswered { .. })));
        slot.settle(
            ME,
            (Felt::default(), false),
            3,
            Moment {
                now: 1500,
                day: 1,
                per_day: 1440,
            },
            &mut news,
        );
        assert!(news.contains(&News::Unanswered {
            body: ME,
            day: 0,
            thirst: false,
            hunger: true,
            cold: true,
            at: 1500
        }));
    }
}
