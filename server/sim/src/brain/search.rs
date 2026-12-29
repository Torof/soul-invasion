//! The search for an absent kin (D56, amended 27 November 2026; the
//! project lead: "people notice that someone is absent from the fire,
//! and go and search the last place they knew her to be"). Measured on a
//! long run: five infants died of thirst where their mother had died far
//! from the camp, nobody knowing.
//!
//! **No telepathy.** A mind keeps, of each close one (spouse, parent,
//! child) it sat with at a fire, where and when it last saw it and the
//! place it said there it was going to ([`KinSeen`]). At the dawn's fire
//! a close one out longer than it is known to stay out is noticed absent
//! (O53, 4 December 2026: before, not before `search.after_nights` nights);
//! each kin present, grown, weighs its care against its hunger, the most
//! moved first, and goes to the place it said it was going to, or else to
//! the last place it saw it; one who sees others go weighs its going the
//! less (before, one kin went, the spouse first, then a parent, a child). Never to where it is: the
//! searcher reads the world only within its own sight, as it walks.
//!
//! What it may see there: the absent alive (nothing more for now), its
//! body dead, or nothing. By a body dead it looks for an infant lying
//! alone, takes it up ([`Intention::Carry`]) and carries it home; a
//! woman nurses it from then on by the world's own rule (a carrier with
//! milk), a man gives it at the camp to a grown woman. One search an
//! absence: the absence ends when the two sit at a fire again. Anyone
//! grown who sees an infant lying alone does the same (amended 1 December
//! 2026: the world no longer gives an orphan to the nearest woman).
//!
//! Who is not missed (the same day, after the first run read): a close
//! one out no longer than it is known to stay out, one seen from the
//! fire, one known to live at another hearth. What a searcher found is
//! told at its next fire, and the kin who hear it take it. Noticed by
//! children alone, the fire hears it: a grown kin who knows says why it
//! does not worry, else each grown one answers by its own care for the
//! young and the first to stand up goes; the others see it go. A grown
//! kin who missed it too but stays for its own reason stops nobody.
//!
//! Nothing here without the content's `search` section.

use std::collections::BTreeMap;
use std::time::Instant;

use super::{
    Brains, Decision, Doing, GroupEnd, HOME_TILES, Mind, News, TripChoice, Turn, Why, far,
    place_centre, place_side, plan_done, sight_at, today, today_u32, within,
};
use crate::content::Content;
use crate::map::Pos;
use crate::{Body, BodyId, Event, Intention, World};

/// What a close one is to the mind that remembers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tie {
    /// Its spouse.
    Spouse,
    /// Its child.
    Child,
    /// Its mother or father.
    Parent,
}

/// Where and when a mind last saw a close one, and what that one said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct KinSeen {
    /// What it is to the mind.
    tie: Tie,
    /// The day it was last seen.
    day: u32,
    /// Where it stood then.
    at: Pos,
    /// The place it said at that day's fire it was going to.
    going: Option<Pos>,
    /// Its absence needs no search: one was made, or it said it goes to
    /// live elsewhere. Until the two sit at a fire again.
    settled: bool,
    /// The last day the two sat at a fire together.
    fire_day: u32,
    /// The fire they sat at that day: the fire of the campement where it
    /// slept then (a dawn's circle, D64).
    fire: Pos,
    /// The longest it is known to have stayed away from the fire and
    /// come back, in nights, and the day it came back from it.
    usual: u32,
    usual_day: u32,
    /// Where it is known to live, when not at the mind's own hearth,
    /// and the day that was learnt: said at a shared fire, said when
    /// found, or told by who found it.
    lives: Option<(Pos, u32)>,
    /// Its not being missed was told to the measure, this absence.
    quiet: bool,
    /// The most nights it was missed at a dawn's fire the mind sat at,
    /// this absence (7 December 2026): an absence lived, 0 none.
    out: u32,
}

/// What a searcher found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// Alive; and where it lives, when at another hearth.
    Alive {
        /// Its home, when not the finder's.
        lives: Option<Pos>,
    },
    /// Its body, or its infant lying alone.
    Dead,
}

/// What a searcher found, to tell at its next fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Finding {
    who: BodyId,
    at: Pos,
    day: u32,
    what: Found,
}

/// Why a close one away from the fire is not missed: a measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quiet {
    /// Out no longer than it is known to stay out.
    Usual,
    /// Known to live at another hearth.
    LivesElsewhere,
    /// Seen from the fire: at the camp.
    SeenAtCamp,
}

/// What a searcher saw of the one it looks for, within its own sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sight {
    /// Alive, there; and the home it says when met.
    Alive(Pos, Pos),
    /// Its body dead, lying there.
    Dead,
}

/// How far a search is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Walking to the place.
    Going,
    /// Walking to an infant seen lying alone.
    Fetching(BodyId),
    /// It asked to take the infant up.
    Taking(BodyId),
    /// Carrying the infant home.
    Home(BodyId),
    /// Giving the infant to a woman it sees nursing; whether it asked yet.
    Giving(BodyId, BodyId, bool),
    /// Taking the infant to a woman it knows nursing, at the fire she
    /// lives by (9 December 2026); there it waits for her.
    ToNurse(BodyId, BodyId, Pos),
}

/// A search under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Search {
    /// Whom it looks for.
    who: BodyId,
    /// The place it goes to: said, or last seen.
    to: Pos,
    stage: Stage,
    /// What it saw of the absent on its way ([`Brains::watch_searches`]).
    seen: Option<Sight>,
}

/// Why the first kin to notice an absence did not go: a measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stayed {
    /// The last place it knew the absent at is the camp itself.
    Camp,
    /// Under the content's `search.from_years`.
    Young,
    /// Already on a search.
    Searching,
    /// It holds a goal.
    Goal,
    /// Its day is a move to a new home.
    Moving,
    /// Noticed by children alone: a grown kin at the fire did not miss
    /// the absent, and said why.
    AdultKnows,
    /// Noticed by children alone: no grown one at the fire answered them,
    /// each by its own care for the young.
    NoneAnswered,
    /// No kin was moved enough: each one's care for the absent, shared
    /// with those it saw set off, was no more than its hunger (O53).
    Unmoved,
}

