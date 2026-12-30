//! What a choice is worth (D61; the project lead, 30 November 2026:
//! "avant d'agir, chacun compare ce qu'il espère y gagner, ce que ça lui
//! coûtera et ce qu'il risque, selon ce qu'il veut à ce moment-là et dans
//! l'état où il est, fatigué ou effrayé. Après coup, il juge avec les
//! mêmes poids").
//!
//! One frame, two readers. At the trip's choice ([`super::trip_chosen`])
//! each option is worth its gain hoped less its cost less its risk, in
//! per mille of a day of need; the balance of staying out against going
//! home moves the will's chance by the content's curve, so that each body
//! keeps its own inclination and a weight at zero changes nothing. The
//! judge of a trial ([`super::judge`]) takes from the days it lived the
//! same costs and the same lacks, by the same weights.
//!
//! - **Gain**: the company and the family it would sleep with
//!   ([`night_ties`]: what it would lack, the weights a move is chosen
//!   with, by its sociability); the food it sees around it (an hour of the
//!   best plant in sight, the objective's piece, weight at zero).
//! - **Cost**: the walk home, now in the state it is in, or after a night
//!   of rest ([`walk_cost`]): the same walk costs more to a tired body. The
//!   day's other work is taken as the same whatever it chooses.
//! - **Risk**: nothing yet; it comes with fear, the next piece.
//!
//! What it knows, no more: its own state (an evident one), what it sees
//! around it (who lies within the fire's reach, the food in sight), and
//! who slept at its fire the last night it slept at home.

use crate::content::{Content, Exertion, SPENT_POINT, Spent, Tiredness};
use crate::map::Pos;
use crate::{Body, BodyId, World};

use super::{Mind, paced_cm, tile_umin, within};

/// Who a body would sleep with, as it knows it: the others within the
/// fire's reach, and what its own apart lack it tonight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Night {
    /// The others with it.
    pub others: u32,
    /// What it lacks of its own lying elsewhere tonight, in per
    /// mille of a day of need, unweighed by the frame ([`night_here`]).
    pub apart: u64,
}

/// What a night lacks a body of sociability `sociable` in company and in
/// its own, in per mille of a day of need (D61; with D50's weights of
/// 30 November 2026, the project lead: "On va faire rentrer le poids de
/// la famille. Il y a aussi le poids de la solitude…"). The company too
/// few others leave it lacking
/// ([`crate::content::Company::lacking_hundredths`]), each other one
/// companion; its own apart ([`Night::apart`]: the laws a move is weighed
/// with, E1 and E2 of the cell, 16 December 2026; before, a spouse named
/// at a quarter of a day, each young child at a tenth, and a spouse
/// counting three companions). Each part by its weight in the frame
/// (`worth.company_percent`, `worth.family_percent`): zero, nothing.
pub(super) fn night_ties(rules: &Content, sociable: u8, night: Night) -> u64 {
    let (company, worth) = (&rules.needs.company, &rules.needs.worth);
    let alone = if worth.company_percent == 0 {
        0
    } else {
        company.lacking_hundredths(sociable, u64::from(night.others) * 100)
            * u64::from(worth.company_percent)
            / 100
    };
    alone + night.apart * u64::from(worth.family_percent) / 100
}

/// Whether the frame weighs the family or the company at all.
pub(super) fn weighs_ties(rules: &Content) -> bool {
    let worth = &rules.needs.worth;
    worth.on() && (worth.family_percent > 0 || worth.company_percent > 0)
}

