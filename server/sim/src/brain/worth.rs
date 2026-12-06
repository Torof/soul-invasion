//! What a choice is worth (D61; the project lead, 30 November 2026:
//! "avant d'agir, chacun compare ce qu'il espère y gagner, ce que ça lui
//! coûtera et ce qu'il risque, selon ce qu'il veut à ce moment-là et dans
//! l'état où il est, fatigué ou effrayé. Après coup, il juge avec les
//! mêmes poids").
//!
//! One frame, two readers. At the trip's choice ([`super::trip_turn`])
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

use crate::content::{Content, Exertion, PART_MILLI_MAX, SPENT_POINT, Spent, Tiredness};
use crate::map::Pos;
use crate::{Body, BodyId, World};

use super::{Mind, need_kj_per_day, paced_cm, tile_umin, within};

/// A choice's worth, in per mille of a day of need (D61).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Worth {
    /// What it hopes to gain.
    pub gain: i64,
    /// What it will cost.
    pub cost: i64,
    /// What it risks (nothing yet: fear comes next).
    pub risk: i64,
}

impl Worth {
    /// Its gain less its cost less its risk.
    pub fn value(self) -> i64 {
        self.gain - self.cost - self.risk
    }
}

/// The members of its family a body lies apart from a night (D61, as
/// D56's `family_left` counts them for a move).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Apart {
    /// Its living spouse lies elsewhere.
    pub spouse: bool,
    /// Its living children under sixteen who lie elsewhere.
    pub children: u32,
}

/// Who a body would sleep with, as it knows it: the others within the
/// fire's reach and whether its spouse is among them; its family apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Night {
    /// The others with it.
    pub others: u32,
    /// Its spouse among them.
    pub spouse_here: bool,
    /// Its family apart.
    pub apart: Apart,
}

/// What a night lacks a body of sociability `sociable` in company and in
/// family, in per mille of a day of need (D61; with D50's weights of
/// 30 November 2026, the project lead: "On va faire rentrer le poids de
/// la famille. Il y a aussi le poids de la solitude. Certains qui aiment
/// bien la solitude auront plus de facilité à dormir dehors, mais ceux qui
/// n'aiment pas vont plus rentrer chez eux"). The weights a move is
/// chosen with: the company too few others leave it lacking, its spouse
/// counting `company.spouse_counts` companions
/// ([`crate::content::Company::lacking_hundredths`]); each member of its
/// family apart, its spouse `family.spouse_permille`, each young child
/// `family.child_permille`. Each part by its weight in the frame
/// (`worth.company_percent`, `worth.family_percent`): zero, nothing.
pub(super) fn night_ties(rules: &Content, sociable: u8, night: Night) -> u64 {
    let (company, family, worth) = (
        &rules.needs.company,
        &rules.needs.family,
        &rules.needs.worth,
    );
    let alone = if worth.company_percent == 0 {
        0
    } else {
        let mut hundredths = u64::from(night.others) * 100;
        if night.spouse_here {
            hundredths += u64::from(company.spouse_counts.saturating_sub(1)) * 100;
        }
        company.lacking_hundredths(sociable, hundredths) * u64::from(worth.company_percent) / 100
    };
    let apart = if worth.family_percent == 0 {
        0
    } else {
        let spouse = if night.apart.spouse {
            u64::from(family.spouse_permille)
        } else {
            0
        };
        (spouse + u64::from(family.child_permille) * u64::from(night.apart.children))
            * u64::from(worth.family_percent)
            / 100
    };
    alone + apart
}

/// Whether the frame weighs the family or the company at all.
pub(super) fn weighs_ties(rules: &Content) -> bool {
    let worth = &rules.needs.worth;
    worth.on() && (worth.family_percent > 0 || worth.company_percent > 0)
}

/// What `id` standing at `here` would sleep with if it lay here tonight:
/// the others it sees within the fire's reach (`trials.imitate_tiles`),
/// its spouse among them or not, its young children here or not.
pub(super) fn night_here(
    world: &World,
    rules: &Content,
    (id, mind): (BodyId, &Mind),
    here: Pos,
) -> Night {
    let reach = i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX);
    let spouse = world.body(id).and_then(Body::spouse);
    let mut night = Night::default();
    let mut spouse_alive = false;
    for b in world.bodies() {
        if b.id() == id || b.condition().vitality.points() == 0 {
            continue;
        }
        let near = within(b.pos(), here, reach);
        let infant = world.is_infant(b, rules);
        if near && !infant {
            night.others += 1;
        }
        if Some(b.id()) == spouse {
            spouse_alive = true;
            night.spouse_here = near;
        }
        // Its young: with the dependence count deciding, a child it fed
        // lately (D69, step 3); else one under sixteen.
        let young = if rules.needs.dependence.decides() {
            mind.dependence.given_to(b.id()) > 0
        } else {
            world.age_milli(b) < 16_000
        };
        let child = (b.mother() == Some(id) || b.father() == Some(id)) && young;
        if child && !near {
            night.apart.children += 1;
        }
    }
    night.apart.spouse = spouse_alive && !night.spouse_here;
    night
}

