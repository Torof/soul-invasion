//! The skeleton of the one weighing (study N3, § 3 and § 4, 12 December
//! 2026): what a body decides, read from proposers instead of one cascade.
//!
//! The 19 steps of the old `decide_own` are 19 proposers ([`Step`]); each
//! reads what the body sees and knows, and offers what it would do
//! ([`Offer`]), or nothing. Today they are read in the old order, the
//! [`RANK`], marked [`Origin::Written`]: it is written by us, not weighed.
//! Later lots take each act out of the rank into the valued weighing, one
//! act a lot (block 4 of the plan); nothing here changes what a body does.
//!
//! The first lot out (the night weighed, 12 December 2026): J3, the hungry
//! told to sleep on their hunger, and J4, the way « sleep out », a goal or
//! a search laying a body down where it stands, are gone from [`hunger`]
//! and [`lie_down`]; by night their acts are tonight's idea (the evening
//! one weighing, 17 December 2026, [`trip_turn`], `dark::plans`): home,
//! lie here, or what the hand reaches.
//!
//! The study's three conditions:
//! 1. the proposers are read in the rank's order, and the first that
//!    answers is taken ([`decide_own`]);
//! 2. choosing and acting are split: a proposer offers, [`act`] writes the
//!    offer's last writes to the mind (what it is doing, what it says, the
//!    way it goes, a wake), in the order the cascade wrote them. What a
//!    proposer writes while it reads (a walk found barred, a goal ended,
//!    the trip weighed) stays where it was read, since the proposers after
//!    it read it;
//! 3. no new judge, wake or random draw.

use std::collections::BTreeMap;

use super::shadow::{self, First, Kind as SKind, Piece, Rival};
use super::{
    Body, BodyId, Content, DarkFear, Decision, Doing, Food, Goal, GoalEnd, Going, Group, Intention,
    Land, Means, Mind, News, NightLived, Origin, Placed, Pos, RouteStep, Store, TripChoice, Turn,
    Wake, Way, Why, World, at_place, barred_food_detour, carried_food, carried_kj, carte, causes,
    clear_line, dark, detour_step, end_goal, far, fears, feet_clear, fire, follow_or_wait,
    food_to_go_for, found_again, go_for, go_looking, goal, goal_ends, group_turn, handwork,
    hears_camp, hollow_to_drink, home_ground, home_reason, home_walk_stopped, in_the_dark,
    keep_obstacle, knows_camp, light_left_umin, look_out, lost_in_the_dark, objective, on_the_way,
    pasts, place_of, place_side, planned, point_reached, pooling, problems, ripe_known, search,
    see_mates_gone, seen_on_line, set_off, setting_off, sight_at, skirted_on_line, stand_on,
    stopped_short, today, too_dark, water_by, way_back, way_remembered, within, worth,
};
use crate::Condition;

/// A proposer: one step of the old cascade, named for what it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// Asleep, it sleeps on (a law of the body).
    Asleep,
    /// The group weighed by sequences (lot P1 of the thought): what it
    /// holds (the gathering, the gesture, a walk to drink, eat or gather)
    /// against thirst, eating carried or at its hearth, and hunger.
    Weighed,
    /// Thirst: a rival of the group.
    Thirst,
    /// Food it saw another lay (lot 4b): a rival of the weighing only.
    Take,
    /// Hungry at its camp: its hearth's reserve.
    EatAtHearth,
    /// Hungry: what it carries.
    EatCarried,
    /// At its camp: what it lays at its hearth's reserve.
    PutDown,
    /// Hungry: food seen, a place to gather.
    Hunger,
    /// Looking for food (the block's wake, 22 December 2026): a rival of
    /// the weighing only, beside the place it would gather.
    LookFood,
    /// Its search for an absent kin.
    SearchKin,
    /// Its problems and its hands.
    Hands,
    /// A look, where it stands or at a point in view (lot 2 of
    /// « apprendre »): a rival of the weighing only, never in the rank.
    Look,
    /// The day's plan said at the fire: the move, a group's turn, a look
    /// out.
    FirePlan,
    /// Wood for its fire (lot 3b): a rival of the weighing only.
    Wood,
    /// What its hands' ways lack (lot 3b): a rival of the weighing only.
    Seek,
    /// A branch on its fire in embers (lot 3b): a rival of the weighing
    /// only.
    Tend,
    /// It stays where it stands, by day resting, by night lying down: the
    /// last line, when its weighing chose to stay and nothing it does not
    /// weigh yet answered (lot 3a); a walk home a step that does not weigh
    /// yet asked for (lot 3b).
    Stay,
}

impl Step {
    /// Its name in the report (the shadow weighing, lot P0 of the thought).
    pub(super) fn name(self) -> &'static str {
        match self {
            Step::Asleep => "asleep",
            Step::Weighed => "weighed",
            Step::Thirst => "thirst",
            Step::Take => "take",
            Step::EatAtHearth => "eat_at_hearth",
            Step::EatCarried => "eat_carried",
            Step::PutDown => "put_down",
            Step::Hunger => "hunger",
            Step::LookFood => "look_food",
            Step::SearchKin => "search_kin",
            Step::Hands => "hands",
            Step::Look => "look",
            Step::FirePlan => "fire_plan",
            Step::Wood => "wood",
            Step::Seek => "seek",
            Step::Tend => "tend",
            Step::Stay => "stay",
        }
    }
}

/// The order the proposers are read in: the old cascade's, written by us,
/// not weighed (study N3, § 4). Since lot 3a, the steps after
/// [`Step::Weighed`] are what the one weighing does not weigh yet, read
/// when it chose to stay; staying is the last line. It shrinks as each act
/// leaves it for the weighing, and goes with the last one (lot 6).
///
/// Lot T1 (the course held, 22 December 2026): the step « continue », what
/// it already did going on, is gone; what it held is its course, held by
/// the weighing's step, an act's end a test ([`weighed`]). Lot T2 (the
/// list): the step « goal held » is gone; its project is a goal of its
/// list ([`project_ends`]).
pub(super) const RANK: [Step; 7] = [
    Step::Asleep,
    Step::Weighed,
    Step::PutDown,
    Step::SearchKin,
    Step::Hands,
    Step::FirePlan,
    Step::Stay,
];

/// Where the rank comes from: written by us (study N3, § 4).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the label of the rank, read by the shadow weighing to come"
    )
)]
pub(super) const RANK_ORIGIN: Origin = Origin::Written;

/// What a proposer offers: the decision, and the mind's writes that do it.
#[derive(Debug)]
pub(super) struct Offer {
    /// The proposer it came from.
    pub from: Step,
    pub decision: Option<Decision>,
    pub act: Act,
}

/// The writes an offer taken makes to the mind, in the cascade's order.
#[derive(Debug, Default)]
pub(super) struct Act {
    doing: Option<Doing>,
    said: Option<Said>,
    going: Option<Going>,
    wake: Option<Wake>,
}

/// What an offer taken says in the mind's objective slot (D60).
#[derive(Debug, Clone, Copy)]
enum Said {
    Means(Means),
    For(Means, Option<BodyId>),
    Home(u8),
    Asleep(u64),
    /// Said only when a decision is taken ([`Mind::says`]).
    IfDecided(Means),
}

impl Offer {
    /// An offer of `decision`, its proposer stamped when it is read.
    fn of(decision: impl Into<Option<Decision>>) -> Self {
        Self {
            from: Step::Weighed,
            decision: decision.into(),
            act: Act::default(),
        }
    }

    fn doing(mut self, doing: Doing) -> Self {
        self.act.doing = Some(doing);
        self
    }

    fn say(mut self, means: Means) -> Self {
        self.act.said = Some(Said::Means(means));
        self
    }

    fn said(mut self, said: Said) -> Self {
        self.act.said = Some(said);
        self
    }

    /// Said only when it decides something ([`Mind::says`]).
    fn says(mut self, means: Means) -> Self {
        self.act.said = Some(Said::IfDecided(means));
        self
    }

    fn going(mut self, going: Going) -> Self {
        self.act.going = Some(going);
        self
    }

    fn wake(mut self, why: Wake) -> Self {
        self.act.wake = Some(why);
        self
    }
}

/// The offer taken, done: its writes to the mind, in the cascade's order.
fn act(offer: Offer, mind: &mut Mind) -> Option<Decision> {
    let Act {
        doing,
        said,
        going,
        wake,
    } = offer.act;
    if let Some(doing) = doing {
        mind.doing = doing;
    }
    match said {
        Some(Said::Means(means)) => mind.slot.say(means),
        Some(Said::For(means, whom)) => mind.slot.say_for(means, whom),
        Some(Said::Home(reason)) => mind.slot.say_home(reason),
        Some(Said::Asleep(now)) => mind.slot.asleep(now),
        Some(Said::IfDecided(means)) if offer.decision.is_some() => mind.slot.say(means),
        Some(Said::IfDecided(_)) | None => {}
    }
    if let Some(going) = going {
        mind.slot.chooses(going);
    }
    if let Some(why) = wake {
        mind.wake(why);
    }
    offer.decision
}

fn decided(intention: Intention, why: Why) -> Decision {
    Decision { intention, why }
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "what the body sees, each read once and kept for the proposers after"
)]
/// A thought: the shared land, the body, what it sees and knows, and what
/// the proposers read before have found.
pub(super) struct Thought<'t> {
    world: &'t World,
    rules: &'t Content,
    food: &'t Food,
    bearers: &'t mut Placed,
    groups: &'t mut BTreeMap<BodyId, Group>,
    memory: &'t mut Store,
    news: &'t mut Vec<News>,
    ties: &'t mut pooling::Ties,
    id: BodyId,
    body: &'t Body,
    c: &'t Condition,
    seed: u64,
    here: Pos,
    hungry: bool,
    asleep: bool,
    night: bool,
    can_carry: bool,
    now: u64,
    /// What home holds for it: the heaps it laid where it sleeps.
    home_seen: u64,
    /// Read by [`Step::Continue`].
    held_home: bool,
    at_elbow: bool,
    /// Its camp.
    camp: Pos,
    /// Read by [`Step::PutDown`].
    fed: bool,
    /// Read by [`Step::Hands`].
    full: bool,
    /// Read by [`Step::FirePlan`].
    gathers: bool,
    group_home: bool,
    /// What to gather, chosen once a thought: hunger and the day's
    /// gathering ask the same question of the same memory.
    chosen: Option<(Option<Goal<'t>>, bool)>,
    /// A step that does not weigh yet asked home (its carer, its search,
    /// its group): its walk home is read for it (lot 3a).
    home_asked: bool,
    /// What the rivals of wood, its hands' lacks and its fire offered,
    /// for their executors (lot 3b).
    wood: Option<fire::WoodAt>,
    seek: Option<handwork::SeekAt>,
    tend: Option<fire::Tend>,
    /// Where the hunger rival's piece came from: its executor enacts that
    /// piece, hungry or not (lot 4a: before, a gathering chosen while not
    /// hungry tried the hunger proposer, then the gathering one).
    eat_from: Option<EatFrom>,
    /// The food another laid its take rival offered, where it lies (lot
    /// 4b).
    take: Option<(crate::ItemId, Pos)>,
}

/// What the hunger rival weighed: food lying, a place or plant to gather,
/// or a look for food.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EatFrom {
    Lying,
    Gather,
}

impl<'t> Thought<'t> {
    /// What to gather, chosen once a thought. And once an hour (D53,
    /// [`goal`]): what it is going to is kept while it holds, with whether
    /// the choice is fresh.
    fn what_to_gather(&mut self, mind: &mut Mind) -> (Option<Goal<'t>>, bool) {
        if let Some(chosen) = self.chosen {
            return chosen;
        }
        let (world, rules, food, id, here, now) = (
            self.world, self.rules, self.food, self.id, self.here, self.now,
        );
        let chosen = planned(
            world,
            rules,
            food,
            self.bearers,
            self.groups,
            (id, here),
            mind,
            now,
        )
        .unwrap_or_else(|| goal(world, rules, food, self.bearers, (id, here), mind, now));
        self.chosen = Some(chosen);
        chosen
    }
}

/// What `id` decides by its own rules: it looks, then its proposers are
/// read in the [`RANK`], the first that answers taken.
#[allow(
    clippy::too_many_lines,
    reason = "what a body perceives before its proposers, read once, top to bottom"
)]
pub(super) fn decide_own(
    world: &World,
    rules: &Content,
    land: &mut Land<'_>,
    id: BodyId,
    mind: &mut Mind,
    seed: u64,
) -> Option<Decision> {
    let Land {
        bearers,
        food,
        groups,
        memory,
        news,
        ties,
        ..
    } = land;
    let food: &Food = food;
    let body = world.body(id)?;
    // An infant thinks nothing yet: it is carried and nursed (lot 3 B). A
    // law of the body read before it looks, not a proposer: it does not
    // look.
    if world.is_infant(body, rules) {
        return None;
    }
    let c = body.condition();
    let here = body.pos();
    stand_on(world, rules, (id, here), mind, news);
    super::leg_found(world, rules, (id, here), mind);
    // Where it went to join one and did not see it, it lost it (lot 4a,
    // L3: a measure, as a young child's lost carer was).
    for who in super::others::see_own(world, rules, here, mind) {
        if mind.doing == Doing::Join(who) {
            news.push(News::CarerLost {
                body: id,
                carer: who,
                at: world.tick().0,
            });
        }
    }
    let (_, hungry, asleep, _) = pasts(world, rules, id, Some(mind));
    if !asleep {
        fire::see_fires(world, rules, &ties.camps, here, mind);
    }
    // The world refuses a gather to a body whose arms are full (D57); a
    // hollow it holds it lays down to gather (amended 20 December 2026),
    // and its mind counts the larger of its arms or a hollow it remembers
    // food having held in.
    mind.room_g = handwork::trip_room_g(world, rules, body, mind);
    mind.light_umin = light_left_umin(world, rules);
    mind.dread = dark::dread(world, rules, body, mind);
    mind.out_kj = dark::out_kj(world, rules, (id, body, here), mind, memory);
    let mut dark_fear = mind.dark_fear.take();
    DarkFear::refresh(
        &mut dark_fear,
        world,
        rules,
        (body, here),
        (mind, memory),
        mind.out_kj,
    );
    mind.dark_fear = dark_fear;
    let can_carry = mind.room_g > 0;
    // Night is the dark it perceives, not an hour (1 December 2026): too
    // dark to see fruit within a hand's reach. Drowsy, it is its body's
    // night too (amended 3 December 2026): it falls asleep only lying
    // down, so it chooses where to lie, at home or here, as in the dark.
    let drowsy = !asleep && world.sleep_holds(body, rules) == Some(true);
    let night = too_dark(world, rules, here) || drowsy;
    if !night {
        // In the light it knows where it is again.
        mind.astray = None;
    }
    let now = world.tick().0;
    // Home, its walk home ends: in the dark, an occasion of its fear of
    // the dark gone well (P, the night weighed).
    fears::walk_home_ended(world, rules, (id, body, here), (mind, memory), news);
    // The close ones it sees, and the infant it carries home (D56,
    // amended 27 November 2026).
    if !asleep {
        search::see_kin(world, rules, here, mind);
        see_mates_gone(world, rules, here, mind);
    }
    // What home holds for it, as it remembers it: the heaps it laid where
    // it sleeps (amended 18 December 2026: before, its share of its
    // hearth's reserve). Lot 3b: what it still wanted, the written reserve,
    // is gone; what it carries is worth what its head expects to need
    // ([`shadow::Ahead`]).
    let home_seen = pooling::laid_kj(world, rules, here, mind);
    mind.home_seen = home_seen;
    let mut t = Thought {
        world,
        rules,
        food,
        bearers,
        groups,
        memory,
        news,
        ties,
        id,
        body,
        c,
        seed,
        here,
        hungry,
        asleep,
        night,
        can_carry,
        now,
        home_seen,
        held_home: false,
        at_elbow: false,
        camp: mind.ways.home,
        fed: false,
        full: false,
        gathers: false,
        group_home: false,
        chosen: None,
        home_asked: false,
        wood: None,
        seek: None,
        tend: None,
        eat_from: None,
        take: None,
    };
    act_reads(&mut t, mind);
    for step in RANK {
        #[cfg(test)]
        trace::read(step);
        if let Some(mut offer) = propose(step, &mut t, mind) {
            offer.from = step;
            #[cfg(test)]
            trace::answered(offer.from);
            return act(offer, mind);
        }
    }
    None
}