/// A step of a search, told as [`News::Search`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchStep {
    /// The absence was noticed at the fire (told once an absence, by the
    /// first kin by rank).
    Noticed {
        /// What the absent is to the one who noticed.
        tie: Tie,
        /// The nights since it last saw the absent.
        nights: u32,
        /// Whether the absent had said where it was going.
        said: bool,
        /// How many kin at this fire noticed the same absent.
        kin: u32,
        /// With nobody gone: why the first kin did not go.
        stayed: Option<Stayed>,
    },
    /// It set off to the place said or last seen, this far, in tiles.
    Begun {
        /// The straight distance.
        tiles: u32,
        /// What the absent is to the searcher.
        tie: Tie,
        /// The nights since it last saw the absent.
        nights: u32,
        /// Whether it goes to a place the absent said (else: last seen).
        said: bool,
        /// The place it goes to.
        to: Pos,
        /// The child who told the fire, when the searcher is no kin of
        /// the absent's.
        child: Option<BodyId>,
    },
    /// A close one away from the fire was not missed (told once an
    /// absence).
    Unnoticed {
        /// Why.
        cause: Quiet,
        /// What the absent is to that kin.
        tie: Tie,
        /// The nights since it last saw the absent.
        nights: u32,
    },
    /// It heard at the fire what a searcher found of its close one.
    Heard {
        /// Found dead (else alive).
        dead: bool,
        /// Who told.
        from: BodyId,
    },
    /// It saw the absent alive.
    FoundAlive,
    /// It saw the absent's body (amended 2 December 2026, B19: not its
    /// infant lying alone).
    FoundDead,
    /// It stood at the place and saw nothing of it (`reached`), or was
    /// stopped short of the place.
    NotFound {
        /// Whether it stood at the place.
        reached: bool,
    },
    /// It took up an infant lying alone.
    InfantTaken {
        /// The infant.
        infant: BodyId,
    },
    /// It came home carrying the infant.
    InfantHome {
        /// The infant.
        infant: BodyId,
    },
    /// At the camp it gave the infant to a woman.
    InfantGiven {
        /// The infant.
        infant: BodyId,
        /// The woman.
        to: BodyId,
    },
    /// Not on a search, it saw an infant lying alone and goes to take it
    /// up (amended 1 December 2026), `after` ticks since it was left.
    InfantSeen {
        /// The infant.
        infant: BodyId,
        /// The ticks since it was left lying.
        after: u64,
    },
    /// Lost long, it believes the absent dead by what it learnt (7
    /// December 2026): it mourns it, the cause unknown.
    AssumedDead {
        /// What the absent was to it.
        tie: Tie,
        /// The nights since it last saw it.
        nights: u32,
        /// Its spouse: its link is undone.
        widowed: bool,
    },
    /// One it believed dead sat at its fire again, alive.
    CameBack {
        /// The nights since it last saw it before.
        nights: u32,
    },
    /// It told at the fire an absence it lived the end of.
    Tale {
        /// Died away (else came back).
        dead: bool,
        /// The nights it was out.
        nights: u32,
        /// How many heard it and counted it.
        heard: u32,
    },
}

fn alive(body: &Body) -> bool {
    body.condition().vitality.points() > 0
}

fn near(a: Pos, b: Pos) -> bool {
    within(a, b, 1)
}

fn tiles(a: Pos, b: Pos) -> u32 {
    u32::try_from(far(a, b).isqrt()).unwrap_or(u32::MAX)
}

/// The infant alive lying alone nearest `here` within `sight`.
fn lone_infant(world: &World, rules: &Content, here: Pos, sight: i32) -> Option<BodyId> {
    world
        .bodies()
        .iter()
        .filter(|b| {
            b.carried_by().is_none()
                && alive(b)
                && world.is_infant(b, rules)
                && within(b.pos(), here, sight)
        })
        .min_by_key(|b| (far(b.pos(), here), b.id()))
        .map(Body::id)
}

/// The woman seen nursing within `sight` of `here`, an infant at her
/// breast, to give an infant to: the nearest (O21, 4 December 2026: only
/// a woman who nurses has milk; before, any grown woman, one carrying
/// none first). Amended 9 December 2026: wherever it sees her, no longer
/// within 6 m of the camp only; and nursing, an infant suckling at her
/// breast, no longer any one carrying an infant (a man too, or a woman
/// without milk).
fn nurse_seen(
    world: &World,
    rules: &Content,
    me: BodyId,
    (here, sight): (Pos, i32),
) -> Option<BodyId> {
    world
        .bodies()
        .iter()
        .filter(|b| {
            b.id() != me
                && alive(b)
                && b.carried_by().is_none()
                && within(b.pos(), here, sight)
                && nursing(world, rules, b)
        })
        .min_by_key(|b| (far(b.pos(), here), b.id()))
        .map(Body::id)
}

/// Whether `woman` nurses, as one sees her: an infant at her breast,
/// suckling (she carries one, and has milk, O21).
fn nursing(world: &World, rules: &Content, woman: &Body) -> bool {
    world.has_milk(woman, rules)
        && world
            .bodies()
            .iter()
            .any(|i| i.carried_by() == Some(woman.id()))
}

/// How much `p`, with `mind`, is moved for `who` (O53, O54: D61's frame),
/// in hundredths of a day of need: by the law of attachment for its own
/// child ([`own_child_moved`]); else its care for the young, raised by
/// `pooling.own_care_percent` for one of its close ones, at most whole.
fn care_for(world: &World, rules: &Content, mind: &Mind, who: BodyId) -> u64 {
    own_child_moved(world, rules, mind, who).unwrap_or_else(|| {
        let care = u64::from(mind.care);
        if mind.kin.contains_key(&who) {
            (care * u64::from(rules.needs.pooling.own_care_percent) / 100).min(100)
        } else {
            care
        }
    })
}

impl Brains {
    /// The dead of this tick: each one's corpse, known as its own by who
    /// sees it lying.
    ///
    /// Recorded with or without the search: a kin learns a death by
    /// seeing the body lying (D59, amended 29 November 2026).
    pub(super) fn search_events(&mut self, events: &[Event], _rules: &Content) {
        let started = Instant::now();
        for event in events {
            if let Event::BodyDied { body, corpse, .. } = event {
                self.corpses.insert(*body, *corpse);
                // A group's caller dead: its corpse lies where its members
                // may see it (amended 30 November 2026).
                if let Some(g) = self.groups.get_mut(body) {
                    g.corpse = Some(*corpse);
                }
            }
        }
        self.search_nanos += elapsed_nanos(started);
    }

    /// The spouses who have not learnt a death yet, noted from `events`,
    /// and those who learn it now ([`Brains::widow_known`]).
    pub(super) fn widows(&mut self, events: &[Event], world: &World, rules: &Content) {
        self.widow_events(events, world);
        self.widow_known(world, rules);
    }

    /// A body died: each living spouse of it, with a mind, has not learnt
    /// it yet (D49, amended 1 December 2026: no telepathy).
    pub(super) fn widow_events(&mut self, events: &[Event], world: &World) {
        let now = world.tick().0;
        for event in events {
            if let Event::BodyDied { body: dead, .. } = event {
                for b in world.bodies() {
                    if b.spouse() == Some(*dead) && self.minds.contains_key(&b.id()) {
                        self.unwidowed.push((b.id(), *dead, now));
                    }
                }
            }
        }
    }

    /// Each spouse who has not learnt a death yet learns it now if it was
    /// told it at the fire by one who found the body (the search's
    /// findings, [`Brains::told_dead`]), or if it sees the body lying
    /// within its sight, awake (D49, amended 1 December 2026: before, every
    /// spouse was widowed at the death, wherever it stood). The world then
    /// widows it ([`Brains::take_widowed`]). One whose couple the world
    /// parted meanwhile, after as long an absence as parts a couple, has
    /// nothing left to learn.
    pub(super) fn widow_known(&mut self, world: &World, rules: &Content) {
        if self.unwidowed.is_empty() {
            return;
        }
        let now = world.tick().0;
        for (id, dead, died) in std::mem::take(&mut self.unwidowed) {
            let Some(me) = world.body(id) else {
                continue;
            };
            if me.spouse() != Some(dead) {
                continue;
            }
            let told = self.told_dead.contains(&(id, dead));
            let seen = !me.condition().asleep
                && self
                    .corpses
                    .get(&dead)
                    .and_then(|c| world.lying_dead(dead, *c))
                    .is_some_and(|pos| within(pos, me.pos(), sight_at(world, rules, me.pos())));
            if !(told || seen) {
                self.unwidowed.push((id, dead, died));
                continue;
            }
            self.learnt_close_dead(world, id, dead);
            self.widowed.push(id);
            self.news.push(News::Widowed {
                body: id,
                dead,
                told,
                after: now.saturating_sub(died),
                at: now,
            });
        }
    }

