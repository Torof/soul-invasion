//! The vivarium (D41): a world of the simulation under glass, run headless
//! and accelerated, with no network and no clock, and an HTML report per
//! run the project lead reads: the map, four curves, the chronicle, a
//! page per person, the speed and the named factors; and, beside the page,
//! the same report as data, a JSON file the laboratory (D52) reads
//! ([`json`], `docs/10-vivarium-data.md`).
//!
//! This crate depends on `sim` alone. The world is born as the server
//! would bear it (the content read from the same files), the people are
//! born at the camp, and the ticks run as fast as the machine allows;
//! what the report says of a seed is what the game would do with it. The
//! same settings give the same report, byte for byte but for the timing
//! line ([`Report::fixed`] against [`Report::html`]), which the
//! determinism test holds.

#![warn(clippy::float_arithmetic)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use sim::brain::{
    Act, Brains, Checked, Doubted, GoalEnd, GoalTo, GroupEnd, Mind, News, NightLived, PlaceKey,
    Unheard, Way, Ways, Weighed, Why,
};
use sim::content::{Content, Decisions, Fire, Moving, Trials};
use sim::map::{Map, Pos, Terrain};
use sim::memory::{Access, Record, RecordId};
use sim::time::Calendar;
use sim::{Blockage, BodyId, Death, Event, Intention, Sex, World};

// --- the food carried home (25 November 2026): its own module ---
pub mod carried;
// --- end of the food carried home ---
// --- the scarcity chain (24 November 2026): its own module ---
mod books;
pub mod burning;
pub mod chain;
// --- end of the scarcity chain ---
// --- the moves traced (25 December 2026): its own module ---
pub mod moved;
// --- the conceptions (25 November 2026): its own module ---
pub mod conception;
// --- end of the conceptions ---
// --- the meetings between tribes (25 November 2026): its own module ---
pub mod meetings;
// --- end of the meetings between tribes ---
// --- the mental map (4 December 2026, the passages of 26 November
// before it): its own module ---
pub mod carte;
// --- end of the mental map ---
pub mod children;
pub mod continents;
pub mod cost;
pub mod hands;
pub mod heap;
pub mod illness;
pub mod inventory;
pub mod wood;
// --- learning causes (27 November 2026): their own module ---
pub mod learning;
// --- end of learning causes ---
// --- the search for an absent kin (27 November 2026): its own module ---
pub mod search;
pub mod sectors;
mod sequel;
pub mod tracts;
// --- water held in a hollow (29 November 2026) ---
pub mod water;
// --- end of water held in a hollow ---
// --- gain, cost and risk: fatigue (30 November 2026) ---
pub mod fatigue;
// --- end of gain, cost and risk ---
// --- who is at the evening fire (2 December 2026) ---
pub mod belong;
pub mod fire;
pub mod lack;
// --- gathering by patch, step 0 (7 December 2026) ---
pub mod gather_ends;
pub mod gathering;
// --- the campements (D64, 2 December 2026) ---
pub mod camps;
// --- end of the search for an absent kin ---
pub mod journal;
pub mod json;
pub mod land_food;
pub mod lands;
// --- the hearth's pooling (25 November 2026): its own module ---
pub mod couples;
mod hunger_signals;
pub mod nights;
pub mod observed;
pub mod place;
mod thirst_spells;
// --- the walks as they were (4 December 2026) ---
pub mod pesee;
pub mod pooling;
pub mod trust;
pub mod walks;
pub mod well;
// --- end of the hearth's pooling ---
pub mod planche;
pub mod png;
// --- the problems (26 November 2026): their own module ---
pub mod problems;
// --- end of the problems ---
// --- the objective slot (28 November 2026): its own module ---
pub mod objectives;
// --- end of the objective slot ---
pub mod pyramid;
// --- the theatre (D74, 24 December 2026): its own modules ---
pub mod theatre;
pub mod turn;
// --- end of the theatre ---

/// Nanoseconds since `started`, saturated: a measure.
fn elapsed_ns(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Where the content is looked for when no directory is given: as the
/// server does, from the working directory up.
pub const CONTENT_DIRS: [&str; 3] = ["content", "../content", "../../content"];

/// Which world a run lives on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldKind {
    /// The vivarium's world (D41 lot 0): zone 2 of the atlas of seed 14,
    /// 2,176 m a side, born in some six seconds.
    Vivarium,
    /// The same, twice as wide (24 November 2026, the long runs): zone 2
    /// widened ([`sim::plan::ZONE_2_WIDE`]), 4,352 m a side, the same
    /// camps on the same ground.
    VivariumWide,
    /// The same at the scale of a valley (24 November 2026, to see
    /// whether the tribes spread): zone 2 widened
    /// ([`sim::plan::ZONE_2_HUGE`]), 16,384 m a side, the same camps on
    /// the same ground.
    VivariumHuge,
    /// A patch of the first version's valley, `side` tiles a side, born
    /// at once: the small trial the lead sees first (50 × 50).
    Patch {
        /// Tiles a side.
        side: u32,
    },
    /// A map made from a recipe (D71, 6 December 2026): the content's
    /// `maps/<name>.ron` and a seed (`--world recette:<name>[:<seed>]`),
    /// the tribes at its starts.
    Recipe {
        /// The recipe's name: its file in the content's `maps/`.
        name: String,
        /// The map's seed: another seed, a sister map.
        seed: u64,
    },
}

impl WorldKind {
    /// The vivarium's zone the world is cut from; none for a patch or a
    /// recipe's map.
    #[must_use]
    pub fn zone(&self) -> Option<sim::plan::Zone> {
        match self {
            WorldKind::Vivarium => Some(sim::plan::ZONE_2),
            WorldKind::VivariumWide => Some(sim::plan::ZONE_2_WIDE),
            WorldKind::VivariumHuge => Some(sim::plan::ZONE_2_HUGE),
            WorldKind::Patch { .. } | WorldKind::Recipe { .. } => None,
        }
    }

    /// Its name on the command line: `vivarium-wide`, `patch`,
    /// `recette:c-prime:3`.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            WorldKind::Vivarium => "vivarium".to_owned(),
            WorldKind::VivariumWide => "vivarium-wide".to_owned(),
            WorldKind::VivariumHuge => "vivarium-huge".to_owned(),
            WorldKind::Patch { .. } => "patch".to_owned(),
            WorldKind::Recipe { name, seed } => format!("recette:{name}:{seed}"),
        }
    }

    /// What it is, in words, for the pages.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            WorldKind::Vivarium => "the vivarium's world (zone 2 of seed 14)".to_owned(),
            WorldKind::VivariumWide => {
                "the vivarium's wide world (zone 2 of seed 14, twice as wide)".to_owned()
            }
            WorldKind::VivariumHuge => {
                "the vivarium's huge world (zone 2 of seed 14, 16,384 m a side)".to_owned()
            }
            WorldKind::Patch { side } => format!("a patch of the valley, {side} × {side} tiles"),
            WorldKind::Recipe { name, seed } => format!("the map of recipe {name}, seed {seed}"),
        }
    }
}

/// What a run is given.
#[allow(
    clippy::struct_excessive_bools,
    reason = "four switches of a run, each read by its name"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The world.
    pub world: WorldKind,
    /// People born at the camp at tick zero: the whole band with the
    /// pyramid start, the grown alone with the founders' (`start`).
    pub people: u32,
    /// How the people are born (the life lot, 25 November 2026): a band
    /// with an age pyramid, the default, or the founders of lot 3 C.
    pub start: Start,
    /// Game days to run.
    pub days: u32,
    /// Ticks a game second: the plan's slow cadence is 1 (the game runs
    /// at 10), a named factor of the run.
    pub ticks_per_second: u32,
    /// Game seconds a game day (`--seconds-per-day`; D09): the
    /// calendar's default unless given.
    pub seconds_per_day: u32,
    /// Game days in a cycle of four seasons, the nature clock
    /// (`--days-per-cycle`; D09): the calendar's default unless given.
    pub days_per_cycle: u32,
    /// Age-years in a cycle, the age clock against the nature clock
    /// (`--age-years-per-cycle`; D09, amended 24 November 2026): the
    /// calendar's default unless given.
    pub age_years_per_cycle: u32,
    /// The run's seed: recorded, and the brain's when it comes; the
    /// world's own seed is the world's.
    pub seed: u64,
    /// The content directory, or the first of [`CONTENT_DIRS`] that holds
    /// `materials.ron`.
    pub content: Option<PathBuf>,
    /// The people are piloted by the minimal brain ([`sim::brain`]);
    /// false leaves them standing where they were born, the control run.
    pub brain: bool,
    /// How many tribes, each born at its own camp with `people` people:
    /// 1, or 2 (D41: two tribes either side of the river; on the
    /// vivarium's world camp A and camp B of lot 0, on a patch the camp
    /// and its mirror across the patch's middle).
    pub tribes: u32,
    /// Children born at each camp beside the `people` (lot 3 B): from three
    /// to eleven years old, boys and girls in turn.
    pub children: u32,
    /// Infants of half a year at each camp, each carried and nursed by a
    /// woman of the tribe, one a woman (lot 3 B).
    pub infants: u32,
    /// The grown people's ages at the start, in years, spread evenly from
    /// the first to the second (18 to 40 by default; (20, 20) for a couple
    /// of twenty, lot 3 C's first trial).
    pub adult_years: (u32, u32),
    /// Food without limit (lot 3 C, trial 1): what each body burns is
    /// given back every tick, its reserve full, so nobody grows thin or
    /// weak and the births are read apart from the food (F1). A named
    /// factor of the run, shown in the report. Since 15 December 2026 the
    /// food is given, the burn kept: before, hunger a day was set to 0,
    /// and every price the weighing reads in days of need, a walk's
    /// first, broke (C, the study of the reaches).
    pub fed: bool,
    /// The brains try, judge and copy their ways (D50); false is the
    /// control run beside each trial run (`--no-trials`): the content's
    /// `trials` section is replaced by one where nobody tries anything.
    pub trials: bool,
    /// A diagnostic of D57, not its experiment (`--hands-known N`): the
    /// first N founders of each tribe know the deeds of a container from
    /// birth, read from the content. 0, the experiment: nobody knows.
    pub hands_known: u32,
    /// Lightning placed by hand (`--strike D`, 2 December 2026): a strike
    /// falls by the home most of the people hold (camp A at the start) at
    /// mid-afternoon of each journée listed, as a
    /// natural one would ([`sim::World::lightning_strike`]), for a scene
    /// of fire beside the band; none by default.
    pub strikes: Vec<u32>,
    /// The evening fire and the common memory (D55); false is the control
    /// run beside each run with the fire (`--no-fire`): the content's
    /// `fire` section is replaced by one where nobody tells anything.
    pub fire: bool,
    /// The evening's decisions (D56); false is the control run beside each
    /// run with them (`--no-decisions`): the content's `decisions` section
    /// is replaced by none, the fire otherwise the same.
    pub decisions: bool,
    /// Moving home as a consequence (D50, D56, amended 24 November 2026);
    /// false is the control run beside each run with it (`--no-moves`):
    /// the content's `moving` section is replaced by none, so nobody is
    /// surprised and nobody moves home; everything else the same.
    pub moves: bool,
    /// The hearth's pooling (D58): false is the control run without it
    /// (`--no-pooling`), the content's `pooling` section replaced by none.
    pub pooling: bool,
    /// The care for the young's coming days (D58): false pools without it
    /// (`--no-care`), the section's `care_days` set to 0.
    pub care: bool,
    /// The point of no return and the trips (D53, D56, amended 25
    /// November 2026): false is the control run without the choice
    /// (`--no-trips`), the content's `trips` section replaced by none: a
    /// body gathers until night and walks home in the dark.
    pub trips: bool,
    /// The problems (D50 and D57, amended 26 November 2026): false is the
    /// control run without them (`--no-problems`), the content's
    /// `problems` section replaced by none: nothing is remembered as a
    /// problem, and behaviour is the run's without the change.
    pub problems: bool,
    /// The control run of the audit of wakes (26 November 2026): every
    /// switch of its steps at the rule before (`old_wakes`),
    /// `--old-wakes`.
    pub old_wakes: bool,
    /// The control run of illness as episodes (D49, amended 26 November
    /// 2026): true is the old rule, a background death by age alone
    /// (`--old-illness`), the content's `illness` section replaced by none.
    pub old_illness: bool,
    /// Learning causes, believe without acting (D59): false is the
    /// control run without it (`--no-learning`), the content's `learning`
    /// section replaced by none and the problems it marks taken out:
    /// behaviour bit for bit the run's before the change.
    pub learning: bool,
    /// Learning causes, acting (D59, amended 27 November 2026): false is
    /// the run that believes without acting (`--learning-believe-only`),
    /// the content's `learning.acting` replaced by none.
    pub learning_act: bool,
    /// The search for an absent kin (D56, amended 27 November 2026):
    /// false is the control run without it (`--no-search`), the content's
    /// `search` section replaced by none: behaviour bit for bit the run's
    /// before the change.
    pub search: bool,
    /// Thirst through the objective slot the new way (D60, second step,
    /// `--objective-thirst`): the content's `objective.thirst` set. Water
    /// seen is drunk by reflex, else a place where its thirst ceased is
    /// walked to, else it walks on and looks; nobody is born knowing its
    /// camp's water but the founding adults, as a memory of their own.
    /// False, the default: the written way, bit for bit.
    pub objective_thirst: bool,
    /// Water held in a hollow (D57, amended 29 November 2026): false is
    /// the control run without it (`--no-water-held`), the content's
    /// `hands.water` replaced by none: nothing is filled nor drunk from a
    /// hollow.
    pub water_held: bool,
    /// Thirst lived as a problem (D57, amended 29 November 2026): false
    /// is the control run without it (`--no-thirst-problem`), the kind
    /// `thirst` taken out of the content's problems: a walk to drink is
    /// remembered by nobody.
    pub thirst_problem: bool,
    /// A place judged on the water trips really made (D53, amended 29
    /// November 2026): false is the control run without it
    /// (`--no-water-trips`), the content's `moving.water_trips` off: one
    /// round trip to water in a place's grade, and only a place of
    /// surprises called a move to.
    pub water_trips: bool,
    /// The control run of the judge that names no gesture (D57, amended
    /// 29 November 2026, `--written-judge`): the content's
    /// `problems.judge_on_outcome` cleared, so the code names the deed
    /// that answers each problem again, the written way. False, the
    /// default: the content's judge, which since the evening of
    /// 29 November 2026 names no gesture.
    pub written_judge: bool,
    /// Where the vivarium's continent is kept between runs
    /// ([`continents`]): `None` for no cache (`--no-continent-cache`),
    /// the continent born at every run. The patch worlds never use it.
    pub continents: Option<PathBuf>,
    /// Where the vivarium's land (its chunks' tiles, woods and water) and
    /// its trees and plants are kept between runs ([`lands`]): `None` for
    /// no cache (`--no-land-cache`), every chunk made by the run. The patch worlds
    /// never use it. The pages are the same either way.
    pub lands: Option<PathBuf>,
    /// Helper threads placing the chunks' bearers ahead of the bodies
    /// (`sim::ahead`, D51 amended): 0 is the one simulation thread alone
    /// (the lab's choice for a series of runs side by side, each helper
    /// taking a fifth of a core more).
    /// The pages are the same whatever the number; only the wall changes,
    /// so it is told with the timing, never with the settings.
    pub helpers: u32,
    /// The journal (27 November 2026, `--journal FILE`): every news of
    /// the brains and the world's events that tell of things and lives,
    /// one JSON line each, in a file of its own beside the report. `None`,
    /// the default: nothing is written and the run is as it was. The
    /// pages are the same either way; its seconds are told in its last
    /// line, never with the settings.
    pub journal: Option<PathBuf>,
    /// The well counted (`--count-well`, the well's lot 1, 9 December
    /// 2026, [`well`]): the brains' layer by chunk, the chunks read each
    /// season, the maps' bytes and the places judged again on the same
    /// inputs, at each season's end, in the report's `well`. Off, the
    /// default: nothing is noted and the run is as it was.
    pub count_well: bool,
    /// Trust counted (`--count-trust`, trust's lot 0, 9 December 2026,
    /// [`trust`]): what each mind holds of the others at each season's
    /// end, read as its decisions read it, and the calls and
    /// verifications by outcome, in the report's `trust`. Off, the
    /// default: nothing is read and the run is as it was.
    pub count_trust: bool,
    /// Run the weighing by sequences in shadow beside the rank (lot P0 of
    /// the thought, 14 December 2026): it decides nothing, and the
    /// report's `objectives.thought.shadow` tells what it would have
    /// chosen. Off, the default.
    pub shadow: bool,
    /// Run the one weighing in shadow beside the rank (lot 3.0, 22
    /// December 2026): it decides nothing, and the report's `pesee`
    /// (written beside the JSON, `*.pesee.json`) tells what it would have
    /// chosen, by situation and by the rank's step. Off, the default.
    pub pesee: bool,
    /// A scene of the theatre (D74): the run is replayed to its instant,
    /// copied there and played on for its minutes only; `days` is not
    /// read. `None`, the default: an ordinary run, as it was.
    pub scene: Option<theatre::Scene>,
}

/// How a camp's people are born at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// A band with an age pyramid (the life lot, 25 November 2026;
    /// [`pyramid`]): `people` of every age, children with their mothers,
    /// couples close in age, some unwed, reserves unequal, a few women
    /// with child. The default.
    Pyramid,
    /// The founders of lot 3 C: `people` grown of `adult_years`, then
    /// `children` and `infants`, every grown wed the first evening by the
    /// daily rule, every reserve full.
    Founders,
}

impl Start {
    /// Its name, as the command line and the data say it.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Pyramid => "pyramid",
            Self::Founders => "founders",
        }
    }
}

impl Settings {
    /// The run's calendar: its cadence, its day, its cycle and its
    /// age-years (D09).
    ///
    /// # Errors
    ///
    /// When the calendar refuses them (a zero length, a cycle under four
    /// days, a cycle not cut in whole age-years of four days at least).
    pub fn calendar(&self) -> Result<Calendar, sim::time::CalendarError> {
        Calendar::new(self.ticks_per_second, self.seconds_per_day)?
            .with_cycle(self.days_per_cycle, self.age_years_per_cycle)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            world: WorldKind::Patch { side: 50 },
            people: 5,
            start: Start::Pyramid,
            days: 10,
            ticks_per_second: 1,
            seconds_per_day: Calendar::DEFAULT_SECONDS_PER_DAY,
            days_per_cycle: Calendar::DEFAULT_DAYS_PER_CYCLE,
            age_years_per_cycle: Calendar::DEFAULT_AGE_YEARS_PER_CYCLE,
            seed: 1,
            content: None,
            brain: true,
            tribes: 1,
            children: 0,
            infants: 0,
            adult_years: (18, 40),
            fed: false,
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
            continents: Some(continents::default_dir()),
            lands: Some(lands::default_dir()),
            helpers: 1,
            journal: None,
            count_well: false,
            count_trust: false,
            shadow: false,
            pesee: false,
            scene: None,
        }
    }
}

/// Ticks between two hints to the helpers placing bearers ahead
/// (`sim::ahead::Placer::follow`): at the vivarium's cadence a body walks
/// some twenty tiles between two, under the two chunks of lead.
const FOLLOW_EVERY_TICKS: u64 = 16;

/// Why a run could not start.
#[derive(Debug)]
pub enum RunError {
    /// No content directory found or given.
    NoContent,
    /// A content file could not be read.
    Read(PathBuf, std::io::Error),
    /// The content files do not validate together.
    Content(Box<sim::content::ContentError>),
    /// The calendar refuses the cadence, the day, the cycle or the
    /// age-years.
    Calendar(sim::time::CalendarError),
    /// The land cannot be prepared for these settings.
    Prepare(String),
    /// A map's recipe does not hold together.
    Recipe(PathBuf, String),
    /// A scene of the theatre cannot be set (D74).
    Scene(String),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoContent => write!(
                f,
                "no content directory: none of {} holds materials.ron (give --content DIR)",
                CONTENT_DIRS.join(", ")
            ),
            Self::Read(path, source) => write!(f, "cannot read {}: {source}", path.display()),
            Self::Content(source) => write!(f, "invalid content: {source}"),
            Self::Calendar(source) => write!(f, "calendar: {source:?}"),
            Self::Prepare(why) => write!(f, "{why}"),
            Self::Recipe(path, why) => write!(f, "the recipe {}: {why}", path.display()),
            Self::Scene(why) => write!(f, "the scene: {why}"),
        }
    }
}

impl std::error::Error for RunError {}

/// Reads and validates the content files of `dir`, as the server does.
pub fn load_content(dir: &Path) -> Result<Content, RunError> {
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read_to_string(&path).map_err(|source| RunError::Read(path, source))
    };
    let materials = read("materials.ron")?;
    let spawns = read("spawns.ron")?;
    let movement = read("movement.ron")?;
    let needs = read("needs.ron")?;
    let species = read("species.ron")?;
    let flora = read("flora.ron")?;
    let geology = read("geology.ron")?;
    let open_ground = read("open_ground.ron")?;
    let crops = read("crops.ron")?;
    // Fire in the world (D62): read when the directory has it, so that a
    // run of a content before it has none.
    let burning = dir
        .join("burning.ron")
        .is_file()
        .then(|| read("burning.ron"))
        .transpose()?;
    // The sounds of the peoples (D72): read when the directory has them,
    // so that a run of a content before them names nobody.
    let names = dir
        .join("names.ron")
        .is_file()
        .then(|| read("names.ron"))
        .transpose()?;
    Content::from_ron(&materials, &spawns, &movement, &needs)
        .and_then(|content| content.with_species(&species))
        .and_then(|content| content.with_flora(&flora))
        .and_then(|content| content.with_crops(&crops))
        .and_then(|content| content.with_geology(&geology))
        .and_then(|content| content.with_open_ground(&open_ground))
        .and_then(|content| match &burning {
            Some(text) => content.with_burning(text),
            None => Ok(content),
        })
        .and_then(|content| match &names {
            Some(text) => content.with_names(text),
            None => Ok(content),
        })
        .map_err(|source| RunError::Content(Box::new(source)))
}

/// The content directory of `settings`: the one given, or the first of
/// [`CONTENT_DIRS`] holding `materials.ron`.
pub fn content_dir(settings: &Settings) -> Result<PathBuf, RunError> {
    if let Some(dir) = &settings.content {
        return Ok(dir.clone());
    }
    CONTENT_DIRS
        .iter()
        .map(PathBuf::from)
        .find(|dir| dir.join("materials.ron").is_file())
        .ok_or(RunError::NoContent)
}

/// A line of the chronicle: when, and what, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The tick it happened at.
    pub tick: u64,
    /// The day it happened on (from 1).
    pub day: u64,
    /// What happened.
    pub what: String,
}

/// The people 24 times a day: who lives, and the mean of three gauges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// The tick sampled.
    pub tick: u64,
    /// Bodies alive.
    pub alive: u32,
    /// Bodies alive of tribe A and of tribe B.
    pub alive_by_tribe: [u32; 2],
    /// The living thin, by tribe: under half their fat reserve (lot 3).
    pub thin_by_tribe: [u32; 2],
    /// The living weak, by tribe: under a fifth of it.
    pub weak_by_tribe: [u32; 2],
    /// The mean fat reserve of the living, by tribe, in percent of full.
    pub reserve_by_tribe: [u32; 2],
    /// Mean hunger of the living, points (0–100).
    pub hunger: u32,
    /// Mean thirst of the living.
    pub thirst: u32,
    /// Mean fatigue of the living.
    pub fatigue: u32,
}

/// A person's gauges at a tick: (tick, vitality, hunger, thirst, fatigue,
/// fat reserve in percent).
pub type Gauges = (u64, u32, u32, u32, u32, u32);

/// One person's page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Person {
    /// Its name spelled (D72), given at its birth or by the world to a
    /// founder; empty when it has none.
    pub name: String,
    /// Its tribe: 0 for A, 1 for B.
    pub tribe: u8,
    /// Woman or man; its birth day, from the world's first (lot 3 B).
    pub sex: Option<Sex>,
    /// See `sex`.
    pub born_day: i64,
    /// Who carries it, an infant, as last seen.
    pub carrier: Option<BodyId>,
    /// Where it was born.
    pub born_at: Option<Pos>,
    /// Where it stood at the end of the run.
    pub last_at: Option<Pos>,
    /// When and of what it died, and where.
    pub death: Option<(u64, Death, Pos)>,
    /// Born during the run (D49), not at the departure.
    pub born_in_run: bool,
    /// Its mother and father, when known (D49; the departure gives the
    /// camp's children and infants parents among its couples).
    pub mother: Option<BodyId>,
    /// See `mother`.
    pub father: Option<BodyId>,
    /// Its spouses by the world's register in order, with the day each
    /// was taken (from 1): the chronicle's, read by no measure (to delete
    /// at lot 9's step 6).
    pub couplings: Vec<(u64, BodyId)>,
    /// Its partners in order, with the day each became so (from 1): the
    /// one the start paired it with (day 1, the start kit's pairs), then
    /// each change of [`observed::Observed::partner`], the other of its
    /// latest observed pair (lot 9, step 2). The last is its partner,
    /// alive or dead: what the families and the years' tables stand on.
    pub partners: Vec<(u64, BodyId)>,
    /// The spouses it parted from, apart too long, with the day (D49,
    /// amended 24 November 2026).
    pub partings: Vec<(u64, BodyId)>,
    /// Its children: those whose mother or father it is, in birth order.
    pub children: Vec<BodyId>,
    /// The days it lost an unborn child (from 1).
    pub lost: Vec<u64>,
    /// Carrying an unborn child at the end of the run.
    pub pregnant: bool,
    /// The infants it nursed at the end of the run.
    pub nursing: Vec<BodyId>,
    /// What it gathered over the run, in joules.
    pub gathered_j: u64,
    /// Meals eaten, and grams in all.
    pub meals: (u32, u32),
    /// Times it drank.
    pub drinks: u32,
    /// Its days by what it did (D56, [`Act::ALL`]'s order).
    pub habit: [u32; ACTS],
    /// Places it found new (D56).
    pub habit_found: u32,
    /// Places it went to and found bare (D56).
    pub habit_bare: u32,
    /// By year: its days by what it did, of them the days it gathered a
    /// day of its need or more, and the places it found by what it did
    /// (D56; what its habits and successes are read from).
    pub habit_years: BTreeMap<u64, HabitYear>,
    /// What it did its last day, [`Act::ALL`]'s index (D56).
    pub last_act: usize,
    /// Times its brain thought.
    pub thoughts: u64,
    /// Its will, 0 to 100 (D50), once its mind was read.
    pub will: Option<u8>,
    /// Its will when its mind was first read (D50, amended): the innate.
    pub will_start: Option<u8>,
    /// Its ways at the end of the run, or at its death (D50).
    pub ways: Option<Ways>,
    /// The reserve it wanted then, kJ, by its own beliefs of what food
    /// keeps and what it eats (O11, 3 December 2026).
    pub stock_kj: u64,
    /// Its sociability, 0 to 100 (D53, amended 24 November 2026), once a
    /// night of it was felt.
    pub sociable: Option<u8>,
    /// Its nights felt, and of them those at no fire (D53, amended 24
    /// November 2026).
    pub company: (u32, u32),
    /// Its trials, in order (D50).
    pub trials: Vec<TrialLine>,
    /// Ways it copied from camp-mates (D50).
    pub copied: u32,
    /// What it believes of the land at the end (D55): its places, each an
    /// access to a record, seen by itself or heard from a teller.
    pub believes: Vec<(PlaceKey, Access)>,
    /// Its own lines of the chronicle.
    pub entries: Vec<Entry>,
    /// Its lines of thought, meals, drinks and gathers not kept in
    /// `entries` (a run of more than [`FULL_LINES_DAYS`] days), only counted.
    pub unkept: usize,
    /// Its gauges 24 times a day.
    pub gauges: Vec<Gauges>,
    /// Its hunger's two signals 24 times a day (lot S2): (tick, day's
    /// hunger felt, exhaustion felt, ketosis in per cent, liver's sugar
    /// left in per cent, felt full: lot 1a).
    pub hunger_signals: Vec<(u64, u32, u32, u32, u32, bool)>,
    /// What it ate by journée, in kJ (lot 1b, 22 December 2026).
    pub eaten_by_day: BTreeMap<u64, u64>,
    /// Its meals after which it felt full, and of them those with its
    /// stomach full (lot 1b).
    pub meals_full: (u32, u32),
}

impl Person {
    /// Writes a line of thought, meal, drink or gather on its page: kept
    /// when the page shows every line (`every`: a run of at most
    /// [`FULL_LINES_DAYS`] days) or when it is a line shown anyway (of
    /// its life, its trials, the fire), else only counted (D51, amended
    /// 26 November 2026: a long run kept millions of such lines to count
    /// them at the end).
    fn note(&mut self, entry: Entry, every: bool) {
        if every
            || is_life_line(&entry.what)
            || is_trial_line(&entry.what)
            || is_fire_line(&entry.what)
        {
            self.entries.push(entry);
        } else {
            self.unkept += 1;
        }
    }
}

/// One trial of a person (D50), as its page tells it: "day 212, searches
/// twice as wide, and keeps it (day 217)".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrialLine {
    /// The day it started (from 1).
    pub day: u64,
    /// The way moved.
    pub way: Way,
    /// The step, in words ([`step_words`]).
    pub step: String,
    /// The step by its kind.
    pub kind: Step,
    /// The day the world judged it (from 1) and whether it was kept;
    /// `None` while under trial, when the body died mid-trial, or when it
    /// ended unjudged.
    pub judged: Option<(u64, bool)>,
    /// The day a trial of the hands ended unjudged, its hands having
    /// found nothing new to try within reach (D57, amended 25 November
    /// 2026).
    pub untried: Option<u64>,
    /// Its will when it started the trial, when its mind was read.
    pub will: Option<u8>,
    /// Whether the step was a kept way heard at the fire (D55).
    pub heard: bool,
    /// A home's trial judged: the old home's grade and the new one's.
    pub grades: Option<(i64, i64)>,
}

/// What a trial or a copy did, for the counters per year (D50).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    /// A trial started.
    Trying,
    /// A trial judged: kept or not.
    Tried(bool),
    /// A way copied from a camp-mate.
    Copied,
}

/// A step of a way by its kind (D50 b): what a trial tried, or a copy took,
/// so the page can say which techniques came out of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// Sleeps out where night finds it.
    SleepOut,
    /// Comes home to sleep.
    SleepHome,
    /// Its home moved.
    HomeMoved,
    /// A deed of its hands more (D57).
    Hands,
}

/// Every [`Step`], in the order of the page.
pub const STEPS: [Step; 4] = [
    Step::SleepOut,
    Step::SleepHome,
    Step::HomeMoved,
    Step::Hands,
];

impl Step {
    /// The kind of the step that took `way` from `before` to `after`.
    #[must_use]
    pub fn of(way: Way, _before: &Ways, after: &Ways) -> Self {
        match way {
            Way::SleepOut if after.sleep_out => Self::SleepOut,
            Way::SleepOut => Self::SleepHome,
            Way::Hands => Self::Hands,
        }
    }

    /// The kind of a step of `way` whose direction is not known (a
    /// judgement with no trial of the body on record): the first of its
    /// way.
    #[must_use]
    pub const fn of_way(way: Way) -> Self {
        match way {
            Way::SleepOut => Self::SleepOut,
            Way::Hands => Self::Hands,
        }
    }

    /// The step in two or three words.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::SleepOut => "sleep out",
            Self::SleepHome => "sleep at home",
            Self::HomeMoved => "home moved",
            Self::Hands => "try its hands",
        }
    }
}

/// What a tribe found over a run (D50 b): its trials by the kind of the
/// step, those kept, and the copies, indexed as [`STEPS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Found {
    /// Trials started, by kind.
    pub tried: [u32; 8],
    /// Trials judged and kept, by kind.
    pub kept: [u32; 8],
    /// Ways copied from camp-mates, by kind.
    pub copied: [u32; 8],
    /// Trials whose step was a kept way heard at the fire (D55).
    pub heard_trials: u32,
    /// Ways copied by hearsay (D55): with the fire lit, every copy is one;
    /// without it, none (the control copies by proximity).
    pub heard_copies: u32,
    /// Rumours dispelled: a body went where a teller had said and found
    /// nothing (D55).
    pub dispelled: u32,
    /// Trials started and kept by the will of the body when it started,
    /// by band ([`WILL_BANDS`]).
    pub by_will: [(u32, u32); 3],
}

/// The bands of the will for "who dared what": the timid, the middling,
/// the bold; `(name, from, to)`, both ends included.
pub const WILL_BANDS: [(&str, u8, u8); 3] =
    [("timid", 0, 20), ("middling", 21, 50), ("bold", 51, 100)];

/// The band of a will, an index into [`WILL_BANDS`].
#[must_use]
pub fn will_band(will: u8) -> usize {
    WILL_BANDS
        .iter()
        .position(|&(_, from, to)| (from..=to).contains(&will))
        .unwrap_or(WILL_BANDS.len() - 1)
}

/// The fire's counts of a tribe's year (D55).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FireYear {
    /// Nights with something told at the tribe's fire.
    pub nights: u32,
    /// Records told.
    pub told: u32,
    /// Records heard and held, one per listener.
    pub heard: u32,
    /// Rumours dispelled.
    pub dispelled: u32,
}

/// One person's year by what it did each day (D56): its days, the days
/// it gathered a day of its need or more, the places it found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HabitYear {
    /// Days, by [`Act::ALL`]'s index.
    pub days: [u32; ACTS],
    /// Of them, the days it gathered a day of its need or more.
    pub fed: [u32; ACTS],
    /// Places it found, told at the fire to one who did not know them.
    pub found: [u32; ACTS],
    /// Its will at the year's end (D50, amended); `None` if not read.
    pub will: Option<u8>,
    /// Its confidence in each activity at the year's end (D56), in the
    /// order of `sim::content::ACTIVITIES` (explore, gather, stay; 0 for
    /// one not held); `None` if none is held.
    pub confidence: Option<[u8; 3]>,
    /// Its days of each activity judged a success that year (D56).
    pub successes: [u32; 3],
    /// And judged a failure.
    pub failures: [u32; 3],
}

/// The evening's decisions and the day's groups by tribe and year (D56):
/// what was said at the fire, the groups and how they ended, what each
/// body did and found, and how far from the camp the mothers of infants
/// stood at noon against the other grown people.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DecisionYear {
    /// Evenings at which something was decided.
    pub evenings: u32,
    /// Evenings at which a full place was told.
    pub full_told: u32,
    /// What was said, by act ([`Act::ALL`]'s order).
    pub said: [u32; ACTS],
    /// Joins where as many as the plants known there already went (O14).
    pub crowded: u32,
    /// Calls joined by as many as the plants their caller knew there.
    pub calls_full: u32,
    /// Bodies of the camp not at the fire, summed over the evenings.
    pub absent: u32,
    /// Groups formed.
    pub groups: u32,
    /// Their members, summed.
    pub members: u32,
    /// Members who walked behind the caller's way, summed.
    pub followed: u32,
    /// Members who had what they wanted, summed.
    pub full: u32,
    /// Members who left their group, summed.
    pub left: u32,
    /// Of `left`, those who went home full alone, out of their caller's
    /// sight (amended 30 November 2026).
    pub left_home_full: u32,
    /// Groups ended home, bare, at night, blocked (the place seen, not
    /// reached).
    pub ended: [u32; 4],
    /// Walks home set off by the way the body walked between its home and
    /// the home it left (D53, amended 30 November 2026).
    pub ways_remembered: u32,
    /// Walks home in the dark that ended where the body thought its camp
    /// was, the camp not seen (1 December 2026).
    pub lost_in_dark: u32,
    /// What the night was lived as (the night weighed, 12 December 2026):
    /// woken cold in the dark, food eaten in the dark; the fear of the
    /// dark's occasions gone well in its circumstances or not, gone badly
    /// in them or not; the same of the beasts; counts of a fear heard.
    pub night: [u32; 11],
    /// Walks home stopped short with no way left the body knew (D53,
    /// amended 30 November 2026), by what stopped them: water, rock, none
    /// seen; and those of them walked by a remembered way; then, apart
    /// from "none seen" (B5, amended 2 December 2026), no way found where
    /// nothing barred the walk ahead (`Blockage::NoWay`).
    pub home_walks_stopped: [u32; 5],
    /// Groups that moved on from a place found bare.
    pub moved_on: u32,
    /// The stretch of the groups at their place, summed, in ticks, and
    /// the groups that had one, and the longest.
    pub stretch: (u64, u32, u64),
    /// Members who stood at the place within a minute of their caller
    /// (D56: walked with it).
    pub together: u32,
    /// Ticks callers waited on the way for one left behind (D56).
    pub waited: u64,
    /// Groups whose caller waited so.
    pub waited_groups: u32,
    /// Person-days by what was done ([`Act::ALL`]'s order).
    pub days: [u32; ACTS],
    /// Places found: seen by one and told at the fire to a listener who
    /// did not know them, by what the finder did that day.
    pub found: [u32; ACTS],
    /// Places gone to and found bare, by what was done.
    pub bare: [u32; ACTS],
    /// Days one gathered a day of its need or more, by what was done.
    pub fed: [u32; ACTS],
    /// Distance to the camp at noon, in tiles: mothers carrying an infant
    /// (sum, count), the other grown people (sum, count).
    pub distance: (u64, u32, u64, u32),
    /// The living whose mind was read at the year's end, and of them the
    /// bold: a will of the content's `bold_will` or more (D50, amended).
    pub minds: u32,
    /// The bold among them.
    pub bold: u32,
    /// Days of each activity judged a success, in the order of
    /// `sim::content::ACTIVITIES` (D56).
    pub successes: [u32; 3],
    /// And judged a failure.
    pub failures: [u32; 3],
    /// The evening's review and questions (D56, PR 1 ter), summed:
    /// companions called by name, set aside, calls refused to one set
    /// aside, joins weighed by a reputation, questions asked, answered
    /// with a place; and of those who said nothing: carrying their stock,
    /// knowing no place bearing, every place taken whole.
    pub review: [u32; 9],
    /// What was gathered, in per cent of a day of the need, summed over
    /// the days, by act ([`Act::ALL`]'s order).
    pub need_percent: [u64; ACTS],
    /// Who followed whom, by how (joined a call, asked, went where a
    /// finder told): (days, back fed, back empty, per cent of its need
    /// gathered summed).
    pub follows: [(u32, u32, u32, u64); 3],
    /// The days of those set aside that evening, by what they did
    /// ([`Act::ALL`]'s order): what becomes of them.
    pub aside_days: [u32; ACTS],
    /// Of them, the days they gathered a day of their need or more.
    pub aside_fed: [u32; ACTS],
}

/// An act's index in [`Act::ALL`].
fn act_index(act: Act) -> usize {
    Act::ALL.iter().position(|&a| a == act).unwrap_or(4)
}

/// The words of an act, for the report's keys.
/// How many acts there are ([`Act::ALL`]).
pub const ACTS: usize = Act::ALL.len();

/// The acts' keys in the data, [`Act::ALL`]'s order.
pub const ACT_KEYS: [&str; ACTS] = ["alone", "called", "joined", "looked", "nothing", "moves"];

/// What a tribe's living knew of the land at a year's end (D55).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Knowledge {
    /// Distinct places some living member knows of: seen (D53) or heard
    /// of (D55).
    pub places: u32,
    /// Of them, places some living member holds an access to a record of
    /// (D55): told at a fire, or heard.
    pub recorded: u32,
    /// Of them, places no living member saw itself: known by hearsay only.
    pub heard_only: u32,
    /// Accesses held by the living, all places and bodies.
    pub accesses: u32,
    /// Of them, accesses got from a teller.
    pub accesses_heard: u32,
}

/// A rumour dispelled (D55): `body` went where `from` had said and found
/// nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rumour {
    /// The day it was dispelled (from 1).
    pub day: u64,
    /// The tribe of who went.
    pub tribe: u8,
    /// Who went and found nothing.
    pub body: BodyId,
    /// The place.
    pub place: PlaceKey,
    /// The record it had believed.
    pub record: RecordId,
    /// Who had told it.
    pub from: BodyId,
}

/// A night of a hearth (D55), as the report logged it when it was held
/// (7 December 2026: the well keeps no night).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Night {
    /// The tribe of the first present.
    pub tribe: u8,
    /// The camp.
    pub camp: Pos,
    /// The day that closed with it.
    pub day: u32,
    /// How many lay down there.
    pub present: u32,
    /// What was told, each with its teller and the record as it was
    /// then: a thing told that nobody kept leaves the well.
    pub told: Vec<(RecordId, BodyId, RecordRow)>,
}

/// The nights of each hearth the report shows (D55, amended 7 December
/// 2026): logged as they are held, the last `fire.hearth_seasons` of each
/// camp; a camp with no night for a cycle is dropped; a campement split
/// or moved copies nothing (its nights stay at the camp they were held).
#[derive(Debug, Default)]
struct HearthLog {
    camps: BTreeMap<Pos, std::collections::VecDeque<Night>>,
}

impl HearthLog {
    /// The nights `brains` held since the last turn, read now (what was
    /// told and kept by nobody is freed at the next turn).
    fn add(
        &mut self,
        brains: &Brains,
        nights: &[sim::brain::NightTold],
        tribe_of: impl Fn(BodyId) -> u8,
        (keep, cycle): (usize, u32),
    ) {
        if nights.is_empty() {
            return;
        }
        let memory = brains.memory();
        for night in nights {
            let told = night
                .told
                .iter()
                .filter_map(|&(record, by)| {
                    memory
                        .get(record)
                        .map(|r| (record, by, record_row(record, r, memory.refs(record))))
                })
                .collect();
            let hearth = self.camps.entry(night.camp).or_default();
            hearth.push_back(Night {
                tribe: night.present.first().map_or(0, |b| tribe_of(*b)),
                camp: night.camp,
                day: night.day,
                present: u32::try_from(night.present.len()).unwrap_or(u32::MAX),
                told,
            });
            while hearth.len() > keep {
                hearth.pop_front();
            }
        }
        let today = nights.iter().map(|n| n.day).max().unwrap_or(0);
        self.camps.retain(|_, hearth| {
            hearth
                .back()
                .is_some_and(|last| last.day.saturating_add(cycle) > today)
        });
    }

    /// The nights the hearths show at the end, by camp then day.
    fn nights(self) -> Vec<Night> {
        self.camps.into_values().flatten().collect()
    }
}

/// A record of the common memory at the end (D55), flat for the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRow {
    /// Its number.
    pub id: RecordId,
    /// `place`, `water`, `trial`, `deed`, `episode` or `belief`.
    pub kind: &'static str,
    /// Its day.
    pub day: u32,
    /// Its witness, or the trial's body; none for a night.
    pub witness: Option<BodyId>,
    /// A place's key.
    pub place: Option<PlaceKey>,
    /// A trial's way.
    pub way: Option<Way>,
    /// Whether the trial was kept.
    pub kept: Option<bool>,
    /// Whether the trial's step went up.
    pub up: Option<bool>,
    /// The trial body's will when judged.
    pub will: Option<u8>,
    /// A place's states, `(kind, bucket)`.
    pub states: Vec<(u16, u8)>,
    /// Accesses holding it.
    pub refs: u32,
}

fn record_row(id: RecordId, record: &Record, refs: u32) -> RecordRow {
    let mut row = RecordRow {
        id,
        kind: "",
        day: record.day(),
        witness: record.witness(),
        place: None,
        way: None,
        kept: None,
        up: None,
        will: None,
        states: Vec::new(),
        refs,
    };
    match record {
        Record::Place { place, states, .. } => {
            row.kind = "place";
            row.place = Some(*place);
            row.states.clone_from(states);
        }
        Record::Water { .. } => row.kind = "water",
        Record::Trial {
            way,
            up,
            kept,
            will,
            ..
        } => {
            row.kind = "trial";
            row.way = Some(*way);
            row.up = Some(*up);
            row.kept = Some(*kept);
            row.will = Some(*will);
        }
        Record::Deed { will, .. } => {
            row.kind = "deed";
            row.way = Some(Way::Hands);
            row.will = Some(*will);
        }
        Record::Episode { .. } => row.kind = "episode",
        Record::Belief { .. } => row.kind = "belief",
    }
    row
}

impl Found {
    /// "search wider 3 / 1 / 2, sleep out 4 / 2 / 7, …": tried, kept and
    /// copied of every kind that happened.
    #[must_use]
    pub fn words(&self) -> String {
        let parts: Vec<String> = STEPS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.tried[*i] + self.kept[*i] + self.copied[*i] > 0)
            .map(|(i, step)| {
                format!(
                    "{} {} / {} / {}",
                    step.words(),
                    self.tried[i],
                    self.kept[i],
                    self.copied[i]
                )
            })
            .collect();
        if parts.is_empty() {
            "nothing".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

/// A trial, a judgement or a copy of the run (D50), for the counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrialEvent {
    /// The tick.
    pub tick: u64,
    /// The day (from 1).
    pub day: u64,
    /// Whose.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// What.
    pub told: Told,
    /// The way.
    pub way: Way,
    /// The step by its kind.
    pub step: Step,
    /// The body's will when the trial started, when its mind was read.
    pub will: Option<u8>,
    /// Whether the step was a kept way heard at the fire (D55).
    pub heard: bool,
}

/// A settlement at a year's end (24 November 2026, the lead's "combien de
/// villages, où vivent-ils"): the living whose homes lie within
/// [`SETTLEMENT_TILES`] of one another, link by link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    /// The mean of its homes.
    pub at: Pos,
    /// The living there, infants with their carrier.
    pub people: u32,
    /// Of them, by tribe (the first two).
    pub by_tribe: [u32; 2],
}

/// How far a settlement's homes link, in tiles on each axis: the homes
/// within it of one another are one settlement, link by link. Its own
/// measure, no longer the couples' `mate_within_tiles` (24 November 2026,
/// the brain in walking time).
pub const SETTLEMENT_TILES: u32 = 64;

/// How far the living went in a year (24 November 2026, the project lead:
/// "Faut le passer non en mètres, mais en temps de marche"): a measure, in
/// thousandths of a game minute of each one's own walk
/// ([`sim::brain::Mind::walk_milliminutes`]) and in tiles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReachYear {
    /// Each gather's end, from the gatherer's home: its walk.
    pub gather_mm: Vec<u64>,
    /// The same, in tiles.
    pub gather_tiles: Vec<u64>,
    /// Each grown one's notebook at each dawn: its places.
    pub places: Vec<u64>,
    /// The same: its farthest place from home, its walk.
    pub farthest_mm: Vec<u64>,
    /// The same, in tiles.
    pub farthest_tiles: Vec<u64>,
    /// The places the notebooks forgot for want of room.
    pub forgotten: u64,
    /// The tiles from home they lay at, summed.
    pub forgotten_tiles: u64,
}

impl ReachYear {
    /// The `permille`-th of `values` in order (the median at 500), 0 when
    /// there are none.
    #[must_use]
    pub fn quantile(values: &[u64], permille: usize) -> u64 {
        if values.is_empty() {
            return 0;
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        sorted[((sorted.len() - 1) * permille / 1000).min(sorted.len() - 1)]
    }
}

/// One dawn of a couple (24 November 2026, why couples part): in tiles,
/// on the longer axis as the parting rule counts, the spouses apart where
/// they woke, each one from its own home, and the two homes apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoupleDawn {
    /// The day.
    pub day: u64,
    /// The spouses apart.
    pub apart: u32,
    /// Each one from its own home, the lower id first.
    pub from_home: [u32; 2],
    /// Their homes apart.
    pub homes_apart: u32,
}

/// A parting with the dawns before it (24 November 2026).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parting {
    /// The day.
    pub day: u64,
    /// The two, the lower id first.
    pub pair: [BodyId; 2],
    /// Their dawns as spouses up to the parting's own, the oldest first.
    pub dawns: Vec<CoupleDawn>,
}

/// A grown body's home changed between two dawns (24 November 2026, why
/// daughter villages): where it went against the settlements of the dawn
/// before (the others' homes, linked as [`Settlement`]s are), and what it
/// knew of them. A village is such a settlement of [`VILLAGE_PEOPLE`] or
/// more that does not reach its old home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeChange {
    /// The day.
    pub day: u64,
    /// Who.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The home before.
    pub from: Pos,
    /// The home after.
    pub to: Pos,
    /// The other grown bodies whose home changed the same dawn to within
    /// reach of this one's new home.
    pub with: u32,
    /// The people of the settlements its old home reached, itself out.
    pub left_people: u32,
    /// The people of the settlements its new home reaches, itself out.
    pub joined_people: u32,
    /// The villages there were.
    pub villages: u32,
    /// Of them, those it knew a place within reach of.
    pub knew_villages: u32,
    /// The nearest village to its new home: (tiles, people).
    pub nearest_village: Option<(u32, u32)>,
    /// The places it knew of.
    pub known_places: u32,
    /// The campement its home was of at the dawn before (D64's numbers).
    pub camp_from: Option<u32>,
    /// The campement its new home is of at this dawn.
    pub camp_to: Option<u32>,
}

/// The people a settlement needs to count as a village in a
/// [`HomeChange`].
pub const VILLAGE_PEOPLE: u32 = 10;

/// A fertile couple's dawns in one age-year (24 November 2026, the
/// project lead: "ce qu'on veut, c'est des naissances. Et pas de
/// séparation physique"): together, or apart and why. Every dawn of a
/// fertile wife not with child, her spouse living; apart is farther than
/// `mate_within_tiles` on either axis. Each night apart has one cause, the
/// first that holds for a spouse away from its home: their homes apart,
/// its way to sleep out (D50), a goal held beyond a day (D56), its home
/// trial on its way, or none of these: the night caught it out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NightsApart {
    /// The fertile couples' dawns.
    pub dawns: u32,
    /// Those spent together.
    pub together: u32,
    /// Apart: their homes apart.
    pub homes_apart: u32,
    /// Apart: one sleeps out by its way.
    pub sleep_out: u32,
    /// Apart: one holds a goal beyond a day.
    pub goal: u32,
    /// Apart: one on its home trial.
    pub home_trial: u32,
    /// Apart: none of these, the night caught one out.
    pub caught_out: u32,
}

/// The grown bodies' dawns by age-year, at home or away (25 November
/// 2026, the project lead: do small groups ever spend nights out
/// together?). Away is farther from its home than the fire's reach
/// (`trials.imitate_tiles`) on either axis.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NightsOut {
    /// The grown bodies' dawns.
    pub dawns: u32,
    /// Those away from home: the night slept out of its campement
    /// ([`nights::NightsProbe::out`], 16 December 2026).
    pub away: u32,
    /// Those whose last lay was farther from their home's tile than the
    /// fire's reach (`trials.imitate_tiles`): the count before 16
    /// December 2026, kept to read the two side by side.
    pub off_tile: u32,
    /// Of them, asleep.
    pub asleep: u32,
    /// Of them, with two or more other grown bodies away from their own
    /// homes lying within the fire's reach: a group's night out.
    pub in_company: u32,
    /// The minutes the grown bodies walked in their nights, from the
    /// light's end to the dawn ([`nights::NightsProbe::walked_minutes`],
    /// 17 December 2026), all of them: over `dawns`, a person-night's.
    pub dark_walk_min: u32,
}

impl NightsApart {
    /// The dawns apart.
    #[must_use]
    pub fn apart(&self) -> u32 {
        self.dawns - self.together
    }
}

/// Why couples part and why homes move (24 November 2026): kept at every
/// dawn.
#[derive(Debug, Clone, Default)]
struct WhyProbe {
    /// Each couple's last dawns, by pair.
    couples: BTreeMap<(BodyId, BodyId), Vec<CoupleDawn>>,
    /// Each living body's home at the last dawn, with its tribe.
    homes: BTreeMap<BodyId, (Pos, u8)>,
    /// Each living body's campement at the last dawn.
    camps: BTreeMap<BodyId, u32>,
    partings: Vec<Parting>,
    changes: Vec<HomeChange>,
    /// The fertile couples' dawns, by age-year from the first.
    nights: Vec<NightsApart>,
    /// The grown bodies' dawns, at home or away, by age-year.
    out: Vec<NightsOut>,
    /// The same, dawn by dawn: [dawns, away] (1 December 2026, to read
    /// the nights out against the moon).
    by_day: Vec<[u32; 2]>,
}

/// The tiles between two tiles on the longer axis.
fn tiles_apart(a: Pos, b: Pos) -> u32 {
    (a.x - b.x).unsigned_abs().max((a.y - b.y).unsigned_abs())
}

/// A body's home: its mind's, else where it stands.
fn home_of(world: &World, brains: &Brains, id: BodyId) -> Option<Pos> {
    brains
        .mind(id)
        .map(sim::brain::Mind::home)
        .or_else(|| world.body(id).map(sim::Body::pos))
}

/// A couple's dawn now, the lower id first.
fn couple_dawn(world: &World, brains: &Brains, day: u64, pair: [BodyId; 2]) -> Option<CoupleDawn> {
    let (a, b) = (world.body(pair[0])?, world.body(pair[1])?);
    let (ha, hb) = (
        home_of(world, brains, pair[0])?,
        home_of(world, brains, pair[1])?,
    );
    Some(CoupleDawn {
        day,
        apart: tiles_apart(a.pos(), b.pos()),
        from_home: [tiles_apart(a.pos(), ha), tiles_apart(b.pos(), hb)],
        homes_apart: tiles_apart(ha, hb),
    })
}

/// The groups of `homes` linked within `reach`, link by link: each home's
/// group, a root index.
fn linked(homes: &[Pos], reach: u32) -> Vec<usize> {
    let mut root: Vec<usize> = (0..homes.len()).collect();
    for i in 0..homes.len() {
        for j in i + 1..homes.len() {
            if tiles_apart(homes[i], homes[j]) <= reach {
                let (ri, rj) = (find(&mut root, i), find(&mut root, j));
                root[ri.max(rj)] = ri.min(rj);
            }
        }
    }
    (0..homes.len()).map(|i| find(&mut root, i)).collect()
}

impl WhyProbe {
    /// Each fertile couple's dawn, together or apart and why
    /// ([`NightsApart`]).
    fn nights_at_dawn(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        (chain, nights): (&chain::Chain, &nights::NightsProbe),
    ) {
        let life = &content.needs.life;
        let today = world.today();
        // By age-year.
        let days_a_year = u64::from(world.calendar().days_per_age_year().max(1));
        let year =
            usize::try_from(u64::try_from(today).unwrap_or(0) / days_a_year).unwrap_or(usize::MAX);
        let reach = life.mate_within_tiles;
        let mut night = NightsApart::default();
        for woman in world.bodies() {
            if woman.sex() != Sex::Female
                || !life.is_fertile(world.age_milli(woman))
                || woman.pregnant().is_some_and(|p| p.since_day != today)
            {
                continue;
            }
            // Her partner, the other of her latest observed pair, a man.
            let Some(man) = nights
                .observed
                .partner(woman.id())
                .and_then(|s| world.body(s))
                .filter(|m| m.sex() == Sex::Male)
            else {
                continue;
            };
            night.dawns += 1;
            if tiles_apart(woman.pos(), man.pos()) <= reach {
                night.together += 1;
                continue;
            }
            let homes = [woman, man].map(|b| home_of(world, brains, b.id()));
            let away: Vec<&sim::brain::Mind> = [woman, man]
                .iter()
                .zip(homes)
                .filter(|(b, h)| h.is_none_or(|h| tiles_apart(b.pos(), h) > reach))
                .filter_map(|(b, _)| brains.mind(b.id()))
                .collect();
            let cause = if let [Some(a), Some(b)] = homes
                && tiles_apart(a, b) > reach
            {
                &mut night.homes_apart
            } else if away.iter().any(|m| m.ways().sleep_out) {
                &mut night.sleep_out
            } else if away.iter().any(|m| m.holds_goal()) {
                &mut night.goal
            } else {
                &mut night.caught_out
            };
            *cause += 1;
        }
        self.nights_out_at_dawn((world, brains, content), (chain, nights), year);
        if self.nights.len() <= year {
            self.nights.resize(year + 1, NightsApart::default());
        }
        let n = &mut self.nights[year];
        for (total, add) in [
            (&mut n.dawns, night.dawns),
            (&mut n.together, night.together),
            (&mut n.homes_apart, night.homes_apart),
            (&mut n.sleep_out, night.sleep_out),
            (&mut n.goal, night.goal),
            (&mut n.home_trial, night.home_trial),
            (&mut n.caught_out, night.caught_out),
        ] {
            *total += add;
        }
    }

    /// Each grown body's dawn, at home or away ([`NightsOut`]): away by
    /// where it slept the night (16 December 2026: out of its campement
    /// for most of the night, [`nights::NightsProbe::out`]; before, where
    /// it lay down farther than the fire's reach from its home's tile,
    /// kept as `off_tile`).
    fn nights_out_at_dawn(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        (chain, nights): (&chain::Chain, &nights::NightsProbe),
        year: usize,
    ) {
        let reach = content.needs.trials.imitate_tiles;
        let mut night = NightsOut::default();
        let away: Vec<(Pos, bool)> = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0 && world.age_milli(b) >= 16_000)
            .filter_map(|b| {
                night.dawns += 1;
                night.dark_walk_min += nights
                    .walked_minutes(b.id(), world.calendar().ticks_per_day())
                    .unwrap_or(0);
                let home = home_of(world, brains, b.id())?;
                let at = chain.night_place(b);
                night.off_tile += u32::from(tiles_apart(at, home) > reach);
                (nights.out(b.id()) == Some(true)).then_some((at, b.condition().asleep))
            })
            .collect();
        for (i, &(at, asleep)) in away.iter().enumerate() {
            night.away += 1;
            night.asleep += u32::from(asleep);
            let near = away
                .iter()
                .enumerate()
                .filter(|&(j, &(other, lying))| j != i && lying && tiles_apart(at, other) <= reach)
                .count();
            night.in_company += u32::from(near >= 2);
        }
        if self.out.len() <= year {
            self.out.resize(year + 1, NightsOut::default());
        }
        self.by_day.push([night.dawns, night.away]);
        let n = &mut self.out[year];
        n.dawns += night.dawns;
        n.away += night.away;
        n.off_tile += night.off_tile;
        n.asleep += night.asleep;
        n.in_company += night.in_company;
        n.dark_walk_min += night.dark_walk_min;
    }

    /// At a dawn: each couple's dawn, then the grown bodies whose home
    /// changed since the last.
    fn dawn(
        &mut self,
        (world, brains, content): (&World, &Brains, &Content),
        (people, chain, nights): (
            &BTreeMap<BodyId, Person>,
            &chain::Chain,
            &nights::NightsProbe,
        ),
        day: u64,
    ) {
        self.nights_at_dawn((world, brains, content), (chain, nights));
        for (a, b) in nights.observed.couples() {
            if let Some(d) = couple_dawn(world, brains, day, [a, b]) {
                let dawns = self.couples.entry((a, b)).or_default();
                dawns.retain(|old| old.day + 13 > day);
                dawns.push(d);
            }
        }
        let now: BTreeMap<BodyId, (Pos, u8)> = world
            .bodies()
            .iter()
            .filter(|b| b.condition().vitality.points() > 0)
            .filter_map(|b| {
                let id = b.carried_by().unwrap_or(b.id());
                let tribe = people.get(&b.id()).map_or(0, |p| p.tribe);
                home_of(world, brains, id).map(|h| (b.id(), (h, tribe)))
            })
            .collect();
        let movers: Vec<(BodyId, Pos, Pos, u8)> = world
            .bodies()
            .iter()
            .filter(|b| world.age_milli(b) >= 16_000 && brains.mind(b.id()).is_some())
            .filter_map(|b| {
                let (from, _) = *self.homes.get(&b.id())?;
                let (to, tribe) = *now.get(&b.id())?;
                // The spot one lies on shifting within its home's reach
                // is no move (D70): a home follows where one lies.
                let reach = u32::try_from(sim::brain::HOME_TILES).unwrap_or(0);
                (tiles_apart(from, to) > reach).then_some((b.id(), from, to, tribe))
            })
            .collect();
        if !movers.is_empty() {
            self.moved(brains, content, day, &movers);
        }
        self.camps = now
            .iter()
            .filter_map(|(b, (h, _))| brains.campements().camp_of_home(*h).map(|c| (*b, c.id)))
            .collect();
        self.homes = now;
    }

    /// The home changes of a dawn against the homes of the dawn before.
    fn moved(
        &mut self,
        brains: &Brains,
        content: &Content,
        day: u64,
        movers: &[(BodyId, Pos, Pos, u8)],
    ) {
        let reach = SETTLEMENT_TILES;
        let side = i32::try_from(content.needs.thought.place_tiles)
            .unwrap_or(16)
            .max(1);
        for &(body, from, to, tribe) in movers {
            let homes: Vec<Pos> = self
                .homes
                .iter()
                .filter(|(id, _)| **id != body)
                .map(|(_, (h, _))| *h)
                .collect();
            let group = linked(&homes, reach);
            let mut people_in: BTreeMap<usize, u32> = BTreeMap::new();
            for g in &group {
                *people_in.entry(*g).or_default() += 1;
            }
            let reached = |at: Pos| -> BTreeSet<usize> {
                homes
                    .iter()
                    .zip(&group)
                    .filter(|(h, _)| tiles_apart(**h, at) <= reach)
                    .map(|(_, g)| *g)
                    .collect()
            };
            let people_of = |gs: &BTreeSet<usize>| gs.iter().map(|g| people_in[g]).sum::<u32>();
            let (left, joined) = (reached(from), reached(to));
            let villages: BTreeSet<usize> = people_in
                .iter()
                .filter(|(g, n)| **n >= VILLAGE_PEOPLE && !left.contains(g))
                .map(|(g, _)| *g)
                .collect();
            let known: Vec<Pos> = brains.mind(body).map_or_else(Vec::new, |m| {
                m.places_known()
                    .map(|k| Pos::new(k.0 * side + side / 2, k.1 * side + side / 2))
                    .collect()
            });
            let knew: BTreeSet<usize> = known
                .iter()
                .flat_map(|p| reached(*p))
                .filter(|g| villages.contains(g))
                .collect();
            let nearest_village = homes
                .iter()
                .zip(&group)
                .filter(|(_, g)| villages.contains(g))
                .map(|(h, g)| (tiles_apart(*h, to), people_in[g]))
                .min();
            let with = movers
                .iter()
                .filter(|m| m.0 != body && tiles_apart(m.2, to) <= reach)
                .count();
            self.changes.push(HomeChange {
                day,
                body,
                tribe,
                from,
                to,
                with: u32::try_from(with).unwrap_or(u32::MAX),
                left_people: people_of(&left),
                joined_people: people_of(&joined),
                villages: u32::try_from(villages.len()).unwrap_or(u32::MAX),
                knew_villages: u32::try_from(knew.len()).unwrap_or(u32::MAX),
                nearest_village,
                known_places: u32::try_from(known.len()).unwrap_or(u32::MAX),
                camp_from: self.camps.get(&body).copied(),
                camp_to: brains.campements().camp_of_home(to).map(|c| c.id),
            });
        }
    }

    /// A parting now: the couple's dawns kept, and this one.
    fn parted(&mut self, world: &World, brains: &Brains, day: u64, a: BodyId, b: BodyId) {
        let pair = [a.min(b), a.max(b)];
        let mut dawns = self.couples.remove(&(pair[0], pair[1])).unwrap_or_default();
        dawns.retain(|d| d.day + 13 > day && d.day != day);
        dawns.extend(couple_dawn(world, brains, day, pair));
        self.partings.push(Parting { day, pair, dawns });
    }
}

/// One verification (D67), for the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verification {
    /// The day.
    pub day: u64,
    /// Who verified.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// Who had told it (itself for its own memory).
    pub from: BodyId,
    /// What it looked at.
    pub kind: Checked,
    /// What was told.
    pub told: i64,
    /// What it found, if it got there.
    pub found: Option<i64>,
    /// Found as told.
    pub confirmed: bool,
    /// Its record of the teller, before and after.
    pub trust: (i16, i16),
}

/// A move proposed at nightfall (lot D1 of the moves, 11 December 2026):
/// who, where to, and the proposer's own weighing of the place alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Felt {
    /// The journée.
    pub day: u64,
    /// Who.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The gain a journée there by its notes, at their low end, per mille
    /// of a day of need.
    pub gain: i64,
    /// The push it felt.
    pub push: u64,
    /// Its greatest surprise there.
    pub surprise: u64,
    /// What the place alone is worth to it against staying, over its stay.
    pub worth: i64,
    /// The departure's cost once.
    pub cost: i64,
    /// The walk there by its map, in tiles.
    pub tiles: u64,
    /// Its reach, in tiles.
    pub reach: u64,
    /// The fear of here less there it weighed, once.
    pub fear: i64,
    /// What the water there saves it a journée against home.
    pub water: i64,
    /// The share of its own near there less near home, a journée, when
    /// its own are its reason (lot D2); 0 otherwise.
    pub mine: i64,
}

/// Moving as a consequence, for the data (amended 24 November 2026).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MovingProbe {
    /// Each move proposed at nightfall.
    pub felt: Vec<Felt>,
    /// Each surprise lived: (day, body, tribe, gain, stayers, what they
    /// gathered, spouse took the day).
    pub surprised: Vec<(u64, BodyId, u8, u64, u32, u64, bool)>,
    /// Each day gone to see a surprise told: (day, body, tribe, teller).
    pub go_see: Vec<(u64, BodyId, u8, BodyId)>,
    /// Each verification (D67): its day, who, its tribe, whom it had from,
    /// what it looked at, what was told and found, whether found as told,
    /// and its record of the teller before and after.
    pub verified: Vec<Verification>,
    /// Each doubt of its own memory before calling a move (D67): day,
    /// body, tribe, its doubt, what it did.
    pub own_doubt: Vec<(u64, BodyId, u8, u8, Doubted)>,
    /// How many places came to mind whole at each nightfall's weighing of
    /// a move (decision lot 5): the count, and how many weighings had it.
    pub recalled: BTreeMap<u8, u32>,
    /// The nights each grown body was hungry at nightfall, by body: the
    /// days.
    pub hungry: BTreeMap<BodyId, BTreeSet<u64>>,
    /// The nightfalls each grown body lived, by body: the days.
    pub alive: BTreeMap<BodyId, BTreeSet<u64>>,
    /// By (tribe, year): the grown bodies' dawns, and those of them
    /// pushed (the push at the last nightfall at its threshold or more).
    pub pushed: BTreeMap<(u8, u64), (u32, u32)>,
    /// Each grown one's last day as its push felt it, at each dawn (lot 1
    /// of the moves): the day closed, who, the food gathered (per mille of
    /// a day of need), the tiles walked less the walks to drink, the push.
    pub days: Vec<[u64; 5]>,
    /// The tiles from home each grown body had walked when it first drank,
    /// by body and day, the days it drank (24 November 2026, the movers'
    /// water).
    pub drink: BTreeMap<BodyId, BTreeMap<u64, u64>>,
}

/// What a move did to its mover (amended 24 November 2026, the utility
/// measure): its hungry nights over the season after it set off, against
/// the mean of the grown of its tribe who moved neither in the season
/// before nor in that one, over the same nights, all alive throughout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveUtility {
    /// The day it set off.
    pub day: u64,
    /// Who.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// Its hungry nights over the season after.
    pub mover: u32,
    /// The stayers compared with.
    pub stayers: u32,
    /// Their mean hungry nights over the same season, in thousandths.
    pub stayers_milli: u64,
    /// The mover's mean tiles from home to its first drink, the days it
    /// drank, over the season before it set off and the season after.
    pub mover_drink: (Option<u64>, Option<u64>),
    /// The stayers' mean of theirs over the season after.
    pub stayers_drink: Option<u64>,
}

impl Report {
    /// Where they live at the end (24 November 2026): the map with each
    /// settlement of the last year as a disc, its area the people, blue
    /// the first tribe's share, orange the second's, and the count of
    /// settlements every five years.
    #[must_use]
    pub fn settlements_section(&self) -> String {
        let Some((last, groups)) = self.settlements.iter().next_back() else {
            return String::new();
        };
        let (w, hgt) = self.map_side;
        let most = groups.iter().map(|g| g.people).max().unwrap_or(1).max(1);
        let unit = u64::from(w.max(hgt) / 30).max(1);
        let mut discs = String::new();
        for g in groups {
            let r =
                unit * (u64::from(g.people) * 10_000 / u64::from(most)).isqrt() / 100 + unit / 4;
            let colour = if g.by_tribe[0] >= g.by_tribe[1] {
                "#2a6fdb"
            } else {
                "#e07b00"
            };
            let _ = write!(
                discs,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{r}\" fill=\"{colour}\" fill-opacity=\"0.55\" stroke=\"#fff\" stroke-width=\"{}\"/>\
                 <text x=\"{}\" y=\"{}\" font-size=\"{}\" text-anchor=\"middle\" dominant-baseline=\"middle\" fill=\"#fff\" font-weight=\"bold\">{}</text>",
                g.at.x,
                g.at.y,
                unit / 8,
                g.at.x,
                g.at.y,
                unit * 9 / 10,
                g.people
            );
        }
        let counts: Vec<String> = self
            .settlements
            .iter()
            .filter(|(y, _)| **y == 1 || *y % 5 == 0 || *y == last)
            .map(|(y, g)| {
                let big = g.iter().filter(|s| s.people >= 10).count();
                format!("year {y}: {} ({big} of ten or more)", g.len())
            })
            .collect();
        format!(
            "<h2>Where they live</h2><p>At the end of year {last}: <b>{} settlements</b> (homes within {} tiles of one another, link by link), the number in each disc its people; blue the first tribe, orange the second.</p>\
             <svg class=\"map\" viewBox=\"0 0 {w} {hgt}\" style=\"max-width:100%;height:auto\"><image href=\"data:image/png;base64,{}\" x=\"0\" y=\"0\" width=\"{w}\" height=\"{hgt}\" preserveAspectRatio=\"none\"/>{discs}</svg>\
             <p>Settlements: {}.</p>",
            groups.len(),
            self.settlement_reach,
            png::base64(&self.map_png),
            counts.join("; ")
        )
    }

    /// How far the living went, year by year (24 November 2026, the brain
    /// in walking time): [`ReachYear`], in game minutes of each one's walk
    /// and in tiles.
    #[must_use]
    pub fn reach_section(&self) -> String {
        if self.reach.is_empty() {
            return String::new();
        }
        let q = ReachYear::quantile;
        let min = |mm: u64| format!("{}.{}", mm / 1000, mm % 1000 / 100);
        let mut rows = String::new();
        for (year, r) in &self.reach {
            let places = r
                .places
                .iter()
                .sum::<u64>()
                .checked_div(u64::try_from(r.places.len()).unwrap_or(1))
                .unwrap_or(0);
            let _ = write!(
                rows,
                "<tr><td>{year}</td><td>{}</td><td>{} ({} t)</td><td>{} ({} t)</td><td>{places}</td><td>{} ({} t)</td><td>{} ({} t)</td><td>{}</td><td>{} t</td></tr>",
                r.gather_mm.len(),
                min(q(&r.gather_mm, 500)),
                q(&r.gather_tiles, 500),
                min(q(&r.gather_mm, 900)),
                q(&r.gather_tiles, 900),
                min(q(&r.farthest_mm, 500)),
                q(&r.farthest_tiles, 500),
                min(r.farthest_mm.iter().copied().max().unwrap_or(0)),
                r.farthest_tiles.iter().copied().max().unwrap_or(0),
                r.forgotten,
                r.forgotten_tiles.checked_div(r.forgotten).unwrap_or(0),
            );
        }
        format!(
            "<h2>How far they go</h2><p>In game minutes of each one's own walk (a game minute is a 1,440th of the day), tiles in brackets: the gathers from the gatherer's home, the notebooks of the grown at each dawn, and the places forgotten for want of room.</p>\
             <table><tr><th>Year</th><th>Gathers</th><th>From home, median</th><th>From home, 90 %</th><th>Notebook places</th><th>Farthest kept, median</th><th>Farthest kept, most</th><th>Forgotten</th><th>Forgotten, from home</th></tr>{rows}</table>"
        )
    }

    /// The utility of each move (amended 24 November 2026): see
    /// [`MoveUtility`]. A move whose mover did not live the whole season
    /// after, or with no stayer, is left out.
    #[must_use]
    pub fn move_utility(&self) -> Vec<MoveUtility> {
        let season = u64::from(self.calendar().days_per_cycle() / 4).max(1);
        let m = &self.moving;
        let lived = |b: BodyId, from: u64, to: u64| {
            m.alive
                .get(&b)
                .is_some_and(|days| (from..=to).all(|d| days.contains(&d)))
        };
        let hungry = |b: BodyId, from: u64, to: u64| {
            m.hungry
                .get(&b)
                .map_or(0, |days| days.range(from..=to).count())
        };
        let drink = |b: BodyId, from: u64, to: u64| {
            let days = m.drink.get(&b)?;
            let (sum, n) = days
                .range(from..=to)
                .fold((0, 0), |(sum, n), (_, &t)| (sum + t, n + 1));
            (n > 0).then(|| sum / n)
        };
        let moved = |b: BodyId, from: u64, to: u64| {
            self.home_moves
                .iter()
                .any(|h| h.body == b && h.how == "trial" && (from..=to).contains(&h.day))
        };
        self.home_moves
            .iter()
            .filter(|h| h.how == "trial")
            .filter_map(|h| {
                let (from, to) = (h.day + 1, h.day + season);
                if !lived(h.body, from, to) {
                    return None;
                }
                let stayed: Vec<BodyId> = m
                    .alive
                    .keys()
                    .filter(|&&b| b != h.body)
                    .filter(|&&b| self.people.get(&b).map(|p| p.tribe) == Some(h.tribe))
                    .filter(|&&b| lived(b, from, to) && !moved(b, h.day.saturating_sub(season), to))
                    .copied()
                    .collect();
                let stayers: Vec<usize> = stayed.iter().map(|&b| hungry(b, from, to)).collect();
                let stayers_tiles: Vec<u64> =
                    stayed.iter().filter_map(|&b| drink(b, from, to)).collect();
                if stayers.is_empty() {
                    return None;
                }
                let n = u64::try_from(stayers.len()).unwrap_or(u64::MAX);
                let sum = u64::try_from(stayers.iter().sum::<usize>()).unwrap_or(u64::MAX);
                Some(MoveUtility {
                    day: h.day,
                    body: h.body,
                    tribe: h.tribe,
                    mover: u32::try_from(hungry(h.body, from, to)).unwrap_or(u32::MAX),
                    stayers: u32::try_from(n).unwrap_or(u32::MAX),
                    stayers_milli: sum * 1000 / n,
                    mover_drink: (
                        drink(h.body, h.day.saturating_sub(season), h.day),
                        drink(h.body, from, to),
                    ),
                    stayers_drink: (!stayers_tiles.is_empty()).then(|| {
                        stayers_tiles.iter().sum::<u64>()
                            / u64::try_from(stayers_tiles.len()).unwrap_or(1)
                    }),
                })
            })
            .collect()
    }
}

/// A move called at the fire (D56, amended 24 November 2026), for the
/// data: who called, where to, the gain told, and each listener's balance
/// with its partner (the observed pairs, lot 9 step 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveCall {
    /// The day (from 1).
    pub day: u64,
    /// Who called.
    pub caller: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The fire.
    pub camp: Pos,
    /// The new home.
    pub to: Pos,
    /// The gain told, in per mille of a day of need.
    pub gain: i64,
    /// How the caller fared at its old home by its notes.
    pub caller_home_fare: Option<i64>,
    /// The caller's partner ([`observed::Observed::partner`]).
    pub caller_partner: Option<BodyId>,
    /// Who first called it, when the caller tells a call it kept for its
    /// spouse's presence.
    pub from: Option<BodyId>,
    /// Each listener, with its spouse then.
    pub weighed: Vec<(Weighed, Option<BodyId>)>,
    /// The caller's own weighing after its spouse said no.
    pub own: Option<Weighed>,
    /// Each present who did not weigh it, why, and its spouse.
    pub unheard: Vec<(BodyId, Unheard, Option<BodyId>)>,
    /// Weighed alone at no fire (`go_alone`): the caller's own weighing
    /// in `own`, nobody heard it.
    pub alone: bool,
}

/// A goal held over several days (D56, amended 24 November 2026), for
/// the data: set, and how it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoalRow {
    /// Whose.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The day it was set (from 1).
    pub day: u64,
    /// Where to.
    pub to: Pos,
    /// How far, in tiles.
    pub tiles: u32,
    /// The load it set off with, in kilojoules.
    pub load_kj: u64,
    /// How it ended, and the day; `None` while held at the run's end.
    pub end: Option<(GoalEnd, u64)>,
}

/// A home moved (D50), for the data (22 November 2026): by a trial, by a
/// copy, or back again when a trial of the home is given up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HomeMove {
    /// The tick.
    pub tick: u64,
    /// The day (from 1).
    pub day: u64,
    /// Whose.
    pub body: BodyId,
    /// Its tribe.
    pub tribe: u8,
    /// The home before.
    pub from: Pos,
    /// The home after.
    pub to: Pos,
    /// "trial", "copy" or "reverted".
    pub how: &'static str,
}

/// The side of a cell of the presence grid, in tiles: where each tribe's
/// living stood at noon, counted by the year (22 November 2026, for the
/// lab's map). The vivarium's world of 2,176 tiles is 68 × 68 cells.
pub const PRESENCE_CELL_TILES: u32 = 32;

/// Where a tribe's living were over a year: bodies counted once a day at
/// noon, by cell of [`PRESENCE_CELL_TILES`] a side, keyed `(cx, cy)`.
pub type Presence = BTreeMap<(u32, u32), u32>;

/// A tribe's ways at a year's end (D50): of its living with a mind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WaysInUse {
    /// Minds read.
    pub minds: u32,
    /// How many sleep out.
    pub sleep_out: u32,
    /// The median of the reserve the living want (O11: learnt, no longer
    /// the way `stock_kj`).
    pub median_stock_kj: u64,
    /// The quartiles of the reserve wanted: the first, the median, the
    /// third.
    pub stock_kj_quartiles: [u64; 3],
    /// The camp: the median home (median x, median y).
    pub camp: Option<Pos>,
    /// How the living grade their own home by their notebooks (D53,
    /// amended 24 November 2026): the least, the median, the most, in per
    /// mille of a day of need.
    pub home_grades: Option<[i64; 3]>,
}

/// How a person came into a family (lot 3 C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// At the departure, day one.
    Start,
    /// Born into it.
    Born,
    /// Turned sixteen: a family of its own.
    Grown,
    /// Married into the family of this woman.
    Married(BodyId),
}

/// Why a person left a family (lot 3 C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    /// Turned sixteen: a family of its own.
    Grown,
    /// Married: into the family of this woman.
    Married(BodyId),
    /// Died.
    Died,
}

/// A person's time in a family (lot 3 C): from a day, until a day and a
/// reason, or to the end of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Membership {
    /// Who.
    pub who: BodyId,
    /// The first day (from 1).
    pub from_day: u64,
    /// How it came.
    pub arrived: Arrival,
    /// The day it left and why; `None` while it is still in at the end.
    pub until: Option<(u64, Leaving)>,
}

/// A family of the report (lot 3 C, D41): a couple and its children under
/// sixteen, named by the mother ("the family of person 7"); a single adult
/// is a family of one. Worked out from the people: `sim` keeps no family.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Family {
    /// Its tribe.
    pub tribe: u8,
    /// Everyone who was in it, in the order of the ids, then of the days.
    pub members: Vec<Membership>,
    /// Its lines: arrivals, births, lost pregnancies, weanings, departures
    /// and deaths, in order.
    pub lines: Vec<Entry>,
}

/// A tribe's year in numbers (lot 3 C, the proposal's section 2 and 4.2).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Year {
    /// The tribe.
    pub tribe: u8,
    /// The year (from 1).
    pub year: u64,
    /// Alive at the year's end (or the run's).
    pub population: u32,
    /// Alive at the year's start.
    pub population_before: u32,
    /// Born in the year.
    pub births: u32,
    /// Died in the year, by cause, in the order of [`DEATHS`].
    pub deaths: [u32; 8],
    /// The season of each death of hunger.
    pub hunger_seasons: Vec<String>,
    /// Days between a birth of the year and its mother's birth before it.
    pub intervals_days: Vec<u64>,
    /// Children born in the run who turned fifteen by the year's end, and
    /// how many of them were alive to.
    pub fifteen: (u32, u32),
    /// Women of the fertile years alive at the year's end, and how many of
    /// them have no living spouse and no man of the tribe they could take.
    pub fertile: (u32, u32),
    /// Trials started in the year (D50).
    pub trials: u32,
    /// Trials judged in the year and kept.
    pub kept: u32,
    /// Ways copied from camp-mates in the year.
    pub copied: u32,
    /// Homes moved in the year: by a trial of the home, or by copying it.
    pub homes_moved: u32,
    /// The ways in use at the year's end.
    pub ways: WaysInUse,
}

/// The causes of death, in the order of [`Year::deaths`].
pub const DEATHS: [Death; 8] = [
    Death::Illness,
    Death::OldAge,
    Death::Childbirth,
    Death::Starved,
    Death::Dehydrated,
    Death::Froze,
    Death::Burnt,
    Death::Beast,
];

/// "of hunger", "in childbirth".
fn cause_words(cause: Death) -> &'static str {
    match cause {
        Death::Starved => "of hunger",
        Death::Froze => "of cold",
        Death::Dehydrated => "of thirst",
        Death::Childbirth => "in childbirth",
        Death::Illness => "of illness",
        Death::OldAge => "of old age",
        Death::Burnt => "of burns",
        Death::Beast => "killed by a beast",
    }
}

/// Up to this many game days (two years), a person's page shows every
/// line of its life, thoughts and gathers included; past it, only the
/// lines of life (birth, spouse, children, weaning, death), with the count
/// of the rest: a couple's twenty years wrote 640,000 rows and 65 MB.
pub const FULL_LINES_DAYS: u32 = 100;

/// At most this many points on a curve: a sample every so many is drawn
/// when the run has more, so twenty years weigh what two do.
const CURVE_POINTS: usize = 1200;

/// Whether a line of a person's page is one of its life: birth, spouse,
/// children, weaning, loss, death; not a thought, a meal, a drink or a
/// gather.
fn is_life_line(what: &str) -> bool {
    [
        "is born",
        "become spouses",
        "is the child of",
        "is weaned",
        "is taken by",
        "is left alone",
        "loses the child",
        "dies ",
    ]
    .iter()
    .any(|key| what.contains(key))
}

/// Whether a line of a person's page is one of its trials (D50): shown
/// past [`FULL_LINES_DAYS`] like the lines of life.
/// The fire's lines of a life (D55): what it told of its trials, the
/// rumours it dispelled.
fn is_fire_line(what: &str) -> bool {
    what.contains("at the fire, ")
        || what.contains("finds nothing where")
        || what.contains("'s group of")
}

fn is_trial_line(what: &str) -> bool {
    [
        "tries a way",
        "keeps its way",
        "gives up its way",
        "copies ",
    ]
    .iter()
    .any(|key| what.contains(key))
}

/// Every `n`th of `items`, so that at most [`CURVE_POINTS`] remain.
fn thinned<T>(items: &[T]) -> impl Iterator<Item = &T> {
    let step = items.len().div_ceil(CURVE_POINTS).max(1);
    items.iter().step_by(step)
}

/// What a run produced.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// What it was given.
    pub settings: Settings,
    /// Thirst's felt threshold, in points, and a point's millilitres for
    /// a grown body (the content's, for the thirst spells).
    pub thirst_scale: (u32, u32),
    /// Tiles a side of the world, and its camp.
    pub map_side: (u32, u32),
    /// The tribes' camps, A first.
    pub camps: Vec<Pos>,
    /// Ticks run.
    pub ticks: u64,
    /// The chronicle, in order.
    pub chronicle: Vec<Entry>,
    /// The people 24 times a day.
    pub samples: Vec<Sample>,
    /// A page per person, by id.
    pub people: BTreeMap<BodyId, Person>,
    /// The map's picture (PNG), one pixel a `map_scale` tiles.
    pub map_png: Vec<u8>,
    /// Tiles a pixel of the picture.
    pub map_scale: u32,
    /// The content's rates the people live by, in points of 100 a game
    /// day, named: shown with the factors so a reader knows the rules of
    /// the run without opening `needs.ron`.
    pub rates: Vec<(&'static str, u32)>,
    /// Every value of `content/needs.ron` the run lived by (lab 6, the
    /// factors as cards), by its path in the file (`thought.place_tiles`),
    /// the run's own: a control run's switched-off section as it ran.
    pub factors: Vec<(String, serde_json::Value)>,
    /// The trees and plants bearing food on the whole map, chunk by chunk
    /// and season by season (lab 6, the food map).
    pub bearers: Bearers,
    /// The land's food by season (25 November 2026): what the plants hold
    /// day by day, untouched, and near each tribe's camp.
    pub land_food: land_food::LandFood,
    /// The ground's height over the map, a value every few tiles (lab 6,
    /// the relief map).
    pub relief: Relief,
    /// Each tribe's food, year by year (lot 2): by (tribe, year).
    pub food: BTreeMap<(u8, u64), Balance>,
    /// The trials, judgements and copies of the run, in order (D50).
    pub trials: Vec<TrialEvent>,
    /// Each tribe's ways at each year's end (D50): by (tribe, year).
    pub ways_in_use: BTreeMap<(u8, u64), WaysInUse>,
    /// Where each tribe's living were, by (tribe, year): counted once a
    /// day at noon, by cell of [`PRESENCE_CELL_TILES`].
    pub presence: BTreeMap<(u8, u64), Presence>,
    /// Where every living body stood at noon, day by day (22 November
    /// 2026, for the lab's map of the movements): `(day, [(id, pos), …])`,
    /// days in order, bodies in id order.
    pub positions: Vec<(u64, Vec<(BodyId, Pos)>)>,
    /// The homes moved over the run, in order (D50).
    pub home_moves: Vec<HomeMove>,
    /// The moves called at the fire, in order (D56, amended 24 November
    /// 2026).
    pub move_calls: Vec<MoveCall>,
    /// Each weighing of a move traced, with its shadow readings (25
    /// December 2026, [`moved`]).
    pub move_reads: moved::MoveReads,
    /// Moving as a consequence (amended 24 November 2026): the moves
    /// felt, the surprises, the days gone to see, and what the moves did
    /// to the movers' hungry nights.
    pub moving: MovingProbe,
    /// The hands (D57): the containers made, carried, torn, told.
    pub hands: hands::HandsProbe,
    /// The problems (D50 and D57, amended 26 November 2026).
    pub problems: problems::ProblemsProbe,
    /// Illness as episodes (D49, amended 26 November 2026).
    pub illness: illness::IllnessProbe,
    /// Learning causes, believe without acting (D59).
    pub learning: learning::LearningProbe,
    /// Water: the trips to drink, the drinks, the hollows (D57, amended
    /// 29 November 2026).
    pub water: water::WaterProbe,
    /// What was learnt instead of known (N2a, O47): the fires passed and
    /// what the minds made of it, the products of the deeds known.
    pub learnt: serde_json::Value,
    /// The deaths learnt by those whose ties weighed the dead (N8).
    pub ties_deaths: serde_json::Value,
    /// Fatigue (D61): the gauges at noon and nightfall, the collapses,
    /// the trip choices with what the frame weighed.
    pub fatigue: fatigue::FatigueProbe,
    /// The children (3 December 2026): near whom each lay, its camp and
    /// its mother's, its person by the dependence count, its death.
    pub children: children::ChildrenProbe,
    /// Who is at the evening fire, by age band (D55, 2 December 2026).
    pub fire_presence: fire::FirePresence,
    /// The lack of what is expected, in shadow (D79, 26 December 2026).
    pub lack: lack::LackProbe,
    /// The belonging by the effort seen, in shadow (D80, 26 December
    /// 2026; [`belong::BelongProbe`]): its block of the JSON.
    pub belonging: serde_json::Value,
    /// Where one lies (D70, 3 December 2026): the distances between
    /// sleepers, spouses, a mother and her small child, families; the
    /// tiles shared; the wakings by a neighbour.
    pub place: place::PlaceProbe,
    /// The nights, counted (15 December 2026): each grown body's night in
    /// one of the project lead's seven classes, and the couples'.
    pub night_classes: nights::NightsProbe,
    /// The walks as they were (4 December 2026): each body's turning
    /// points, written beside the JSON, and the map seen, the walks with
    /// no way found, the metres the grown walked.
    pub walks: walks::WalksProbe,
    /// Each gathering at a place as it ended (the return measured, 26
    /// December 2026, [`gather_ends`]).
    pub gather_ends: gather_ends::GatherEnds,
    /// The one weighing in shadow (lot 3.0, `--pesee`): written beside the
    /// JSON, not in it.
    pub pesee: Option<serde_json::Value>,
    /// What is doubted read from what was lived alike (30 December
    /// 2026, `sim::brain::alike`): the JSON's `doubt_alike`.
    pub doubt_alike: serde_json::Value,
    /// The scene of the theatre played, if one was asked (D74).
    pub scene: Option<theatre::Played>,
    /// Gathering by patch, step 0 (7 December 2026): each body's rates
    /// an hour out and in the hand, what the looks did, the corners' runs
    /// and why they ended, the arrivals by what the mind was about.
    pub gathering_measure: serde_json::Value,
    /// The reserve learnt (O11, 3 December 2026): what the living believe
    /// of food's keep and of their journée's eating at the end, and what
    /// was learnt in the run.
    pub stores: serde_json::Value,
    /// What follows what (D76): the sequels of the living at the end,
    /// what the notes did, each journée's far moments. Read by no choice.
    pub sequels: serde_json::Value,
    /// What the living believe their effort costs at the end (K13, 3
    /// December 2026): innate, then learnt by the hunger that follows.
    pub effort: serde_json::Value,
    /// What the living believe of their bodies (lot 2).
    pub soi: serde_json::Value,
    /// The campements (D64, 2 December 2026): each at every cycle's end,
    /// and their births, fusions, fissions and deaths.
    pub campements: camps::Camps,
    /// Fire in the world (D62): the `burning` block, worked out from the
    /// world's record of its fires at the run's end.
    pub burning: serde_json::Value,
    /// The searches for absent kin (D56, amended 27 November 2026).
    pub search: search::SearchProbe,
    /// What the run cost, part by part (the light brain's step 0).
    pub cost: cost::CostProbe,
    /// What grows, counted at the start, each cycle's end and the end
    /// ([`inventory::InventoryProbe`], 7 December 2026).
    pub inventory: inventory::InventoryProbe,
    /// The dead wood counted at each season's end and the end
    /// ([`wood::WoodProbe`], block 2, lot B1).
    pub wood: wood::WoodProbe,
    /// The well counted at each season's end, with `--count-well`
    /// ([`well::WellProbe`], 9 December 2026).
    pub well: well::WellProbe,
    /// The grid of sectors against the exact count, at each season's end
    /// ([`sectors::SectorsProbe`], D75, 25 December 2026).
    pub sectors: sectors::SectorsProbe,
    /// The memory of tracts, each mind's at each season's end
    /// ([`tracts::TractsProbe`], D77, 25 December 2026).
    pub tracts: tracts::TractsProbe,
    /// The heap measured (the model « possession et valeur », lot 1, 25
    /// December 2026; [`heap::HeapProbe`]): its block of the JSON.
    pub heap: serde_json::Value,
    /// The hours a married body felt hunger within a voice of food it
    /// saw its spouse lay, one JSON object a line, written beside the
    /// JSON (`NAME.hungry-hours.jsonl`; [`heap::HeapProbe`], a measure).
    pub hungry_hours: String,
    /// Trust read at each season's end, with `--count-trust`
    /// ([`trust::TrustProbe`], 9 December 2026).
    pub trust: trust::TrustProbe,
    /// Each mind's own read at each season's end (lot 0 of the groups
    /// held in minds, 12 December 2026): the journée, then each mind with
    /// who, the count of the life shared and kin
    /// ([`sim::brain::Brains::circles_held`]).
    pub circles: Vec<(u64, sim::brain::CirclesHeld)>,
    /// The objective slot (D60).
    pub objectives: objectives::ObjectivesProbe,
    /// The goals held, in the order set (D56, amended 24 November 2026).
    pub goals: Vec<GoalRow>,
    /// The fire's counts by tribe and year (D55).
    pub fire: BTreeMap<(u8, u64), FireYear>,
    /// The seasons' measure by tribe and season from the first (D56, PR 1
    /// ter).
    pub seasons: BTreeMap<(u8, u64), SeasonProbe>,
    /// The review's measure (lot 5b): why each stops gathering and what
    /// it carries by its day's standing, the groups' stability, the
    /// couples at the dawns of conception, the confidence of the named
    /// and of the set aside.
    pub bilan: BilanProbe,
    /// The evening's decisions and the day's groups by tribe and year
    /// (D56).
    pub decisions: BTreeMap<(u8, u64), DecisionYear>,
    /// What the tribe's living knew at each year's end (D55).
    pub knowledge: BTreeMap<(u8, u64), Knowledge>,
    /// The places the tribe's living knew at each year's end, each with
    /// whether some living member saw it itself, in key order, at most
    /// [`KNOWN_PLACES_KEPT`] (23 November 2026, the lab's map: why they
    /// live where they live, year by year).
    pub known_places: BTreeMap<(u8, u64), Vec<(PlaceKey, bool)>>,
    /// The settlements at each year's end, the largest first (24
    /// November 2026).
    pub settlements: BTreeMap<u64, Vec<Settlement>>,
    /// The reach that links homes into one settlement, in tiles.
    pub settlement_reach: u32,
    /// How far the living went, by year (24 November 2026, the brain in
    /// walking time).
    pub reach: BTreeMap<u64, ReachYear>,
    /// Each parting with its couple's dawns before it (24 November 2026).
    pub partings: Vec<Parting>,
    /// Each grown body's home changed between two dawns (24 November
    /// 2026).
    pub home_changes: Vec<HomeChange>,
    /// The fertile couples' dawns, together or apart and why, by age-year
    /// from the first (24 November 2026).
    pub nights_apart: Vec<NightsApart>,
    /// The grown bodies' dawns, at home or away, by age-year from the
    /// first (25 November 2026).
    pub nights_out: Vec<NightsOut>,
    /// The grown bodies' dawns and those away, dawn by dawn (1 December
    /// 2026).
    pub nights_out_by_day: Vec<[u32; 2]>,
    /// The rumours dispelled, in order (D55).
    pub rumours: Vec<Rumour>,
    /// The nights the hearths still hold at the end (D55).
    pub nights: Vec<Night>,
    /// The records of the common memory at the end (D55).
    pub records: Vec<RecordRow>,
    /// Records written and freed over the run (D55).
    pub memory_counts: (u64, u64),
    // --- the hearth's pooling (25 November 2026) ---
    /// The hearths' reserves, the grown going out, the parents against the
    /// others, the children's deaths (D58, [`pooling::HearthProbe`]).
    pub pooling: pooling::HearthProbe,
    // --- end of the hearth's pooling ---
    // --- the food carried home (25 November 2026) ---
    /// The deaths of hunger, the arms full, the grown's intake, hunger
    /// while carrying for the hearth ([`carried::CarryProbe`]).
    pub carried: carried::CarryProbe,
    // --- end of the food carried home ---
    // --- the conceptions (25 November 2026) ---
    /// What barred the fertile women at each conception dawn, the
    /// pregnancies lost, the births ([`conception::ConceptionProbe`]).
    pub conception: conception::ConceptionProbe,
    // --- end of the conceptions ---
    // --- the meetings between tribes (25 November 2026) ---
    /// Bodies of different tribes in sight, read every game hour, and the
    /// nearest by season ([`meetings::MeetingProbe`]).
    pub meetings: meetings::MeetingProbe,
    // --- end of the meetings between tribes ---
    // --- the mental map (4 December 2026) ---
    /// The mental map's landmarks and routes, and the water they answer
    /// ([`carte::CarteProbe`]).
    pub carte: carte::CarteProbe,
    // --- end of the mental map ---
    /// Seconds the run took on the wall.
    pub wall_s: f64,
    /// Seconds the world took to be born.
    pub birth_s: f64,
    /// Chunks whose bearers the helper threads placed ahead of the bodies
    /// (`sim::ahead`): 0 without helpers. Timing, never simulation.
    pub placed_ahead: u64,
    /// Chunks whose bearers were placed in all, by the helpers and by the
    /// simulation thread (the same chunk twice when both placed it at
    /// once). Timing too.
    pub placed: u64,
    /// Chunks of tiles, woods and water the run made itself until its end
    /// (the picture's not counted). Timing, never simulation.
    pub land_made: [u64; 3],
    /// Chunks of tiles, woods and water read from the land kept by the
    /// runs before ([`lands`]). Timing too.
    pub land_kept: [usize; 3],
    /// Chunks of trees and of bearers placed by the run until its end (the
    /// food map's after it not counted). Timing, never simulation.
    pub ground_made: [u64; 2],
    /// Chunks of trees and of bearers read from those the runs before
    /// kept ([`lands::ground_into`]). Timing too.
    pub ground_kept: [usize; 2],
    /// Chunks of land and of trees and bearers the run held before
    /// taking the kept files and found the same as theirs: the check that
    /// lets a file of another build be read (D51 amended 25 November
    /// 2026). Timing too.
    pub land_checked: [usize; 2],
    /// Seconds on the wall the run spent preparing the whole land, then
    /// its trees and plants, on all cores, when no whole file was kept (0
    /// when it read them). Timing too.
    pub land_prepared_s: [f64; 2],
    // --- the scarcity chain (24 November 2026) ---
    /// La chaîne du manque: the need, the walk, the work, why bodies lie
    /// away at dawn, how far the looking days go ([`chain::Chain`]).
    pub chain: chain::Chain,
    // --- end of the scarcity chain ---
}

/// Runs the vivarium with `settings` and reports.
pub fn run(settings: &Settings) -> Result<Report, RunError> {
    let dir = content_dir(settings)?;
    let content = load_content(&dir)?;
    run_with(settings, &content)
}

/// [`run`] with the content already read.
///
/// # Errors
///
/// As [`run`].
pub fn run_with(settings: &Settings, content: &Content) -> Result<Report, RunError> {
    run_watched(settings, content, &mut |_, _| {})
}

/// The vivarium's map ([`Map::vivarium`]), its continent read from the
/// run's cache of continents when it is kept there, and kept there once
/// born ([`continents`]); born at every run without a cache. The same
/// map either way (D28, amended 19 November 2026).
/// A recipe's world is made from its `recipe` ([`Map::on_recipe`]).
fn vivarium_map(settings: &Settings, recipe: Option<&sim::plan::Recipe>) -> Map {
    let map = match (&settings.world, recipe) {
        (WorldKind::Recipe { seed, .. }, Some(recipe)) => {
            Map::on_recipe(recipe, *seed).expect("the recipe's waters checked when it was read")
        }
        _ => vivarium_continent_map(settings),
    };
    // The land of the whole map held (D51 amended 25 November 2026): each
    // chunk made once a run, not again each time the bodies walk back
    // (at richness 1.0 the tiles made again were some 70 % of a run).
    map.widen_land(map.chunks_wide() as usize * map.chunks_high() as usize);
    map
}

/// The name of the run's world in the files of its kept land: a
/// recipe's map by its name, its seed and its recipe's fingerprint
/// (`recette-c-prime-3-<print>`), so a recipe changed makes its land
/// anew ([`lands::generator_of`] reads the prefix).
fn world_name(world: &WorldKind, recipe: Option<&sim::plan::Recipe>) -> String {
    match (world, recipe) {
        (WorldKind::Recipe { name, seed }, Some(recipe)) => {
            format!(
                "{}{name}-{seed}-{:016x}",
                lands::RECIPE_PREFIX,
                recipe.fingerprint()
            )
        }
        _ => world.key(),
    }
}

/// Where the run's land is kept ([`lands`]) and its world's name (`name`,
/// [`world_name`]): `None` without a cache or on a patch.
fn land_cache<'a>(settings: &'a Settings, name: &'a str) -> Option<(&'a Path, &'a str)> {
    let dir = settings.lands.as_deref()?;
    (!matches!(settings.world, WorldKind::Patch { .. })).then_some((dir, name))
}

/// The recipe of a recipe's world (`maps/<name>.ron` in the content's
/// directory), read and checked; `None` for any other world.
///
/// # Errors
///
/// The content's directory not found, the file unreadable, the recipe
/// not holding together, or its map for the seed breaking a law of the
/// waters.
pub fn recipe_of(settings: &Settings) -> Result<Option<sim::plan::Recipe>, RunError> {
    let WorldKind::Recipe { name, .. } = &settings.world else {
        return Ok(None);
    };
    let path = content_dir(settings)?
        .join("maps")
        .join(format!("{name}.ron"));
    let text = std::fs::read_to_string(&path).map_err(|e| RunError::Read(path.clone(), e))?;
    let recipe =
        sim::plan::Recipe::parse(&text).map_err(|why| RunError::Recipe(path.clone(), why))?;
    // The laws of the waters, checked once here: a map breaking one is
    // refused before anything is made of it.
    if let WorldKind::Recipe { seed, .. } = &settings.world {
        recipe
            .region(*seed)
            .map_err(|why| RunError::Recipe(path, why))?;
    }
    Ok(Some(recipe))
}

/// The vivarium's map from its continent, kept or born.
fn vivarium_continent_map(settings: &Settings) -> Map {
    let zone = settings.world.zone().unwrap_or(sim::plan::ZONE_2);
    let Some(dir) = &settings.continents else {
        return Map::vivarium_of(zone);
    };
    let known = continents::read(dir, sim::plan::VIVARIUM_SEED, sim::plan::CONTINENT_SIDE)
        .into_iter()
        .collect();
    let (map, born) = sim::plan::born_within(known, || Map::vivarium_of(zone));
    for continent in &born {
        if let Err(err) = continents::keep(dir, continent) {
            eprintln!(
                "note: the continent could not be kept under {}: {err}",
                dir.display()
            );
        }
    }
    map
}

/// [`run_with`], with `watch` called on the world at every dawn (the
/// day that begins), where the scenario tests check the world's
/// invariants ([`sim::invariants::breaches`]); the product's run passes
/// nothing and pays nothing.
///
/// # Errors
///
/// As [`run_with`].
#[allow(
    clippy::too_many_lines,
    reason = "one straight reading, top to bottom; splitting it would scatter the rule"
)]
pub fn run_watched(
    settings: &Settings,
    content: &Content,
    watch: &mut dyn FnMut(&World, u64),
) -> Result<Report, RunError> {
    let calendar = settings.calendar().map_err(RunError::Calendar)?;
    // Food without limit (lot 3 C, trial 1): hunger a day is 0, the fat
    // reserve is never drawn on, so the births are read apart from the
    // food. The content is otherwise the one given.
    // The control run (D50, `--no-trials`): the content's trials replaced
    // by none, so nobody tries nor copies anything.
    let own_content;
    let content = if settings.fed
        || !settings.trials
        || !settings.fire
        || !settings.decisions
        || !settings.moves
        || !settings.pooling
        || !settings.care
        || !settings.trips
        || !settings.problems
        || settings.old_wakes
        || settings.old_illness
        || !settings.learning
        || !settings.learning_act
        || !settings.search
        || settings.objective_thirst
        || !settings.water_held
        || !settings.thirst_problem
        || !settings.water_trips
        || settings.written_judge
    {
        let mut own = content.clone();
        if !settings.trials {
            // The wills stay as the content draws them (the fire's credit
            // reads them); nobody tries nor copies.
            own.needs.trials = Trials {
                will_innate: own.needs.trials.will_innate.clone(),
                ..Trials::default()
            };
        }
        if !settings.fire {
            own.needs.fire = Fire::default();
        }
        if !settings.decisions {
            own.needs.decisions = Decisions::default();
        }
        if !settings.pooling {
            own.needs.pooling = sim::content::Pooling::default();
        }
        if !settings.care {
            own.needs.pooling.care_days = 0;
        }
        if !settings.problems {
            own.needs.problems = sim::content::Problems::default();
        }
        if settings.old_wakes {
            old_wakes(&mut own.needs);
        }
        if settings.old_illness {
            own.needs.illness = None;
        }
        if !settings.trips {
            own.needs.trips = None;
        }
        if settings.objective_thirst
            && let Some(objective) = own.needs.objective.as_mut()
        {
            objective.thirst = true;
        }
        if !settings.water_held {
            own.needs.hands.water = None;
        }
        if !settings.thirst_problem {
            own.needs.problems.kinds.retain(|k| k.refusal != "thirst");
        }
        if !settings.water_trips {
            own.needs.moving.water_trips = false;
        }
        if settings.written_judge {
            own.needs.problems.judge_on_outcome = false;
        }
        if !settings.learning
            && let Some(learning) = own.needs.learning.take()
        {
            own.needs
                .problems
                .kinds
                .retain(|k| !learning.marks(&k.refusal));
        }
        if !settings.learning_act
            && let Some(learning) = own.needs.learning.as_mut()
        {
            learning.acting = None;
        }
        if !settings.search {
            own.needs.search = None;
        }
        if !settings.moves {
            own.needs.moving = Moving::default();
        }
        own_content = own;
        &own_content
    } else {
        content
    };
    let born = Instant::now();
    let recipe = recipe_of(settings)?;
    let world_key = world_name(&settings.world, recipe.as_ref());
    let land_cache = land_cache(settings, &world_key);
    let mut land_got = lands::Got::default();
    let mut world = match settings.world {
        WorldKind::Vivarium
        | WorldKind::VivariumWide
        | WorldKind::VivariumHuge
        | WorldKind::Recipe { .. } => {
            let map = vivarium_map(settings, recipe.as_ref());
            // The chunks kept, checked and taken before the first is read
            // (the same bytes as made), or the whole land prepared on all
            // cores and kept when no whole file is (D51 amended 25
            // November 2026).
            if let Some((dir, world)) = land_cache {
                land_got = lands::land_into(&map, dir, world, Some(lands::prepare_threads()));
            }
            World::on_valley(calendar, content, map)
        }
        WorldKind::Patch { side } => World::with_valley(calendar, content, side),
    };
    // The vivarium's worlds live (D49): births, couples, illness and old
    // age; the game's never do.
    world.set_life(true);
    // Each run's own dice for its lives: runs on one land fall ill,
    // conceive and die apart (the brain audit of 1 December 2026, B25).
    world.set_life_seed(settings.seed);
    let birth_s = born.elapsed().as_secs_f64();
    let map_side = (world.map().width(), world.map().height());
    let camps = camps(settings, world.map(), recipe.as_ref());
    let mut people: BTreeMap<BodyId, Person> = BTreeMap::new();
    let mut chronicle = Vec::new();
    let mut brains = Brains::new(settings.seed);
    brains.measure_stops();
    // Each weighing of a move traced (25 December 2026): a measure.
    brains.trace_moves();
    brains.trace_company();
    brains.trace_corners();
    // Each thought told, for the counters of the thought's moments (lot P0
    // of the thought), with the objectives' probe.
    if content.needs.objective.is_some() {
        brains.count_thoughts(settings.shadow);
    }
    if settings.pesee {
        brains.weigh_open();
    }
    let mut pesee_probe = pesee::PeseeProbe::default();
    // The ground's caches (trees, rocks, bearers) widened from four views
    // to the world's chunks (D51 amended): over a long run the bodies see
    // more land than four views, and at the cap the caches thrashed from
    // day 59 on, each chunk's bearers placing nine chunks' trees again.
    let map = world.map();
    world.shared_ground().widen(ground_chunks(map));
    // The trees and bearers kept by the runs before on this world with
    // this content, taken before the first tick (the same as placed, D51
    // amended 25 November 2026).
    let placing = sim::ahead::Placing::of(&world);
    let ground_got = land_cache.map_or_else(lands::Got::default, |(dir, name)| {
        lands::ground_into(
            &placing,
            &world.shared_ground(),
            dir,
            name,
            Some(lands::prepare_threads()),
        )
    });
    // The helpers placing bearers ahead (D51 amended), told where the
    // bodies are every few ticks; `None` with `--helpers 0`.
    let placer = sim::ahead::Placer::spawn(&world, usize::try_from(settings.helpers).unwrap_or(1));
    // Who is born at each camp: (its id, its tribe, grown or not).
    let mut departure: Vec<(BodyId, u8, bool)> = Vec::new();
    // The pyramid start's bands (the life lot, 25 November 2026): each
    // tribe's plan, and the id each member was born as.
    let mut bands: Vec<(Vec<pyramid::Member>, Vec<Option<BodyId>>)> = Vec::new();
    for (tribe, &camp) in camps.iter().enumerate() {
        let tribe = u8::try_from(tribe).expect("two tribes at most");
        let per_year = u64::from(calendar.days_per_age_year());
        // Who is born at the camp: (age in days, sex, infant, the band's
        // member with the pyramid start).
        let mut born: Vec<(u64, Sex, bool, Option<usize>)> = Vec::new();
        let band = match settings.start {
            Start::Pyramid => pyramid::plan(
                settings.people,
                settings.seed,
                tribe,
                content,
                calendar.days_per_age_year(),
            ),
            Start::Founders => Vec::new(),
        };
        if settings.start == Start::Pyramid {
            // The band (the life lot): the grown and the children, then
            // the infants, each in its mother's arms.
            let (infants, others): (Vec<usize>, Vec<usize>) =
                (0..band.len()).partition(|&k| band[k].infant(content));
            for k in others.into_iter().chain(infants) {
                let m = &band[k];
                born.push((
                    u64::from(m.age_tenths) * per_year / 10,
                    m.sex,
                    m.infant(content),
                    Some(k),
                ));
            }
        } else {
            // The founders (lot 3 B): grown women and men in turn, from
            // `adult_years` (18 to 40 by default); children; infants, each
            // on a woman. Ages in age-years (D09, amended 24 November 2026).
            let (lo, hi) = settings.adult_years;
            for k in 0..settings.people {
                let years = u64::from(lo)
                    + u64::from(k) * u64::from(hi.saturating_sub(lo))
                        / u64::from(settings.people.max(1));
                let sex = if k % 2 == 0 { Sex::Female } else { Sex::Male };
                // Spread by fiftieths of an age-year (7 days when the
                // age-year was the 50-day year): never a whole age-year more.
                born.push((
                    years * per_year + u64::from(k) * 7 * per_year / 50,
                    sex,
                    false,
                    None,
                ));
            }
            for k in 0..settings.children {
                let years =
                    3 + u64::from(k) * 8 / u64::from(settings.children.saturating_sub(1).max(1));
                let sex = if k % 2 == 0 { Sex::Male } else { Sex::Female };
                born.push((
                    years * per_year + u64::from(k) * 5 * per_year / 50,
                    sex,
                    false,
                    None,
                ));
            }
            for k in 0..settings.infants {
                let sex = if k % 2 == 0 { Sex::Female } else { Sex::Male };
                born.push((per_year / 2, sex, true, None));
            }
        }
        let mut ids: Vec<Option<BodyId>> = vec![None; band.len()];
        let mut women: Vec<BodyId> = Vec::new();
        let mut knowers = settings.hands_known;
        for (age_days, sex, infant, member) in born {
            // A band's infant is born in its mother's arms, or not at all.
            let mother = member
                .filter(|_| infant)
                .map(|k| band[k].mother.and_then(|w| ids[w]));
            if mother == Some(None) {
                continue;
            }
            let Some(id) = world.spawn_near(camp) else {
                continue;
            };
            world.set_birth(id, age_days, sex);
            // A founder's name and its parents', from the world (D72).
            world.name_founder(id, u32::from(tribe), content);
            people.entry(id).or_default().name = spelled(&world, content, id);
            if let Some(k) = member {
                ids[k] = Some(id);
            }
            let mut carrier = None;
            if infant {
                let nurse = match mother.flatten() {
                    Some(nurse) => nurse,
                    None if women.is_empty() => continue,
                    None => women.remove(0),
                };
                world.carry(nurse, id);
                // Founded with an infant at her breast: she nurses (O21).
                world.nursing(nurse);
                carrier = Some(nurse);
            } else if sex == Sex::Female && age_days >= 18 * per_year {
                women.push(id);
            }
            if settings.brain {
                // A founder who walks lived in this land before the world
                // began and remembers waters it drank at (O66); a founding
                // infant, carried, knows nothing yet: like a newborn, its
                // home is its nurse's and it learns by looking and being
                // told (no telepathy, amended 1 December 2026).
                match carrier {
                    Some(nurse) => brains.adopt_born(&world, content, id, nurse),
                    None => brains.adopt_at(&world, content, id, camp),
                }
                // A founder's starting memory (D60, second step; O66):
                // the waters it drank at before the world began, by its
                // own walk, no age written. Nothing without the new way
                // of thirst.
                if !infant {
                    brains.start_memory(&world, content, id);
                }
                // The starting memory's beliefs (1 December 2026): the
                // content's `learning.starting`, each from its own age.
                if !infant {
                    brains.start_beliefs(&world, content, id);
                    // The founders know a branch laid on embers gives
                    // flames again (block 2, lot L3).
                    brains.teach_fire(&world, content, id);
                    // What their people taught them of the hollow (the
                    // start kit, 20 December 2026).
                    brains.teach_container(&world, content, id);
                    // And of carrying food home (the store found, 21
                    // December 2026).
                    brains.teach_carry(&world, content, id);
                }
                if knowers > 0 && !infant && age_days >= 18 * per_year {
                    knowers -= 1;
                    brains.teach_hands(id, sim::brain::container_deeds(content));
                }
            }
            let at = world.body(id).map_or(camp, sim::Body::pos);
            let who = describe(sex, age_days * 1000 / per_year.max(1));
            let what = match carrier {
                Some(nurse) => format!(
                    "{} of tribe {}, {who}, is born at ({}, {}), carried by {}",
                    name(&people, id),
                    tribe_name(tribe),
                    at.x,
                    at.y,
                    name(&people, nurse)
                ),
                None => format!(
                    "{} of tribe {}, {who}, is born at ({}, {}), by its camp",
                    name(&people, id),
                    tribe_name(tribe),
                    at.x,
                    at.y
                ),
            };
            let entry = Entry {
                tick: 0,
                day: 1,
                what,
            };
            chronicle.push(entry.clone());
            let person = people.entry(id).or_default();
            person.tribe = tribe;
            person.born_at = Some(at);
            person.sex = Some(sex);
            person.born_day = world.body(id).map_or(0, sim::Body::born_day);
            person.carrier = carrier;
            person.entries.push(entry);
            departure.push((id, tribe, !infant && age_days >= 16 * per_year));
        }
        bands.push((band, ids));
    }
    // The departure paired. The founders (lot 3 C): the grown are coupled
    // at once by the sim's own rule (the nearest of the other sex, kin
    // barred), then each child and infant is given a mother and a father
    // among its camp's couples, the infant's nurse being its mother. The
    // band (the life lot): its planned couples are wed, each child given
    // its planned mother and the man planned with her.
    //
    // The pairs of the start, the woman first, as data: what the start
    // kit is fed by (the kit fire, the fathers, the women with child, the
    // nights lain before), never the world's marriage label (D49, amended
    // 30 December 2026). The band's are its plan's; the founders have no
    // plan, theirs are the pairs the departure's rule made.
    let mut events = Vec::new();
    let mut pairs: Vec<(BodyId, BodyId)> = Vec::new();
    match settings.start {
        Start::Founders => {
            world.couple_all(content, &mut events);
            for event in &events {
                if let Event::Coupled { a, b } = *event {
                    let woman = world.body(a).is_some_and(|x| x.sex() == Sex::Female);
                    pairs.push(if woman { (a, b) } else { (b, a) });
                }
            }
        }
        Start::Pyramid => {
            for (band, ids) in &bands {
                for (w, m) in band.iter().enumerate() {
                    if m.sex == Sex::Female
                        && let Some(a) = ids[w]
                        && let Some(b) = m.spouse.and_then(|s| ids[s])
                    {
                        pairs.push((a, b));
                        world.wed_at_start(a, b, &mut events);
                    }
                }
            }
        }
    }
    // Whom the start paired `id` with.
    let paired = |id: BodyId| {
        pairs.iter().find_map(|&(w, m)| {
            if w == id {
                Some(m)
            } else if m == id {
                Some(w)
            } else {
                None
            }
        })
    };
    for &(a, b) in &pairs {
        // Each pair of the founders, its fire in its kit, lit the first
        // evening where the first of the two lies down (block 2, lot L3).
        world.give_kit_fire((a, b), content);
        brains.kit_fire_known(&world, a);
        brains.kit_fire_known(&world, b);
    }
    for &(a, b) in &pairs {
        people.entry(a).or_default().partners.push((1, b));
        people.entry(b).or_default().partners.push((1, a));
    }
    for event in &events {
        if let Event::Coupled { a, b } = event {
            let entry = Entry {
                tick: 0,
                day: 1,
                what: format!(
                    "{} and {} become spouses",
                    name(&people, *a),
                    name(&people, *b)
                ),
            };
            chronicle.push(entry.clone());
            for (who, other) in [(*a, *b), (*b, *a)] {
                let person = people.entry(who).or_default();
                person.couplings.push((1, other));
                person.entries.push(entry.clone());
            }
        }
    }
    let mut parents: Vec<(BodyId, BodyId, Option<BodyId>)> = Vec::new();
    if settings.start == Start::Founders {
        for tribe in 0..camps.len() {
            let tribe = u8::try_from(tribe).expect("two tribes at most");
            let couples: Vec<(BodyId, BodyId)> = departure
                .iter()
                .filter(|&&(_, t, grown)| t == tribe && grown)
                .filter_map(|&(id, ..)| {
                    let body = world.body(id)?;
                    if body.sex() == Sex::Female {
                        Some((id, paired(id)?))
                    } else {
                        None
                    }
                })
                .collect();
            let young: Vec<BodyId> = departure
                .iter()
                .filter(|&&(_, t, grown)| t == tribe && !grown)
                .map(|&(id, ..)| id)
                .collect();
            for (k, id) in young.into_iter().enumerate() {
                let found = match world.body(id).and_then(sim::Body::carried_by) {
                    Some(nurse) => Some((nurse, paired(nurse))),
                    None if couples.is_empty() => None,
                    None => couples
                        .get(k % couples.len())
                        .map(|&(mother, father)| (mother, Some(father))),
                };
                if let Some((mother, father)) = found {
                    parents.push((id, mother, father));
                }
            }
        }
    } else {
        for (band, ids) in &bands {
            for (c, m) in band.iter().enumerate() {
                if let Some(id) = ids[c]
                    && let Some(mother) = m.mother.and_then(|w| ids[w])
                {
                    parents.push((id, mother, paired(mother)));
                }
            }
        }
    }
    for (id, mother, father) in parents {
        world.set_parents(id, Some(mother), father);
        let entry = Entry {
            tick: 0,
            day: 1,
            what: match father {
                Some(father) => format!(
                    "{} is the child of {} and {}",
                    name(&people, id),
                    name(&people, mother),
                    name(&people, father)
                ),
                None => format!(
                    "{} is the child of {}",
                    name(&people, id),
                    name(&people, mother)
                ),
            },
        };
        chronicle.push(entry.clone());
        let person = people.entry(id).or_default();
        person.mother = Some(mother);
        person.father = father;
        person.entries.push(entry);
        for parent in std::iter::once(mother).chain(father) {
            people.entry(parent).or_default().children.push(id);
        }
    }
    // The founders raised by their mothers, now that they are known (D69,
    // step 3, amended 8 December 2026: before, the link came after the
    // adoption and the world's start never applied).
    if settings.brain {
        brains.founders_raised(&world, content, &pairs);
    }
    // The band's reserves, unequal (full when fed: the reserve is never
    // drawn on then), and its women with child (the life lot).
    for (band, ids) in &bands {
        for (k, m) in band.iter().enumerate() {
            let Some(id) = ids[k] else { continue };
            if !settings.fed {
                world.set_reserve_percent(id, m.reserve_percent, content);
            }
            if let Some(days) = m.with_child_days
                && let Some(father) = paired(id)
                && world.set_pregnant(id, world.today() - i64::from(days), father)
            {
                let entry = Entry {
                    tick: 0,
                    day: 1,
                    what: format!(
                        "{} is with child by {}, {days} days into it",
                        name(&people, id),
                        name(&people, father)
                    ),
                };
                chronicle.push(entry.clone());
                people.entry(id).or_default().entries.push(entry);
            }
        }
    }
    let tribes = camps.len();
    let per_year = calendar.ticks_per_day() * u64::from(calendar.days_per_cycle());
    let mut food: BTreeMap<(u8, u64), Balance> = BTreeMap::new();
    // The food lying, in the stock of whom laid it (N1, 10 December 2026:
    // counted from the named events).
    let mut lying = books::Lying::default();
    // Meals of the food a burn left (piece 3 of fire): who, the journée,
    // the grams.
    let mut burn_meals: Vec<(BodyId, u64, u32)> = Vec::new();
    // What a work still going at a year's end had picked, counted then as
    // gathered in that year (1 December 2026: with the night by the dark,
    // a body may be picking when the year or the run ends).
    let mut picked_ahead: BTreeMap<BodyId, u32> = BTreeMap::new();
    let mut trials: Vec<TrialEvent> = Vec::new();
    let mut ways_in_use: BTreeMap<(u8, u64), WaysInUse> = BTreeMap::new();
    let mut presence: BTreeMap<(u8, u64), Presence> = BTreeMap::new();
    // The land's food (25 November 2026): each tribe's camp at each noon.
    let mut land_camps: Vec<(u64, Vec<Option<Pos>>)> = Vec::new();
    // And what each tribe picked, by material and season of the run.
    let mut land_picks: BTreeMap<(u64, u8, String), u64> = BTreeMap::new();
    let mut positions: Vec<(u64, Vec<(BodyId, Pos)>)> = Vec::new();
    let mut home_moves: Vec<HomeMove> = Vec::new();
    let mut move_calls: Vec<MoveCall> = Vec::new();
    let mut move_reads = moved::MoveReads::default();
    let mut moving = MovingProbe::default();
    let mut hands = hands::HandsProbe::default();
    let mut problems_probe = problems::ProblemsProbe::new(content);
    let mut illness_probe = illness::IllnessProbe::new(content);
    let mut learning_probe = learning::LearningProbe::new(content);
    let mut search_probe = search::SearchProbe::new(content);
    let mut objectives_probe = objectives::ObjectivesProbe::new(content);
    let mut water_probe = water::WaterProbe::new(content);
    water_probe.founders(&world, &brains);
    let mut fatigue_probe = fatigue::FatigueProbe::default();
    let mut place_probe = place::PlaceProbe::default();
    let mut nights_probe = nights::NightsProbe::default();
    let mut walks_probe = walks::WalksProbe::new(&world, content);
    world.note_plans();
    let mut gathering_probe = gathering::GatheringProbe::new(&world);
    let mut gather_ends = gather_ends::GatherEnds::new(&world, content);
    walks_probe.start(&world, content);
    let mut children_probe = children::ChildrenProbe::default();
    let mut fire_probe = fire::FirePresence::default();
    let mut lack_probe = lack::LackProbe::default();
    let mut belong_probe = belong::BelongProbe::default();
    let mut camps_probe = camps::Camps::default();
    let days_per_age_year = u64::from(calendar.days_per_age_year().max(1));
    let ticks_per_age_year = calendar.ticks_per_day() * days_per_age_year;
    let mut goals: Vec<GoalRow> = Vec::new();
    let mut tally = FireTally {
        ticks_per_season: (calendar.ticks_per_day() * u64::from(calendar.days_per_cycle()) / 4)
            .max(1),
        ticks_per_day: calendar.ticks_per_day(),
        ..FireTally::default()
    };
    let place_tiles = i32::try_from(content.needs.thought.place_tiles).unwrap_or(16);
    let mut knowledge: BTreeMap<(u8, u64), Knowledge> = BTreeMap::new();
    let mut known_places: BTreeMap<(u8, u64), Vec<(PlaceKey, bool)>> = BTreeMap::new();
    let mut settlements: BTreeMap<u64, Vec<Settlement>> = BTreeMap::new();
    // --- the hearth's pooling (25 November 2026) ---
    let mut pooling = pooling::HearthProbe::new(content);
    let start_day = world.today();
    // --- end of the hearth's pooling ---
    // --- the food carried home (25 November 2026) ---
    let mut carried = carried::CarryProbe::new(content, calendar.ticks_per_day());
    // --- end of the food carried home ---
    // --- the conceptions (25 November 2026) ---
    let mut conception = conception::ConceptionProbe::new(content);
    // --- end of the conceptions ---
    // --- the meetings between tribes (25 November 2026) ---
    let mut meetings = meetings::MeetingProbe::new(calendar.ticks_per_day());
    // --- end of the meetings between tribes ---
    // --- the mental map (4 December 2026) ---
    let mut carte = carte::CarteProbe::default();
    // --- end of the mental map ---
    let mut why = WhyProbe::default();
    // --- the scarcity chain (24 November 2026) ---
    let mut chain = chain::Chain::new(calendar.ticks_per_day());
    // --- end of the scarcity chain ---
    let mut reach: BTreeMap<u64, ReachYear> = BTreeMap::new();
    let mut forgot_seen: BTreeMap<BodyId, (u64, u64)> = BTreeMap::new();
    // The homes under trial, (before, after), to tell where a given-up
    // home goes back to.
    let first = held(&world, content, &people, &lying);
    for (tribe, &j) in first.iter().enumerate().take(tribes) {
        food.entry((u8::try_from(tribe).expect("two"), 1))
            .or_default()
            .start_j = j;
    }
    let tribe_of =
        |people: &BTreeMap<BodyId, Person>, body: BodyId| people.get(&body).map_or(0, |p| p.tribe);
    let mut hearth_log = HearthLog::default();
    let hearth_keep = usize::try_from(content.needs.fire.hearth_nights(calendar.days_per_cycle()))
        .unwrap_or(usize::MAX);
    let started = Instant::now();
    // A sample 24 times a day: the day is 7,200 game seconds, so a
    // "hour" of the curves is a twenty-fourth of it, 300 game seconds.
    let ticks_per_sample = (calendar.ticks_per_day() / 24).max(1);
    // A scene of the theatre (D74): the run stops at its end.
    let scene_hours = settings
        .scene
        .as_ref()
        .map(|s| theatre::Hours::of(content, &calendar, s.at.0));
    let scene_tick = settings
        .scene
        .as_ref()
        .zip(scene_hours)
        .map(|(s, hours)| s.tick(hours));
    let ticks = settings.scene.as_ref().zip(scene_hours).map_or(
        u64::from(settings.days) * calendar.ticks_per_day(),
        |(s, hours)| s.tick(hours) + s.turns(hours),
    );
    let mut samples = vec![sample(&world, content, &mut people)];
    // The helpers set off from the camps before the first tick.
    if let Some(placer) = &placer {
        placer.follow(&world, content);
    }
    let ticks_per_day = calendar.ticks_per_day();
    // Every line of a person's page kept, or only those its page shows.
    let every_line = settings.days <= FULL_LINES_DAYS;
    let mut journal = journal::Journal::open(settings.journal.as_deref())?;
    // The campements told the world once they are first known (5 December
    // 2026): the beasts' camps from the first night, not from the first
    // dawn's eve.
    let mut turn = turn::Turn::new(settings, ticks_per_day, camps[0]);
    let mut stage: Option<theatre::Stage> = None;
    let mut reached_s = 0.0;
    let mut cost = cost::CostProbe::default();
    // What grows (7 December 2026): counted at the start, at each cycle's
    // end and at the end.
    let days_per_cycle = u64::from(calendar.days_per_cycle());
    let mut inventory = inventory::InventoryProbe::default();
    let mut wood_probe = wood::WoodProbe::default();
    inventory.take((&world, &brains), "start", (0, 0, days_per_cycle));
    // The well, lot 1 (9 December 2026): counted at each season's end.
    let mut well_probe = well::WellProbe::new(settings.count_well);
    // The grid of sectors (D75, lot 1): measured at each season's end.
    let mut sectors_probe = sectors::SectorsProbe::default();
    // The memory of tracts (D77, lot 2): read at each season's end.
    let mut tracts_probe = tracts::TractsProbe::default();
    let mut heap_probe = heap::HeapProbe::default();
    // Trust, lot 0 (9 December 2026): read at each season's end.
    let mut trust_probe = trust::TrustProbe::new(settings.count_trust);
    let mut circles = Vec::new();
    let ticks_per_season = ticks_per_day * (days_per_cycle / 4).max(1);
    // The brain's look at food and the person-journées at the last year's
    // line: that year's share, told on the next (lesson 2 bis, 7 December
    // 2026: the look's cost must stay flat as the camps grow).
    let mut year_food = (0_u64, 0_u64);
    let looping = Instant::now();
    for _ in 0..ticks {
        if world.tick().0.is_multiple_of(ticks_per_day) {
            cost.day(&world);
        }
        events.clear();
        // The turn's glue, shared with a scene's fork ([`turn::Turn`]): a
        // couple undone, the homes and camps told before each dawn.
        turn.open(&mut world, &mut brains, &mut events);
        // --- the conceptions (25 November 2026) ---
        conception.before(&world, content);
        // --- end of the conceptions ---
        // Lightning placed by hand (`--strike`).
        turn.strike(&mut world, &brains, content);
        let stepped = Instant::now();
        turn.step(&mut world, content, &mut events);
        cost.step_ns += elapsed_ns(stepped);
        // --- the conceptions (25 November 2026) ---
        conception.after((&world, content), &nights_probe.observed, &events);
        // --- end of the conceptions ---
        let tick = world.tick().0;
        // The fires alive at each dawn (block 2, lot L4): the tiles where
        // a thing lying burns.
        if world.time().is_day_start() {
            tally
                .hearth
                .dawns
                .push((world.time().day, world.fires_lying()));
        }
        if let Some(placer) = &placer
            && tick.is_multiple_of(FOLLOW_EVERY_TICKS)
        {
            placer.follow(&world, content);
        }
        let day = world.time().day;
        // The year whose ticks are elapsing, as the calendar counts (from
        // 1): the tick that starts a year still closes the one before.
        let year = (tick - 1) / per_year + 1;
        // The food lying and what passes between the stocks (N1).
        let flows = lying.tick(&events, (&world, content), |b| tribe_of(&people, b));
        for flow in flows {
            let (books::Flow::Given(t, _) | books::Flow::Taken(t, _) | books::Flow::Spoiled(t, _)) =
                flow;
            let balance = food.entry((t, year)).or_default();
            match flow {
                books::Flow::Given(_, j) => balance.given_j += j,
                books::Flow::Taken(_, j) => balance.taken_j += j,
                books::Flow::Spoiled(_, j) => balance.spoiled_j += j,
            }
        }
        // --- the hearth's pooling (25 November 2026) ---
        pooling.tick((&world, &brains, content), &events, day);
        problems_probe.tick(&world);
        illness_probe.tick((&world, content), &events);
        water_probe.tick((&world, &brains, content), &events);
        fatigue_probe.tick((&world, &brains, content), &events);
        place_probe.tick(&world, &nights_probe.observed, &events);
        walks_probe.events(&world, content, &events);
        gathering_probe.tick((&world, &brains, content), &events);
        gather_ends.events((&world, &brains, content), &events);
        children_probe.tick((&world, &brains, content), &events);
        fire_probe.tick(&world, &events);
        // --- end of the hearth's pooling ---
        // --- the food carried home (25 November 2026) ---
        carried.tick((&world, &brains, content), &events, &people);
        // --- end of the food carried home ---
        // --- the meetings between tribes (25 November 2026) ---
        meetings.tick(&world, content, &people);
        // --- end of the meetings between tribes ---
        if tick.is_multiple_of(per_year) {
            // One plain line a year on stderr, so nobody waits blind on a
            // long run.
            let food_now = (brains.cost().nanos.look_food, cost.person_days_all());
            // In microseconds a person-journée, told in milliseconds.
            let micros = (food_now.0 - year_food.0) / (food_now.1 - year_food.1).max(1) / 1000;
            let food_ms = format!("{}.{:02}", micros / 1000, micros % 1000 / 10);
            year_food = food_now;
            eprintln!(
                "year {year}: {} alive, {} dead so far, {:.0} s, {} chunks placed ahead, {} chunks of land made, look at food {food_ms} ms a person-journée",
                world.bodies().len(),
                people.values().filter(|p| p.death.is_some()).count(),
                started.elapsed().as_secs_f64(),
                placer.as_ref().map_or(0, sim::ahead::Placer::placed),
                world.map().land_made()[0]
            );
            inventory.take(
                (&world, &brains),
                "cycle",
                (year, tick / ticks_per_day, days_per_cycle),
            );
        }
        if tick.is_multiple_of(ticks_per_season) {
            let alive = u64::try_from(world.bodies().len()).unwrap_or(u64::MAX);
            let season = u32::try_from(tick / ticks_per_season).unwrap_or(u32::MAX);
            well_probe.season_ended((&world, &brains), (tick / ticks_per_day, alive), season);
            trust_probe.season_ended((&world, &brains, content), tick / ticks_per_day);
            circles.push((tick / ticks_per_day, brains.circles_held(&world, content)));
            nights_probe
                .lived
                .season_ended(tick / ticks_per_day, brains.standings_held(&world, content));
            nights_probe.lived.pages(
                tick / ticks_per_day,
                brains.pages_held(content),
                brains.pages_tally(),
            );
            wood_probe.take((&world, &brains), tick / ticks_per_day);
            sectors_probe.season_ended(&world, tick / ticks_per_day);
            tracts_probe.season_ended((&world, &brains, content), tick / ticks_per_day, |b| {
                tribe_of(&people, b)
            });
            heap_probe.season_ended((&world, &brains, content), tick / ticks_per_day, &people);
        }
        // The age-year whose ticks are elapsing, from 1 (D57's measures).
        let age_year = (tick - 1) / ticks_per_age_year + 1;
        for event in &events {
            hands.event((&world, content), &people, event, (day, age_year));
            if matches!(event, Event::NightFell { .. }) {
                hands.nightfall((&world, content), &brains, &people, age_year);
            }
            // The act for two, asked and ended (the appreciation's lot
            // 4a, `sim::desire`): counted, shown nowhere. `wed` reads the
            // world's register, to compare (to delete at lot 9's step 6).
            let wed = |a: &BodyId, b: &BodyId| {
                let spouse =
                    |x: &BodyId, y: &BodyId| world.body(*x).and_then(sim::Body::spouse) == Some(*y);
                u64::from(spouse(a, b) || spouse(b, a))
            };
            match event {
                Event::EmbraceAsked { body, of } => {
                    let felt = world
                        .body(*body)
                        .map_or(0, |b| world.desire_permille(content, b));
                    nights_probe.lived.asked([
                        tick,
                        u64::from(body.0),
                        u64::from(of.0),
                        wed(body, of),
                        u64::from(felt),
                    ]);
                }
                Event::Embraced {
                    body, with, calmed, ..
                } => nights_probe.lived.embraced([
                    tick,
                    u64::from(body.0),
                    u64::from(with.0),
                    wed(body, with),
                    u64::from(calmed.0),
                    u64::from(calmed.1),
                    u64::from(world.is_night(content)),
                ]),
                _ => {}
            }
            match event {
                Event::WorkStopped {
                    body,
                    gives,
                    grams,
                    why,
                } => {
                    let energy = kj(content, gives, *grams);
                    let tribe = tribe_of(&people, *body);
                    *land_picks
                        .entry((
                            (day - 1) * 4 / u64::from(calendar.days_per_cycle().max(1)),
                            tribe,
                            gives.clone(),
                        ))
                        .or_insert(0) += u64::from(*grams);
                    let ahead = picked_ahead.remove(body).unwrap_or(0);
                    food.entry((tribe, year)).or_default().gathered(
                        content,
                        gives,
                        grams.saturating_sub(ahead),
                    );
                    if let (Some(b), Some(mind)) = (world.body(*body), brains.mind(*body)) {
                        let (at, home) = (b.pos(), mind.home());
                        // --- the mental map (4 December 2026) ---
                        carte.gathered(world.map(), (home, at), energy);
                        // --- end of the mental map ---
                        let (dx, dy) = (i64::from(at.x - home.x), i64::from(at.y - home.y));
                        let tiles = (dx * dx + dy * dy).unsigned_abs().isqrt();
                        let r = reach.entry(year).or_default();
                        r.gather_mm.push(mind.walk_milliminutes(tiles));
                        r.gather_tiles.push(tiles);
                    }
                    let person = people.entry(*body).or_default();
                    person.gathered_j += joules(content, gives, *grams);
                    person.note(
                        Entry {
                            tick,
                            day,
                            what: format!(
                                "gathers {grams} g of {gives} ({energy} kJ), stops: {why:?}"
                            ),
                        },
                        every_line,
                    );
                }
                Event::Spoiled {
                    material,
                    grams,
                    holder: Some(body),
                    ..
                } => {
                    let energy = kj(content, material, *grams);
                    let tribe = tribe_of(&people, *body);
                    food.entry((tribe, year))
                        .or_default()
                        .spoiled(content, material, *grams);
                    people.entry(*body).or_default().note(
                        Entry {
                            tick,
                            day,
                            what: format!("{grams} g of {material} it carried spoil ({energy} kJ)"),
                        },
                        every_line,
                    );
                }
                Event::NightFell { .. } => {
                    // Each grown body's nightfall, hungry or not (the
                    // utility of the moves, 24 November 2026).
                    for b in world.bodies() {
                        if world.age_milli(b) < 16_000 || b.condition().vitality.points() == 0 {
                            continue;
                        }
                        moving.alive.entry(b.id()).or_default().insert(day);
                        if brains.feels_hungry(&world, content, b) {
                            moving.hungry.entry(b.id()).or_default().insert(day);
                        }
                    }
                }
                Event::DayStarted { day } => {
                    chronicle.push(Entry {
                        tick,
                        day: *day,
                        what: format!("day {day} begins"),
                    });
                    watch(&world, *day);
                    couples_at_dawn(&world, content, &nights_probe.observed, &mut tally.bilan);
                    why.dawn(
                        (&world, &brains, content),
                        (&people, &chain, &nights_probe),
                        *day,
                    );
                    let threshold = u64::from(content.needs.moving.push_permille);
                    for b in world.bodies() {
                        if world.age_milli(b) < 16_000 {
                            continue;
                        }
                        if let Some(mind) = brains.mind(b.id()) {
                            let r = reach.entry(year).or_default();
                            let (kept, farthest) = mind.notebook(content);
                            r.places.push(u64::try_from(kept).unwrap_or(u64::MAX));
                            r.farthest_tiles.push(farthest);
                            r.farthest_mm.push(mind.walk_milliminutes(farthest));
                            let (n, tiles) = mind.forgotten();
                            let seen = forgot_seen.insert(b.id(), (n, tiles)).unwrap_or((0, 0));
                            r.forgotten += n.saturating_sub(seen.0);
                            r.forgotten_tiles += tiles.saturating_sub(seen.1);
                            let e = moving
                                .pushed
                                .entry((tribe_of(&people, b.id()), year))
                                .or_default();
                            e.0 += 1;
                            e.1 += u32::from(mind.push() >= threshold);
                            let (gathered, tiles) = mind.day_felt();
                            moving.days.push([
                                day.saturating_sub(1),
                                u64::from(b.id().0),
                                gathered,
                                tiles,
                                mind.push(),
                            ]);
                            if let Some(tiles) = mind.drank_from_home() {
                                moving
                                    .drink
                                    .entry(b.id())
                                    .or_default()
                                    .insert(day.saturating_sub(1), tiles);
                            }
                        }
                    }
                }
                Event::SeasonStarted { year, season } => chronicle.push(Entry {
                    tick,
                    day,
                    what: format!("{season:?} of year {year} begins"),
                }),
                Event::BodyDied {
                    body, cause, at, ..
                } => {
                    let what = format!(
                        "{} dies {} at ({}, {})",
                        name(&people, *body),
                        cause_words(*cause),
                        at.x,
                        at.y
                    );
                    let entry = Entry { tick, day, what };
                    chronicle.push(entry.clone());
                    // A death at work stops it without a `WorkStopped`: what
                    // it had picked lies on the ground as the dead's, so it
                    // is counted gathered now, or the books would end with
                    // food that never came in (N1, 10 December 2026).
                    if let Some((gives, grams)) =
                        picked_by_the_dead(&world, *body, &mut picked_ahead)
                    {
                        food.entry((tribe_of(&people, *body), year))
                            .or_default()
                            .gathered(content, &gives, grams);
                    }
                    let person = people.entry(*body).or_default();
                    person.death = Some((tick, *cause, *at));
                    person.entries.push(entry);
                    // A death of illness, old age or childbirth (D49) comes
                    // with no warning: its mind, still here until the brain's
                    // turn, is read now, or its page would say 0.
                    if let Some(mind) = brains.mind(*body) {
                        person.thoughts = mind.thoughts();
                        person.will = Some(mind.will());
                        person.ways = Some(*mind.ways());
                        person.stock_kj = mind.stores().wanted();
                    }
                }
                Event::BodyAte {
                    body,
                    item,
                    material,
                    grams,
                    energy_kj,
                    ..
                } => {
                    let tribe = tribe_of(&people, *body);
                    let balance = food.entry((tribe, year)).or_default();
                    balance.eaten(content, material, *grams);
                    if world.fire_log().left_food.contains_key(item) {
                        burn_meals.push((*body, day, *grams));
                    }
                    let person = people.entry(*body).or_default();
                    person.meals.0 += 1;
                    person.meals.1 += grams;
                    *person.eaten_by_day.entry(day).or_default() += u64::from(*energy_kj);
                    if let Some(c) = world.body(*body).map(sim::Body::condition) {
                        person.meals_full.0 += u32::from(c.sated());
                        person.meals_full.1 +=
                            u32::from(c.stomach_room_g(&content.needs) == Some(0));
                    }
                    person.note(
                        Entry {
                            tick,
                            day,
                            what: format!("eats {grams} g of {material} ({energy_kj} kJ)"),
                        },
                        every_line,
                    );
                }
                Event::BodyDrank { body, at } => {
                    let person = people.entry(*body).or_default();
                    person.drinks += 1;
                    person.note(
                        Entry {
                            tick,
                            day,
                            what: format!("drinks at ({}, {})", at.x, at.y),
                        },
                        every_line,
                    );
                }
                // The registry of kinship (lot 3 C, D49): a birth opens a
                // page in its mother's tribe, carried by her, with a mind
                // for the day it is weaned; the parents gain a child.
                Event::BodyBorn {
                    body,
                    mother,
                    father,
                    at,
                } => {
                    let tribe = tribe_of(&people, *mother);
                    let sex = world.body(*body).map_or(Sex::Female, sim::Body::sex);
                    // Named by its parents (D72).
                    people.entry(*body).or_default().name = spelled(&world, content, *body);
                    let entry = Entry {
                        tick,
                        day,
                        what: format!(
                            "{}, {}, is born to {} and {} at ({}, {})",
                            name(&people, *body),
                            if sex == Sex::Male { "a boy" } else { "a girl" },
                            name(&people, *mother),
                            name(&people, *father),
                            at.x,
                            at.y
                        ),
                    };
                    chronicle.push(entry.clone());
                    nights_probe.observed.born(*mother, *father);
                    turn.born(&world, &mut brains, content, event);
                    let child = people.entry(*body).or_default();
                    child.tribe = tribe;
                    child.born_at = Some(*at);
                    child.sex = Some(sex);
                    child.born_day = world.body(*body).map_or(0, sim::Body::born_day);
                    child.born_in_run = true;
                    child.mother = Some(*mother);
                    child.father = Some(*father);
                    child.carrier = Some(*mother);
                    child.entries.push(entry.clone());
                    for parent in [*mother, *father] {
                        let person = people.entry(parent).or_default();
                        person.children.push(*body);
                        person.entries.push(entry.clone());
                    }
                }
                Event::PregnancyLost { mother, at } => {
                    let entry = Entry {
                        tick,
                        day,
                        what: format!(
                            "{}, grown weak, loses the child she carried at ({}, {})",
                            name(&people, *mother),
                            at.x,
                            at.y
                        ),
                    };
                    chronicle.push(entry.clone());
                    let person = people.entry(*mother).or_default();
                    person.lost.push(day);
                    person.entries.push(entry);
                }
                Event::Coupled { a, b } => {
                    let entry = Entry {
                        tick,
                        day,
                        what: format!(
                            "{} and {} become spouses",
                            name(&people, *a),
                            name(&people, *b)
                        ),
                    };
                    chronicle.push(entry.clone());
                    for (who, other) in [(*a, *b), (*b, *a)] {
                        let person = people.entry(who).or_default();
                        person.couplings.push((day, other));
                        person.entries.push(entry.clone());
                    }
                }
                Event::Parted { a, b } => {
                    why.parted(&world, &brains, day, *a, *b);
                    let entry = Entry {
                        tick,
                        day,
                        what: format!(
                            "{} holds {} as a spouse no more",
                            name(&people, *a),
                            name(&people, *b)
                        ),
                    };
                    chronicle.push(entry.clone());
                    for (who, other) in [(*a, *b), (*b, *a)] {
                        let person = people.entry(who).or_default();
                        person.partings.push((day, other));
                        person.entries.push(entry.clone());
                    }
                }
                _ => {}
            }
        }
        // --- the scarcity chain (24 November 2026) ---
        chain.tick(
            (&world, &brains, content),
            &events,
            &people,
            (tick, year),
            &nights_probe,
        );
        nights_probe.tick((&world, &brains, content), &events);
        // --- end of the scarcity chain ---
        // The brain lets a mind go once its body's vitality is under a
        // point, a little before the body dies: what it thought is read
        // now, or its page would say 0 (audit of 20 November 2026, F8).
        // A body dying of hunger keeps its vitality to its end (model B,
        // 23 December 2026): it is read on the last of its last reserve,
        // under a hundredth of a journée of its need left to burn.
        for body in world.bodies() {
            let c = body.condition();
            let last_left = c.last_reserve_j(&content.needs).saturating_sub(c.wasted_j);
            let starving = c.reserve_left_j(&content.needs) == 0
                && last_left * 100 < c.need_j_per_day(&content.needs);
            if (c.vitality.points() == 0 || starving)
                && let Some(mind) = brains.mind(body.id())
            {
                let person = people.entry(body.id()).or_default();
                person.thoughts = mind.thoughts();
                person.will = Some(mind.will());
                person.ways = Some(*mind.ways());
                person.stock_kj = mind.stores().wanted();
                // --- the food carried home (25 November 2026) ---
                carried.dying((&world, &brains, content), body.id());
                // --- end of the food carried home ---
            }
        }
        let thinking = Instant::now();
        let decisions = brains.think(&world, content, &events);
        cost.think_ns += elapsed_ns(thinking);
        // The nights held at the fires, logged now (D55, amended 7
        // December 2026).
        let (nights_held, batch) = turn::Turn::settle(&mut brains);
        hands.nights(&nights_held);
        hearth_log.add(
            &brains,
            &nights_held,
            |b| tribe_of(&people, b),
            (hearth_keep, calendar.days_per_cycle()),
        );
        camps_probe.tick(&mut brains);
        water_probe.thoughts(&world, &decisions);
        // The trials (D50): what the brains tried, judged and copied, in
        // the chronicle, on the person's page and in the counters.
        journal.write((&world, content), (tick, day), &events, &batch);
        // --- the heap measured (25 December 2026) ---
        heap_probe.tick(
            (&world, &brains, content),
            &events,
            (&people, &nights_probe.observed),
        );
        // --- the belonging, in shadow (D80, 26 December 2026) ---
        belong_probe.tick((&world, &brains, content), &nights_probe.observed, &events);
        // --- the food carried home (25 November 2026) ---
        carried.thoughts((&world, &brains, content), &decisions, &batch);
        // --- end of the food carried home ---
        walks_probe.decisions(&world, &brains, &decisions);
        let corner_ends = brains.take_corner_ends();
        gather_ends.decisions((&world, &brains, content), &corner_ends, &decisions);
        for (body, decision) in &decisions {
            people.entry(*body).or_default().note(
                Entry {
                    tick,
                    day,
                    what: thought(&decision.intention, decision.why),
                },
                every_line,
            );
        }
        let staged = stage.is_some().then(|| decisions.clone());
        turn::Turn::queue(&mut world, decisions);
        // --- the mental map (4 December 2026) ---
        for news in &batch {
            carte.news(news, &brains);
        }
        // --- end of the mental map ---
        // --- the hearth's pooling (25 November 2026) ---
        for news in &batch {
            pooling.news(news, day);
        }
        // --- end of the hearth's pooling ---
        hands.news(&brains, (&world, content), &people, &batch, (day, age_year));
        problems_probe.news((&world, &brains, content), &batch);
        problems_probe.judge((&world, &brains, content), &people, &batch);
        water_probe.news((&world, &brains, content), &batch);
        fatigue_probe.news(&world, content, &batch);
        fire_probe.news(&world, &brains, content, &batch);
        lack_probe.news(&batch);
        // --- learning causes (27 November 2026) ---
        learning_probe.news(&brains, &batch);
        learning_probe.tick(&world, &brains);
        // --- end of learning causes ---
        // --- the search for an absent kin (27 November 2026) ---
        search_probe.news(&world, &brains, &batch);
        search_probe.tick(&world, &brains);
        // --- the objective slot (28 November 2026) ---
        objectives_probe.news(&batch);
        pesee_probe.news(&batch);
        if settings.pesee {
            pesee_probe.tick(&world, content);
        }
        objectives_probe.tick(&world);
        // --- end of the objective slot ---
        // --- end of the search for an absent kin ---
        // Who held what from whom this dawn (D55): the sentence of a
        // trial told names those who believed it.
        let mut believed: BTreeMap<(RecordId, BodyId), Vec<BodyId>> = BTreeMap::new();
        for news in &batch {
            if let News::Heard {
                body, record, from, ..
            } = news
            {
                believed.entry((*record, *from)).or_default().push(*body);
            }
        }
        for news in batch {
            // --- the scarcity chain (24 November 2026) ---
            chain.news(&news, day);
            // --- end of the scarcity chain ---
            if fire_news(
                &news,
                FireScene {
                    place_tiles,
                    tick,
                    day,
                    year,
                    brains: &brains,
                    believed: &believed,
                },
                (&mut people, &mut chronicle),
                &mut tally,
            ) {
                continue;
            }
            let scene = FireScene {
                place_tiles,
                tick,
                day,
                year,
                brains: &brains,
                believed: &believed,
            };
            if decision_news(&news, scene, (&mut people, &mut chronicle), &mut tally)
                || review_news(&news, scene, (&mut people, &mut chronicle), &mut tally)
                || way_home_news(&news, year, &people, &mut tally)
            {
                continue;
            }
            let (heard, will) = match &news {
                News::Trying { body, heard, .. } => (*heard, brains.mind(*body).map(Mind::will)),
                News::Tried { body, way, .. } => (
                    false,
                    people.get(body).and_then(|p| {
                        p.trials
                            .iter()
                            .rev()
                            .find(|t| t.way == *way && t.judged.is_none() && t.untried.is_none())
                            .and_then(|t| t.will)
                    }),
                ),
                _ => (false, None),
            };
            let home_move = |body: BodyId, from: Pos, to: Pos, how: &'static str| HomeMove {
                tick,
                day,
                body,
                tribe: tribe_of(&people, body),
                from,
                to,
                how,
            };
            match &news {
                News::Company {
                    body,
                    others,
                    sociable,
                    ..
                } => {
                    let person = people.entry(*body).or_default();
                    person.sociable = Some(*sociable);
                    person.company.0 += 1;
                    person.company.1 += u32::from(*others == 0);
                }
                News::Untried { body, .. } => {
                    if let Some(t) = people.get_mut(body).and_then(|p| {
                        p.trials.iter_mut().rev().find(|t| {
                            t.way == Way::Hands && t.judged.is_none() && t.untried.is_none()
                        })
                    }) {
                        t.untried = Some(day);
                    }
                }
                News::MoveCalled {
                    caller,
                    camp,
                    to,
                    gain,
                    home_fare,
                    weighed,
                    unheard,
                    from,
                    own,
                    alone,
                    ..
                } => {
                    let partner = |b: BodyId| nights_probe.observed.partner(b);
                    move_calls.push(MoveCall {
                        day,
                        caller: *caller,
                        tribe: tribe_of(&people, *caller),
                        camp: *camp,
                        to: *to,
                        gain: *gain,
                        caller_home_fare: *home_fare,
                        from: *from,
                        caller_partner: partner(*caller),
                        weighed: weighed.iter().map(|w| (*w, partner(w.body))).collect(),
                        own: *own,
                        unheard: unheard
                            .iter()
                            .map(|&(b, why)| (b, why, partner(b)))
                            .collect(),
                        alone: *alone,
                    });
                }
                News::MoveRead(read) => {
                    let body = world.body(read.body);
                    move_reads.rows.push(moved::Row {
                        day,
                        age_milli: body.map_or(0, |b| world.age_milli(b)),
                        partner: nights_probe.observed.partner(read.body),
                        read: (**read).clone(),
                    });
                }
                News::Recalled { count, .. } => {
                    *moving.recalled.entry(*count).or_default() += 1;
                }
                News::MoveFelt {
                    body,
                    gain,
                    push,
                    surprise,
                    worth,
                    cost,
                    tiles,
                    reach,
                    fear,
                    water,
                    mine,
                    ..
                } => moving.felt.push(Felt {
                    day,
                    body: *body,
                    tribe: tribe_of(&people, *body),
                    gain: *gain,
                    push: *push,
                    surprise: *surprise,
                    worth: *worth,
                    cost: *cost,
                    tiles: *tiles,
                    reach: *reach,
                    fear: *fear,
                    water: *water,
                    mine: *mine,
                }),
                News::Surprised {
                    body,
                    gain,
                    stayers,
                    stayers_gathered,
                    spouse,
                    ..
                } => moving.surprised.push((
                    day,
                    *body,
                    tribe_of(&people, *body),
                    *gain,
                    *stayers,
                    *stayers_gathered,
                    spouse.is_some(),
                )),
                News::GoSee { body, from, .. } => {
                    moving
                        .go_see
                        .push((day, *body, tribe_of(&people, *body), *from));
                }
                News::Verified {
                    body,
                    from,
                    kind,
                    told,
                    found,
                    confirmed,
                    trust,
                    ..
                } => moving.verified.push(Verification {
                    day,
                    body: *body,
                    tribe: tribe_of(&people, *body),
                    from: *from,
                    kind: *kind,
                    told: *told,
                    found: *found,
                    confirmed: *confirmed,
                    trust: *trust,
                }),
                News::OwnDoubt {
                    body,
                    doubt,
                    doubted,
                    ..
                } => {
                    moving
                        .own_doubt
                        .push((day, *body, tribe_of(&people, *body), *doubt, *doubted));
                }
                News::GoalSet {
                    body,
                    from,
                    to: GoalTo::Home(to),
                    tiles,
                    load_kj,
                    ..
                } => {
                    home_moves.push(home_move(*body, *from, *to, "project"));
                    goals.push(GoalRow {
                        body: *body,
                        tribe: tribe_of(&people, *body),
                        day,
                        to: *to,
                        tiles: *tiles,
                        load_kj: *load_kj,
                        end: None,
                    });
                }
                News::GoalEnded { body, end, .. } => {
                    if let Some(row) = goals
                        .iter_mut()
                        .rev()
                        .find(|g| g.body == *body && g.end.is_none())
                    {
                        row.end = Some((*end, day));
                    }
                }
                _ => {}
            }
            let (body, what, told, way, kind) = match &news {
                News::Trying {
                    body,
                    way,
                    before,
                    after,
                    ..
                } => {
                    let step = step_words(*way, before, after);
                    let kind = Step::of(*way, before, after);
                    let person = people.entry(*body).or_default();
                    person.trials.push(TrialLine {
                        day,
                        way: *way,
                        step: step.clone(),
                        kind,
                        judged: None,
                        untried: None,
                        will,
                        heard,
                        grades: None,
                    });
                    (
                        *body,
                        format!("{} tries a way: {step}", name(&people, *body)),
                        Told::Trying,
                        *way,
                        kind,
                    )
                }
                News::Tried {
                    body,
                    way,
                    kept,
                    grades,
                    ..
                } => {
                    let person = people.entry(*body).or_default();
                    let (step, kind) = person
                        .trials
                        .iter_mut()
                        .rev()
                        .find(|t| t.way == *way && t.judged.is_none() && t.untried.is_none())
                        .map_or_else(
                            || (String::new(), Step::of_way(*way)),
                            |t| {
                                t.judged = Some((day, *kept));
                                t.grades = *grades;
                                (t.step.clone(), t.kind)
                            },
                        );
                    let verdict = if *kept {
                        "keeps its way"
                    } else {
                        "gives up its way"
                    };
                    (
                        *body,
                        format!("{} {verdict}: {step}", name(&people, *body)),
                        Told::Tried(*kept),
                        *way,
                        kind,
                    )
                }
                // The fire's news (D55) were read above.
                News::Told { .. }
                | News::Untold { .. }
                | News::Heard { .. }
                | News::Dispelled { .. }
                | News::Decided { .. }
                | News::Evening { .. }
                | News::GroupEnded { .. }
                | News::Found { .. }
                | News::Judged { .. }
                | News::Habit { .. }
                | News::Aside { .. }
                | News::Named { .. }
                | News::Stopped { .. }
                | News::Thought { .. }
                | News::Pesee { .. }
                | News::Asked { .. }
                | News::Company { .. }
                | News::Lack { .. }
                | News::CompanyDay { .. }
                | News::CompanyHome { .. }
                | News::CompanyWeighed { .. }
                | News::CompanyFire { .. }
                | News::Route { .. }
                | News::ObstacleKept { .. }
                | News::Detour { .. }
                | News::ObstacleFaded { .. }
                | News::ObstacleCrossed { .. }
                | News::MapSeen { .. }
                | News::RouteForgotten { .. }
                | News::WayFoundAgain { .. }
                | News::MoveCalled { .. }
                | News::MoveRead(_)
                | News::Recalled { .. }
                | News::MoveFelt { .. }
                | News::Surprised { .. }
                | News::SeasonLearnt { .. }
                | News::GoSee { .. }
                | News::Verified { .. }
                | News::OwnDoubt { .. }
                | News::GoalSet { .. }
                | News::GoalEnded { .. }
                | News::Followed { .. }
                | News::PutDown { .. }
                | News::Turned { .. }
                | News::Rested { .. }
                | News::Stood { .. }
                | News::SetOff { .. }
                | News::Untried { .. }
                | News::Drew { .. }
                | News::DeedSeen { .. }
                | News::DeedKept { .. }
                | News::WayChosen { .. }
                | News::SeenDone { .. }
                | News::Look { .. }
                | News::Carry { .. }
                | News::NotAsTold { .. }
                | News::TaleKnown { .. }
                | News::TakenUpAgain { .. }
                | News::Laid { .. }
                | News::LaidBack { .. }
                | News::LaidLeft { .. }
                | News::LaidLost { .. }
                | News::LaidLetBe { .. }
                | News::LaidForgotten { .. }
                | News::Skipped { .. }
                | News::ToolTaken { .. }
                | News::Problem { .. }
                | News::Learning { .. }
                | News::Search { .. }
                | News::Objective { .. }
                | News::Unanswered { .. }
                | News::WayRemembered { .. }
                | News::LostInTheDark { .. }
                | News::Night { .. }
                | News::Fire { .. }
                | News::HomeSetOff { .. }
                | News::HomeWalkStopped { .. }
                | News::CarerLost { .. }
                | News::Count { .. } => continue,
                News::Copied {
                    body,
                    from,
                    way,
                    before,
                    after,
                    ..
                } => {
                    let person = people.entry(*body).or_default();
                    person.copied += 1;
                    let what = format!(
                        "{} copies {}: {}",
                        name(&people, *body),
                        name(&people, *from),
                        way_words(*way, after)
                    );
                    (
                        *body,
                        what,
                        Told::Copied,
                        *way,
                        Step::of(*way, before, after),
                    )
                }
            };
            let entry = Entry { tick, day, what };
            chronicle.push(entry.clone());
            let tribe = tribe_of(&people, body);
            people.entry(body).or_default().entries.push(entry);
            trials.push(TrialEvent {
                tick,
                day,
                body,
                tribe,
                told,
                way,
                step: kind,
                will,
                heard,
            });
        }
        // The morning, an eighth of the day after dawn: the fatigues (D61).
        if tick % calendar.ticks_per_day() == calendar.ticks_per_day() / 8 {
            fatigue_probe.morning(&world, content);
        }
        // Noon: where the living stand, by cell (the lab's map) and one
        // by one (its map of the movements).
        if tick % calendar.ticks_per_day() == calendar.ticks_per_day() / 2 {
            hands.noon(&world, &brains, &people, age_year);
            let mut standing: Vec<(BodyId, Pos)> = Vec::new();
            for body in world.bodies() {
                if body.condition().vitality.points() == 0 {
                    continue;
                }
                let tribe = tribe_of(&people, body.id());
                let pos = body.pos();
                let cell = |c: i32| u32::try_from(c).unwrap_or(0) / PRESENCE_CELL_TILES;
                *presence
                    .entry((tribe, year))
                    .or_default()
                    .entry((cell(pos.x), cell(pos.y)))
                    .or_default() += 1;
                standing.push((body.id(), pos));
            }
            standing.sort_unstable_by_key(|&(id, _)| id);
            // The seasons' measure (PR 1 ter): what each believes bearing.
            let season = tick / tally.ticks_per_season;
            for &(id, _) in &standing {
                let (Some(body), Some(mind)) = (world.body(id), brains.mind(id)) else {
                    continue;
                };
                if world.is_infant(body, content) {
                    continue;
                }
                let explore = mind.confidences(&content.needs.temperance)[0].unwrap_or(0);
                tally.noon_of.insert(id, (mind.will(), explore));
                noon_bilan(&world, content, &mut tally, (id, mind), day);
                let probe = tally
                    .seasons
                    .entry((tribe_of(&people, id), season))
                    .or_default();
                probe.noons += 1;
                probe.bearing += u64::from(mind.bearing_known());
                probe.lived += mind.lived_places() as u64;
                probe.will += u64::from(mind.will());
                probe.explore += u64::from(explore);
            }
            // How far from their camp the grown stand at noon (D56): the
            // mothers carrying an infant against the others.
            let carriers: BTreeSet<BodyId> = world
                .bodies()
                .iter()
                .filter_map(|b| b.carried_by().filter(|_| world.is_infant(b, content)))
                .collect();
            for &(id, at) in &standing {
                let (Some(body), Some(mind)) = (world.body(id), brains.mind(id)) else {
                    continue;
                };
                if world.age_milli(body) < 16_000 {
                    continue;
                }
                let home = mind.ways().home;
                let (dx, dy) = (i64::from(at.x - home.x), i64::from(at.y - home.y));
                let tiles = u64::try_from(dx * dx + dy * dy).unwrap_or(0).isqrt();
                let counts = tally
                    .decisions
                    .entry((tribe_of(&people, id), year))
                    .or_default();
                if carriers.contains(&id) {
                    counts.distance.0 += tiles;
                    counts.distance.1 += 1;
                } else {
                    counts.distance.2 += tiles;
                    counts.distance.3 += 1;
                }
            }
            // The land's food (25 November 2026): each tribe's camp, the
            // median home of its living past infancy.
            land_camps.push((
                day,
                (0..tribes)
                    .map(|t| {
                        let (mut xs, mut ys): (Vec<i32>, Vec<i32>) = standing
                            .iter()
                            .filter(|&&(id, _)| usize::from(tribe_of(&people, id)) == t)
                            .filter(|&&(id, _)| {
                                world.body(id).is_some_and(|b| !world.is_infant(b, content))
                            })
                            .filter_map(|&(id, _)| brains.mind(id).map(sim::brain::Mind::home))
                            .map(|h| (h.x, h.y))
                            .unzip();
                        xs.sort_unstable();
                        ys.sort_unstable();
                        (!xs.is_empty()).then(|| Pos::new(xs[xs.len() / 2], ys[ys.len() / 2]))
                    })
                    .collect(),
            ));
            positions.push((day, standing));
            walks_probe.noon(&world, content);
            carte.noon(
                &brains,
                world
                    .bodies()
                    .iter()
                    .filter(|b| b.condition().vitality.points() > 0)
                    .map(sim::Body::id),
            );
            fatigue_probe.noon(&world, &brains, content);
            // The stored food at noon (D55): what the tribe's living carry.
            let carried = reserves(&world, content, &people);
            for (tribe, &j) in carried.iter().enumerate().take(tribes) {
                food.entry((u8::try_from(tribe).expect("two"), year))
                    .or_default()
                    .noon(j);
            }
        }
        if tick % ticks_per_sample == 0 {
            let mut carried = Vec::new();
            for (id, person) in &mut people {
                if person.will_start.is_none()
                    && let Some(mind) = brains.mind(*id)
                {
                    person.will_start = Some(mind.will());
                }
                let Some(body) = world.body(*id) else {
                    continue;
                };
                let now = body.carried_by();
                if now != person.carrier {
                    carried.push((*id, now, world.is_infant(body, content)));
                }
            }
            for (id, now, infant) in carried {
                let what = match now {
                    Some(nurse) => {
                        format!("{} is taken by {}", name(&people, id), name(&people, nurse))
                    }
                    None if infant => {
                        format!("{} is left alone, nobody to carry it", name(&people, id))
                    }
                    None => format!("{} is weaned: it walks", name(&people, id)),
                };
                let entry = Entry { tick, day, what };
                chronicle.push(entry.clone());
                if let Some(person) = people.get_mut(&id) {
                    person.entries.push(entry);
                    person.carrier = now;
                }
            }
            let now = sample(&world, content, &mut people);
            for tribe in 0..tribes.min(2) {
                let balance = food
                    .entry((u8::try_from(tribe).expect("two"), year))
                    .or_default();
                balance.thin_samples += u64::from(now.thin_by_tribe[tribe]);
                balance.weak_samples += u64::from(now.weak_by_tribe[tribe]);
            }
            samples.push(now);
        }
        // The age-year's last tick, or the run's: who carries a container
        // (D57).
        if tick % ticks_per_age_year == 0 || tick == ticks {
            let t = u8::try_from(tribes).unwrap_or(u8::MAX);
            hands.age_year_end((&world, content), (&brains, &people), t, age_year);
        }
        // The year's last tick, or the run's: what the living carry, and
        // the ways in use (D50).
        if tick % per_year == 0 || tick == ticks {
            problems_probe.cycle_end((&world, content), &brains, year);
            if tick == ticks {
                objectives_probe.end((&world, content), &brains);
            }
            settlements.insert(year, settlements_of(&world, &brains, &people));
            camps_probe.cycle_end(&brains, &people, year);
            for b in world.bodies() {
                let Some(work) = b.work() else { continue };
                let ahead = picked_ahead.entry(b.id()).or_insert(0);
                let new = work.done_g.saturating_sub(*ahead);
                if new > 0 {
                    let tribe = tribe_of(&people, b.id());
                    food.entry((tribe, year))
                        .or_default()
                        .gathered(content, &work.gives, new);
                    *ahead = work.done_g;
                }
            }
            let carried = held(&world, content, &people, &lying);
            for (tribe, &j) in carried.iter().enumerate().take(tribes) {
                let t = u8::try_from(tribe).expect("two");
                food.entry((t, year)).or_default().end_j = j;
                if tick < ticks {
                    food.entry((t, year + 1)).or_default().start_j = j;
                }
                ways_in_use.insert(
                    (t, year),
                    ways_in_use_of(&world, (&brains, content), &people, t),
                );
                let (k, known) = knowledge_of(&world, &brains, &people, t);
                knowledge.insert((t, year), k);
                known_places.insert((t, year), known);
                wills_of(&world, &brains, &mut people, (t, year), content, &mut tally);
            }
        }
        // --- the theatre (D74): the instant copied at its turn's end, the
        // scene of origin played, and the run's own turns kept after it
        // for the fidelity line ---
        if let Some((scene, hours)) = settings.scene.as_ref().zip(scene_hours) {
            if Some(tick) == scene_tick {
                reached_s = looping.elapsed().as_secs_f64();
                stage = Some(theatre::Stage::open(
                    scene,
                    (settings.seed, &settings.world.key()),
                    (&world, &brains, &turn),
                    (content, &nights_probe.observed),
                    hours,
                )?);
            } else if let (Some(stage), Some(decisions)) = (stage.as_mut(), staged.as_ref()) {
                stage.original(&world, decisions);
            }
        }
        // --- end of the theatre ---
    }
    let scene = match stage {
        Some(stage) => {
            let mut played = stage.close(content)?;
            played.reached_s = reached_s;
            Some(played)
        }
        None => None,
    };
    for (id, person) in &mut people {
        if let Some(mind) = brains.mind(*id) {
            person.will = Some(mind.will());
            person.will_start.get_or_insert(mind.will());
            person.ways = Some(*mind.ways());
            person.stock_kj = mind.stores().wanted();
            person.believes = mind.believes().collect();
        }
        person.thoughts = brains
            .mind(*id)
            .map_or(person.thoughts, sim::brain::Mind::thoughts);
        person.last_at = world
            .body(*id)
            .map(sim::Body::pos)
            .or(person.death.map(|d| d.2));
        person.pregnant = world.body(*id).is_some_and(|b| b.pregnant().is_some());
        person.nursing = world
            .bodies()
            .iter()
            .filter(|b| b.carried_by() == Some(*id))
            .map(sim::Body::id)
            .collect();
    }
    // The common memory at the end (D55): its records, and the nights the
    // report logged for each hearth.
    let memory = brains.memory();
    let records: Vec<RecordRow> = memory
        .records()
        .map(|(id, record, refs)| record_row(id, record, refs))
        .collect();
    let nights: Vec<Night> = hearth_log.nights();
    let memory_counts = memory.counts();
    // --- the hearth's pooling (25 November 2026) ---
    pooling.finish(
        &people,
        (
            calendar.ticks_per_day(),
            u64::from(calendar.days_per_age_year()),
            start_day,
            world.today(),
        ),
    );
    // --- end of the hearth's pooling ---
    inventory.take(
        (&world, &brains),
        "end",
        (ticks / per_year, ticks / ticks_per_day, days_per_cycle),
    );
    wood_probe.take((&world, &brains), ticks / ticks_per_day);
    let wall_s = started.elapsed().as_secs_f64();
    cost.loop_ns = elapsed_ns(looping);
    brains.take_map_costs();
    conception.end((&world, content, &brains), &nights_probe.observed);
    // Each one's partners after the start's: the changes observed.
    for &(day, body, partner) in nights_probe.observed.changes() {
        let partners = &mut people.entry(body).or_default().partners;
        if partners.last().map(|p| p.1) != Some(partner) {
            partners.push((day, partner));
        }
    }
    cost.brain = brains.cost().clone();
    cost.path_ns = world.path_nanos();
    // --- learning causes (27 November 2026) ---
    let learning_s = std::time::Duration::from_nanos(brains.learning_nanos()).as_secs_f64();
    learning_probe.seconds = learning_s;
    search_probe.seconds = std::time::Duration::from_nanos(brains.search_nanos()).as_secs_f64();
    // --- end of learning causes ---
    let placed_ahead = placer.as_ref().map_or(0, sim::ahead::Placer::placed);
    drop(placer);
    let placed_in_all = world.shared_ground().bearers_placed();
    // The land the run made, kept for the next ones before the picture
    // makes the rest of the map (the picture's chunks are not kept: a
    // whole huge map would weigh some 800 MB).
    let land_made = world.map().land_made();
    if let Some((dir, name)) = land_cache
        && !land_got.whole
        && land_made.iter().any(|&n| n > 0)
        && let Err(err) = lands::keep(dir, name, world.map())
    {
        eprintln!(
            "note: the land could not be kept under {}: {err}",
            dir.display()
        );
    }
    // The trees and bearers placed, kept the same way.
    let ground = world.shared_ground();
    let ground_made = [ground.trees_placed(), ground.bearers_placed()];
    if let Some((dir, name)) = land_cache
        && !ground_got.whole
        && ground_made.iter().any(|&n| n > 0)
        && let Err(err) = lands::keep_ground(dir, name, &placing, &ground)
    {
        eprintln!(
            "note: the trees and plants could not be kept under {}: {err}",
            dir.display()
        );
    }
    // The picture's terrain kept with the land (the same points as read),
    // or else read from the map and kept; not read beside a land refused
    // by its check (another code made both).
    let terrain = kept_picture(world.map(), land_cache, land_got.refused);
    let (map_png, map_scale) = picture(&world, &camps, &terrain);
    let factors = factors_of(content);
    let mut land = land_food::Measure::new(content, world.time().cycle);
    let rings = land_food::ring_chunks(&world, &land_camps);
    let bearers = bearers_map(&world, &content.crops, &presence, &rings, &mut land);
    let land_food = land.finish(&world, content, &land_camps, &land_picks);
    tracts_probe.finish(&land_food);
    heap_probe.finish((&world, &brains, content), &people);
    let relief = relief_of(world.map(), map_scale * 2);
    let needs = &content.needs;
    let rates = vec![
        ("hunger a day", needs.hunger_per_day),
        ("thirst a day", needs.thirst_per_day),
        ("cold a day of night", needs.cold_per_day_at_night),
        ("fatigue a day awake", needs.fatigue_per_day_awake),
        (
            "last reserve after the fat (muscle and last fat), kJ",
            needs.muscle_kj + needs.last_fat_kj,
        ),
        ("fat reserve, kJ", needs.reserve_kj),
        (
            "fat reserve in the game, kJ",
            u32::try_from(
                u64::from(needs.reserve_kj) * needs.reserve_scale_ppm(world.calendar()) / 1_000_000,
            )
            .unwrap_or(u32::MAX),
        ),
        ("a grown stomach full, g", needs.stomach_g),
        ("vitality lost a day at full cold", needs.freezing_per_day),
    ];
    Ok(Report {
        settings: settings.clone(),
        thirst_scale: (
            needs.worth.thirst_felt_from,
            needs
                .hands
                .water
                .as_ref()
                .map_or(25, |w| w.ml_per_thirst_point),
        ),
        rates,
        food,
        trials,
        ways_in_use,
        presence,
        positions,
        home_moves,
        move_calls,
        move_reads,
        moving,
        hands,
        problems: problems_probe,
        illness: illness_probe,
        learning: learning_probe,
        search: search_probe,
        cost,
        inventory,
        wood: wood_probe,
        well: well_probe,
        sectors: sectors_probe,
        tracts: tracts_probe,
        hungry_hours: heap_probe.hungry_hours(),
        heap: heap_probe.json(&people, ticks_per_day),
        trust: trust_probe,
        circles,
        objectives: objectives_probe,
        water: water_probe,
        learnt: learnt_json(&brains, &world),
        ties_deaths: ties_deaths_json(&brains, world.calendar().ticks_per_day()),
        fatigue: fatigue_probe,
        stores: stores_json(&brains.stores_measure(&world, content)),
        sequels: sequel::with_coming(
            sequel::sequels_json(&brains, &brains.sequels_measure(&world)),
            &brains.coming_measure(),
            content,
        ),
        effort: effort_json(&brains.effort_measure(&world)),
        soi: soi_json(&brains.soi_measure(&world, content)),
        children: children_probe,
        fire_presence: fire_probe,
        lack: lack_probe,
        belonging: belong_probe.json((&world, &brains, content)),
        place: place_probe,
        night_classes: nights_probe,
        pesee: settings.pesee.then(|| pesee_probe.json()),
        doubt_alike: doubt_alike(&world, &brains, content),
        scene,
        walks: {
            walks_probe.finish(&world);
            walks_probe
        },
        gathering_measure: gathering_probe.json(brains.cost()),
        gather_ends: {
            gather_ends.finish((&world, &brains, content));
            gather_ends
        },
        campements: camps_probe,
        burning: burning::json(
            content.burning.as_ref().map(|_| world.fire_log()),
            (&burn_meals, &tally.hearth),
            world.calendar().ticks_per_day(),
            world.time().day,
            u64::from(world.calendar().days_per_cycle()),
        ),
        goals,
        fire: tally.fire,
        seasons: tally.seasons,
        bilan: tally.bilan,
        decisions: tally.decisions,
        knowledge,
        known_places,
        settlements,
        settlement_reach: SETTLEMENT_TILES,
        reach,
        partings: why.partings,
        home_changes: why.changes,
        nights_apart: why.nights,
        nights_out: why.out,
        nights_out_by_day: why.by_day,
        // --- the scarcity chain (24 November 2026) ---
        chain,
        // --- end of the scarcity chain ---
        rumours: tally.rumours,
        nights,
        records,
        memory_counts,
        pooling,
        carried,
        // --- the conceptions (25 November 2026) ---
        conception,
        // --- end of the conceptions ---
        // --- the meetings between tribes (25 November 2026) ---
        meetings,
        // --- end of the meetings between tribes ---
        // --- the mental map (4 December 2026) ---
        carte,
        // --- end of the mental map ---
        map_side,
        camps,
        ticks,
        chronicle,
        samples,
        people,
        map_png,
        map_scale,
        factors,
        bearers,
        land_food,
        relief,
        wall_s,
        birth_s,
        placed_ahead,
        placed: placed_in_all,
        land_made,
        land_kept: land_got.taken,
        ground_made,
        ground_kept: ground_got.taken,
        land_checked: [land_got.compared, ground_got.compared],
        land_prepared_s: [
            land_got.prepared_s.unwrap_or(0.0),
            ground_got.prepared_s.unwrap_or(0.0),
        ],
    })
}

/// The chunks of trees, bearers and walkable pieces a vivarium's ground
/// holds: the map's and the ring around it, whose trees (none) the
/// plants of the edge's chunks read and whose bearers (none) the bodies
/// at the edge look at. Held to the map's alone, these pushed the map's
/// own out and they were placed again (D51 amended 25 November 2026).
fn ground_chunks(map: &Map) -> usize {
    (map.chunks_wide() as usize + 2) * (map.chunks_high() as usize + 2)
}

/// The terrain under the points of the picture of `map`: kept with the
/// land under `cache` (not beside a land `refused` by its check), or
/// else read from the map and kept.
fn kept_picture(map: &Map, cache: Option<(&Path, &str)>, refused: bool) -> Vec<Option<Terrain>> {
    let (_, points_wide, points_high) = picture_size(map);
    let points = usize::try_from(points_wide * points_high).expect("a small picture");
    cache
        .filter(|_| !refused)
        .and_then(|(dir, name)| lands::read_picture(dir, name))
        .filter(|t| t.len() == points)
        .unwrap_or_else(|| {
            let terrain = picture_terrain(map);
            if let Some((dir, name)) = cache
                && let Err(err) = lands::keep_picture(dir, name, &terrain)
            {
                eprintln!(
                    "note: the picture's terrain could not be kept under {}: {err}",
                    dir.display()
                );
            }
            terrain
        })
}

/// The map of the world of `settings` drawn whole (`--map-png`, D71,
/// [`planche`]): its land prepared on all cores and kept as
/// [`prepare`] does, then read point by point. Nothing is simulated. The
/// PNG and a line saying what was done.
///
/// # Errors
///
/// As [`run`]; and a patch, which is drawn by its runs.
pub fn map_sheet(settings: &Settings) -> Result<(Vec<u8>, String), RunError> {
    if matches!(settings.world, WorldKind::Patch { .. }) {
        return Err(RunError::Prepare(
            "--map-png: a vivarium world or a recipe's, not a patch".to_owned(),
        ));
    }
    let started = Instant::now();
    let recipe = recipe_of(settings)?;
    let world_key = world_name(&settings.world, recipe.as_ref());
    let map = vivarium_map(settings, recipe.as_ref());
    if let Some((dir, name)) = land_cache(settings, &world_key) {
        let _ = lands::land_into(&map, dir, name, Some(lands::prepare_threads()));
    }
    let camps = camps(settings, &map, recipe.as_ref());
    let region = match (&settings.world, &recipe) {
        (WorldKind::Recipe { seed, .. }, Some(recipe)) => Some(
            recipe
                .region(*seed)
                .expect("the recipe's waters checked when it was read"),
        ),
        _ => None,
    };
    let png = planche::sheet(&map, &camps, recipe.as_ref().zip(region.as_ref()));
    Ok((
        png,
        format!(
            "{} drawn in {:.1} s",
            settings.world.key(),
            started.elapsed().as_secs_f64()
        ),
    ))
}

/// Prepares the land of the world of `settings`, its trees and its plants
/// bearing food with the content of `settings` (`--prepare-land`, D51
/// amended 25 November 2026): every chunk of the map made on all cores
/// and kept ([`lands`]), with the picture's terrain, so the runs of a
/// series that follow read them all and make none. Nothing is simulated.
/// A line saying what was done.
///
/// # Errors
///
/// As [`run`]: the content unreadable; and a world that is not the
/// vivarium's, or no cache to keep the land in.
pub fn prepare(settings: &Settings) -> Result<String, RunError> {
    let content = load_content(&content_dir(settings)?)?;
    let calendar = settings.calendar().map_err(RunError::Calendar)?;
    let recipe = recipe_of(settings)?;
    let world_key = world_name(&settings.world, recipe.as_ref());
    let Some((dir, name)) = land_cache(settings, &world_key) else {
        return Err(RunError::Prepare(
            "--prepare-land: a vivarium world (not a patch) and the land's cache".to_owned(),
        ));
    };
    let started = Instant::now();
    let threads = lands::prepare_threads();
    let map = vivarium_map(settings, recipe.as_ref());
    let land = lands::land_into(&map, dir, name, Some(threads));
    let world = World::on_valley(calendar, &content, map);
    let chunks = world.map().chunks_wide() as usize * world.map().chunks_high() as usize;
    world.shared_ground().widen(ground_chunks(world.map()));
    let placing = sim::ahead::Placing::of(&world);
    let ground = lands::ground_into(&placing, &world.shared_ground(), dir, name, Some(threads));
    let _ = kept_picture(world.map(), Some((dir, name)), land.refused);
    let said = |what: &str, prepared: Option<f64>, taken: usize| {
        prepared.map_or_else(
            || format!("{what} read ({taken} chunks)"),
            |s| format!("{what} prepared in {s:.1} s"),
        )
    };
    Ok(format!(
        "{name}: {}, {}, {chunks} chunks on {threads} threads, {:.1} s in all, under {}",
        said("land", land.prepared_s, land.taken[0]),
        said("trees and plants", ground.prepared_s, ground.taken[1]),
        started.elapsed().as_secs_f64(),
        dir.display()
    ))
}

/// A decision in words, for the person's page.
fn thought(intention: &Intention, why: Why) -> String {
    let reason = match why {
        Why::Thirst => "thirsty",
        Why::Hunger => "hungry",
        Why::Explore => "knows no place for it, goes looking",
        Why::Night => "night",
        Why::Home => "nothing pressing",
        Why::Gather => "by day, short of a store",
        Why::Hands => "by day, something for its hands here",
        Why::Search => "a close one absent from the fire",
        Why::Rest => "tired on a walk or at its gathering, it sits a while",
        Why::Carer => "a young child keeps to its carer, or looks for her",
        Why::Desire => "a person it is drawn to",
    };
    let act = match intention {
        Intention::MoveTo { target, .. } => format!("walks to ({}, {})", target.x, target.y),
        Intention::Drink { at, .. } => format!("drinks at ({}, {})", at.x, at.y),
        Intention::Eat { item, .. } => format!("eats item {}", item.0),
        Intention::Sleep { .. } => "lies down to sleep".to_owned(),
        Intention::Wake { .. } => "gets up".to_owned(),
        Intention::Gather { gives, .. } => format!("gathers {gives}"),
        Intention::Feed { young, item, .. } => format!("feeds {} item {}", young.0, item.0),
        other => format!("{other:?}"),
    };
    format!("{reason}: {act}")
}

/// A step of a trial in words (D50): what moved, from what to what.
/// "searches twice as wide (worth halved at a walk of 60 game minutes instead of 30)".
#[must_use]
pub fn step_words(way: Way, before: &Ways, after: &Ways) -> String {
    let _ = before;
    way_words(way, after)
}

/// A way in words (D50), as it stands in `ways`: "sleeps out where night
/// finds it", "sets its home at (120, 44)".
#[must_use]
pub fn way_words(way: Way, ways: &Ways) -> String {
    match way {
        Way::SleepOut if ways.sleep_out => "sleeps out where night finds it".to_owned(),
        Way::SleepOut => "comes home to sleep".to_owned(),
        Way::Hands if ways.hands.is_empty() => "does nothing with its hands".to_owned(),
        Way::Hands => format!("knows {} deeds of its hands", ways.hands.len()),
    }
}

/// The ways of tribe `tribe`'s living with a mind (D50): how many sleep
/// out, the medians, the camp as the median home.
fn ways_in_use_of(
    world: &World,
    (brains, content): (&Brains, &Content),
    people: &BTreeMap<BodyId, Person>,
    tribe: u8,
) -> WaysInUse {
    let minds: Vec<&Mind> = world
        .bodies()
        .iter()
        .filter(|b| b.condition().vitality.points() > 0)
        .filter(|b| people.get(&b.id()).is_some_and(|p| p.tribe == tribe))
        .filter_map(|b| brains.mind(b.id()))
        .collect();
    let mut grades: Vec<i64> = minds.iter().filter_map(|m| m.home_grade(content)).collect();
    grades.sort_unstable();
    let home_grades = (!grades.is_empty()).then(|| {
        [
            grades[0],
            grades[grades.len() / 2],
            grades[grades.len() - 1],
        ]
    });
    let mut stocks: Vec<u64> = minds.iter().map(|m| m.stores().wanted()).collect();
    stocks.sort_unstable();
    let ways: Vec<Ways> = minds.iter().map(|m| *m.ways()).collect();
    if ways.is_empty() {
        return WaysInUse::default();
    }
    let median = |values: &mut Vec<i64>| -> i64 {
        values.sort_unstable();
        values[values.len() / 2]
    };
    // The reserve each wants, by its own beliefs (O11): no longer a way.
    let median_stock_kj = stocks[stocks.len() / 2];
    let last = stocks.len() - 1;
    let stock_kj_quartiles = [stocks[last / 4], median_stock_kj, stocks[last * 3 / 4]];
    let mut xs: Vec<i64> = ways.iter().map(|w| i64::from(w.home.x)).collect();
    let mut ys: Vec<i64> = ways.iter().map(|w| i64::from(w.home.y)).collect();
    let camp = Pos::new(
        i32::try_from(median(&mut xs)).unwrap_or(0),
        i32::try_from(median(&mut ys)).unwrap_or(0),
    );
    WaysInUse {
        minds: u32::try_from(ways.len()).unwrap_or(u32::MAX),
        sleep_out: u32::try_from(ways.iter().filter(|w| w.sleep_out).count()).unwrap_or(u32::MAX),
        median_stock_kj,
        stock_kj_quartiles,
        camp: Some(camp),
        home_grades,
    }
}

/// How many places a tribe's year keeps one by one (`years[].knowledge.where`):
/// the first so many in key order; `years[].knowledge.places` counts them
/// all. A tribe of 25 knows a few hundred; the bound keeps the data file
/// small whatever the memory's placeholders.
pub const KNOWN_PLACES_KEPT: usize = 1000;

/// What the tribe's living know of the land (D55): their accesses to
/// places, and how many came from a teller; and the places themselves,
/// each with whether some living member saw it, the first
/// [`KNOWN_PLACES_KEPT`] in key order.
/// The root of `i` in a union of indices, the path to it shortened.
fn find(root: &mut [usize], i: usize) -> usize {
    let mut r = i;
    while root[r] != r {
        r = root[r];
    }
    root[i] = r;
    r
}

/// The settlements now ([`Settlement`]): each living body at its home
/// (its mind's), an infant or a body without a mind at its carrier's or
/// where it stands; homes within [`SETTLEMENT_TILES`] of one another, on
/// each axis, are one settlement, link by link. The largest first.
fn settlements_of(
    world: &World,
    brains: &Brains,
    people: &BTreeMap<BodyId, Person>,
) -> Vec<Settlement> {
    let reach = i32::try_from(SETTLEMENT_TILES).unwrap_or(i32::MAX);
    let home = |b: &sim::Body| {
        let id = b.carried_by().unwrap_or(b.id());
        brains
            .mind(id)
            .map(sim::brain::Mind::home)
            .or_else(|| world.body(id).map(sim::Body::pos))
            .unwrap_or(b.pos())
    };
    let homes: Vec<(Pos, u8)> = world
        .bodies()
        .iter()
        .filter(|b| b.condition().vitality.points() > 0)
        .map(|b| (home(b), people.get(&b.id()).map_or(0, |p| p.tribe)))
        .collect();
    // Link by link: a union of the homes within reach of one another.
    let mut root: Vec<usize> = (0..homes.len()).collect();
    for i in 0..homes.len() {
        for j in i + 1..homes.len() {
            let (a, b) = (homes[i].0, homes[j].0);
            if (a.x - b.x).abs() <= reach && (a.y - b.y).abs() <= reach {
                let (ri, rj) = (find(&mut root, i), find(&mut root, j));
                root[ri.max(rj)] = ri.min(rj);
            }
        }
    }
    let mut groups: BTreeMap<usize, (i64, i64, u32, [u32; 2])> = BTreeMap::new();
    for (i, &(at, tribe)) in homes.iter().enumerate() {
        let g = groups.entry(find(&mut root, i)).or_default();
        g.0 += i64::from(at.x);
        g.1 += i64::from(at.y);
        g.2 += 1;
        if let Some(n) = g.3.get_mut(usize::from(tribe)) {
            *n += 1;
        }
    }
    let mut out: Vec<Settlement> = groups
        .into_values()
        .map(|(x, y, n, by_tribe)| {
            let mean = |sum: i64| i32::try_from(sum / i64::from(n.max(1))).unwrap_or(0);
            Settlement {
                at: Pos::new(mean(x), mean(y)),
                people: n,
                by_tribe,
            }
        })
        .collect();
    out.sort_by_key(|s| (std::cmp::Reverse(s.people), s.at.x, s.at.y));
    out
}

fn knowledge_of(
    world: &World,
    brains: &Brains,
    people: &BTreeMap<BodyId, Person>,
    tribe: u8,
) -> (Knowledge, Vec<(PlaceKey, bool)>) {
    // Each place known, whether some living member saw it itself, and
    // whether some member holds a record of it.
    let mut seen: BTreeMap<PlaceKey, (bool, bool)> = BTreeMap::new();
    let mut out = Knowledge::default();
    for body in world
        .bodies()
        .iter()
        .filter(|b| b.condition().vitality.points() > 0)
        .filter(|b| people.get(&b.id()).is_some_and(|p| p.tribe == tribe))
    {
        let Some(mind) = brains.mind(body.id()) else {
            continue;
        };
        // A place without an access is a draft of its own look (D53).
        for key in mind.places_known() {
            seen.entry(key).or_default().0 = true;
        }
        for (key, access) in mind.believes() {
            let own = access.is_own(body.id());
            out.accesses += 1;
            out.accesses_heard += u32::from(!own);
            let entry = seen.entry(key).or_default();
            entry.0 = own;
            entry.1 = true;
        }
    }
    out.places = u32::try_from(seen.len()).unwrap_or(u32::MAX);
    out.recorded = u32::try_from(seen.values().filter(|s| s.1).count()).unwrap_or(u32::MAX);
    out.heard_only = u32::try_from(seen.values().filter(|s| !s.0).count()).unwrap_or(u32::MAX);
    let places = seen
        .iter()
        .take(KNOWN_PLACES_KEPT)
        .map(|(&key, s)| (key, s.0))
        .collect();
    (out, places)
}

/// How many rumours dispelled the report keeps one by one (`rumours[]`
/// and the chronicle's sentence): the first so many; the counts
/// (`years[].fire.dispelled`, `found[].heard.dispelled`) take them all. A
/// camp of 25 dispels about 27 a day, mostly at a look in passing: written
/// one by one over twenty years they made the data file 17 MB.
pub const RUMOURS_KEPT: usize = 1000;

/// The fire's tallies over a run (D55).
#[derive(Debug, Default)]
struct FireTally {
    /// The counts by tribe and year.
    fire: BTreeMap<(u8, u64), FireYear>,
    /// What bodies did for their fire, and the nights they woke cold
    /// (block 2, lot L3).
    hearth: burning::Hearth,
    /// The decisions' counts by tribe and year (D56).
    decisions: BTreeMap<(u8, u64), DecisionYear>,
    /// The rumours dispelled, in order.
    rumours: Vec<Rumour>,
    /// The nights told at, (camp, day), to count a night once.
    nights_told: BTreeSet<(Pos, u32)>,
    /// Those set aside at this dawn's fire (D56, PR 1 ter): their day is
    /// counted at nightfall.
    aside_now: BTreeSet<BodyId>,
    /// The seasons' measure, by tribe and season from the first (D56, PR 1
    /// ter: does a tribe go looking when it knows nothing more to gather?).
    seasons: BTreeMap<(u8, u64), SeasonProbe>,
    /// Each living one's will and confidence in exploring at the last
    /// noon.
    noon_of: BTreeMap<BodyId, (u8, u8)>,
    /// Ticks in a season (a quarter of a year).
    ticks_per_season: u64,
    /// Ticks in a journée.
    ticks_per_day: u64,
    /// The review's measure (lot 5b).
    bilan: BilanProbe,
    /// Those called by name at this dawn's fire: their day is counted at
    /// nightfall.
    named_now: BTreeSet<BodyId>,
    /// Why each stopped today and what it carried, in per cent of its
    /// need: (why, at the stop, at nightfall), until its habit is read.
    stop_now: BTreeMap<BodyId, (u8, u64, u64)>,
    /// Each living one's confidence in gathering and band at the last
    /// noon.
    noon_band: BTreeMap<BodyId, (u8, usize)>,
    /// The bodies named or set aside lately: (day, kind), kind 0 set
    /// aside, 1 named.
    marks: BTreeMap<BodyId, Vec<(u64, usize)>>,
    /// The day's groups being read: the day, and each caller's members.
    groups_day: u64,
    groups: BTreeMap<BodyId, BTreeSet<BodyId>>,
    /// Each one's mates and caller the group day before.
    mates_before: (u64, BTreeMap<BodyId, (BodyId, BTreeSet<BodyId>)>),
}

/// The standings of a day the review measure splits by: named at the
/// fire, set aside, then by act.
pub const STANDINGS: [&str; 7] = [
    "named",
    "set_aside",
    "joined",
    "called",
    "alone",
    "looked",
    "nothing",
];

/// The bands of the confidence's measure.
pub const BANDS: [&str; 6] = ["child", "young", "man", "woman", "mother", "elder"];

/// How many days after being named or set aside the confidence is
/// followed.
pub const MARK_DAYS: usize = 15;

/// A standing's days (lot 5b, the review's measure).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StandingDays {
    /// Person-days.
    pub days: u32,
    /// Of them by why it first went home: never, full, its group, nothing
    /// left, night (the brain's `STOP_` reasons).
    pub why: [u32; 5],
    /// Sums, in per cent of the need: gathered, carried at the stop (the
    /// days it stopped), carried at nightfall.
    pub gathered: u64,
    /// See `gathered`.
    pub at_stop: u64,
    /// See `gathered`.
    pub evening: u64,
    /// Of the days it stopped not full (its group or nothing left), the
    /// sum carried at the stop.
    pub cut_short: u64,
}

/// The review's measure (lot 5b): by what way being named or set aside
/// changes what each carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BilanProbe {
    /// The days by standing ([`STANDINGS`]).
    pub standing: [StandingDays; 7],
    /// Members of a group two days running: the sum of the share of
    /// today's mates who were yesterday's (per mille), how many, and of
    /// the followers how many followed the same caller.
    pub stable_permille: u64,
    /// See `stable_permille`.
    pub stable_n: u32,
    /// See `stable_permille`.
    pub same_caller: u32,
    /// See `stable_permille`.
    pub followers_n: u32,
    /// Fertile women at the dawns of conception, with a living spouse,
    /// neither with child nor carrying an infant: met (spouse near, reserve
    /// enough), apart only, thin only, both.
    pub couples: [u32; 4],
    /// The confidence in gathering at noon, the days after being set
    /// aside (0) or named (1): sums and counts by day since.
    pub curve: [[(u64, u32); MARK_DAYS]; 2],
    /// The same at the noon before.
    pub before: [(u64, u32); 2],
    /// Everyone's at every noon.
    pub base: (u64, u32),
    /// Who: by kind (set aside, named, every noon) and band ([`BANDS`]).
    pub who: [[u32; 6]; 3],
}

/// A tribe's season, measured (D56, PR 1 ter): what its living believed
/// bearing at noon, what they did, and who went looking.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeasonProbe {
    /// Noons of a living mind counted, and the places believed bearing
    /// summed over them.
    pub noons: u32,
    /// See `noons`.
    pub bearing: u64,
    /// The places its notebook holds (D53, amended 24 November 2026),
    /// summed over the noons.
    pub lived: u64,
    /// The wills and the confidences in exploring summed over the noons.
    pub will: u64,
    /// See `will`.
    pub explore: u64,
    /// Person-days, of them looked, of them out (anything but nothing),
    /// and the places found bare.
    pub days: u32,
    /// See `days`.
    pub looked: u32,
    /// See `days`.
    pub out: u32,
    /// See `days`.
    pub bare: u32,
    /// The wills and the confidences in exploring of those who looked, at
    /// the noon of their day, summed.
    pub lookers_will: u64,
    /// See `lookers_will`.
    pub lookers_explore: u64,
}

/// What the fire's news (D55) need to be read.
#[derive(Clone, Copy)]
struct FireScene<'a> {
    /// The side of a place, in tiles (D53): a place's middle tile is told.
    place_tiles: i32,
    tick: u64,
    day: u64,
    year: u64,
    brains: &'a Brains,
    believed: &'a BTreeMap<(RecordId, BodyId), Vec<BodyId>>,
}

/// "person 7, person 9 and person 22 believed it", or "nobody believed it".
fn believed_words(people: &BTreeMap<BodyId, Person>, who: &[BodyId]) -> String {
    match who {
        [] => String::from("nobody believed it"),
        [one] => format!("{} believed it", name(people, *one)),
        [rest @ .., last] => {
            let heads: Vec<String> = rest.iter().map(|b| name(people, *b)).collect();
            format!(
                "{} and {} believed it",
                heads.join(", "),
                name(people, *last)
            )
        }
    }
}

/// The wills and the confidences of tribe `t`'s living at the year's end
/// (D50 amended, D56): each one's, and the bold among them.
fn wills_of(
    world: &World,
    brains: &Brains,
    people: &mut BTreeMap<BodyId, Person>,
    (t, year): (u8, u64),
    content: &Content,
    tally: &mut FireTally,
) {
    let bold = content.needs.temperance.bold_will;
    let counts = tally.decisions.entry((t, year)).or_default();
    for body in world.bodies() {
        let Some(mind) = brains.mind(body.id()) else {
            continue;
        };
        let person = people.entry(body.id()).or_default();
        if person.tribe != t || body.condition().vitality.points() == 0 {
            continue;
        }
        counts.minds += 1;
        counts.bold += u32::from(u32::from(mind.will()) >= bold);
        let its_year = person.habit_years.entry(year).or_default();
        its_year.will = Some(mind.will());
        let held = mind.confidences(&content.needs.temperance);
        if held.iter().any(Option::is_some) {
            its_year.confidence = Some(held.map(|c| c.unwrap_or(0)));
        }
    }
}

/// An evening's review and questions into the year's counts (D56, PR 1
/// ter).
fn add_review(counts: &mut DecisionYear, review: &sim::brain::EveningReview) {
    let said = [
        review.named,
        review.aside,
        review.refused,
        review.weighed,
        review.asked,
        review.answered,
        review.stocked,
        review.no_place,
        review.all_taken,
    ];
    for (sum, n) in counts.review.iter_mut().zip(said) {
        *sum += n;
    }
}

/// A day's habit into the seasons' measure (D56, PR 1 ter): its tribe's
/// season counts the day, what was done, the places found bare, and the
/// will and confidence of one who looked.
fn season_habit(
    tally: &mut FireTally,
    (tribe, body): (u8, BodyId),
    (act, bare, at): (Act, u32, u64),
) {
    let noon = tally.noon_of.get(&body).copied();
    let probe = tally
        .seasons
        .entry((tribe, at / tally.ticks_per_season))
        .or_default();
    probe.days += 1;
    probe.bare += bare;
    probe.out += u32::from(act != Act::Nothing);
    if act == Act::Looked {
        probe.looked += 1;
        let (will, explore) = noon.unwrap_or((0, 0));
        probe.lookers_will += u64::from(will);
        probe.lookers_explore += u64::from(explore);
    }
}

/// Reads an evening's tally, a day's habit or a find told at the fire
/// (D56) into the counters and the person's habit; `true` when it was one.
fn counted_news(
    news: &News,
    year: u64,
    people: &mut BTreeMap<BodyId, Person>,
    tally: &mut FireTally,
) -> bool {
    let tribe_of =
        |people: &BTreeMap<BodyId, Person>, body: BodyId| people.get(&body).map_or(0, |p| p.tribe);
    match news {
        News::Judged {
            body,
            activity,
            success,
            ..
        } => {
            let i = usize::from(*activity).min(2);
            let tribe = tribe_of(people, *body);
            let counts = tally.decisions.entry((tribe, year)).or_default();
            let person = people.entry(*body).or_default();
            let mine = person.habit_years.entry(year).or_default();
            if *success {
                counts.successes[i] += 1;
                mine.successes[i] += 1;
            } else {
                counts.failures[i] += 1;
                mine.failures[i] += 1;
            }
            true
        }
        News::Evening {
            by,
            crowded,
            calls_full,
            absent,
            full_told,
            review,
            ..
        } => {
            let tribe = tribe_of(people, *by);
            let counts = tally.decisions.entry((tribe, year)).or_default();
            add_review(counts, review);
            counts.evenings += 1;
            counts.full_told += u32::from(*full_told);
            counts.crowded += crowded;
            counts.calls_full += calls_full;
            counts.absent += absent;
            true
        }
        News::Habit {
            body,
            act,
            kj_percent,
            bare,
            at,
            ..
        } => {
            let i = act_index(*act);
            let counts = tally
                .decisions
                .entry((tribe_of(people, *body), year))
                .or_default();
            counts.days[i] += 1;
            counts.need_percent[i] += u64::from(*kj_percent);
            season_habit(tally, (tribe_of(people, *body), *body), (*act, *bare, *at));
            let counts = tally
                .decisions
                .entry((tribe_of(people, *body), year))
                .or_default();
            counts.bare[i] += bare;
            counts.fed[i] += u32::from(*kj_percent >= 100);
            habit_bilan(tally, *body, i, *kj_percent);
            if tally.aside_now.remove(body) {
                let counts = tally
                    .decisions
                    .entry((tribe_of(people, *body), year))
                    .or_default();
                counts.aside_days[i] += 1;
                counts.aside_fed[i] += u32::from(*kj_percent >= 100);
            }
            let person = people.entry(*body).or_default();
            person.habit[i] += 1;
            person.habit_bare += bare;
            person.last_act = i;
            let year_counts = person.habit_years.entry(year).or_default();
            year_counts.days[i] += 1;
            year_counts.fed[i] += u32::from(*kj_percent >= 100);
            true
        }
        News::Found { body, places, .. } => {
            let tribe = tribe_of(people, *body);
            let person = people.entry(*body).or_default();
            let i = person.last_act;
            person.habit_found += places;
            person.habit_years.entry(year).or_default().found[i] += places;
            tally.decisions.entry((tribe, year)).or_default().found[i] += places;
            true
        }
        _ => false,
    }
}

/// A body named (kind 1) or set aside (kind 0) for `day`: its
/// confidence at the noon before and its band are counted, and it is
/// followed the days after (lot 5b).
fn mark(tally: &mut FireTally, body: BodyId, day: u64, kind: usize) {
    if let Some(&(gather, band)) = tally.noon_band.get(&body) {
        let b = &mut tally.bilan;
        b.before[kind].0 += u64::from(gather);
        b.before[kind].1 += 1;
        b.who[kind][band] += 1;
    }
    tally.marks.entry(body).or_default().push((day, kind));
}

/// The band of a body at noon ([`BANDS`]).
fn band_of(world: &World, content: &Content, body: &sim::Body) -> usize {
    let years = world.age_milli(body) / 1000;
    let mother = body.pregnant().is_some()
        || world
            .bodies()
            .iter()
            .any(|b| b.carried_by() == Some(body.id()) && world.is_infant(b, content));
    if years < 12 {
        0
    } else if years < 16 {
        1
    } else if years >= 60 {
        5
    } else if mother {
        4
    } else if body.sex() == Sex::Female {
        3
    } else {
        2
    }
}

/// A noon of the review's measure (lot 5b): everyone's confidence in
/// gathering and band, and that of the lately named or set aside by the
/// days since.
fn noon_bilan(
    world: &World,
    content: &Content,
    tally: &mut FireTally,
    (id, mind): (BodyId, &Mind),
    day: u64,
) {
    let temper = &content.needs.temperance;
    let Some(body) = world.body(id) else {
        return;
    };
    let gather = temper
        .activity("gather")
        .and_then(|i| mind.confidences(temper).get(i).copied().flatten())
        .unwrap_or(0);
    let band = band_of(world, content, body);
    tally.noon_band.insert(id, (gather, band));
    let b = &mut tally.bilan;
    b.base.0 += u64::from(gather);
    b.base.1 += 1;
    b.who[2][band] += 1;
    if let Some(marks) = tally.marks.get_mut(&id) {
        marks.retain(|&(d, _)| day < d + MARK_DAYS as u64);
        for &(d, kind) in marks.iter() {
            if let Some(since) = day.checked_sub(d) {
                let cell = &mut b.curve[kind][usize::try_from(since).unwrap_or(0)];
                cell.0 += u64::from(gather);
                cell.1 += 1;
            }
        }
    }
}

/// A day's habit by its standing (lot 5b): named, set aside, or its act;
/// why it stopped and what it carried.
fn habit_bilan(tally: &mut FireTally, body: BodyId, act: usize, kj_percent: u32) {
    let standing = if tally.named_now.remove(&body) {
        0
    } else if tally.aside_now.contains(&body) {
        1
    } else {
        // alone, called, joined, looked, nothing
        [4, 3, 2, 5, 6][act.min(4)]
    };
    let (why, at_stop, evening) = tally.stop_now.remove(&body).unwrap_or((0, 0, 0));
    let d = &mut tally.bilan.standing[standing];
    d.days += 1;
    d.why[usize::from(why).min(4)] += 1;
    d.gathered += u64::from(kj_percent);
    d.at_stop += at_stop;
    d.evening += evening;
    if why == sim::brain::STOP_GROUP || why == sim::brain::STOP_NOTHING {
        d.cut_short += at_stop;
    }
}

/// A member of a group on `day` (lot 5b): the day before's groups are
/// compared with the ones before them when a new day starts.
fn group_bilan(tally: &mut FireTally, day: u64, (caller, member): (BodyId, BodyId)) {
    if day != tally.groups_day {
        let groups = std::mem::take(&mut tally.groups);
        let mut mates: BTreeMap<BodyId, (BodyId, BTreeSet<BodyId>)> = BTreeMap::new();
        for (&lead, members) in &groups {
            let all: BTreeSet<BodyId> = members.iter().copied().chain([lead]).collect();
            for &m in &all {
                let others = all.iter().copied().filter(|&o| o != m).collect();
                mates.insert(m, (lead, others));
            }
        }
        let (before_day, before) = &tally.mates_before;
        if *before_day + 1 == tally.groups_day {
            let b = &mut tally.bilan;
            for (m, (lead, now)) in &mates {
                let Some((lead_before, then)) = before.get(m) else {
                    continue;
                };
                let shared = now.intersection(then).count();
                b.stable_permille += (shared * 1000 / now.len().max(1)) as u64;
                b.stable_n += 1;
                if lead != m && lead_before != m {
                    b.followers_n += 1;
                    b.same_caller += u32::from(lead == lead_before);
                }
            }
        }
        tally.mates_before = (tally.groups_day, mates);
        tally.groups_day = day;
    }
    tally.groups.entry(caller).or_default().insert(member);
}

/// The dawns of conception (lot 5b): each fertile woman with a partner
/// in the world, a man ([`observed::Observed::partner`], the other of her
/// latest observed pair; lot 9, step 2), neither with child from before
/// nor carrying an infant: he near and her reserve enough, or what failed.
fn couples_at_dawn(
    world: &World,
    content: &Content,
    observed: &observed::Observed,
    b: &mut BilanProbe,
) {
    let life = &content.needs.life;
    let today = world.today();
    let reach = i32::try_from(life.mate_within_tiles).unwrap_or(i32::MAX);
    for woman in world.bodies() {
        if woman.sex() != Sex::Female || !life.is_fertile(world.age_milli(woman)) {
            continue;
        }
        if woman.pregnant().is_some_and(|p| p.since_day != today) {
            continue;
        }
        if world
            .bodies()
            .iter()
            .any(|b| b.carried_by() == Some(woman.id()))
        {
            continue;
        }
        let Some(partner) = observed
            .partner(woman.id())
            .and_then(|s| world.body(s))
            .filter(|m| m.sex() == Sex::Male)
        else {
            continue;
        };
        let (a, p) = (partner.pos(), woman.pos());
        let apart = (a.x - p.x).abs().max((a.y - p.y).abs()) > reach;
        // Too thin: her reserve leaves her no chance, weak since fertility
        // follows the balance (D49, amended 23 December 2026).
        let thin = sim::life::conceive_chance(woman, &content.needs) == 0;
        b.couples[usize::from(apart) + 2 * usize::from(thin)] += 1;
    }
}

/// A group's end's place in [`DecisionYear::ended`].
fn ended_index(end: GroupEnd) -> usize {
    match end {
        GroupEnd::Home => 0,
        GroupEnd::Bare => 1,
        GroupEnd::Night => 2,
        GroupEnd::Blocked => 3,
    }
}

/// How a group's end is told in the chronicle.
fn ended_how(end: GroupEnd) -> &'static str {
    match end {
        GroupEnd::Home => "comes home, its members carrying what they wanted",
        GroupEnd::Bare => "found the place bare and nothing to go on to",
        GroupEnd::Night => "came apart before night",
        GroupEnd::Blocked => "was barred on the way: the place seen, not reached",
    }
}

/// Reads a piece of news of the way home (D53) into the tribe's year;
/// `true` when it was one. (The marks of seen, not reached it read too
/// are gone with lot 2 of the mental map, 4 December 2026: the
/// obstacles are counted in the map's measures.)
fn way_home_news(
    news: &News,
    year: u64,
    people: &BTreeMap<BodyId, Person>,
    tally: &mut FireTally,
) -> bool {
    match news {
        News::WayRemembered { body, .. } => {
            let tribe = people.get(body).map_or(0, |p| p.tribe);
            tally
                .decisions
                .entry((tribe, year))
                .or_default()
                .ways_remembered += 1;
            true
        }
        News::LostInTheDark { body, .. } => {
            let tribe = people.get(body).map_or(0, |p| p.tribe);
            tally
                .decisions
                .entry((tribe, year))
                .or_default()
                .lost_in_dark += 1;
            true
        }
        News::Fire { body, act, at } => {
            tally.hearth.act(*body, *act, *at);
            true
        }
        News::Night { body, what, at } => {
            if *what == NightLived::WokeCold {
                tally.hearth.woke_cold.insert((*body, {
                    // By the journée of the night's dawn.
                    let per_day = tally.ticks_per_day.max(1);
                    *at / per_day + 1 + u64::from(*at % per_day >= per_day / 2)
                }));
            }
            let tribe = people.get(body).map_or(0, |p| p.tribe);
            let at = match *what {
                NightLived::WokeCold => 0,
                NightLived::AteInTheDark => 1,
                NightLived::Fear { beast, done, bad } => {
                    2 + 4 * usize::from(beast) + 2 * usize::from(bad) + usize::from(!done)
                }
                NightLived::FearHeard => 10,
            };
            tally.decisions.entry((tribe, year)).or_default().night[at] += 1;
            true
        }
        News::HomeWalkStopped {
            body,
            cause,
            remembered,
            ..
        } => {
            let tribe = people.get(body).map_or(0, |p| p.tribe);
            let counts = tally.decisions.entry((tribe, year)).or_default();
            counts.home_walks_stopped[match cause {
                Some(Blockage::Water) => 0,
                Some(Blockage::Rock) => 1,
                Some(Blockage::NoWay) => 4,
                None => 2,
            }] += 1;
            counts.home_walks_stopped[3] += u32::from(*remembered);
            true
        }
        _ => false,
    }
}

/// Reads a piece of the decisions' news (D56) into the counters, the
/// person's habit and the chronicle; `true` when it was one. A call and a
/// look out make a sentence ("at the fire, person 14 calls the others to
/// (656, 208)"; "person 26 says it goes looking"), a group's end another.
fn decision_news(
    news: &News,
    scene: FireScene<'_>,
    (people, chronicle): (&mut BTreeMap<BodyId, Person>, &mut Vec<Entry>),
    tally: &mut FireTally,
) -> bool {
    let tribe_of =
        |people: &BTreeMap<BodyId, Person>, body: BodyId| people.get(&body).map_or(0, |p| p.tribe);
    let mut line = |people: &mut BTreeMap<BodyId, Person>, body: BodyId, what: String| {
        let entry = Entry {
            tick: scene.tick,
            day: scene.day,
            what,
        };
        chronicle.push(entry.clone());
        people.entry(body).or_default().entries.push(entry);
    };
    let side = scene.place_tiles;
    let tile = |key: PlaceKey| (key.0 * side + side / 2, key.1 * side + side / 2);
    match news {
        News::Decided {
            body, act, place, ..
        } => {
            let counts = tally
                .decisions
                .entry((tribe_of(people, *body), scene.year))
                .or_default();
            counts.said[act_index(*act)] += 1;
            match (act, place) {
                (Act::Called, Some(key)) => {
                    let (x, y) = tile(*key);
                    line(
                        people,
                        *body,
                        format!(
                            "at the fire, {} calls the others to ({x}, {y})",
                            name(people, *body)
                        ),
                    );
                }
                (Act::Looked, _) => {
                    line(
                        people,
                        *body,
                        format!("at the fire, {} says it goes looking", name(people, *body)),
                    );
                }
                _ => {}
            }
            true
        }
        News::GroupEnded {
            leader,
            place,
            last_place,
            members,
            followed,
            full,
            left,
            left_home_full,
            end,
            stretch_ticks,
            together,
            waited_ticks,
            ..
        } => {
            let counts = tally
                .decisions
                .entry((tribe_of(people, *leader), scene.year))
                .or_default();
            counts.groups += 1;
            counts.members += members;
            counts.followed += followed;
            counts.full += full;
            counts.left += left;
            counts.left_home_full += left_home_full;
            counts.ended[ended_index(*end)] += 1;
            counts.moved_on += u32::from(place != last_place);
            counts.together += together;
            counts.waited += waited_ticks;
            counts.waited_groups += u32::from(*waited_ticks > 0);
            if *stretch_ticks > 0 {
                counts.stretch.0 += stretch_ticks;
                counts.stretch.1 += 1;
                counts.stretch.2 = counts.stretch.2.max(*stretch_ticks);
            }
            let (x, y) = tile(*place);
            let how = ended_how(*end);
            line(
                people,
                *leader,
                format!(
                    "{}'s group of {members} to ({x}, {y}) {how}",
                    name(people, *leader)
                ),
            );
            true
        }
        News::Evening { .. } | News::Habit { .. } | News::Found { .. } | News::Judged { .. } => {
            counted_news(news, scene.year, people, tally)
        }
        _ => false,
    }
}

/// Reads a piece of the evening's review and questions (D56, PR 1 ter)
/// into the counters and the chronicle; `true` when it was one. A set
/// aside and a question make a sentence ("at the fire, person 14 tells
/// person 9: not with us tomorrow"; "at the fire, person 9 asks person 32
/// where food is and is told (656, 208)"); a follower's day is counted.
fn review_news(
    news: &News,
    scene: FireScene<'_>,
    (people, chronicle): (&mut BTreeMap<BodyId, Person>, &mut Vec<Entry>),
    tally: &mut FireTally,
) -> bool {
    let tribe_of =
        |people: &BTreeMap<BodyId, Person>, body: BodyId| people.get(&body).map_or(0, |p| p.tribe);
    let mut line = |people: &mut BTreeMap<BodyId, Person>, body: BodyId, what: String| {
        let entry = Entry {
            tick: scene.tick,
            day: scene.day,
            what,
        };
        chronicle.push(entry.clone());
        people.entry(body).or_default().entries.push(entry);
    };
    let side = scene.place_tiles;
    let tile = |key: PlaceKey| (key.0 * side + side / 2, key.1 * side + side / 2);
    match news {
        News::Aside {
            leader, body, day, ..
        } => {
            tally.aside_now.insert(*body);
            mark(tally, *body, u64::from(*day), 0);
            line(
                people,
                *body,
                format!(
                    "at the fire, {} tells {}: not with us tomorrow",
                    name(people, *leader),
                    name(people, *body)
                ),
            );
            true
        }
        News::Asked {
            body, of, place, ..
        } => {
            let answer = place.map_or_else(
                || String::from(", who knows no place to tell"),
                |key| {
                    let (x, y) = tile(key);
                    format!(" and is told ({x}, {y})")
                },
            );
            line(
                people,
                *body,
                format!(
                    "at the fire, {} asks {} where food is{answer}",
                    name(people, *body),
                    name(people, *of)
                ),
            );
            true
        }
        News::Named { body, .. } => {
            tally.named_now.insert(*body);
            mark(tally, *body, scene.day, 1);
            true
        }
        News::Stopped {
            body,
            why,
            stop_kj,
            evening_kj,
            need_kj,
            ..
        } => {
            let need = (*need_kj).max(1);
            tally
                .stop_now
                .insert(*body, (*why, stop_kj * 100 / need, evening_kj * 100 / need));
            true
        }
        News::Followed {
            body,
            whom,
            how,
            fed,
            empty,
            kj_percent,
            ..
        } => {
            if *how == sim::brain::FOLLOW_JOINED {
                group_bilan(tally, scene.day, (*whom, *body));
            }
            let counts = tally
                .decisions
                .entry((tribe_of(people, *body), scene.year))
                .or_default();
            let f = &mut counts.follows[usize::from(*how).min(2)];
            f.0 += 1;
            f.1 += u32::from(*fed);
            f.2 += u32::from(*empty);
            f.3 += u64::from(*kj_percent);
            true
        }
        _ => false,
    }
}

/// Reads a piece of the fire's news (D55) into the counters, the rumours
/// and the chronicle; `true` when it was one. A trial told makes a
/// sentence ("at the fire, person 14 says its home moved did it good;
/// person 7 and person 9 believed it"); a place or water told is counted;
/// a rumour dispelled makes a sentence and a rumour.
fn fire_news(
    news: &News,
    scene: FireScene<'_>,
    (people, chronicle): (&mut BTreeMap<BodyId, Person>, &mut Vec<Entry>),
    tally: &mut FireTally,
) -> bool {
    let tribe_of =
        |people: &BTreeMap<BodyId, Person>, body: BodyId| people.get(&body).map_or(0, |p| p.tribe);
    let mut line = |people: &mut BTreeMap<BodyId, Person>, body: BodyId, what: String| {
        let entry = Entry {
            tick: scene.tick,
            day: scene.day,
            what,
        };
        chronicle.push(entry.clone());
        people.entry(body).or_default().entries.push(entry);
    };
    match news {
        News::Told {
            body,
            record,
            camp,
            day: night,
            ..
        } => {
            let tribe = tribe_of(people, *body);
            let night_new = tally.nights_told.insert((*camp, *night));
            let counts = tally.fire.entry((tribe, scene.year)).or_default();
            counts.told += 1;
            counts.nights += u32::from(night_new);
            if let Some(Record::Trial {
                way, after, kept, ..
            }) = scene.brains.memory().get(*record)
            {
                let who = scene
                    .believed
                    .get(&(*record, *body))
                    .map_or(&[][..], Vec::as_slice);
                let what = format!(
                    "at the fire, {} says its {} {}; {}",
                    name(people, *body),
                    way_words(*way, after),
                    if *kept {
                        "did it good"
                    } else {
                        "did it no good"
                    },
                    believed_words(people, who)
                );
                line(people, *body, what);
            }
            true
        }
        News::Heard { body, .. } => {
            tally
                .fire
                .entry((tribe_of(people, *body), scene.year))
                .or_default()
                .heard += 1;
            true
        }
        News::Dispelled {
            body,
            place,
            record,
            from,
            ..
        } => {
            let tribe = tribe_of(people, *body);
            tally.fire.entry((tribe, scene.year)).or_default().dispelled += 1;
            if tally.rumours.len() >= RUMOURS_KEPT {
                return true;
            }
            tally.rumours.push(Rumour {
                day: scene.day,
                tribe,
                body: *body,
                place: *place,
                record: *record,
                from: *from,
            });
            let what = format!(
                "{} finds nothing where {} had said: the place is bare",
                name(people, *body),
                name(people, *from)
            );
            line(people, *body, what);
            true
        }
        _ => false,
    }
}

/// A tribe's food over a year (lot 2, D45), in joules: what came in,
/// what went out, and what it held at the year's start and end: what its
/// living carry and what its people laid that still lies (N1, 10 December
/// 2026: every move names the person, so the stock follows the food
/// wherever it is laid, at a hearth as anywhere).
/// Joules, not kilojoules: a gather of a few grams rounded down to the
/// kilojoule, eaten later as one stack rounded down once, left the
/// balance short, and "lost" went negative (audit of 20 November 2026,
/// F5); counted whole, the flows add up exactly.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Balance {
    /// Held at the year's start: carried by its living, and lying where
    /// its people laid it.
    pub start_j: u64,
    /// Gathered.
    pub gathered_j: u64,
    /// Eaten.
    pub eaten_j: u64,
    /// Spoiled while carried, or where its people laid it.
    pub spoiled_j: u64,
    /// Held at the year's end (or the run's), as at its start.
    pub end_j: u64,
    /// Taken or eaten from another tribe's food lying, or from food nobody
    /// laid (N1).
    pub taken_j: u64,
    /// Its people's food lying, taken or eaten by another tribe (N1).
    pub given_j: u64,
    /// Samples (24 a day) of a living person thin: a person-day is 24.
    pub thin_samples: u64,
    /// Samples of a living person weak.
    pub weak_samples: u64,
    /// Carried by its living at noon, summed over the year's noons (D55:
    /// the stored food, the lead's metric).
    pub noon_sum_j: u64,
    /// The least carried at a noon of the year.
    pub noon_min_j: Option<u64>,
    /// Noons counted.
    pub noons: u64,
}

impl Balance {
    /// A noon's carried food.
    pub fn noon(&mut self, j: u64) {
        self.noon_sum_j += j;
        self.noon_min_j = Some(self.noon_min_j.map_or(j, |m| m.min(j)));
        self.noons += 1;
    }

    /// The mean of the year's noons, in joules; `None` without a noon.
    #[must_use]
    pub fn noon_mean_j(&self) -> Option<u64> {
        (self.noons > 0).then(|| self.noon_sum_j / self.noons)
    }

    /// Counts `grams` of `material` gathered.
    pub fn gathered(&mut self, content: &Content, material: &str, grams: u32) {
        self.gathered_j += joules(content, material, grams);
    }

    /// Counts `grams` of `material` eaten.
    pub fn eaten(&mut self, content: &Content, material: &str, grams: u32) {
        self.eaten_j += joules(content, material, grams);
    }

    /// Counts `grams` of `material` spoiled while carried.
    pub fn spoiled(&mut self, content: &Content, material: &str, grams: u32) {
        self.spoiled_j += joules(content, material, grams);
    }

    /// What is not told by the flows, in joules: 0 when every move of food
    /// is told (N1, 10 December 2026); what remains is a defect to trace.
    pub fn lost_j(&self) -> i64 {
        let flows =
            i128::from(self.start_j) + i128::from(self.gathered_j) + i128::from(self.taken_j)
                - i128::from(self.eaten_j)
                - i128::from(self.spoiled_j)
                - i128::from(self.given_j)
                - i128::from(self.end_j);
        i64::try_from(flows).unwrap_or(i64::MAX)
    }
}

/// The energy of `grams` of `material`, in kilojoules rounded down: 0
/// if it is no food. For the chronicle's words; the balance counts in
/// joules ([`joules`]).
fn kj(content: &Content, material: &str, grams: u32) -> u64 {
    content
        .material(material)
        .and_then(|m| m.food)
        .map_or(0, |food| u64::from(food.energy_kj(grams)))
}

/// The energy of `grams` of `material`, in joules, exact: 0 if it is no
/// food.
fn joules(content: &Content, material: &str, grams: u32) -> u64 {
    content
        .material(material)
        .and_then(|m| m.food)
        .map_or(0, |food| {
            u64::from(grams) * u64::from(food.energy_kj_per_kg)
        })
}

/// Where each thing lay that a body took or ate this tick, by the world's
/// own events (N1: the thing may be gone).
pub(crate) fn lay_of(events: &[Event]) -> BTreeMap<sim::ItemId, Pos> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::ItemRemoved {
                item,
                at,
                by: Some(_),
                ..
            }
            | Event::ItemChanged {
                item,
                at,
                by: Some(_),
                ..
            } => Some((*item, *at)),
            _ => None,
        })
        .collect()
}

/// The food each tribe holds, spoiled or not, in joules: what its living
/// carry ([`reserves`]) and what its people laid that still lies (N1).
fn held(
    world: &World,
    content: &Content,
    people: &BTreeMap<BodyId, Person>,
    lying: &books::Lying,
) -> [u64; 2] {
    let mut out = reserves(world, content, people);
    for (tribe, j) in lying.held().into_iter().enumerate() {
        out[tribe] += j;
    }
    out
}

/// The food each tribe's living carry, spoiled or not, in joules.
/// What a body dead at its work had picked and the books have not
/// counted yet: its work's grams past those counted ahead at a cycle's
/// end (N1, 10 December 2026). A death stops the work without a
/// `WorkStopped` and lays what it picked on the ground as the dead's.
fn picked_by_the_dead(
    world: &World,
    body: BodyId,
    picked_ahead: &mut BTreeMap<BodyId, u32>,
) -> Option<(String, u32)> {
    let ahead = picked_ahead.remove(&body).unwrap_or(0);
    let work = world.fallen(body)?.work()?;
    Some((work.gives.to_string(), work.done_g.saturating_sub(ahead)))
}

fn reserves(world: &World, content: &Content, people: &BTreeMap<BodyId, Person>) -> [u64; 2] {
    let mut out = [0; 2];
    for body in world.bodies() {
        if body.condition().vitality.points() == 0 {
            continue;
        }
        let tribe = people.get(&body.id()).map_or(0, |p| p.tribe);
        out[usize::from(tribe.min(1))] += body
            .inventory()
            .filter_map(|item| world.item(item))
            .map(|item| joules(content, item.material(), item.mass_g()))
            .sum::<u64>();
    }
    out
}

/// The camps of the run's tribes, A first: the map's camp; then, for a
/// second tribe, camp B of the vivarium's zone, on a recipe's map its
/// second start's camp, or on a patch the camp's mirror across the
/// patch's middle.
fn camps(settings: &Settings, map: &Map, recipe: Option<&sim::plan::Recipe>) -> Vec<Pos> {
    let a = map.camp();
    let mut camps = vec![a];
    if settings.tribes >= 2 {
        camps.push(match &settings.world {
            WorldKind::Vivarium | WorldKind::VivariumWide | WorldKind::VivariumHuge => {
                let zone = settings.world.zone().unwrap_or(sim::plan::ZONE_2);
                let (x, y) = zone.tile(zone.camp_b);
                Pos::new(
                    i32::try_from(x).expect("on the map"),
                    i32::try_from(y).expect("on the map"),
                )
            }
            WorldKind::Patch { side } => {
                let last = i32::try_from(*side).expect("small") - 1;
                Pos::new(last - a.x, last - a.y)
            }
            // A recipe's second start (or its first again when it has one).
            WorldKind::Recipe { seed, .. } => {
                let camps = recipe
                    .expect("a recipe's world has its recipe")
                    .camps(*seed)
                    .expect("the recipe's waters checked when it was read");
                let (x, y) = camps.get(1).copied().unwrap_or(camps[0]);
                Pos::new(
                    i32::try_from(x).expect("on the map"),
                    i32::try_from(y).expect("on the map"),
                )
            }
        });
    }
    camps
}

/// "A", "B".
fn tribe_name(tribe: u8) -> char {
    char::from(b'A' + tribe)
}

/// "a woman of 25", "a boy of 7", "an infant girl of 0.5": a person's sex
/// and age in years.
fn describe(sex: Sex, age_milli: u64) -> String {
    let years = age_milli / 1000;
    let noun = match (sex, years) {
        (Sex::Female, 0..=1) => "an infant girl",
        (Sex::Male, 0..=1) => "an infant boy",
        (Sex::Female, 2..=13) => "a girl",
        (Sex::Male, 2..=13) => "a boy",
        (Sex::Female, _) => "a woman",
        (Sex::Male, _) => "a man",
    };
    if years < 2 {
        format!("{noun} of {}.{}", years, age_milli % 1000 / 100)
    } else {
        format!("{noun} of {years}")
    }
}

/// "Kana (3)": a person's name and its number (D72); "person 3" when it
/// has none (a content without the peoples' sounds).
fn name(people: &BTreeMap<BodyId, Person>, id: BodyId) -> String {
    match people.get(&id).map(|p| p.name.as_str()) {
        Some(name) if !name.is_empty() => format!("{name} ({})", id.0),
        _ => format!("person {}", id.0),
    }
}

/// A body's own name spelled (D72), empty when it has none.
pub(crate) fn spelled(world: &World, content: &Content, id: BodyId) -> String {
    world
        .body(id)
        .and_then(|b| content.names.spell(b.names().own))
        .unwrap_or_default()
}

/// The people now, and each one's gauges into its page.
fn sample(world: &World, content: &Content, people: &mut BTreeMap<BodyId, Person>) -> Sample {
    let tick = world.tick().0;
    let needs = &content.needs;
    let (mut alive, mut hunger, mut thirst, mut fatigue) = (0_u32, 0_u32, 0_u32, 0_u32);
    let mut alive_by_tribe = [0_u32; 2];
    let (mut thin_by_tribe, mut weak_by_tribe) = ([0_u32; 2], [0_u32; 2]);
    let mut reserve_sum = [0_u32; 2];
    for body in world.bodies() {
        let condition = body.condition();
        if condition.vitality.points() == 0 {
            continue;
        }
        alive += 1;
        let tribe = people.get(&body.id()).map_or(0, |p| p.tribe);
        let t = usize::from(tribe.min(1));
        alive_by_tribe[t] += 1;
        thin_by_tribe[t] += u32::from(condition.is_thin(needs));
        weak_by_tribe[t] += u32::from(condition.is_weak(needs));
        // Against its own whole reserve, full at 100 (a woman's is larger
        // than a man's since D47's amendment of 25 November 2026).
        let reserve = u32::try_from(
            condition.reserve_left_j(needs) * 100 / condition.reserve_j(needs).max(1),
        )
        .expect("a percent");
        reserve_sum[t] += reserve;
        hunger += condition.hunger.points();
        thirst += condition.thirst.points();
        fatigue += condition.fatigue.points();
        let liver = condition.liver_j(needs).max(1);
        people.entry(body.id()).or_default().hunger_signals.push((
            tick,
            u32::try_from(condition.hunger_felt(needs) / 1000).unwrap_or(100),
            u32::try_from(condition.exhaustion_felt(needs) / 1000).unwrap_or(100),
            condition.ketosis / 10_000,
            u32::try_from(liver.saturating_sub(condition.sugar_lack_j) * 100 / liver).unwrap_or(0),
            condition.sated(),
        ));
        people.entry(body.id()).or_default().gauges.push((
            tick,
            condition.vitality.points(),
            condition.hunger.points(),
            condition.thirst.points(),
            condition.fatigue.points(),
            reserve,
        ));
    }
    let mean = |sum: u32| sum.checked_div(alive).unwrap_or(0);
    let reserve_by_tribe =
        [0, 1].map(|t| reserve_sum[t].checked_div(alive_by_tribe[t]).unwrap_or(0));
    Sample {
        tick,
        alive,
        alive_by_tribe,
        thin_by_tribe,
        weak_by_tribe,
        reserve_by_tribe,
        hunger: mean(hunger),
        thirst: mean(thirst),
        fatigue: mean(fatigue),
    }
}

/// The map as a picture: one pixel a few tiles, so the picture is at
/// most 512 px a side; the terrain under the pixel's centre, the camp in
/// red, the living in white, the dead in black.
/// The trees and plants bearing food on a map (lab 6): per chunk with
/// any, how many bear something in each season, and its most common kinds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bearers {
    /// The kinds of tree and plant bearing food, in the order first met.
    pub kinds: Vec<String>,
    /// Per chunk with a bearer: its position, the bearers in season in
    /// spring, summer, autumn and winter, and its three most common kinds
    /// (an index into `kinds`, and how many).
    pub cells: Vec<BearerCell>,
}

/// A chunk of the food map: its column and row, the bearers in season in
/// each of the four seasons, and its most common kinds `(kind, count)`.
pub type BearerCell = (i32, i32, [u32; 4], Vec<(usize, u32)>);

/// The ground's height over a map (lab 6): one value every `cell` tiles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Relief {
    /// Tiles a value.
    pub cell: u32,
    /// Values a row and rows.
    pub size: (u32, u32),
    /// Whether the map has heights (the vivarium's world does; a patch has
    /// none, and its values are 0).
    pub known: bool,
    /// Decimetres above the sea, row by row from the north-west.
    pub dm: Vec<i16>,
}

/// Every value of `content/needs.ron` by its path in the file: an object
/// is walked into (`trials.trial_days`, a season's value
/// `night_from_percent.winter`), a number, a text or a list is a value.
/// The switches of the audit of wakes (26 November 2026) at the rule
/// before, each step's: the control run of `--old-wakes`.
fn old_wakes(needs: &mut sim::content::Needs) {
    needs.thought.wake_on_interrupt = true;
    needs.thought.wake_asleep = true;
    needs.decisions.behind_glance = false;
    needs.pooling.young_seen = false;
    needs.temperance.kin_seen = false;
}

fn factors_of(content: &Content) -> Vec<(String, serde_json::Value)> {
    fn walk(prefix: &str, value: serde_json::Value, out: &mut Vec<(String, serde_json::Value)>) {
        match value {
            serde_json::Value::Object(fields) => {
                for (key, item) in fields {
                    let path = if prefix.is_empty() {
                        key
                    } else {
                        format!("{prefix}.{key}")
                    };
                    walk(&path, item, out);
                }
            }
            serde_json::Value::Array(items) if items.iter().any(serde_json::Value::is_object) => {
                out.push((
                    prefix.to_owned(),
                    serde_json::Value::String(serde_json::Value::Array(items).to_string()),
                ));
            }
            other => out.push((prefix.to_owned(), other)),
        }
    }
    let mut out = Vec::new();
    walk(
        "",
        serde_json::to_value(&content.needs).unwrap_or_default(),
        &mut out,
    );
    out
}

/// Which seasons each kind bears something in: a crop is in season in a
/// season when it is on some day of it, in the world's second year.
fn seasons_of_kinds(
    crops: &[sim::crops::Crop],
    calendar: &Calendar,
) -> BTreeMap<String, [bool; 4]> {
    let per_year = u64::from(calendar.days_per_cycle()).max(1);
    let per_day = calendar.ticks_per_day();
    let mut out: BTreeMap<String, [bool; 4]> = BTreeMap::new();
    for crop in crops {
        let seasons = out.entry(crop.on.clone()).or_insert([false; 4]);
        for day in 0..per_year {
            let tick = sim::time::Tick((per_year + day) * per_day + per_day / 2);
            if sim::crops::in_season(crop, calendar, tick).is_some() {
                seasons[usize::try_from(day * 4 / per_year).unwrap_or(3).min(3)] = true;
            }
        }
    }
    out
}

/// Chunks around the tribes' noons the food map covers: the land they
/// walked and so many chunks around it.
pub const BEARERS_MARGIN_CHUNKS: u32 = 2;

/// The food map (lab 6): the bearers of the chunks the tribes' living
/// stood in at some noon, and [`BEARERS_MARGIN_CHUNKS`] around, placed as
/// the world places them for the bodies and counted by season; once,
/// after the run. The whole vivarium's world would cost some 45 s a run
/// on one thread (4,600 chunks); the land around the tribes, a few.
fn bearers_map(
    world: &World,
    crops: &[sim::crops::Crop],
    presence: &BTreeMap<(u8, u64), Presence>,
    rings: &BTreeSet<(u32, u32)>,
    land: &mut land_food::Measure,
) -> Bearers {
    let seasons = seasons_of_kinds(crops, world.calendar());
    let map = world.map();
    let side = sim::map::CHUNK_SIZE;
    let (columns, rows) = (map.width().div_ceil(side), map.height().div_ceil(side));
    let mut chunks: BTreeSet<(u32, u32)> = BTreeSet::new();
    for &(cx, cy) in presence.values().flat_map(BTreeMap::keys) {
        let (x, y) = (
            cx * PRESENCE_CELL_TILES / side,
            cy * PRESENCE_CELL_TILES / side,
        );
        let m = BEARERS_MARGIN_CHUNKS;
        for ny in y.saturating_sub(m)..=(y + m).min(rows.saturating_sub(1)) {
            for nx in x.saturating_sub(m)..=(x + m).min(columns.saturating_sub(1)) {
                chunks.insert((ny, nx));
            }
        }
    }
    let mut out = Bearers::default();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    {
        // The land's food (25 November 2026) is measured on the food map's
        // chunks and around the camps, each chunk placed once.
        // The whole map's grid (24 December 2026) reads every chunk; the
        // land measured stays the food map's chunks and the rings.
        for (cy, cx) in (0..rows).flat_map(|cy| (0..columns).map(move |cx| (cy, cx))) {
            let (x, y) = (
                i32::try_from(cx).expect("a small map"),
                i32::try_from(cy).expect("a small map"),
            );
            let here = world.bearers_in(sim::map::ChunkPos::new(x, y));
            let measured = chunks.contains(&(cy, cx)) || rings.contains(&(cy, cx));
            land.add(world, (cx, cy), &here, measured);
            if !measured {
                continue;
            }
            if here.is_empty() || !chunks.contains(&(cy, cx)) {
                continue;
            }
            let mut by_season = [0_u32; 4];
            let mut by_kind: BTreeMap<usize, u32> = BTreeMap::new();
            for i in 0..here.len() {
                let kind: &str = here.kind(i);
                let next = index.len();
                let i = *index.entry(kind.to_owned()).or_insert_with(|| {
                    out.kinds.push(kind.to_owned());
                    next
                });
                *by_kind.entry(i).or_insert(0) += 1;
                if let Some(s) = seasons.get(kind) {
                    for (n, on) in by_season.iter_mut().zip(s) {
                        *n += u32::from(*on);
                    }
                }
            }
            let mut kinds: Vec<(usize, u32)> = by_kind.into_iter().collect();
            kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            kinds.truncate(3);
            out.cells.push((x, y, by_season, kinds));
        }
    }
    out
}

/// The ground's height every `cell` tiles, read at each cell's middle.
fn relief_of(map: &Map, cell: u32) -> Relief {
    let cell = cell.max(1);
    let size = (map.width().div_ceil(cell), map.height().div_ceil(cell));
    let mut dm = Vec::with_capacity(usize::try_from(size.0 * size.1).unwrap_or(0));
    let mut known = false;
    for y in 0..size.1 {
        for x in 0..size.0 {
            let at = Pos::new(
                i32::try_from((x * cell + cell / 2).min(map.width() - 1)).expect("fits"),
                i32::try_from((y * cell + cell / 2).min(map.height() - 1)).expect("fits"),
            );
            let h = map.elevation(at);
            known |= h.is_some();
            dm.push(h.unwrap_or(0));
        }
    }
    Relief {
        cell,
        size,
        known,
        dm,
    }
}

/// The picture's scale (tiles a point) and size (points) for `map`.
fn picture_size(map: &Map) -> (u32, u32, u32) {
    let scale = map.width().max(map.height()).div_ceil(512).max(1);
    (
        scale,
        map.width().div_ceil(scale),
        map.height().div_ceil(scale),
    )
}

/// The terrain under each point of the picture, row by row: a ford if
/// any tile under the point is one, else water if any is, else the map's
/// tile at the point's middle; `None` off the map. Before 8 December 2026
/// the middle tile alone: a river 10 to 20 m wide running aslant drew as
/// steps joined by a corner and cut through where none was (map C′, 12 m
/// a point). A pure function of the map, kept with its land
/// ([`lands::keep_picture`]): read whole, it makes every chunk of the map
/// (some 3.5 minutes on the huge world).
fn picture_terrain(map: &Map) -> Vec<Option<Terrain>> {
    let (scale, w, h) = picture_size(map);
    let mut out = Vec::with_capacity(usize::try_from(w * h).expect("a small picture"));
    let tile = |x: u32, y: u32| {
        map.get(Pos::new(
            i32::try_from(x).expect("fits"),
            i32::try_from(y).expect("fits"),
        ))
    };
    for py in 0..h {
        for px in 0..w {
            let (x0, y0) = (px * scale, py * scale);
            let mut wet = None;
            for y in y0..(y0 + scale).min(map.height()) {
                for x in x0..(x0 + scale).min(map.width()) {
                    match tile(x, y) {
                        Some(Terrain::Ford) => wet = Some(Terrain::Ford),
                        Some(Terrain::Water) if wet.is_none() => wet = Some(Terrain::Water),
                        _ => {}
                    }
                }
            }
            out.push(wet.or_else(|| tile(x0 + scale / 2, y0 + scale / 2)));
        }
    }
    out
}

/// The run's picture of the map, its `terrain` under each point
/// ([`picture_terrain`]), with the camps and the bodies.
fn picture(world: &World, camps: &[Pos], terrain: &[Option<Terrain>]) -> (Vec<u8>, u32) {
    let map = world.map();
    let (scale, w, h) = picture_size(map);
    let mut rgb = vec![0_u8; usize::try_from(w * h * 3).expect("a small picture")];
    let at = |x: u32, y: u32| usize::try_from((y * w + x) * 3).expect("in the picture");
    for py in 0..h {
        for px in 0..w {
            let here = terrain[usize::try_from(py * w + px).expect("in the picture")];
            let colour = match here {
                Some(Terrain::Grass) => [120, 160, 70],
                Some(Terrain::Forest) => [50, 100, 45],
                Some(Terrain::Water) => [60, 110, 170],
                Some(Terrain::Ford) => [120, 150, 180],
                Some(Terrain::Brook) => [90, 140, 190],
                Some(Terrain::Rock) => [130, 125, 115],
                _ => [40, 40, 40],
            };
            rgb[at(px, py)..at(px, py) + 3].copy_from_slice(&colour);
        }
    }
    let mut dot = |pos: Pos, colour: [u8; 3], size: u32| {
        let (cx, cy) = (
            u32::try_from(pos.x).unwrap_or(0) / scale,
            u32::try_from(pos.y).unwrap_or(0) / scale,
        );
        for dy in 0..size {
            for dx in 0..size {
                let (x, y) = (cx + dx, cy + dy);
                if x < w && y < h {
                    rgb[at(x, y)..at(x, y) + 3].copy_from_slice(&colour);
                }
            }
        }
    };
    for &camp in camps {
        dot(camp, [220, 40, 40], 3);
    }
    for body in world.bodies() {
        let dead = body.condition().vitality.points() == 0;
        dot(
            body.pos(),
            if dead { [0, 0, 0] } else { [255, 255, 255] },
            2,
        );
    }
    (png::encode(w, h, &rgb), scale)
}

impl Report {
    /// The food, year by year and tribe by tribe (lot 2's measure).
    fn food_table(&self) -> String {
        let mut h = String::from(
            "<h2>The food, year by year</h2><p>In kilojoules (a person needs about 10,000 a day). Carried: what the tribe's living carry. Lost: what the flows do not tell, left on the ground by the dead. Days thin and weak: person-days under half and under a fifth of the fat reserve.</p>\
<table><tr><th>Tribe</th><th>Year</th><th>Carried at the start</th><th>Gathered</th><th>Eaten</th><th>Spoiled</th><th>Carried at the end</th><th>Lost</th><th>Days thin</th><th>Days weak</th></tr>",
        );
        for (&(tribe, year), b) in &self.food {
            let days = |samples: u64| {
                let tenths = samples * 10 / 24;
                format!("{}.{}", tenths / 10, tenths % 10)
            };
            let _ = write!(
                h,
                "<tr><td>{}</td><td>{year}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                tribe_name(tribe),
                b.start_j / 1000,
                b.gathered_j / 1000,
                b.eaten_j / 1000,
                b.spoiled_j / 1000,
                b.end_j / 1000,
                b.lost_j() / 1000,
                days(b.thin_samples),
                days(b.weak_samples)
            );
        }
        h.push_str("</table>");
        h
    }

    /// The part of the report that depends on the settings alone: the
    /// same settings give the same text, byte for byte.
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    pub fn fixed(&self) -> String {
        let s = &self.settings;
        let calendar = self.calendar();
        let days_per_year = f64::from(calendar.days_per_cycle());
        let mut h = String::new();
        let world = s.world.describe();
        let _ = write!(
            h,
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Vivarium — {world}, seed {}, {} people, {} days</title>\
<style>body{{font:15px/1.4 system-ui,sans-serif;margin:24px;max-width:1100px;color:#222}}h1,h2{{font-weight:600}}\
table{{border-collapse:collapse}}td,th{{padding:2px 10px;text-align:left;border-bottom:1px solid #ddd}}\
.chronicle td:first-child{{white-space:nowrap;color:#666}}details{{margin:6px 0}}summary{{cursor:pointer}}\
.factors li{{margin:2px 0}}img.map{{image-rendering:pixelated;border:1px solid #999}}</style></head><body>",
            s.seed, s.people, s.days
        );
        let _ = write!(h, "<h1>Vivarium — {world}</h1>");
        let deaths = self.people.values().filter(|p| p.death.is_some()).count();
        let alive = self.samples.last().map_or(0, |last| last.alive);
        let _ = write!(
            h,
            "<p>Seed {}, {} people born at each of {} camp(s), {} game days ({} ticks). At the end: {alive} alive, {deaths} dead.</p>",
            s.seed,
            s.people,
            self.camps.len(),
            s.days,
            self.ticks
        );
        let _ = write!(
            h,
            "<h2>The factors</h2><ul class=\"factors\">\
<li><b>Cadence</b>: {} tick(s) a game second (the game runs at {}), the day {} ticks long. The needs and the gathering are worked out by the game day and hour, so they do not depend on it; but a thought takes a tick and a refused act costs one, so the outcome moves with the cadence (20 November 2026, F2): judge at the game's.</li>\
<li><b>The world</b>: {world}, {} × {} tiles of 1 m; {}.</li>\
<li><b>The year</b>: {} days of {} game seconds (a day of the game is two hours of its clock), four seasons.</li>\
<li><b>The brain</b>: {}.</li>\
<li><b>The trials</b> (D50): {}.</li>\
<li><b>Life</b> (D49): on, as in every vivarium world and never in the game: women conceive, people couple and die of illness and old age, by content/needs.ron's life section; {}{}.</li>\
<li><b>The food</b>: the crops of content/crops.ron (D45), on the trees and plants in their season, more some years than others, whole again the next year; gathered by hand at their rate an hour; spoiled after their days. Hunger is the appetite on a fat reserve (D46): the reserve spent, the body starves.</li>\
<li><b>The needs</b> (content/needs.ron, points of 100 a game day): {}.</li></ul>",
            s.ticks_per_second,
            Calendar::DEFAULT_TICKS_PER_SECOND,
            calendar.ticks_per_day(),
            self.map_side.0,
            self.map_side.1,
            self.camps_words(),
            calendar.days_per_cycle(),
            calendar.seconds_per_day(),
            if s.brain {
                "the minimal one (sim::brain): it thinks only when something changes for its body, drinks when thirst passes 50 (wakes for it past 80); when it feels a hunger (its day's, or its fat's: lot S2) it eats what it carries, else the food it saw, else goes to the place it knows bearing food worth most and picks a tree or plant there, chosen once an hour; by day it gathers until it carries its store (three days of food, 30,000 kJ, by default); goes looking when it knows no place (for food: by day, and only when something is ripe somewhere), goes home at night and sleeps within 6 tiles of the camp (or sleeps out, if that is its way); it remembers the drinking places, the food and the places where it saw trees and plants bearing food (corners of place_tiles, not bushes), seen within plant_sight_tiles. Its ways (how far a plant is worth going, whether it sleeps out, how much it stores, where home is) are its own, D50"
            } else {
                "none (the control run): the people stand where they were born"
            },
            if s.trials && s.brain {
                "on: a body in distress (hungry or thirsty at nightfall, or a day without a gather) for content/needs.ron's trial_after_days running may try one way moved by one step, with a daily chance by its will, and with nothing wrong the bold seldom search for better all the same (calm_try_permille_by_will); after trial_days the world has judged on every distress (kept if nothing worsened and one thing improved over gathered a day, thin days, thirsty days and cold nights, else reverted); a home trial goes to the place or grove of its notebook where its own body would fare best (food gathered and water drunk there, less the hunger, thirst and cold its nights left and what walking cost, every need counted alike), lived for the days its will asks, else no home trial that day; at night at the camp a body may copy one way from the camp-mate who fared best lately (the fewest days of distress, gathered kJ breaking ties), the more readily the greater that mate's will, a copy losing a step at times; children follow their mother's home every night"
            } else {
                "off (the control run, --no-trials): nobody tries nor copies anything"
            },
            match s.start {
                Start::Pyramid => {
                    "the start is a band with an age pyramid (the life lot): some 44 % under sixteen, two infants each in its mother's arms, adults of every age and a few old, couples close in age wed, the youngest grown unwed, each child with its mother and her spouse, reserves drawn from 45 to 90 % of full, three in eight of the wed fertile women nursing no infant with child"
                }
                Start::Founders => {
                    "the start is the founders' (lot 3 C): the departure pairs the grown by the sim's own rule and gives the children a mother and a father among the camp's couples, every reserve full"
                }
            },
            if s.fed {
                "; <b>food without limit</b>: hunger a day is 0, nobody grows thin or weak, so the births are read apart from the food"
            } else {
                ""
            },
            self.rates
                .iter()
                .map(|(name, rate)| format!("{name} {rate}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let _ = write!(
            h,
            "<h2>The map</h2><p>One pixel is {} tile{}; the camp red, the living white, the dead black.</p><img class=\"map\" alt=\"the map\" src=\"data:image/png;base64,{}\">",
            self.map_scale,
            if self.map_scale == 1 { "" } else { "s" },
            png::base64(&self.map_png)
        );
        h.push_str(&self.settlements_section());
        h.push_str(&self.campements.section());
        h.push_str(&self.reach_section());
        h.push_str("<h2>The curves</h2>");
        h.push_str(&self.curves());
        h.push_str(&self.food_table());
        h.push_str(&self.hands_section());
        h.push_str(&self.tribes_table());
        h.push_str(&self.ages_table());
        let _ = write!(
            h,
            "<h2>The chronicle</h2><p>{} lines.</p><table class=\"chronicle\">",
            self.chronicle.len()
        );
        for entry in &self.chronicle {
            let _ = write!(
                h,
                "<tr><td>day {} · tick {}</td><td>{}</td></tr>",
                entry.day,
                entry.tick,
                escape(&entry.what)
            );
        }
        h.push_str("</table>");
        h.push_str(&self.families_html());
        let _ = write!(
            h,
            "<p class=\"note\">One game year is {days_per_year} days; the speed below counts years of game a minute of wall clock.</p>"
        );
        h
    }

    /// The day (from 1) of `tick`.
    fn day_of(&self, tick: u64) -> u64 {
        tick / self.ticks_per_day().max(1) + 1
    }

    /// The day (from 1) a person was born on, 1 for those born before the
    /// world.
    fn birth_day(person: &Person) -> u64 {
        u64::try_from(person.born_day + 1).unwrap_or(0).max(1)
    }

    /// The day (from 1) a person died on, if it did.
    fn death_day(&self, person: &Person) -> Option<u64> {
        person.death.map(|(tick, ..)| self.day_of(tick))
    }

    /// Whether a person is alive at the end of `day`.
    fn alive_on(&self, person: &Person, day: u64) -> bool {
        Self::birth_day(person) <= day && self.death_day(person).is_none_or(|d| d > day)
    }

    /// How old a person is at the end of `day` (from 1), in age-years.
    fn years_on(&self, person: &Person, day: u64) -> u64 {
        self.age_milli(person, i64::try_from(day).unwrap_or(i64::MAX) - 1) / 1000
    }

    /// The day (from 1) a person turns `years` age-years.
    fn birthday(&self, person: &Person, years: i64) -> u64 {
        let per_year = i64::from(self.calendar().days_per_age_year());
        u64::try_from(person.born_day + years * per_year + 1).unwrap_or(0)
    }

    /// The last day of the run (from 1).
    fn last_day(&self) -> u64 {
        u64::from(self.settings.days).max(1)
    }

    /// A person's living partner at the end of `day`, if any: its last
    /// by then ([`Person::partners`]), when that one is alive.
    fn partner_on(&self, person: &Person, day: u64) -> Option<BodyId> {
        person
            .partners
            .iter()
            .rev()
            .find(|(d, _)| *d <= day)
            .map(|(_, s)| *s)
            .filter(|s| self.people.get(s).is_some_and(|sp| self.alive_on(sp, day)))
    }

    /// Whether two people are kin too near to couple (D49): parent and
    /// child, or siblings, half-siblings included.
    fn kin(a: (BodyId, &Person), b: (BodyId, &Person)) -> bool {
        let parent = |p: BodyId, c: &Person| c.mother == Some(p) || c.father == Some(p);
        let share = |x: Option<BodyId>, y: Option<BodyId>| x.is_some() && x == y;
        parent(a.0, b.1)
            || parent(b.0, a.1)
            || share(a.1.mother, b.1.mother)
            || share(a.1.father, b.1.father)
    }

    /// The families (lot 3 C, D41): a couple and its children under
    /// sixteen, named by the mother; a single adult a family of one. A
    /// child is in its mother's family until sixteen, then in its own; a
    /// man joins his wife's when he marries and stays in it widowed; a
    /// woman of sixteen heads her own. Worked out from the people.
    #[must_use]
    pub fn families(&self) -> BTreeMap<BodyId, Family> {
        let mut families: BTreeMap<BodyId, Family> = BTreeMap::new();
        for (&id, person) in &self.people {
            let start = if person.born_in_run {
                Self::birth_day(person)
            } else {
                1
            };
            let sixteen = self.birthday(person, 16);
            let woman = person.sex == Some(Sex::Female);
            let end = self.death_day(person);
            let last = end.unwrap_or(self.last_day());
            // The head of its first family, and how it came.
            let (mut head, mut arrived) = if start < sixteen {
                (
                    person.mother.unwrap_or(id),
                    if person.born_in_run {
                        Arrival::Born
                    } else {
                        Arrival::Start
                    },
                )
            } else if woman {
                (id, Arrival::Start)
            } else {
                let wife = person
                    .partners
                    .first()
                    .filter(|(day, _)| *day == start)
                    .map(|(_, s)| *s);
                (wife.unwrap_or(id), Arrival::Start)
            };
            let mut from = start;
            // Its moves: sixteen, then each coupling, in the order of the days.
            let mut moves: Vec<(u64, Option<BodyId>)> = Vec::new();
            if sixteen > start && sixteen <= last {
                moves.push((sixteen, None));
            }
            for &(day, spouse) in &person.partners {
                if day > start && day <= last {
                    moves.push((day, Some(spouse)));
                }
            }
            moves.sort_by_key(|&(day, spouse)| (day, spouse.is_some()));
            for (day, spouse) in moves {
                let (next, leaving, coming) = match spouse {
                    None => (id, Leaving::Grown, Arrival::Grown),
                    Some(s) if woman => (id, Leaving::Married(s), Arrival::Married(s)),
                    Some(s) => (s, Leaving::Married(s), Arrival::Married(s)),
                };
                if next == head {
                    continue;
                }
                families.entry(head).or_default().members.push(Membership {
                    who: id,
                    from_day: from,
                    arrived,
                    until: Some((day, leaving)),
                });
                head = next;
                arrived = coming;
                from = day;
            }
            families.entry(head).or_default().members.push(Membership {
                who: id,
                from_day: from,
                arrived,
                until: end.map(|day| (day, Leaving::Died)),
            });
        }
        for (&head, family) in &mut families {
            family.tribe = self.people.get(&head).map_or(0, |p| p.tribe);
            family.members.sort_by_key(|m| (m.who, m.from_day));
            family.lines = self.family_lines(head, &family.members);
        }
        families
    }

    /// A family's lines, in order: who came and how, who was born, lost a
    /// child, was weaned, left and why, died and of what.
    fn family_lines(&self, head: BodyId, members: &[Membership]) -> Vec<Entry> {
        let per_day = self.ticks_per_day();
        let mut lines: Vec<Entry> = Vec::new();
        let line = |day: u64, what: String| Entry {
            tick: day.saturating_sub(1) * per_day,
            day,
            what,
        };
        for m in members {
            let Some(person) = self.people.get(&m.who) else {
                continue;
            };
            let who = name(&self.people, m.who);
            let what = match m.arrived {
                Arrival::Start => format!(
                    "{who}, {}, at the start",
                    person
                        .sex
                        .map_or_else(String::new, |sex| describe(sex, self.age_milli(person, 0)))
                ),
                Arrival::Born => format!(
                    "{who}, {}, is born to {} and {}",
                    match person.sex {
                        Some(Sex::Male) => "a boy",
                        _ => "a girl",
                    },
                    person
                        .mother
                        .map_or_else(|| "nobody".to_owned(), |m| name(&self.people, m)),
                    person
                        .father
                        .map_or_else(|| "nobody".to_owned(), |f| name(&self.people, f))
                ),
                Arrival::Grown => format!("{who} turns 16 and founds this family"),
                Arrival::Married(s) if s == head => {
                    format!("{who} marries {} and joins", name(&self.people, s))
                }
                Arrival::Married(s) => format!(
                    "{who} marries {} and heads this family",
                    name(&self.people, s)
                ),
            };
            lines.push(line(m.from_day, what));
            let until = m.until.map_or(self.last_day(), |(day, _)| day);
            for &day in person
                .lost
                .iter()
                .filter(|d| (m.from_day..=until).contains(d))
            {
                lines.push(line(day, format!("{who} loses the child she carried")));
            }
            for entry in person.entries.iter().filter(|e| {
                (m.from_day..=until).contains(&e.day)
                    && (e.what.contains("is weaned")
                        || e.what.contains("is taken by")
                        || e.what.contains("is left alone"))
            }) {
                lines.push(entry.clone());
            }
            match m.until {
                Some((day, Leaving::Grown)) => {
                    lines.push(line(
                        day,
                        format!("{who} turns 16 and leaves for a family of its own"),
                    ));
                }
                Some((day, Leaving::Married(s))) => {
                    lines.push(line(
                        day,
                        format!(
                            "{who} marries {} and leaves for the family of {}",
                            name(&self.people, s),
                            name(&self.people, s)
                        ),
                    ));
                }
                Some((day, Leaving::Died)) => {
                    let (tick, cause, at) = person.death.expect("died");
                    lines.push(Entry {
                        tick,
                        day,
                        what: format!(
                            "{who} dies {} at ({}, {}), {}",
                            cause_words(cause),
                            at.x,
                            at.y,
                            describe(
                                person.sex.unwrap_or(Sex::Male),
                                self.age_milli(person, i64::try_from(day).unwrap_or(0) - 1)
                            )
                        ),
                    });
                }
                None => {}
            }
        }
        lines.sort_by_key(|e| e.tick);
        lines
    }

    /// What `tribe` found over the run (D50 b): its trials, those kept and
    /// its copies, by the kind of the step.
    #[must_use]
    pub fn found(&self, tribe: u8) -> Found {
        let mut found = Found::default();
        for t in self.trials.iter().filter(|t| t.tribe == tribe) {
            let i = STEPS
                .iter()
                .position(|s| *s == t.step)
                .expect("one of seven");
            let band = t.will.map(will_band);
            match t.told {
                Told::Trying => {
                    found.tried[i] += 1;
                    found.heard_trials += u32::from(t.heard);
                    if let Some(b) = band {
                        found.by_will[b].0 += 1;
                    }
                }
                Told::Tried(kept) => {
                    found.kept[i] += u32::from(kept);
                    if let Some(b) = band {
                        found.by_will[b].1 += u32::from(kept);
                    }
                }
                Told::Copied => {
                    found.copied[i] += 1;
                    found.heard_copies += u32::from(self.settings.fire);
                }
            }
        }
        // Every rumour of the run, from the years' counts: `rumours` keeps
        // only the first `RUMOURS_KEPT`.
        found.dispelled = self
            .fire
            .iter()
            .filter(|((t, _), _)| *t == tribe)
            .map(|(_, f)| f.dispelled)
            .sum();
        found
    }

    /// Each tribe's years in numbers (lot 3 C).
    #[must_use]
    pub fn years(&self) -> Vec<Year> {
        let per_year = u64::from(self.calendar().days_per_cycle());
        let last = self.last_day();
        let count = last.div_ceil(per_year);
        let people = |tribe: u8| self.people.iter().filter(move |(_, p)| p.tribe == tribe);
        let mut out = Vec::new();
        for tribe in 0..u8::try_from(self.camps.len()).unwrap_or(1) {
            for year in 1..=count {
                let before = (year - 1) * per_year;
                let end = (year * per_year).min(last);
                let alive = |day: u64| {
                    u32::try_from(people(tribe).filter(|(_, p)| self.alive_on(p, day)).count())
                        .unwrap_or(u32::MAX)
                };
                let mut y = Year {
                    tribe,
                    year,
                    population: alive(end),
                    population_before: if year == 1 { alive(1) } else { alive(before) },
                    ..Year::default()
                };
                for (_, p) in people(tribe) {
                    let born = Self::birth_day(p);
                    if p.born_in_run && born > before && born <= end {
                        y.births += 1;
                        if let Some(earlier) = p
                            .mother
                            .and_then(|m| self.people.get(&m))
                            .map(|m| m.children.iter().filter_map(|c| self.people.get(c)))
                            .and_then(|children| {
                                children.map(Self::birth_day).filter(|&d| d < born).max()
                            })
                        {
                            y.intervals_days.push(born - earlier);
                        }
                    }
                    if let Some((tick, cause, _)) = p.death {
                        let day = self.day_of(tick);
                        if day > before && day <= end {
                            if let Some(i) = DEATHS.iter().position(|&c| c == cause) {
                                y.deaths[i] += 1;
                            }
                            if cause == Death::Starved {
                                y.hunger_seasons.push(self.season_name(tick));
                            }
                        }
                    }
                    if p.born_in_run {
                        let fifteen = self.birthday(p, 15);
                        if fifteen <= end {
                            y.fifteen.1 += 1;
                            y.fifteen.0 += u32::from(self.alive_on(p, fifteen));
                        }
                    }
                }
                // The fertile women without a possible spouse at the year's end.
                for (&id, w) in people(tribe) {
                    if w.sex != Some(Sex::Female)
                        || !self.alive_on(w, end)
                        || !(16..=42).contains(&self.years_on(w, end))
                    {
                        continue;
                    }
                    y.fertile.1 += 1;
                    if self.partner_on(w, end).is_some() {
                        continue;
                    }
                    let possible = people(tribe).any(|(&m, man)| {
                        man.sex == Some(Sex::Male)
                            && self.alive_on(man, end)
                            && (16..=50).contains(&self.years_on(man, end))
                            && self.partner_on(man, end).is_none()
                            && !Self::kin((id, w), (m, man))
                    });
                    y.fertile.0 += u32::from(!possible);
                }
                // The trials (D50).
                for t in self
                    .trials
                    .iter()
                    .filter(|t| t.tribe == tribe && t.day > before && t.day <= end)
                {
                    match t.told {
                        Told::Trying => y.trials += 1,
                        Told::Tried(kept) => y.kept += u32::from(kept),
                        Told::Copied => y.copied += 1,
                    }
                }
                // The homes moved: each project begun (decision lot 4).
                y.homes_moved = self
                    .home_moves
                    .iter()
                    .map(|m| u32::from(m.tribe == tribe && m.day > before && m.day <= end))
                    .sum();
                y.ways = self
                    .ways_in_use
                    .get(&(tribe, year))
                    .copied()
                    .unwrap_or_default();
                out.push(y);
            }
        }
        out
    }

    /// "spring", "winter": the season of `tick`.
    fn season_name(&self, tick: u64) -> String {
        format!("{:?}", self.calendar().time_at(sim::Tick(tick)).season).to_lowercase()
    }

    /// The tribes, year by year (lot 3 C): population and its growth,
    /// births, deaths by cause, the seasons of the deaths of hunger, the
    /// mean interval between births, the children reaching fifteen and the
    /// fertile women without a possible spouse.
    fn tribes_table(&self) -> String {
        let mut h = String::from(
            "<h2>The tribes, year by year</h2><p>Population at the year's end and its growth over the year; births; deaths by cause, with the season of each death of hunger; the mean years between a birth and its mother's birth before it; the children born in the run who turned fifteen by then, and how many lived to it; the women of 16 to 42 alive, and how many of them have no living spouse and no man of the tribe of 16 to 50, unwed and not their kin, to take. The trials (D50): trials started in the year, those judged and kept, the ways copied from camp-mates, the homes moved (by a trial or a copy), the ways in use at the year's end among the living, and the camp (the median home of the living).</p>\
<table><tr><th>Tribe</th><th>Year</th><th>Population</th><th>Growth</th><th>Births</th><th>Illness</th><th>Old age</th><th>Childbirth</th><th>Hunger</th><th>Thirst</th><th>Cold</th><th>Birth interval</th><th>Reached 15</th><th>Fertile women without a possible spouse</th><th>Trials</th><th>Kept</th><th>Copied</th><th>Homes moved</th><th>Ways at the year's end</th><th>Camp</th></tr>",
        );
        for y in self.years() {
            let growth = if y.population_before == 0 {
                "—".to_owned()
            } else {
                let tenths = (i64::from(y.population) - i64::from(y.population_before)) * 1000
                    / i64::from(y.population_before);
                format!(
                    "{}{}.{} %",
                    if tenths < 0 { "−" } else { "+" },
                    tenths.abs() / 10,
                    tenths.abs() % 10
                )
            };
            let interval = if y.intervals_days.is_empty() {
                "—".to_owned()
            } else {
                let mean_tenths = y.intervals_days.iter().sum::<u64>() * 10
                    / (u64::from(self.calendar().days_per_age_year())
                        * u64::try_from(y.intervals_days.len()).unwrap_or(1));
                format!(
                    "{}.{} years ({} births)",
                    mean_tenths / 10,
                    mean_tenths % 10,
                    y.intervals_days.len()
                )
            };
            let hunger = if y.hunger_seasons.is_empty() {
                y.deaths[3].to_string()
            } else {
                format!("{} ({})", y.deaths[3], y.hunger_seasons.join(", "))
            };
            let fifteen = if y.fifteen.1 == 0 {
                "—".to_owned()
            } else {
                format!("{} of {}", y.fifteen.0, y.fifteen.1)
            };
            let ways = if y.ways.minds == 0 {
                "—".to_owned()
            } else {
                format!(
                    "{} of {} sleep out; store {} kJ (medians)",
                    y.ways.sleep_out, y.ways.minds, y.ways.median_stock_kj
                )
            };
            let camp = y
                .ways
                .camp
                .map_or_else(|| "—".to_owned(), |c| format!("({}, {})", c.x, c.y));
            let _ = write!(
                h,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{growth}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{hunger}</td><td>{}</td><td>{}</td><td>{interval}</td><td>{fifteen}</td><td>{} of {}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{ways}</td><td>{camp}</td></tr>",
                tribe_name(y.tribe),
                y.year,
                y.population,
                y.births,
                y.deaths[0],
                y.deaths[1],
                y.deaths[2],
                y.deaths[4],
                y.deaths[5],
                y.fertile.0,
                y.fertile.1,
                y.trials,
                y.kept,
                y.copied,
                y.homes_moved
            );
        }
        h.push_str("</table>");
        if self.trials.is_empty() {
            return h;
        }
        h.push_str("<p>What each tribe found over the run (D50 b), by the kind of the step: trials started / kept / ways copied.</p><ul>");
        for tribe in 0..u8::try_from(self.camps.len()).unwrap_or(u8::MAX) {
            let _ = write!(
                h,
                "<li>Tribe {}: {}.</li>",
                tribe_name(tribe),
                self.found(tribe).words()
            );
        }
        h.push_str("</ul>");
        h
    }

    /// The person's page: its summary line, its sparkline and its lines.
    fn person_html(&self, id: BodyId, person: &Person) -> String {
        let mut h = String::new();
        let fate = match &person.death {
            Some((tick, cause, at)) => format!(
                "died on day {} (tick {tick}, {}) {} at ({}, {})",
                self.day_of(*tick),
                self.season_of(*tick),
                cause_words(*cause),
                at.x,
                at.y
            ),
            None => "alive at the end".to_owned(),
        };
        let who = person.sex.map_or_else(String::new, |sex| {
            if person.born_in_run {
                format!(", born on day {}", Self::birth_day(person))
            } else {
                format!(
                    ", {} at the start",
                    describe(sex, self.age_milli(person, 0))
                )
            }
        });
        let _ = write!(
            h,
            "<details><summary>{} (tribe {}{who}) — {fate}; {} meals ({} g), drank {} times, thought {} times, gathered {} kJ{}</summary>",
            name(&self.people, id),
            tribe_name(person.tribe),
            person.meals.0,
            person.meals.1,
            person.drinks,
            person.thoughts,
            person.gathered_j / 1000,
            person
                .will
                .map_or_else(String::new, |will| format!("; will {will}"))
        );
        h.push_str(&sparkline(&person.gauges, self.ticks));
        if let Some(ways) = &person.ways {
            let _ = write!(
                h,
                "<p>Its ways (D50) at the end: {}, stores {} kJ before resting, home at ({}, {}); {} trials, {} ways copied.</p>",
                if ways.sleep_out {
                    "sleeps out where night finds it"
                } else {
                    "comes home to sleep"
                },
                person.stock_kj,
                ways.home.x,
                ways.home.y,
                person.trials.len(),
                person.copied
            );
        }
        if !person.trials.is_empty() {
            h.push_str("<ul class=\"trials\">");
            for trial in &person.trials {
                let _ = write!(h, "<li>{}</li>", escape(&Self::trial_words(trial)));
            }
            h.push_str("</ul>");
        }
        let full = self.settings.days <= FULL_LINES_DAYS;
        if !full {
            let _ = write!(
                h,
                "<p>The lines of its life; its {} lines of thought, meals, drinks and gathers are not shown (a run over {FULL_LINES_DAYS} days).</p>",
                person
                    .entries
                    .iter()
                    .filter(|e| !is_life_line(&e.what) && !is_trial_line(&e.what))
                    .count()
                    + person.unkept
            );
        }
        h.push_str("<table class=\"chronicle\">");
        for entry in person.entries.iter().filter(|e| {
            full || is_life_line(&e.what) || is_trial_line(&e.what) || is_fire_line(&e.what)
        }) {
            let _ = write!(
                h,
                "<tr><td>day {} · tick {}</td><td>{}</td></tr>",
                entry.day,
                entry.tick,
                escape(&entry.what)
            );
        }
        h.push_str("</table></details>");
        h
    }

    /// A trial in words (D50): "day 212, searches twice as wide (worth
    /// halved at 64 tiles instead of 32), and keeps it (day 217)".
    #[must_use]
    pub fn trial_words(trial: &TrialLine) -> String {
        let verdict = match (trial.judged, trial.untried) {
            (Some((day, true)), _) => format!(", and keeps it (day {day})"),
            (Some((day, false)), _) => format!(", and gives it up (day {day})"),
            (None, Some(day)) => format!(", but finds nothing new to try within reach (day {day})"),
            (None, None) => ", still under trial".to_owned(),
        };
        format!("day {}, {}{verdict}", trial.day, trial.step)
    }

    /// Days a person was thin and weak, in tenths, from its gauges (24 a
    /// day): its fat reserve under half, under a fifth.
    fn thin_weak_days(person: &Person) -> (u64, u64) {
        let count = |under: u32| {
            u64::try_from(person.gauges.iter().filter(|g| g.5 < under).count()).unwrap_or(0) * 10
                / 24
        };
        (count(50), count(20))
    }

    /// The families' pages (lot 3 C): each with its members, their age, sex
    /// and state, its births and deaths, its food and its lines.
    fn families_html(&self) -> String {
        let families = self.families();
        let mut h = format!(
            "<h2>The families</h2><p>{} families: a couple and its children under sixteen, named by the mother; a single adult is a family of one. A child leaves at sixteen for a family of its own, a man for his wife's when he marries; each move is a line in both. Days thin and weak: under half and under a fifth of the fat reserve. The reserve curve is the mean fat reserve of the members alive, in percent; gathered: what its members gathered over the whole run.</p>",
            families.len()
        );
        for (head, family) in &families {
            let in_at_end: Vec<&Membership> = family
                .members
                .iter()
                .filter(|m| m.until.is_none())
                .collect();
            let births = family
                .members
                .iter()
                .filter(|m| m.arrived == Arrival::Born)
                .count();
            let deaths = family
                .members
                .iter()
                .filter(|m| matches!(m.until, Some((_, Leaving::Died))))
                .count();
            let _ = write!(
                h,
                "<details class=\"family\"><summary><b>The family of {}</b> (tribe {}): {} in it at the end, {} born into it, {} died in it</summary>",
                name(&self.people, *head),
                tribe_name(family.tribe),
                in_at_end.len(),
                births,
                deaths
            );
            h.push_str("<table><tr><th>Member</th><th>Who</th><th>In the family</th><th>State at the end</th><th>Days thin</th><th>Days weak</th><th>Gathered, kJ</th></tr>");
            let mut gathered = 0;
            for m in &family.members {
                if let Some(person) = self.people.get(&m.who) {
                    gathered += person.gathered_j;
                    h.push_str(&self.member_row(*head, m, person));
                }
            }
            let _ = write!(
                h,
                "</table><p>Gathered by its members over the run: {} kJ.</p>",
                gathered / 1000
            );
            h.push_str(&self.family_curve(family));
            h.push_str("<table class=\"chronicle\">");
            for entry in &family.lines {
                let _ = write!(
                    h,
                    "<tr><td>day {} · tick {}</td><td>{}</td></tr>",
                    entry.day,
                    entry.tick,
                    escape(&entry.what)
                );
            }
            h.push_str("</table>");
            let mut shown = std::collections::BTreeSet::new();
            for m in &family.members {
                if let Some(person) = self.people.get(&m.who)
                    && shown.insert(m.who)
                {
                    h.push_str(&self.person_html(m.who, person));
                }
            }
            h.push_str("</details>");
        }
        h
    }

    /// A member's row of its family's table: who it is, its time in the
    /// family, its state at the end, its days thin and weak, what it
    /// gathered.
    fn member_row(&self, head: BodyId, m: &Membership, person: &Person) -> String {
        let last = self.last_day();
        let mut h = String::new();
        let on = m.until.map_or(last, |(day, _)| day);
        let role = if m.who == head {
            if person.sex == Some(Sex::Female) {
                "the mother"
            } else {
                "alone"
            }
        } else if person.partners.iter().any(|(_, s)| *s == head) {
            "the father"
        } else if person.mother == Some(head)
            || person.father.is_some_and(|f| {
                self.people
                    .get(&head)
                    .is_some_and(|hd| hd.partners.iter().any(|(_, s)| *s == f))
            })
        {
            if person.sex == Some(Sex::Male) {
                "a son"
            } else {
                "a daughter"
            }
        } else {
            "—"
        };
        let who = format!(
            "{role}, {}",
            describe(
                person.sex.unwrap_or(Sex::Male),
                self.age_milli(person, i64::try_from(on).unwrap_or(0) - 1)
            )
        );
        let span = match m.until {
            None => format!("from day {} to the end", m.from_day),
            Some((day, Leaving::Grown)) => {
                format!("from day {} to day {day}, left at 16", m.from_day)
            }
            Some((day, Leaving::Married(s))) => {
                format!(
                    "from day {} to day {day}, married {}",
                    m.from_day,
                    name(&self.people, s)
                )
            }
            Some((day, Leaving::Died)) => format!(
                "from day {} to day {day}, died {}",
                m.from_day,
                person.death.map_or("", |d| cause_words(d.1))
            ),
        };
        let mut state: Vec<String> = Vec::new();
        if m.until.is_none() {
            if person.pregnant {
                state.push("pregnant".to_owned());
            }
            for infant in &person.nursing {
                state.push(format!("nursing {}", name(&self.people, *infant)));
            }
            if person.carrier.is_some() {
                state.push("carried".to_owned());
            }
            if state.is_empty() {
                state.push("alive".to_owned());
            }
        } else {
            state.push("gone".to_owned());
        }
        let (thin, weak) = Self::thin_weak_days(person);
        let _ = write!(
            h,
            "<tr><td>{}</td><td>{who}</td><td>{span}</td><td>{}</td><td>{}.{}</td><td>{}.{}</td><td>{}</td></tr>",
            name(&self.people, m.who),
            state.join(", "),
            thin / 10,
            thin % 10,
            weak / 10,
            weak % 10,
            person.gathered_j / 1000
        );
        h
    }

    /// A family's curve: the members alive (black, against the most it
    /// held) and their mean fat reserve (orange, percent), from the
    /// members' own gauges while they were in it.
    fn family_curve(&self, family: &Family) -> String {
        const W: u64 = 600;
        const H: u64 = 60;
        let per_day = self.ticks_per_day();
        let mut at: BTreeMap<u64, (u64, u64)> = BTreeMap::new();
        for m in &family.members {
            let Some(person) = self.people.get(&m.who) else {
                continue;
            };
            let from = (m.from_day - 1) * per_day;
            let until = m.until.map_or(u64::MAX, |(day, _)| day * per_day);
            for g in person
                .gauges
                .iter()
                .filter(|g| (from..until).contains(&g.0))
            {
                let slot = at.entry(g.0).or_default();
                slot.0 += 1;
                slot.1 += u64::from(g.5);
            }
        }
        let most = at.values().map(|s| s.0).max().unwrap_or(1).max(1);
        let ticks = self.ticks.max(1);
        let at: Vec<(u64, (u64, u64))> = at.into_iter().collect();
        let line = |colour: &str, pick: &dyn Fn(&(u64, u64)) -> u64| {
            let points: Vec<String> = thinned(&at)
                .map(|(tick, slot)| {
                    format!("{},{}", tick * W / ticks, H - pick(slot).min(100) * H / 100)
                })
                .collect();
            format!(
                "<polyline fill=\"none\" stroke=\"{colour}\" stroke-width=\"1\" points=\"{}\"/>",
                points.join(" ")
            )
        };
        format!(
            "<svg width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\">{}{}</svg><p><span style=\"color:#222\">■ members alive (of {most})</span> <span style=\"color:#d80\">■ mean fat reserve, %</span></p>",
            line("#222", &|s| s.0 * 100 / most),
            line("#d80", &|s| s.1 / s.0.max(1)),
        )
    }

    /// "camp A at (x, y), camp B at (x, y), 2443 m apart".
    fn camps_words(&self) -> String {
        let mut words: Vec<String> = self
            .camps
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "camp {} at ({}, {})",
                    tribe_name(u8::try_from(i).expect("two at most")),
                    c.x,
                    c.y
                )
            })
            .collect();
        if let [a, b] = self.camps[..] {
            let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
            words.push(format!(
                "{} m apart as the crow flies",
                (dx * dx + dy * dy).isqrt()
            ));
        }
        words.join(", ")
    }

    /// Ticks a game day of this run.
    /// The season and cycle of `tick`, as "winter of year 2".
    fn season_of(&self, tick: u64) -> String {
        let time = self.calendar().time_at(sim::Tick(tick));
        format!(
            "{} of year {}",
            format!("{:?}", time.season).to_lowercase(),
            time.cycle
        )
    }

    /// How old a person is on `day` (from 0), in thousandths of an
    /// age-year.
    fn age_milli(&self, person: &Person, day: i64) -> u64 {
        let days = u64::try_from(day - person.born_day).unwrap_or(0);
        days * 1000 / u64::from(self.calendar().days_per_age_year())
    }

    /// The run's calendar, checked when the run started.
    pub(crate) fn calendar(&self) -> Calendar {
        self.settings
            .calendar()
            .expect("the run's calendar, checked when it started")
    }

    /// The people by age and sex, at the start and the living at the end
    /// (lot 3 B).
    fn ages_table(&self) -> String {
        const BANDS: [(u64, u64, &str); 7] = [
            (0, 2, "0–1"),
            (2, 6, "2–5"),
            (6, 12, "6–11"),
            (12, 18, "12–17"),
            (18, 40, "18–39"),
            (40, 55, "40–54"),
            (55, u64::MAX, "55 and over"),
        ];
        if self.people.values().all(|p| p.sex.is_none()) {
            return String::new();
        }
        let end = i64::try_from(self.ticks / self.ticks_per_day().max(1)).unwrap_or(0);
        let count = |day: i64, living: bool, sex: Sex, (lo, hi): (u64, u64)| {
            self.people
                .values()
                .filter(|p| p.sex == Some(sex) && (!living || p.death.is_none()))
                .filter(|p| living || !p.born_in_run)
                .filter(|p| (lo..hi).contains(&(self.age_milli(p, day) / 1000)))
                .count()
        };
        let mut h = String::from(
            "<h2>The ages</h2><p>The people by age and sex, in game years (50 days): at the start, and the living at the end.</p>\
             <table class=\"food\"><tr><th>Years</th><th>Women, start</th><th>Men, start</th><th>Women, end</th><th>Men, end</th></tr>",
        );
        for (lo, hi, label) in BANDS {
            let _ = write!(
                h,
                "<tr><td>{label}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                count(0, false, Sex::Female, (lo, hi)),
                count(0, false, Sex::Male, (lo, hi)),
                count(end, true, Sex::Female, (lo, hi)),
                count(end, true, Sex::Male, (lo, hi)),
            );
        }
        h.push_str("</table>");
        h
    }

    fn ticks_per_day(&self) -> u64 {
        self.calendar().ticks_per_day()
    }

    /// The timing line: what changes from one machine or run to the next.
    // Display only, never simulation: a speed for the lead to read.
    #[allow(
        clippy::float_arithmetic,
        reason = "float maths of the simulation, the same result on every run"
    )]
    pub fn timing(&self) -> String {
        let days_per_year = f64::from(self.calendar().days_per_cycle());
        let years = f64::from(self.settings.days) / days_per_year;
        let minutes = self.wall_s / 60.0;
        let speed = if minutes > 0.0 { years / minutes } else { 0.0 };
        format!(
            "<p id=\"timing\">The world was born in {:.2} s; the run took {:.2} s on the wall: <b>{speed:.1} game years a minute</b>. {} chunks' plants placed, {} of them ahead by {} helper thread{}. {} chunks of land made, {} read from the land kept by the runs before; {} chunks' plants read from those kept.</p>",
            self.birth_s,
            self.wall_s,
            self.placed,
            self.placed_ahead,
            self.settings.helpers,
            if self.settings.helpers == 1 { "" } else { "s" },
            self.land_made[0],
            self.land_kept[0],
            self.ground_kept[1],
        )
    }

    /// The page the vivarium writes by default since lab 6 (D41 amended):
    /// a minimal technical page, for work without the laboratory. The
    /// settings, the end in one line, the map and the timing; everything
    /// else is read in the lab's run page, from the data file beside.
    pub fn html(&self) -> String {
        let s = &self.settings;
        let world = s.world.describe();
        let deaths = self.people.values().filter(|p| p.death.is_some()).count();
        let born = self.people.values().filter(|p| p.born_day >= 0).count();
        let alive = self.samples.last().map_or(0, |last| last.alive);
        let mut h = String::new();
        let _ = write!(
            h,
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Vivarium — {world}, seed {}, {} people, {} days</title>\
<style>body{{font:15px/1.45 system-ui,sans-serif;margin:24px;max-width:900px;color:#222}}h1{{font-weight:600}}\
img.map{{image-rendering:pixelated;border:1px solid #999;max-width:100%}}</style></head><body>\
<h1>Vivarium — {world}</h1>\
<p>Seed {}, {} grown people, {} children and {} infants at each of {} camp(s), {} game days ({} ticks), trials {}, fire {}{}.</p>\
<p><b>At the end: {alive} alive, {deaths} dead, {born} born in the run.</b></p>\
<p>This is the vivarium's minimal page. The report is read in the laboratory (<code>tools/lab/</code>), from the data written beside this page (the same name, <code>.json</code>; <code>docs/10-vivarium-data.md</code>). <code>--page full</code> writes the long page of before.</p>\
<p>One pixel is {} tile{}; the camp red, the living white, the dead black.</p><img class=\"map\" alt=\"the map\" src=\"data:image/png;base64,{}\">",
            s.seed,
            s.people,
            s.days,
            s.seed,
            s.people,
            s.children,
            s.infants,
            self.camps.len(),
            s.days,
            self.ticks,
            if s.trials { "on" } else { "off" },
            if s.fire { "on" } else { "off" },
            if s.fed { ", food without limit" } else { "" },
            self.map_scale,
            if self.map_scale == 1 { "" } else { "s" },
            png::base64(&self.map_png)
        );
        h.push_str(&self.settlements_section());
        h.push_str(&self.campements.section());
        format!("{h}{}</body></html>\n", self.timing())
    }

    /// The hands' section of the full page (D57).
    fn hands_section(&self) -> String {
        let changes: Vec<(u64, u8)> = self.home_changes.iter().map(|c| (c.day, c.tribe)).collect();
        let days = u64::from(self.calendar().days_per_age_year().max(1));
        let tribes = u8::try_from(self.camps.len()).unwrap_or(u8::MAX);
        self.hands.html(&self.hands.json(&changes, days, tribes))
    }

    /// The long page of before lab 6 (`--page full`): the factors, the
    /// map, the curves, the tables, the chronicle and the families.
    pub fn full_html(&self) -> String {
        format!("{}{}</body></html>\n", self.fixed(), self.timing())
    }

    /// The four curves as one SVG: the living (against the people born),
    /// and the mean hunger, thirst and fatigue in points.
    fn curves(&self) -> String {
        const W: u64 = 900;
        const H: u64 = 220;
        let ticks = self.ticks.max(1);
        let tribes = u64::try_from(self.camps.len()).expect("small");
        let people = (u64::from(self.settings.people.max(1)) * tribes).max(
            self.samples
                .iter()
                .map(|s| u64::from(s.alive))
                .max()
                .unwrap_or(0),
        );
        let x = |tick: u64| tick * W / ticks;
        let line = |name: &str, colour: &str, values: &dyn Fn(&Sample) -> u64, top: u64| {
            let points: Vec<String> = thinned(&self.samples)
                .map(|s| format!("{},{}", x(s.tick), H - values(s) * H / top.max(1)))
                .collect();
            format!(
                "<polyline fill=\"none\" stroke=\"{colour}\" stroke-width=\"1.5\" points=\"{}\"><title>{name}</title></polyline>",
                points.join(" ")
            )
        };
        let step = usize::try_from(self.settings.days.max(1) / 10 + 1).expect("small");
        let mut days = String::new();
        for d in (0..=u64::from(self.settings.days)).step_by(step) {
            let xd = x(d * self.ticks_per_day());
            let _ = write!(
                days,
                "<line x1=\"{xd}\" y1=\"0\" x2=\"{xd}\" y2=\"{H}\" stroke=\"#eee\"/><text x=\"{xd}\" y=\"{}\" font-size=\"10\" fill=\"#666\">day {d}</text>",
                H + 12
            );
        }
        format!(
            "<svg width=\"{W}\" height=\"{}\" viewBox=\"0 0 {W} {}\" style=\"font-family:system-ui\">{days}{}{}{}{}{}</svg>\
<p><span style=\"color:#222\">■ alive (of {people})</span>{} <span style=\"color:#c33\">■ hunger</span> <span style=\"color:#d80\">■ fat reserve, tribe A</span>{} <span style=\"color:#36c\">■ thirst</span> <span style=\"color:#993\">■ fatigue</span>, the gauges in points of 100.</p>",
            H + 16,
            H + 16,
            line("alive", "#222", &|s| u64::from(s.alive), people),
            if tribes == 2 {
                line(
                    "alive, tribe A",
                    "#a55",
                    &|s| u64::from(s.alive_by_tribe[0]),
                    people,
                ) + &line(
                    "alive, tribe B",
                    "#5a5",
                    &|s| u64::from(s.alive_by_tribe[1]),
                    people,
                )
            } else {
                String::new()
            },
            line("hunger", "#c33", &|s| u64::from(s.hunger), 100)
                + &line(
                    "fat reserve, tribe A",
                    "#d80",
                    &|s| u64::from(s.reserve_by_tribe[0]),
                    100,
                )
                + &if tribes == 2 {
                    line(
                        "fat reserve, tribe B",
                        "#a6d",
                        &|s| u64::from(s.reserve_by_tribe[1]),
                        100,
                    )
                } else {
                    String::new()
                },
            line("thirst", "#36c", &|s| u64::from(s.thirst), 100),
            line("fatigue", "#993", &|s| u64::from(s.fatigue), 100),
            if tribes == 2 {
                " <span style=\"color:#a55\">■ alive, tribe A</span> <span style=\"color:#5a5\">■ alive, tribe B</span>"
            } else {
                ""
            },
            if tribes == 2 {
                " <span style=\"color:#a6d\">■ fat reserve, tribe B</span>"
            } else {
                ""
            },
        )
    }
}

/// A person's gauges over the run as a small SVG: vitality black,
/// hunger red, thirst blue, fatigue olive, fat reserve orange.
fn sparkline(gauges: &[Gauges], ticks: u64) -> String {
    const W: u64 = 600;
    const H: u64 = 60;
    let ticks = ticks.max(1);
    let line = |colour: &str, pick: &dyn Fn(&Gauges) -> u32| {
        let points: Vec<String> = thinned(gauges)
            .map(|g| format!("{},{}", g.0 * W / ticks, H - u64::from(pick(g)) * H / 100))
            .collect();
        format!(
            "<polyline fill=\"none\" stroke=\"{colour}\" stroke-width=\"1\" points=\"{}\"/>",
            points.join(" ")
        )
    };
    format!(
        "<svg width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\">{}{}{}{}{}</svg>",
        line("#d80", &|g| g.5),
        line("#222", &|g| g.1),
        line("#c33", &|g| g.2),
        line("#36c", &|g| g.3),
        line("#993", &|g| g.4),
    )
}

/// `text` safe inside HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// What the living believe their effort costs (K13, 3 December 2026), as
/// `effort` in the JSON.
/// What the living believe of their bodies (lot 2), as `soi` in the JSON.
fn soi_json(m: &sim::brain::SoiMeasure) -> serde_json::Value {
    let by = |f: &dyn Fn(usize) -> i64| {
        sim::brain::SOI_NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| ((*name).to_string(), serde_json::json!(f(i))))
            .collect::<serde_json::Map<_, _>>()
    };
    serde_json::json!({
        "minds": m.minds,
        "lived": m.lived,
        "told": m.told,
        "moved": by(&|i| i64::from(m.moved[i])),
        "error_permille": by(&|i| m.error_permille[i]),
    })
}

fn effort_json(m: &sim::brain::EffortMeasure) -> serde_json::Value {
    let three = |a: [u64; 3]| serde_json::json!({"rest": a[0], "walk": a[1], "gather": a[2]});
    serde_json::json!({
        "minds": m.minds,
        "learning": m.learning,
        "journees_learnt": m.journees_learnt,
        "journees_mean": m.journees_mean,
        "innate_error_permille": three(m.innate_error_permille),
        "error_permille": three(m.error_permille),
    })
}

/// The middle of `sorted`, none of nothing.
fn median_of(sorted: &[u32]) -> Option<u32> {
    sorted.get(sorted.len() / 2).copied()
}

/// The reserve learnt (O11, 3 December 2026), as `stores` in the JSON.
fn stores_json(m: &sim::brain::StoresMeasure) -> serde_json::Value {
    use serde_json::json;
    let median = m.wanted.get(m.wanted.len() / 2).copied();
    json!({
        "minds": m.minds,
        "keeps": {"kit": m.keeps[0], "told": m.keeps[1], "lived": m.keeps[2], "seen": m.keeps[3]},
        "keep_permille_median": {
            "kit": median_of(&m.keep_permille[0]),
            "told": median_of(&m.keep_permille[1]),
            "lived": median_of(&m.keep_permille[2]),
            "seen": median_of(&m.keep_permille[3]),
        },
        "seen_rotten": m.learnt.seen_rotten,
        "keep_error_permille_mean": m.keep_error_permille,
        "need": {"kit": m.need[0], "lived": m.need[1]},
        "need_error_permille_mean": m.need_error_permille,
        "wanted_kj_median": median,
        "rotted": m.learnt.rotted,
        "ate_good": m.learnt.ate_good,
        "named": {
            "days": m.learnt.named_days,
            "believed_kj": m.learnt.named_believed_kj,
            "seen_kj": m.learnt.named_seen_kj,
            "sight_milli": m.learnt.named_sight_milli,
            "eaten_kj": m.learnt.named_eaten_kj,
            "rang": m.learnt.named_rang,
            "floors": m.learnt.named_floors,
        },
        "told": m.learnt.told,
        "lean": {"lived": m.lean[0], "told": m.lean[1], "none": m.lean[2]},
        "lean_days_mean": m.lean_days_mean,
        "lean_told": m.learnt.lean_told,
        "yields": {"kit": m.yields[0], "told": m.yields[1], "lived": m.yields[2]},
        "yield_error_permille_mean": m.yield_error_permille,
        "yields_lived": m.learnt.yields_lived,
        "yields_told": m.learnt.yields_told,
        "energies": {"kit": m.energies[0], "told": m.energies[1], "lived": m.energies[2]},
        "energy_error_permille_mean": m.energy_error_permille,
        "energies_lived": m.learnt.energies_lived,
        "energies_told": m.learnt.energies_told,
    })
}

/// What was learnt instead of known (3 December 2026): the fires passed
/// to another home of their campement and what the minds made of it
/// (N2a); at the end, of the deeds the living keep, saw give or heard
/// told, how many they know the product of by their hands, by a tale, or
/// not at all (O47).
fn learnt_json(brains: &Brains, world: &World) -> serde_json::Value {
    let f = brains.fire_moves();
    let mut products = [0_u32; 3];
    for b in world.bodies() {
        if let Some(m) = brains.mind(b.id()) {
            for (sum, n) in products.iter_mut().zip(m.products_known()) {
                *sum += n;
            }
        }
    }
    serde_json::json!({
        "fire": {
            "passed": f.passed.iter().map(|&(day, residents)| serde_json::json!({
                "day": day,
                "residents": residents,
            })).collect::<Vec<_>>(),
            "learnt_at_circle": f.learnt_at_circle,
        },
        "products": {
            "lived": products[0],
            "told": products[1],
            "unknown": products[2],
        },
        "meal_order": {
            "taken": brains.meal_order().0,
            "not_the_worlds_first": brains.meal_order().1,
        },
    })
}

/// The deaths learnt by those whose ties weighed the dead (N8, 3 December
/// 2026): each one, told or seen, and the journées after the death (in
/// thousandths); and those never learnt by the end.
fn ties_deaths_json(brains: &Brains, ticks_per_day: u64) -> serde_json::Value {
    use serde_json::json;
    let milli = |ticks: u64| ticks * 1000 / ticks_per_day.max(1);
    json!({
        "learnt": brains.deaths_learnt().iter().map(|d| json!({
            "body": d.body.0,
            "dead": d.dead.0,
            "told": d.told,
            "after_days_milli": milli(d.after),
        })).collect::<Vec<_>>(),
        "unheard": brains.deaths_unheard().iter().map(|&(body, dead, _)| json!({
            "body": body.0,
            "dead": dead.0,
        })).collect::<Vec<_>>(),
    })
}
/// The JSON's `doubt_alike`: the shadow's counters (`sim::brain::alike`),
/// the asks of the act for two and each kind of food, and each asker's
/// main partner against a stranger at the run's end.
fn doubt_alike(world: &World, brains: &Brains, content: &Content) -> serde_json::Value {
    let t = brains.alike_tally();
    let p = brains.alike_partners(world, content);
    let food: Vec<serde_json::Value> = t
        .food
        .iter()
        .map(|(&kind, f)| {
            serde_json::json!({
                "kind": brains.kind_name(kind).unwrap_or("?"),
                "looks": f.looks,
                "bore": f.bore,
                "held_sum": f.held,
                "shadow_sum": f.shadow,
                "new_looks": f.new_looks,
                "new_bore": f.new_bore,
                "new_prior_sum": f.new_prior,
                "new_none": f.new_none,
            })
        })
        .collect();
    let shown: Vec<serde_json::Value> = sim::brain::Shown::ALL
        .iter()
        .zip(t.asks_shown)
        .map(|(s, (asks, yes))| serde_json::json!({"state": s.name(), "asks": asks, "yes": yes}))
        .collect();
    serde_json::json!({
        "asks_by_state_seen": shown,
        "asks_new": t.asks_new,
        "asks_new_yes": t.asks_new_yes,
        "asks_new_none": t.asks_new_none,
        "asks_new_prior_by_10": t.asks_new_prior.to_vec(),
        "asks_known": t.asks_known,
        "asks_known_yes": t.asks_known_yes,
        "askers": p.askers,
        "partner_above_stranger_now": p.above_now,
        "partner_above_stranger_half": p.above_half,
        "food": food,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use super::*;
    use serde_json::json;

    #[test]
    fn a_walk_home_with_no_way_is_counted_apart_from_none_seen() {
        // B5 (amended 2 December 2026): "no way" was counted "none seen".
        let mut tally = FireTally::default();
        let people = BTreeMap::new();
        for cause in [Some(Blockage::NoWay), None, Some(Blockage::Water)] {
            let news = News::HomeWalkStopped {
                body: BodyId(1),
                tiles: 9,
                cause,
                remembered: false,
                at: 0,
            };
            assert!(way_home_news(&news, 0, &people, &mut tally));
        }
        assert_eq!(tally.decisions[&(0, 0)].home_walks_stopped, [1, 0, 1, 0, 1]);
    }

    /// The content, read once from the repository's `content/`.
    fn content() -> &'static Content {
        static CONTENT: OnceLock<Content> = OnceLock::new();
        CONTENT.get_or_init(|| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            let mut content =
                load_content(&dir).expect("the repository's content reads and validates");
            // The tests' scenarios were sized at the switch's richness,
            // 7.3 (24 November 2026); the world's dial is 1.0 since the
            // project lead fixed it (25 November 2026).
            for crop in &mut content.crops {
                crop.richness_permille = Some(7300);
            }
            content
        })
    }

    #[test]
    fn the_reach_is_measured_in_game_minutes_and_tiles() {
        assert_eq!(ReachYear::quantile(&[], 500), 0);
        assert_eq!(ReachYear::quantile(&[30, 10, 20], 500), 20);
        assert_eq!(
            ReachYear::quantile(&[5, 1, 4, 2, 3, 9, 8, 7, 6, 10], 900),
            9
        );
        let report = run_with(&Settings { days: 3, ..small() }, content()).unwrap();
        let r = &report.reach[&1];
        assert!(!r.gather_mm.is_empty() && r.gather_mm.len() == r.gather_tiles.len());
        assert!(!r.places.is_empty() && r.farthest_mm.len() == r.places.len());
        let json = report.json_value();
        assert_eq!(json["reach"][0]["year"], json!(1));
        assert!(report.full_html().contains("How far they go"));
    }

    fn small() -> Settings {
        Settings {
            world: WorldKind::Patch { side: 50 },
            people: 5,
            start: Start::Founders,
            days: 2,
            ticks_per_second: 1,
            seconds_per_day: Calendar::DEFAULT_SECONDS_PER_DAY,
            days_per_cycle: Calendar::DEFAULT_DAYS_PER_CYCLE,
            age_years_per_cycle: Calendar::DEFAULT_AGE_YEARS_PER_CYCLE,
            seed: 1,
            content: None,
            brain: true,
            tribes: 1,
            children: 0,
            infants: 0,
            adult_years: (18, 40),
            fed: false,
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
            lands: None,
            helpers: 1,
            journal: None,
            count_well: false,
            count_trust: false,
            shadow: false,
            pesee: false,
            scene: None,
        }
    }

    /// The run as a scenario test sees it: the world's invariants
    /// checked at every dawn ([`sim::invariants::breaches`]), no food
    /// lost outside the flows, and every dead person's thoughts kept.
    fn run_checked(settings: &Settings, content: &Content) -> Report {
        let report = run_watched(settings, content, &mut |world, day| {
            let found = sim::invariants::breaches(world, content);
            assert!(found.is_empty(), "day {day}: {found:?}");
        })
        .unwrap();
        for (&(tribe, year), balance) in &report.food {
            assert!(
                balance.lost_j() >= 0,
                "tribe {tribe} year {year}: food came from nowhere, lost {} J",
                balance.lost_j()
            );
        }
        if settings.brain {
            for (id, person) in &report.people {
                assert!(
                    person.death.is_none() || person.thoughts > 0,
                    "person {} died and its page says it never thought",
                    id.0
                );
            }
        }
        report
    }

    /// A person's deaths as "name, day N, of cause", in id order.
    fn deaths(report: &Report) -> Vec<String> {
        report
            .people
            .iter()
            .filter_map(|(id, person)| {
                person.death.map(|(tick, cause, _)| {
                    format!(
                        "{}, day {}, {cause:?}",
                        name(&report.people, *id),
                        tick / report.ticks_per_day().max(1) + 1
                    )
                })
            })
            .collect()
    }

    /// Gathers of a few grams rounded down to the kilojoule, eaten as one
    /// stack rounded down once, left "lost" negative in the audit's runs
    /// (−1,068 kJ over 158,891 gathers of about 9 g). Counted in joules,
    /// the flows add up exactly.
    #[test]
    fn the_balance_counts_in_joules_so_rounding_never_loses_food() {
        let content = content();
        let (material, kj_per_kg) = content
            .materials
            .iter()
            .find_map(|m| m.food.map(|f| (m.id.clone(), f.energy_kj_per_kg)))
            .expect("a food");
        let mut balance = Balance::default();
        for _ in 0..3 {
            balance.gathered(content, &material, 9);
        }
        balance.eaten(content, &material, 27);
        assert_eq!(balance.gathered_j, 27 * u64::from(kj_per_kg));
        assert_eq!(balance.lost_j(), 0, "{balance:?}");
    }

    /// A body dead at its picking (N1, 10 December 2026): the death stops
    /// the work without a `WorkStopped` and lays what it picked on the
    /// ground as the dead's, so the books count it gathered at the death,
    /// or they end with food that never came in (−863 kJ on 611, −690 kJ
    /// on 733, each the grams of one body dead at its work).
    #[test]
    fn a_body_dead_at_its_picking_leaves_the_books_closed() {
        let mut content = content().clone();
        content.movement.hands_g = content.movement.carry_capacity_g;
        content.needs.tiredness = None;
        // A slow picking of a big crop: the work outlasts the day.
        for crop in &mut content.crops {
            crop.per_hour_g = 5;
        }
        let mut world = World::with_valley(sim::Calendar::default(), &content, 256);
        let side = 256 / i32::try_from(sim::map::CHUNK_SIZE).unwrap();
        let (chunk, bearer, gives, at) = (0..side)
            .flat_map(|y| (0..side).map(move |x| sim::map::ChunkPos::new(x, y)))
            .find_map(|chunk| {
                world.bearers_in(chunk).iter().find_map(|bearer| {
                    let ripe = world
                        .ripe_on(chunk, &bearer)
                        .into_iter()
                        .find(|r| r.grams >= 500)?;
                    let t = bearer.at.tile();
                    let at = (-2..=2)
                        .flat_map(|dy| (-2..=2).map(move |dx| Pos::new(t.x + dx, t.y + dy)))
                        .filter(|&p| world.map().is_passable(p))
                        .min_by_key(|p| (p.x - t.x).pow(2) + (p.y - t.y).pow(2))?;
                    Some((chunk, bearer, ripe.gives, at))
                })
            })
            .expect("something ripe in the valley");
        let body = world.spawn_body(at);
        world.queue(sim::Intention::Gather {
            body,
            chunk,
            source: bearer.source,
            gives: gives.clone(),
            into: None,
        });
        let mut events = Vec::new();
        world.advance(1, &content, &mut events);
        assert!(
            events.contains(&Event::WorkStarted {
                body,
                gives: gives.clone()
            }),
            "{events:?}"
        );
        // From now on a body dies of old age at its hour of the day.
        content.needs.life.death_by_age = vec![(0, 1_000_000)];
        content.needs.life.old_age_from_years = 0;
        world.set_life(true);
        let mut lying = books::Lying::default();
        let mut picked_ahead = BTreeMap::new();
        let mut balance = Balance::default();
        let mut died = false;
        for _ in 0..2 * world.calendar().ticks_per_day() {
            events.clear();
            world.advance(1, &content, &mut events);
            let flows = lying.tick(&events, (&world, &content), |_| 0);
            assert_eq!(flows, [], "nothing taken nor given");
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, Event::WorkStopped { body: b, .. } if *b == body)),
                "the work outlasts the body"
            );
            if events
                .iter()
                .any(|e| matches!(e, Event::BodyDied { body: b, .. } if *b == body))
            {
                died = true;
                break;
            }
        }
        assert!(died, "the body dies within two days");
        let (material, grams) =
            picked_by_the_dead(&world, body, &mut picked_ahead).expect("dead at its work");
        assert_eq!(material, gives);
        assert!(grams > 0, "it had picked");
        balance.gathered(&content, &material, grams);
        balance.end_j = lying.held()[0];
        assert!(balance.end_j > 0, "what it picked lies as the dead's");
        assert_eq!(balance.lost_j(), 0, "{balance:?}");
    }

    /// On the patch in spring little grows, and since lot 3 a body
    /// without food dies when its fat reserve is spent: its page must
    /// still say what it thought, read before its mind goes with it. The
    /// reserve is set short here (60,000 kJ, six days, the value before 22
    /// November 2026: with 300 MJ nobody starves in a month on the patch),
    /// so that somebody dies in eight days: the rule under test is the
    /// page, not the reserve.
    #[test]
    fn the_dead_keep_what_they_thought() {
        let settings = Settings { days: 8, ..small() };
        let mut content = content().clone();
        content.needs.reserve_kj = 60_000;
        // A tenth of a journée of last reserve after the fat and no thrift
        // (model B, 23 December 2026): the short fat, as before.
        content.needs.muscle_kj = 1_000;
        content.needs.last_fat_kj = 0;
        content.needs.thrift_percent = 0;
        // The whole need burnt at rest, as before 1 December 2026 (D61):
        // sitting on the bare patch no longer saves the reserve.
        content.needs.rest_burn_percent = 100;
        let report = run_checked(&settings, &content);
        let dead: Vec<_> = report
            .people
            .values()
            .filter(|p| p.death.is_some())
            .collect();
        assert!(
            !dead.is_empty(),
            "somebody starves on the bare patch in eight days"
        );
        for person in dead {
            assert!(person.thoughts > 0, "{:?}", person.death);
        }
    }

    /// `05`'s D47 trial (lot 3 B, 17 November 2026): two tribes of five
    /// grown, three children and an infant, "all eighteen live". Run on
    /// 20 November 2026 (audit F4, 30 days, cadence 1, release, 32 s):
    /// **two die**, person 10 of tribe B of hunger on day 19 and person
    /// 18, the infant she carried, of thirst on day 21. The whole tribe
    /// was under-fed (4,100 kJ a person-day gathered against some 8,000
    /// of need): the brains walked from crumb to crumb, ranking a plant
    /// by what an hour of a full one gives, and a hungry body never
    /// slept. **Holds again since 21 November 2026** (the point zero of
    /// the sim phase): nobody dies, 18 alive, the run in 15 s instead of
    /// 34, and it says who died and when if it fails.
    #[test]
    #[ignore = "the D47 trial, 30 days on the vivarium's world, some 15 s in release: cargo test --release -p vivarium -- --ignored the_d47_trial"]
    fn the_d47_trial_two_tribes_with_children_and_infants_live_thirty_days() {
        let settings = Settings {
            world: WorldKind::Vivarium,
            tribes: 2,
            children: 3,
            infants: 1,
            days: 30,
            ..small()
        };
        let report = run_checked(&settings, content());
        let deaths = deaths(&report);
        for death in &deaths {
            eprintln!("{death}");
        }
        assert!(
            deaths.is_empty(),
            "all eighteen live (05, lot 3 B): {deaths:?}"
        );
    }

    /// The vivarium's continent kept on disk and read back gives the very
    /// pages the born one gives (D28 amended 19 November 2026; lightening
    /// 4's S7): the report's data, timings apart, is the same born, kept
    /// and read, or born with no cache at all. So does the land kept with
    /// it, the picture's terrain, and the trees and plants (D51 amended 25
    /// November 2026).
    #[test]
    #[ignore = "the vivarium's continent born twice, some 20 s in release: cargo test --release -p vivarium -- --ignored the_kept_continent"]
    fn the_kept_continent_and_land_give_the_pages_the_born_ones_give() {
        let dir = std::env::temp_dir().join(format!(
            "soul-vivarium-kept-continent-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let settings = Settings {
            world: WorldKind::Vivarium,
            tribes: 2,
            days: 2,
            continents: Some(dir.clone()),
            lands: Some(dir.join("lands")),
            ..small()
        };
        let data = |report: &Report| {
            let mut value = report.json_value();
            value
                .as_object_mut()
                .and_then(|o| o.get_mut("meta"))
                .and_then(|m| m.as_object_mut())
                .map(|m| m.remove("timing"));
            value
        };
        let born = run_checked(&settings, content());
        assert!(
            continents::path_of(&dir, sim::plan::VIVARIUM_SEED, sim::plan::CONTINENT_SIDE)
                .is_file(),
            "the born continent is kept"
        );
        let code = lands::land_code();
        assert!(
            lands::path_of(&dir.join("lands"), "vivarium", code).is_file()
                && lands::picture_path_of(&dir.join("lands"), "vivarium", code).is_file(),
            "the land prepared and the picture's terrain are kept"
        );
        assert!(born.land_prepared_s[0] > 0.0, "the first run prepared it");
        let kept = run_checked(&settings, content());
        assert!(
            kept.land_kept[0] > 0,
            "the land kept is read: {:?}",
            kept.land_kept
        );
        assert!(
            kept.ground_kept.iter().all(|&n| n > 0),
            "the trees and plants kept are read: {:?}",
            kept.ground_kept
        );
        let apart = run_checked(
            &Settings {
                continents: None,
                lands: None,
                ..settings
            },
            content(),
        );
        assert_eq!(data(&kept), data(&born), "kept and read: the same data");
        assert_eq!(data(&apart), data(&born), "no cache: the same data");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// D24: the cadence (ticks a game second) must not change the outcome.
    /// It does (audit of 20 November 2026, F2): the needs and the gathering
    /// are integrated by the game day and hour, but every thought becomes
    /// an intention on the next tick, a refused act costs a whole tick,
    /// and a walk drops its leftover budget on the tick it ends
    /// (`sim::stride`), so a tick is time a body loses, and a game second
    /// is one tick at cadence 1 and a tenth at cadence 10. Measured on
    /// the D47 trial, 30 days, release: cadence 1, 2 dead (person 10,
    /// hunger, day 19; person 18, thirst, day 21), tribes A and B gathered
    /// 2,123,166 and 1,960,304 kJ; cadence 10, 0 dead, 2,135,674 and
    /// 2,229,475 kJ. The audit's 68 people over 14
    /// days: 53 dead at cadence 1, 38 at cadence 10; 3,765 against 4,827
    /// kJ a person-day. On 21 November 2026, the point zero regained:
    /// nobody dies at either cadence, and the tribes gather 2,333,626 and
    /// 2,303,091 kJ at cadence 1 against 2,342,799 and 2,198,479 at 10:
    /// the gap is the food alone. Whether the vivarium judges at the game's cadence
    /// (10, about 1.3× the computing time) or an act is to cost game
    /// time rather than ticks is the lead's call; until then this test
    /// fails and shows the gap.
    #[test]
    #[ignore = "two 30-day runs on the vivarium's world, some 75 s in release; fails today (F2): cargo test --release -p vivarium -- --ignored the_cadence"]
    fn the_cadence_does_not_change_who_lives_nor_what_they_gather() {
        let trial = |ticks_per_second: u32| {
            let settings = Settings {
                world: WorldKind::Vivarium,
                tribes: 2,
                children: 3,
                infants: 1,
                days: 30,
                ticks_per_second,
                ..small()
            };
            let report = run_checked(&settings, content());
            let gathered: Vec<u64> = report.food.values().map(|b| b.gathered_j / 1000).collect();
            (deaths(&report), gathered)
        };
        let slow = trial(1);
        let game = trial(10);
        eprintln!("cadence 1: {:?}, gathered {:?} kJ", slow.0, slow.1);
        eprintln!("cadence 10: {:?}, gathered {:?} kJ", game.0, game.1);
        assert_eq!(slow.0, game.0, "the same deaths at both cadences");
        assert_eq!(slow.1, game.1, "the same food gathered at both cadences");
    }

    /// The content's trials forced (D50): a day of distress is enough, the
    /// chances are whole, a trial lasts two days.
    fn forced_trials() -> Content {
        let mut content = content().clone();
        // The report is tested here, not the walk's cost: on this patch, at
        // a real hour's cost a walked hour (lot 1c), no trial is judged
        // within its journées; a game metre stays a metre.
        content.movement.real_walk_m_per_hour = 0;
        // Nor the fat's size: on the bare spring patch, with the fat on the
        // season's clock (lot 1d), no trial is judged within its journées;
        // the body's clock keeps the real body's.
        content.needs.reserve_clock = sim::content::Clock::Body;
        content.needs.trials = Trials {
            trial_after_days: 1,
            trial_days: 2,
            try_percent_by_will: vec![(0, 100)],

            imitate_tiles: 12,
            imitate_percent: 100,
            ..Trials::default()
        };
        content
    }

    /// D50 in the report: every trial, judgement and copy is a line of the
    /// chronicle and of the person's page, the person's page tells its
    /// will and its ways, and the tribe's year counts them; the control
    /// run (`--no-trials`) counts and tells nothing.
    #[test]
    fn the_trials_are_told_on_the_pages_and_counted_by_the_year() {
        // The seed: on this patch a trial is judged within six days only
        // if somebody, in a trial of its hands, lays the first wood on the
        // fire (the others then copy it): a draw of what its hands try
        // where its trial begins. On seed 1 that was person 5, its trial
        // begun at tick 7776. Since every objective holds its expectation
        // (23 December 2026), person 5 notices at tick 6053 a walk to its
        // food that took 2.6 minutes where its weighing read 1.6 (its
        // worst lived gap a fifth), thinks again two ticks from the trees,
        // fills its arms sooner, and its trial begins at tick 6184, where
        // its hands draw the three gestures they know and nothing new:
        // nobody lays wood on the fire in six days. The law did its work
        // and the draw fell elsewhere; the draw is missed on one seed in
        // seven without that news and on four in seven with it (seeds 1
        // to 7). What is told here is the report: a seed where the draw
        // falls. Seed 5 until 24 December 2026; since a counted belief of
        // the body takes a share of each surprise (`soi::Known`'s fresh
        // swing), the draw falls elsewhere on seed 5 and again on seed 1.
        // Seed 1 until 27 December 2026; since its body's signals wake a
        // thought (D84), the draw is missed on seeds 1, 3 and 4 of 1 to 7:
        // seed 2.
        // Seed 2 until 30 December 2026; since an ask of the act is weighed
        // by the state the other is seen in (D66 amended), the draw is
        // missed on seeds 2, 5 and 6 of 1 to 7: seed 1.
        let settings = Settings {
            days: 6,
            seed: 1,
            ..small()
        };
        // Every body tries from its first dawn, in distress or not: what is
        // told here is the report, not what moves a body to try (decision
        // lot 5: on the patch, the land unseen believed as poor as the
        // land known, nobody goes looking and the first distress comes
        // late).
        let mut content = forced_trials();
        content.needs.trials.trial_after_days = 0;
        let report = run_checked(&settings, &content);
        // A trial begun at the run's last tick falls on the journée after
        // its last: no year counts it.
        let started = report
            .trials
            .iter()
            .filter(|t| t.told == Told::Trying && t.day <= u64::from(settings.days))
            .count();
        assert!(started > 0, "hungry on the patch, somebody tries");
        let judged = report
            .trials
            .iter()
            .filter(|t| matches!(t.told, Told::Tried(_)))
            .count();
        assert!(
            judged > 0,
            "and is judged within six days: {:?}",
            report.trials
        );
        // Counted by the year: every year of the run together (six days
        // may run past the first cycle).
        let years = report.years();
        let year = &years[0];
        let all = |f: fn(&Year) -> u32| years.iter().map(f).sum::<u32>();
        assert_eq!(usize::try_from(all(|y| y.trials)).unwrap(), started);
        assert!(all(|y| y.kept) <= all(|y| y.trials));
        assert!(year.ways.minds > 0 && year.ways.camp.is_some());
        let homes = report
            .home_moves
            .iter()
            .filter(|m| m.day <= u64::from(settings.days))
            .count();
        assert_eq!(usize::try_from(all(|y| y.homes_moved)).unwrap(), homes);
        let html = report.fixed();
        assert!(
            html.contains(" tries a way: "),
            "the chronicle names each trial"
        );
        assert!(
            html.contains(" keeps its way: ") || html.contains(" gives up its way: "),
            "and each judgement"
        );
        assert!(html.contains("<th>Trials</th><th>Kept</th><th>Copied</th><th>Homes moved</th>"));
        assert!(html.contains("<b>The trials</b> (D50): on"));
        for (id, person) in &report.people {
            assert!(
                person.will.is_some(),
                "person {}: its will on its page",
                id.0
            );
            assert!(person.ways.is_some());
            let page = report.person_html(*id, person);
            assert!(page.contains("; will ") && page.contains("Its ways (D50) at the end: "));
            for trial in &person.trials {
                let words = Report::trial_words(trial);
                assert!(
                    words.starts_with(&format!("day {}, ", trial.day)),
                    "{words}"
                );
                assert!(page.contains(&escape(&words)), "{words}");
                assert!(
                    person.entries.iter().any(|e| e.what.contains(&trial.step)),
                    "its own line: {trial:?}"
                );
            }
        }
    }

    /// The control run (`--no-trials`, D50): nothing happens, nothing is
    /// counted, and the page says so.
    #[test]
    fn the_control_run_tries_and_copies_nothing() {
        // A move home is a consequence, no longer a trial (D50, amended 24
        // November 2026): its own control is `--no-moves`, off here too, or
        // a move called by chance would read as a trial.
        let settings = Settings {
            days: 6,
            trials: false,
            moves: false,
            ..small()
        };
        let control = run_checked(&settings, &forced_trials());
        assert!(control.trials.is_empty(), "{:?}", control.trials);
        let year = &control.years()[0];
        assert_eq!(
            (year.trials, year.kept, year.copied, year.homes_moved),
            (0, 0, 0, 0)
        );
        assert!(
            control
                .people
                .values()
                .all(|p| p.trials.is_empty() && p.copied == 0)
        );
        // Its home where it lay (D70), in its own campement by the chain
        // (D64: homes within `camps.chain_tiles` of one another, from the
        // camp's fire): a home moving inside its campement is no move. It
        // held within `HOME_TILES` of the camp only through J5's walk of no
        // choice, removed (12 December 2026): a body may now lie out at its
        // home's edge, and its home follows its bed night after night,
        // never out of its campement.
        let chain = i64::from(content().needs.camps.chain_tiles);
        let homes: Vec<Pos> = control
            .people
            .values()
            .filter_map(|p| p.ways.map(|w| w.home))
            .collect();
        let near = |a: Pos, b: Pos| {
            let (dx, dy) = (i64::from(a.x - b.x), i64::from(a.y - b.y));
            dx * dx + dy * dy <= chain * chain
        };
        let mut camp = vec![control.camps[0]];
        while let Some(&h) = homes
            .iter()
            .find(|h| !camp.contains(h) && camp.iter().any(|&c| near(**h, c)))
        {
            camp.push(h);
        }
        assert!(homes.iter().all(|h| camp.contains(h)), "{homes:?}");
        // Nothing tried nor copied: the ways are the start's, the hands'
        // those the start kit gives (20 December 2026), none other.
        let kit = sim::brain::container_deeds(content());
        assert!(control.people.values().all(|p| p.ways.is_some_and(|w| {
            let c = control.camps[0];
            w.hands.iter().all(|d| kit.contains(d))
                && Ways {
                    home: c,
                    hands: Ways::at(c).hands,
                    ..w
                } == Ways::at(c)
        })));
        let html = control.fixed();
        assert!(!html.contains(" tries a way: "));
        assert!(html.contains("<b>The trials</b> (D50): off"));
    }

    /// The theatre's own test (D74): on a tiny world, the copy of an
    /// instant left as it is replays the run turn for turn, every
    /// decision and every body. Nothing is expected of any person.
    #[test]
    fn a_scene_left_as_it_is_replays_the_run() {
        let settings = Settings {
            scene: Some(theatre::Scene {
                at: (1, 9, 0),
                watch: vec!["1".to_owned(), "2".to_owned()],
                minutes: 4,
                variants: vec![theatre::Variant::parse("food 500 near 1").unwrap()],
                content: String::new(),
                sources: String::new(),
            }),
            ..small()
        };
        let played = run_with(&settings, content()).unwrap().scene.unwrap();
        assert!(played.faithful, "{}", played.texts[0].story);
        assert_eq!(played.texts.len(), 2);
    }

    /// D50's tiny first (the brief of 22 November 2026): one band of 25
    /// (15 grown, 7 children, 3 infants) at camp A of the vivarium's
    /// world, five years, cadence 1, seed 1, with and without trials. With
    /// trials at least one trial is kept and one way copied, the band is
    /// not extinct at five years, and two runs with the same seed give the
    /// same trials (D24). The living of both runs are numbers written on
    /// the page and in `docs/05`, not an assertion: the project lead
    /// expects more deaths at first and fewer after ("au début plus de
    /// morts, après moins de morts… et on grandit", 22 November 2026), and
    /// nothing is tuned here. Measured on 22 November 2026 (release, seed
    /// 1): with trials 14 alive and 17 dead at five years (49 trials, 27
    /// kept, 114 copied, 6 homes moved), without 19 alive and 12 dead.
    #[test]
    #[ignore = "three 5-year runs on the vivarium's world, some 5 min in release: cargo test --release -p vivarium -- --ignored the_d50_band"]
    fn the_d50_band_of_25_five_years_with_and_without_trials() {
        let band = |trials: bool| {
            let settings = Settings {
                world: WorldKind::Vivarium,
                tribes: 1,
                people: 15,
                children: 7,
                infants: 3,
                days: 250,
                trials,
                ..small()
            };
            // The world's invariants at every dawn; not the food balance:
            // the living eat the food the dead left on the ground, which
            // the balance counts as come from nowhere the year after (a
            // limit of the balance, not of D50).
            let content = content();
            let report = run_watched(&settings, content, &mut |world, day| {
                let found = sim::invariants::breaches(world, content);
                assert!(found.is_empty(), "day {day}: {found:?}");
            })
            .unwrap();
            let years = report.years();
            let alive = report.samples.last().map_or(0, |s| s.alive);
            let (trials, kept, copied, homes) = years.iter().fold((0, 0, 0, 0), |a, y| {
                (
                    a.0 + y.trials,
                    a.1 + y.kept,
                    a.2 + y.copied,
                    a.3 + y.homes_moved,
                )
            });
            eprintln!(
                "trials {}: {alive} alive at five years, {} dead ({}); {trials} trials, {kept} kept, {copied} copied, {homes} homes moved; camp {:?}; {:.0} s",
                if settings.trials { "on" } else { "off" },
                deaths(&report).len(),
                deaths(&report).join("; "),
                years.last().and_then(|y| y.ways.camp),
                report.wall_s
            );
            (alive, kept, copied, report.trials)
        };
        let (alive, kept, copied, trials) = band(true);
        let (alive_without, ..) = band(false);
        eprintln!("alive at five years: {alive} with trials, {alive_without} without");
        assert!(kept > 0, "at least one trial kept in five years");
        assert!(copied > 0, "at least one way copied in five years");
        assert!(alive > 0, "the band is not extinct at five years");
        let again = band(true);
        assert_eq!(trials, again.3, "the same seed gives the same trials");
        assert_eq!(alive, again.0);
    }

    /// The departure paired (lot 3 C): the grown are coupled on day one by
    /// the sim's own rule, every child has a mother and a father among the
    /// camp's couples, an infant's nurse is its mother, and the families
    /// follow: the woman heads, her husband and her children are in hers.
    /// The life lot's content (25 November 2026): « the young first » at
    /// the hearth are those that depend on others by their count (D69,
    /// step 3; under twelve before). The stock is no way tried any
    /// more (O11, 3 December 2026): the reserve wanted is learnt.
    #[test]
    fn the_life_lot_s_content_values() {
        let needs = &content().needs;
        assert!(needs.pooling.by_count && needs.dependence.decides());
        assert_eq!(needs.pooling.fed_until_years, 0, "no age written");
        let cycle = Calendar::default().days_per_cycle();
        assert_eq!(cycle, 64);
        assert!(needs.trials.short("stock_kj"), "no horizon for a way gone");
    }

    /// The pyramid start (the life lot, 25 November 2026): a band of 25
    /// of every age is born, its couples wed close in age, the youngest
    /// grown unwed, each child with its mother and her husband, the
    /// infants in their mothers' arms, reserves unequal and under full,
    /// one woman with child; the world's invariants hold.
    #[test]
    fn the_pyramid_start_is_born_as_a_band() {
        let settings = Settings {
            people: 25,
            start: Start::Pyramid,
            days: 1,
            ..small()
        };
        let report = run_checked(&settings, content());
        let founders: Vec<&Person> = report.people.values().filter(|p| !p.born_in_run).collect();
        assert_eq!(founders.len(), 25);
        let under_16 = founders
            .iter()
            .filter(|p| report.years_on(p, 1) < 16)
            .count();
        assert_eq!(under_16, 11);
        let wed = founders
            .iter()
            .filter(|p| p.couplings.first().is_some_and(|c| c.0 == 1))
            .count();
        assert_eq!(wed, 12, "six couples wed at the start");
        for p in founders.iter().filter(|p| report.years_on(p, 1) < 16) {
            let mother = &report.people[&p.mother.expect("a mother")];
            assert_eq!(mother.sex, Some(Sex::Female));
            assert_eq!(mother.couplings.first().map(|c| c.1), p.father);
            if let Some(nurse) = p.carrier {
                assert_eq!(Some(nurse), p.mother, "an infant in its mother's arms");
            }
        }
        assert_eq!(founders.iter().filter(|p| p.carrier.is_some()).count(), 2);
        let with_child = report
            .chronicle
            .iter()
            .filter(|e| e.day == 1 && e.what.contains("is with child by"))
            .count();
        assert_eq!(with_child, 1);
        let first = &report.samples[0];
        assert!(
            first.reserve_by_tribe[0] < 90,
            "reserves under full: {}",
            first.reserve_by_tribe[0]
        );
    }

    #[test]
    fn the_departure_pairs_the_grown_and_gives_the_young_parents() {
        let settings = Settings {
            people: 4,
            children: 2,
            infants: 1,
            days: 1,
            ..small()
        };
        let report = run_checked(&settings, content());
        assert_eq!(report.people.len(), 7);
        let spouses = report
            .chronicle
            .iter()
            .filter(|e| e.day == 1 && e.what.contains("become spouses"))
            .count();
        assert_eq!(spouses, 2, "two couples of the four grown");
        let grown: Vec<_> = report
            .people
            .values()
            .filter(|p| !p.born_in_run && report.years_on(p, 1) >= 16)
            .collect();
        assert_eq!(grown.len(), 4);
        for person in &grown {
            assert_eq!(person.couplings.len(), 1, "{person:?}");
            assert_eq!(person.couplings[0].0, 1);
        }
        for (id, child) in report
            .people
            .iter()
            .filter(|(_, p)| report.years_on(p, 1) < 16)
        {
            let mother = child.mother.expect("a mother");
            let father = child.father.expect("a father");
            let she = &report.people[&mother];
            assert_eq!(she.sex, Some(Sex::Female));
            assert_eq!(
                she.couplings.first().map(|c| c.1),
                Some(father),
                "the father is her spouse"
            );
            assert!(she.children.contains(id) && report.people[&father].children.contains(id));
            if let Some(nurse) = child.carrier {
                assert_eq!(nurse, mother, "the nurse is the mother");
            }
        }
        let families = report.families();
        assert_eq!(families.len(), 2, "two couples, two families: {families:?}");
        for (head, family) in &families {
            assert_eq!(
                report.people[head].sex,
                Some(Sex::Female),
                "named by the mother"
            );
            let husband = report.people[head].couplings[0].1;
            assert!(
                family
                    .members
                    .iter()
                    .any(|m| m.who == husband && m.until.is_none())
            );
            for m in &family.members {
                let p = &report.people[&m.who];
                assert!(
                    m.who == *head || m.who == husband || p.mother == Some(*head),
                    "{m:?} in the family of {head:?}"
                );
            }
        }
        let html = report.fixed();
        assert!(
            html.contains("<h2>The families</h2>")
                && html.contains(&format!(
                    "<b>The family of {}</b>",
                    name(&report.people, BodyId(1))
                ))
        );
        assert!(html.contains("is the child of") && html.contains("become spouses"));
        assert!(html.contains("<h2>The tribes, year by year</h2>"));
    }

    /// The registry (lot 3 C): the families and the years are worked out
    /// from the people. A child is in its mother's family from its birth to
    /// its death or its sixteenth year, then in its own; a man joins his
    /// wife's when he marries; the year counts births, deaths by cause, the
    /// interval between births and the fertile women without a spouse.
    fn peopled_report() -> (Report, BodyId, BodyId) {
        // The families' bookkeeping, with its one unwed woman.
        let mut report = run_with(&small(), content()).unwrap();
        let per_day = report.ticks_per_day();
        let (mother, father) = (BodyId(1), report.people[&BodyId(1)].couplings[0].1);
        assert_eq!(report.people[&mother].sex, Some(Sex::Female));
        let child = |born_day: i64, sex: Sex, born_in_run: bool| Person {
            tribe: 0,
            sex: Some(sex),
            born_day,
            mother: Some(mother),
            father: Some(father),
            born_in_run,
            ..Person::default()
        };
        // Born on day 1, dies of illness on day 2.
        let mut first = child(0, Sex::Male, true);
        first.death = Some((per_day + 10, Death::Illness, Pos::new(1, 1)));
        report.people.insert(BodyId(100), first);
        // Born on day 2, alive.
        report
            .people
            .insert(BodyId(101), child(1, Sex::Female, true));
        // Turns sixteen on day 2.
        report.people.insert(
            BodyId(102),
            child(
                1 - 16 * i64::from(Calendar::default().days_per_age_year()),
                Sex::Male,
                false,
            ),
        );
        report.people.get_mut(&mother).unwrap().children =
            vec![BodyId(100), BodyId(101), BodyId(102)];
        // A single woman marries a man on day 2.
        let single = *report
            .people
            .iter()
            .find(|(_, p)| p.sex == Some(Sex::Female) && p.partners.is_empty())
            .map(|(id, _)| id)
            .expect("five people, three women, one unwed");
        let mut groom = Person {
            tribe: 0,
            sex: Some(Sex::Male),
            born_day: -30 * i64::from(Calendar::default().days_per_age_year()),
            partners: vec![(2, single)],
            ..Person::default()
        };
        groom.entries.clear();
        report.people.insert(BodyId(103), groom);
        report
            .people
            .get_mut(&single)
            .unwrap()
            .partners
            .push((2, BodyId(103)));
        (report, mother, single)
    }

    #[test]
    fn the_families_follow_the_people() {
        let (report, mother, single) = peopled_report();
        let families = report.families();
        let hers = &families[&mother];
        let of = |who: u32| {
            hers.members
                .iter()
                .find(|m| m.who == BodyId(who))
                .copied()
                .unwrap_or_else(|| panic!("person {who} in the family of the mother"))
        };
        assert_eq!(of(100).arrived, Arrival::Born);
        assert_eq!(of(100).until, Some((2, Leaving::Died)));
        assert_eq!((of(101).from_day, of(101).until), (2, None));
        assert_eq!(of(102).until, Some((2, Leaving::Grown)));
        assert_eq!(
            families[&BodyId(102)].members,
            vec![Membership {
                who: BodyId(102),
                from_day: 2,
                arrived: Arrival::Grown,
                until: None
            }]
        );
        let wife = &families[&single];
        assert_eq!(wife.members.len(), 2, "{wife:?}");
        assert!(wife.members.iter().any(|m| m.who == BodyId(103)
            && m.from_day == 2
            && m.arrived == Arrival::Married(single)));
        assert_eq!(
            families[&BodyId(103)].members[0].until,
            Some((2, Leaving::Married(single))),
            "a line in the old family"
        );
        let words: Vec<&str> = hers.lines.iter().map(|e| e.what.as_str()).collect();
        assert!(words.iter().any(|w| w.starts_with(&format!(
            "person 100, a boy, is born to {} and",
            name(&report.people, BodyId(1))
        ))));
        assert!(
            words
                .iter()
                .any(|w| w.starts_with("person 100 dies of illness"))
        );
        assert!(words.contains(&"person 102 turns 16 and leaves for a family of its own"));
        assert!(
            families[&BodyId(103)]
                .lines
                .iter()
                .any(|e| e.what.contains("leaves for the family of"))
        );
    }

    #[test]
    fn the_years_count_births_deaths_intervals_and_lone_women() {
        let (mut report, _, single) = peopled_report();
        let years = report.years();
        assert_eq!(years.len(), 1);
        let y = &years[0];
        assert_eq!(
            (y.population_before, y.population),
            (5 + 1 + 1 + 1, 5 + 1 + 1 + 1)
        );
        assert_eq!(y.births, 2);
        assert_eq!(y.deaths, [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            y.intervals_days,
            vec![1],
            "the second child a day after the first"
        );
        assert_eq!(y.fifteen, (0, 0), "nobody is fifteen yet");
        // Three women of the fertile years; the single one married on day 2.
        assert_eq!(y.fertile, (0, 3));
        report.people.get_mut(&single).unwrap().partners.clear();
        report.people.remove(&BodyId(103));
        assert_eq!(
            report.years()[0].fertile,
            (0, 3),
            "the boy of sixteen, no kin of hers, is a possible spouse"
        );
        report.people.remove(&BodyId(102));
        assert_eq!(
            report.years()[0].fertile,
            (1, 3),
            "no unwed man left for her"
        );
        let html = report.fixed();
        assert!(
            html.contains("+60.0 %") || html.contains("+0.0 %"),
            "{}",
            &html[html.find("The tribes").unwrap()..][..600]
        );
    }

    /// Lot 3 C's first trial (the proposal's section 4.1): a couple of
    /// twenty alone on the patch, food without limit, twenty years. Births
    /// some three years apart; the children weaned at two, who walk; deaths
    /// of the curve alone (illness, old age, childbirth), none of want;
    /// the couple's children never pairing with each other; the family
    /// neither dying out nor exploding. Prints the numbers for `docs/05`;
    /// writes the page to `$VIVARIUM_OUT` when set.
    #[test]
    #[ignore = "twenty years at cadence 1, some 50 s in release: VIVARIUM_OUT=page.html cargo test --release -p vivarium -- --ignored one_couple"]
    fn one_couple_alone_and_fed_twenty_years() {
        let settings = Settings {
            people: 2,
            adult_years: (20, 20),
            fed: true,
            days: 20 * Calendar::default().days_per_age_year(),
            ..small()
        };
        let report = run_checked(&settings, content());
        if let Ok(out) = std::env::var("VIVARIUM_OUT") {
            std::fs::write(&out, report.html()).expect("the page is written");
        }
        let (wife, husband) = (BodyId(1), BodyId(2));
        assert_eq!(
            report.people[&wife].couplings.first().map(|c| c.1),
            Some(husband)
        );
        let per_year = u64::from(report.calendar().days_per_age_year());
        let children: Vec<(BodyId, &Person)> = report
            .people
            .iter()
            .filter(|(_, p)| p.born_in_run)
            .map(|(id, p)| (*id, p))
            .collect();
        assert!(
            children.len() >= 3,
            "births in twenty years: {}",
            children.len()
        );
        for (_, child) in &children {
            assert_eq!((child.mother, child.father), (Some(wife), Some(husband)));
        }
        let mut intervals = Vec::new();
        for pair in children.windows(2) {
            let (earlier, later) = (pair[0].1, pair[1].1);
            let gap = Report::birth_day(later) - Report::birth_day(earlier);
            intervals.push(gap);
            let earlier_lived_to_two = report
                .death_day(earlier)
                .is_none_or(|d| d >= report.birthday(earlier, 2));
            if earlier_lived_to_two {
                assert!(gap * 10 >= 25 * per_year, "{gap} days between two births");
            }
        }
        let mean_tenths = intervals.iter().sum::<u64>() * 10 / (per_year * intervals.len() as u64);
        assert!(
            (20..=50).contains(&mean_tenths),
            "mean interval {mean_tenths} tenths of a year"
        );
        let weaned = weaned_at_two(&report, &children);
        let deaths = deaths_of_the_curve(&report);
        for (id, p) in &report.people {
            for &(day, spouse) in p.couplings.iter().filter(|(day, _)| *day > 1) {
                let other = &report.people[&spouse];
                assert!(
                    !Report::kin((*id, p), (spouse, other)),
                    "person {} and person {} are kin and became spouses on day {day}",
                    id.0,
                    spouse.0
                );
            }
        }
        let alive = report.samples.last().map_or(0, |s| s.alive);
        assert!((1..=30).contains(&alive), "{alive} alive at the end");
        eprintln!(
            "trial 1: {} births, intervals {intervals:?} days (mean {}.{} years), {weaned} weaned at two, {alive} alive at the end, deaths: {deaths:?}, {:.1} s on the wall",
            children.len(),
            mean_tenths / 10,
            mean_tenths % 10,
            report.wall_s
        );
    }

    /// How many of `children` were weaned at two, each checked: within a
    /// day of its second birthday, and walking and thinking after it.
    fn weaned_at_two(report: &Report, children: &[(BodyId, &Person)]) -> usize {
        let mut weaned = 0;
        for (_, child) in children {
            let two = report.birthday(child, 2);
            if two + 1 > report.last_day() || report.death_day(child).is_some_and(|d| d <= two) {
                continue;
            }
            let day = child
                .entries
                .iter()
                .find(|e| e.what.contains("is weaned"))
                .map(|e| e.day)
                .expect("weaned at two");
            assert!(
                day.abs_diff(two) <= 1,
                "weaned on day {day}, two on day {two}"
            );
            assert!(
                child.thoughts > 0 && child.entries.iter().any(|e| e.what.contains("walks to")),
                "a weaned child walks"
            );
            weaned += 1;
        }
        weaned
    }

    /// Every death in words, each checked to be of the curve (illness, old
    /// age, childbirth): with food without limit nobody dies of want.
    fn deaths_of_the_curve(report: &Report) -> Vec<String> {
        let mut deaths = Vec::new();
        for (id, p) in &report.people {
            if let Some((tick, cause, _)) = p.death {
                assert!(
                    matches!(cause, Death::Illness | Death::OldAge | Death::Childbirth),
                    "person {} died {cause:?} with food without limit",
                    id.0
                );
                deaths.push(format!(
                    "person {} {} on day {} at {}",
                    id.0,
                    cause_words(cause),
                    report.day_of(tick),
                    report.years_on(p, report.day_of(tick))
                ));
            }
        }
        deaths
    }

    #[test]
    fn the_content_is_found_from_the_working_directory_or_given() {
        let given = Settings {
            content: Some(PathBuf::from("/nowhere/content")),
            ..small()
        };
        assert_eq!(
            content_dir(&given).unwrap(),
            PathBuf::from("/nowhere/content")
        );
        assert!(matches!(
            load_content(Path::new("/nowhere/content")),
            Err(RunError::Read(path, _)) if path.ends_with("materials.ron")
        ));
    }

    #[test]
    fn the_same_settings_give_the_same_report_byte_for_byte() {
        let a = run_with(&small(), content()).unwrap();
        let b = run_with(&small(), content()).unwrap();
        assert_eq!(a.fixed(), b.fixed());
        assert_eq!(a.chronicle, b.chronicle);
        assert_eq!(a.samples, b.samples);
        assert_eq!(a.map_png, b.map_png);
        assert!(a.html().contains("game years a minute"));
    }

    #[test]
    fn the_minimal_page_points_to_the_lab_and_the_full_page_keeps_the_rest() {
        let report = run_with(&small(), content()).unwrap();
        let page = report.html();
        for part in [
            "At the end: ",
            "tools/lab/",
            "--page full",
            "data:image/png;base64,",
            "game years a minute",
        ] {
            assert!(page.contains(part), "the minimal page holds {part}");
        }
        assert!(!page.contains("<h2>The chronicle</h2>"));
        let full = report.full_html();
        for part in [
            "<h2>The factors</h2>",
            "<h2>The chronicle</h2>",
            "<h2>The curves</h2>",
        ] {
            assert!(full.contains(part), "the full page holds {part}");
        }
        // A quarter until 26 November 2026: the full page's length follows
        // the run's chronicle, and a two-day run with the worth in walking
        // time wrote some 68 bytes too few for it.
        assert!(
            page.len() * 3 < full.len(),
            "the minimal page is the small one: {} against {}",
            page.len(),
            full.len()
        );
    }

    #[test]
    fn the_factors_are_every_value_of_the_needs_by_its_path() {
        let content = content();
        let factors = factors_of(content);
        let keys: Vec<&str> = factors.iter().map(|(k, _)| k.as_str()).collect();
        assert!(keys.contains(&"trials.trial_days"), "{keys:?}");
        assert!(keys.iter().all(|k| !k.is_empty() && !k.starts_with('.')));
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len(), "a path once");
        assert!(
            factors.iter().all(|(_, v)| !v.is_object()),
            "an object is walked into"
        );
        let report = run_with(&small(), content).unwrap();
        let value = report.json_value();
        assert_eq!(
            value["meta"]["factors"].as_array().unwrap().len(),
            factors.len()
        );
    }

    #[test]
    fn the_food_and_relief_maps_cover_the_tribes_land() {
        let report = run_with(&small(), content()).unwrap();
        let value = report.json_value();
        let bearers = &value["bearers"];
        let kinds = bearers["kinds"].as_array().unwrap().len();
        let cells = bearers["cells"].as_array().unwrap();
        assert!(
            !cells.is_empty(),
            "the land around the camp bears something"
        );
        for cell in cells {
            let per_kind = cell[3].as_array().unwrap();
            assert!(
                per_kind
                    .iter()
                    .all(|k| usize::try_from(k[0].as_u64().unwrap()).unwrap() < kinds)
            );
            assert!(per_kind.len() <= 3, "the three most numerous kinds");
            let counts: Vec<u64> = per_kind.iter().map(|k| k[1].as_u64().unwrap()).collect();
            assert!(
                counts.windows(2).all(|w| w[0] >= w[1]),
                "the most numerous first"
            );
            assert!(
                !counts.is_empty() && counts.iter().all(|&n| n > 0),
                "a cell only with bearers"
            );
        }
        let relief = &value["relief"];
        let size = relief["size"].as_array().unwrap();
        let (w, h) = (size[0].as_u64().unwrap(), size[1].as_u64().unwrap());
        assert_eq!(relief["dm"].as_array().unwrap().len() as u64, w * h);
        assert_eq!(
            relief["cell_tiles"].as_u64().unwrap(),
            u64::from(report.map_scale.max(1) * 2)
        );
    }

    #[test]
    fn the_people_are_born_at_the_camp_and_counted_once_an_hour() {
        let report = run_with(&small(), content()).unwrap();
        assert_eq!(report.people.len(), 5, "five people, five pages");
        assert_eq!(
            report.ticks,
            2 * 16_200,
            "two days of 16,200 ticks at one tick a second"
        );
        // Tick 0 and then 24 times a day: 48 in two days.
        assert_eq!(report.samples.len(), 1 + 48);
        assert_eq!(report.samples[0].alive, 5);
        let births = report
            .chronicle
            .iter()
            .filter(|e| e.what.contains("is born at"))
            .count();
        assert_eq!(births, 5);
        for person in report.people.values() {
            let at = person.born_at.expect("born somewhere");
            assert!(
                (at.x - report.camps[0].x).abs() <= 3 && (at.y - report.camps[0].y).abs() <= 3,
                "born by the camp: {at:?} against {:?}",
                report.camps[0]
            );
            let expected = match person.death {
                None => 1 + 48,
                Some((tick, ..)) => usize::try_from(tick / 300).expect("small") + 1,
            };
            assert!(
                person.gauges.len() <= 1 + 48 && person.gauges.len() + 1 >= expected,
                "its gauges 24 times a day while it lives: {} for {:?}",
                person.gauges.len(),
                person.death
            );
        }
        assert!(
            report.chronicle.iter().any(|e| e.what == "day 2 begins"),
            "the days are in the chronicle"
        );
    }

    #[test]
    fn every_death_has_its_cause_in_the_chronicle_and_on_the_page() {
        // Standing still with no brain, nobody drinks and nobody shelters:
        // the people die within the run, of thirst (D34: mortal in two to
        // three days) or of the nights' cold on the way there.
        let settings = Settings {
            days: 6,
            brain: false,
            ..small()
        };
        let report = run_with(&settings, content()).unwrap();
        let dead: Vec<_> = report
            .people
            .values()
            .filter(|p| p.death.is_some())
            .collect();
        assert_eq!(dead.len(), 5, "nobody drinks without a brain: all five die");
        for person in dead {
            let (tick, cause, _) = person.death.expect("dead");
            assert!(
                matches!(cause, Death::Dehydrated | Death::Froze),
                "no food is counted yet (hunger a day is 0): {cause:?}"
            );
            assert!(
                person
                    .entries
                    .iter()
                    .any(|e| e.tick == tick && e.what.contains("dies of"))
            );
        }
        let lines = report
            .chronicle
            .iter()
            .filter(|e| e.what.contains("dies of"))
            .count();
        assert_eq!(lines, 5);
        assert_eq!(report.samples.last().map(|s| s.alive), Some(0));
        let html = report.fixed();
        assert!(html.contains("<h2>The map</h2>") && html.contains("data:image/png;base64,"));
        assert!(html.contains("<polyline") && html.contains("<h2>The chronicle</h2>"));
        assert!(html.contains(&format!(
            "<details><summary>{} (tribe A, a woman of 18 at the start) — died on day",
            name(&report.people, BodyId(1))
        )));
        assert!(html.contains("none (the control run)"));
        assert!(
            html.contains("thirst a day 33"),
            "the needs' rates are named with the factors"
        );
    }

    #[test]
    fn the_picture_is_the_map_at_most_512_px_a_side() {
        let report = run_with(&small(), content()).unwrap();
        assert_eq!(report.map_scale, 1);
        assert_eq!(&report.map_png[16..24], &[0, 0, 0, 50, 0, 0, 0, 50]);
    }

    #[test]
    fn with_the_brain_nobody_dies_of_thirst_beside_the_river() {
        // The plan's small trial: five people, the 50 × 50 patch, ten days.
        // Thirst alone: the patch bears nothing in spring, and the fat
        // reserve, 300 MJ since 22 November 2026, carries ten days of
        // hunger. Hunger stays on: since the weighing by sequences decides
        // (lot P1 of the thought, 15 December 2026), every price is read in
        // days of need, and a body needing nothing would read any walk to
        // water as priceless.
        let settings = Settings {
            days: 10,
            ..small()
        };
        let report = run_checked(&settings, content());
        for (id, person) in &report.people {
            assert!(
                !matches!(person.death, Some((_, Death::Dehydrated, _))),
                "person {} died of thirst beside the river",
                id.0
            );
            // A child born in the run (6 game days of pregnancy since
            // the calendar v1) drinks its mother's milk. One starved
            // before the tenth day (the fat on the season's clock, lot 1d:
            // some 6 journées of a man's need) drank while it lived.
            assert!(
                person.born_in_run || person.death.is_some() || person.drinks >= 10,
                "person {} drank {} times in ten days",
                id.0,
                person.drinks
            );
            assert!(
                person.born_in_run
                    || person.thoughts > 0
                        && person
                            .entries
                            .iter()
                            .any(|e| e.what.starts_with("thirsty: "))
            );
        }
        assert!(report.fixed().contains("the minimal one (sim::brain)"));
    }

    #[test]
    fn a_home_change_names_the_campements_left_and_joined() {
        // 2 December 2026, the project lead on the lab's thread of
        // departures: « on ne comprend pas de où à où ». Each change is
        // measured with the campement of the dawn before and the one its
        // new home is of.
        // Ten on seed 5: since the illness changed (D68), the five of seed
        // 1 no longer move within forty days, nor those of seeds 1 to 8
        // since the sick body; ten of seed 2 do (tried 3 December 2026).
        // Since a body falls asleep only lying down (D34, amended 3 December
        // 2026), none of seeds 1 to 6 nor 8 to 10 move within forty days;
        // seed 7 does (tried the same day). Each change of the brain moved
        // the seed that moves: the first of twelve seeds that moves is
        // taken (3 December 2026, the waste hunt).
        // The moves as before the doubt (D67): on this small run the one
        // move it would call rests on a memory of another season, worth a
        // fortieth of a day; doubted, it is refused. And as before the
        // cough heard and the kept water drunk (D68): with them, none of
        // ten moves on seeds 1 to 6 (supposed: the beliefs that blamed the
        // camp, and left it, blame the cough or the water, which no lever
        // answers yet). Since a move is again called only when pushed (4
        // December 2026, the night lot 5 corrected), none of seeds 1 to 21
        // moves within forty days; seed 22 does (tried the same day): the
        // first of twelve seeds from 22 that moves is taken. With the ways
        // round searched (lot 2b of the mental map, 4 December 2026) none
        // of seeds 22 to 34 moves within forty days; seed 35 does (tried
        // the same day): the first of twelve seeds from 35 is taken. N1
        // (10 December 2026, the hearth a place, whose a thing is a
        // belief): none of 35 to 47 moves, seed 48 does; twelve from 37.
        // The handful taken back (N1, 10 December 2026): none of 1 to 12
        // moves, seed 13 does; twelve from 2. The place weighed (D1, 11
        // December 2026, settling a whole journée): none of 2 to 40 moves,
        // seed 41 does; twelve from 30. The share of one's own (D2, 11
        // December 2026: a small camp holds together): none of 30 to 41
        // moves within forty journées, with ten nor with twenty; with ten
        // over eighty journées, seed 41 does (tried the same day). The
        // worlds weighed (lot 1, 11 December 2026): none of 1 to 51 moves
        // within eighty journées, seed 52 does; twelve from 41.
        let mut rules = content().clone();
        rules.needs.doubt = None;
        if let Some(learning) = rules.needs.learning.as_mut() {
            learning
                .clues
                .retain(|(name, _)| name != "near_cough" && name != "drank_kept");
        }
        let report = (41..=52)
            .map(|seed| {
                let settings = Settings {
                    days: 80,
                    seed,
                    people: 10,
                    ..small()
                };
                run_checked(&settings, &rules)
            })
            .find(|report| !report.home_changes.is_empty())
            .expect("somebody moved in eighty journées on one of twelve seeds");
        for c in &report.home_changes {
            assert!(c.camp_to.is_some(), "a new home is of a campement: {c:?}");
            if c.day > 1 {
                assert!(c.camp_from.is_some(), "an old home was of one: {c:?}");
            }
        }
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert!(json["home_changes"][0].get("camp_to").is_some());
    }

    #[test]
    fn two_tribes_are_born_at_their_two_camps_and_live_there() {
        // The control run (D50): with trials, a body in distress on the
        // bare patch may set its home elsewhere by the fourth day.
        let settings = Settings {
            tribes: 2,
            days: 4,
            trials: false,
            ..small()
        };
        let report = run_checked(&settings, content());
        assert_eq!(report.camps.len(), 2);
        assert_eq!(report.people.len(), 10, "five a tribe");
        let far = |a: Pos, b: Pos| (a.x - b.x).abs().max((a.y - b.y).abs());
        for (&id, person) in &report.people {
            let home = report.camps[usize::from(person.tribe)];
            assert!(far(person.born_at.unwrap(), home) <= 3, "born by its camp");
            assert!(
                person.death.is_none(),
                "nobody dies in four days: {id:?} {:?} {person:?}",
                person.death
            );
            // Its home is its camp (1 December 2026: where it stands at
            // the run's end no longer tells, since the dawn's twilight is
            // light enough to go looking before the sun is up). The
            // patch's camps are four tiles apart, nearer than
            // [`HOME_TILES`].
            let lives = person.ways.unwrap().home;
            // Unless it set off to another home (a project, decision lot
            // 4): the place (D70) changed who goes where in four days.
            if report.home_moves.iter().any(|m| m.body == id) {
                continue;
            }
            // Or it called or joined a move (pushed and better graded, the
            // decision of 24 November 2026 restored on 4 December 2026:
            // seed 0 calls one on the fourth day), or the one it keeps to
            // (a parent, a spouse) did or tried another home.
            let moved = |b: BodyId| {
                report.move_calls.iter().any(|c| {
                    c.caller == b || c.weighed.iter().any(|(w, _)| w.body == b && w.joined)
                }) || report.goals.iter().any(|g| g.body == b)
            };
            let kin = [person.mother, person.father]
                .into_iter()
                .flatten()
                .chain(person.partners.iter().map(|&(_, s)| s));
            if moved(id) || kin.into_iter().any(moved) {
                continue;
            }
            // Its home is where it lay (D70): each dawn it may move as far
            // as [`HOME_TILES`] from tonight's bed, chosen within its
            // campement's reach of its home (`camps.chain_tiles`, D70
            // amended 15 December 2026: by its spouse and its young), so
            // as many times over as dawns in the run.
            let dawns = i32::try_from(settings.days).unwrap();
            let chain = i32::try_from(content().needs.camps.chain_tiles).unwrap();
            assert!(
                far(lives, home) <= (sim::brain::HOME_TILES + chain) * dawns,
                "it lives at its own camp: {lives:?}, its camp {home:?}"
            );
        }
        assert_eq!(report.samples[0].alive_by_tribe, [5, 5]);
        let html = report.fixed();
        assert!(html.contains("camp B at") && html.contains("(tribe B, "));
    }

    /// The plan's small trial on the real world: two tribes of five, either
    /// side of the river, ten days. Run by hand: the continent is born
    /// first, some fifteen seconds in release.
    #[test]
    #[ignore = "the vivarium's world takes some 15 s to be born; run by hand: cargo test --release -p vivarium -- --ignored"]
    fn the_worth_frame_at_zero_gives_the_same_run_as_without_it() {
        // D61: the frame built once reproduces the behaviour before it;
        // its pieces are switched on one by one afterwards.
        let settings = Settings {
            world: WorldKind::Vivarium,
            tribes: 2,
            days: 8,
            ..small()
        };
        let mut off = content().clone();
        off.needs.worth = sim::content::Worth::default();
        let mut zero = off.clone();
        zero.needs.worth = sim::content::Worth {
            shift_percent_by_permille: sim::content::Worth::placeholders()
                .shift_percent_by_permille,
            drowsy_from: 80,
            ..sim::content::Worth::default()
        };
        let a = run_with(&settings, &off).unwrap();
        let b = run_with(&settings, &zero).unwrap();
        let json = b.fatigue.json();
        let turns = &json["turns"];
        let made: u64 = ["home", "stay", "on"]
            .iter()
            .map(|k| turns[*k]["count"].as_u64().unwrap())
            .sum();
        assert!(made > 0, "the trips' choice was made");
        assert_eq!(a.fixed(), b.fixed());
        assert_eq!(a.chronicle, b.chronicle);
        assert_eq!(a.samples, b.samples);
        // The same gauges and choices; the fatigue felt is told only with
        // the frame on.
        let was = a.fatigue.json();
        for key in ["noon", "dusk", "collapses"] {
            assert_eq!(was[key], json[key], "{key}");
        }
        for kind in ["home", "stay", "on"] {
            for key in ["count", "balance_mean"] {
                assert_eq!(was["turns"][kind][key], turns[kind][key], "{kind} {key}");
            }
        }
    }

    #[test]
    #[ignore = "the vivarium's world takes some 15 s to be born; run by hand: cargo test --release -p vivarium -- --ignored"]
    fn two_tribes_of_five_live_ten_days_either_side_of_the_river() {
        let settings = Settings {
            world: WorldKind::Vivarium,
            tribes: 2,
            days: 10,
            ..small()
        };
        let report = run_with(&settings, content()).unwrap();
        for (id, person) in &report.people {
            assert!(
                person.death.is_none(),
                "person {} died: {:?}",
                id.0,
                person.death
            );
            let home = report.camps[usize::from(person.tribe)];
            let end = person.last_at.unwrap();
            assert!(
                (end.x - home.x).abs() <= 64 && (end.y - home.y).abs() <= 64,
                "person {} ends by its own camp, not stuck away: {end:?} against {home:?}",
                id.0
            );
        }
    }

    /// The keys of `docs/10-vivarium-data.md`: the first column of its
    /// table, `[]` for every element of an array, `*` for any key.
    fn documented_keys() -> Vec<String> {
        let doc = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/10-vivarium-data.md"),
        )
        .expect("docs/10 is in the repository");
        // A row may name several keys of one parent in its first cell:
        // `a[].b`, `.c`, `d` stand for `a[].b`, `a[].c` and `a[].d`.
        let mut keys = Vec::new();
        for line in doc.lines() {
            let Some(rest) = line.strip_prefix("| ") else {
                continue;
            };
            let cell = &rest[..rest.find(" |").unwrap_or(rest.len())];
            let mut first: Option<String> = None;
            for (i, part) in cell.split('`').enumerate() {
                if i % 2 == 0 {
                    if !part.trim().trim_matches(',').trim().is_empty() {
                        break;
                    }
                    continue;
                }
                let tail = part.strip_prefix('.').unwrap_or(part);
                let key = match &first {
                    Some(f)
                        if f.contains('.') && (part.starts_with('.') || !part.contains('.')) =>
                    {
                        format!("{}.{tail}", &f[..f.rfind('.').unwrap_or(0)])
                    }
                    _ => part.to_owned(),
                };
                first.get_or_insert_with(|| key.clone());
                keys.push(key);
            }
        }
        keys
    }

    /// Whether `path` is in `value`: a key present (`null` counts, and a
    /// `null` or an empty array on the way has nothing more to check) in
    /// every element of every array on the way.
    fn has_path(value: &serde_json::Value, path: &str) -> bool {
        let (head, tail) = path
            .split_once('.')
            .map_or((path, None), |(h, t)| (h, Some(t)));
        let (key, array) = head.strip_suffix("[]").map_or((head, false), |k| (k, true));
        let rest = |v: &serde_json::Value| v.is_null() || tail.is_none_or(|t| has_path(v, t));
        let Some(object) = value.as_object() else {
            return false;
        };
        let targets: Vec<&serde_json::Value> = if key == "*" {
            object.values().collect()
        } else {
            match object.get(key) {
                Some(v) => vec![v],
                None => return false,
            }
        };
        targets.iter().all(|next| {
            if array {
                next.as_array().is_some_and(|items| items.iter().all(rest))
            } else {
                rest(next)
            }
        })
    }

    /// Every key path of `value`, `[]` for an array of objects; arrays
    /// of scalars and of arrays are leaves.
    fn paths_of(value: &serde_json::Value, prefix: &str, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(fields) => {
                for (key, item) in fields {
                    let path = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    out.push(path.clone());
                    paths_of(item, &path, out);
                }
            }
            serde_json::Value::Array(items) if items.iter().any(serde_json::Value::is_object) => {
                let last = out.pop().expect("the array's own path");
                out.push(format!("{last}[]"));
                for item in items {
                    paths_of(item, &format!("{last}[]"), out);
                }
            }
            _ => {}
        }
    }

    /// Whether `path` is one of `documented`, or leads to one (`years[]`
    /// to `years[].tribe`), `*` matching any one key.
    fn documented(path: &str, documented: &[String]) -> bool {
        documented.iter().any(|doc| {
            let a: Vec<&str> = doc.split('.').collect();
            let b: Vec<&str> = path.split('.').collect();
            a.len() >= b.len()
                && a.iter().zip(&b).all(|(x, y)| {
                    let x = x.trim_end_matches("[]");
                    x == "*" || x == y.trim_end_matches("[]")
                })
        })
    }

    #[test]
    fn homes_link_into_one_group_link_by_link_and_not_beyond_reach() {
        let homes = [
            Pos::new(0, 0),
            Pos::new(60, 0),
            Pos::new(120, 10),
            Pos::new(300, 300),
        ];
        let group = linked(&homes, 64);
        assert_eq!(group[0], group[1]);
        assert_eq!(group[1], group[2], "linked through the middle home");
        assert_ne!(group[0], group[3]);
        assert_eq!(tiles_apart(homes[0], homes[2]), 120);
    }

    #[test]
    fn the_land_food_counts_every_noon_and_every_pick() {
        let settings = Settings {
            days: 6,
            tribes: 2,
            ..small()
        };
        let report = run_checked(&settings, &forced_trials());
        let land = &report.land_food;
        assert!(land.chunks > 0);
        assert!(land.plants.iter().sum::<u64>() > 0, "{land:?}");
        let days: Vec<u64> = land.days.iter().map(|d| d.day).collect();
        assert_eq!(days, (1..=6).collect::<Vec<_>>());
        for day in &land.days {
            assert_eq!(day.near.len(), 2);
            for (_, [half, whole]) in day.near.iter().flatten() {
                assert!(half <= whole, "{day:?}");
            }
        }
        // Spring bears something on the valley.
        assert!(land.days.iter().any(|d| d.map_kj > 0));
        // The picks are the gatherers' own, joule for joule.
        let picked: u64 = land
            .picked_g
            .iter()
            .flat_map(|(_, _, row)| row.iter().zip(&land.kj_per_kg))
            .map(|(g, kj)| g * u64::from(*kj))
            .sum();
        let gathered: u64 = report.people.values().map(|p| p.gathered_j).sum();
        assert_eq!(picked, gathered);
    }

    #[test]
    fn the_gathering_measure_counts_the_looks_the_corners_and_the_rates() {
        let settings = Settings { days: 3, ..small() };
        let report = run_checked(&settings, &forced_trials());
        let m = &report.gathering_measure;
        let looks: u64 = sim::brain::LOOKS
            .iter()
            .map(|name| m["looks"][*name].as_u64().unwrap())
            .sum();
        assert!(looks > 0, "{m}");
        let corners = &m["corners"];
        let by_plants: u64 = corners["by_plants"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap())
            .sum();
        assert_eq!(by_plants, corners["runs"].as_u64().unwrap(), "{m}");
        let seasons = m["rates"]["by_season"].as_array().unwrap();
        assert!(!seasons.is_empty(), "{m}");
        // The food gathered is the gatherers' own, kilojoule for kilojoule
        // (within the rounding of each row).
        let rows: Vec<&serde_json::Value> = seasons
            .iter()
            .flat_map(|s| s["bodies"].as_array().unwrap())
            .collect();
        let kj: u64 = rows.iter().map(|row| row[1].as_u64().unwrap()).sum();
        let gathered: u64 = report.people.values().map(|p| p.gathered_j).sum::<u64>() / 1000;
        let rounding = u64::try_from(rows.len()).unwrap();
        assert!(
            kj <= gathered && gathered <= kj + rounding,
            "{kj} {gathered}"
        );
    }

    #[test]
    fn the_walks_are_traced_point_by_point_with_their_reasons() {
        let settings = Settings { days: 3, ..small() };
        let report = run_checked(&settings, &forced_trials());
        let json = report.walks.json();
        assert!(json["seen_chunks"].as_u64().unwrap() > 0);
        assert!(json["seen_chunks"].as_u64() <= json["chunks"].as_u64());
        let (planned, failed) = (
            json["path_searches"].as_u64().unwrap(),
            json["path_searches_failed"].as_u64().unwrap(),
        );
        assert!(planned > 0 && failed <= planned, "{json}");
        // Only the searches made can fail: those of a target in sight.
        let (in_sight, no_way) = (
            json["path_searches_in_sight"].as_u64().unwrap(),
            json["walks_with_no_way"].as_u64().unwrap(),
        );
        assert!(failed <= in_sight && failed <= no_way, "{json}");
        assert!(json["grown_walked_m"].as_u64().unwrap() > 0, "{json}");
        let text = report.walks.lines();
        let mut lines = text.lines();
        let head: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
        let codes: Vec<&str> = head["codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap())
            .collect();
        assert!(codes.iter().any(|c| c.starts_with("walk:")), "{codes:?}");
        let mut days = 0;
        let mut points = 0;
        for line in lines {
            let day: serde_json::Value = serde_json::from_str(line).unwrap();
            days += 1;
            for flat in day["people"].as_object().unwrap().values() {
                let flat = flat.as_array().unwrap();
                assert_eq!(flat.len() % 4, 0);
                points += flat.len() / 4;
                // Each body standing at dawn starts its journée there.
                assert_eq!(
                    codes[usize::try_from(flat[3].as_u64().unwrap()).unwrap()],
                    "dawn"
                );
                let ticks: Vec<u64> = flat
                    .iter()
                    .step_by(4)
                    .map(|t| t.as_u64().unwrap())
                    .collect();
                assert!(ticks.windows(2).all(|w| w[0] <= w[1]), "{ticks:?}");
            }
        }
        // The three journées, and the dawn the last tick begins.
        assert_eq!(days, 4);
        assert_eq!(json["trace_points"].as_u64(), Some(points as u64));
    }

    #[test]
    fn the_data_holds_the_documented_keys_and_no_other() {
        // The well's count is written only when asked (`--count-well`).
        let settings = Settings {
            days: 6,
            tribes: 2,
            count_well: true,
            count_trust: true,
            ..small()
        };
        // Forced calm too (D83, 27 December 2026): its people eat what is
        // under their hand and no longer end a journée of this patch
        // hungry, the distress the forced trials waited for.
        let mut content = forced_trials();
        content.needs.trials.calm_try_permille_by_will = vec![(0, 1000)];
        let report = run_checked(&settings, &content);
        assert!(
            !report.trials.is_empty(),
            "trials are forced, so there are some"
        );
        let text = report.json();
        let value: serde_json::Value = serde_json::from_str(&text).expect("the file parses");
        assert_eq!(value["meta"]["format"], json::FORMAT);
        let date = value["meta"]["timing"]["run_date"].as_str().unwrap();
        assert!(date.len() == 20 && date.ends_with('Z'), "{date}");
        assert_eq!(
            value["people"].as_array().unwrap().len(),
            report.people.len()
        );
        assert_eq!(
            value["curves"]["alive_by_tribe"].as_array().unwrap().len(),
            2
        );
        assert!(value["curves"]["points"].as_u64().unwrap() <= 1200);
        let keys = documented_keys();
        assert!(keys.len() > 100, "docs/10 lists {} keys", keys.len());
        for key in &keys {
            assert!(has_path(&value, key), "{key} is documented but not written");
        }
        let mut written = Vec::new();
        paths_of(&value, "", &mut written);
        written.sort();
        written.dedup();
        for path in &written {
            assert!(
                documented(path, &keys),
                "{path} is written but not documented"
            );
        }
    }

    #[test]
    fn the_known_places_and_the_rumours_are_written_whole() {
        let settings = Settings {
            days: 12,
            tribes: 2,
            people: 6,
            ..small()
        };
        let report = run_checked(&settings, &forced_trials());
        let value: serde_json::Value =
            serde_json::from_str(&report.json()).expect("the file parses");
        let mut places = 0;
        for y in value["years"].as_array().unwrap() {
            let k = &y["knowledge"];
            if k.is_null() {
                continue;
            }
            let known = k["where"].as_array().unwrap();
            let count = usize::try_from(k["places"].as_u64().unwrap()).unwrap();
            assert_eq!(known.len(), count.min(KNOWN_PLACES_KEPT), "{y}");
            let heard = known.iter().filter(|p| p[2] == 0).count();
            assert_eq!(
                u64::try_from(heard).unwrap(),
                k["heard_only"].as_u64().unwrap(),
                "{y}"
            );
            let keys: Vec<(i64, i64)> = known
                .iter()
                .map(|p| (p[0].as_i64().unwrap(), p[1].as_i64().unwrap()))
                .collect();
            assert!(
                keys.windows(2).all(|w| w[0] < w[1]),
                "in key order, each once"
            );
            places += known.len();
        }
        assert!(places > 0, "the bodies know some places");
        for t in 0..2u8 {
            let name = tribe_name(t).to_string();
            let all: u64 = value["years"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|y| y["tribe"] == name.as_str())
                .map(|y| y["fire"]["dispelled"].as_u64().unwrap())
                .sum();
            let found = value["found"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["tribe"] == name.as_str())
                .unwrap();
            assert_eq!(
                found["heard"]["dispelled"].as_u64().unwrap(),
                all,
                "every rumour, not the first {RUMOURS_KEPT}"
            );
        }
    }

    #[test]
    fn the_data_years_agree_with_the_page() {
        let settings = Settings {
            days: 6,
            tribes: 2,
            ..small()
        };
        let report = run_checked(&settings, &forced_trials());
        let value = report.json_value();
        let html = report.full_html();
        let years = value["years"].as_array().unwrap();
        assert_eq!(years.len(), report.years().len());
        for (y, year) in years.iter().zip(report.years()) {
            let d = &y["deaths"];
            let row = format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td>",
                y["tribe"].as_str().unwrap(),
                y["year"],
                y["population"]
            );
            assert!(html.contains(&row), "{row} is not on the page");
            let causes = format!(
                "<td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}",
                y["births"], d["illness"], d["old_age"], d["childbirth"], d["hunger"]
            );
            assert!(html.contains(&causes), "{causes} is not on the page");
            assert_eq!(y["population"], year.population);
            assert_eq!(y["births"], year.births);
            assert_eq!(y["deaths_total"], year.deaths.iter().sum::<u32>());
            assert_eq!(y["trials"], year.trials);
            assert_eq!(y["kept"], year.kept);
            assert_eq!(y["copied"], year.copied);
            let food = &report.food[&(year.tribe, year.year)];
            assert_eq!(y["food"]["gathered_kj"], food.gathered_j / 1000);
            let food_row = format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td>",
                y["tribe"].as_str().unwrap(),
                y["year"],
                y["food"]["start_kj"],
                y["food"]["gathered_kj"],
                y["food"]["eaten_kj"]
            );
            assert!(html.contains(&food_row), "{food_row} is not on the page");
        }
        for (id, person) in &report.people {
            let p = value["people"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id.0)
                .expect("every person is in the data");
            match person.death {
                Some((tick, ..)) => assert_eq!(p["died"]["day"], tick / report.ticks_per_day() + 1),
                None => assert!(p["died"].is_null()),
            }
            assert_eq!(p["trials"].as_array().unwrap().len(), person.trials.len());
        }
    }

    #[test]
    fn the_presence_counts_the_living_once_a_day_at_noon() {
        let settings = Settings { days: 3, ..small() };
        let report = run_checked(&settings, content());
        let counted: u32 = report.presence.values().flat_map(|c| c.values()).sum();
        let people = u32::try_from(report.people.len()).unwrap();
        assert!(
            counted > 0 && counted <= people * 3,
            "{counted} standings for {people} people over three noons"
        );
        assert!(
            report
                .presence
                .keys()
                .all(|&(tribe, year)| tribe == 0 && year == 1)
        );
        for &(cx, cy) in report.presence.values().flat_map(BTreeMap::keys) {
            assert!(cx < 50_u32.div_ceil(PRESENCE_CELL_TILES));
            assert!(cy < 50_u32.div_ceil(PRESENCE_CELL_TILES));
        }
        let value = report.json_value();
        assert_eq!(value["presence"][0]["cell_tiles"], PRESENCE_CELL_TILES);
        assert!(
            value["map"]["data_uri"]
                .as_str()
                .unwrap()
                .starts_with("data:image/png;base64,")
        );
        assert_eq!(value["map"]["tiles"], json!([50, 50]));
    }

    #[test]
    fn the_positions_are_the_living_at_each_noon_in_id_order() {
        let settings = Settings { days: 3, ..small() };
        let report = run_checked(&settings, content());
        let per_day = report.ticks_per_day();
        assert_eq!(
            report
                .positions
                .iter()
                .map(|(day, _)| *day)
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        let mut listed = 0_u32;
        for (day, standing) in &report.positions {
            assert!(!standing.is_empty(), "day {day}: nobody at noon");
            let noon = (day - 1) * per_day + per_day / 2;
            for pair in standing.windows(2) {
                assert!(pair[0].0 < pair[1].0, "day {day}: ids out of order");
            }
            for &(id, pos) in standing {
                let person = report.people.get(&id).expect("a body is a person");
                assert!(
                    person.death.is_none_or(|(tick, ..)| tick >= noon),
                    "day {day}: person {} was dead at noon",
                    id.0
                );
                assert!((0..50).contains(&pos.x) && (0..50).contains(&pos.y));
            }
            listed += u32::try_from(standing.len()).unwrap();
        }
        // The presence grid counts the same bodies at the same noons.
        let counted: u32 = report.presence.values().flat_map(|c| c.values()).sum();
        assert_eq!(listed, counted);
        let value = report.json_value();
        let days = value["positions"].as_array().unwrap();
        assert_eq!(days.len(), 3);
        assert_eq!(days[0][0], 1);
        let first = &report.positions[0].1[0];
        assert_eq!(days[0][1][0], json!([first.0.0, first.1.x, first.1.y]));
        let text = report.json();
        assert!(
            text.contains("\n  \"positions\": [\n    [1, [["),
            "a day a line: {}",
            &text[text.find("\"positions\"").unwrap()..][..40]
        );
    }

    #[test]
    fn the_same_settings_give_the_same_data() {
        let a = run_with(&small(), content()).unwrap();
        let b = run_with(&small(), content()).unwrap();
        assert_eq!(a.json_value(), b.json_value());
        let strip = |text: String| -> serde_json::Value {
            let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
            v["meta"].as_object_mut().unwrap().remove("timing");
            v
        };
        assert_eq!(strip(a.json()), strip(b.json()));
    }
}