/// What `id` would sleep with if it lay at `at` tonight, as it knows it
/// now: one reading for where it stands, its home or any place (the home
/// of one who lives alone, 16 December 2026; before, its home was read in
/// the last night it slept there, never redone when its home or its own
/// changed). Who lies there: one it sees now (within its sight) alive
/// within the fire's reach (`trials.imitate_tiles`) of `at`, and one of
/// its notebook it believes lives there ([`super::worlds::seen_at`]),
/// unless it sees it dead; its deaths known are struck from its notebook
/// at dawn (a death learnt today counts from tomorrow, a simplification,
/// said). **One it sees asleep lies where it sees it** (D61 amended, 30
/// December 2026): seen asleep out of the reach of `at`, it lies at no
/// other bed tonight, whatever its notebook supposes; one seen awake, or
/// not seen, is still supposed where it believes it lives. Before, a
/// mother standing at another camp, her child asleep at her feet, counted
/// it at her home's bed, 688 tiles away.
/// The others are the company; what its own lying elsewhere lack it and it
/// them is [`own_apart`] (E1 and E2 of the cell). Who its own are is its
/// notebook (D6), never the world's register.
pub(super) fn night_here(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &Mind),
    at: Pos,
) -> Night {
    night_read(world, rules, (id, mind), at, false).0
}

/// [`night_here`], and, when `fact` asks it, whether any of its own would
/// be apart from it there, a fact ([`own_apart`]: its figure, a child of
/// its own it cares for), whatever it carries of the nights before. The
/// fact is read only for who asks it (the cost study of lot 5, 29
/// December 2026: every night priced read it and threw it away).
fn night_read(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &Mind),
    at: Pos,
    fact: bool,
) -> (Night, bool) {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    let mut night = Night::default();
    let Some(body) = world.body(id) else {
        return (night, false);
    };
    let me = body.pos();
    let sight = super::sight_at(world, rules, me);
    let seen = |b: &Body| within(b.pos(), me, sight);
    let lies = |who: BodyId| match world.body(who) {
        Some(b) if seen(b) && b.condition().vitality.points() == 0 => false,
        Some(b) if seen(b) && within(b.pos(), at, reach) => true,
        // One it sees asleep lies where it sees it, and at no other bed:
        // what its eyes give comes before what its notebook supposes
        // (D61 amended, 30 December 2026).
        Some(b) if seen(b) && b.condition().asleep => false,
        _ => {
            mind.close(who).is_some()
                && super::worlds::seen_at(mind, who).is_some_and(|p| within(p, at, reach))
        }
    };
    let infant = |who: BodyId| world.body(who).is_some_and(|b| world.is_infant(b, rules));
    let mut there: Vec<BodyId> = world
        .bodies()
        .iter()
        .filter(|b| seen(b))
        .map(Body::id)
        .chain(mind.own.iter().map(|c| c.who))
        .filter(|&b| b != id && lies(b) && !infant(b))
        .collect();
    there.sort_unstable();
    there.dedup();
    night.others = u32::try_from(there.len()).unwrap_or(u32::MAX);
    night.apart = night_lack(world, rules, (body, mind), &lies);
    let apart = fact && own_apart(world, rules, (body, mind), &lies) > 0;
    (night, apart)
}

/// What a night with those `with` it would leave `body` lacking of its
/// own, in per mille of a day of need (D79 amended, 29 December 2026, the
/// appreciation's lot 5): the level it carries from the nights before as
/// that night would move it ([`super::presence::ahead`]: what it expected
/// and did not receive accumulates with the absence and falls back as the
/// expectation wears). **What its own lack of it is not counted** (the
/// appreciation's lot 6, 29 December 2026: « its figure apart lacks it as
/// it lacks its figure » was the other imagined from itself, and left;
/// nothing stands in its place until a mind learns from another's acts
/// what it is to it). Before, its own lack was computed afresh each
/// evening with no memory of the night before ([`own_apart`], which
/// still says whether any of its own is apart, [`with_own`]).
pub(super) fn night_lack(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    with: &dyn Fn(BodyId) -> bool,
) -> u64 {
    let own = super::presence::ahead(world, rules, (body, mind), with);
    u64::try_from(own).unwrap_or(0)
}

/// Whether `body` lies with its own tonight, as it knows them now (law 1
/// of the nights out, 16 December 2026: home is the camp where its own
/// sleep): it has a figure, and where it lies none of its own is apart
/// ([`night_here`]: those it sees lying within the fire's reach, and
/// those it believes live there, [`super::worlds::seen_at`]).
pub(super) fn with_own(world: &World, rules: &Content, (body, mind): (&Body, &Mind)) -> bool {
    mind.attachment(world, rules, body, &|_| true)
        .figure
        .is_some()
        && !night_read(world, rules, (body.id(), mind), body.pos(), true).1
}