    /// Who sees an infant lying alone, awake, grown (the content's
    /// `search.from_years`), not on a search, goes and takes it up, then
    /// carries it home and gives it to a woman if it shows no milk: the
    /// search's own fetching (D47, D49, D56, amended 1 December 2026: no
    /// telepathy; before, the world gave an orphan at once to the nearest
    /// woman, who saw nothing and did nothing). One who sees another
    /// already going for it, within its sight, leaves it to that one. An
    /// infant nobody sees lies there; a search may still find it.
    pub(super) fn watch_lone_infants(&mut self, world: &World, rules: &Content) {
        let Some(search) = rules.needs.search.as_ref() else {
            return;
        };
        let now = world.tick().0;
        let lone: Vec<(BodyId, Pos, Option<BodyId>)> = world
            .bodies()
            .iter()
            .filter(|b| b.carried_by().is_none() && alive(b) && world.is_infant(b, rules))
            .map(|b| (b.id(), b.pos(), b.mother()))
            .collect();
        self.left_lying
            .retain(|id, _| lone.iter().any(|&(infant, ..)| infant == *id));
        if lone.is_empty() {
            return;
        }
        let grown = u64::from(search.from_years) * 1000;
        let day = today_u32(world);
        for (infant, at, mother) in lone {
            let left = *self.left_lying.entry(infant).or_insert(now);
            let mut going: Vec<Pos> = self
                .searching
                .iter()
                .filter(|id| {
                    self.minds.get(id).and_then(|m| m.search).is_some_and(
                        |s| matches!(s.stage, Stage::Fetching(i) | Stage::Taking(i) if i == infant),
                    )
                })
                .filter_map(|id| world.body(*id).map(Body::pos))
                .collect();
            // Who is on no search; or on its way to look for the infant's
            // mother (B19, amended 2 December 2026: her infant seen alone
            // was read as her death).
            let seers: Vec<BodyId> = self
                .minds
                .iter()
                .filter(|(_, m)| {
                    m.search.is_none_or(|s| {
                        s.stage == Stage::Going && mother.is_some_and(|mo| mo == s.who)
                    })
                })
                .map(|(&id, _)| id)
                .collect();
            for id in seers {
                let Some(body) = world.body(id) else {
                    continue;
                };
                let here = body.pos();
                let sight = sight_at(world, rules, here);
                // A searcher who sees her body there reads her death
                // first ([`Brains::watch_searches`]), then fetches.
                if body.condition().asleep
                    || body.carried_by().is_some()
                    || world.age_milli(body) < grown
                    || !alive(body)
                    || !within(at, here, sight)
                    || going.iter().any(|&g| within(g, here, sight))
                    || self
                        .minds
                        .get(&id)
                        .and_then(|m| m.search)
                        .is_some_and(|s| body_within(&self.corpses, world, s.who, (here, sight)))
                {
                    continue;
                }
                let Some(mind) = self.minds.get_mut(&id) else {
                    continue;
                };
                let plan = mind.plan.filter(|plan| plan.day == day && !plan.done);
                mind.search = Some(Search {
                    who: mother.unwrap_or(infant),
                    to: at,
                    stage: Stage::Fetching(infant),
                    seen: None,
                });
                mind.wake(super::Wake::Search);
                plan_done(mind);
                if let Some(group) = plan
                    .and_then(|plan| plan.leader)
                    .and_then(|leader| self.groups.get_mut(&leader))
                {
                    if group.members[0] == id {
                        group.ended.get_or_insert(GroupEnd::Night);
                    } else {
                        group.left.insert(id);
                    }
                }
                self.searching.insert(id);
                self.news.push(News::Search {
                    body: id,
                    who: mother.unwrap_or(infant),
                    step: SearchStep::InfantSeen {
                        infant,
                        after: now.saturating_sub(left),
                    },
                    at: now,
                });
                going.push(here);
            }
        }
    }

    /// Each one awake carrying an infant it cannot feed (no milk of its
    /// own, O21) hears it cry while it hungers or thirsts (9 December
    /// 2026; the project lead: « enlever le bug »; three infants died so on
    /// seeds 733 and 611, one 6 m from a woman nursing that evening). In
    /// every people the one who carries a hungry infant brings it to a
    /// woman who nurses: one it sees nursing, wherever it sees her; else
    /// one it saw nursing at its last dawn's fire, at that fire, where it
    /// waits for her ([`Stage::ToNurse`]). Weighed by D61's frame, as a
    /// search is (O53): its care for the infant ([`care_for`]) by the
    /// infant's want (its hunger or thirst, a gauge of 100 a day's need)
    /// against the walk there, as it believes a tile walked costs it; the
    /// want grows, so it is weighed again as the infant cries on. Not on
    /// another search; never to a place its map keeps barred from here.
    /// Before, it asked once, coming home with an orphan, for a woman
    /// nursing within 6 m, and none there, kept it till it died.
    pub(super) fn watch_unfed(&mut self, world: &World, rules: &Content) {
        if rules.needs.search.is_none() {
            return;
        }
        for infant in world.bodies() {
            let Some(carrier) = infant.carried_by().and_then(|c| world.body(c)) else {
                continue;
            };
            let id = carrier.id();
            let want = u64::from(
                infant
                    .condition()
                    .hunger
                    .points()
                    .max(infant.condition().thirst.points()),
            );
            if want == 0
                || !alive(infant)
                || !alive(carrier)
                || carrier.condition().asleep
                || world.has_milk(carrier, rules)
            {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&id).filter(|m| m.search.is_none()) else {
                continue;
            };
            let here = carrier.pos();
            let sight = sight_at(world, rules, here);
            let (to, stage) = if let Some(n) = nurse_seen(world, rules, id, (here, sight)) {
                let at = world.body(n).map_or(here, Body::pos);
                (at, Stage::Giving(infant.id(), n, false))
            } else if let Some(&(n, fire)) = mind
                .nurses
                .iter()
                .filter(|&&(n, _)| n != id && world.body(n).is_some_and(alive))
                .min_by_key(|&&(n, fire)| (far(fire, here), n))
            {
                (fire, Stage::ToNurse(infant.id(), n, fire))
            } else {
                continue;
            };
            let moved = care_for(world, rules, mind, infant.id()) * want / 100;
            let walk = u64::from(tiles(here, to));
            let cost = super::walk_permille(world, rules, carrier, &mind.effort, walk) / 10;
            if moved <= cost || (to != here && mind.barred(world, rules, (here, to))) {
                continue;
            }
            let plan = mind
                .plan
                .filter(|plan| plan.day == today_u32(world) && !plan.done);
            mind.search = Some(Search {
                who: infant.id(),
                to,
                stage,
                seen: None,
            });
            mind.wake(super::Wake::Search);
            plan_done(mind);
            if let Some(group) = plan
                .and_then(|plan| plan.leader)
                .and_then(|leader| self.groups.get_mut(&leader))
            {
                if group.members[0] == id {
                    group.ended.get_or_insert(GroupEnd::Night);
                } else {
                    group.left.insert(id);
                }
            }
            self.searching.insert(id);
        }
    }

