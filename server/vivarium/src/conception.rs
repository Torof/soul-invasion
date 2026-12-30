//! The conceptions (25 November 2026): measures only, asked by the project
//! lead after the hunger bar (D58, amended): at richness 1.0 no child was
//! born after the thirteenth day on any of five seeds, every birth coming
//! from the founders' pregnancies. Since the same day the rule follows her
//! reserve's gain, not its level (D49, amended 25 November 2026): only a
//! weak woman is barred by her reserve, and the checks that reach the
//! draw are counted by her gain.
//!
//! - **Every check**: at each dawn the world's conception rule runs
//!   (`World::conceive`, every dawn since O63, 4 December 2026), each
//!   woman of the fertile years, by the first condition that bars her, in
//!   the rule's own order: with child already; weak; an infant in her
//!   arms; no act of a man held in her body's window (29 December 2026,
//!   the child comes from the act: before, no spouse, or her spouse
//!   beyond `mate_within_tiles`); all met but the quarter's draw said no;
//!   conceived.
//! - **By her balance**: the checks that reached the draw and the
//!   conceptions, by her energy balance (`Body::reserve_gain_percent`), in
//!   the classes of the law's points: even (0 or above), a deficit up to
//!   8 %, to 22 %, to 42 %, over 42 % of her day's need. Read on the world just before the tick that runs the rule
//!   (what runs before it in that tick, the spoiling, touches no body);
//!   whether she conceived is read from the world just after.
//! - **Every woman-quarter**: a woman is checked on every dawn of a
//!   quarter, each with its own draw, so the checks over-count; a quarter counts
//!   as barred by a condition when it barred her on every check, as
//!   conceived when she conceived on one, else as mixed.
//! - **The pregnancies lost**, with the day and the mother's reserve; **the
//!   births**; **by season**, the fertile women's dawns above the gate.
//!
//! It only reads the world and its events: a run gives the same world with
//! it as without it.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sim::content::Content;
use sim::time::{GameTime, Season, Tick};
use sim::{Body, BodyId, Event, Sex, World};

use crate::observed::Observed;

/// What first barred a woman at a check, in the rule's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Block {
    /// With child already.
    Pregnant,
    /// Weak: under the content's `weak_percent` of her reserve.
    Weak,
    /// An infant in her arms.
    Infant,
    /// No act of a man held in her body's window
    /// (`life.conceive_window_days`).
    NoAct,
    /// Every condition met, the quarter's draw said no.
    DrawNo,
    /// Conceived.
    Conceived,
}

/// The keys of the counts, in order.
pub const KEYS: [&str; 6] = [
    "pregnant",
    "weak",
    "infant",
    "no_act",
    "draw_no",
    "conceived",
];

impl Block {
    /// Its place in [`KEYS`].
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Block::Pregnant => 0,
            Block::Weak => 1,
            Block::Infant => 2,
            Block::NoAct => 3,
            Block::DrawNo => 4,
            Block::Conceived => 5,
        }
    }
}

/// Her energy balance at a check that reached the draw, as the keys of
/// [`GAINS`]: the classes of the law's own points (D49, amended 23
/// December 2026), in per cent of her day's need a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gain {
    /// At zero or above: her weight holds or rises.
    Even,
    /// A deficit up to 8 %: nothing changes.
    To8,
    /// A deficit over 8 % and up to 22 %.
    To22,
    /// A deficit over 22 % and up to 42 %.
    To42,
    /// A deficit over 42 %: half the chance.
    Over42,
}

/// The keys of the balance's counts, in order.
pub const GAINS: [&str; 5] = [
    "even",
    "deficit_to_8",
    "deficit_to_22",
    "deficit_to_42",
    "deficit_over_42",
];

impl Gain {
    /// Her class, from her balance.
    #[must_use]
    pub fn of(gain_percent: i64) -> Gain {
        match gain_percent {
            0.. => Gain::Even,
            -8..=-1 => Gain::To8,
            -22..=-9 => Gain::To22,
            -42..=-23 => Gain::To42,
            _ => Gain::Over42,
        }
    }

