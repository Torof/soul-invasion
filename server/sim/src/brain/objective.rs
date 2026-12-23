//! The objective slot (D60; the project lead, 28 November 2026: "le
//! principe d'objectif dans une case du cerveau, la case objectif, et
//! tout le reste rentre dedans. Et ce sont des objectifs qui ont été
//! créés par les personnes, non pas par nous").
//!
//! A mind holds **one objective active and those waiting** (their
//! number written nowhere since the held list, 23 December 2026;
//! [`super::course`]). An objective, in its smallest form: **what**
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
//! **Honest roots** (lot 0a of the objectives, 9 December 2026): every
//! means wears the felt thing it serves, foreseen ones too
//! ([`Root::HungerAhead`], [`Root::HearthHungerAhead`], [`Root::Push`],
//! [`Root::Drowsy`]), named and not judged; the walk home takes its
//! reason's ([`Slot::say_home`]); a means chosen by its own weighing is
//! [`Origin::Weighed`]; and a rest on its walk serves the objective under
//! way ([`Slot::rest_serves`]) rather than leave a hole.
//!
//! **Second step: thirst the new way**, behind the content's
//! `objective.thirst` (off: the written way, bit for bit). The objective
//! is born of the thirst felt. Its means, the cheapest door first: the
//! **reflex** (at the water it drinks; water in its sight, it walks
//! there); its **own memory** of a place where it lived its thirst
//! ceasing, written when it drank there and by nothing else (a child
//! holds none until it drank); else **a water it noted**, seen on its
//! way or heard of at the fire, never drunk at; else it **walks on and
//! looks**. Nobody is born knowing its camp's water, and nobody walks
//! back to its camp to find the way to water. Held from thought to
//! thought, interrupted and resumed as any objective; never given up by
//! a clock, nor answered by walking behind one of its own (O50, 4
//! December 2026: before, given up after `give_up_minutes_by_will` and
//! walked behind its own seen walking away). Judged by the one judge:
//! the thirst ceased.
//!
//! **The activity written, not guessed** (step 2 of the core refound, 7
//! December 2026): the decision writes in the slot the activity it chose
//! for its body to go on with ([`super::going::Going`]); the thought over,
//! it is read from there ([`super::going::set_going`]).