/// What `body` lacks of its own not `with` it tonight, in per mille of
/// a day of need ([`night_here`]; E2 of the cell): its figure apart, the
/// figure's part of its intimate need at its attachment; each
/// child of its own it cares for apart, the child's figure's part (the
/// curve at its age) at its care (D69). Its own are its notebook's.
pub(super) fn own_apart(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    with: &dyn Fn(BodyId) -> bool,
) -> u64 {
    let m = &rules.needs.moving;
    let im = u64::from(m.intimate_permille);
    let mut apart = 0;
    let held = mind.attachment(world, rules, body, &|_| true);
    if held.figure.is_some_and(|f| !with(f)) {
        let part = u64::try_from(held.part).unwrap_or(0);
        let weight = u64::try_from(held.weight).unwrap_or(0);
        let lack = im * part / 1000 * weight / 100;
        apart += lack;
    }
    let per_year = u64::from(world.calendar().days_per_age_year().max(1));
    for c in mind
        .circle(rules)
        .filter(|c| c.child && c.who != body.id() && !with(c.who))
    {
        let age = u64::try_from(world.today() - c.born).unwrap_or(0) * 1000 / per_year;
        let care = super::care_permille(rules, mind, age);
        let part = u64::from(rules.needs.ages.attachment_percent(age).min(100)) * 10;
        apart += im * part / 1000 * care / 1000;
    }
    apart
}

/// The metres a game hour of walk on the reference ground at the content's
/// speed (D32, D61), each counted as the real metres it stands for (lot
/// 1c, [`crate::content::Movement::walk_scale_permille`]): what a walk
/// ahead tires by the kilometre, an hour walked tiring as a real hour's
/// walk does.
pub(super) fn m_per_hour(world: &World, rules: &Content) -> u32 {
    let seconds_per_day = world.calendar().seconds_per_day();
    u32::try_from(
        u64::from(rules.movement.walk_speed_cm_per_s) * u64::from(seconds_per_day) / 2_400
            * rules.movement.walk_scale_permille(seconds_per_day)
            / 1000,
    )
    .unwrap_or(u32::MAX)
}

/// The minutes of walking `tiles` takes `body` at its pace on the
/// reference ground (a game minute a 1,440th of the game day).
pub(super) fn walk_minutes(world: &World, rules: &Content, body: &Body, tiles: u64) -> u64 {
    let cm = paced_cm(rules, body, rules.movement.walk_speed_cm_per_s);
    tiles.saturating_mul(tile_umin(world, cm)) / 1_000_000
}

/// What walking `minutes` costs a body starting with a need for sleep of
/// `sleep` points and a deep fatigue of `tired` points, in per mille of a
/// day of need (D61): each hour `worth.walk_permille_per_hour`, and
/// `worth.tired_permille_per_hour` more at full fatigue felt
/// ([`crate::content::Worth::felt`]), in proportion below; the fatigue
/// felt taken halfway between its start and its end, both gauges rising
/// as the body walks. Deep fatigue is the one felt on a long walk: the
/// short one comes and goes with the pauses.
pub(super) fn walk_cost(
    (rules, soi): (&Content, &super::soi::Soi),
    (sleep, tired): (u32, u32),
    minutes: u64,
    m_per_hour: u32,
) -> i64 {
    let worth = &rules.needs.worth;
    if worth.walk_permille_per_hour == 0 && worth.tired_permille_per_hour == 0 {
        return 0;
    }
    // The pressure for sleep rises by its law (D34, amended 1 December
    // 2026), at the pace it believes (lot 2).
    let sleep_up = u64::from(
        soi.sleep_after(rules, sleep, false, minutes)
            .saturating_sub(sleep.min(100)),
    );
    let tired_up = rules
        .needs
        .tiredness
        .as_ref()
        .and_then(|t| {
            t.per_hour(
                &rules.needs,
                Exertion::Walk {
                    load_permille: 0,
                    m_per_hour,
                },
            )
        })
        .map_or(0, |(_, deep)| {
            deep * soi.tires_deep(rules) / 1000 * minutes / 60 / SPENT_POINT
        });
    let rise = |up: u64, from: u32| u32::try_from((u64::from(from) + up).min(100)).unwrap_or(100);
    let start = worth.felt(sleep, tired);
    let end = worth.felt(rise(sleep_up, sleep), rise(tired_up, tired));
    let per_hour = u64::from(worth.walk_permille_per_hour) * 100
        + u64::from(worth.tired_permille_per_hour) * u64::from(start + end) / 2;
    i64::try_from(minutes * per_hour / 6_000).unwrap_or(i64::MAX)
}