    fn index(self) -> usize {
        match self {
            Gain::Even => 0,
            Gain::To8 => 1,
            Gain::To22 => 2,
            Gain::To42 => 3,
            Gain::Over42 => 4,
        }
    }
}

/// The first condition that bars a woman, in `World::conceive`'s order;
/// `None` when all are met (the draw then decides). `weak`: her reserve
/// leaves her no chance (D49, amended 25 November 2026).
#[must_use]
pub fn first_block(pregnant: bool, weak: bool, infant: bool, act: Option<BodyId>) -> Option<Block> {
    if pregnant {
        return Some(Block::Pregnant);
    }
    if weak {
        return Some(Block::Weak);
    }
    if infant {
        return Some(Block::Infant);
    }
    act.is_none().then_some(Block::NoAct)
}

/// A woman's quarter: what barred her at each of its checks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quarter {
    /// The checks, in order.
    pub checks: Vec<Block>,
}

impl Quarter {
    /// What the quarter counts as: conceived on any check; else the one
    /// condition that barred every check; else `None`, mixed.
    #[must_use]
    pub fn verdict(&self) -> Option<Block> {
        if self.checks.contains(&Block::Conceived) {
            return Some(Block::Conceived);
        }
        let first = *self.checks.first()?;
        self.checks.iter().all(|&b| b == first).then_some(first)
    }
}

/// A pregnancy lost (D49: she grew weak).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost {
    /// The day, from 1.
    pub day: u64,
    /// The mother.
    pub mother: BodyId,
    /// Her reserve left then, in per cent, read at the loss's tick.
    pub reserve_percent: u64,
}

/// A season's fertile women at dawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeasonDawns {
    /// Fertile women, counted at every dawn.
    pub fertile: u64,
    /// Of them, her reserve rising (a gain over 0).
    pub rising: u64,
    /// Fertile women neither with child nor with an infant in her arms.
    pub free: u64,
    /// Of them, her reserve rising.
    pub free_rising: u64,
}

/// The probe.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConceptionProbe {
    /// Every check by what first barred her, as [`KEYS`].
    pub checks: [u64; KEYS.len()],
    /// Each woman's quarters: (woman, age-year, quarter).
    pub quarters: BTreeMap<(BodyId, u64, u8), Quarter>,
    /// The checks that reached the draw by her gain, as [`GAINS`]: (the
    /// checks, the conceptions).
    pub by_gain: [(u64, u64); GAINS.len()],
    /// The pregnancies lost, in order.
    pub lost: Vec<Lost>,
    /// The days of the births, in order.
    pub births: Vec<u64>,
    /// The dawns by (cycle, season).
    pub seasons: BTreeMap<(u64, Season), SeasonDawns>,
    /// The conceptions by who the father is to the mother that dawn
    /// (29 December 2026): her partner ([`Observed::partner`], the other
    /// of her latest observed pair; lot 9, step 2), another man while she
    /// has a partner in the world, a man while she has none.
    pub fathers: [u64; 3],
    /// The same split against the second reading of the observed pairs
    /// ([`Observed::act_partners`], the « mutual first act partner »
    /// pairs): the father one of her first act partners, another man
    /// while one of them is in the world, a man while she has none.
    pub fathers_first_act: [u64; 3],
    /// The children born in the run.
    pub born: Vec<BodyId>,
    /// The living children born in the run, at its end, by who holds
    /// them his in his own head (29 December 2026, the father is a
    /// belief): the children; those their mother's partner holds
    /// his; those the register's father holds his; those another man
    /// holds his; those no man holds his.
    pub held: [u64; 5],
    /// The living heads at the run's end, by what each holds of a child
    /// to come (29 December 2026, `sim::brain` `child`): the founders
    /// and those born in the run; of each, those who hold a length a
    /// child takes, and those who hold that a child comes of an act.
    pub lore: [[u64; 3]; 2],
    /// The times a man began to believe a child to come his.
    pub expecting: u64,
    /// The content's `conceive_gain_days`: the dawns her gain is read over.
    pub gain_days: u32,
    /// The women who met every condition at the dawn being stepped, with
    /// her quarter's key and her gain's band: the world tells after the
    /// tick whether she conceived.
    pending: Vec<(u64, BodyId, u64, u8, Gain)>,
}