use super::going::Going;
use super::{
    Decision, Doing, DrinkingPlace, Mind, News, Why, far, go_looking, hollow_to_drink, sight_at,
    water_by, within,
};
use crate::content::Content;
use crate::map::Pos;
use crate::{BodyId, Event, Intention, World};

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
    /// None found: the decision answers no felt thing of the moment (a
    /// trial of its hands begun from no problem: curiosity; a deed its
    /// hands keep, whose problem the mind does not keep; nothing to do).
    NoneFound,
    /// The attachment alarm (D69): a young child's carer seen walking
    /// away, or out of its sight, or seen standing, the child kept by
    /// her (O16, amended 1 December 2026): perceived, never a feeling
    /// added.
    CarerAway,
    /// Hunger foreseen, its own and its hearth's (lot 0a of the
    /// objectives, 9 December 2026): the store it believes a journée needs
    /// not met (O11, its own counts), the food it carries home, the day's
    /// group and look out said at the fire. Named, not judged.
    HungerAhead,
    /// Its hearth's hunger foreseen (D58): what it puts by at its hearth's
    /// reserve, for its own and its young. Named, not judged.
    HearthHungerAhead,
    /// The lack lived here (D56's push: its recent journées here worse
    /// than its usual ones of the season), at the root of a move. Named,
    /// not judged.
    Push,
    /// Drowsy, the night come (the body's rhythm, read with the dark):
    /// it lies down for the night, or walks home to sleep with its own.
    /// Named, not judged: the sleep it wanted is read as reached.
    Drowsy,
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
    /// Chosen by its own weighing (D61: gain, cost and risk read from its
    /// own beliefs and notes), not by an order we wrote: where it gathers
    /// (`place_to_gather`), its trip's plans (`weigh::plans`), the move
    /// (`weigh_move`, its push), the search for its kin, the walk home
    /// in the dark (the dark weighed, G1a).
    Weighed,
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
    /// Nothing seen, nothing known: it walks on and looks for water.
    LookForWater,
    /// It walks to a water it noted, seen on its way or heard of at the
    /// fire, and never drank at (the new way of thirst).
    ToNotedWater,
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
            M::DrinkHere | M::ToSeenWater | M::LookForWater => (W::Cease, R::Thirst, S::Reflex),
            M::ToKnownWater => (W::Cease, R::Thirst, S::Written),
            M::ToNotedWater => (W::Cease, R::Thirst, S::Heard),
            M::ToRememberedWater => (W::Cease, R::Thirst, S::OwnMemory),
            M::ToStartWater => (W::Cease, R::Thirst, S::StartingMemory),
            M::FeedYoung => (W::Cease, R::YoungHungry, S::Reflex),
            M::ToFeedYoung => (W::Cease, R::YoungHungry, S::Written),
            M::EatCarried | M::EatSeen | M::ToFoodSeen | M::LookForFood => {
                (W::Cease, R::Hunger, S::Reflex)
            }
            M::EatAtHearth => (W::Cease, R::Hunger, S::Written),
            M::GatherHungry => (W::Cease, R::Hunger, S::Weighed),
            M::SearchKin => (W::Cease, R::KinAbsent, S::Weighed),
            M::BehindCarer | M::ToCarer | M::ByCarer => {
                (W::BeAt(Spot::ByCarer), R::CarerAway, S::Reflex)
            }
            M::LookForCarer => (W::BeAt(Spot::ByCarer), R::CarerAway, S::OwnMemory),
            M::HandsProblem => (W::Have(Thing::Made), R::Refusal, S::Trial),
            M::HandsTrial => (W::Have(Thing::Made), R::NoneFound, S::Trial),
            M::HandsKept => (W::Have(Thing::Made), R::NoneFound, S::KeptDeed),
            M::PutDown => (W::Have(Thing::HearthFood), R::HearthHungerAhead, S::Written),
            M::GatherStore => (W::Have(Thing::Food), R::HungerAhead, S::Weighed),
            M::Move => (W::BeAt(Spot::NewHome), R::Push, S::Weighed),
            M::Group => (W::BeAt(Spot::GroupPlace), R::HungerAhead, S::Written),
            M::LookOut => (W::BeAt(Spot::Farther), R::HungerAhead, S::Written),
            M::TripOn => (W::BeAt(Spot::Farther), R::HungerAhead, S::Weighed),
            M::StayOut => (W::BeAt(Spot::Here), R::HungerAhead, S::Weighed),
            M::Sleep => (W::BeAt(Spot::Bed), R::Drowsy, S::Reflex),
            // By day; by night its root and origin are said with it
            // ([`Slot::say_home`]).
            M::GoHome => (W::BeAt(Spot::Camp), R::HungerAhead, S::Written),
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
    /// Pushed out of the waiting ones by something more pressing (told
    /// no more since the held list, 23 December 2026: nothing counts them).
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
    /// Its thirst, any (P1, 14 December 2026: the judge reads the gauge,
    /// not the old threshold `THIRSTY`).
    pub thirst: bool,
    /// Its hunger, any (the same).
    pub hunger: bool,
    /// Past the old thresholds `THIRSTY` and `HUNGRY`: the probe of what
    /// was left unanswered reads them, nothing decides by them.
    pub thirsty: bool,
    pub hungry: bool,
    pub asleep: bool,
    pub cold: bool,
}