/// The proposer of `step`.
fn propose(step: Step, t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    match step {
        Step::Asleep => sleep_on(t, mind),
        Step::Weighed => weighed(t, mind),
        Step::Thirst => thirst(t, mind),
        Step::EatAtHearth => eat_at_hearth(t, mind),
        Step::EatCarried => eat_carried(t, mind),
        Step::PutDown => put_down(t, mind),
        Step::Hunger => hunger(t, mind),
        Step::SearchKin => search_kin(t, mind),
        Step::Hands => hands(t, mind),
        Step::Look | Step::LookFood | Step::Wood | Step::Seek | Step::Tend | Step::Take => None,
        Step::FirePlan => fire_plan(t, mind),
        Step::Stay => Some(stay(t, mind)),
    }
}

/// What its act's end reports, read before its proposers (lot T1, the
/// course held, 22 December 2026: before, the step « continue », and the
/// written list of what reopened a walk home, « the thirst, the hunger,
/// the night… »; what reopens its course is the wake law, [`weighed`]).
fn act_reads(t: &mut Thought<'_>, mind: &mut Mind) {
    let (world, rules, id, here, body) = (t.world, t.rules, t.id, t.here, t.body);
    // Its walk home is the stage of its course it is at.
    t.held_home = shadow::held_stage(world, mind).is_some_and(|s| s.first == First::Home);
    // The gate that held the work and the gesture unless thirst, hunger,
    // night, its choice home or its carer called is gone (lot P1 of the
    // thought): what it holds is weighed against its needs' answers
    // ([`weighed`]).
    if let Doing::Gathering(_) = mind.doing
        && body.work().is_none()
    {
        // The work ended, or was refused: the place is read again at
        // the next choice, a plant picked bare skipped then.
        mind.doing = Doing::Nothing;
    }
    // Its walk by its map (D53, amended 26 November 2026, then 4 December
    // 2026): going elsewhere, it is over; stopped at a point of it, it
    // walks the next leg. Read before a plant is given up (9 December
    // 2026): arrived at an elbow of its walk to the plant, it has not
    // stopped short of it, it walks on.
    t.at_elbow = point_reached(mind, here);
    if let Doing::ToGather(aim) = mind.doing
        && mind.stopped
        && !t.at_elbow
    {
        stopped_short(world, id, mind, aim);
    }
    if let Doing::ToPlace(place) = mind.doing
        && mind.stopped
        && !t.at_elbow
        && !at_place(here, place, place_side(rules))
    {
        // Stopped short of the place: what barred it is kept by its map
        // where it stands (lot 2, 4 December 2026), and every place whose
        // line crosses it from here is out of reach; the route it walked
        // stays (before: the place left for the day, marked seen, not
        // reached, and the route forgotten).
        mind.doing = Doing::Nothing;
        if mind
            .carte
            .walk
            .take()
            .is_some_and(|w| w.goal == carte::Goal::Place(place))
        {
            t.news.push(News::Route {
                body: id,
                place,
                step: RouteStep::Failed,
                at: world.tick().0,
            });
        }
    }
}

/// Asleep, it sleeps on: the law of sleep wakes it, its thirst felt
/// among what keeps it awake (lot S1, 15 December 2026: before, the line
/// `PARCHED` woke it to drink, D45).
fn sleep_on(t: &mut Thought<'_>, _mind: &mut Mind) -> Option<Offer> {
    t.asleep.then(|| {
        Offer::of(None)
            .doing(Doing::Nothing)
            .said(Said::Asleep(t.now))
    })
}

/// The one weighing (lot 3a, 22 December 2026; lot 3b: tonight's bed in
/// it; [`shadow::open`]; lot T2: its list of goals): its goals, the
/// rivals the group's proposers offer, its home, joining, giving and the
/// goals come back to its mind (lot T3), each course imagined to tonight's
/// bed. The first goal of the list it keeps is done through its proposer;
/// its walk home by the walk home's executor ([`home_walk`]). Staying
/// leaves the rank's other steps, what the weighing does not weigh yet, to
/// answer first; staying is their last line ([`stay`]). Its course's next
/// act is its next thought ([`shadow::Weighed::next`]).
fn weighed(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    perceive(t, mind);
    // Yesterday's course: its bed filled by the night slept, its goals
    // not done kept as memories (lot T3).
    close_day(t, mind);
    // Its project got there, or another home is its aim (decision lot 4;
    // lot T2: a goal of its list, before the rank's step « goal held »).
    project_ends(t, mind);
    // What its acts promised and it sees filled leaves its course, at any
    // thought (« rempli, il sort »).
    filled_out(t, mind);
    // Its act's end, a test (lot T1, the course held): what the act
    // promised is seen, its course goes on with no weighing.
    if let Some(Tested(offer)) = tested(t, mind) {
        mind.tests = mind.tests.wrapping_add(1);
        return offer;
    }
    let before = mind
        .course
        .as_ref()
        .filter(|c| c.day == super::today(t.world))
        .and_then(|c| c.current())
        .map(|s| (s.first, s.piece.map(|p| p.key)));
    let glance_before = mind.glance_before.take().unwrap_or(mind.need_glance);
    let weighed = weigh_now(t, mind);

    mind.weighed = Some(weighed.shade);
    // Its course kept (law 3 of the model: a fact seen is a fact): what it
    // lived since its last glance stands for the line its weighing
    // imagined, so the same excess does not wake it again.
    let kept = before.is_some_and(|(first, key)| {
        first == weighed.first && key == weighed.kept.goals.first().map(|g| g.0.piece.key)
    });
    mind.need_glance = if kept {
        let c = t.c;
        let felt = t
            .rules
            .needs
            .worth
            .felt(c.fatigue.points(), c.deep_points(&t.rules.needs));
        let per_minute = (t.world.calendar().ticks_per_day() / 1_440).max(1);
        weighed.glance.lived(
            &glance_before,
            (
                [c.thirst.milli(), c.hunger.milli(), i64::from(felt) * 1000],
                t.now,
                per_minute,
            ),
        )
    } else {
        weighed.glance
    };
    mind.gather_kj = weighed
        .gather_kj
        .map(|kj| carried_kj(t.world, t.rules, t.id).saturating_add(kj));
    if let Some(minutes) = weighed.next {
        let per_minute = (t.world.calendar().ticks_per_day() / 1_440).max(1);
        let at = t.now + minutes * per_minute;
        mind.wake_at = Some(mind.wake_at.map_or(at, |w| w.min(at)));
    }
    tonight_told(t, mind, weighed.out);
    keep_course(t, mind, &weighed);
    // Its wood brought to its camp bed is laid there: the end of the
    // course that took it, worth it laid at its bed tonight.
    if !t.asleep
        && let Some(d) = fire::lay_home(t.world, t.rules, (t.id, t.here), mind, t.news)
    {
        return Some(Offer::of(Some(d)));
    }
    let piece = mind
        .course
        .as_ref()
        .and_then(|c| c.current())
        .filter(|s| s.first == weighed.first)
        .and_then(|s| s.piece);
    enact(
        t,
        mind,
        (weighed.first, piece),
        weighed.going_on,
        weighed.way,
    )
}

/// What it sees at its thought before it weighs or tests its course: a
/// child fed by its hearth, its fire at home, the one it walked to join
/// reached.
fn perceive(t: &mut Thought<'_>, mind: &mut Mind) {
    let (world, rules, id, body) = (t.world, t.rules, t.id, t.body);
    // A child fed by its hearth does not gather alone (D58).
    t.fed = pooling::fed_by_hearth(world, rules, t.ties, body);
    // At its home, what it sees of its fire (lot 3b).
    if !t.asleep && fire::at_home(mind, t.here) {
        let (here, camp) = (t.here, mind.ways.home);
        fire::look_home(world, rules, (id, here, camp), mind, t.news);
    }
    // With the one it walked to join, its joining has ended (lot 4a, L3).
    if let Doing::Join(who) = mind.doing
        && super::others::joined(world, rules, t.here, who)
    {
        mind.doing = Doing::Nothing;
    }
}

/// The first goal of what it chose, done through its proposer: `first`,
/// its piece as its list holds it, going on as it does it (`going_on`:
/// its first goal the one it held), its search's way `way`. The act due
/// is the act of the goal held (lot « rempli », 22 December 2026): a
/// gathering at the place its list holds, food lying where it lies, not
/// what the hunger proposer happens to offer at this thought.
fn enact(
    t: &mut Thought<'_>,
    mind: &mut Mind,
    (first, piece): (First, Option<Piece>),
    going_on: bool,
    way: Option<u8>,
) -> Option<Offer> {
    let body = t.body;
    if first == First::Rival(Step::Hands) && body.making().is_some() {
        return Some(Offer::of(None));
    }
    if going_on {
        match mind.doing {
            Doing::Join(who) => return Some(join(t, mind, who)),
            Doing::Gathering(_) => return Some(Offer::of(None)),
            Doing::ToDrink(_) => return thirst(t, mind),
            Doing::ToEat(..) => return hunger(t, mind),
            Doing::ToGather(_) => return Some(gather(t, mind)),
            Doing::Home if first != First::Project => return home_walk(t, mind),
            _ => {}
        }
    }
    match first {
        First::Stay => None,
        First::Home => home_walk(t, mind),
        First::Join(who) => Some(join(t, mind, who)),
        First::Give(who, infant) => Some(give(t, mind, who, infant)),
        // Its project (decision lot 4): its walk toward the home it chose.
        First::Project => {
            let (world, rules, id, here, now) = (t.world, t.rules, t.id, t.here, t.now);
            let decision = super::project_walk(
                world,
                rules,
                t.groups,
                (id, here, t.at_elbow),
                mind,
                (now, &mut *t.news),
            );
            Some(Offer::of(decision).says(Means::Move))
        }
        // Its meal at its hearth from away: it walks home to it.
        First::Rival(Step::EatAtHearth) if !pooling::at_camp(t.rules, t.ties, t.here, mind) => {
            home_walk(t, mind)
        }
        First::Rival(step) => match step {
            Step::Thirst => thirst(t, mind),
            Step::EatCarried => eat_carried(t, mind),
            Step::EatAtHearth => eat_at_hearth(t, mind),
            // The piece its weighing chose, hungry or not (lot 4a): the
            // food lying it eats, the place it gathers (its list's, lot
            // « rempli »), or its look.
            Step::Hunger => match piece {
                Some(p) if p.kj() != u64::MAX => held_gather(t, mind, p.key.at),
                _ => match t.eat_from {
                    Some(EatFrom::Lying) => hunger(t, mind),
                    Some(EatFrom::Gather) => Some(gather(t, mind)),
                    None => None,
                },
            },
            Step::LookFood => Some(look_for_food(t, mind, way)),
            Step::Hands => kept_way(t, mind),
            Step::Take => t.take.map(|(item, pos)| take(t, mind, item, pos)),
            Step::Look => super::look::chosen(t.world, t.rules, (t.id, t.here), mind, t.news)
                .map(|d| Offer::of(Some(d))),
            Step::Wood => t.wood.and_then(|at| {
                fire::take_wood(t.world, t.rules, (t.id, t.here), at, mind, t.news)
                    .map(|d| Offer::of(Some(d)))
            }),
            Step::Seek => t.seek.map(|at| {
                Offer::of(Some(handwork::seek_do(
                    t.world,
                    t.rules,
                    (t.id, t.here),
                    at,
                    mind,
                    t.news,
                )))
            }),
            Step::Tend => t.tend.and_then(|tend| {
                fire::tend_do(t.world, t.rules, (t.id, t.here), tend, mind, t.news)
                    .map(|d| Offer::of(Some(d)))
            }),
            _ => None,
        },
    }
}

/// Its gathering at the place its list holds (lot « rempli », 22 December
/// 2026; the law: an act due is the act of the goal held): what its
/// hunger chooses to gather, when it is at that place; else its walk
/// there, by its map; at the place, nothing there it sees to gather, none
/// (it cannot begin: [`can_begin`]).
fn held_gather(t: &mut Thought<'_>, mind: &mut Mind, at: Pos) -> Option<Offer> {
    let side = place_side(t.rules);
    let key = place_of(at, side);
    let chosen = match t.what_to_gather(mind).0 {
        Some(Goal::Plant(target)) => Some(target.aim.at.tile()),
        Some(Goal::Place(_, stand)) => Some(stand),
        None => None,
    };
    if chosen.is_some_and(|c| place_of(c, side) == key) {
        return Some(gather(t, mind));
    }
    if at_place(t.here, key, side) || mind.barred(t.world, t.rules, (t.here, at)) {
        return None;
    }
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let decision = go_for(
        world,
        rules,
        (id, here),
        mind,
        Goal::Place(key, at),
        (why_food(t), &mut *t.news),
    );
    let decision = follow_or_wait(world, rules, t.groups, id, mind, decision, t.now);
    let means = if t.hungry {
        Means::GatherHungry
    } else {
        Means::GatherStore
    };
    Some(Offer::of(decision).says(means))
}

/// Whether the act of a goal its list holds can begin now, as it sees
/// things (lot « rempli », 22 December 2026): its proposer offers that act
/// now (the wood, the thing its hands lack, its fire, the food another
/// laid, the look, the meal), or, a gathering, its place reached by a way
/// not barred and something there it sees to gather. An act that cannot
/// begin (nothing there, the way barred) departs from what its course
/// expected: it weighs, and that goal is not held as an answer now (as a
/// search with no land unseen left that way, [`weigh_now`]).
fn can_begin(
    t: &mut Thought<'_>,
    mind: &mut Mind,
    (first, piece): (First, Piece),
    offered: &[(i64, Rival)],
) -> bool {
    let offers = |step: Step| offered.iter().any(|(_, r)| r.step == step);
    match first {
        First::Rival(Step::Hunger) if piece.kj() != u64::MAX => {
            let side = place_side(t.rules);
            let key = place_of(piece.key.at, side);
            if !at_place(t.here, key, side) {
                return !mind.barred(t.world, t.rules, (t.here, piece.key.at));
            }
            match t.what_to_gather(mind).0 {
                Some(Goal::Plant(target)) => place_of(target.aim.at.tile(), side) == key,
                Some(Goal::Place(_, stand)) => place_of(stand, side) == key,
                None => false,
            }
        }
        First::Rival(Step::Hunger) => matches!(t.eat_from, Some(EatFrom::Lying)),
        First::Rival(Step::EatAtHearth) if !pooling::at_camp(t.rules, t.ties, t.here, mind) => true,
        First::Rival(
            step @ (Step::EatCarried
            | Step::EatAtHearth
            | Step::Take
            | Step::Wood
            | Step::Seek
            | Step::Tend
            | Step::Look),
        ) => offers(step),
        _ => true,
    }
}

/// What it has in hand when a stage begins: what it carries in
/// kilojoules, its hunger in thousandths of a point, and the things in
/// its arms.
fn in_hand(t: &Thought<'_>) -> ((u64, i64), usize) {
    (
        (
            carried_kj(t.world, t.rules, t.id),
            i64::from(t.c.hunger.points()) * 1000,
        ),
        t.body.inventory().count(),
    )
}