/// Her reserve left in per cent of the whole.
fn reserve(woman: &Body, content: &Content) -> u64 {
    let c = woman.condition();
    let (left, whole) = (
        c.reserve_left_j(&content.needs),
        c.reserve_j(&content.needs),
    );
    (left * 100).checked_div(whole).unwrap_or(0)
}

impl ConceptionProbe {
    /// A probe for a run under `content`.
    #[must_use]
    pub fn new(content: &Content) -> Self {
        ConceptionProbe {
            gain_days: content.needs.life.conceive_gain_days,
            ..ConceptionProbe::default()
        }
    }

    /// The run's end: who holds each living child born in the run his
    /// ([`ConceptionProbe::held`]).
    pub fn end(
        &mut self,
        (world, content, brains): (&World, &Content, &sim::brain::Brains),
        observed: &Observed,
    ) {
        for body in world.bodies() {
            let (length, gives) = brains.child_lore(world, content, body.id());
            let row = &mut self.lore[usize::from(self.born.contains(&body.id()))];
            row[0] += 1;
            row[1] += u64::from(length);
            row[2] += u64::from(gives);
        }
        self.expecting = brains.expecting_begun();
        for child in world
            .bodies()
            .iter()
            .filter(|b| self.born.contains(&b.id()))
        {
            let men = brains.hold_theirs(world, child.id());
            let spouse = child.mother().and_then(|m| observed.partner(m));
            let father = child.father();
            let another = men.iter().any(|&m| Some(m) != spouse && Some(m) != father);
            self.held[0] += 1;
            self.held[1] += u64::from(spouse.is_some_and(|s| men.contains(&s)));
            self.held[2] += u64::from(father.is_some_and(|f| men.contains(&f)));
            self.held[3] += u64::from(another);
            self.held[4] += u64::from(men.is_empty());
        }
    }

    /// Before each tick: when the tick to come is a dawn, the fertile
    /// women's season; when it is a dawn the rule runs at, each fertile
    /// woman's first bar, read on the world as the rule will find it.
    pub fn before(&mut self, world: &World, content: &Content) {
        if !world.life() {
            return;
        }
        let next: GameTime = world.calendar().time_at(Tick(world.tick().0 + 1));
        if !next.is_day_start() {
            return;
        }
        let life = &content.needs.life;
        let mut season = SeasonDawns::default();
        for woman in world.bodies() {
            if woman.sex() != Sex::Female || !life.is_fertile(world.age_milli(woman)) {
                continue;
            }
            let pregnant = woman.pregnant().is_some();
            let gain = woman.reserve_gain_percent(&content.needs);
            let rising = gain > 0;
            let infant = world
                .bodies()
                .iter()
                .any(|b| b.carried_by() == Some(woman.id()));
            season.fertile += 1;
            season.rising += u64::from(rising);
            if !pregnant && !infant {
                season.free += 1;
                season.free_rising += u64::from(rising);
            }
            let act = world.seed_held(life, woman).map(|s| s.man);
            let quarter = self
                .quarters
                .entry((woman.id(), next.age_year, next.age_quarter))
                .or_default();
            // The rule's own chance: nil only for a weak woman, or with no
            // table at all.
            let chance = sim::life::conceive_chance(woman, &content.needs);
            if let Some(block) = first_block(pregnant, chance == 0, infant, act) {
                self.checks[block.index()] += 1;
                quarter.checks.push(block);
            } else {
                let band = Gain::of(gain);
                self.by_gain[band.index()].0 += 1;
                self.pending
                    .push((next.day, woman.id(), next.age_year, next.age_quarter, band));
            }
        }
        let s = self.seasons.entry((next.cycle, next.season)).or_default();
        s.fertile += season.fertile;
        s.rising += season.rising;
        s.free += season.free;
        s.free_rising += season.free_rising;
    }