impl Felt {
    fn has(self, root: Root) -> bool {
        match root {
            Root::Thirst => self.thirst,
            Root::Hunger => self.hunger,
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

/// What a thought said it took: the means, for whom when not for itself,
/// and the root and origin it read them by ([`Means::reading`], or what
/// the branch knew of it: why it walks home, [`Slot::say_home`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Said {
    /// The means.
    pub(super) means: Means,
    /// For whom, when not for itself.
    pub(super) whom: Option<BodyId>,
    /// The felt thing it answers.
    root: Root,
    /// Where the means comes from.
    source: Origin,
    /// The objective a rest on its walk serves, by its number
    /// ([`Slot::rest_serves`]).
    serves: Option<u32>,
}

impl Said {
    fn of(means: Means, whom: Option<BodyId>) -> Self {
        let (_, root, source) = means.reading();
        Said {
            means,
            whom,
            root,
            source,
            serves: None,
        }
    }
}

/// A mind's slot: its active objective, those waiting, and what the
/// thought under way said.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Slot {
    /// The active one.
    active: Option<Objective>,
    /// Those waiting, the oldest first.
    waiting: Vec<Objective>,
    /// What the thought under way said: the means, for whom when not for
    /// itself, and the root and origin it read them by.
    pub(super) said: Option<Said>,
    /// The activity the thought under way chose for its body to go on
    /// with, piece after piece with no thought ([`super::going`]): written
    /// by the decision that chose it, read when the thought is over
    /// ([`super::going::set_going`]).
    going: Option<Going>,
    /// The point of its walk by its map ([`super::carte::Walk`]) the
    /// thought under way chose to walk to: a leg of that walk.
    leg: Option<Pos>,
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
    /// The felt things left unanswered on a day: the day, thirst, hunger,
    /// cold.
    borne: (u32, [bool; 3]),
}

impl Slot {
    /// Its lists that can grow, summed into `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("mind/slot/waiting", self.waiting.len());
        inv.add("mind/slot/quenched", self.quenched.len());
    }

    /// The thought under way takes `means`.
    pub(super) fn say(&mut self, means: Means) {
        self.say_for(means, None);
    }

    /// The thought under way takes `means` for `whom`.
    pub(super) fn say_for(&mut self, means: Means, whom: Option<BodyId>) {
        self.said = Some(Said::of(means, whom));
    }

    /// The thought under way walks home for `reason`, one of the brain's
    /// `STOP_` reasons ([`super::STOP_NIGHT`]: the night come): by night
    /// it walks home to sleep with its own, its walk in the dark weighed
    /// (G1a); by day, the food it carries home or the hearth's share, its
    /// hunger foreseen.
    pub(super) fn say_home(&mut self, reason: u8) {
        self.say(Means::GoHome);
        if reason == super::STOP_NIGHT
            && let Some(said) = self.said.as_mut()
        {
            said.root = Root::Drowsy;
            said.source = Origin::Weighed;
        }
    }

    /// The thought under way, having said nothing, sits to rest on its
    /// walk (D61): the rest serves the objective under way, and takes its
    /// means (lot 0a of the objectives, 9 December 2026: before, a hole,
    /// `Unlabelled`, that let the objective go). With none under way, or
    /// the one it served over at this thought (its felt thing ceased), it
    /// serves nothing: nothing to do.
    pub(super) fn rest_serves(&mut self) {
        if self.said.is_some() {
            return;
        }
        self.said = Some(self.active.map_or(Said::of(Means::Idle, None), |o| {
            let (_, _, source) = o.means.reading();
            Said {
                means: o.means,
                whom: Some(o.whom),
                root: o.root,
                source,
                serves: Some(o.id),
            }
        }));
    }

    /// A thought begins: nothing said yet, no activity chosen.
    pub(super) fn begin(&mut self) {
        self.said = None;
        self.going = None;
        self.leg = None;
    }

    /// The thought under way chooses the activity `going`.
    pub(super) fn chooses(&mut self, going: Going) {
        self.going = Some(going);
    }

    /// The thought under way chooses to walk to `point`, the next point of
    /// its walk by its map, or (`None`) to no point of it.
    pub(super) fn by_map(&mut self, point: Option<Pos>) {
        self.leg = point;
    }

    /// The thought under way lets go the activity it chose: its decision
    /// is replaced by another that sets none going (a rest, a walk behind
    /// its group).
    pub(super) fn chooses_none(&mut self) {
        self.going = None;
        self.leg = None;
    }