/// The course its weighing chose, held whole (lot T1, the course held, 22
/// December 2026; lot T2, its list: [`shadow::Course`]): its goals in
/// order, its walk to its camp bed at the minute it sets off, and its bed.
/// A goal it held that the course no longer holds is kept as a memory (lot
/// T3); one come back to its mind leaves its memories.
fn keep_course(t: &Thought<'_>, mind: &mut Mind, weighed: &shadow::Weighed) {
    let world = t.world;
    let k = &weighed.kept;
    let day = super::today(world);
    let (base, things) = in_hand(t);
    let old: Vec<shadow::Goal> = mind
        .course
        .take()
        .filter(|c| c.day == day)
        .map(|c| {
            let now_min = c.minute_of(t.now);
            c.stages
                .iter()
                .skip(c.at)
                .filter_map(|s| s.goal(now_min))
                .collect()
        })
        .unwrap_or_default();
    let mut stages = Vec::with_capacity(k.goals.len() + 2);
    for (i, &(g, from, end, food)) in k.goals.iter().enumerate() {
        let timed = shadow::timed(&g.piece);
        stages.push(shadow::Stage {
            first: g.first,
            piece: Some(g.piece),
            from: g.start,
            until: (i == 0 && timed).then_some(end),
            lasts: timed.then_some(end.saturating_sub(from)),
            food,
            base,
            things,
            bed: false,
            near: i == 0,
            uses: g.uses.saturating_add(1),
            project: g.project,
            adds: g.adds,
            cued: g.cued,
        });
        if old.iter().any(|o| o.same(&g)) {
            continue;
        }
        // Come back to its mind, or new.
        if mind.remembered.forget_same(&g) {
            mind.goal_tally.recalled += 1;
        } else {
            mind.goal_tally.added += 1;
        }
    }
    // What it held and no longer holds: a memory.
    for o in old {
        if !k.goals.iter().any(|(g, ..)| g.same(&o)) {
            remember(t, mind, o, day);
        }
    }
    // Its walk to its camp bed at the minute it sets off, unless its
    // course ends walking home already.
    let last = k.goals.last().map(|(g, ..)| g.first);
    if let Some(leave) = k.leave
        && last != Some(First::Home)
    {
        let home = shadow::Piece::at(SKind::Endure, mind.ways.home, 0);
        stages.push(bed_stage((First::Home, Some(home), leave), (base, things)));
    }
    stages.push(bed_stage((First::Stay, None, 0), (base, things)));
    mind.course = Some(shadow::Course {
        stages,
        at: 0,
        day,
        tick: t.now,
        per_minute: (world.calendar().ticks_per_day() / 1_440).max(1),
        glance: mind.need_glance,
        value: k.value,
        lead: k.lead,
        doubt: mind.food_search.doubt(),
        dark: k.dark,
    });
    // The goals it holds now, in its course and in its memory (a measure).
    let held = mind
        .course
        .as_ref()
        .map_or(0, |c| c.stages.iter().filter(|s| !s.bed).count())
        + mind.remembered.len();
    mind.goal_tally.held = Some(u32::try_from(held).unwrap_or(u32::MAX));
}

/// Tonight's bed as a stage of its course: its walk to its camp bed from
/// the minute it sets off, or its rest.
fn bed_stage(
    (first, piece, from): (First, Option<shadow::Piece>, u64),
    (base, things): ((u64, i64), usize),
) -> shadow::Stage {
    shadow::Stage {
        first,
        piece,
        from,
        until: None,
        lasts: None,
        food: 0,
        base,
        things,
        bed: true,
        near: true,
        uses: 0,
        project: None,
        adds: None,
        cued: (false, false),
    }
}

/// A goal it no longer holds in its course, not done, kept as a memory
/// (lot T3; the plan « tenir les objectifs », § 2 point 6): its uses and
/// the journée it was last used, filed under its cues (the lot
/// « association », [`super::association`]). Tonight's bed and its walk
/// home are not kept: the night slept fills them, and its home is weighed
/// again.
fn remember(t: &Thought<'_>, mind: &mut Mind, goal: shadow::Goal, day: u64) {
    if goal.first == First::Home || goal.piece.key.kind == SKind::Endure {
        return;
    }
    let day = u32::try_from(day).unwrap_or(u32::MAX);
    mind.goal_tally.dropped += 1;
    mind.remembered.keep(goal, day, place_side(t.rules), false);
}

/// Yesterday's course (lot T3): its bed filled by the night slept, the
/// goals it did not do kept as memories.
fn close_day(t: &Thought<'_>, mind: &mut Mind) {
    let today = super::today(t.world);
    let Some(course) = mind.course.take_if(|c| c.day != today) else {
        return;
    };
    let now_min = course.minute_of(t.now);
    for g in course
        .stages
        .iter()
        .skip(course.at)
        .filter_map(|s| s.goal(now_min))
    {
        remember(t, mind, g, course.day);
    }
}

/// Its project ends (decision lot 4; lot T2: a goal of its list, in its
/// course or its memory): it got there, or another home is its aim.
/// Before, the rank's step « goal held ».
fn project_ends(t: &mut Thought<'_>, mind: &mut Mind) {
    let (world, id, now, here) = (t.world, t.id, t.now, t.here);
    let Some(end) = goal_ends(here, mind) else {
        return;
    };
    let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
    let leader = mind.project().and_then(|g| g.leader);
    end_goal((id, now, day), mind, end, &mut *t.news);
    if end == GoalEnd::Arrived {
        mind.goal_tally.filled += 1;
        if mind.plan.is_some_and(|p| p.moving && p.day == day) {
            super::plan_done(mind);
        }
        // Arrived: the group it walked in today knows it (D56).
        if let Some(g) = leader.and_then(|l| t.groups.get_mut(&l)) {
            g.arrived.entry(id).or_insert(now);
            if g.members[0] == id {
                g.home = true;
            }
        }
    }
}

/// The goals of its held course whose promise it sees filled, left
/// behind (lot T1; lot T2: any goal of its list, « rempli, il sort »):
/// the stage it is at and those after it while filled; a later goal whose
/// state it sees, a drink its thirst gone, a meal its hunger gone, one it
/// would join seen.
fn filled_out(t: &Thought<'_>, mind: &mut Mind) {
    let Some(mut course) = mind.course.take() else {
        return;
    };
    let (here_now, things) = in_hand(t);
    while let Some(stage) = course.current().copied()
        && t.now >= course.tick_of(stage.from)
        && filled(t, mind, (&course, &stage), (here_now, things))
    {
        advance(&mut course, (t.now, here_now, things), &mut mind.goal_tally);
    }
    let (world, rules, here) = (t.world, t.rules, t.here);
    let before = course.stages.len();
    let at = course.at;
    let mut i = 0;
    course.stages.retain(|s| {
        i += 1;
        i - 1 <= at
            || s.bed
            || !match s.first {
                First::Rival(Step::Thirst) => t.c.thirst.points() == 0,
                First::Rival(
                    Step::Hunger
                    | Step::EatCarried
                    | Step::EatAtHearth
                    | Step::LookFood
                    | Step::Take,
                ) => fed(t, s, here_now),
                First::Join(who) => super::others::joined(world, rules, here, who),
                _ => false,
            }
    });
    mind.goal_tally.filled += u64::try_from(before - course.stages.len()).unwrap_or(0);
    mind.course = Some(course);
}

/// Its course to its next stage, begun now with what it has in hand: its
/// time, when it chose one, counted from now (lot T2).
fn advance(
    course: &mut shadow::Course,
    (now, here_now, things): (u64, (u64, i64), usize),
    tally: &mut super::GoalTally,
) {
    if course.current().is_some_and(|s| !s.bed) {
        tally.filled += 1;
    }
    course.at += 1;
    let now_min = course.minute_of(now);
    if let Some(next) = course.stages.get_mut(course.at) {
        next.base = here_now;
        next.things = things;
        if let Some(d) = next.lasts {
            next.until = Some(now_min.max(next.from) + d);
        }
    }
}

/// Whether what the stage it is at promised is seen (lot T1; lot T2: every
/// act; lot « rempli », 22 December 2026: a goal is filled when its state
/// is seen, never by a promise of nothing nor by its minute passing): a
/// drink, its thirst gone, or drunk to where it feels none; its walk home,
/// its camp reached; a joining, the one it joins seen; a meal, a
/// gathering, a search, a take, its state ([`fed`]); a gift, what it carried gone from its arms; wood or what its hands
/// lacked, a thing more in its arms; a branch on its fire, a thing less; a
/// gesture, its body no longer at it, its hands done; a look, at its point
/// and its minute looked; its project, at its new home.
fn filled(
    t: &Thought<'_>,
    mind: &Mind,
    (course, stage): (&shadow::Course, &shadow::Stage),
    (here_now, things): ((u64, i64), usize),
) -> bool {
    let (world, rules, here) = (t.world, t.rules, t.here);
    let woke = mind.woke_now;
    let at = stage.piece.map_or(here, |p| p.key.at);
    match stage.first {
        // Its rest ends where its next stage's minute has come.
        First::Stay => course
            .after()
            .is_some_and(|next| t.now >= course.tick_of(next.from)),
        First::Home => pooling::at_camp(rules, t.ties, here, mind) || fire::at_home(mind, here),
        First::Join(who) => super::others::joined(world, rules, here, who),
        First::Give(..) => things < stage.things || here_now.0 < stage.base.0,
        First::Project => within(here, at, super::HOME_TILES),
        // Its state seen: its thirst gone, not a sip begun.
        First::Rival(Step::Thirst) => t.c.thirst.points() == 0,
        First::Rival(
            Step::Hunger | Step::EatCarried | Step::EatAtHearth | Step::LookFood | Step::Take,
        ) => fed(t, stage, here_now),
        First::Rival(Step::Wood | Step::Seek) => things > stage.things,
        First::Rival(Step::Tend) => things < stage.things,
        First::Rival(Step::Hands) => {
            woke & super::Wake::Hands.bit() != 0 && t.body.making().is_none()
        }
        First::Rival(Step::Look) => within(here, at, 1) && woke & super::Wake::Timer.bit() != 0,
        First::Rival(_) => false,
    }
}

/// The state a meal, a gathering, a search or a take wants, seen (lot
/// « rempli », 22 December 2026; the project lead: « manger pour ne plus
/// avoir faim »): the food its course expected of the act gathered into
/// its arms or eaten since the stage began, or, where it expected no
/// more than the hunger it began with (a goal not imagined in its detail
/// yet expects nothing), its hunger gone, as a drink's is its thirst gone.
/// Before, a goal after its list's head, expecting nothing, was filled the
/// moment its turn came.
fn fed(t: &Thought<'_>, stage: &shadow::Stage, here_now: (u64, i64)) -> bool {
    let rules = t.rules;
    let per_point = u64::from(rules.needs.kj_per_hunger_point);
    let hunger_kj = u64::try_from(stage.base.1.max(0)).unwrap_or(0) * per_point / 1000;
    (stage.food > 0 && shadow::food_of(rules, stage.base, here_now) >= stage.food)
        || (t.c.sated() && stage.food <= hunger_kj)
}

/// What a test of its course reads of the stage it is at (lot T1).
enum Test {
    /// Its act goes on: the stage is done through its proposer.
    Goes,
    /// What the act promised is seen, or what it lacks of it is worth less
    /// than its course's lead: the next stage.
    Done,
    /// What it lives departs from what its course expected by its lead,
    /// or the act's answer is gone: it weighs.
    News,
}