    /// What each searcher on its way sees of the one it looks for,
    /// within its own sight, as it walks: the absent alive, its corpse
    /// lying, or its infant lying alone. A perception that wakes a
    /// thought; nothing farther than its sight is read. First, who sees an
    /// infant lying alone goes for it ([`Brains::watch_lone_infants`]).
    pub(super) fn watch_searches(&mut self, world: &World, rules: &Content) {
        self.watch_lone_infants(world, rules);
        self.watch_unfed(world, rules);
        if self.searching.is_empty() {
            return;
        }
        let started = Instant::now();
        // Met alive, the absent says where it lives.
        let homes: BTreeMap<BodyId, Pos> = self
            .searching
            .iter()
            .filter_map(|id| self.minds.get(id)?.search.map(|s| s.who))
            .filter_map(|who| Some((who, self.minds.get(&who)?.ways.home)))
            .collect();
        let corpses = &self.corpses;
        let minds = &mut self.minds;
        self.searching.retain(|id| {
            let (Some(mind), Some(body)) = (minds.get_mut(id), world.body(*id)) else {
                return false;
            };
            let Some(search) = mind.search.as_mut() else {
                return false;
            };
            if search.stage != Stage::Going || search.seen.is_some() || body.condition().asleep {
                return true;
            }
            let here = body.pos();
            let sight = sight_at(world, rules, here);
            let who = search.who;
            // What it sees, never what the world knows (B19, amended 2
            // December 2026): her alive within its sight, or her body
            // lying there. Her infant lying alone is not her death: it
            // is taken up as any infant seen alone
            // ([`Brains::watch_lone_infants`]).
            search.seen = match world
                .body(who)
                .filter(|b| alive(b) && within(b.pos(), here, sight))
            {
                Some(b) => Some(Sight::Alive(
                    b.pos(),
                    homes.get(&who).copied().unwrap_or(b.pos()),
                )),
                None => body_within(corpses, world, who, (here, sight)).then_some(Sight::Dead),
            };
            if search.seen.is_some() {
                mind.wake(super::Wake::Search);
            }
            true
        });
        self.search_nanos += elapsed_nanos(started);
    }

    /// Each present notes the close ones sitting at the fire with it:
    /// seen today, here, with the place each said it goes to. One come
    /// back after nights away is known to stay out that long (the
    /// longest kept, bounded, faded after `usual_seasons`); one whose
    /// home is elsewhere says so: it lives there.
    fn sit_with_kin(&mut self, world: &World, rules: &Content, present: &[BodyId]) {
        let Some(search) = &rules.needs.search else {
            return;
        };
        let (side, day) = (place_side(rules), today_u32(world));
        let season = world.calendar().days_per_cycle() / 4;
        // Who sits with whom.
        let mut ties: Vec<(BodyId, BodyId, Tie)> = Vec::new();
        for &p in present {
            let Some(body) = world.body(p) else {
                continue;
            };
            // Each by what its own head holds (the father is a belief,
            // 29 December 2026: before, the world's register): those it
            // knows its parents, those it knows its children.
            if let Some(mind) = self.minds.get(&p) {
                use super::circle::Kinship;
                for (kinship, tie) in [(Kinship::Parent, Tie::Parent), (Kinship::Child, Tie::Child)]
                {
                    for k in mind.kin_known(kinship) {
                        if self.ears.hears(p, k) {
                            ties.push((p, k, tie));
                        }
                    }
                }
            }
            if let Some(k) = body.spouse().filter(|k| self.ears.hears(p, *k)) {
                ties.push((p, k, Tie::Spouse));
            }
        }
        for (p, k, tie) in ties {
            let (Some(kin), Some(theirs)) = (world.body(k), self.minds.get(&k)) else {
                continue;
            };
            let going = theirs
                .plan
                .filter(|plan| plan.day == day)
                .and_then(|plan| plan.place)
                .map(|key| place_centre(key, side));
            let their_home = theirs.ways.home;
            // Where it sat with it: where the kin lay to talk.
            let sat = self.ears.at(k).unwrap_or(kin.pos());
            let Some(mind) = self.minds.get_mut(&p) else {
                continue;
            };
            // The home it says is its own, out of a voice's reach of its
            // own home (F5, 12 December 2026: what was said and the
            // distance it knows; before, the campements' chain).
            let elsewhere = lives_apart(rules, mind.ways.home, their_home);
            let seen = mind.kin.entry(k).or_insert(KinSeen {
                tie,
                day,
                at: kin.pos(),
                going,
                settled: false,
                fire_day: day,
                fire: sat,
                usual: 0,
                usual_day: day,
                lives: None,
                quiet: false,
                out: 0,
            });
            if day.saturating_sub(seen.usual_day) > search.usual_seasons * season {
                seen.usual = 0;
            }
            let away = day.saturating_sub(seen.fire_day).saturating_sub(1);
            if away > 0 && away >= seen.usual {
                seen.usual = away.min(search.usual_max_nights);
                seen.usual_day = day;
            }
            seen.alive_again(k, &mut mind.absences);
            (seen.tie, seen.day, seen.at, seen.going) = (tie, day, kin.pos(), going);
            (seen.settled, seen.quiet, seen.fire_day, seen.fire) = (false, false, day, sat);
            seen.lives = elsewhere.then_some((their_home, day));
        }
    }

    /// What the searchers found, told at their next fire with someone to
    /// hear: `told_per_fire` things each at most. A listener who holds
    /// the one found as a close one takes it: found alive, it is seen
    /// that day, there, and lives where it said; found dead, it waits
    /// for it no more.
    fn tell_findings(&mut self, world: &World, rules: &Content, present: &[BodyId]) {
        let Some(search) = &rules.needs.search else {
            return;
        };
        if present.len() < 2 {
            return;
        }
        let now = world.tick().0;
        let most = usize::try_from(search.told_per_fire).unwrap_or(usize::MAX);
        for &teller in present {
            // Nobody within earshot: its findings wait (F1).
            if self.ears.of(teller).is_empty() {
                continue;
            }
            let Some(mind) = self.minds.get_mut(&teller) else {
                continue;
            };
            let count = mind.findings.len().min(most);
            let told: Vec<Finding> = mind.findings.drain(..count).collect();
            for finding in told {
                for &listener in present {
                    let Some(mind) = self
                        .minds
                        .get_mut(&listener)
                        .filter(|_| self.ears.hears(listener, teller))
                    else {
                        continue;
                    };
                    let Some(seen) = mind.kin.get_mut(&finding.who) else {
                        continue;
                    };
                    let dead = match finding.what {
                        Found::Dead => true,
                        Found::Alive { lives } => {
                            seen.alive_again(finding.who, &mut mind.absences);
                            if finding.day > seen.day {
                                (seen.day, seen.at) = (finding.day, finding.at);
                            }
                            seen.settled = true;
                            if let Some(home) = lives {
                                seen.lives = Some((home, finding.day));
                            }
                            false
                        }
                    };
                    if dead {
                        super::absences::close_one_dead(mind, finding.who, today_u32(world));
                        self.told_dead.push((listener, finding.who));
                    }
                    self.news.push(News::Search {
                        body: listener,
                        who: finding.who,
                        step: SearchStep::Heard { dead, from: teller },
                        at: now,
                    });
                }
            }
        }
    }

