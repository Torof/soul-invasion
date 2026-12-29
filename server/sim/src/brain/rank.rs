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
//! and [`lie_down`]; by night their acts are tonight's idea: where its
//! list sleeps (the bed is the last objective of its list, weighing step
//! 3, 23 December 2026, [`trip_chosen`]; before, the evening's four
//! plans, `weigh::plans`): home, lie here, or what the hand reaches.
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
    Body, BodyId, Content, DarkFear, Decision, Doing, Food, Goal, GoalEnd, Group, Intention, Land,
    Means, Mind, News, Origin, Placed, Pos, RouteStep, Store, TripChoice, Turn, Wake, Way, Why,
    World, at_place, barred_food_detour, carer, carried_believed, carried_kj, carte, causes,
    clear_line, detour_step, end_goal, far, fears, feet_clear, fire, follow_or_wait,
    food_to_go_for, found_again, go_for, go_looking, goal, goal_ends, group_turn, handwork,
    hears_camp, hollow_to_drink, home_ground, home_reason, home_walk_stopped, in_the_dark,
    keep_obstacle, knows_camp, light_left_umin, look_out, lost_in_the_dark, need_kj_per_day,
    nothing_home, objective, on_the_way, pasts, place_side, planned, point_reached, pooling,
    problems, ripe_known, search, see_mates_gone, seen_on_line, set_off, setting_off, sight_at,
    skirted_on_line, stand_on, stopped_short, store, today, too_dark, trip_books, trip_chosen,
    water_by, way_back, way_remembered, weigh, within,
};
use crate::Condition;

/// A proposer: one step of the old cascade, named for what it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// Away from its camp, past its point of no return or on a morning
    /// away, it weighs its plans ([`trip_chosen`]); it offers nothing itself,
    /// the steps after it read the plan it chose.
    Trip,
    /// What it already does goes on: the work, the gesture; a walk to a
    /// plant or a place stopped short is ended.
    Continue,
    /// Asleep, it sleeps on (a law of the body).
    Asleep,
    /// The group weighed by sequences (lot P1 of the thought): what it
    /// holds (the gathering, the gesture, a walk to drink, eat or gather)
    /// against thirst, eating at its hearth, and hunger.
    Weighed,
    /// Thirst: a rival of the group.
    Thirst,
    /// A young one of its hearth seen hungry near it.
    FeedYoung,
    /// Hungry at its camp: its hearth's reserve.
    EatAtHearth,
    /// At its camp: what it lays at its hearth's reserve.
    PutDown,
    /// A young child keeps to its carer.
    Carer,
    /// Hungry: food seen, a place to gather, looking.
    Hunger,
    /// Its search for an absent kin.
    SearchKin,
    /// Its problems and its hands.
    Hands,
    /// A look, where it stands or at a point in view (lot 2 of
    /// « apprendre »): a rival of the weighing only, never in the rank.
    Look,
    /// The act for two with a person that wakes its body's desire, or
    /// that turned to it (the appreciation's lot 4a, [`super::desire`]):
    /// a rival of the weighing only, never in the rank.
    Embrace,
    /// Its night beside one of its own: the walk to where it believes
    /// one of its notebook sleeps (D79 amended, 29 December 2026): a
    /// rival of the weighing only, never in the rank.
    Beside,
    /// The day's plan said at the fire: the move, a group's turn, a look
    /// out.
    FirePlan,
    /// Gathering for its store.
    GatherStore,
    /// Nothing worth a step, or out by its choice: it stays.
    NothingWorth,
    /// At home, or lying out by night where it stands.
    LieDown,
    /// Its walk home held, lost on it in the dark, lost already, the dark
    /// weighed.
    WayHome,
    /// Home by day: the fall of the cascade.
    HomeByDay,
}

impl Step {
    /// Its name in the report (the shadow weighing, lot P0 of the thought).
    pub(super) fn name(self) -> &'static str {
        match self {
            Step::Trip => "trip",
            Step::Continue => "continue",
            Step::Asleep => "asleep",
            Step::Weighed => "weighed",
            Step::Thirst => "thirst",
            Step::FeedYoung => "feed_young",
            Step::EatAtHearth => "eat_at_hearth",
            Step::PutDown => "put_down",
            Step::Carer => "carer",
            Step::Hunger => "hunger",
            Step::SearchKin => "search_kin",
            Step::Hands => "hands",
            Step::Look => "look",
            Step::Embrace => "embrace",
            Step::Beside => "beside",
            Step::FirePlan => "fire_plan",
            Step::GatherStore => "gather_store",
            Step::NothingWorth => "nothing_worth",
            Step::LieDown => "lie_down",
            Step::WayHome => "way_home",
            Step::HomeByDay => "home_by_day",
        }
    }
}

/// The order the proposers are read in: the old cascade's, written by us,
/// not weighed (study N3, § 4). It shrinks as each act leaves it for the
/// valued weighing, and goes with the last one.
pub(super) const RANK: [Step; 15] = [
    Step::Trip,
    Step::Continue,
    Step::Asleep,
    Step::Weighed,
    Step::FeedYoung,
    Step::PutDown,
    Step::Carer,
    Step::SearchKin,
    Step::Hands,
    Step::FirePlan,
    Step::GatherStore,
    Step::NothingWorth,
    Step::LieDown,
    Step::WayHome,
    Step::HomeByDay,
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
            from: Step::Trip,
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

    fn wake(mut self, why: Wake) -> Self {
        self.act.wake = Some(why);
        self
    }
}

/// The offer taken, done: its writes to the mind, in the cascade's order.
fn act(offer: Offer, mind: &mut Mind) -> Option<Decision> {
    let Act { doing, said, wake } = offer.act;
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
    /// What home holds for it and what it still wants today.
    home_seen: (u64, u64),
    /// Read by [`Step::Trip`].
    day: u64,
    out_today: Option<TripChoice>,
    going_home: bool,
    /// Read by [`Step::Continue`].
    held_home: bool,
    at_elbow: bool,
    /// Read by [`Step::Weighed`]: its camp, its project's state seen.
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
    /// Tonight's plan sleeps at home and its walk there ends past the
    /// light: its way home is what it holds this evening (lot P3).
    home_due: bool,
    /// The one weighing in shadow, at this thought (lot 3.0): what it
    /// would choose, and the situation it chose in (away from its camp;
    /// its light: 0 day, 1 its walk to bed ending past the light, 2 dark;
    /// its hunger felt). Weighed only when its mind asks it.
    open: Option<(shadow::Open, bool, u8, bool)>,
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
    mind.dread = weigh::dread(world, rules, body, mind);
    mind.out_kj = weigh::out_kj(world, rules, (id, body, here), mind, memory);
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
        search::homeward(world, here, mind);
        see_mates_gone(world, rules, here, mind);
    }
    // What home holds for it and what it still wants today, as it knows
    // them (the heaps it laid where it sleeps, its store less what it
    // carries and those heaps): the one weighing reads both (5 December
    // 2026; amended 18 December 2026: before, its share of its hearth's
    // reserve).
    // What it still wants reads its heaps where it sees them (D58,
    // amended 21 December 2026, [`pooling::seen_laid_kj`]); the meal home
    // holds for it, as it remembers them.
    let home_seen = {
        let laid_kj = pooling::laid_kj(world, rules, here, mind);
        let seen_kj = pooling::seen_laid_kj(world, rules, here, mind);
        let store = if !super::carry::holds(rules, mind) {
            0
        } else if mind.stores.need_how().is_none() {
            need_kj_per_day(rules, body)
        } else {
            mind.stores.wanted()
        };
        let carried = carried_believed(world, rules, id, mind);
        (
            laid_kj,
            store.saturating_sub(carried.saturating_add(seen_kj)),
        )
    };
    mind.home_seen = home_seen;
    // Its far moments, as its weighing reads them (the far moment's lot,
    // 25 December 2026, [`super::far`]).
    super::far::refresh(world, rules, body, mind);
    // What it sees of its own now is kept (weighing step 5: the others in
    // its head, [`super::others`]); no choice reads it yet.
    // Asleep, it sees nobody.
    if !body.condition().asleep {
        super::others::see_own(world, rules, here, mind);
        // And of where it believed each today (D85 amended, in shadow).
        super::company_day::look(world, rules, here, mind);
        // Those its hand feeds, seen eating and seen at all (weighing step
        // 6, [`super::eaten`]).
        super::eaten::look(world, rules, (body, here), mind);
    }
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
        day: 0,
        out_today: None,
        going_home: false,
        held_home: false,
        at_elbow: false,
        camp: here,
        fed: false,
        full: false,
        gathers: false,
        group_home: false,
        chosen: None,
        home_due: false,
        open: None,
    };
    let mut weighed_yet = false;
    for step in RANK {
        #[cfg(test)]
        trace::read(step);
        weighed_yet |= step == Step::Weighed;
        if let Some(mut offer) = propose(step, &mut t, mind) {
            offer.from = step;
            // Answered before its weighing, it still glances at its needs
            // by it: a need rising wakes it only when it would change what
            // the weighing chooses (lot P2 of the thought; before, a point
            // of rise woke it, a stand-in).
            if !weighed_yet && !t.asleep && !mind.holding {
                let store = matches!(
                    mind.slot.active().map(|o| o.means),
                    Some(Means::GatherStore)
                );
                if let Some(w) = weigh_now(&mut t, mind, store, None) {
                    mind.need_glance = w.glance_beside();
                }
            }
            // Leaving home by day, the fire it leaves is weighed: in
            // embers, a branch laid before it goes, when its fire's nights
            // to come are worth more than the gesture (block 2, lot L3).
            let tended = leaving(&mut t, mind, &offer);
            let tends = tended.is_some();
            if let Some(decision) = tended {
                offer = Offer::of(decision);
                offer.from = step;
            }
            if let Some((open, away, light, hungry)) = t.open {
                let rank = if tends {
                    shadow::Act::Other
                } else {
                    rank_act(&offer, mind)
                };
                t.news.push(News::Pesee {
                    body: t.id,
                    step: offer.from.name(),
                    rank,
                    open: Box::new(open),
                    away,
                    light,
                    hungry,
                    at: t.now,
                });
            }
            #[cfg(test)]
            trace::answered(offer.from);
            return act(offer, mind);
        }
    }
    if let Some((open, away, light, hungry)) = t.open {
        t.news.push(News::Pesee {
            body: t.id,
            step: "none",
            rank: shadow::Act::Stay,
            open: Box::new(open),
            away,
            light,
            hungry,
            at: t.now,
        });
    }
    None
}