/// What a walk of `tiles` set off now costs `body`, in per mille of a day
/// of need (D61, [`walk_cost`]): the part past the light at its pace in
/// the dark as it learnt it (3 December 2026, P3), in the state it is in.
pub(super) fn walk_now_cost(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &Mind,
    tiles: u64,
) -> i64 {
    let c = body.condition();
    let minutes = walk_minutes(world, rules, body, tiles);
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    let dark = minutes.saturating_sub(mind.light_umin / 1_000_000);
    let minutes_now = minutes.saturating_add(dark.saturating_mul(1000 - pace) / pace);
    walk_cost(
        (rules, &mind.soi),
        (c.fatigue.points(), c.deep_points(&rules.needs)),
        minutes_now,
        m_per_hour(world, rules),
    )
}

/// What a day's effort cost, in per mille of a day of need (D61): the
/// same weights as a walk's ([`walk_cost`]) over its ticks of effort and
/// the fatigue felt over them ([`World::effort_today`]).
pub(super) fn toil_of(world: &World, rules: &Content, effort: crate::Effort) -> u64 {
    let (ticks, felt) = (effort.ticks, effort.felt);
    let worth = &rules.needs.worth;
    let per_day = world.calendar().ticks_per_day().max(1);
    let hours_x100 = u64::from(worth.walk_permille_per_hour) * 100 * u64::from(ticks)
        + u64::from(worth.tired_permille_per_hour) * felt;
    hours_x100 * 24 / per_day / 100
}

/// The game minutes of a step of the law, as a body foresees its effort
/// and its rest (D61).
pub(super) const STEP_MINUTES: u64 = 2;

/// The longest effort a body foresees, in game minutes at its rested
/// pace: what lies beyond is the same whatever it does now.
const FORESEEN_MINUTES: u64 = 480;

/// The notch of deep fatigue, in points, by which a body knows its rhythm
/// of pauses ([`Ahead::cycle`]).
const DEEP_NOTCH: u64 = 2;

/// The notch of a minute sat's weight, in per cent ([`Ahead::cycle`]).
const SAT_NOTCH: u64 = 10;

/// The pauses a body weighs, in game minutes.
const PAUSES: [u64; 10] = [2, 4, 6, 8, 10, 13, 16, 20, 25, 30];

/// The long rests a body weighs, in game minutes.
const LONG_RESTS: [u64; 6] = [30, 45, 60, 90, 120, 180];

/// The cycle key: the effort's kind, its load, the deep fatigue, a sat
/// minute's weight, a day's ticks.
type CycleKey = (u8, u32, u32, u64, u64, u64, bool);

/// The law a cycle is weighed by: the tiredness, and the efforts' energy
/// (gathering, the hands, the walk a metre and under a load).
type Law = (Tiredness, [u32; 4]);

/// The cycles weighed, and the law they were weighed by.
type Cycles = (
    Option<Law>,
    std::collections::BTreeMap<CycleKey, Option<Cycle>>,
);

/// A step's rise not yet worked out ([`Ahead::work_kept`]).
const NOT_RISEN: (u64, u64) = (u64::MAX, u64::MAX);