    /// Who of `present` misses whom this dawn, the nearest tie first. A
    /// close one seen from the fire is at the camp: seen, not absent.
    /// One known to live elsewhere, or out no longer than it is known to
    /// stay out, is not missed: said once an absence, a measure.
    fn missed_at(
        &mut self,
        world: &World,
        rules: &Content,
        present: &[BodyId],
    ) -> BTreeMap<BodyId, Vec<(Tie, BodyId)>> {
        let mut missed: BTreeMap<BodyId, Vec<(Tie, BodyId)>> = BTreeMap::new();
        let Some(search) = &rules.needs.search else {
            return missed;
        };
        let mut lost: Vec<super::absences::Lost> = Vec::new();
        let (day, now) = (today_u32(world), world.tick().0);
        let season = world.calendar().days_per_cycle() / 4;
        for &p in present {
            let (Some(body), Some(mind)) = (world.body(p), self.minds.get_mut(&p)) else {
                continue;
            };
            let here = body.pos();
            let sight = sight_at(world, rules, here);
            for (&k, seen) in &mut mind.kin {
                let nights = day.saturating_sub(seen.day);
                if self.ears.hears(p, k) || nights == 0 {
                    continue;
                }
                // Known to live elsewhere, not missed for `lives_seasons`;
                // then missed, it is searched where it lives, and kept as
                // living there (amended 8 December 2026: before, it was
                // forgotten, searched where last seen, and believed dead
                // the next dawn by its silence alone).
                let lives_fresh = seen.lives.is_some_and(|(_, since)| {
                    day.saturating_sub(since) <= search.lives_seasons * season
                });
                // Searched already, this absence; one known to live
                // elsewhere is said so all the same. Missed still, it
                // reads its hope by what it learnt (7 December 2026); not
                // one known to live elsewhere: its silence alone makes it
                // believed dead by nobody (8 December 2026).
                if seen.settled && !lives_fresh {
                    let in_sight = world
                        .body(k)
                        .is_some_and(|b| alive(b) && within(b.pos(), here, sight));
                    if !in_sight && seen.lives.is_none() {
                        if seen.out == 0 && nights > 0 {
                            mind.absences.missed();
                        }
                        seen.out = seen.out.max(nights);
                        if !mind.absences.hopes(nights) {
                            lost.push((p, k, seen.tie, nights, seen.day));
                        }
                    }
                    continue;
                }
                let usual = if day.saturating_sub(seen.usual_day) > search.usual_seasons * season {
                    0
                } else {
                    seen.usual
                };
                let at_camp = world
                    .body(k)
                    .filter(|b| alive(b) && within(b.pos(), here, sight))
                    .map(Body::pos);
                if at_camp.is_none() && seen.lives.is_none() {
                    if seen.out == 0 && nights > 0 {
                        mind.absences.missed();
                    }
                    seen.out = seen.out.max(nights);
                }
                let quiet = if let Some(at) = at_camp {
                    seen.alive_again(k, &mut mind.absences);
                    (seen.day, seen.at) = (day, at);
                    Some(Quiet::SeenAtCamp)
                } else if lives_fresh {
                    Some(Quiet::LivesElsewhere)
                } else if day.saturating_sub(seen.fire_day) <= usual {
                    Some(Quiet::Usual)
                } else {
                    None
                };
                let Some(cause) = quiet else {
                    missed.entry(k).or_default().push((seen.tie, p));
                    continue;
                };
                if !seen.quiet {
                    seen.quiet = true;
                    self.news.push(News::Search {
                        body: p,
                        who: k,
                        step: SearchStep::Unnoticed {
                            cause,
                            tie: seen.tie,
                            nights,
                        },
                        at: now,
                    });
                }
            }
        }
        self.assume_dead(world, lost);
        missed
    }

    /// `p` sets off to search `who` at `to`: it leaves the group of its
    /// day (its own, called, ends as one whose caller left; another's
    /// goes on without it).
    fn set_off(&mut self, world: &World, p: BodyId, who: BodyId, to: Pos) {
        let day = today_u32(world);
        let Some(mind) = self.minds.get_mut(&p) else {
            return;
        };
        let plan = mind.plan.filter(|plan| plan.day == day && !plan.done);
        mind.search = Some(Search {
            who,
            to,
            stage: Stage::Going,
            seen: None,
        });
        plan_done(mind);
        if let Some(group) = plan
            .and_then(|plan| plan.leader)
            .and_then(|leader| self.groups.get_mut(&leader))
        {
            if group.members[0] == p {
                group.ended.get_or_insert(GroupEnd::Night);
            } else {
                group.left.insert(p);
            }
        }
        self.searching.insert(p);
    }

    /// Why `p` would not go searching today, the place aside.
    fn stays(&self, world: &World, rules: &Content, p: BodyId) -> Option<Stayed> {
        let grown = u64::from(rules.needs.search.as_ref()?.from_years) * 1000;
        let (body, mind) = (world.body(p)?, self.minds.get(&p)?);
        let day = today_u32(world);
        let plan = mind.plan.filter(|plan| plan.day == day && !plan.done);
        if world.age_milli(body) < grown {
            Some(Stayed::Young)
        } else if mind.search.is_some() {
            Some(Stayed::Searching)
        } else if mind.goal.is_some() {
            Some(Stayed::Goal)
        } else if plan.is_some_and(|plan| plan.moving) {
            Some(Stayed::Moving)
        } else {
            None
        }
    }

    /// A child noticed `who` absent and nobody of its kin goes: it tells
    /// the fire. The grown kin present hear it and each decides by what it
    /// knows itself; knowing of the absence is not going (the brain audit
    /// of 1 December 2026, B15). One who missed `who` too (`missed`) and
    /// stays for its own reason (a goal, a move) has nothing to say
    /// against the worry: it does not go, and does not stop the others.
    /// One who did not miss it has its reason, and says it: when it last
    /// saw it and where it was going, where it lives, how long it stays
    /// out; each child takes what it was told when it is newer or longer
    /// than what it held, as a finding told at the fire is taken, and
    /// nobody goes. With none, each grown one present, free today,
    /// answers the child by its own care for the young (D58, its innate
    /// care, more for its own kin) against its own hunger (O54, 4 December
    /// 2026: before, its care was the chance of a die); the most moved is
    /// first on its feet, goes to the place the child says, and the
    /// others see it go
    /// (no telepathy, amended 1 December 2026: before, the code sent the
    /// one whose hidden care was highest). Who went, and for which child;
    /// or why nobody.
    fn child_tells(
        &mut self,
        world: &World,
        rules: &Content,
        present: &[BodyId],
        (who, missed): (BodyId, &[(Tie, BodyId)]),
        young: &[BodyId],
    ) -> Result<(BodyId, BodyId), Stayed> {
        let grown = |brains: &Self, p: BodyId| {
            !young.contains(&p) && brains.stays(world, rules, p) != Some(Stayed::Young)
        };
        let calm = present
            .iter()
            .filter(|&&p| grown(self, p) && !missed.iter().any(|&(_, m)| m == p))
            .find_map(|p| self.minds.get(p)?.kin.get(&who).copied());
        if let Some(told) = calm {
            for child in young {
                if let Some(seen) = self.minds.get_mut(child).and_then(|m| m.kin.get_mut(&who)) {
                    hear_calm(seen, &told);
                }
            }
            return Err(Stayed::AdultKnows);
        }
        let said = young.iter().find_map(|&child| {
            let mind = self.minds.get(&child)?;
            let seen = mind.kin.get(&who)?;
            let to = seen.searched_at();
            // Out of its own home's reach (F1: no camp's fire).
            (!super::fire::at_home(mind, to)).then_some((child, to))
        });
        let Some((child, to)) = said else {
            return Err(Stayed::Camp);
        };
        let free: Vec<BodyId> = present
            .iter()
            .copied()
            .filter(|&p| {
                grown(self, p) && self.stays(world, rules, p).is_none() && self.ears.hears(p, child)
            })
            .collect();
        if free.is_empty() {
            return Err(Stayed::Young);
        }
        // Each weighs it (O54, 4 December 2026, D61's frame; before, a die
        // on its care): its care for the young, doubled for one of its
        // own kin (`pooling.own_care_percent`), against its own hunger
        // today; it stands when its care is more. The most moved is the
        // soonest up and goes; the others see it go.
        let own = u64::from(rules.needs.pooling.own_care_percent);
        let helper = free
            .iter()
            .filter_map(|&p| {
                let mind = self.minds.get(&p)?;
                let care = u64::from(mind.care);
                let care = own_child_moved(world, rules, mind, who).unwrap_or(
                    if mind.kin.contains_key(&who) {
                        (care * own / 100).min(100)
                    } else {
                        care
                    },
                );
                let hunger = u64::from(world.body(p)?.condition().pressing_points(&rules.needs));
                (care > hunger).then(|| (care - hunger, p))
            })
            .max_by_key(|&(moved, p)| (moved, std::cmp::Reverse(p)))
            .map(|(_, p)| p);
        let Some(helper) = helper else {
            return Err(Stayed::NoneAnswered);
        };
        self.set_off(world, helper, who, to);
        Ok((helper, child))
    }