/// Its act's end, a test (lot T1, the course held, 22 December 2026; the
/// plan « tenir les objectifs », § 2 point 2): woken only by an end of
/// what it does (an arrival, a drink or a meal, its hands done, its work
/// stopped, a minute its course set itself), it reads whether what the
/// act promised is seen, and its course goes on with no weighing: the act
/// again (its way, its next plant, the water reached), or the next stage.
/// Any other wake is news, and it weighs ([`weigh_now`]): the wake law of
/// lot 3b ([`shadow::Glance`]), extended to what an act reports, by the
/// course's lead over the best other. `None`: it weighs; else what its
/// course does, `Tested(None)` its stage letting the rank's steps after
/// answer.
fn tested(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Tested> {
    use super::Wake;
    let ends = [
        Wake::Arrived,
        Wake::Ate,
        Wake::Gathered,
        Wake::Hands,
        Wake::Timer,
    ]
    .iter()
    .fold(0, |b, w| b | w.bit());
    let woke = mind.woke_now;
    if t.asleep || woke == 0 || woke & !ends != 0 {
        return None;
    }
    let mut course = mind.course.clone()?;
    if course.day != super::today(t.world) {
        return None;
    }
    // What the act's proposers offer now, as its weighing would read them:
    // the act's answer still there, as it sees it.
    let (offered, _, _) = rivals(t, mind);
    let now = t.now;
    let (here_now, things) = in_hand(t);
    loop {
        let stage = *course.current()?;
        if now < course.tick_of(stage.from) {
            break;
        }
        // A goal held by what it adds, come: imagined in its detail now.
        if !stage.near {
            mind.course = Some(course);
            return None;
        }
        match test(t, mind, (&course, &stage), &offered, (here_now, things)) {
            Test::Goes => {
                // The minute its course expected its next stage passed with
                // this one not done: what it lives departs from what its
                // course expected, and it weighs (the wake law; the
                // diagnosis of 22 December 2026: a drink longer than
                // expected, its next minute gone, nothing woke it).
                let late = course
                    .stages
                    .get(course.at + 1)
                    .is_some_and(|n| n.from > stage.from && course.tick_of(n.from) <= now);
                if late {
                    mind.course = Some(course);
                    return None;
                }
                break;
            }
            Test::Done => advance(&mut course, (now, here_now, things), &mut mind.goal_tally),
            Test::News => {
                mind.course = Some(course);
                return None;
            }
        }
    }
    // The goal it tests read once more (lot T3, its uses).
    let at = course.at;
    if let Some(s) = course.stages.get_mut(at) {
        s.uses = s.uses.saturating_add(1);
    }
    let stage = *course.current()?;
    // Its glance, as its weighing set it, and the minutes its course set
    // itself: the next stage's start, its timed act's end, the dark.
    mind.need_glance = course.glance;
    let own = course
        .stages
        .iter()
        .skip(course.at)
        .flat_map(|s| [Some(s.from), s.until])
        .chain([course.dark])
        .flatten()
        .map(|m| course.tick_of(m))
        .filter(|&at| at > now)
        .min();
    if let Some(at) = own {
        mind.wake_at = Some(mind.wake_at.map_or(at, |w| w.min(at)));
    }
    mind.course = Some(course);
    if !t.asleep
        && let Some(d) = fire::lay_home(t.world, t.rules, (t.id, t.here), mind, t.news)
    {
        return Some(Tested(Some(Offer::of(Some(d)))));
    }
    if now < mind.course.as_ref().map_or(0, |c| c.tick_of(stage.from)) {
        // Before its stage, it rests where it stands.
        return Some(Tested(None));
    }
    let way = stage.piece.and_then(|p| p.way_dir());
    // At its act already, its act goes on as it does it; its act due that
    // cannot begin departs from what its course expected, and it weighs
    // (lot « rempli », [`can_begin`]).
    let at_it = doing_now(stage.first, mind.doing);
    if !at_it
        && let Some(piece) = stage.piece
        && !can_begin(t, mind, (stage.first, piece), &offered)
    {
        return None;
    }
    Some(Tested(enact(
        t,
        mind,
        (stage.first, stage.piece),
        at_it,
        way,
    )))
}

/// Whether what its body does now is the act of `first`: what « going
/// on » means (the diagnosis of 22 December 2026: the act being done,
/// never its list's first by identity).
pub(super) fn doing_now(first: First, doing: Doing) -> bool {
    match (first, doing) {
        (First::Rival(Step::Thirst), Doing::ToDrink(_))
        | (
            First::Rival(Step::Hunger),
            Doing::Gathering(_) | Doing::ToGather(_) | Doing::ToEat(..),
        )
        | (First::Home | First::Project, Doing::Home) => true,
        (First::Join(who), Doing::Join(w)) => who == w,
        _ => false,
    }
}

/// What its course's test chose (lot T1): its stage's offer, none for its
/// rest.
struct Tested(Option<Offer>);

/// The test of the stage it is at (lot T1; lot T2: every act): what its
/// act promised, seen ([`filled`]). A meal, a gathering, a search, a take:
/// its state seen; seen short of what it meant to carry, what it lacks is
/// priced at its glance's price of hunger against its course's lead; its
/// chosen time ended or the act no longer offered as it sees it, its
/// state not seen, it weighs (lot « rempli », 22 December 2026: before,
/// counted done when what it lacked was under its lead), a gathering under
/// way going on while its proposer's offer is cut; a search going on, the hope its
/// legs lived counted again ([`super::leg_found`]) against the hope it was
/// weighed with, over the minutes left to it, and the doubt of it (D66)
/// grown. A gift or a joining goes on while it believes where the other
/// is; its project, its walk home, its rest go on; wood, what its hands
/// lack, its fire, its hands, a look go on while their proposer offers
/// them as it sees it, else it weighs.
fn test(
    t: &Thought<'_>,
    mind: &Mind,
    (course, stage): (&shadow::Course, &shadow::Stage),
    offered: &[(i64, Rival)],
    (here_now, things): ((u64, i64), usize),
) -> Test {
    let (world, rules, here, now) = (t.world, t.rules, t.here, t.now);
    let kind = stage.piece.map(|p| p.key.kind);
    let offers = |step: Step| {
        offered.iter().any(|(_, r)| {
            r.step == step
                && kind.is_none_or(|k| k == r.piece.key.kind)
                && (step != Step::LookFood
                    || r.piece.way_dir() == stage.piece.and_then(|p| p.way_dir()))
        })
    };
    if filled(t, mind, (course, stage), (here_now, things)) {
        // Filled short of its promise (its hunger gone before what it
        // meant to carry): what it lacks against its course's lead.
        let got = shadow::food_of(rules, stage.base, here_now);
        let lacks = course.kj_worth(rules, stage.food.saturating_sub(got));
        return if lacks <= 0 || lacks < course.lead() {
            Test::Done
        } else {
            Test::News
        };
    }
    // Its chosen time ended, its state not seen: what it lives departs
    // from what its course expected, and it weighs (lot « rempli », 22
    // December 2026: before, the minute passing filled it, done or not).
    if stage.until.is_some_and(|u| now >= course.tick_of(u)) {
        return Test::News;
    }
    let goes = |yes: bool| if yes { Test::Goes } else { Test::News };
    match stage.first {
        First::Stay | First::Home | First::Project => Test::Goes,
        First::Join(who) | First::Give(who, false) => {
            goes(super::others::believed_at(world, rules, here, mind, who).is_some())
        }
        // Its meal at its hearth from away: its walk home goes on.
        First::Rival(Step::EatAtHearth) if !pooling::at_camp(rules, t.ties, here, mind) => {
            Test::Goes
        }
        First::Rival(Step::Thirst) => goes(offers(Step::Thirst)),
        First::Rival(
            step @ (Step::Hunger
            | Step::EatCarried
            | Step::EatAtHearth
            | Step::LookFood
            | Step::Take),
        ) => {
            // Not offered as it sees it now: a gathering under way goes on
            // (its proposer's offer is cut to the best, not its act);
            // else the act cannot go on, its state not seen, and it weighs
            // (lot « rempli », 22 December 2026: before, it counted done
            // where what it lacked was under its course's lead).
            if !offers(step) {
                return goes(
                    step == Step::Hunger
                        && matches!(
                            mind.doing,
                            Doing::Gathering(_) | Doing::ToGather(_) | Doing::ToPlace(_)
                        ),
                );
            }
            if step != Step::LookFood {
                return Test::Goes;
            }
            // The search going on: its hope, counted by the legs it lived,
            // against the hope it was weighed with, over its minutes left.
            let then = stage.piece.map_or(0, |p| p.kj());
            let hope = u64::try_from(super::search_hope(rules, t.id, mind)).unwrap_or(0);
            let end = stage
                .until
                .or(course.dark)
                .map_or(now, |m| course.tick_of(m));
            let left = end.saturating_sub(now) / course.per_minute.max(1);
            let dropped = course.kj_worth(rules, then.saturating_sub(hope) * left / 60);
            let doubted = course.value.abs()
                * i64::from(mind.food_search.doubt().saturating_sub(course.doubt))
                / 200;
            goes(dropped.saturating_add(doubted) < course.lead())
        }
        First::Rival(step @ (Step::Wood | Step::Seek | Step::Tend | Step::Hands | Step::Look)) => {
            goes(offers(step))
        }
        First::Give(_, true) | First::Rival(_) => Test::News,
    }
}

/// Where its course sleeps tonight, told when it changes (a measure, the
/// nights' tool: [`News::Turned`]; lot 3b: before, the idea of
/// `trip_turn`, held all evening). Away from its camp only.
fn tonight_told(t: &mut Thought<'_>, mind: &mut Mind, out: bool) {
    let day = super::today(t.world);
    let choice = if out {
        TripChoice::Stay
    } else {
        TripChoice::Home
    };
    let away = !pooling::at_camp(t.rules, t.ties, t.here, mind);
    let before = mind.tonight.filter(|&(d, _)| d == day).map(|(_, c)| c);
    mind.tonight = Some((day, choice));
    // Its trip: from the day its bed was first out, until home.
    if !away {
        mind.trip_from = None;
    } else if out && mind.trip_from.is_none() {
        mind.trip_from = Some(day);
    }
    if !away || before == Some(choice) {
        return;
    }
    let dark = too_dark(t.world, t.rules, t.here);
    t.news.push(News::Turned {
        body: t.id,
        choice,
        when: if dark {
            super::TripWhen::Dark
        } else {
            super::TripWhen::NoReturn
        },
        hungry: t.hungry,
        sees_food: false,
        tiles: u32::try_from(far(t.here, mind.ways.home)).unwrap_or(u32::MAX),
        nights: u32::try_from(mind.trip_from.map_or(0, |d| day.saturating_sub(d)))
            .unwrap_or(u32::MAX),
        balance: 0,
        felt: t.rules.needs.worth.felt(
            t.body.condition().fatigue.points(),
            t.body.condition().deep_points(&t.rules.needs),
        ),
        chance: u32::from(out) * 100,
        at: t.world.tick().0,
    });
}

/// The gathering its weighing chose, its hunger met or none (lot 3b:
/// before, the written step « gather for the store »): what it gathers it
/// carries, worth what its head expects to need ([`shadow::Ahead`]); its
/// plant or place chosen as hunger chooses it; none, it looks for food.
fn gather(t: &mut Thought<'_>, mind: &mut Mind) -> Offer {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    if let (Some(goal), _) = t.what_to_gather(mind) {
        let decision = go_for(
            world,
            rules,
            (id, here),
            mind,
            goal,
            (why_food(t), &mut *t.news),
        );
        let decision = follow_or_wait(world, rules, t.groups, id, mind, decision, t.now);
        // The name in the report only: whether it was hungry when it went.
        let means = if t.hungry {
            Means::GatherHungry
        } else {
            Means::GatherStore
        };
        return Offer::of(decision).says(means);
    }
    look_for_food(t, mind, None)
}

/// It walks to one it weighs (lot 4a, L3): behind it, it seen walking;
/// to it, seen standing; to where it believes it is, out of its sight.
/// Before, a young child kept to its carer by a written step (`Carer`).
fn join(t: &mut Thought<'_>, mind: &mut Mind, who: BodyId) -> Offer {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let sight = super::sight_at(world, rules, here);
    let seen = world
        .body(who)
        .filter(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, sight));
    let intention = match seen {
        Some(b) if b.is_walking() => Intention::Follow {
            body: id,
            leader: who,
            target: b.pos(),
        },
        Some(b) => Intention::move_to(id, b.pos()),
        None => match super::others::believed_at(world, rules, here, mind, who) {
            Some(at) => Intention::move_to(id, at),
            None => return Offer::of(None),
        },
    };
    mind.doing = Doing::Join(who);
    Offer::of(Some(Decision {
        intention,
        why: Why::Join,
    }))
    .says(Means::Join)
}

/// It gives `who` what it carries, its weighing having chosen it (lot 4b):
/// the food in its arms handed once it stands beside it (the world's
/// [`Intention::Feed`]: that one eats what its stomach takes), or the
/// infant it carries handed to a woman who nurses ([`Intention::Carry`]);
/// till then, it walks to where it sees or believes that one is. Before,
/// the written steps « feed the young seen within 6 m » and the search's
/// « give the infant to a nurse ».
fn give(t: &mut Thought<'_>, mind: &mut Mind, who: BodyId, infant: bool) -> Offer {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let sight = super::sight_at(world, rules, here);
    let seen = world
        .body(who)
        .filter(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, sight));
    let beside =
        seen.is_some_and(|b| (b.pos().x - here.x).abs() <= 1 && (b.pos().y - here.y).abs() <= 1);
    if beside {
        mind.doing = Doing::Nothing;
        let intention = if infant {
            let Some(baby) = world
                .bodies()
                .iter()
                .find(|b| b.carried_by() == Some(id) && world.is_infant(b, rules))
            else {
                return Offer::of(None);
            };
            Intention::Carry {
                body: id,
                infant: baby.id(),
                carrier: who,
            }
        } else {
            let Some(item) = carried_food(world, rules, id) else {
                return Offer::of(None);
            };
            t.ties.feeding.insert(item, id);
            t.ties.handed.insert(who);
            Intention::Feed {
                body: id,
                young: who,
                item,
            }
        };
        return Offer::of(Some(Decision {
            intention,
            why: Why::Hunger,
        }))
        .said(Said::For(Means::Give, Some(who)));
    }
    let to = match seen {
        Some(b) if b.is_walking() => {
            mind.doing = Doing::Give(who);
            return Offer::of(Some(Decision {
                intention: Intention::Follow {
                    body: id,
                    leader: who,
                    target: b.pos(),
                },
                why: Why::Hunger,
            }))
            .said(Said::For(Means::Give, Some(who)));
        }
        Some(b) => Some(b.pos()),
        None if infant => super::search::nurses_for(world, rules, (id, t.body), mind)
            .into_iter()
            .find(|&(_, n, _)| n == who)
            .map(|(_, _, at)| at),
        None => super::others::believed_at(world, rules, here, mind, who),
    };
    let Some(to) = to.filter(|&to| !mind.barred(world, rules, (here, to))) else {
        return Offer::of(None);
    };
    mind.doing = Doing::Give(who);
    Offer::of(Some(Decision {
        intention: Intention::move_to(id, to),
        why: Why::Hunger,
    }))
    .said(Said::For(Means::Give, Some(who)))
}

/// It takes food it saw another lay, its weighing having chosen it (lot
/// 4b): eats it beside it, else walks to it. The layer, seeing it, answers
/// ([`super::Brains::answer_takes`]).
fn take(t: &mut Thought<'_>, mind: &mut Mind, item: crate::ItemId, pos: Pos) -> Offer {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    if (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1 {
        mind.eating = Some(item);
        return Offer::of(decided(Intention::Eat { body: id, item }, Why::Hunger))
            .doing(Doing::Nothing)
            .say(Means::Take)
            .going(Going::Meal);
    }
    if mind.doing == Doing::Take(item, pos) && mind.stopped {
        return Offer::of(None).doing(Doing::Nothing).wake(Wake::Again);
    }
    if mind.barred(world, rules, (here, pos)) {
        return Offer::of(None);
    }
    Offer::of(decided(Intention::move_to(id, pos), Why::Hunger))
        .doing(Doing::Take(item, pos))
        .say(Means::Take)
}

/// The food another laid that `id` sees, each as the piece its take is
/// (lot 4b, [`shadow::Piece::take`]): where it lies, its kilojoules, the
/// layer's loss it feels through its tie (the layer's hunger at dawn,
/// seen or imagined from the last it saw, that food would fill), and the
/// chance it believes the layer refuses it, by what it lived with it
/// ([`super::circle::Answers::yes_permille`]), when the layer stands in
/// its sight to answer; away, none answers (a simplification, said: no
/// discovery after the fact).
fn take_pieces(
    world: &World,
    rules: &Content,
    (body, here): (&Body, Pos),
    mind: &Mind,
) -> Vec<(crate::ItemId, Pos, Piece)> {
    let sight = sight_at(world, rules, here);
    let mut out = Vec::new();
    let law = shadow::FoodLaw::of(world, rules, (body, &mind.soi), mind.loss_percent(rules));
    let point = u64::from(rules.needs.kj_per_hunger_point.max(1));
    let need = super::need_kj_per_day(rules, body).max(1);
    let reserve = mind.soi.reserve(rules, body);
    let per_day = world.calendar().ticks_per_day().max(1);
    let to_dawn = (per_day - world.tick().0 % per_day) * 1_440 / per_day;
    let rise = i64::from(rules.needs.hunger_per_day) * 1000 / 1_440;
    for (item, layer) in mind.whose.seen_laid() {
        let Some(thing) = world.item(item) else {
            continue;
        };
        let Some(pos) = thing.pos().filter(|&p| within(p, here, sight)) else {
            continue;
        };
        if !matches!(thing.place(), crate::Place::Ground { .. })
            || world.is_spoiled(item, rules)
            || mind.barred(world, rules, (here, pos))
        {
            continue;
        }
        let Some(food) = rules
            .material(thing.material())
            .and_then(|m| m.food.as_ref())
        else {
            continue;
        };
        let kj = u64::from(thing.mass_g()) * u64::from(food.energy_kj_per_kg) / 1000;
        if kj == 0 {
            continue;
        }
        let alive = world
            .body(layer)
            .filter(|b| b.condition().vitality.points() > 0);
        let close = mind.close(layer);
        let tie = close.map_or(0, |c| super::others::tie(world, rules, (body, mind), c));
        // The layer's hunger at dawn as it believes it: seen now, else as
        // last seen, risen since at a body's pace.
        let seen_now = alive.filter(|b| within(b.pos(), here, sight));
        // Its fat as it saw its body thin (the block's pot: a meal's law
        // for every eater, [`shadow::FoodLaw::kj_worth`]), kept as last seen.
        let (hunger, size, thin) = match (seen_now, close.and_then(|c| c.seen)) {
            (Some(b), _) => (
                i64::from(b.condition().hunger.points()) * 1000,
                b.condition().size_permille,
                super::others::shown(rules, b),
            ),
            (None, Some((tick, _, h, size, thin))) => {
                let since = world.tick().0.saturating_sub(tick) * 1_440 / per_day;
                (h + rise * i64::try_from(since).unwrap_or(0), size, thin)
            }
            (None, None) => (0, 1000, 0),
        };
        let lean = thin.saturating_mul(reserve) / 100;
        let at_dawn = (hunger + rise * i64::try_from(to_dawn).unwrap_or(0)).clamp(0, 100_000);
        let their_point = (point * u64::from(size) / 1000).max(1);
        let lost = kj.min(u64::try_from(at_dawn).unwrap_or(0) * their_point / 1000);
        let their_need = need * their_point / point;
        let felt_loss = if alive.is_some() {
            law.kj_worth(lost, (their_point, their_need), (lean, 0), (0, 0)) * tie / 1000
        } else {
            0
        };
        // Its answer heard: no take of it till what it saw laid is
        // forgotten at dawn (the layer may stand where it does not see it:
        // the dark, the trees).
        if mind.whose.refused(item, layer) {
            continue;
        }
        let refused = match seen_now {
            Some(b) if !b.condition().asleep => {
                1000 - close.map_or_else(
                    || super::circle::Answers::default().yes_permille(rules),
                    |c| c.answers.yes_permille(rules),
                )
            }
            _ => 0,
        };
        out.push((item, pos, Piece::take(pos, kj, felt_loss, refused)));
    }
    out
}