/// The metres a game hour of walk on the reference ground at the content's
/// speed (D32, D61): what a walk ahead tires by the kilometre.
pub(super) fn m_per_hour(world: &World, rules: &Content) -> u32 {
    u32::try_from(
        u64::from(rules.movement.walk_speed_cm_per_s)
            * u64::from(world.calendar().seconds_per_day())
            / 2_400,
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
    rules: &Content,
    (sleep, tired): (u32, u32),
    minutes: u64,
    m_per_hour: u32,
) -> i64 {
    let worth = &rules.needs.worth;
    if worth.walk_permille_per_hour == 0 && worth.tired_permille_per_hour == 0 {
        return 0;
    }
    // The pressure for sleep rises by its law (D34, amended 1 December
    // 2026), else by the day's rate.
    let sleep_up = rules.needs.sleep.as_ref().map_or(
        u64::from(rules.needs.fatigue_per_day_awake) * minutes / 1_440,
        |law| {
            let full = 100 * 1_440;
            let raw = law.pressure(
                u64::from(sleep.min(100)) * 1_440,
                full,
                false,
                minutes,
                1_440,
            );
            (raw / 1_440).saturating_sub(u64::from(sleep))
        },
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
        .map_or(0, |(_, deep)| deep * minutes / 60 / SPENT_POINT);
    let rise = |up: u64, from: u32| u32::try_from((u64::from(from) + up).min(100)).unwrap_or(100);
    let start = worth.felt(sleep, tired);
    let end = worth.felt(rise(sleep_up, sleep), rise(tired_up, tired));
    let per_hour = u64::from(worth.walk_permille_per_hour) * 100
        + u64::from(worth.tired_permille_per_hour) * u64::from(start + end) / 2;
    i64::try_from(minutes * per_hour / 6_000).unwrap_or(i64::MAX)
}

/// The deep fatigue `body` will wake with after tonight's sleep: what it
/// has now, asleep through a night as long as the last it lived
/// (`night_ticks`, K8, 2 December 2026; before, the season's read on the
/// calendar), by the law it knows ([`crate::content::Tiredness::spend`],
/// ten minutes a step).
pub(super) fn rested(world: &World, rules: &Content, body: &Body, night_ticks: u64) -> u32 {
    let Some(tiredness) = &rules.needs.tiredness else {
        return 0;
    };
    let per_day = world.calendar().ticks_per_day();
    let step = per_day / 144;
    let mut spent = body.condition().spent();
    let mut gut = body.condition().gut_j;
    let passed = u64::from(rules.needs.gut_kj_per_hour) * 1000 / 6;
    for _ in 0..(144 * night_ticks / per_day.max(1)).min(144) {
        let fed = rules.needs.fed(gut);
        tiredness.spend(
            &rules.needs,
            &mut spent,
            Exertion::Rest { asleep: true, fed },
            step,
            per_day,
        );
        gut = gut.saturating_sub(passed);
    }
    u32::try_from(spent.deep / SPENT_POINT).unwrap_or(100)
}

/// What the trip's choice weighs, staying out against going home (D61):
/// both options' worth and the fatigue it feels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct TripWorth {
    /// Going home now.
    pub home: Worth,
    /// Staying out (or going on) tonight, home after a night's rest.
    pub out: Worth,
    /// The fatigue it feels now, 0 to 100.
    pub felt: u32,
}

/// The worth of going home now and of staying out tonight for `body` at
/// `here`, `home_tiles` from its home (D61). The walk home costs what it
/// costs now, or after tonight's rest ([`walk_cost`], [`rested`]); the
/// night is worth what it would lack it, here with whom it sees, at home
/// with whom it slept the last night it slept there ([`Mind::home_night`]);
/// the food it sees (`food_kj`, an hour of the best plant in sight) by
/// `worth.food_percent`. The walk back from farther after going on is not
/// counted, nor the food hoped beyond: the objective's piece.
pub(super) fn trip_worth(
    world: &World,
    rules: &Content,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
    (home_tiles, food_kj): (u64, Option<u64>),
) -> TripWorth {
    let c = body.condition();
    let (sleep, tired) = (c.fatigue.points(), c.weariness.points());
    let minutes = walk_minutes(world, rules, body, home_tiles);
    // The walk home now, past the light at its pace in the dark as it
    // learnt it (3 December 2026, P3); tomorrow's, rested, by day.
    let pace = u64::from(mind.night_pace.unwrap_or(1000).clamp(1, 1000));
    let dark = minutes.saturating_sub(mind.light_umin / 1_000_000);
    let minutes_now = minutes.saturating_add(dark.saturating_mul(1000 - pace) / pace);
    let mut trip = TripWorth {
        felt: rules.needs.worth.felt(sleep, tired),
        ..TripWorth::default()
    };
    let speed = m_per_hour(world, rules);
    trip.home.cost = walk_cost(rules, (sleep, tired), minutes_now, speed);
    let rest = rested(world, rules, body, mind.sky.night_ticks());
    trip.out.cost = walk_cost(rules, (0, rest), minutes, speed);
    if weighs_ties(rules) {
        let out = night_here(world, rules, (id, mind), here);
        let at_home = mind.home_night.unwrap_or(out);
        let lack = |night| i64::try_from(night_ties(rules, mind.sociable, night)).unwrap_or(0);
        trip.out.gain -= lack(out);
        trip.home.gain -= lack(at_home);
    }
    let food = u64::from(rules.needs.worth.food_percent);
    if food > 0
        && let Some(kj) = food_kj
    {
        let need = need_kj_per_day(rules, body).max(1);
        trip.out.gain += i64::try_from(kj * 1000 / need * food / 100).unwrap_or(0);
    }
    trip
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

/// The productivity a fatigue leaves, by its two parts
/// ([`Tiredness::part_permille`]), read once each for a law: the weighing
/// of a cycle reads it tens of thousands of times. [`NOT_READ`] where not
/// yet read.
#[derive(Debug, Default)]
struct Parts {
    /// The curves the tables are of.
    curves: Option<(Curve, Curve)>,
    short: Vec<u16>,
    deep: Vec<u16>,
}

/// A curve of the law of tiredness: (fatigue, per cent) points.
type Curve = Vec<(u32, u32)>;

/// A part of the productivity not yet read ([`Parts`]).
const NOT_READ: u16 = u16::MAX;

impl Parts {
    /// The tables of `law`'s curves, emptied when the curves changed.
    fn ready_for(&mut self, law: &Tiredness) {
        let same = self
            .curves
            .as_ref()
            .is_some_and(|(s, d)| *s == law.short_percent && *d == law.deep_percent);
        if !same {
            self.curves = Some((law.short_percent.clone(), law.deep_percent.clone()));
            let slots = usize::try_from(PART_MILLI_MAX + 1).expect("small");
            self.short = vec![NOT_READ; slots];
            self.deep = vec![NOT_READ; slots];
        }
    }

    /// [`Tiredness::permille`] of `law` at `spent`, the law the tables
    /// are ready for.
    fn permille(&mut self, law: &Tiredness, spent: Spent) -> u64 {
        let mut part = |deep: bool, raw: u64| {
            let milli = Tiredness::part_milli(raw);
            let table = if deep {
                &mut self.deep
            } else {
                &mut self.short
            };
            let slot = &mut table[usize::try_from(milli).expect("small")];
            if *slot == NOT_READ {
                *slot = u16::try_from(law.part_permille(deep, milli)).expect("at most 1000");
            }
            u64::from(*slot)
        };
        part(false, spent.short) * part(true, spent.deep) / 1000
    }
}

/// A step's rise not yet worked out ([`Ahead::work_kept`]).
const NOT_RISEN: (u64, u64) = (u64::MAX, u64::MAX);

thread_local! {
    /// The productivity read for the cycles' weighing ([`Parts`]).
    static PARTS: std::cell::RefCell<Parts> = std::cell::RefCell::new(Parts::default());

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
        PARTS.with_borrow_mut(|parts| {
            parts.ready_for(self.tiredness);
            self.cycles_by(deep, &mut rises, parts)
        })
    }

    /// [`Ahead::cycle_weighed`] with its steps' rises and its
    /// productivity read from tables ([`NOT_RISEN`], [`Parts`]).
    fn cycles_by(&self, deep: u64, rises: &mut [(u64, u64)], parts: &mut Parts) -> Option<Cycle> {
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
                    let permille = parts.permille(self.tiredness, s);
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