    /// The absences noticed at the dawn's fires, once the day is said.
    /// Each present first notes the close ones sitting there with it,
    /// and hears what the searchers found. Then each close one not at
    /// this fire nor seen from it, not known to live elsewhere, out longer
    /// than it is known to stay out, is noticed. Each kin, grown, holding
    /// no goal, not moving today, weighs its care for its close one (its
    /// care, `pooling.own_care_percent` of it for its own) against its
    /// hunger today, the most moved first; one who saw others set off
    /// weighs its going the less, its care shared among them and itself
    /// (O53, 4 December 2026: before, one kin went, the spouse first, then
    /// a parent, a child). Each who goes leaves the group of its day; the
    /// others know it went. Noticed by
    /// children alone, they tell the fire ([`Brains::child_tells`]).
    #[allow(
        clippy::too_many_lines,
        reason = "one fire read in order: who sits, what is told, who is missed, who goes"
    )]
    pub(super) fn fire_absent(
        &mut self,
        world: &World,
        rules: &Content,
        circles: &[(Pos, Vec<BodyId>)],
    ) {
        if rules.needs.search.is_none() {
            return;
        }
        let started = Instant::now();
        let (day, now) = (today_u32(world), world.tick().0);
        for (_, present) in circles {
            // The women it sees nursing within a voice's reach tonight,
            // where they lay (9 December 2026; F1: no fire's key).
            let nurses: Vec<(BodyId, Pos)> = present
                .iter()
                .filter(|&&p| world.body(p).is_some_and(|b| nursing(world, rules, b)))
                .filter_map(|&p| Some((p, self.ears.at(p)?)))
                .collect();
            for p in present {
                let seen: Vec<(BodyId, Pos)> = nurses
                    .iter()
                    .copied()
                    .filter(|&(n, _)| n == *p || self.ears.hears(*p, n))
                    .collect();
                if let Some(mind) = self.minds.get_mut(p) {
                    mind.nurses = seen;
                }
            }
            self.sit_with_kin(world, rules, present);
            self.came_back(world, present);
            self.tell_findings(world, rules, present);
            self.tell_tales(world, present);
            for (who, mut by) in self.missed_at(world, rules, present) {
                // The most moved first (O53): its care for a close one
                // against its hunger today.
                let moved = |brains: &Self, p: BodyId| -> (u64, u64) {
                    let care = brains.minds.get(&p).map_or(0, |m| {
                        own_child_moved(world, rules, m, who).unwrap_or_else(|| {
                            (u64::from(m.care) * u64::from(rules.needs.pooling.own_care_percent)
                                / 100)
                                .min(100)
                        })
                    });
                    let hunger = world.body(p).map_or(100, |b| {
                        u64::from(b.condition().pressing_points(&rules.needs))
                    });
                    (care, hunger)
                };
                by.sort_by_key(|&(tie, p)| {
                    let (care, hunger) = moved(self, p);
                    (std::cmp::Reverse(care.saturating_sub(hunger)), tie, p)
                });
                // The measure of the notice, as its first kin holds it.
                let first = self.minds.get(&by[0].1).and_then(|m| m.kin.get(&who));
                let noticed = self.news.len();
                self.news.push(News::Search {
                    body: by[0].1,
                    who,
                    step: SearchStep::Noticed {
                        tie: by[0].0,
                        nights: first.map_or(0, |seen| day.saturating_sub(seen.day)),
                        said: first.is_some_and(|seen| seen.going.is_some()),
                        kin: u32::try_from(by.len()).unwrap_or(u32::MAX),
                        stayed: None,
                    },
                    at: now,
                });
                let mut gone = false;
                let mut went = 0_u64;
                let mut why = None;
                let mut young = Vec::new();
                for &(tie, p) in &by {
                    let (care, hunger) = moved(self, p);
                    let stays = self.stays(world, rules, p);
                    let home = self.minds.get(&p).map(super::fire::home_reach);
                    let Some(seen) = self.minds.get_mut(&p).and_then(|m| m.kin.get_mut(&who))
                    else {
                        continue;
                    };
                    seen.settled = true;
                    let to = seen.searched_at();
                    let (said, nights) = (seen.going.is_some(), day.saturating_sub(seen.day));
                    if stays == Some(Stayed::Young) {
                        young.push(p);
                    }
                    // Searched at its own home (F1: no camp's fire).
                    let stays = stays.or(home
                        .is_some_and(|at_home| at_home(to))
                        .then_some(Stayed::Camp));
                    if stays.is_some() {
                        why = why.or(stays);
                        continue;
                    }
                    // Its care shared with those it saw set off.
                    if care / (went + 1) <= hunger {
                        why = why.or(Some(Stayed::Unmoved));
                        continue;
                    }
                    gone = true;
                    went += 1;
                    let from = world.body(p).map_or(to, Body::pos);
                    self.set_off(world, p, who, to);
                    self.news.push(News::Search {
                        body: p,
                        who,
                        step: SearchStep::Begun {
                            tiles: tiles(from, to),
                            tie,
                            nights,
                            said,
                            to,
                            child: None,
                        },
                        at: now,
                    });
                }
                if !gone && !young.is_empty() {
                    match self.child_tells(world, rules, present, (who, &by), &young) {
                        Ok((helper, child)) => {
                            gone = true;
                            let seen = self.minds.get(&child).and_then(|m| m.kin.get(&who));
                            let (Some(seen), Some(from)) = (seen, world.body(helper)) else {
                                continue;
                            };
                            let to = seen.searched_at();
                            self.news.push(News::Search {
                                body: helper,
                                who,
                                step: SearchStep::Begun {
                                    tiles: tiles(from.pos(), to),
                                    tie: seen.tie,
                                    nights: day.saturating_sub(seen.day),
                                    said: seen.going.is_some(),
                                    to,
                                    child: Some(child),
                                },
                                at: now,
                            });
                        }
                        Err(stayed) => why = Some(stayed),
                    }
                }
                if !gone
                    && let Some(News::Search {
                        step: SearchStep::Noticed { stayed, .. },
                        ..
                    }) = self.news.get_mut(noticed)
                {
                    *stayed = why;
                }
            }
        }
        self.search_nanos += elapsed_nanos(started);
    }

    /// The wall time the search took (its events, its watch, its fire),
    /// in nanoseconds: a measure.
    #[must_use]
    pub fn search_nanos(&self) -> u64 {
        self.search_nanos
    }
}

/// Whether the body of `who`, dead, lies within `sight` of `here`.
fn body_within(
    corpses: &BTreeMap<BodyId, crate::ItemId>,
    world: &World,
    who: BodyId,
    (here, sight): (Pos, i32),
) -> bool {
    corpses
        .get(&who)
        .and_then(|c| world.lying_dead(who, *c))
        .is_some_and(|pos| within(pos, here, sight))
}