/// It looks for food where its weighing hoped some, the way `way` its
/// weighing chose when it weighed a search (lot 4a: the hunger
/// rival's look, enacted as weighed).
fn look_for_food(t: &mut Thought<'_>, mind: &mut Mind, way: Option<u8>) -> Offer {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let comings = mind.seasons.comings;
    let why = why_food(t);
    let looks = super::go_looking_way(world, rules, id, here, mind, (t.seed, comings), (why, way));
    Offer::of(looks).says(Means::LookForFood)
}

/// Why it goes for food, as it feels it: its hunger, or the food it
/// carries (a name for what drives the same act, never a branch of it).
fn why_food(t: &Thought<'_>) -> Why {
    if t.hungry { Why::Hunger } else { Why::Gather }
}

/// The next act of a way of doing it keeps, its weighing having chosen it
/// (lot 1 of « apprendre », 16 December 2026; [`handwork::way_now`]):
/// its hands do the deed they lack, as they did when the written rank
/// reached them.
fn kept_way(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, seed) = (t.world, t.rules, t.id, t.here, t.seed);
    mind.handwork.chosen = true;
    let turn = handwork::hands_turn(world, rules, (id, here), mind, (seed, t.news));
    mind.handwork.chosen = false;
    match turn {
        handwork::HandsTurn::Decide(decision) => {
            if decision.is_some()
                && let Some((deed, worth)) = mind.handwork.offered
            {
                t.news.push(News::WayChosen {
                    body: id,
                    deed,
                    worth,
                    at: world.tick().0,
                });
            }
            Some(Offer::of(decision).says(Means::HandsKept))
        }
        handwork::HandsTurn::Free => None,
    }
}

/// Its one weighing now: what it holds, its rivals, its home, staying,
/// tonight's beds and the dark's price ([`shadow::open`]).
#[allow(
    clippy::too_many_lines,
    reason = "what it holds, its rivals, tonight's beds and the dark, read once, top to bottom"
)]
fn weigh_now(t: &mut Thought<'_>, mind: &mut Mind) -> shadow::Weighed {
    let (world, rules, id, body) = (t.world, t.rules, t.id, t.body);
    // What it holds is weighed by night as by day (the evening one
    // weighing, 17 December 2026): the goals of its course from the stage
    // it is at (lot T1, the course held; lot T2, its list).
    let mut held = if t.asleep {
        Vec::new()
    } else {
        shadow::held(world, rules, t.food, body, mind)
    };
    let (rivals, unweighed, best_answers) = rivals(t, mind);
    let in_hand = matches!(mind.doing, Doing::Gathering(_));
    // Its head due, as its course holds it.
    let due = mind
        .course
        .as_ref()
        .filter(|c| c.day == today(world))
        .and_then(|c| {
            let s = c.current()?;
            (t.now >= c.tick_of(s.from))
                .then(|| s.goal(c.minute_of(t.now)))
                .flatten()
        });
    held = held
        .into_iter()
        .enumerate()
        .filter_map(|(i, mut g)| {
            // Its search held, weighed from where it stands now, its way
            // kept (lot T1): the search its legs offer that way; none, it
            // has no land unseen that way left.
            if let Some(d) = g.piece.way_dir() {
                let (_, r) = rivals
                    .iter()
                    .find(|(_, r)| r.step == Step::LookFood && r.piece.way_dir() == Some(d))?;
                g.piece = r.piece;
                return Some(g);
            }
            // What it holds as it believes it now, the same act its
            // proposers offer read now: its kilojoules and its doubt (22
            // December 2026: before, kept from the weighing that chose
            // it); the plant in its hand is read from the plant
            // ([`shadow::held`]).
            if !(i == 0 && in_hand)
                && let Some((_, r)) = rivals.iter().find(|(_, r)| r.piece.key == g.piece.key)
            {
                g.piece = g.piece.believed_as(&r.piece);
            }
            Some(g)
        })
        .collect();
    // Its head due whose act cannot begin now (nothing there, the way
    // barred) departed from what its course expected: it weighs, and does
    // not hold it as an answer now (lot « rempli », 22 December 2026; the
    // law: an act due is the act of the goal held). Before, held at the
    // worth it was chosen with, it won again, and its act never began.
    if let Some(head) = due {
        let mut kept = Vec::with_capacity(held.len());
        for (i, g) in held.into_iter().enumerate() {
            if head.same(&g)
                && !(i == 0 && in_hand)
                && !can_begin(t, mind, (g.first, g.piece), &rivals)
            {
                continue;
            }
            kept.push(g);
        }
        held = kept;
    }
    // Each goal it holds read by this thought (lot T3, its uses) is
    // counted when its course is kept ([`keep_course`]); its memories that
    // come back to its mind, or that its eye cues (lot T3).
    let recalled = recall(t, mind, &held, &rivals);
    let (here, memory) = (t.here, &*t.memory);
    let home = mind.ways.home;
    let away = !pooling::at_camp(rules, t.ties, here, mind);
    // Tonight's camp bed (lot 3b, the bed in the weighing): chosen for its
    // reasons ([`super::bed::choose_tonight`]), when it knows a way home;
    // lost, it has none, and every course lies out.
    let camp_bed = if !away || mind.home_way(world, rules, here).is_some() {
        super::bed::choose_tonight(world, rules, (id, here), mind);
        Some(super::bed::tonight(mind))
    } else {
        None
    };
    // The night a bed at a point brings, as its head believes it: the
    // warmth there (its camp bed's, else the fires it believes alive by
    // their distance, and where it stands what it feels), whom it would
    // lie with there and its own apart (D61's weights), the fears that
    // accuse a night lying there, by its caution; read once a point.
    let caution = super::dark::caution_percent(rules, mind.will);
    let seen: std::cell::RefCell<Vec<(Pos, (u32, i64))>> = std::cell::RefCell::new(Vec::new());
    let mind_r: &Mind = mind;
    let night_at = |at: Pos| -> (u32, i64) {
        if let Some(&(_, n)) = seen.borrow().iter().find(|(p, _)| *p == at) {
            return n;
        }
        let warmth = match camp_bed {
            Some((bed, w)) if bed == at => w,
            _ if at == here => world.warmth_permille(id).max(fire::warmth_at(mind_r, at)),
            _ => fire::warmth_at(mind_r, at),
        };
        // Whom it would lie with: its others' lack is priced by the
        // course itself (lot 4a, [`super::others`]; before, the company of
        // anyone at the fire and its own apart, by the night only).
        let lying = worth::night_here(world, rules, (id, mind_r), at);
        let risk = super::dark::night_out_risk(
            world,
            rules,
            (id, body, at, home),
            mind_r,
            memory,
            Some(lying),
        );
        let n = (warmth, risk * caution / 100 * 1000);
        seen.borrow_mut().push((at, n));
        n
    };
    let others = super::others::Others::of(world, rules, (body, mind_r));
    let night = shadow::Night {
        bed: camp_bed.map(|(b, _)| b),
        at: &night_at,
        others: &others,
    };
    // The price of a walk in the dark: its fears of a walk in the dark
    // read once as it perceives it here, by the unit of their count, by
    // its caution (D, 15 December 2026: one reading of beliefs,
    // [`super::dark::fear_parts`]).
    let dark_of = || {
        let out = super::dark::walk_out(world, rules, (id, body, here, home), mind_r);
        let (walk, night) = super::dark::fear_parts(world, rules, mind_r, memory, (&out, 0));
        (walk * caution / 100, night * caution / 100)
    };
    // What still lacks at the horizon is answered from its bed at dawn, as
    // the group's proposers would answer it there; the food it would
    // gather or look for answers its hunger there too, as its rival offers
    // it (lot S1, 15 December 2026).
    let mut at_bed = answers(t, mind_r, camp_bed.map_or(here, |(b, _)| b));
    if let Some((_, r)) = rivals.iter().find(|(_, r)| r.piece.key.kind == SKind::Eat) {
        at_bed.push(r.piece);
    }
    let ahead = mind_r.ahead(world, rules);
    let to_home = (!fire::at_home(mind_r, here) && camp_bed.is_some()).then_some(home);
    let mut weighed = shadow::open(
        world,
        rules,
        (id, body),
        mind_r,
        (&held, &rivals, to_home, &recalled, &mind_r.offered),
        (&at_bed, &dark_of, night, &ahead),
    );
    let offered = rivals
        .iter()
        .map(|(_, r)| shadow::Goal::of(First::Rival(r.step), r.piece))
        .collect();
    // A drink not offered: its thirst, felt, keeps what its answer lacks
    // on its glance (lot S1, 15 December 2026).
    if let Some(lack) = unweighed {
        weighed.unweighed(0, lack);
    }
    weighed.glance = weighed.glance.answered(best_answers);
    mind.offered = offered;
    mind.persons = std::mem::take(&mut weighed.persons);
    // Where its course expects each it weighs (lot 4a, L4).
    // What it lived since its last glance stands for what it believed
    // (law 3 of the model: a fact seen is a fact).
    let lived = std::mem::take(&mut mind.others_lived);
    mind.others_expected = others
        .list
        .iter()
        .filter(|o| o.known)
        .filter_map(|o| match lived.iter().find(|l| l.0 == o.who) {
            Some(&(_, Some(p))) => Some((o.who, p, true)),
            Some(&(_, None)) => None,
            None => Some((o.who, o.at, o.since == 0)),
        })
        .collect();
    weighed
}

/// A list a recall reads: its cue (none: the memories never weighed), its
/// memories by key, and whether it is a square come into sight.
type ListRead = (Option<super::association::Cue>, Vec<(u64, u32)>, bool);

/// Its memories of the goals it did not do, at a thought that weighs
/// (lot T3, the plan « tenir les objectifs », § 2 point 6; the project
/// lead, 22 December 2026: « il faut savoir nettoyer des tâches… c'est une
/// forme d'oubli et de nettoyage »), recalled by association (the lot
/// « association », 22 December 2026, [`super::association`]): only the
/// lists a cue opens are read — its need felt anew, or a disappointment
/// lived for it (« une déception fait baisser l'espoir », the project
/// lead; it calls the other answers to the same need, Roese 1997); a
/// square come into sight (the goals whose place it now sees, and did not
/// at its last weighing); a thing it sees anew (what its proposers offer
/// and did not at its last weighing: no price, as the eye's); a person
/// seen anew (the goals for that one); and the memories never weighed.
/// Each list is read the strongest first: a memory comes back to its mind
/// when what it could add over the best its mind holds for the same need —
/// with those that came back before it in this call — times its will and
/// its strength, pays the price (lot 5's law,
/// [`super::willpower::recalls`], `moving.recall_price`, réglé); the list
/// stops at the first whose key, the most its strength can be, cannot pay
/// what the most any of its goals brings could add. A memory read that
/// could not come back even to an empty mind is erased (its reason gone,
/// at once; a small reason, as its strength wears). No sweep: those no
/// cue opens are not read. Before, every memory was read at every
/// weighing, each against the best held alone. Returns those come back
/// and those cued.
#[allow(
    clippy::too_many_lines,
    reason = "one recall read in order: the cues opened, each list read by its law"
)]
fn recall(
    t: &Thought<'_>,
    mind: &mut Mind,
    held: &[shadow::Goal],
    rivals: &[(i64, Rival)],
) -> Vec<shadow::Goal> {
    let (world, rules, body) = (t.world, t.rules, t.body);
    let here = body.pos();
    let sight = sight_at(world, rules, here);
    let c = body.condition();
    let felt = [
        c.thirst_felt(&rules.needs) > 0,
        c.felt_hunger(&rules.needs).felt(),
    ];
    let then = std::mem::take(&mut mind.cues_then);
    mind.cues_then.felt = felt;
    mind.cues_then.seen_from = Some((here, sight));
    if t.asleep || mind.remembered.is_empty() {
        return Vec::new();
    }
    let side = place_side(rules);
    let today = u32::try_from(super::today(world)).unwrap_or(u32::MAX);
    let carried = carried_kj(world, rules, t.id);
    let season = (world.calendar().days_per_cycle() / 4).max(1);
    let stay = super::place::discounted(
        mind.stay.expected(today, season),
        mind.half_days(rules, season),
    );
    let bound =
        |mind: &Mind, p: &Piece| shadow::bound((world, rules), body, mind, p, carried) / 1000;
    // What it brings whole, per mille of a day of need.
    let whole = |mind: &Mind, g: &shadow::Goal| match g.project {
        Some(p) => p.per_day.saturating_mul(stay) / 1000,
        None => bound(mind, &g.piece),
    };
    // The most a need's answer brings now, here, whatever its place: its
    // relief at today's level, no walk, no doubt.
    let relief_most = bound(mind, &Piece::at(SKind::Eat, here, 0))
        .max(bound(mind, &Piece::at(SKind::Drink, here, 0)))
        .max(0);
    // The best its mind holds for each need: offered now, or held.
    let mut in_mind = [0_i64; 2];
    for (need, best) in in_mind.iter_mut().enumerate() {
        *best = rivals
            .iter()
            .filter(|(_, r)| r.piece.key.kind.need() == Some(need))
            .map(|(b, _)| *b / 1000)
            .chain(
                held.iter()
                    .filter(|g| g.need() == Some(need))
                    .map(|g| bound(mind, &g.piece)),
            )
            .max()
            .unwrap_or(0)
            .max(0);
    }
    let will = mind.will;
    let mut out: Vec<shadow::Goal> = Vec::new();
    let mut read: u32 = 0;
    let mut faded = 0;
    let mut done: Vec<u32> = Vec::new();
    // The thing seen anew: what it sees offers the same goal, and did not
    // at its last weighing; no price.
    for (_, r) in rivals {
        let offer = shadow::Goal::of(First::Rival(r.step), r.piece);
        if mind.offered.iter().any(|o| o.same(&offer)) {
            continue;
        }
        if let Some(id) = mind.remembered.find(&offer)
            && !done.contains(&id)
            && let Some(m) = mind.remembered.get(id)
        {
            read += 1;
            done.push(id);
            if held.iter().any(|h| h.same(&m.goal)) {
                mind.remembered.forget(id);
                continue;
            }
            out.push(shadow::Goal {
                piece: r.piece,
                ..m.goal
            });
        }
    }
    // The lists its cues open, the needs first.
    let mut lists: Vec<(super::association::Cue, bool)> = Vec::new();
    for (n, (&now, &before)) in felt.iter().zip(then.felt.iter()).enumerate() {
        if (now && !before) || then.disappointed[n] {
            lists.push((
                super::association::Cue::Need(u8::try_from(n).unwrap_or(0)),
                false,
            ));
        }
    }
    let seen_then = |at: Pos| then.seen_from.is_some_and(|(p, s)| within(p, at, s));
    let xs = (
        (here.x - sight).div_euclid(side),
        (here.x + sight).div_euclid(side),
    );
    let ys = (
        (here.y - sight).div_euclid(side),
        (here.y + sight).div_euclid(side),
    );
    for key in mind.remembered.areas(xs, ys).collect::<Vec<_>>() {
        lists.push((super::association::Cue::Area(key), true));
    }
    for who in mind
        .persons
        .iter()
        .filter(|p| !p.1)
        .map(|p| p.0)
        .filter(|&who| {
            world.body(who).is_some_and(|b| {
                b.condition().vitality.points() > 0 && within(b.pos(), here, sight)
            })
        })
        .collect::<Vec<_>>()
    {
        lists.push((super::association::Cue::Person(who), false));
    }
    // The memories never weighed: read first, whatever their cues.
    let fresh = mind.remembered.take_fresh();
    let mut reads: Vec<ListRead> = vec![(
        None,
        fresh.into_iter().map(|id| (u64::MAX, id)).collect(),
        false,
    )];
    for (cue, area) in lists {
        let entries = mind
            .remembered
            .under(cue)
            .map(|(k, id, _)| (k, id))
            .collect();
        reads.push((Some(cue), entries, area));
    }
    for (cue, entries, area) in reads {
        // The most any goal of this list brings: a need's relief, or its
        // gains.
        let most = cue.map_or(i64::MAX, |cue| {
            let (gain, per_day) = mind.remembered.caps(cue);
            relief_most
                .saturating_add(gain.max(0))
                .max(per_day.saturating_mul(stay) / 1000)
        });
        for (key, id) in entries {
            if done.contains(&id) {
                continue;
            }
            let Some(&super::association::Memo { goal: g, last }) = mind.remembered.get(id) else {
                continue;
            };
            // A square in sight: only the goals whose place came into it.
            if area && (!within(here, g.piece.key.at, sight) || seen_then(g.piece.key.at)) {
                continue;
            }
            // Its key, the most its strength can be: past the price, the
            // list stops.
            let could = match cue {
                Some(super::association::Cue::Need(n)) => {
                    most.saturating_sub(in_mind[usize::from(n).min(1)])
                }
                _ => most,
            };
            if cue.is_some() && !super::willpower::recalls(rules, will, (could, key)) {
                break;
            }
            read += 1;
            done.push(id);
            // In its course already: no memory apart.
            if held.iter().any(|h| h.same(&g)) {
                mind.remembered.forget(id);
                continue;
            }
            let strength = super::carte::hold(g.uses, last, today).isqrt();
            let w = whole(mind, &g);
            if w <= 0 || !super::willpower::recalls(rules, will, (w, strength)) {
                mind.remembered.forget(id);
                faded += 1;
                continue;
            }
            if cue.is_some() && strength < key {
                mind.remembered.correct(id, strength);
            }
            let need = g.need();
            let best = need.map_or(0, |n| in_mind[n]);
            if super::willpower::recalls(rules, will, (w - best, strength)) {
                out.push(g);
                if let Some(n) = need {
                    in_mind[n] = in_mind[n].max(w);
                }
            }
        }
    }
    mind.goal_tally.faded += faded;
    mind.goal_tally.read = Some(read);
    out
}