/// What the rank's offer does first, in the classes of the open weighing
/// (lot 3.0): by the step that answered, and for the weighing by
/// sequences, by its winner.
fn rank_act(offer: &Offer, mind: &Mind) -> shadow::Act {
    use shadow::Act;
    match offer.from {
        Step::Weighed => match mind.weighed.map(|w| w.first.kind) {
            // Nothing beat its evening: its walk home (lot P3).
            Some(SKind::Endure) | None => Act::Home,
            Some(kind) => Act::of(kind),
        },
        Step::Thirst => Act::Drink,
        Step::EatAtHearth | Step::Hunger => Act::Eat,
        Step::GatherStore => Act::Store,
        Step::Look => Act::Hands,
        Step::WayHome | Step::HomeByDay => Act::Home,
        Step::NothingWorth => match offer.act.said {
            Some(Said::Means(Means::TripOn)) => Act::Other,
            _ => Act::Stay,
        },
        Step::LieDown => match &offer.decision {
            None
            | Some(Decision {
                intention: Intention::Sleep { .. },
                ..
            }) => Act::Stay,
            Some(_) => Act::Other,
        },
        Step::Trip
        | Step::Continue
        | Step::Asleep
        | Step::FeedYoung
        | Step::PutDown
        | Step::Carer
        | Step::SearchKin
        // Its problems' acts, not proposed by the open weighing yet.
        | Step::Hands
        | Step::FirePlan
        // The act for two: an act of its own.
        | Step::Embrace
        | Step::Beside => Act::Other,
    }
}

/// Leaving home by day (a walk from within its home's reach to beyond
/// it): a branch on its fire in embers, if its weighing says so (block 2,
/// lot L3, [`fire::tend`]).
fn leaving(t: &mut Thought<'_>, mind: &mut Mind, offer: &Offer) -> Option<Decision> {
    let home = mind.ways.home;
    let within = |p: Pos| fire::at_home(mind, p);
    let Some(Decision {
        intention: Intention::MoveTo { target, .. },
        ..
    }) = offer.decision
    else {
        return None;
    };
    if t.night || !within(t.here) || within(target) {
        return None;
    }
    fire::tend(t.world, t.rules, (t.id, t.here, home, t.seed), mind, t.news)
}

/// The proposer of `step`.
fn propose(step: Step, t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    match step {
        Step::Trip => trip(t, mind),
        Step::Continue => go_on(t, mind),
        Step::Asleep => sleep_on(t, mind),
        Step::Weighed => weighed(t, mind),
        Step::Thirst => thirst(t, mind),
        Step::FeedYoung => feed_young(t, mind),
        Step::EatAtHearth => eat_at_hearth(t, mind),
        Step::PutDown => put_down(t, mind),
        Step::Carer => keep_to_carer(t, mind),
        Step::Hunger => hunger(t, mind),
        Step::SearchKin => search_kin(t, mind),
        Step::Hands => hands(t, mind),
        Step::Look | Step::Embrace | Step::Beside => None,
        Step::FirePlan => fire_plan(t, mind),
        Step::GatherStore => gather_store(t, mind, false),
        Step::NothingWorth => nothing_worth(t, mind),
        Step::LieDown => lie_down(t, mind),
        Step::WayHome => way_home(t, mind),
        Step::HomeByDay => home_by_day(t, mind),
    }
}

/// Where it sleeps tonight, weighed at each thought awake ([`trip_chosen`],
/// the evening one weighing, 17 December 2026); its walk home due when
/// the idea is home and its hour came ([`Mind::turned_home`]).
fn trip(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    // Its outing's books, at each thought and each act's end, with no
    // weighing (weighing step 3, 23 December 2026): its hour set in the
    // light, its hour come seen. Before, the evening's four plans were
    // weighed here at each thought and each act's end (the written piece
    // A1); where it sleeps is now its list's bed ([`weigh_now`]).
    if !t.asleep {
        let away = !pooling::at_camp(t.rules, t.ties, t.here, mind);
        trip_books(t.world, t.rules, (t.body, t.here), mind, away);
    }
    t.day = today(t.world);
    let day = t.day;
    t.out_today = mind.out.filter(|&(d, _)| d == day).map(|(_, c)| c);
    t.going_home = mind.turned_home(day);
    None
}

/// What it already does goes on.
fn go_on(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, body) = (t.world, t.rules, t.id, t.here, t.body);
    // A walk home it chose is held (corrected 4 December 2026): a stop on
    // the way is no news, and what it knew when it chose (its places,
    // the day's plans, its hands' things) does not make it choose again;
    // what it lives (thirst, hunger, the night, a walk barred, its kin,
    // its carer) and what it sees now (food lying, the plants of a place
    // it stands on) do. Before, it chose again at each point of its way:
    // a place it knew, home, the place again, some twenty times in an
    // evening where the trees darken before the open ground.
    t.held_home = mind.doing == Doing::Home;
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
    None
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

/// Its project (D56, amended 24 November 2026; decision lot 4) is an
/// objective as another (the held list, weighing step 2, 23 December
/// 2026: before, a step of its own in the rank): the state it wants is
/// seen, it got there, or another home is its aim, and it ends; its walk
/// is a piece of the weighing ([`weighed`]).
fn project_seen(t: &mut Thought<'_>, mind: &mut Mind) {
    let (world, id, now, here) = (t.world, t.id, t.now, t.here);
    if let Some(end) = goal_ends(here, mind) {
        let day = u32::try_from(today(world)).unwrap_or(u32::MAX);
        let leader = mind.goal.and_then(|g| g.leader);
        end_goal((id, now, day), mind, end, &mut *t.news);
        // Arrived: the group it walked in today knows it (D56).
        if end == GoalEnd::Arrived {
            if mind.plan.is_some_and(|p| p.moving && p.day == day) {
                super::plan_done(mind);
            }
            if let Some(g) = leader.and_then(|l| t.groups.get_mut(&l)) {
                g.arrived.entry(id).or_insert(now);
                if g.members[0] == id {
                    g.home = true;
                }
            }
        }
    }
    t.camp = mind.ways.home;
}