    /// After each tick: whether the women who met every condition
    /// conceived (with child since today; one dead in that very tick counts
    /// as the draw's no), and the tick's losses and births.
    pub fn after(
        &mut self,
        (world, content): (&World, &Content),
        observed: &Observed,
        events: &[Event],
    ) {
        let today = world.today();
        for (_, woman, year, quarter, band) in std::mem::take(&mut self.pending) {
            let conceived = world
                .body(woman)
                .and_then(Body::pregnant)
                .is_some_and(|p| p.since_day == today);
            let block = if conceived {
                self.by_gain[band.index()].1 += 1;
                if let Some(mother) = world.body(woman) {
                    let father = mother.pregnant().map(|p| p.father);
                    // Her partner, the other of her latest observed pair,
                    // while in the world.
                    let partner = observed.partner(woman);
                    let which = match partner.filter(|s| world.body(*s).is_some()) {
                        Some(s) if Some(s) == father => 0,
                        Some(_) => 1,
                        None => 2,
                    };
                    self.fathers[which] += 1;
                    let firsts = observed.act_partners(woman);
                    let which = if father.is_some_and(|f| firsts.contains(&f)) {
                        0
                    } else if firsts.iter().any(|s| world.body(*s).is_some()) {
                        1
                    } else {
                        2
                    };
                    self.fathers_first_act[which] += 1;
                }
                Block::Conceived
            } else {
                Block::DrawNo
            };
            self.checks[block.index()] += 1;
            self.quarters
                .entry((woman, year, quarter))
                .or_default()
                .checks
                .push(block);
        }
        let day = world.time().day;
        for event in events {
            match event {
                Event::PregnancyLost { mother, .. } => self.lost.push(Lost {
                    day,
                    mother: *mother,
                    reserve_percent: world.body(*mother).map_or(0, |b| reserve(b, content)),
                }),
                Event::BodyBorn { body, .. } => {
                    self.births.push(day);
                    self.born.push(*body);
                }
                _ => {}
            }
        }
    }

    /// The woman-quarters by verdict, as [`KEYS`] and then the mixed.
    #[must_use]
    pub fn by_quarter(&self) -> ([u64; KEYS.len()], u64) {
        let mut counts = [0; KEYS.len()];
        let mut mixed = 0;
        for q in self.quarters.values() {
            match q.verdict() {
                Some(b) => counts[b.index()] += 1,
                None => mixed += 1,
            }
        }
        (counts, mixed)
    }