/// The nearest water it knows open from `from`, by its own map.
/// Read nearest first, its way asked barred only until one is open (the
/// lot « association »: the same answer; before, every place was asked).
pub(super) fn known_water(world: &World, rules: &Content, mind: &Mind, from: Pos) -> Option<Pos> {
    let mut near: Vec<(i64, i32, i32, Pos)> = mind
        .water
        .values()
        .map(|place| {
            (
                far(place.stand, from),
                place.stand.y,
                place.stand.x,
                place.stand,
            )
        })
        .collect();
    near.sort_unstable();
    near.into_iter()
        .map(|(.., at)| at)
        .find(|&at| !mind.barred(world, rules, (from, at)))
}

/// What answers its needs from `bed`, tonight's, at dawn, as the group's
/// proposers would answer them there, by its own map and beliefs only
/// ([`shadow::open`]'s horizon): thirst, the water in its hands, else the
/// nearest it knows open from there; hunger, what it carries, then its
/// hearth's share when `bed` is at its camp; the food it
/// would gather or look for is its hunger's rival, added by
/// [`weigh_now`].
fn answers(t: &Thought<'_>, mind: &Mind, bed: Pos) -> Vec<Piece> {
    let (world, rules, id) = (t.world, t.rules, t.id);
    let mut out = Vec::with_capacity(3);
    if t.c.thirst.points() > 0 {
        if !world.water_carried(id, rules).is_empty()
            || (bed == t.here && water_by(world.map(), bed).is_some())
        {
            out.push(Piece::at(SKind::Drink, bed, 0));
        } else if let Some(at) = known_water(world, rules, mind, bed) {
            out.push(Piece::at(SKind::Drink, at, 0));
        }
    }
    // Its stomach full, felt, it is offered no meal (lot 1d follow-up).
    if t.c.felt_hunger(&rules.needs).felt() && !t.c.full(&rules.needs) {
        if carried_food(world, rules, id).is_some() {
            let carried = carried_kj(world, rules, id);
            out.push(Piece::at(SKind::EatCarried, bed, carried));
        }
        if t.home_seen > 0
            && let Some(at) = pooling::hearth_meal_at(world, rules, t.ties, (t.body, bed), mind)
        {
            out.push(Piece::at(SKind::EatHearth, at, t.home_seen));
        }
    }
    out
}

/// The bound of its best answer to each need (thirst, hunger), for its
/// glance ([`shadow::Glance::answered`]).
type Answers = [Option<i64>; 2];

/// The rivals the group's proposers offer, each the one answer its
/// proposer would give, with its bound, best first ([`shadow::bound`]).
/// Thirst: the water at its feet or in its hands, the nearest it knows
/// open, else water looked for. Hunger: food it would walk to, else the
/// gathering it would go to (chosen only when its bound may rank among
/// the two best), else food looked for. Where it would walk is read as
/// its proposer reads it; the target its proposer then walks to may be
/// another of the same (the thirst objective weighs its waters by their
/// walk): a simplification, named.
/// With them, a drink's bound when it is not among the two weighed (its
/// thirst's glance, [`shadow::Weighed::unweighed`]): what it lacks to be
/// weighed.
#[allow(
    clippy::too_many_lines,
    reason = "each proposer of the group's one answer, read in turn"
)]
fn rivals(t: &mut Thought<'_>, mind: &mut Mind) -> (Vec<(i64, Rival)>, Option<i64>, Answers) {
    let (world, rules, id, body, here) = (t.world, t.rules, t.id, t.body, t.here);
    let c = t.c;
    let carried = carried_kj(world, rules, id);
    let sight = sight_at(world, rules, here);
    let beyond = Pos::new(here.x + sight, here.y);
    let mut out: Vec<(i64, Rival)> = Vec::with_capacity(4);
    let offer = |out: &mut Vec<(i64, Rival)>, mind: &Mind, step, piece: Piece| {
        let b = shadow::bound((world, rules), body, mind, &piece, carried);
        if b > 0 {
            out.push((b, Rival { step, piece }));
        }
    };
    // Its drink's bound is read at any thirst (lot S1, 15 December 2026):
    // under the line it is felt from, a drink offers nothing, and what it
    // lacks to be weighed is its glance's (before, read once thirsty).
    let drink_bound = {
        let piece = if water_by(world.map(), here).is_some()
            || !world.water_carried(id, rules).is_empty()
        {
            Piece::at(SKind::Drink, here, 0)
        } else {
            // The nearest water it knows, or water looked for around it:
            // the better by its bound, as its proposer may do either.
            let looked = Piece::looked(SKind::Drink, beyond, 0);
            known_water(world, rules, mind, here)
                .map(|at| Piece::at(SKind::Drink, at, 0))
                .filter(|known| {
                    shadow::bound((world, rules), body, mind, known, carried)
                        >= shadow::bound((world, rules), body, mind, &looked, carried)
                })
                .unwrap_or(looked)
        };
        let b = shadow::bound((world, rules), body, mind, &piece, carried);
        offer(&mut out, mind, Step::Thirst, piece);
        Some(b)
    };
    let hungry = c.felt_hunger(&rules.needs).felt();
    // Going home by its choice, its hunger is heard as any need:
    // the food it would gather or look for rivals its walk home
    // (21 December 2026; before, #582 left it unoffered while it
    // walked home, and a body whose walk was refused sat hungry).
    // Lot 3b: what it gathers past its hunger it carries, worth what its
    // head expects to need; the gathering is offered hungry or not (before,
    // the written step « gather for the store »).
    let gathers = t.can_carry && !t.fed && !t.night;
    let looks = !t.night && !t.fed && ripe_known(mind);
    let mut lying = None;
    if hungry {
        // Its stomach full, felt, it is offered no meal where it stands;
        // its hunger still sends it to food (lot 1d follow-up).
        let room = !c.full(&rules.needs);
        if room && carried_food(world, rules, id).is_some() {
            offer(
                &mut out,
                mind,
                Step::EatCarried,
                Piece::at(SKind::EatCarried, here, carried),
            );
        }
        // Offered where its act can happen, its own conditions read
        // (the study of the reaches, 15 December 2026), at the heap it
        // would eat (18 December 2026).
        if room
            && t.home_seen > 0
            && let Some(at) = pooling::hearth_meal_at(world, rules, t.ties, (body, here), mind)
        {
            offer(
                &mut out,
                mind,
                Step::EatAtHearth,
                Piece::at(SKind::EatHearth, at, t.home_seen),
            );
        }
        lying = food_to_go_for(
            world,
            rules,
            (here, sight),
            mind,
            t.held_home.then_some(t.home_seen),
        );
        let reach = |pos: Pos| (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1;
        if let Some((_, pos)) = lying
            && (if reach(pos) { room } else { !t.night })
        {
            t.eat_from = Some(EatFrom::Lying);
            offer(
                &mut out,
                mind,
                Step::Hunger,
                Piece::at(SKind::Eat, pos, u64::MAX),
            );
        }
    }
    // Food it saw another lay, in its sight (lot 4b: before, the interim
    // rule (b) left it untouched): its take weighed, the best offered.
    if hungry && !c.full(&rules.needs) {
        let mut best: Option<(i64, Piece, crate::ItemId)> = None;
        for (item, pos, piece) in take_pieces(world, rules, (body, here), mind) {
            let b = shadow::bound((world, rules), body, mind, &piece, carried);
            if b > 0 && best.as_ref().is_none_or(|(bb, _, _)| b > *bb) {
                best = Some((b, piece, item));
                t.take = Some((item, pos));
            }
        }
        if let Some((b, piece, _)) = best {
            out.push((
                b,
                Rival {
                    step: Step::Take,
                    piece,
                },
            ));
        }
    }
    if lying.is_none() && (gathers || looks) {
        // The gathering's bound is what it lacks and what its arms take:
        // weighed whole only when it may rank among the two best.
        let bound = shadow::bound(
            (world, rules),
            body,
            mind,
            &Piece::at(SKind::Eat, here, u64::MAX),
            carried,
        );
        let above = out.iter().filter(|(b, _)| *b >= bound).count();
        let goal = if gathers && (above < 2 || !hungry) {
            t.what_to_gather(mind).0
        } else {
            None
        };
        let want = shadow::want_kj(rules, body);
        let piece = match goal {
            Some(Goal::Plant(target)) => {
                t.food.kinds.get(usize::from(target.aim.kind)).map(|kind| {
                    let at = target.aim.at.tile();
                    shadow::gather(rules, mind, (kind, Some(target.gives)), (at, want))
                        .doubted(shadow::place_doubt(world, rules, mind, at))
                })
            }
            Some(Goal::Place(key, stand)) => mind
                .places
                .get(&key)
                .and_then(|p| p.bearing(&mind.seasons))
                .map(|seen| {
                    let kind = t.food.kinds.get(usize::from(seen.kind)).map(String::as_str);
                    let room = shadow::arms_kj(rules, mind, kind.map(|k| (k, None)));
                    shadow::gather_at(mind, seen.best_kj, (stand, want))
                        .with_room(room, want, mind)
                        .doubted(shadow::place_doubt(world, rules, mind, stand))
                }),
            None => None,
        };
        if let Some(piece) = piece {
            t.eat_from = Some(EatFrom::Gather);
            let b = shadow::bound((world, rules), body, mind, &piece, carried);
            out.push((
                b,
                Rival {
                    step: Step::Hunger,
                    piece,
                },
            ));
        }
    }
    // Looking for food: what it believes a search gives an hour, its
    // walks and its picking left to the shadow's legs and hours that burn
    // them (the search read in its belief of the land, 21 December 2026:
    // [`super::search_hope`]). A rival of its
    // own, whatever the places it knows and whatever the sign of its net
    // hope: the one weighing judges it against them and against staying
    // (the block's wake, 22 December 2026: before, offered only when no
    // place it knew was worth a trip, and none where its net hope was
    // nothing or less; a hungry body with no place over the zero line had
    // no answer to its hunger to weigh, and sat till dusk). None where it
    // believes a search gives nothing at all. Before (#582), a whole meal
    // at even odds, found at once a sight ahead.
    if looks {
        // Leg after leg from where it stands, each way it could walk a
        // course of its own, the one weighing choosing among them as among
        // any courses (the search weighed from where it stands, 22
        // December 2026: [`super::search_courses`]; before, one way set
        // before the weighing, outward on a trip). Before the search's
        // loop, a gathering where it stands at the net rate of a trip from
        // its camp, read the same wherever it stood.
        for (rate, way) in super::search_courses(world, rules, (id, here), mind) {
            let want = shadow::want_kj(rules, body);
            let piece = shadow::gather_at(mind, rate, (here, want))
                .with_room(shadow::arms_kj(rules, mind, None), want, mind)
                .along(way)
                .doubted(mind.food_search.doubt());
            let b = shadow::bound((world, rules), body, mind, &piece, carried);
            out.push((
                b,
                Rival {
                    step: Step::LookFood,
                    piece,
                },
            ));
        }
    }
    // Wood for its fire, what its hands' ways lack, a branch on its fire
    // in embers (lot 3b: before, passengers of the walk home and of lying
    // down at home): each weighed as any act, its walk the course's.
    if !t.night && !t.asleep {
        let (camp, seed) = (mind.ways.home, t.seed);
        if let Some((at, pos, worth)) =
            fire::wood_target(world, rules, (id, here, camp, seed), mind)
        {
            t.wood = Some(at);
            offer(&mut out, mind, Step::Wood, Piece::wood(pos, worth));
        }
        if let Some((at, pos, worth)) = handwork::seek_target(world, rules, (id, here, camp), mind)
        {
            t.seek = Some(at);
            offer(&mut out, mind, Step::Seek, Piece::way(pos, 0, worth));
        }
    }
    // A branch on its fire in embers, seen: at any hour, worth what it
    // keeps of the fire (lot 4a: before, by night at home only, a gate
    // written beside the branch's worth).
    if !t.asleep {
        let (camp, seed) = (mind.ways.home, t.seed);
        if let Some((tend, pos, worth)) =
            fire::tend_target(world, rules, (id, here, camp, seed), mind)
        {
            t.tend = Some(tend);
            let minutes = u64::from(rules.needs.hands.gesture_minutes);
            offer(&mut out, mind, Step::Tend, Piece::way(pos, minutes, worth));
        }
    }
    // The next act of a way of doing it keeps, priced by its count (lot 1
    // of « apprendre », 16 December 2026): weighed as any other act.
    let now = (!t.night && !t.held_home && !mind.counts.held.is_empty())
        .then(|| causes::perceived(world, rules, id));
    // Its ways worth nothing now, no act of theirs is looked for.
    if let Some(now) = now
        && mind
            .counts
            .held
            .iter()
            .filter(|c| c.deed().is_some())
            .any(|c| causes::worth_of(world, rules, mind, (c, &now)) > 0)
        && let Some((deed, at)) = handwork::way_now(world, rules, (id, here), mind)
    {
        let gain = mind.counts.of(deed).map_or_else(
            // A deed that feeds a way it keeps, uncounted itself: what
            // the ways it keeps are worth, the best.
            || {
                mind.counts
                    .held
                    .iter()
                    .filter(|c| c.deed().is_some())
                    .map(|c| causes::worth_of(world, rules, mind, (c, &now)))
                    .max()
                    .unwrap_or(0)
            },
            |c| causes::worth_of(world, rules, mind, (c, &now)),
        );
        mind.handwork.offered = Some((deed, gain));
        if gain > 0 {
            let minutes = u64::from(rules.needs.hands.gesture_minutes);
            offer(&mut out, mind, Step::Hands, Piece::way(at, minutes, gain));
        }
    }
    // A look, where it stands or at the point in view its count reads
    // best (lot 2 of « apprendre », 17 December 2026): weighed as any
    // act, the walk there paid by the weighing.
    if now.is_some() {
        mind.far_looks.offered = None;
        let minutes = super::look::LOOK_MINUTES;
        let mut best: Option<(i64, Pos, i64)> = None;
        for (at, worth) in super::look::offers(world, rules, (id, here), mind) {
            let piece = Piece::way(at, minutes, worth);
            let b = shadow::bound((world, rules), body, mind, &piece, carried);
            if b > 0 && best.is_none_or(|(bb, _, _)| b > bb) {
                best = Some((b, at, worth));
            }
        }
        if let Some((_, at, worth)) = best {
            mind.far_looks.offered = Some((at, worth));
            offer(&mut out, mind, Step::Look, Piece::way(at, minutes, worth));
        }
    }
    out.sort_by_key(|(b, _)| std::cmp::Reverse(*b));
    // A drink not among the two weighed lacks what parts its bound from
    // the second's, or from nothing when it is not offered.
    let weighed = |r: &(i64, Rival)| r.1.step == Step::Thirst;
    let unweighed = drink_bound
        .filter(|_| !out.iter().take(2).any(weighed))
        .map(|b| {
            let bar = if b > 0 {
                out.get(1).map_or(0, |r| r.0)
            } else {
                0
            };
            (bar - b).max(1)
        });
    // Its best answer to each need by its bound, for its glance: its
    // drink's offered or not, its hunger's best offered.
    let hunger = out
        .iter()
        .filter(|(_, r)| r.piece.key.kind.need() == Some(1))
        .map(|(b, _)| *b)
        .max();
    (out, unweighed, [drink_bound, hunger])
}

/// Thirst.
#[allow(
    clippy::unnecessary_wraps,
    reason = "a proposer's shape: every proposer may offer nothing"
)]
fn thirst(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, seed) = (t.world, t.rules, t.id, t.here, t.seed);
    // Thirst the new way (D60, second step), behind the content's
    // `objective.thirst`.
    let new_thirst = rules.needs.objective.as_ref().is_some_and(|o| o.thirst);
    if new_thirst {
        let comings = mind.seasons.comings;
        return Some(Offer::of(objective::thirst(
            world,
            rules,
            (id, here),
            mind,
            (seed, comings),
        )));
    }
    // At a drinking place: drink.
    if let Some(water) = water_by(world.map(), here) {
        return Some(
            Offer::of(decided(
                Intention::Drink {
                    body: id,
                    at: water,
                },
                Why::Thirst,
            ))
            .doing(Doing::Nothing)
            .say(Means::DrinkHere),
        );
    }
    let nearest = mind
        .water
        .values()
        .filter(|place| !mind.barred(world, rules, (here, place.stand)))
        .min_by_key(|place| (far(place.stand, here), place.stand.y, place.stand.x))
        .copied();
    // Water in a hollow is water (D57, amended 29 November 2026): in
    // one it carries, it drinks; in one lying in its sight, nearer
    // than the drinking place it knows, it walks to it and drinks.
    if let Some(intention) = hollow_to_drink(world, rules, (id, here), nearest) {
        return Some(Offer::of(decided(intention, Why::Thirst)).doing(Doing::Nothing));
    }
    if let Some(place) = nearest {
        if mind.doing == Doing::ToDrink(place) && mind.stopped {
            // Stopped short of it: what barred it is kept by its map
            // (lot 2); it looks again (O5, 4 December 2026).
            return Some(Offer::of(None).doing(Doing::Nothing).wake(Wake::Again));
        }
        // In its sight, the walk is a reflex; out of it, the place is
        // one it knows (D60).
        let sight = sight_at(world, rules, here);
        let means = if within(place.stand, here, sight) && within(place.water, here, sight) {
            Means::ToSeenWater
        } else {
            Means::ToKnownWater
        };
        return Some(
            Offer::of(decided(Intention::move_to(id, place.stand), Why::Thirst))
                .doing(Doing::ToDrink(place))
                .say(means),
        );
    }
    // Every water it knows barred (lot 2b): a way round to the
    // nearest, as to its home.
    let barred = mind
        .water
        .values()
        .min_by_key(|place| (far(place.stand, here), place.stand.y, place.stand.x))
        .copied();
    if let Some(place) = barred
        && let Some(step) = detour_step(world, rules, mind, (id, here, place.stand))
    {
        return Some(
            Offer::of(decided(Intention::move_to(id, step), Why::Thirst))
                .doing(Doing::ToDrink(place))
                .say(Means::ToKnownWater),
        );
    }
    let comings = mind.seasons.comings;
    let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Thirst);
    Some(Offer::of(looks).says(Means::LookForWater))
}