/// The group weighed by sequences (lot P1 of the thought, 14 December
/// 2026; [`shadow`]): what it holds (the gathering, the gesture, a walk to
/// drink, eat or gather) against the rivals the group's proposers offer
/// by their bound (thirst, eating carried, eating at its hearth, hunger).
/// The winner's first step is done through its proposer; enduring with
/// nothing held leaves the rank's other steps to answer (its usual life).
/// Not held, and left to their own steps until their lots: what it does
/// when the night, its choice home or its carer calls it (O16).
fn weighed(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    project_seen(t, mind);
    let store = matches!(
        mind.slot.active().map(|o| o.means),
        Some(Means::GatherStore)
    );
    // Its course held (weigh on news, 23 December 2026): an act's end that
    // is no news weighs nothing; what its last weighing answered goes on
    // through its proposer, as when the weighing answers « held ».
    let kept = if mind.holding {
        t.fed = pooling::fed_by_hearth(t.world, t.rules, t.ties, t.body);
        mind.kept?
    } else {
        mind.kept = None;
        // The held list (weighing step 2, 23 December 2026;
        // [`super::course`]): nothing held, an objective not done may come
        // back to its mind (law 6); the winner's sequence is kept as its
        // list.
        let today = (super::today_u32(t.world), super::grove_side(t.rules));
        let felt = super::course_felt(t.world, t.rules, t.body, mind);
        let back = mind.course.recall(felt, today.0);
        let recall = back.map(|(e, strength)| shadow::Recall {
            piece: e.piece_now(t.rules, t.body, mind),
            strength,
        });
        let Some(weighed) = weigh_now(t, mind, store, recall) else {
            mind.course.emptied(today);
            return None;
        };
        mind.weighed = Some(weighed.shade);
        mind.far_decided.extend(weighed.far_decided);
        mind.load_weighed.note(weighed.loaded);
        mind.load_weighed.owner(weighed.owner);
        mind.far_weighed[0] += u32::from(mind.far.nearest().is_some());
        // In shadow: what its journées to come would give an hour left
        // for later, counted and read by nothing.
        super::coming::count(t.world, t.rules, t.body, mind);
        mind.far_weighed[2] += u32::from(weighed.first == First::Rival(Step::GatherStore));
        mind.need_glance = weighed.glance;
        if weighed.recall_dead
            && let Some((e, _)) = back
        {
            mind.course.erase(e.key());
        }
        // Its bed at home, away from it, is its list's last objective
        // (weighing step 3): its walk there, as its weighing read it.
        let bed = weighed.bed.and(weighed.bed_entry);
        let per_minute = (t.world.calendar().ticks_per_day() / 1_440).max(1);
        let moment = mind.expect.now(t.world.tick().0, per_minute);
        mind.course.weighed(
            (weighed.first_entry, weighed.first == First::Held),
            (weighed.rest, bed),
            today,
            moment,
        );
        let came_back = back
            .map(|(e, _)| e)
            .filter(|_| weighed.recalled && weighed.first == First::Held);
        mind.recalled_now += u32::from(came_back.is_some());
        let kept = Kept {
            first: weighed.first,
            project: weighed.shade.first.kind == SKind::Project,
            entry: came_back,
        };
        mind.kept = Some(kept);
        kept
    };
    // Held, come within its hand's reach of the food it walked to (D83,
    // 27 December 2026): its walk gave what it promised, an activity
    // done; the food is its body's to eat ([`super::hand`]).
    let came =
        mind.holding && matches!(mind.doing, Doing::ToEat(_, pos) if super::within(t.here, pos, 1));
    let offer = weighed_first(t, mind, kept, store);
    // What it held could not go on: news. An objective come back whose
    // proposer answers nothing: its reason is gone, it is erased.
    let owed = match kept.entry {
        Some(e) => e.step.is_some() || !matches!(e.key().kind, SKind::Store),
        None => matches!(kept.first, First::Rival(_)),
    };
    if offer.is_none() && owed {
        if mind.holding {
            // Its look made, the food it walked to under its hand: an
            // act's end, its activity done (23 December 2026: before,
            // « cannot go on »).
            let done = came
                || matches!(
                    kept.entry.and_then(|e| e.step).or(match kept.first {
                        First::Rival(step) => Some(step),
                        _ => None,
                    }),
                    Some(Step::Look)
                );
            mind.missed = Some(if done {
                super::cost::News::Done
            } else {
                super::cost::News::CannotGoOn
            });
        } else if let Some(e) = kept.entry {
            mind.course.erase(e.key());
        }
    }
    offer
}

/// What a weighing answered within its group, kept: its winner's first
/// step, and whether what it held was its project; or the objective of
/// its list that goes now ([`super::course`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Kept {
    first: First,
    project: bool,
    entry: Option<shadow::Entry>,
}

impl Kept {
    /// The next objective of its list, going by itself.
    pub(super) fn entry(entry: shadow::Entry) -> Self {
        Kept {
            first: First::Held,
            project: entry.key().kind == SKind::Project,
            entry: Some(entry),
        }
    }
}