/// Nanoseconds since `started`, saturated.
fn elapsed_nanos(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// `mind` keeps what it found of `who`, to tell at its next fire: the
/// last `search.findings_kept`.
fn found(rules: &Content, mind: &mut Mind, who: BodyId, at: Pos, day: u32, what: Found) {
    let kept = rules.needs.search.as_ref().map_or(0, |s| s.findings_kept);
    mind.findings.retain(|f| f.who != who);
    mind.findings.push(Finding { who, at, day, what });
    let over = mind
        .findings
        .len()
        .saturating_sub(usize::try_from(kept).unwrap_or(usize::MAX));
    mind.findings.drain(..over);
}

impl KinSeen {
    /// Seen alive, sat with, found or told alive (7 December 2026): an
    /// absence lived ends, a return as long as it was missed.
    pub(super) fn alive_again(&mut self, who: BodyId, absences: &mut super::absences::Absences) {
        if self.out > 0 {
            absences.back_after(who, self.out);
        }
        self.out = 0;
    }

    /// Where it is searched (amended 8 December 2026): where it is known
    /// to live, when at another hearth; else the place it said it was
    /// going to; else where it was last seen.
    pub(super) fn searched_at(&self) -> Pos {
        self.lives
            .map(|(home, _)| home)
            .or(self.going)
            .unwrap_or(self.at)
    }

    /// An absence lived, ended today by its death: the nights since the
    /// mind last saw it.
    pub(super) fn out_nights(&self, day: u32) -> Option<u32> {
        (self.out > 0).then(|| day.saturating_sub(self.day).max(1))
    }

    /// Whether the mind counts on it at an occasion of `day` (the lack of
    /// what is expected, in shadow, [`super::presence`]): not while it is
    /// away no longer than it is known to have stayed and come back
    /// (`usual`); at once when its absence is settled (searched, or it
    /// said it goes to live elsewhere) or it is known to live elsewhere.
    pub(super) fn counted_on(&self, day: u32) -> bool {
        self.settled || self.lives.is_some() || self.away_beyond_usual(day)
    }

    /// Whether, on `day`, it has been away from the fire longer than the
    /// mind has known it to stay away and come back (`usual`, the lived
    /// belief of its absences): the one absence that says more than « it
    /// is out » ([`Mind::lives_at`]).
    pub(super) fn away_beyond_usual(&self, day: u32) -> bool {
        day.saturating_sub(self.fire_day) > self.usual
    }

    /// One it sat with at the fire `fire` on `day`, never known away.
    #[cfg(test)]
    pub(super) fn sat_with(tie: Tie, day: u32, fire: Pos) -> Self {
        Self {
            tie,
            day,
            at: fire,
            going: None,
            settled: false,
            fire_day: day,
            fire,
            usual: 0,
            usual_day: day,
            lives: None,
            quiet: false,
            out: 0,
        }
    }

    /// Where the mind believes it lives (lot 1 of the moves): where it
    /// is known to live, if not at the mind's own hearth, else the fire
    /// they last sat at together.
    pub(super) fn lives_where(&self) -> Pos {
        self.lives.map_or(self.fire, |(home, _)| home)
    }

    /// Where it is known to live, if not at the mind's own hearth, and
    /// since when.
    #[cfg(test)]
    pub(super) fn lives(&self) -> Option<(Pos, u32)> {
        self.lives
    }
}

/// What a child takes of the reason a grown kin gave it at the fire not
/// to worry about an absent (B15, amended 2 December 2026): when the
/// grown one last saw it, where, and where it said it was going, if later
/// than its own; where it lives, if learnt later; how long it stays out,
/// if longer than the child knew. What it held already and was not told
/// better stays.
fn hear_calm(seen: &mut KinSeen, told: &KinSeen) {
    if told.day > seen.day {
        (seen.day, seen.at, seen.going) = (told.day, told.at, told.going);
    }
    if let Some((home, since)) = told.lives
        && seen.lives.is_none_or(|(_, held)| since > held)
    {
        seen.lives = Some((home, since));
    }
    if told.usual > seen.usual {
        (seen.usual, seen.usual_day) = (told.usual, told.usual_day);
    }
}

/// A close one seen within its sight, as it thinks: where, and today.
pub(super) fn see_kin(world: &World, rules: &Content, here: Pos, mind: &mut Mind) {
    if rules.needs.search.is_none() || mind.kin.is_empty() {
        return;
    }
    let day = today_u32(world);
    let sight = sight_at(world, rules, here);
    for (k, seen) in &mut mind.kin {
        let Some(at) = world
            .body(*k)
            .filter(|b| alive(b))
            .map(Body::pos)
            .filter(|at| within(*at, here, sight))
        else {
            continue;
        };
        if seen.day != day {
            seen.going = None;
        }
        seen.alive_again(*k, &mut mind.absences);
        (seen.day, seen.at) = (day, at);
    }
}

/// Carrying an infant found home, or taking an infant it cannot feed to
/// a woman nursing at its own fire, it goes home: its choice of the day,
/// as one out who chose to turn back ([`TripChoice::Home`]).
pub(super) fn homeward(world: &World, here: Pos, mind: &mut Mind) {
    // Taking an infant to a woman nursing at its own fire is going home
    // (9 December 2026: on seed 611 a hungry carrier, the search set, kept
    // gathering 3 km away three journées until the infant died).
    let home = match mind.search.map(|s| s.stage) {
        Some(Stage::Home(_)) => true,
        Some(Stage::ToNurse(_, _, fire)) => {
            !within(here, fire, HOME_TILES) && within(mind.ways.home, fire, 2 * HOME_TILES)
        }
        _ => false,
    };
    if home && !super::fire::at_home(mind, here) {
        mind.out = Some((today(world), TripChoice::Home));
    }
}

/// A searcher at its turn: by day it walks to the place, and what it
/// saw of the absent on its way ends the search; by a body dead it
/// fetches an infant lying alone, carries it home and, showing no milk,
/// gives it there to a grown woman. The night, thirst and hunger
/// interrupt the walk; it goes on after. [`Turn::Go`]: no search, or its
/// day goes on as any.
#[allow(
    clippy::too_many_lines,
    reason = "one search read in order: going, fetching, home, giving"
)]
pub(super) fn turn(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
    night: bool,
    news: &mut Vec<News>,
) -> Turn {
    let Some(mut search) = mind.search else {
        return Turn::Go;
    };
    let now = world.tick().0;
    let who = search.who;
    let tell = |news: &mut Vec<News>, step| {
        news.push(News::Search {
            body: id,
            who,
            step,
            at: now,
        });
    };
    let end = |mind: &mut Mind| {
        mind.search = None;
        if mind.doing == Doing::Search {
            mind.doing = Doing::Nothing;
        }
        Turn::Go
    };
    let walk = |mind: &mut Mind, to: Pos| {
        if mind.doing == Doing::Search && !mind.stopped && body.is_walking() {
            return Turn::Decide(None);
        }
        mind.doing = Doing::Search;
        Turn::Decide(Some(Decision {
            intention: Intention::move_to(id, to),
            why: Why::Search,
        }))
    };
    if search.stage == Stage::Going {
        match search.seen.take() {
            Some(Sight::Alive(at, home)) => {
                // A home out of a voice's reach of its own (F5): it lives
                // there.
                let lives = lives_apart(rules, mind.ways.home, home).then_some(home);
                let day = today_u32(world);
                if let Some(seen) = mind.kin.get_mut(&who) {
                    seen.alive_again(who, &mut mind.absences);
                    (seen.day, seen.at) = (day, at);
                    if let Some(home) = lives {
                        seen.lives = Some((home, day));
                    }
                }
                found(rules, mind, who, at, day, Found::Alive { lives });
                tell(news, SearchStep::FoundAlive);
                return end(mind);
            }
            Some(Sight::Dead) => {
                super::absences::close_one_dead(mind, who, today_u32(world));
                found(rules, mind, who, here, today_u32(world), Found::Dead);
                tell(news, SearchStep::FoundDead);
                let sight = sight_at(world, rules, here);
                let Some(infant) = lone_infant(world, rules, here, sight) else {
                    return end(mind);
                };
                search.stage = Stage::Fetching(infant);
            }
            None => {
                if night {
                    return Turn::Go;
                }
                let reached = within(here, search.to, HOME_TILES);
                if reached || (mind.doing == Doing::Search && mind.stopped) {
                    tell(news, SearchStep::NotFound { reached });
                    return end(mind);
                }
                mind.search = Some(search);
                return walk(mind, search.to);
            }
        }
    }
    let lying = |infant: BodyId| {
        world
            .body(infant)
            .filter(|b| alive(b) && world.is_infant(b, rules))
    };
    if let Stage::Taking(infant) = search.stage {
        match lying(infant).map(Body::carried_by) {
            Some(Some(by)) if by == id => {
                tell(news, SearchStep::InfantTaken { infant });
                search.stage = Stage::Home(infant);
            }
            Some(None) => search.stage = Stage::Fetching(infant),
            _ => return end(mind),
        }
    }
    if let Stage::Fetching(infant) = search.stage {
        let Some(at) = lying(infant)
            .filter(|b| b.carried_by().is_none())
            .map(Body::pos)
        else {
            return end(mind);
        };
        if near(here, at) {
            search.stage = Stage::Taking(infant);
            mind.search = Some(search);
            mind.doing = Doing::Nothing;
            mind.wake(super::Wake::Search);
            return Turn::Decide(Some(Decision {
                intention: Intention::Carry {
                    body: id,
                    infant,
                    carrier: id,
                },
                why: Why::Search,
            }));
        }
        if mind.barred(world, rules, (here, at)) {
            // Its map holds what bars the way there: it cannot get there.
            return end(mind);
        }
        mind.search = Some(search);
        return walk(mind, at);
    }
    if let Stage::Home(infant) = search.stage {
        if lying(infant).and_then(Body::carried_by) != Some(id) {
            return end(mind);
        }
        mind.search = Some(search);
        if !super::fire::at_home(mind, here) {
            // Its choice of the day from now on: it thinks again with it.
            let home = Some((today(world), TripChoice::Home));
            if mind.out != home {
                mind.out = home;
                mind.wake(super::Wake::Search);
                return Turn::Decide(None);
            }
            return Turn::Go;
        }
        tell(news, SearchStep::InfantHome { infant });
        // Its own milk it feels (O21); another's it sees, an infant at
        // her breast. None seen, the infant's hunger moves it from now on
        // ([`Brains::watch_unfed`]).
        let sight = sight_at(world, rules, here);
        let nurse = (!world.has_milk(body, rules))
            .then(|| nurse_seen(world, rules, id, (here, sight)))
            .flatten();
        let Some(nurse) = nurse else {
            return end(mind);
        };
        search.stage = Stage::Giving(infant, nurse, false);
    }
    if let Stage::ToNurse(infant, nurse, fire) = search.stage {
        if lying(infant).and_then(Body::carried_by) != Some(id)
            || !mind.nurses.iter().any(|&(n, f)| n == nurse && f == fire)
        {
            // The infant is no longer its own to carry, or the dawn's
            // fire it sat at since did not show her nursing there.
            return end(mind);
        }
        let sight = sight_at(world, rules, here);
        if let Some(seen) = nurse_seen(world, rules, id, (here, sight)) {
            search.stage = Stage::Giving(infant, seen, false);
        } else if night {
            // It lies down where it is (`halts_at_night`), by her fire
            // when there; it sees her at dawn.
            mind.search = Some(search);
            return Turn::Go;
        } else if within(here, fire, HOME_TILES) {
            // By her fire: it waits for her.
            mind.search = Some(search);
            if mind.doing == Doing::Search {
                mind.doing = Doing::Nothing;
            }
            return Turn::Decide(None);
        } else {
            if mind.barred(world, rules, (here, fire)) {
                return end(mind);
            }
            mind.search = Some(search);
            return walk(mind, fire);
        }
    }
    if let Stage::Giving(infant, nurse, asked) = search.stage {
        match lying(infant).and_then(Body::carried_by) {
            Some(by) if by == id => {}
            Some(by) if by == nurse => {
                tell(news, SearchStep::InfantGiven { infant, to: nurse });
                return end(mind);
            }
            _ => return end(mind),
        }
        // Wherever she is (9 December 2026: before, only by its camp).
        let Some(at) = world
            .body(nurse)
            .filter(|b| alive(b) && b.carried_by().is_none())
            .map(Body::pos)
            .filter(|_| !asked)
        else {
            return end(mind);
        };
        if near(here, at) {
            search.stage = Stage::Giving(infant, nurse, true);
            mind.search = Some(search);
            mind.doing = Doing::Nothing;
            mind.wake(super::Wake::Search);
            return Turn::Decide(Some(Decision {
                intention: Intention::Carry {
                    body: id,
                    infant,
                    carrier: nurse,
                },
                why: Why::Search,
            }));
        }
        if mind.barred(world, rules, (here, at)) {
            return end(mind);
        }
        mind.search = Some(search);
        return walk(mind, at);
    }
    end(mind)
}