/// Hungry at its camp, it eats a heap it laid there (D58, amended 18
/// December 2026).
fn eat_at_hearth(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    // Its stomach full, felt, it eats nothing now (lot 1d follow-up).
    if t.c.full(&t.rules.needs) {
        return None;
    }
    let decision = pooling::eat_at_hearth(t.world, t.rules, t.ties, (t.id, t.body, t.here), mind)?;
    Some(Offer::of(Some(decision)).say(Means::EatAtHearth))
}

/// Hungry, it eats from what it carries before it lays anything down, a
/// mouthful a thought while its hunger lasts (D58, amended 29 November
/// 2026; the project lead: "en général, on met dans son ventre avant de
/// mettre dans la réserve").
fn eat_carried(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    if t.c.full(&t.rules.needs) {
        return None;
    }
    let item = carried_food(t.world, t.rules, t.id)?;
    let side = place_side(t.rules);
    let going = if mind.corner.is_some_and(|c| c.key == place_of(t.here, side)) {
        // Eating what it picked in the corner it stands in: eating there
        // until sated, picking again when its hands are empty.
        Going::Corner(Why::Hunger)
    } else {
        Going::Meal
    };
    Some(
        Offer::of(decided(Intention::Eat { body: t.id, item }, Why::Hunger))
            .doing(Doing::Nothing)
            .say(Means::EatCarried)
            .going(going),
    )
}

/// Back at its camp (home from the day, or at night), its hunger met first,
/// it lays at its home, where it sleeps, what it carries beyond what it
/// keeps (D58, amended 18 December 2026: an order, named).
fn put_down(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, body, here, night) = (t.world, t.rules, t.id, t.body, t.here, t.night);
    // A child fed by its hearth does not gather alone (D58).
    t.fed = pooling::fed_by_hearth(world, rules, t.ties, body);
    // At the heap it walked to from its camp, it is at its camp too
    // (amended 3 December 2026). The one « at camp » since 15 December
    // 2026 ([`pooling::at_camp`]).
    let at_home = pooling::at_camp(rules, t.ties, here, mind);
    let laying = pooling::at_heap_walked_to(here, mind);
    if at_home
        && (night || mind.doing == Doing::Home || laying)
        && let Some(decision) =
            pooling::put_down(world, rules, t.ties, (id, body, night), mind, t.news)
    {
        return Some(Offer::of(Some(decision)).say(Means::PutDown));
    }
    if laying {
        // Laid what it lays: done at its heap.
        mind.doing = Doing::Nothing;
    }
    mind.laying_since = None;
    None
}

/// Hungry: food in its hand's reach, food it goes for, or a gathering;
/// by night only what its hand reaches, the walk weighed against the light.
fn hunger(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, night, seed) = (t.world, t.rules, t.id, t.here, t.night, t.seed);
    let (fed, going_home) = (t.fed, t.held_home);
    // J3 gone (the night weighed, 12 December 2026): hungry in its night
    // (the dark, or drowsy), a body is no longer told to sleep on its
    // hunger, weak or not. What its hand reaches it eats; a walk for food
    // is weighed against the same walk at first light, and loses: in the
    // dark a trip is worth at most what it is in the light
    // ([`worth_bound`]'s proof: the dark only slows the walk and adds its
    // risk), the food waits for it, and the pain of a hungry night is not
    // priced (named in [`weigh`]). So it sleeps on its hunger because the
    // walk is not worth it, not by a gate; and a gathering waits for the
    // light that shows the fruit (a law of the world). Since lot P1 of the
    // thought no line of hunger asks it: the group's weighing does.
    // Food lying beyond an obstacle it keeps is out of reach from here
    // (lot 2 of the mental map, 4 December 2026; before, the day's leaving
    // of its place, since #480; before that, it walked again at each
    // thought to the food seen across the water, 2,157 h on seed 503). So
    // is food beyond water or rock it sees now on its line, with no way
    // round it sees, unless a way it knows leads there
    // ([`Mind::barred_seeing`], lot 3d: before, only its obstacles were
    // asked; a few tiles from where the water stopped it, the obstacle it
    // kept no longer covered its line, and it walked at the same water
    // again, 176 times in a journée, seed 503, person 61). The nearest
    // first, the others asked only if it is out of reach.
    let sight = sight_at(world, rules, here);
    // Stopped short of the food it walked to straight (not at a point of
    // its map's way there), the world telling nothing of what stopped it
    // (its straight walk ended at the water's edge), water or rock it sees
    // now across its line: what barred it is kept where it stands, as when
    // the world tells it (lot 2; lot 3d: before, from a few tiles back it
    // no longer saw that water, walked at the food again and was stopped
    // at the same edge, 602 times in a journée, seed 503, person 1).
    if let Doing::ToEat(_, pos) = mind.doing
        && mind.stopped
        && mind.blocked.is_none()
        && !mind
            .carte
            .walk
            .as_ref()
            .is_some_and(|w| w.goal == carte::Goal::Spot(pos))
        && let Some(cause) = seen_on_line(world.map(), (here, sight), (here, pos))
    {
        keep_obstacle(world, rules, (id, (here, pos), cause), mind, t.news);
    }
    let nearest = food_to_go_for(
        world,
        rules,
        (here, sight),
        mind,
        going_home.then_some(t.home_seen),
    );
    // Its stomach full, felt, food at its hand waits (lot 1d follow-up):
    // it neither eats it nor walks to it; its hunger may still gather.
    let full = t.c.full(&rules.needs);
    let in_reach = |pos: Pos| (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1;
    if let Some((item, pos)) = nearest.filter(|&(_, pos)| !(full && in_reach(pos))) {
        if in_reach(pos) {
            if night {
                t.news
                    .push(fears::news(id, NightLived::AteInTheDark, t.now));
            }
            return Some(
                Offer::of(decided(Intention::Eat { body: id, item }, Why::Hunger))
                    .doing(Doing::Nothing)
                    .say(Means::EatSeen)
                    .going(Going::Meal),
            );
        }
        if mind.doing == Doing::ToEat(item, pos) && mind.stopped {
            // Stopped short of it: what barred it is kept where it
            // stands (lot 2); it thinks again.
            return Some(Offer::of(None).doing(Doing::Nothing).wake(Wake::Again));
        }
        // In its night the walk waits for the light (above).
        if night {
            return None;
        }
        return Some(
            Offer::of(decided(Intention::move_to(id, pos), Why::Hunger))
                .doing(Doing::ToEat(item, pos))
                .say(Means::ToFoodSeen),
        );
    }
    // Going home by its choice, its hunger still gathers or looks when its
    // weighing chooses it over the walk (21 December 2026: before, it
    // gathered nor looked no more, and a body whose walk home was refused
    // sat hungry until the dusk). In its night it eats what lies at its
    // hand; staying out to gather is the night's
    // weighing (`dark::plans`, « stay and gather »), never a step of the
    // rank before it (a gathering groped on in the dark took the night
    // from the weighing, and in the valley of
    // `every_step_of_the_old_cascade_is_reached_through_its_proposer` no
    // young was fed any more).
    if t.can_carry
        && !fed
        && !night
        && let (Some(goal), _) = t.what_to_gather(mind)
    {
        let decision = go_for(
            world,
            rules,
            (id, here),
            mind,
            goal,
            (Why::Hunger, &mut *t.news),
        );
        let decision = follow_or_wait(world, rules, t.groups, id, mind, decision, t.now);
        return Some(Offer::of(decision).says(Means::GatherHungry));
    }
    // It knows the seasons: it goes looking by day, and only when
    // something is ripe somewhere. Out of season it bears its hunger by
    // its camp. The seasons it knows are those of the kinds in its notes
    // (amended 29 November 2026: before, every kind of the calendar, seen
    // or not); knowing none, nothing tells it to wait.
    let ripe_somewhere = ripe_known(mind);
    // Every place it knows bearing now lies beyond an obstacle it keeps
    // (lot 2b of the mental map): still hungry, it searches a way round
    // to the nearest, as to its home.
    if !night
        && !fed
        && let Some(step) = barred_food_detour(world, rules, (id, here), mind)
    {
        return Some(
            Offer::of(decided(Intention::move_to(id, step), Why::Hunger))
                .doing(Doing::Exploring(Why::Hunger))
                .say(Means::GatherHungry),
        );
    }
    if !night && !fed && ripe_somewhere {
        let comings = mind.seasons.comings;
        let looks = go_looking(world, rules, id, here, mind, (seed, comings), Why::Hunger);
        return Some(Offer::of(looks).says(Means::LookForFood));
    }
    None
}

/// Its search for an absent kin (D56, amended 27 November 2026).
fn search_kin(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    match search::turn(
        t.world,
        t.rules,
        (t.id, t.body, t.here),
        mind,
        t.night,
        t.news,
    ) {
        Turn::Decide(decision) => Some(Offer::of(decision).says(Means::SearchKin)),
        Turn::Go => None,
        // Home, by the rank's walk home (lot 3a).
        Turn::Home => {
            t.home_asked = true;
            None
        }
    }
}

/// Its problems and its hands.
fn hands(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, seed) = (t.world, t.rules, t.id, t.here, t.seed);
    // A calm thought its hands reach is a free moment for its things to
    // think about (D50, amended 26 November 2026): read only when not
    // empty.
    if !t.night && !t.held_home && !mind.problems.is_empty() {
        let now = world.tick().0;
        let day = today(world);
        t.news.extend(problems::free_moment(
            world,
            rules,
            (&mut *t.memory, seed),
            (id, here, day, now),
            mind,
        ));
    }
    // Its hands (D57): a deed it knows and lacks what it gives, or a
    // gesture of a trial of its hands, on what lies around it.
    // Where its hands' means comes from (D60): a trial, begun from a
    // problem it lived or not, or a deed it keeps.
    let hands_means = match mind.trial.filter(|t| t.way == Way::Hands) {
        Some(trial) if trial.problem.is_some() => Means::HandsProblem,
        Some(_) => Means::HandsTrial,
        None => Means::HandsKept,
    };
    // Done gathering: its weighing reached its hands, so it chose no
    // gathering (lot 4a: before, « its arms full », a flag written beside
    // the weighing; before lot 3b, its store met).
    t.full = mind.gather_kj.is_none();
    if !t.night
        && !t.held_home
        && let handwork::HandsTurn::Decide(decision) =
            handwork::hands_turn(world, rules, (id, here), mind, (seed, t.news))
    {
        return Some(Offer::of(decision).says(hands_means));
    }
    None
}