thread_local! {
    /// The cycles weighed (D61): a pure memo, the same answer whatever the
    /// order of the asking.
    static CYCLES: std::cell::RefCell<Cycles> =
        const { std::cell::RefCell::new((None, std::collections::BTreeMap::new())) };
}

/// What a tired body weighs (D61; the project lead, 1 December 2026:
/// "plus il se repose et plus ils sont reposés et plus leur productivité
/// augmente").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pause {
    /// Sitting `minutes` now, then going on, costs less than going on
    /// now: it rests.
    Rest {
        /// How long it rests, in game minutes.
        minutes: u64,
    },
    /// Going on now costs no more; looked at again after `again_in` game
    /// minutes of the effort, when a pause would first win, if ever before
    /// it is done.
    Walk {
        /// When to look again, in game minutes of the effort.
        again_in: Option<u64>,
    },
}

/// What a body knows of its effort ahead, to weigh a rest (D61).
#[derive(Debug, Clone, Copy)]
pub(super) struct Ahead<'a> {
    /// The law of its tiredness.
    pub tiredness: &'a Tiredness,
    /// Its needs: the efforts' energy, which tires the deep fatigue.
    pub needs: &'a crate::content::Needs,
    /// Food in its gut: its store made again fast as it rests.
    pub fed: bool,
    /// What it does: walking (with its load and its rested speed) or
    /// gathering.
    pub exertion: Exertion,
    /// The game minutes the effort takes it rested.
    pub full: u64,
    /// A day's ticks.
    pub per_day: u64,
    /// What a minute sat weighs, in per cent of a minute: its hunger or
    /// thirst postponed ([`crate::content::Worth::need_percent`]).
    pub sat_percent: u64,
}

/// The pauses a body knows it can take as it goes (D61): from `top` short
/// fatigue it sits `minutes`, down to `low`, then goes on back up to
/// `top`, over and over, the cycle that keeps its rate highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cycle {
    top: u64,
    low: u64,
    minutes: u64,
    /// Its rate: per mille of a rested minute's effort a weighed minute.
    rate: u64,
}