/// The winner's first step, done through its proposer ([`weighed`]).
fn weighed_first(t: &mut Thought<'_>, mind: &mut Mind, kept: Kept, store: bool) -> Option<Offer> {
    let body = t.body;
    // An objective of its list (the held list, weighing step 2): through
    // the proposer that offered it; what it held, through the proposer
    // of its kind; a gathering for its store, its own step re-reads it.
    let first = match kept.entry {
        Some(e) => match (e.step, e.key().kind) {
            (Some(step), _) => First::Rival(step),
            (None, SKind::Drink) => First::Rival(Step::Thirst),
            (None, SKind::Eat) => First::Rival(Step::Hunger),
            (None, SKind::Project) => First::Held,
            // Its bed, its hour come: its walk home, with no weighing.
            (None, SKind::Bed) => {
                return way_home(t, mind).or_else(|| home_by_day(t, mind));
            }
            (None, _) => return None,
        },
        None => kept.first,
    };
    match first {
        // Nothing beats its evening: its list sleeps home and its walk
        // there takes the light left, it sets off or goes on home (lot
        // P3: before, the rank's steps after the weighing decided it;
        // weighing step 3: its bed is its list's, no longer an idea
        // weighed apart).
        First::Nothing if t.home_due => way_home(t, mind).or_else(|| home_by_day(t, mind)),
        First::Nothing => None,
        First::Held if body.making().is_some() => Some(Offer::of(None)),
        // Its project (decision lot 4): its walk toward the home it chose.
        First::Held if kept.project => {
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
        First::Held => match mind.doing {
            Doing::Gathering(_) => Some(Offer::of(None)),
            Doing::ToDrink(place) => thirst_at(t, mind, Some(place.stand)),
            Doing::ToEat(..) => hunger(t, mind),
            Doing::ToEmbrace(who) | Doing::Embracing(who) => embrace(t, mind, who),
            Doing::ToGather(_) if !store => hunger(t, mind),
            // A walk to gather for its store: its own step re-reads it.
            _ => None,
        },
        First::Rival(step) => match step {
            // A drink of its list: at the place it was weighed at.
            Step::Thirst => {
                let held = kept
                    .entry
                    .filter(|e| e.key().kind == SKind::Drink)
                    .map(|e| e.key().at);
                thirst_at(t, mind, held)
            }
            Step::EatAtHearth => eat_at_hearth(t, mind),
            Step::Hunger => hunger(t, mind),
            // A gathering for later its weighing chose: its walk there.
            Step::GatherStore => gather_store(t, mind, true),
            // Laying what it carries, its weighing's choice: its walk to
            // where it sleeps, then a heap laid.
            Step::PutDown => {
                let (world, rules, id, body, night) = (t.world, t.rules, t.id, t.body, t.night);
                pooling::put_down(world, rules, t.ties, (id, body, night), mind, t.news)
                    .map(|d| Offer::of(Some(d)).say(Means::PutDown))
            }
            Step::Hands => kept_way(t, mind),
            // A look of its list: at the place it was weighed at.
            Step::Look => {
                let held = kept
                    .entry
                    .filter(|e| e.step == Some(Step::Look))
                    .map(|e| e.key().at);
                super::look::chosen(t.world, t.rules, (t.id, t.here), mind, t.news, held)
                    .map(|d| Offer::of(Some(d)))
            }
            // The act for two of its list, or the one just offered: with
            // the person it was weighed with.
            Step::Embrace => {
                let piece = kept
                    .entry
                    .filter(|e| e.key().kind == SKind::Embrace)
                    .map(|e| e.piece)
                    .or(mind.embrace.offered);
                let who = piece.and_then(|p| p.who())?;
                mind.embrace.kept = piece;
                embrace(t, mind, who)
            }
            // Its night beside one of its own, of its list or just
            // offered: its walk to where it was weighed; come within the
            // fire's reach of there, nothing more to do.
            Step::Beside => {
                let to = kept
                    .entry
                    .filter(|e| e.key().kind == SKind::Beside)
                    .map(|e| e.key().at)
                    .or(mind.beside)?;
                let reach = i32::try_from(t.rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
                if within(to, t.here, reach) {
                    return None;
                }
                Some(Offer::of(decided(Intention::move_to(t.id, to), Why::Home)))
            }
            _ => None,
        },
    }
}

/// The act for two with `who`, its weighing having chosen it (the
/// appreciation's lot 4a, [`super::desire`]): within its reach, it turns
/// to that person, and waits turned to it; in its sight, it walks to
/// within its reach of it, its eye on that person as it walks
/// ([`super::eye::person_ahead`]: read again here when that person comes
/// within its reach on its way); out of its sight, to where it last saw
/// it. Come there and not seeing it, it answers nothing: news.
fn embrace(t: &mut Thought<'_>, mind: &mut Mind, who: BodyId) -> Option<Offer> {
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let sight = sight_at(world, rules, here);
    let seen = world
        .body(who)
        .filter(|b| b.condition().vitality.points() > 0 && within(b.pos(), here, sight));
    if let Some(other) = seen {
        if within(other.pos(), here, 1) {
            if other.condition().asleep {
                return None;
            }
            // Turned to it already: it waits.
            if mind.doing == Doing::Embracing(who) && t.body.turned_to() == Some(who) {
                return Some(Offer::of(None));
            }
            super::desire::left(mind, Some(who), super::soi::At::of(world, rules));
            return Some(
                Offer::of(decided(
                    Intention::Embrace {
                        body: id,
                        other: who,
                    },
                    Why::Desire,
                ))
                .doing(Doing::Embracing(who)),
            );
        }
        // Its walk goes to within its reach of that person, not onto the
        // tile it stands on: the tile beside it on its own side, where
        // one can stand and nothing is seen burning; else that person's
        // tile (24 December 2026: before, always the tile of the other,
        // and two a few tiles apart walking to each other crossed within
        // one tick, each come to the other's tile, never within reach).
        let at = other.pos();
        let beside = Pos::new(
            at.x + (here.x - at.x).signum(),
            at.y + (here.y - at.y).signum(),
        );
        let open = super::walkable(world.map(), rules, beside)
            && !world.is_trunk(beside)
            && super::fears::burning_seen(world, rules, here, beside).is_none();
        let to = if open { beside } else { at };
        return Some(
            Offer::of(decided(Intention::move_to(id, to), Why::Desire))
                .doing(Doing::ToEmbrace(who)),
        );
    }
    let last = mind
        .own
        .iter()
        .find(|c| c.who == who)
        .and_then(super::circle::Close::last_seen)?;
    if within(last.at, here, 1) {
        return None;
    }
    Some(
        Offer::of(decided(Intention::move_to(id, last.at), Why::Desire))
            .doing(Doing::ToEmbrace(who)),
    )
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

/// Where its winning list sleeps is written as tonight's idea
/// ([`trip_chosen`]): home; lying out where it stands; or, its list a
/// food looked for or gathered elsewhere with none in its sight, going on
/// and lying out there (what its search reads to look on outward).
fn bed_chosen(
    t: &mut Thought<'_>,
    mind: &mut Mind,
    (away, sleeps_home, balance): (bool, bool, i64),
    first: Option<shadow::Key>,
) {
    if !away {
        return;
    }
    let sighted = super::sees_food(t.world, t.rules, (t.id, t.here), mind, t.food);
    let elsewhere =
        first.is_some_and(|k| matches!(k.kind, SKind::Eat | SKind::Store) && k.at != t.here);
    let choice = if sleeps_home {
        TripChoice::Home
    } else if elsewhere && !sighted {
        TripChoice::On
    } else {
        TripChoice::Stay
    };
    trip_chosen(
        t.world,
        t.rules,
        (t.id, t.body, t.here),
        mind,
        (choice, balance, t.hungry, sighted),
        &mut *t.news,
    );
}

/// Whether it lives by another's voice (D69, step 3; without the count,
/// one its hearth feeds by age): it stays not out (a written piece, kept,
/// A1b).
fn lives_by_voice(t: &Thought<'_>, mind: &Mind) -> bool {
    let rules = t.rules;
    rules.needs.pooling.on()
        && super::voiced_by_other(
            t.world,
            rules,
            (t.body, mind),
            0,
            u64::from(rules.needs.pooling.fed_until_years) * 1000,
        )
}

/// Its weighing by sequences now: what it holds, its rivals and the
/// dark's price ([`shadow::weigh`]).
#[allow(
    clippy::too_many_lines,
    reason = "what it holds, its rivals, tonight's bed and the dark, read once, top to bottom"
)]
fn weigh_now(
    t: &mut Thought<'_>,
    mind: &mut Mind,
    store: bool,
    recall: Option<shadow::Recall>,
) -> Option<shadow::Weighed> {
    let (world, rules, id, body) = (t.world, t.rules, t.id, t.body);
    // A child fed by its hearth does not gather alone (D58).
    t.fed = pooling::fed_by_hearth(world, rules, t.ties, body);
    // What it holds is weighed by night as by day (the evening one
    // weighing, 17 December 2026: a need met at night is one act held to
    // its end; before, nothing was held in the dark, and a body walking to
    // drink turned home at each thought the dark weighed, and went again).
    let hold = if t.going_home || mind.carer.called || t.asleep {
        None
    } else {
        shadow::held(world, rules, t.food, body, mind, store).piece()
    };
    let recall = recall.filter(|_| !(t.going_home || mind.carer.called || t.asleep));
    let (rivals, unweighed, best_answers) = rivals(t, mind);
    // Tonight's bed (weighing step 3, 23 December 2026: the bed is the
    // last objective of its list): every list is read to each bed it could
    // sleep in and holds the better ([`shadow::Beds`]). Its bed at home is
    // one idea, held until dawn ([`super::bed::tonight`]); with no way
    // home it knows, home is no bed. Lying out is where the list ends.
    // Each night is priced by what its head believes of the place: its
    // cold by the warmth there, the company and family it would lack
    // ([`super::worth::night_ties`]), and lying out what its fears put on
    // a night out ([`weigh::night_out_risk`]), by its caution: the
    // readings the evening's plans made (`weigh::plans`), read here of
    // each list, no number added. Before, the evening's idea
    // (`trip_turn`) chose one bed for every list, outside the weighing.
    let (here, memory) = (t.here, &*t.memory);
    let home = mind.ways.home;
    let ties = &*t.ties;
    let away = !pooling::at_camp(rules, ties, here, mind);
    let home_tiles = mind.walk_home(rules, here);
    super::bed::choose_tonight(world, rules, (id, here), mind);
    let home_night = (!away || mind.home_way(world, rules, here).is_some()).then(|| {
        let (bed, warmth) = super::bed::tonight(mind);
        shadow::Night { bed, warmth }
    });
    // A child stays not out (D69, step 3: one that lives by another's
    // voice; without the count, one its hearth feeds by age): a written
    // piece, kept (A1b).
    let child = lives_by_voice(t, mind);
    let felt_warmth = world.warmth_permille(id);
    let warmth_of = |at: Pos| {
        if at == here {
            felt_warmth
        } else {
            fire::warmth_at(mind, at)
        }
    };
    let caution = weigh::caution_percent(rules, mind.will);
    let priced: std::cell::RefCell<Vec<((Pos, bool), i64)>> = std::cell::RefCell::new(Vec::new());
    let price_of = |at: Pos, out: bool| -> i64 {
        if let Some(known) = priced.borrow().iter().find(|(k, _)| *k == (at, out)) {
            return known.1;
        }
        let with = super::worth::night_here(world, rules, (id, mind), at);
        let lack = if super::worth::weighs_ties(rules) {
            i64::try_from(super::worth::night_ties(rules, mind.sociable, with)).unwrap_or(0)
        } else {
            0
        };
        // By the hours out in the night: what is left of it, as it knows
        // it ([`weigh::night_ahead`]), as the evening's plans read it.
        let risk = if out {
            let (left, whole) = weigh::night_ahead(world, mind);
            weigh::night_out_risk(world, rules, (id, body, at, home), mind, memory, Some(with))
                * i64::try_from(left * 1000 / whole.max(1)).unwrap_or(1000)
                / 1000
                * caution
                / 100
        } else {
            0
        };
        let price = (lack + risk) * 1000;
        priced.borrow_mut().push(((at, out), price));
        price
    };
    let at_camp = |at: Pos| pooling::at_camp(rules, ties, at, mind);
    let beds = shadow::Beds {
        home: home_night,
        out: !child && rules.needs.trips.is_some(),
        camp: home,
        at_camp: &at_camp,
        warmth: &warmth_of,
        price: &price_of,
    };
    // The bed its last weighing chose, for the one weighing in shadow.
    let night = match home_night {
        Some(night) if !away || !mind.sleeps_out(t.day) => night,
        _ => shadow::Night {
            bed: here,
            warmth: felt_warmth,
        },
    };
    // The price of the dark: its fears of a walk in the dark, read of the
    // walk a list makes, by the end of it farthest from its bed, wherever
    // it starts (the projection, 23 December 2026), by the unit of their
    // count, by its caution (D, 15 December 2026: one reading of beliefs,
    // [`weigh::fear_parts`]). Before, they were read once a thought of one
    // walk, home from where it stood: at its camp that walk is none, and
    // every walk into the night from there paid no fear.
    let dark_of = |end: Pos, night: shadow::Night| {
        // Learnt by its count, being lost costs it the night it would lie
        // out at that end, out of every warmth, against its night in its
        // bed: the cold of each and its fears lying there.
        let lost_price = if super::fears::on(rules) {
            let cold = weigh::night_cold_ahead(world, rules, mind);
            let risk =
                |at| weigh::night_out_risk(world, rules, (id, body, at, home), mind, memory, None);
            let in_bed = cold * i64::from(1000_u32.saturating_sub(night.warmth)) / 1000;
            (cold + risk(end) - in_bed - risk(night.bed)).max(0)
        } else {
            0
        };
        let out = weigh::walk_out_by(world, rules, (id, body, here, home), mind, end);
        let (walk, night) = weigh::fear_parts(world, rules, mind, memory, (&out, lost_price));
        let caution = weigh::caution_percent(rules, mind.will);
        (walk * caution / 100, night * caution / 100)
    };
    // The one weighing in shadow (lot 3.0).
    if mind.pesee && t.open.is_none() {
        t.open = Some(open_now(
            t,
            mind,
            (hold, &rivals, night),
            (&dark_of, away, home_tiles),
        ));
    }
    let weighed = shadow::weigh(
        world,
        rules,
        (id, body),
        mind,
        (hold, &rivals, recall),
        (&dark_of, &beds),
    );
    // Where its winning list sleeps; nothing held and nothing offered,
    // where staying sleeps.
    let (sleeps_home, balance) = if !away {
        (false, 0)
    } else if let Some(w) = &weighed {
        (w.sleeps_home, w.out_over_home)
    } else {
        shadow::stays_home(world, rules, (id, body), mind, (&dark_of, &beds))
    };
    // Its lists priced by its company (D85 amended, in shadow: a measure).
    if let Some(priced) = weighed.as_ref().and_then(|w| w.company) {
        mind.company_day.weighed(priced);
    }
    // Its bed at home is its list's last objective: its walk there goes
    // when its hour came, with no weighing ([`super::course`]).
    let bed = (away && sleeps_home)
        .then_some(home_night)
        .flatten()
        .map(|n| n.bed);
    let Some(mut weighed) = weighed else {
        // Nothing held and nothing offered yet: its thirst, felt, keeps
        // what its answer lacks on its glance, and its rise wakes the
        // thought (lot S1, 15 December 2026: before, nothing weighed left
        // no glance, and a body at its camp went most of a journée
        // without a thought while its thirst rose).
        if let Some(lack) = unweighed {
            let c = body.condition();
            mind.need_glance = shadow::Glance::lacking(
                [c.thirst.points(), c.pressing_points(&rules.needs)],
                0,
                lack,
            )
            .answered(best_answers);
        }
        bed_chosen(t, mind, (away, sleeps_home, balance), None);
        return None;
    };
    weighed.bed = bed;
    bed_chosen(
        t,
        mind,
        (away, sleeps_home, balance),
        Some(weighed.shade.first),
    );
    t.home_due = away
        && sleeps_home
        && super::worth::walk_minutes(world, rules, body, home_tiles)
            >= mind.light_umin / 1_000_000;
    if let Some(lack) = unweighed {
        weighed.unweighed(0, lack);
    }
    weighed.glance = weighed.glance.answered(best_answers);
    Some(weighed)
}

/// The one weighing in shadow at this thought (lot 3.0, [`shadow::open`]):
/// every option's course to tonight's bed, its answers after it read from
/// there; with the situation it weighs in (away, its light, its hunger
/// felt).
fn open_now(
    t: &Thought<'_>,
    mind: &Mind,
    (hold, rivals, night): (Option<Piece>, &[(i64, Rival)], shadow::Night),
    (dark_of, away, home_tiles): (&shadow::DarkOf<'_>, bool, u64),
) -> (shadow::Open, bool, u8, bool) {
    let (world, rules, id, body, here) = (t.world, t.rules, t.id, t.body, t.here);
    let home = mind.ways.home;
    let to_home = (!fire::at_home(mind, here)).then_some(home);
    let open = shadow::open(
        world,
        rules,
        (id, body),
        mind,
        (hold, rivals, to_home),
        (dark_of, night),
    );
    let tiles = if night.bed == here {
        0
    } else if night.bed == home {
        home_tiles
    } else {
        u64::try_from(far(here, night.bed).isqrt()).unwrap_or(0)
    };
    let to_bed = super::worth::walk_minutes(world, rules, body, tiles);
    let light = if t.night {
        2
    } else {
        u8::from(night.bed != here && to_bed >= mind.light_umin / 1_000_000)
    };
    let hungry = t.c.felt_hunger(&rules.needs).felt() && !t.c.full(&rules.needs);
    (open, away, light, hungry)
}

/// The bound of its best answer to each need (thirst, hunger), for its
/// glance ([`shadow::Glance::answered`]).
type Answers = [Option<i64>; 2];

/// The rivals the group's proposers offer, each the one answer its
/// proposer would give, with its bound, best first ([`shadow::bound`]).
/// Thirst: the water its act would go for, by the one reading of it
/// ([`objective::which_water`]); water looked for only when it knows
/// none. Hunger: food it would walk to, else the gathering it would go
/// to (chosen only when its bound may rank among the two best), else
/// food looked for. Where it would walk is read as its proposer reads
/// it.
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
        let b = shadow::bound((world, rules), body, mind, &piece);
        // An answer is weighed against what staying costs, its walk in the
        // weighing (the projection, 23 December 2026: before, an answer
        // whose walk cost more than it relieved was not offered); what
        // relieves nothing where it stands has nothing to weigh.
        let mut near = piece;
        near.key.at = here;
        if b > 0 || shadow::bound((world, rules), body, mind, &near) > 0 {
            out.push((b, Rival::of(step, piece)));
        }
    };
    // Its drink's bound is read at any thirst (lot S1, 15 December 2026):
    // under the line it is felt from, a drink offers nothing, and what it
    // lacks to be weighed is its glance's (before, read once thirsty).
    let drink_bound = {
        // The water its act would go for, the one reading of it
        // ([`objective::which_water`], 23 December 2026: before, the
        // nearest water it had noted or water looked for a sight away,
        // the better by its bound, while its act looked for none as long
        // as it knew one); water looked for only when it knows none.
        let piece = objective::which_water(world, rules, (id, here), mind, None)
            .at(here)
            .map_or_else(
                || Piece::looked(SKind::Drink, beyond, 0),
                |at| Piece::at(SKind::Drink, at, 0),
            );
        let b = shadow::bound((world, rules), body, mind, &piece);
        offer(&mut out, mind, Step::Thirst, piece);
        Some(b)
    };
    // « My hunger calmed » may start when its body is hungry (weighing
    // step 4, 23 December 2026, [`Condition::hungry`]). Before, any
    // appetite and any room in its stomach offered a meal, and a meal at
    // hand costs no minute: a body whose fat was not full ate at each
    // weighing, its stomach topped up all day (seed 611, 96 journées: 89 %
    // of the adults' meals begun with no pressing hunger, their stomach
    // 83 % full at the median).
    if c.hungry(&rules.needs) {
        // Its stomach full, felt, it is offered no meal where it stands;
        // its hunger still sends it to food (lot 1d follow-up).
        let room = !c.full(&rules.needs);
        let reach = |pos: Pos| (pos.x - here.x).abs() <= 1 && (pos.y - here.y).abs() <= 1;
        // The food under its hand is no rival (D83, 27 December 2026):
        // its body eats it ([`super::hand`]). Before, what it carries, its
        // heap at its hand and the food lying in its reach were three
        // meals offered here, priced by its pressing hunger.
        // The heap of its camp it would walk to is offered where its act
        // can happen, its own conditions read (the study of the reaches,
        // 15 December 2026), at the heap it would eat (18 December 2026).
        if room
            && t.home_seen.0 > 0
            && let Some(at) = pooling::hearth_meal_at(world, rules, t.ties, (body, here), mind)
            && !reach(at)
        {
            offer(
                &mut out,
                mind,
                Step::EatAtHearth,
                Piece::at(SKind::EatHearth, at, t.home_seen.0),
            );
        }
        let lying = food_to_go_for(
            world,
            rules,
            (here, sight),
            mind,
            t.going_home.then_some(t.home_seen.0),
        );
        // Going home by its choice, its hunger is heard as any need:
        // the food it would gather or look for rivals its walk home
        // (21 December 2026; before, #582 left it unoffered while it
        // walked home, and a body whose walk was refused sat hungry).
        let gathers = t.can_carry && !t.fed && !t.night;
        let looks = !t.night && !t.fed && ripe_known(mind);
        if let Some((item, pos)) = lying {
            if !t.night {
                offer(
                    &mut out,
                    mind,
                    Step::Hunger,
                    Piece::at(SKind::Eat, pos, u64::MAX).of(item),
                );
            }
        } else if gathers || looks {
            // The gathering's bound is what it lacks: weighed whole only
            // when it may rank among the two best.
            let bound = shadow::bound(
                (world, rules),
                body,
                mind,
                &Piece::at(SKind::Eat, here, u64::MAX),
            );
            let above = out.iter().filter(|(b, _)| *b >= bound).count();
            let goal = if gathers && above < 2 {
                t.what_to_gather(mind).0
            } else {
                None
            };
            let want = shadow::want_kj(rules, body, mind, false, 0);
            let burn_kj = mind.effort_j.1 / 1000;
            let piece = match goal {
                Some(Goal::Plant(target)) => {
                    t.food.kinds.get(usize::from(target.aim.kind)).map(|kind| {
                        let at = target.aim.at.tile();
                        shadow::gather(rules, mind, (kind, Some(target.gives)), (at, false, want))
                            .doubted(shadow::place_doubt(world, rules, mind, at))
                    })
                }
                Some(Goal::Place(key, stand)) => mind
                    .places
                    .get(&key)
                    .and_then(|p| p.bearing(&mind.seasons))
                    .map(|seen| {
                        shadow::gather_at(mind, seen.best_kj, (stand, false, want))
                            .doubted(shadow::place_doubt(world, rules, mind, stand))
                    }),
                // Looking for food: what it believes a search gives an
                // hour, the walk there and home counted (the search read
                // in its belief of the land, 21 December 2026:
                // [`super::search_hope`]), as a gathering where it stands,
                // the burn of the gathering given back as the evening's
                // weighing does, since the shadow's hours spend it. A
                // search it believes gives less than it burns is weighed
                // too, against what staying costs (the projection, 23
                // December 2026: before, offered only with a net hope
                // above zero, and a hungry body in a lean land was offered
                // nothing); none where it believes it gives nothing at all.
                // Before (#582), a whole meal at even odds, found at once a
                // sight ahead.
                None => looks
                    .then(|| super::search_hope(world, rules, (id, here), mind, t.seed))
                    .map(|hope| hope.saturating_add(i64::try_from(burn_kj).unwrap_or(0)))
                    .filter(|&rate| rate > 0)
                    .map(|rate| {
                        let rate = u64::try_from(rate).unwrap_or(0);
                        shadow::gather_at(mind, rate, (here, false, want))
                    }),
            };
            if let Some(piece) = piece {
                offer(&mut out, mind, Step::Hunger, piece);
            }
        }
    }
    // A gathering for later, offered as its hunger's is (the far moment's
    // lot, 25 December 2026): holding a far moment, what it would gather
    // is weighed against staying, for what tonight still asks of it and
    // what its far moments give the rest ([`shadow::bound`],
    // [`super::far`]); it can lose. Before, no gathering for later was
    // ever offered to the weighing: the rank's own step alone set one
    // off, up to what tonight asks (`gather_store`).
    //
    // Holding a moment (28 December 2026, the journées to come): a
    // journée to come is a moment as a far moment is, so every head that
    // eats and knows of a thing that keeps holds some, and this
    // gathering and the laying below are rivals in its weighing. Before,
    // only a head holding a far moment was offered them.
    let later = !t.fed
        && !t.night
        && !t.going_home
        && !t.held_home
        && super::carry::holds(rules, mind)
        && !mind.far.is_empty();
    // What its arms take from where they are now, a plant in sight or a
    // place remembered alike (25 December 2026).
    let for_later = |t: &mut Thought<'_>, mind: &mut Mind| match t.what_to_gather(mind).0 {
        Some(Goal::Plant(target)) => t.food.kinds.get(usize::from(target.aim.kind)).map(|kind| {
            let at = target.aim.at.tile();
            let keeps = shadow::keeps_of(rules, mind, kind, Some(target.gives));
            let want = shadow::want_kj(rules, body, mind, true, keeps);
            shadow::gather(rules, mind, (kind, Some(target.gives)), (at, true, want))
                .doubted(shadow::place_doubt(world, rules, mind, at))
        }),
        Some(Goal::Place(key, stand)) => mind
            .places
            .get(&key)
            .and_then(|p| p.bearing(&mind.seasons))
            .map(|seen| {
                let kind = t.food.kinds.get(usize::from(seen.kind));
                let keeps = kind.map_or(0, |kind| shadow::keeps_of(rules, mind, kind, None));
                let want = shadow::want_kj(rules, body, mind, true, keeps);
                shadow::gather_at(mind, seen.best_kj, (stand, true, want))
                    .in_arms(
                        kind.map_or(0, |kind| shadow::kg_kj_of(rules, kind, None)),
                        mind,
                    )
                    .doubted(shadow::place_doubt(world, rules, mind, stand))
                    .keeping(keeps)
            }),
        None => None,
    };
    if later
        && t.can_carry
        && let Some(piece) = for_later(t, mind)
    {
        let before = out.len();
        offer(&mut out, mind, Step::GatherStore, piece);
        mind.far_weighed[1] += u32::from(out.len() > before);
    }
    // Laying where it sleeps what it carries, weighed as any act (25
    // December 2026): the walk there paid by the weighing, worth what
    // its far moments give what is laid ([`shadow::bound`],
    // [`super::far`]) and what its arms, free, make possible next: the
    // gathering for later they would then take, weighed after it in the
    // same list. It can lose. Before, only the rank's own step laid,
    // back at its camp, and kept in its arms what tonight asks
    // ([`pooling::put_down`]).
    if carried > 0 && !t.fed && super::carry::holds(rules, mind) && !mind.far.is_empty() {
        let lay = Piece::at(SKind::Lay, mind.ways.home, 0);
        // Its arms as they would be, the food in them laid.
        let movement = &rules.movement;
        let free = body
            .arms_g(movement)
            .min(body.capacity_g(movement).saturating_sub(body.load_g()) + body.arms_food_g());
        let now = std::mem::replace(&mut mind.room_g, free);
        let then = if later && free > 0 {
            for_later(t, mind)
        } else {
            None
        };
        mind.room_g = now;
        let bound = |piece: &Piece| shadow::bound((world, rules), body, mind, piece);
        let b = bound(&lay) + then.map_or(0, |p| bound(&p).max(0));
        if b > 0 {
            out.push((
                b,
                Rival {
                    step: Step::PutDown,
                    piece: lay,
                    then: then.map(|p| (Step::GatherStore, p)),
                },
            ));
        }
    }
    // The next act of a way of doing it keeps, priced by its count (lot 1
    // of « apprendre », 16 December 2026): weighed as any other act.
    let now = (!t.night && !t.going_home && !t.held_home && !mind.counts.held.is_empty())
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
            let b = shadow::bound((world, rules), body, mind, &piece);
            if b > 0 && best.is_none_or(|(bb, _, _)| b > bb) {
                best = Some((b, at, worth));
            }
        }
        if let Some((_, at, worth)) = best {
            mind.far_looks.offered = Some((at, worth));
            offer(&mut out, mind, Step::Look, Piece::way(at, minutes, worth));
        }
    }
    // The act for two, if a person wakes its body's desire (the
    // appreciation's lot 4a, [`super::desire`]): weighed as any act, the
    // walk to the person paid by the weighing.
    super::desire::settle(mind, super::soi::At::of(world, rules));
    super::desire::look(world, rules, here, mind);
    mind.embrace.offered = None;
    if let Some((b, rival)) = super::desire::offer(world, rules, (id, body, here), mind) {
        mind.embrace.offered = Some(rival.piece);
        out.push((b, rival));
    }
    // Its night beside one of its own (D79 amended, 29 December 2026, the
    // appreciation's lot 5: the lack of what is expected is read by a
    // choice): a list that ends where it believes one of its notebook
    // sleeps, offered as any list. Any one of its notebook, by its own
    // memory of where that one lives ([`Mind::lives_at`]: a place it
    // doubts gives none); nothing names who. Its bound is what its night
    // there would lack it less than its night at home, as the night's
    // price reads both ([`super::worth::night_here`]); the walk, the
    // dark, the night out and what that night lacks of those it leaves
    // are the weighing's, as for every list. One who may not lie out is
    // offered none (a child that lives by another's voice, D69: the
    // written piece kept).
    mind.beside = None;
    if super::worth::weighs_ties(rules) && rules.needs.trips.is_some() && !lives_by_voice(t, mind) {
        let today = super::today_u32(world);
        let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
        let ties = &*t.ties;
        let mut places: Vec<Pos> = Vec::new();
        for c in mind.own.iter().filter(|c| c.who != id) {
            let Some(at) = mind.lives_at(c.who, today) else {
                continue;
            };
            if within(at, here, reach)
                || pooling::at_camp(rules, ties, at, mind)
                || places.iter().any(|&p| within(p, at, reach))
            {
                continue;
            }
            places.push(at);
        }
        if !places.is_empty() {
            let lack = |at: Pos| {
                let night = super::worth::night_here(world, rules, (id, mind), at);
                i64::try_from(super::worth::night_ties(rules, mind.sociable, night)).unwrap_or(0)
            };
            let home = lack(mind.ways.home);
            let mut best: Option<(i64, Piece)> = None;
            for at in places {
                let piece = Piece::beside(at, home - lack(at));
                let b = shadow::bound((world, rules), body, mind, &piece);
                if b > 0 && best.is_none_or(|(bb, _)| b > bb) {
                    best = Some((b, piece));
                }
            }
            if let Some((b, piece)) = best {
                mind.beside = Some(piece.key.at);
                out.push((b, Rival::of(Step::Beside, piece)));
            }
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
    thirst_at(t, mind, None)
}

/// Thirst, `held` the place of the drink it holds (an objective of its
/// list, the walk it is on): walked to at its own place, as weighed.
#[allow(
    clippy::unnecessary_wraps,
    reason = "a proposer's shape: every proposer may offer nothing"
)]
fn thirst_at(t: &mut Thought<'_>, mind: &mut Mind, held: Option<Pos>) -> Option<Offer> {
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
            (seed, comings, held),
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

/// A young one of its hearth seen hungry near it: it feeds it (D58, the
/// audit of wakes, step 5).
fn feed_young(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let decision = pooling::feed_young(t.world, t.rules, t.ties, (t.id, t.body, t.here), mind)?;
    let said = match (&decision.intention, mind.doing) {
        (Intention::Feed { young, .. }, _) => Said::For(Means::FeedYoung, Some(*young)),
        (_, Doing::ToFeed(young)) => Said::For(Means::ToFeedYoung, Some(young)),
        _ => Said::Means(Means::ToFeedYoung),
    };
    Some(Offer::of(Some(decision)).said(said))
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
        && (night
            || mind.doing == Doing::Home
            || laying
            || pooling::store_short(world, rules, t.ties, (id, body), mind))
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

/// A young child keeps to its carer it sees, or looks for her where it
/// last saw her (O16, amended 1 December 2026).
fn keep_to_carer(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let in_camp = pooling::camp_reach(t.rules, t.ties, mind);
    match carer::turn(
        t.world,
        t.rules,
        (t.id, t.body, t.here, t.camp),
        &in_camp,
        mind,
        t.fed,
        t.news,
    ) {
        Turn::Decide(decision) => Some(Offer::of(decision)),
        Turn::Go | Turn::Home => None,
    }
}

/// Hungry: food in its hand's reach, food it goes for, or a gathering;
/// by night only what its hand reaches, the walk weighed against the light.
fn hunger(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, night, seed) = (t.world, t.rules, t.id, t.here, t.night, t.seed);
    let (fed, going_home) = (t.fed, t.going_home);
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
    // The food under its hand is not asked here (D83, 27 December 2026):
    // its body eats it ([`super::hand`]). Before, in its reach, this step
    // ate it. Held, come to the food it walked to, its walk is done: no
    // other food is gone for with no weighing ([`weighed`]).
    if mind.holding
        && let Doing::ToEat(_, pos) = mind.doing
        && super::within(here, pos, 1)
    {
        mind.doing = Doing::Nothing;
        return None;
    }
    // Its body says enough: the walk to food it held is done, and no
    // other food is walked to (the mending of D83: « my hunger calmed »
    // is filled when its body is sated, weighing step 4; since its hand
    // eats, nothing read it here, and one sated, the food at its hand
    // no longer gone for, walked to the next food and back, seed 829: 25
    // walks in 72 ticks after one meal).
    let c = t.body.condition();
    if matches!(mind.doing, Doing::ToEat(..))
        && !c.hungry(&rules.needs)
        && !(mind.at_meal && c.can_eat(&rules.needs))
    {
        mind.doing = Doing::Nothing;
        return None;
    }
    let nearest = food_to_go_for(
        world,
        rules,
        (here, sight),
        mind,
        going_home.then_some(t.home_seen.0),
    );
    if let Some((item, pos)) = nearest {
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
    // weighing (`weigh::plans`, « stay and gather »), never a step of the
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
        Turn::Go | Turn::Home => None,
    }
}

/// Its problems and its hands.
fn hands(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, seed) = (t.world, t.rules, t.id, t.here, t.seed);
    // A calm thought its hands reach is a free moment for its things to
    // think about (D50, amended 26 November 2026): read only when not
    // empty.
    if !t.night && !t.going_home && !mind.problems.is_empty() {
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
    // Its store counts what is laid at home (D58, amended 25 November
    // 2026, then 18 December 2026): what it carries and what it laid,
    // read where it is seen (amended 21 December 2026,
    // [`pooling::seen_laid_kj`]): out of sight of its camp, what it
    // carries alone.
    // What tonight asks, by what it believes and saw eaten (weighing step
    // 6, 24 December 2026; before, the written reserve, O11).
    store::refresh_store(world, rules, id, mind);
    // Knowing nothing yet of what it eats in a journée (no start kit, no
    // journée lived), it has nothing to count by: it gathers what its
    // arms hold; without the act « carry home and lay », nothing for a
    // reserve (the store found, 21 December 2026). What it will eat comes
    // first, its reserve on top: its hunger sends it out, reserve or not
    // (21 December 2026, [`store::to_gather`]).
    let store = store::to_gather(rules, t.body, mind);
    let carried = carried_believed(world, rules, id, mind);
    t.full = !t.can_carry
        || carried >= store
        || carried + pooling::seen_laid_kj(world, rules, here, mind) >= store;
    // At home by day, its fire in embers: a branch laid on it is weighed
    // with its hands' deeds, before it sets off (block 2, lot L3; by night,
    // at its lying down, [`lie_down`]).
    let home = fire::at_home(mind, here);
    if home
        && !t.night
        && let Some(decision) = fire::tend(world, rules, (id, here, t.camp, seed), mind, t.news)
    {
        return Some(Offer::of(decision));
    }
    // A gesture's time is gathering not done (O40, 4 December 2026): its
    // store not met, it draws none.
    mind.handwork.owes = !t.full;
    if !t.night
        && !t.going_home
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
    let (fed, going_home, held_home) = (t.fed, t.going_home, t.held_home);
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

/// Gathering for its store: the act « carry home and lay » done at its
/// occasion, while it holds it (the store found, 21 December 2026;
/// [`super::carry`]): without it, it wants no reserve and nothing here
/// sends it out. How much: what tonight asks ([`store::refresh_store`],
/// weighing step 6; before, the written reserve, D58).
fn gather_store(t: &mut Thought<'_>, mind: &mut Mind, won: bool) -> Option<Offer> {
    // Its weighing chose it (the far moment's lot, 25 December 2026,
    // [`rivals`]): it goes, its arms not full. A walk to gather its
    // weighing chose and still holds goes on past what tonight asks.
    //
    // PROVISIONAL, named, to be replaced: reached by the rank with what
    // tonight asks not met, it still sets off with no weighing, as
    // before. Removed in a round of this lot (every setting off the
    // weighing's), the gatherings of spring and summer fell by 40 %: the
    // weighing reads a gathering under a megajoule an hour at a place it
    // never gathered at as worth less than staying, hunger at its top
    // or not, and only this step sent them. It goes when the weighing
    // prices a slow gathering as a body lives it.
    let held = matches!(mind.doing, Doing::ToGather(_))
        && matches!(
            mind.slot.active().map(|o| o.means),
            Some(Means::GatherStore)
        );
    let goes = if won {
        t.can_carry
    } else {
        t.gathers || (held && t.can_carry && !t.night && !t.fed && !t.going_home && !t.group_home)
    };
    let gather = if goes {
        match t.what_to_gather(mind) {
            // A place it knew when it chose home: no news.
            (Some(Goal::Place(..)), _) if t.held_home => {
                mind.set_off = None;
                (None, false)
            }
            chosen => chosen,
        }
    } else {
        (None, false)
    };
    let (Some(goal), _) = gather else {
        return None;
    };
    // Whose gathering it is: its weighing's, or still the one its
    // weighing chose and holds; otherwise the order's.
    mind.store_won = won || (held && mind.store_won);
    let (world, rules, id, here) = (t.world, t.rules, t.id, t.here);
    let decision = go_for(
        world,
        rules,
        (id, here),
        mind,
        goal,
        (Why::Gather, &mut *t.news),
    );
    let decision = follow_or_wait(world, rules, t.groups, id, mind, decision, t.now);
    Some(Offer::of(decision).says(Means::GatherStore))
}

/// It stays where it stands: by day, its store not met, it stops and
/// moves on; stopped where it stands.
fn stop_here(t: &Thought<'_>) -> Option<Decision> {
    if t.body.is_walking() || t.body.is_pausing() {
        // Walking (home, or to a place gone): it stops where it is.
        return Some(decided(Intention::move_to(t.id, t.here), Why::Gather));
    }
    None
}

/// Nothing worth a step, or out by its choice: it stays.
fn nothing_worth(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (world, rules, id, here, night) = (t.world, t.rules, t.id, t.here, t.night);
    let home = fire::at_home(mind, here);
    // Nothing worth a step by day, its store not met (O3, amended 2
    // December 2026: before, it walked home, the order "nothing to do,
    // home"): it goes home only when home brings it something it weighs.
    // A walk home it set off on for its reason goes on.
    if t.gathers
        && !t.full
        && !home
        && mind.doing != Doing::Home
        && !nothing_home(world, rules, id, mind)
    {
        return Some(
            Offer::of(stop_here(t))
                .doing(Doing::Nothing)
                .say(Means::Idle),
        );
    }
    // Tonight's idea out by day (the evening one weighing, 17 December
    // 2026: the idea weighed at each thought, [`trip_chosen`]; before, the
    // choice made once at its hour held it here until the night), it does
    // not walk home: going on, it looks farther; staying, or with nothing
    // to go on to, it stays where it stands. What it holds and its needs
    // are weighed before ([`weighed`]); a goal or its search for its kin
    // leads its walk, the idea saying only where it lies.
    if !night
        && !home
        && matches!(t.out_today, Some(TripChoice::Stay | TripChoice::On))
        && mind.goal.is_none()
        && !search::walking(mind)
    {
        if t.out_today == Some(TripChoice::On) && !t.full {
            if mind.doing == Doing::Exploring(Why::Explore) && !mind.stopped {
                return Some(Offer::of(None));
            }
            let comings = mind.seasons.comings;
            if let Some(decision) = go_looking(
                world,
                rules,
                id,
                here,
                mind,
                (t.seed, comings),
                Why::Explore,
            ) {
                return Some(Offer::of(Some(decision)).say(Means::TripOn));
            }
        }
        return Some(
            Offer::of(stop_here(t))
                .doing(Doing::Nothing)
                .say(Means::StayOut),
        );
    }
    None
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

/// At home, or lying out by night where it stands.
fn lie_down(t: &mut Thought<'_>, mind: &mut Mind) -> Option<Offer> {
    let (here, camp) = (t.here, t.camp);
    // At home for the night: its home's reach or its camp bed's (D70
    // amended 15 December 2026).
    let home = fire::at_home(mind, here);
    // In the dark, it lies down where it stands when tonight's idea sleeps
    // out ([`trip_chosen`], the evening one weighing, 17 December 2026:
    // before, « on a trip », having slept out the night before, laid it
    // down even when it had chosen home tonight). No walk of no choice
    // around home (J5); its way « sleep out » (D50), a goal held or a
    // search stopped by the night lay it down by the idea alone (J4).
    let lies_out = mind.sleeps_out(t.day);
    // At home, a branch laid on its fire is weighed against bearing it
    // (block 2, lot L3): by night lying down or woken, or idle by day.
    if home
        && let Some(decision) =
            fire::tend(t.world, t.rules, (t.id, here, camp, t.seed), mind, t.news)
    {
        return Some(Offer::of(decision));
    }
    if home || (t.night && lies_out) {
        return Some(sleep_or_idle(t, Offer::of(None).doing(Doing::Nothing)));
    }
    None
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
        // On its way by day, a branch it sees is weighed for its fire: on
        // its path, nearly no walk (block 2, B3).
        if !night
            && let Some(decision) = fire::gather(world, rules, (id, here, camp, seed), mind, t.news)
        {
            return Some(Offer::of(decision));
        }
        // And what its hands' ways lack (the start kit, 20 December 2026).
        if !night
            && let Some(decision) = handwork::seek(world, rules, (id, here, camp), mind, t.news)
        {
            return Some(Offer::of(decision));
        }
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
        // Stopped in the dark, nothing barring it: the dark stopped it at
        // the edge of what it sees. Tonight's idea, weighed at this thought
        // ([`trip_chosen`], the evening one weighing, 17 December 2026: before,
        // weighed again here, `lies_rather`) says whether it lies down here
        // till the light, by its choice, not lost: it still knows where it
        // goes.
        if next.is_some()
            && mind.blocked.is_none()
            && here != camp
            && too_dark(world, rules, here)
            && mind.sleeps_out(today(world))
        {
            return Some(sleep_here(t, Offer::of(None).doing(Doing::Nothing)));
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
    // In the dark, tonight's idea out (the evening one weighing, 17
    // December 2026, [`trip_chosen`]: before, `dark_turn` weighed again
    // here), it lies where it stands.
    if night && !t.c.asleep && mind.sleeps_out(today(world)) {
        return Some(
            Offer::of(decided(Intention::Sleep { body: id }, Why::Night))
                .doing(Doing::Nothing)
                .say(Means::Sleep),
        );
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
    // Setting off home, wood for its fire is weighed: a branch at hand, or
    // a place it remembers wood at, by the walk's detour (block 2, B3).
    if let Some(decision) = fire::gather(world, rules, (id, here, camp, t.seed), mind, t.news) {
        return Some(Offer::of(decision));
    }
    // And what its hands' ways lack: at hand, or by the detour to where it
    // remembers one (the start kit, 20 December 2026).
    if let Some(decision) = handwork::seek(world, rules, (id, here, camp), mind, t.news) {
        return Some(Offer::of(decision));
    }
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
    if mind.doing != Doing::Home {
        // Its company's level as it sets off, what its home would answer
        // of it and what the walk costs (D85, in shadow: a measure).
        super::company_day::set_off(world, rules, (t.body, mind), (camp, t.night));
    }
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