/// The day's plan said at the fire (D56): a group's turn, a look out. The
/// move is walked by its project, weighed ([`weighed`], decision lot 4).
fn fire_plan(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, now, night) = (t.world, t.rules, t.id, t.here, t.now, t.night);
    let (fed, going_home, held_home) = (t.fed, t.held_home, t.held_home);
    t.gathers = !night && !fed && !going_home && (!t.full || on_the_way(world, t.groups, id, mind));
    t.group_home = false;
    if night {
        return None;
    }
    if !fed && !going_home && !held_home {
        match group_turn(world, rules, t.groups, (id, here), mind, t.full, now) {
            Turn::Go => {}
            Turn::Home => {
                t.gathers = false;
                t.group_home = true;
                t.home_asked = true;
            }
            Turn::Decide(decision) => return Some(Offer::of(decision).says(Means::Group)),
        }
    }
    if t.gathers
        && !held_home
        && let Turn::Decide(decision) = look_out(world, rules, id, here, mind)
    {
        return Some(Offer::of(decision).says(Means::LookOut));
    }
    None
}

/// It stays where it stands (lot 3a, 22 December 2026; lot 3b): its
/// weighing chose it, and nothing it does not weigh yet answered. By day
/// it rests, walking it stops there; by night, its course lying there, it
/// lies down to sleep (before, the written step « lie down », at home or
/// tonight's idea out). Its next thought is its course's next act
/// ([`weighed`]). A step that does not weigh yet asked home (its carer,
/// its search, its group): it walks home ([`home_walk`]).
fn stay(t: &mut Thought<'_>, mind: &mut Mind) -> Offer {
    if t.home_asked
        && !fire::at_home(mind, t.here)
        && let Some(offer) = home_walk(t, mind)
    {
        return offer;
    }
    if t.night {
        return sleep_or_idle(t, Offer::of(None).doing(Doing::Nothing));
    }
    let decision = (t.body.is_walking() || t.body.is_pausing())
        .then(|| decided(Intention::move_to(t.id, t.here), Why::Rest));
    Offer::of(decision).doing(Doing::Nothing).say(Means::Idle)
}

/// Lying down at night, or idle, writes: by night it sleeps, by day it
/// stays.
fn sleep_or_idle(t: &Thought<'_>, offer: Offer) -> Offer {
    if t.night && !t.c.asleep {
        return Offer {
            decision: Some(decided(Intention::Sleep { body: t.id }, Why::Night)),
            ..offer.say(Means::Sleep)
        };
    }
    // Nothing to do: by night it sleeps on, by day it stays there.
    if t.c.asleep {
        offer
    } else {
        offer.say(Means::Idle)
    }
}

/// Lying down in the dark: it sleeps, unless asleep already.
fn sleep_here(t: &Thought<'_>, offer: Offer) -> Offer {
    if t.c.asleep {
        offer
    } else {
        Offer {
            decision: Some(decided(Intention::Sleep { body: t.id }, Why::Night)),
            ..offer.say(Means::Sleep)
        }
    }
}

/// Its walk home, the executor of its weighing's home (lot 3b: before,
/// the written steps « way home » and « home by day »): held, the walk
/// goes on, lost in the dark it is found again or lies down; else it sets
/// off.
fn home_walk(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    // Standing at its camp, its walk home has arrived: what it does there
    // is read on (lot 4a: before, « on its way, it goes on » held it
    // standing at its camp with its arms full).
    if mind.doing == Doing::Home && pooling::at_camp(t.rules, t.ties, t.here, mind) {
        return None;
    }
    way_home(t, mind).or_else(|| home_by_day(t, mind))
}

/// On its way home, in the dark, or lost in it.
#[allow(
    clippy::too_many_lines,
    reason = "one straight reading of the walk home held, top to bottom"
)]
fn way_home(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, camp, seed) = (t.world, t.rules, t.id, t.here, t.camp, t.seed);
    let (night, full, group_home) = (t.night, t.full, t.group_home);
    let why = Why::Home;
    if mind.doing == Doing::Home {
        // On its way (something else made it think): it goes on.
        if !mind.stopped {
            return Some(Offer::of(None));
        }
        // Stopped short of its camp, or at the point of its walk by its
        // map it walked to (D53, amended 25 November 2026, then 4 December
        // 2026): its map's way, point by point ([`way_back`]).
        mind.slot.say_home(home_reason(night, full, group_home));
        // In the dark, the world stopped it short (water or rock at its
        // feet, where its way, as it walked it by its sense of its own
        // motion, did not go), and it does not see its camp: it is off
        // its way and sees nothing to find it again by; lost, it lies
        // down there till the light (lot 3 of the mental map: before, it
        // let that point go and walked at the next, astray the same way,
        // or searched a way round by a tile's sight, 2,094 barred walks
        // home by night a run).
        //
        // Searching its way round to its camp (the dark weighed, 8 December
        // 2026: in the dark it searches, its search weighed), the water
        // that stops it is what it goes round, not its way lost: its
        // search says where it goes next, and its weighing when it lies
        // down (seed 733 of map C′: 57 of 84 lost in the dark were stopped
        // so, mid-search).
        let lost_off_its_way = mind.blocked.is_some()
            && mind.detour.is_none_or(|d| d.goal != camp)
            && here != camp
            && too_dark(world, rules, here)
            && !home_ground(rules, here, camp)
            && !within(camp, here, sight_at(world, rules, here))
            && !knows_camp(world, rules, mind, (here, camp));
        // Its walk was for its camp itself (no point of its map's walk
        // left, or no map walk and it set off for its camp), it came where
        // it went, and in the dark it does not see its camp there: lost
        // (the brain audit of 1 December 2026, B2), not stopped for want
        // of a way; not on its home ground, known by heart (7 December
        // 2026, seed 503: lost 166 m from its camp across water, nothing
        // barring it yet). A step of a way round, or a leg to another
        // point, is not where it went (7 December 2026, seed 512, person
        // 49: lost 206 m from its fire at the end of a step round the
        // water, on the nightfall tick). Searching its way round to its
        // camp, come to the point of its search, it came where its search
        // went, not where its map's walk went (8 December 2026, G1a, as
        // `lost_off_its_way`; seed 733 of map C′: 7 of 9 lost in the dark
        // stood so, mid-search, a map walk spent before it began).
        let came_unseen = mind.carte.walk.as_ref().map_or_else(
            || mind.set_off_at.is_some_and(|(_, to)| to == camp),
            |w| w.point().is_none(),
        ) && mind.detour.is_none_or(|d| d.goal != camp)
            && mind.blocked.is_none()
            && here != camp
            && too_dark(world, rules, here)
            && !home_ground(rules, here, camp)
            && !within(camp, here, sight_at(world, rules, here))
            && !knows_camp(world, rules, mind, (here, camp))
            && !hears_camp(world, rules, (id, here, camp));
        // Lost, it has no way home to weigh (the one weighing, 5 December
        // 2026): where it thought it was going, it neither sees nor hears
        // its camp, and in the dark it sees no way round to search; lying
        // here is the one plan left. The mark it lives teaches it.
        if (lost_off_its_way || came_unseen)
            && let Some(target) = found_again(world, rules, (id, here, camp), mind, t.news)
        {
            return Some(Offer::of(decided(
                Intention::move_to(
                    id,
                    in_the_dark(world, rules, (id, here, camp, target), mind),
                ),
                why,
            )));
        }
        if lost_off_its_way || came_unseen {
            lost_in_the_dark(
                world,
                rules,
                (id, here, camp, seed),
                mind,
                (&mut *t.memory, &mut *t.news),
            );
            return Some(sleep_here(t, Offer::of(None)));
        }
        // A point of its walk under its feet is reached, not where it
        // got lost: it walks on to the next (B6, amended 2 December 2026:
        // before, it was counted lost there, by day too).
        let mut next = way_back(world, rules, mind, (here, camp, t.at_elbow));
        while let Some(target) = next
            && target == here
            && target != camp
        {
            next = way_back(world, rules, mind, (here, camp, false));
        }
        // Its way spent short of its camp, nothing barring it: it came
        // where its way went (lot 3d of the mental map, 4 December 2026:
        // before, this was asked before its step was taken, while its
        // last point was still ahead, and it lay down "with no way" 13
        // tiles from its camp in the dark, 56 times on seed 503). Seeing
        // its camp on a clear line or hearing it, and nothing it knows
        // barring the line, it walks there (as `in_the_dark`); in the
        // dark, neither seeing nor hearing it, it is lost (as
        // `came_unseen`), but not on its home ground, known by heart: there
        // it goes on as by day (7 December 2026). Searching its way round
        // to its camp, its search says where it goes (8 December 2026, G1a,
        // as `came_unseen`).
        let spent = mind
            .carte
            .walk
            .as_ref()
            .is_some_and(|w| w.goal == carte::Goal::Home(camp) && w.point().is_none())
            && mind.detour.is_none_or(|d| d.goal != camp);
        if next.is_none() && spent && mind.blocked.is_none() && here != camp {
            let sight = sight_at(world, rules, here);
            let camp_seen = within(camp, here, sight) && clear_line(world.map(), here, camp)
                || knows_camp(world, rules, mind, (here, camp));
            let heard = hears_camp(world, rules, (id, here, camp));
            let barred = mind.bars(world, (here, camp)) || !feet_clear(world, (id, here, camp));
            if !barred && (camp_seen || heard) {
                next = Some(camp);
            } else if too_dark(world, rules, here)
                && !home_ground(rules, here, camp)
                && !within(camp, here, sight)
                && !camp_seen
                && !heard
                && let Some(target) = found_again(world, rules, (id, here, camp), mind, t.news)
            {
                next = Some(target);
            } else if too_dark(world, rules, here)
                && !home_ground(rules, here, camp)
                && !within(camp, here, sight)
                && !camp_seen
                && !heard
            {
                lost_in_the_dark(
                    world,
                    rules,
                    (id, here, camp, seed),
                    mind,
                    (&mut *t.memory, &mut *t.news),
                );
                return Some(sleep_here(t, Offer::of(None)));
            }
        }
        // No way its map knows (lot 2b): the line barred by an obstacle it
        // keeps, it searches on round it; come to the point of its search
        // and the line open, home straight. Open as it sees it too (lot
        // 3c: before, only its obstacles were asked; a body whose camp had
        // moved while it was away saw the river a few tiles ahead on its
        // line home, left its search, was stopped and began a new one,
        // 802 times, seed 503, person 23). Open as its search saw the water
        // it skirts, too ([`skirted_on_line`], G1a, 8 December 2026).
        if next.is_none() {
            let at_turn = mind
                .detour
                .is_some_and(|d| d.goal == camp && within(here, d.at, 1));
            next = if mind.bars(world, (here, camp))
                || mind.blocked.is_some()
                || !feet_clear(world, (id, here, camp))
                || at_turn
                    && mind
                        .detour
                        .is_some_and(|d| skirted_on_line(world, rules, &d, (here, camp)))
            {
                detour_step(world, rules, mind, (id, here, camp))
            } else if at_turn {
                if mind.detour.take().is_some() {
                    mind.searches.0 = mind.searches.0.saturating_add(1);
                }
                Some(camp)
            } else {
                None
            };
            // Its search given up, the way its map knows is left to it
            // (the light brain, lot 3, [`search_first`]).
            if next.is_none() && mind.gave_up(camp) {
                next = way_back(world, rules, mind, (here, camp, false));
            }
        }
        if let Some(target) = next {
            let aim = in_the_dark(world, rules, (id, here, camp, target), mind);
            if aim == camp && target != camp {
                // It walks to its camp, not to that point of its walk.
                mind.carte.walk = None;
            }
            if aim != here {
                return Some(Offer::of(decided(Intention::move_to(id, aim), why)));
            }
            // Where it thought its camp was, it does not see it: lost, it
            // lies down there till the light; unless it sees a landmark or
            // a point of a way it knows (6 December 2026).
            if let Some(target) = found_again(world, rules, (id, here, camp), mind, t.news) {
                let aim = in_the_dark(world, rules, (id, here, camp, target), mind);
                if aim != here {
                    return Some(Offer::of(decided(Intention::move_to(id, aim), why)));
                }
            }
            lost_in_the_dark(
                world,
                rules,
                (id, here, camp, seed),
                mind,
                (&mut *t.memory, &mut *t.news),
            );
            return Some(sleep_here(t, Offer::of(None)));
        }
        // No way left it knows: it stays there, and tries again at the
        // next change rather than asking the same walk at once; at night
        // it lies down there rather than stand awake till dawn.
        home_walk_stopped(world, (id, here, camp), mind, t.news);
        return Some(sleep_or_idle(t, Offer::of(None).doing(Doing::Nothing)));
    }
    // Lost already in this dark, it knows it: woken, it lies down again
    // where it is, unless it now sees or hears its camp (B7, amended 2
    // December 2026: before, it walked again to the point it stood on
    // and was counted lost a second time).
    if mind.lost_dark.is_some()
        && too_dark(world, rules, here)
        && !within(camp, here, sight_at(world, rules, here))
        && !knows_camp(world, rules, mind, (here, camp))
        && !hears_camp(world, rules, (id, here, camp))
    {
        return Some(sleep_or_idle(t, Offer::of(None).doing(Doing::Nothing)));
    }
    None
}

/// Home by day: the fall of the cascade. By its map when the line home
/// crosses water or rock it saw and it knows a way (4 December 2026), else
/// straight; the line barred by an obstacle it keeps and no way round it
/// knows, it does not set off (lot 2): it stays where it stands, by night
/// it lies down there.
#[expect(
    clippy::unnecessary_wraps,
    reason = "every proposer offers the same way; the fall of the cascade always answers"
)]
fn home_by_day(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, camp) = (t.world, t.rules, t.id, t.here, t.camp);
    let Some((target, by_way)) = set_off(world, rules, mind, (id, here, camp)) else {
        t.news.push(News::HomeWalkStopped {
            body: id,
            tiles: u32::try_from(far(here, camp).isqrt()).unwrap_or(u32::MAX),
            cause: mind.barred_by(world, (here, camp)),
            remembered: false,
            at: world.tick().0,
        });
        return Some(sleep_or_idle(t, Offer::of(None).doing(Doing::Nothing)));
    };
    setting_off(world, rules, (id, here, camp), mind, t.news);
    if by_way {
        way_remembered(world, (id, here, camp), t.news);
    }
    let aimed = in_the_dark(world, rules, (id, here, camp, target), mind);
    if aimed == camp && target != camp {
        // It walks to its camp, not to that point of its walk.
        mind.carte.walk = None;
    }
    let target = aimed;
    let reason = home_reason(t.night, t.full, t.group_home);
    if mind.stop.is_none() {
        mind.stop = Some((reason, carried_kj(world, rules, id)));
    }
    Some(
        Offer::of(decided(Intention::move_to(id, target), Why::Home))
            .doing(Doing::Home)
            .said(Said::Home(reason)),
    )
}

/// What the proposers of the thoughts on this thread were read and
/// answered, for the tests.
#[cfg(test)]
pub(super) mod trace {
    use super::Step;
    use std::cell::RefCell;

    thread_local! {
        static TRACE: RefCell<Vec<(Step, bool)>> = const { RefCell::new(Vec::new()) };
    }

    pub(super) fn read(step: Step) {
        TRACE.with(|t| t.borrow_mut().push((step, false)));
    }

    pub(super) fn answered(step: Step) {
        TRACE.with(|t| {
            let mut t = t.borrow_mut();
            debug_assert_eq!(t.last().map(|r| r.0), Some(step));
            if let Some(last) = t.last_mut() {
                last.1 = true;
            }
        });
    }
}