impl Ahead<'_> {
    /// The ticks of a step.
    fn step(&self) -> u64 {
        (self.per_day * STEP_MINUTES / 1_440).max(1)
    }

    /// A step of the effort on `spent`: a walk covers its metres at the
    /// pace `spent` leaves it, and tires by them (by the kilometre).
    fn work(&self, spent: &mut Spent) {
        let exertion = self.at_pace(self.tiredness.permille(*spent));
        self.tiredness
            .spend(self.needs, spent, exertion, self.step(), self.per_day);
    }

    /// The effort at productivity `permille`: a walk at the pace it
    /// leaves.
    fn at_pace(&self, permille: u64) -> Exertion {
        match self.exertion {
            Exertion::Walk {
                load_permille,
                m_per_hour,
            } => Exertion::Walk {
                load_permille,
                m_per_hour: u32::try_from(u64::from(m_per_hour) * permille / 1000)
                    .unwrap_or(m_per_hour),
            },
            other => other,
        }
    }

    /// [`Ahead::work`] for the cycles' weighing, the rise of a step kept
    /// by the productivity it is taken at (`rises`, index the per mille,
    /// [`NOT_RISEN`] not yet worked out): the step's rise depends on
    /// nothing else, the same answer as `work`. `permille` is `spent`'s.
    fn work_kept(&self, spent: &mut Spent, permille: u64, rises: &mut [(u64, u64)]) {
        let slot = usize::try_from(permille).unwrap_or(usize::MAX);
        let Some(&kept) = rises.get(slot) else {
            self.work(spent);
            return;
        };
        let (short, deep) = if kept == NOT_RISEN {
            let rise = self
                .tiredness
                .rise(
                    self.needs,
                    self.at_pace(permille),
                    self.step(),
                    self.per_day,
                )
                .expect("an effort, not a rest");
            rises[slot] = rise;
            rise
        } else {
            kept
        };
        let max = 100 * SPENT_POINT;
        spent.short = (spent.short + short).min(max);
        spent.deep = (spent.deep + deep).min(max);
    }

    fn rest(&self, spent: &mut Spent, minutes: u64) {
        for _ in 0..minutes / STEP_MINUTES {
            self.tiredness.spend(
                self.needs,
                spent,
                Exertion::Rest {
                    asleep: false,
                    fed: self.fed,
                },
                self.step(),
                self.per_day,
            );
        }
    }

    /// The cycle of pauses that keeps the body's rate highest at its deep
    /// fatigue `deep` (the deep one taken as it is: it moves slowly), a
    /// minute sat weighed by `sat_percent`. Its rate over a cycle: the
    /// rested minutes of effort covered between `low` and `top`, over the
    /// minutes sat and walked. One goes on while the moment's rate beats
    /// the best a cycle gives, and pauses when it falls under it (the
    /// marginal value theorem of the foragers, Charnov 1976).
    ///
    /// A habit of the body (amended 3 December 2026): it knows its rhythm
    /// for its state by notches ([`DEEP_NOTCH`] points of deep fatigue,
    /// [`SAT_NOTCH`] per cent of a minute sat, that is ten points of
    /// hunger or thirst), and weighs it again only when its body has
    /// changed a notch: read from what was weighed before (a pure memo),
    /// the load to a twentieth of the capacity, the cycle itself weighed
    /// thousands of steps of the law at a time. Before, the deep fatigue
    /// and the hunger were taken to the point, and the memo, missing
    /// almost every time, made this 18 to 21 % of a run (the waste hunt,
    /// 3 December 2026).
    fn cycle(&self, deep: u64) -> Option<Cycle> {
        // The nearest notch.
        let notch = DEEP_NOTCH * SPENT_POINT;
        let deep = (deep + notch / 2) / notch * notch;
        let sat_percent = (self.sat_percent + SAT_NOTCH / 2) / SAT_NOTCH * SAT_NOTCH;
        let (kind, exertion) = match self.exertion {
            Exertion::Walk {
                load_permille,
                m_per_hour,
            } => {
                let load = (load_permille.min(1000) + 25) / 50 * 50;
                (
                    0,
                    Exertion::Walk {
                        load_permille: load,
                        m_per_hour: (m_per_hour + 25) / 50 * 50,
                    },
                )
            }
            Exertion::Gather => (1, Exertion::Gather),
            Exertion::Hands => (2, Exertion::Hands),
            Exertion::Rest { .. } => return None,
        };
        let (load, speed) = match exertion {
            Exertion::Walk {
                load_permille,
                m_per_hour,
            } => (load_permille, m_per_hour),
            _ => (0, 0),
        };
        let key = (kind, load, speed, deep, sat_percent, self.per_day, self.fed);
        let n = self.needs;
        let energy = [
            n.gather_kj_per_hour,
            n.hands_kj_per_hour,
            n.walk_j_per_m,
            n.walk_load_percent,
        ];
        CYCLES.with_borrow_mut(|(law, known)| {
            if law
                .as_ref()
                .is_none_or(|(t, e)| t != self.tiredness || *e != energy)
                || known.len() > 100_000
            {
                *law = Some((self.tiredness.clone(), energy));
                known.clear();
            }
            *known.entry(key).or_insert_with(|| {
                Ahead {
                    exertion,
                    sat_percent,
                    ..*self
                }
                .cycle_weighed(deep)
            })
        })
    }

    fn cycle_weighed(&self, deep: u64) -> Option<Cycle> {
        let mut rises = vec![NOT_RISEN; 1001];
        self.cycles_by(deep, &mut rises)
    }

    /// [`Ahead::cycle_weighed`] with its steps' rises and its
    /// productivity read from its tables ([`NOT_RISEN`], [`Tiredness::permille`]).
    fn cycles_by(&self, deep: u64, rises: &mut [(u64, u64)]) -> Option<Cycle> {
        let at = |short| Spent { short, deep };
        let mut best: Option<(u64, Cycle)> = None;
        for top in (10..=95).step_by(5) {
            let top = top * SPENT_POINT;
            let mut low = at(top);
            let mut sat = 0;
            for minutes in PAUSES {
                self.rest(&mut low, minutes - sat);
                sat = minutes;
                // Back up to `top`, the rested minutes covered.
                let (mut s, mut covered, mut walked) = (low, 0, 0);
                while s.short < top && walked < FORESEEN_MINUTES {
                    let permille = self.tiredness.permille(s);
                    covered += permille * STEP_MINUTES;
                    walked += STEP_MINUTES;
                    self.work_kept(&mut s, permille, rises);
                }
                let cost = minutes * self.sat_percent + walked * 100;
                // Its rate in rested minutes covered a weighed minute.
                let rate = covered * 100 / cost.max(1);
                if best.is_none_or(|(r, _)| rate > r) {
                    best = Some((
                        rate,
                        Cycle {
                            top,
                            low: low.short,
                            minutes,
                            rate,
                        },
                    ));
                }
            }
        }
        best.map(|(_, cycle)| cycle)
    }

    /// The weighed minutes doing `full` rested minutes of the effort takes
    /// from `spent`, pausing as `cycle` says: the law ticking a step at a
    /// time, a minute sat weighed by `sat_percent`.
    fn done_in(&self, mut spent: Spent, full: u64, cycle: Option<Cycle>) -> u64 {
        let target = full.min(FORESEEN_MINUTES) * 1000;
        let (mut done, mut cost) = (0, 0);
        while done < target {
            if let Some(c) = cycle
                && self.tiredness.permille(spent) < c.rate
            {
                let mut minutes = 0;
                while spent.short > c.low && minutes < 60 {
                    self.rest(&mut spent, STEP_MINUTES);
                    minutes += STEP_MINUTES;
                }
                cost += minutes * self.sat_percent;
            }
            let rate = self.tiredness.permille(spent).max(1);
            if cost >= 300 * FORESEEN_MINUTES {
                return cost + (target - done) * 100 / rate;
            }
            done += rate * STEP_MINUTES;
            cost += STEP_MINUTES * 100;
            self.work(&mut spent);
        }
        cost
    }
}