/// Whether `mind` walks its search (to the place, or to an infant or a
/// woman nursing): its walk sets no hour of the outing and weighs no turn
/// of a trip. A search open while it does something else (gathering,
/// hungry, far from where it looks) is no walk of the search: its evening
/// bell rings as anyone's (9 December 2026; the project lead, of a mother
/// who gathered seven nights far from her camp while her child was back
/// at the hearth: « que la recherche ne coupe l'heure du retour que
/// pendant qu'elle marche vraiment vers l'enfant »).
pub(super) fn walking(mind: &Mind) -> bool {
    mind.search.is_some() && mind.doing == Doing::Search
}

/// Whether `mind` walks to the place of its search, or takes an infant
/// to a woman it knows nursing: at night it lies down where it stands,
/// and goes on with the day. A search open while it does something else
/// lays it down no more than anyone (9 December 2026, [`walking`]).
pub(super) fn halts_at_night(mind: &Mind) -> bool {
    mind.search.is_some_and(|s| match s.stage {
        Stage::Going => mind.doing == Doing::Search,
        Stage::ToNurse(..) => true,
        _ => false,
    })
}

/// How much a parent `p`, with `mind`, is moved for its own child `who`,
/// absent, by the law of attachment (D69, amended 8 December 2026): the
/// same weight it gives that child when a move is weighed
/// ([`super::child_weight`]: the full force by the curve at the child's
/// age and its own care), in hundredths of a day of need, the unit of
/// the hunger gauge it is set against (a gauge of 100 is a day's need).
/// `None` for one not its own child, or without the law: its care as
/// before. Before, a parent weighed a child of three absent by its care
/// alone, at most a day's hunger, and often stayed (seed 611: a boy of
/// three and a half, never searched, believed dead after 17 nights).
fn own_child_moved(world: &World, rules: &Content, mind: &Mind, who: BodyId) -> Option<u64> {
    let dep = &rules.needs.dependence;
    if !dep.decides() || dep.attachment_permille == 0 {
        return None;
    }
    let child = world.body(who)?;
    // Its child as its own head holds it (the father is a belief, 29
    // December 2026: before, the world's register).
    mind.knows_kin(who, super::circle::Kinship::Child)
        .then(|| super::child_weight(world, rules, mind, child) / 10)
}

/// Whether a home `theirs` stands out of a voice's reach of `mine`
/// (`trials.imitate_tiles`): living there, one is not at its evening talk
/// (F5, 12 December 2026: the distance the mind knows, never the
/// campements' chain).
pub(super) fn lives_apart(rules: &Content, mine: Pos, theirs: Pos) -> bool {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    (mine.x - theirs.x).abs() > reach || (mine.y - theirs.y).abs() > reach
}