    /// The activity the thought chose, `decision` the one it took: what it
    /// chose by name, else a leg of its walk by its map when it walks to
    /// the point it chose.
    pub(super) fn chosen(&self, decision: &Decision) -> Option<Going> {
        self.going.or_else(|| match decision.intention {
            Intention::MoveTo { target, .. } if self.leg == Some(target) => {
                Some(Going::Leg(decision.why))
            }
            _ => None,
        })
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

    /// Whether its list ended, as it can see or feel (weigh on news, 23
    /// December 2026): it holds no objective, or only to stay; the felt
    /// thing at its objective's root ceased (the slot's one judge); or it
    /// stands at its camp, `home`, that its objective wanted to be at.
    pub(super) fn ended(&self, felt: Felt, home: bool) -> Option<super::cost::News> {
        use super::cost::News;
        let Some(o) = self.active else {
            return Some(News::NoObjective);
        };
        if matches!(o.means, Means::Idle | Means::StayOut) {
            Some(News::Staying)
        } else if o.root.judged() && !felt.has(o.root) {
            Some(News::Ceased)
        } else if home && matches!(o.want, Want::BeAt(Spot::Camp | Spot::Bed)) {
            Some(News::AtCamp)
        } else {
            None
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
    /// it asked its body something. Those waiting are not counted (the
    /// held list, weighing step 2, 23 December 2026: before, three at
    /// most, one more pushing the oldest out; they wait while the felt
    /// thing at their root lasts).
    pub(super) fn settle(
        &mut self,
        id: BodyId,
        (felt, decided): (Felt, bool),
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
        // Fallen asleep with no thought, at that tick.
        self.abed &= felt.asleep;
        if let Some(when) = self.dozed.take() {
            if let Some(mut o) = self.active.take_if(|o| o.means == Means::Sleep) {
                // Lain down for the night, it sleeps: what it wanted came.
                o.cost += when.saturating_sub(o.from);
                tell.end(o, ObjectiveEnd::Reached, when);
                self.abed = felt.asleep;
            } else if !self.abed && self.active.is_none_or(|o| o.means != Means::FellAsleep) {
                let said = Said::of(Means::FellAsleep, None);
                self.take((said, id), (when, false), &mut tell);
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
            (None, true) => Some(Said::of(Means::Unlabelled, None)),
            // The objective its rest served ended at this thought: its
            // rest serves nothing.
            (Some(said), _)
                if said
                    .serves
                    .is_some_and(|n| self.active.is_none_or(|o| o.id != n)) =>
            {
                Some(Said::of(Means::Idle, None))
            }
            (said, _) => said,
        };
        if let Some(said) = said {
            self.take(
                (said, said.whom.unwrap_or(id)),
                (at.now, refused),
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
        (said, whom): (Said, BodyId),
        (now, refused): (u64, bool),
        tell: &mut Teller<'_>,
    ) {
        let Said {
            means,
            root,
            source,
            ..
        } = said;
        let (want, _, _) = means.reading();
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
            };
        } else {
            self.quenched.push(Quenched {
                place,
                times: 1,
                last_day: day,
                given: false,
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
            });
        }
    }

    /// The water at `water` refused a drink: no place of it is kept.
    fn not_water(&mut self, water: Pos) {
        self.quenched.retain(|q| q.place.water != water);
    }
}

/// Which water a thirsty body goes for: the one reading of it, made by
/// its weighing for the drink it weighs and by its act for the drink it
/// does ([`which_water`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Water {
    /// At a drinking place: it drinks the water at this tile.
    Here(Pos),
    /// Water in a hollow it carries or sees: it drinks, or walks there.
    Hollow(Intention),
    /// A drinking place in its sight.
    Seen(DrinkingPlace),
    /// A place it drank at or a water it noted, open by its map.
    Known(DrinkingPlace, Means),
    /// Every water it knows lies beyond an obstacle it keeps: the
    /// nearest, which it searches a way round to.
    Barred(DrinkingPlace, Means),
    /// It knows no water: it looks for one.
    Look,
}

impl Water {
    /// Where its drink is, `None` when it looks for water. A water
    /// beyond an obstacle is read where it lies; the search of a way
    /// round that finds none looks for water instead: a simplification,
    /// named.
    pub(super) fn at(&self, here: Pos) -> Option<Pos> {
        match self {
            Water::Here(_) => Some(here),
            Water::Hollow(Intention::MoveTo { target, .. }) => Some(*target),
            Water::Hollow(_) => Some(here),
            Water::Seen(p) | Water::Known(p, _) | Water::Barred(p, _) => Some(p.stand),
            Water::Look => None,
        }
    }
}

/// Which water a thirsty body goes for (D60, second step), read once for
/// its weighing and its act (23 December 2026: before, its weighing read
/// the nearest water it had noted by the straight line, or water looked
/// for a sight away at even odds when that bound was the better, while
/// its act walked to the water its map put nearest and never looked
/// while it knew one: a third of the thirst walks went more than twice
/// as far as weighed, the guess weighed 60 tiles away and the water
/// walked to 400).
///
/// The reflexes first, always: at the water it drinks; water in a hollow
/// it carries or sees, it drinks or walks there; water in its sight, it
/// walks there. Then, of the places where it lived its thirst ceasing and
/// the waters it noted (seen on its way, heard of at the fire), the one
/// its map puts nearest by the walk ([`Mind::walk_cost`], lot 3c), the
/// water drunk at first at an equal walk; else it looks. A water beyond
/// an obstacle its map keeps from here is out of reach (lot 2 of the
/// mental map, 4 December 2026: before, a walk stopped short forgot the
/// water seen or noted and left the place remembered for the day).
///
/// `held`: the place of the drink it holds (an objective of its list,
/// the walk it is on): while it knows that water open, that one, as it
/// was weighed.
///
/// Not read: water looked for near it while it knows a far one. It would
/// take a belief of where water lies, as its search for food has
/// ([`super::search_hope`]): missing, named.
pub(super) fn which_water(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &Mind,
    held: Option<Pos>,
) -> Water {
    if let Some(water) = water_by(world.map(), here) {
        return Water::Here(water);
    }
    let sight = sight_at(world, rules, here);
    let open = |p: &DrinkingPlace| !mind.barred(world, rules, (here, p.stand));
    // The places where it lived its thirst ceasing and the waters it
    // noted, seen on its way or heard of at the fire (O5, 4 December
    // 2026).
    let drunk = || {
        mind.slot.quenched.iter().map(|q| {
            let means = if q.given {
                Means::ToStartWater
            } else {
                Means::ToRememberedWater
            };
            (q.place, means, 0)
        })
    };
    let noted = || mind.water.values().map(|p| (*p, Means::ToNotedWater, 1));
    if let Some(at) = held
        && let Some((place, means, _)) = drunk()
            .chain(noted())
            .find(|(p, _, _)| p.stand == at && open(p))
    {
        return Water::Known(place, means);
    }
    let in_sight = mind
        .water
        .values()
        .filter(|p| within(p.stand, here, sight) && within(p.water, here, sight) && open(p))
        .min_by_key(|p| (far(p.stand, here), p.stand.y, p.stand.x))
        .copied();
    // Water in a hollow is water (D57, amended 29 November 2026): in one
    // it carries it drinks; to one lying in its sight, nearer than the
    // water it sees, it walks.
    if let Some(intention) = hollow_to_drink(world, rules, (id, here), in_sight) {
        return Water::Hollow(intention);
    }
    if let Some(place) = in_sight {
        return Water::Seen(place);
    }
    // Each water it knows weighed by the walk its map gives there (lot 3c
    // of the mental map): its known way, else the line times its learnt
    // detour. Before, by the straight line, while it walked its known
    // way: from a point of that way behind it the other water was the
    // nearer, and a body walked between two points 638 times in a journée
    // and died of thirst (seed 503, person 11).
    // The waters drunk at and the waters noted weighed together by that
    // walk (D61, one weighing; 8 December 2026, seed 733, person 47:
    // after a move, a water drunk at 2.35 km away was walked to before a
    // water seen 90 m away, the waters drunk at always tried first; 37 %
    // of the walks to a water drunk at more than 500 m away had a water
    // noted at less than half the walk). At an equal walk, the water
    // drunk at: it knows that one gives.
    let known = drunk()
        .chain(noted())
        .filter(|(p, _, _)| open(p))
        .min_by_key(|&(p, _, rank)| {
            (
                mind.walk_cost(world, rules, (here, p.stand)),
                rank,
                p.stand.y,
                p.stand.x,
            )
        });
    if let Some((place, means, _)) = known {
        return Water::Known(place, means);
    }
    // Every water it knows lies beyond an obstacle it keeps (lot 2b of
    // the mental map): the nearest, as its home.
    drunk()
        .map(|(p, _, _)| (p, Means::ToRememberedWater))
        .chain(mind.water.values().map(|p| (*p, Means::ToNotedWater)))
        .min_by_key(|(p, _)| (far(p.stand, here), p.stand.y, p.stand.x))
        .map_or(Water::Look, |(place, means)| Water::Barred(place, means))
}

/// Thirst the new way (D60, second step): what a thirsty body does, the
/// water [`which_water`] reads, `held` the place of the drink it holds.
/// Beyond an obstacle, still thirsty, it searches a way round to it, as
/// to its home; with none, it looks for water. Never given up by a
/// clock, never answered by walking behind another (O50, 4 December
/// 2026).
pub(super) fn thirst(
    world: &World,
    rules: &Content,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
    (seed, comings, held): (u64, u32, Option<Pos>),
) -> Option<Decision> {
    let walk = |target| {
        Some(Decision {
            intention: Intention::move_to(id, target),
            why: Why::Thirst,
        })
    };
    let water = which_water(world, rules, (id, here), mind, held);
    if let Doing::ToDrink(_) = mind.doing
        && mind.stopped
        && !matches!(water, Water::Here(_))
    {
        // Stopped short of it: what barred it is kept by its map.
        mind.doing = Doing::Nothing;
    }
    match water {
        Water::Here(water) => {
            mind.doing = Doing::Nothing;
            mind.slot.say(Means::DrinkHere);
            Some(Decision {
                intention: Intention::Drink {
                    body: id,
                    at: water,
                },
                why: Why::Thirst,
            })
        }
        Water::Hollow(intention) => {
            mind.doing = Doing::Nothing;
            mind.slot.say(Means::ToSeenWater);
            Some(Decision {
                intention,
                why: Why::Thirst,
            })
        }
        Water::Seen(place) => {
            mind.doing = Doing::ToDrink(place);
            mind.slot.say(Means::ToSeenWater);
            walk(place.stand)
        }
        Water::Known(place, means) => {
            mind.doing = Doing::ToDrink(place);
            mind.slot.say(means);
            walk(place.stand)
        }
        Water::Barred(place, means) => {
            if let Some(step) = super::detour_step(world, rules, mind, (id, here, place.stand)) {
                mind.doing = Doing::ToDrink(place);
                mind.slot.say(means);
                return walk(step);
            }
            let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Thirst);
            mind.says(looks, Means::LookForWater)
        }
        Water::Look => {
            let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Thirst);
            mind.says(looks, Means::LookForWater)
        }
    }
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
        thirst: true,
        hunger: false,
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
        slot.settle(ME, (Felt::default(), true), at(10), &mut news);
        assert_eq!(
            steps(&news),
            vec![(
                0,
                ObjectiveStep::Born {
                    want: Want::Have(Thing::Food),
                    whom: ME,
                    root: Root::HungerAhead,
                    parent: None,
                    means: Means::GatherStore,
                    source: Origin::Weighed,
                }
            )]
        );
        // The same means at the next thought: nothing is told.
        news.clear();
        slot.begin();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), at(20), &mut news);
        assert!(news.is_empty(), "told on change only");
        // A thought that asks nothing and says nothing: it holds.
        slot.begin();
        slot.settle(ME, (Felt::default(), false), at(30), &mut news);
        assert!(news.is_empty(), "it holds, untold");
        assert_eq!(slot.active().map(|o| o.means), Some(Means::GatherStore));
    }

    #[test]
    fn a_felt_thing_interrupts_and_what_waited_is_resumed_with_its_cost() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        slot.say(Means::ToKnownWater);
        slot.settle(ME, (THIRSTY, true), at(100), &mut news);
        assert_eq!(slot.waiting().len(), 1);
        slot.say(Means::DrinkHere);
        slot.settle(ME, (THIRSTY, true), at(130), &mut news);
        // It drank: the root ceased, and the gathering is resumed.
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), at(131), &mut news);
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
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        slot.say(Means::GoHome);
        slot.settle(ME, (Felt::default(), true), at(60), &mut news);
        slot.say(Means::Idle);
        slot.settle(ME, (Felt::default(), false), at(90), &mut news);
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
    fn walking_home_takes_its_reason_for_its_root() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        let born = |news: &[News]| {
            steps(news)
                .into_iter()
                .filter_map(|(_, s)| match s {
                    ObjectiveStep::Born { root, source, .. } => Some((root, source)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        slot.begin();
        slot.say_home(super::super::STOP_FULL);
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        // By night: another reason, another objective, its walk in the
        // dark weighed.
        slot.begin();
        slot.say_home(super::super::STOP_NIGHT);
        slot.settle(ME, (Felt::default(), true), at(60), &mut news);
        assert_eq!(
            born(&news),
            vec![
                (Root::HungerAhead, Origin::Written),
                (Root::Drowsy, Origin::Weighed)
            ]
        );
        assert_eq!(slot.active().map(|o| o.means), Some(Means::GoHome));
    }

    #[test]
    fn a_rest_on_its_walk_serves_the_objective_under_way() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        slot.begin();
        slot.say(Means::GatherStore);
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        // A thought that says nothing sits it down on its walk: the same
        // objective goes on, untold, and no hole.
        news.clear();
        slot.begin();
        slot.rest_serves();
        slot.settle(ME, (Felt::default(), true), at(30), &mut news);
        assert!(news.is_empty(), "the same objective, untold");
        assert_eq!(
            slot.active().map(|o| (o.id, o.means)),
            Some((0, Means::GatherStore))
        );
        // Its hunger ceased at the thought it sits: the rest serves
        // nothing, and no hole either.
        let mut slot = Slot::default();
        let hungry = Felt {
            hunger: true,
            hungry: true,
            ..Felt::default()
        };
        slot.begin();
        slot.say(Means::GatherHungry);
        slot.settle(ME, (hungry, true), at(0), &mut news);
        news.clear();
        slot.begin();
        slot.rest_serves();
        slot.settle(ME, (Felt::default(), true), at(30), &mut news);
        assert!(slot.active().is_none());
        assert!(
            !steps(&news)
                .iter()
                .any(|(_, s)| matches!(s, ObjectiveStep::Born { .. }))
        );
    }

    #[test]
    fn those_waiting_are_not_counted_and_wait_while_their_felt_thing_lasts() {
        let mut slot = Slot::default();
        let mut news = Vec::new();
        let hungry = Felt {
            hunger: true,
            hungry: true,
            ..THIRSTY
        };
        slot.say(Means::GatherHungry);
        slot.settle(ME, (hungry, true), at(0), &mut news);
        slot.say(Means::ToKnownWater);
        slot.settle(ME, (hungry, true), at(10), &mut news);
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
            at(50),
            &mut news,
        );
        assert_eq!(slot.active().map(|o| o.means), Some(Means::FellAsleep));
        assert_eq!(slot.waiting().len(), 2, "its hunger and its thirst wait");
        assert!(!steps(&news).iter().any(|(_, step)| matches!(
            step,
            ObjectiveStep::Ended {
                how: ObjectiveEnd::Replaced,
                ..
            }
        )));
        // The thirst waited from the tick it fell asleep, not from the
        // thought that noticed it.
        assert_eq!(slot.waiting()[1].cost, 10);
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
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        // Asleep at the next tick with no thought; a gauge moves in its
        // sleep; it thinks again at dawn.
        slot.asleep(1);
        slot.asleep(300);
        slot.settle(ME, (asleep, false), at(400), &mut news);
        slot.asleep(500);
        slot.settle(ME, (asleep, false), at(600), &mut news);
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
        slot.settle(ME, (Felt::default(), true), at(0), &mut news);
        slot.refuse();
        slot.say(Means::GoHome);
        slot.settle(ME, (Felt::default(), true), at(40), &mut news);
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
        slot.settle(ME, (cold, true), at(0), &mut news);
        assert_eq!(slot.active().map(|o| o.means), Some(Means::Unlabelled));
        slot.settle(ME, (cold, false), at(5), &mut news);
        assert!(!news.iter().any(|n| matches!(n, News::Unanswered { .. })));
        slot.settle(
            ME,
            (Felt::default(), false),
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