/// Whether a body, `spent` and with `ahead` of effort, rests now or goes
/// on (D61, amended 1 December 2026), by what it knows of its own body:
/// what effort and rest do to it, so the pauses it can take as it goes
/// ([`Ahead::cycle`]: the short fatigue built and healed, over and over,
/// at the rate that is highest). It pauses when its short fatigue reaches
/// the cycle's top, as long as the cycle says; a long rest when that and
/// the effort ahead, pausing so, cost less than going on now (the deep
/// fatigue, healed only once settled, is worth it on a long effort ahead).
/// Each minute sat weighs more by the hunger or thirst it postpones. No
/// threshold set by hand: the pauses, their length, a long rest or none
/// come of the comparison. Near the end of its effort, it pauses only if
/// it is done sooner so.
pub(super) fn pause_or_walk(spent: Spent, ahead: &Ahead) -> Pause {
    let full = ahead.full.min(FORESEEN_MINUTES);
    let cycle = ahead.cycle(spent.deep);
    let on = ahead.done_in(spent, full, cycle);
    let mut best = (0, on);
    let mut sat = spent;
    let mut rested = 0;
    for minutes in LONG_RESTS {
        ahead.rest(&mut sat, minutes - rested);
        rested = minutes;
        let cost = minutes * ahead.sat_percent + ahead.done_in(sat, full, ahead.cycle(sat.deep));
        if cost < best.1 {
            best = (minutes, cost);
        }
    }
    if best.0 > 0 {
        return Pause::Rest { minutes: best.0 };
    }
    let Some(cycle) = cycle else {
        return Pause::Walk { again_in: None };
    };
    if ahead.tiredness.permille(spent) < cycle.rate {
        // The pause the cycle says, if it is done sooner so.
        let mut low = spent;
        let mut minutes = 0;
        while low.short > cycle.low && minutes < 60 {
            ahead.rest(&mut low, STEP_MINUTES);
            minutes += STEP_MINUTES;
        }
        if minutes > 0
            && minutes * ahead.sat_percent + ahead.done_in(low, full, None)
                < ahead.done_in(spent, full, None)
        {
            return Pause::Rest { minutes };
        }
        return Pause::Walk { again_in: None };
    }
    // Its rate falls under the cycle's in so many minutes of the effort.
    let mut at = spent;
    let mut minutes = 0;
    while ahead.tiredness.permille(at) >= cycle.rate && minutes < full {
        ahead.work(&mut at);
        minutes += STEP_MINUTES;
    }
    Pause::Walk {
        again_in: (minutes < full).then_some(minutes.max(1)),
    }
}