    /// The `conception` block of the data.
    #[must_use]
    pub fn json(&self) -> Value {
        let keyed = |counts: &[u64; KEYS.len()]| {
            let map: serde_json::Map<String, Value> = KEYS
                .iter()
                .zip(counts)
                .map(|(k, n)| ((*k).to_string(), json!(n)))
                .collect();
            Value::Object(map)
        };
        let (quarters, mixed) = self.by_quarter();
        let mut woman_quarters = keyed(&quarters);
        woman_quarters["mixed"] = json!(mixed);
        woman_quarters["total"] = json!(self.quarters.len());
        let by_gain: serde_json::Map<String, Value> = GAINS
            .iter()
            .zip(&self.by_gain)
            .map(|(k, (met, conceived))| {
                (
                    (*k).to_string(),
                    json!({ "met": met, "conceived": conceived }),
                )
            })
            .collect();
        json!({
            "gain_days": self.gain_days,
            "checks": keyed(&self.checks),
            "by_gain": by_gain,
            "woman_quarters": woman_quarters,
            "lost": self.lost.iter().map(|l| json!({
                "day": l.day,
                "mother": l.mother.0,
                "reserve_percent": l.reserve_percent,
            })).collect::<Vec<_>>(),
            "fathers": json!({
                "partner": self.fathers[0],
                "other": self.fathers[1],
                "no_partner": self.fathers[2],
            }),
            "fathers_first_act": json!({
                "partner": self.fathers_first_act[0],
                "other": self.fathers_first_act[1],
                "no_partner": self.fathers_first_act[2],
            }),
            "held": json!({
                "children": self.held[0],
                "partner": self.held[1],
                "register_father": self.held[2],
                "another": self.held[3],
                "nobody": self.held[4],
            }),
            "lore": json!({
                "founders": self.lore[0][0],
                "founders_length": self.lore[0][1],
                "founders_act_gives": self.lore[0][2],
                "born": self.lore[1][0],
                "born_length": self.lore[1][1],
                "born_act_gives": self.lore[1][2],
                "expecting_begun": self.expecting,
            }),
            "births": self.births.len(),
            "birth_days": self.births,
            "seasons": self.seasons.iter().map(|(&(cycle, season), s)| json!({
                "cycle": cycle,
                "season": season,
                "fertile_dawns": s.fertile,
                "rising": s.rising,
                "free_dawns": s.free,
                "free_rising": s.free_rising,
            })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use sim::time::Calendar;

    use super::*;
    use crate::{Settings, WorldKind, load_content, run_with};

    /// Two fed tribes of six grown on a patch, a fortnight: the departure's
    /// couples meet the quarter's dawns. Every check falls in one count,
    /// every woman-quarter in one verdict; the conceptions are read from
    /// the world's own pregnancies; the births and losses are the run's.
    #[test]
    fn every_check_and_every_quarter_is_counted_once() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = load_content(&dir).expect("the repository's content reads and validates");
        let settings = Settings {
            world: WorldKind::Patch { side: 60 },
            people: 6,
            start: crate::Start::Founders,
            days: 14,
            ticks_per_second: 1,
            seconds_per_day: Calendar::DEFAULT_SECONDS_PER_DAY,
            days_per_cycle: Calendar::DEFAULT_DAYS_PER_CYCLE,
            age_years_per_cycle: Calendar::DEFAULT_AGE_YEARS_PER_CYCLE,
            seed: 5,
            content: None,
            lands: None,
            brain: true,
            tribes: 2,
            children: 1,
            infants: 1,
            adult_years: (18, 30),
            fed: true,
            trials: true,
            hands_known: 0,
            strikes: Vec::new(),
            fire: true,
            decisions: true,
            moves: true,
            pooling: true,
            care: true,
            trips: true,
            problems: true,
            old_wakes: false,
            old_illness: false,
            learning: true,
            learning_act: true,
            search: true,
            objective_thirst: false,
            water_held: true,
            thirst_problem: true,
            water_trips: true,
            written_judge: false,
            continents: None,
            helpers: 0,
            journal: None,
            count_well: false,
            count_trust: false,
            shadow: false,
            pesee: false,
            scene: None,
        };
        let report = run_with(&settings, &content).expect("the run runs");
        let probe = &report.conception;
        let checks: u64 = probe.checks.iter().sum();
        assert!(checks > 0, "{probe:?}");
        let listed: usize = probe.quarters.values().map(|q| q.checks.len()).sum();
        assert_eq!(checks, listed as u64);
        assert!(probe.quarters.values().all(|q| !q.checks.is_empty()));
        let (quarters, mixed) = probe.by_quarter();
        assert_eq!(
            quarters.iter().sum::<u64>() + mixed,
            probe.quarters.len() as u64
        );
        let conceived = Block::Conceived.index();
        assert!(
            probe.checks[conceived] > 0,
            "the fed couples conceive: {probe:?}"
        );
        assert_eq!(
            quarters[conceived], probe.checks[conceived],
            "once a quarter at most"
        );
        let born = report.people.values().filter(|p| p.born_in_run).count();
        assert_eq!(probe.births.len(), born);
        let lost: usize = report.people.values().map(|p| p.lost.len()).sum();
        assert_eq!(probe.lost.len(), lost);
        assert!(
            probe
                .seasons
                .values()
                .all(|s| s.rising <= s.fertile && s.free_rising <= s.free)
        );
        let drawn: u64 = probe.by_gain.iter().map(|g| g.0).sum();
        let by_gain: u64 = probe.by_gain.iter().map(|g| g.1).sum();
        assert_eq!(
            drawn,
            probe.checks[Block::DrawNo.index()] + probe.checks[conceived],
            "every check at the draw has a band"
        );
        assert_eq!(by_gain, probe.checks[conceived]);
        let data: Value = serde_json::from_str(&report.json()).expect("the file is JSON");
        let c = &data["conception"];
        assert_eq!(c["woman_quarters"]["total"], json!(probe.quarters.len()));
        assert_eq!(c["checks"]["conceived"], json!(probe.checks[conceived]));
        assert_eq!(c["gain_days"], json!(content.needs.life.conceive_gain_days));
        assert_eq!(c["by_gain"]["even"]["met"], json!(probe.by_gain[0].0));
    }

    #[test]
    fn the_first_bar_follows_the_rules_order() {
        let man = Some(BodyId(7));
        assert_eq!(first_block(true, true, true, None), Some(Block::Pregnant));
        assert_eq!(first_block(false, true, true, man), Some(Block::Weak));
        assert_eq!(first_block(false, false, true, None), Some(Block::Infant));
        assert_eq!(first_block(false, false, false, None), Some(Block::NoAct));
        assert_eq!(first_block(false, false, false, man), None);
        let mut seen: Vec<usize> = [
            Block::Pregnant,
            Block::Weak,
            Block::Infant,
            Block::NoAct,
            Block::DrawNo,
            Block::Conceived,
        ]
        .iter()
        .map(|b| b.index())
        .collect();
        seen.dedup();
        assert_eq!(seen, (0..KEYS.len()).collect::<Vec<_>>());
    }

    #[test]
    fn a_quarter_is_barred_only_by_what_barred_every_check() {
        let q = |checks: &[Block]| Quarter {
            checks: checks.to_vec(),
        };
        assert_eq!(q(&[Block::NoAct; 4]).verdict(), Some(Block::NoAct));
        assert_eq!(
            q(&[
                Block::NoAct,
                Block::Conceived,
                Block::Pregnant,
                Block::Pregnant
            ])
            .verdict(),
            Some(Block::Conceived)
        );
        assert_eq!(q(&[Block::NoAct, Block::DrawNo]).verdict(), None);
        assert_eq!(q(&[Block::Weak, Block::Weak]).verdict(), Some(Block::Weak));
        assert_eq!(q(&[]).verdict(), None);
    }

    #[test]
    fn a_gain_falls_in_one_band() {
        assert_eq!(Gain::of(30), Gain::Even);
        assert_eq!(Gain::of(0), Gain::Even);
        assert_eq!(Gain::of(-1), Gain::To8);
        assert_eq!(Gain::of(-8), Gain::To8);
        assert_eq!(Gain::of(-9), Gain::To22);
        assert_eq!(Gain::of(-22), Gain::To22);
        assert_eq!(Gain::of(-42), Gain::To42);
        assert_eq!(Gain::of(-43), Gain::Over42);
        let bands: Vec<usize> = [Gain::Even, Gain::To8, Gain::To22, Gain::To42, Gain::Over42]
            .into_iter()
            .map(Gain::index)
            .collect();
        assert_eq!(bands, (0..GAINS.len()).collect::<Vec<_>>());
    }
}