/// Whether a body sat `spent`, its rest meant to last `left` game minutes
/// more, sits on (D61): weighed again as it is now, its hunger and thirst
/// grown. A pause, while its short fatigue is above the cycle's low; a
/// long rest, while the rest left and the effort after cost less than
/// going on now.
pub(super) fn sits_on(spent: Spent, ahead: &Ahead, left: u64) -> bool {
    if left == 0 {
        return false;
    }
    if let Some(cycle) = ahead.cycle(spent.deep)
        && spent.short > cycle.low
    {
        let mut low = spent;
        ahead.rest(&mut low, STEP_MINUTES);
        let full = ahead.full.min(FORESEEN_MINUTES);
        if STEP_MINUTES * ahead.sat_percent + ahead.done_in(low, full, None)
            < ahead.done_in(spent, full, None)
        {
            return true;
        }
    }
    let full = ahead.full.min(FORESEEN_MINUTES);
    let mut sat = spent;
    ahead.rest(&mut sat, left);
    left * ahead.sat_percent + ahead.done_in(sat, full, ahead.cycle(sat.deep))
        < ahead.done_in(spent, full, ahead.cycle(spent.deep))
}

#[cfg(test)]
mod tests {
    use super::night_here;
    use crate::brain::Mind;
    use crate::brain::circle::Close;
    use crate::content::Content;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{Pos, World};

    /// One seen asleep lies where it is seen (D61 amended, 30 December
    /// 2026): a head stands away from its home, one of its notebook it
    /// believes lives at its home by it. Awake, that one is supposed at
    /// the home's bed and seen here; asleep, it lies here and at no
    /// other bed; out of sight, the notebook supposes again.
    #[test]
    fn one_seen_asleep_lies_where_it_is_seen_and_at_no_other_bed() {
        let mut rules = Content::sample();
        rules.needs.company = crate::content::Company::placeholders();
        rules.needs.moving = crate::content::Moving::placeholders();
        let (home, here) = (Pos::new(10, 10), Pos::new(40, 10));
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(64, 256, Terrain::Grass),
        );
        w.tick.0 = w.calendar().ticks_per_day() / 2;
        let me = w.spawn_body(here);
        let other = w.spawn_body(here);
        let mut mind = Mind::new(home);
        mind.own.push(Close {
            who: other,
            weight: 50_000,
            peak: 50_000,
            kin: false,
            child: false,
            born: 0,
            at: Some(home),
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        let others = |w: &World, at: Pos| night_here(w, &rules, (me, &mind), at).others;
        // Awake: seen here, and supposed at the bed of its notebook.
        assert_eq!((others(&w, here), others(&w, home)), (1, 1), "awake");
        // Asleep in its sight: here, and at no other bed.
        w.bodies[1].condition.asleep = true;
        assert_eq!((others(&w, here), others(&w, home)), (1, 0), "asleep");
        // Asleep out of its sight: the notebook supposes.
        w.bodies[1].condition.asleep = false;
        let far = w.spawn_body(Pos::new(40, 250));
        w.bodies[2].condition.asleep = true;
        mind.own[0].who = far;
        let others = |w: &World, at: Pos| night_here(w, &rules, (me, &mind), at).others;
        assert_eq!((others(&w, here), others(&w, home)), (1, 1), "unseen");
    }
}
