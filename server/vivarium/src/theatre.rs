//! The theatre, version 1, « la loupe » (D74, 24 December 2026): a real
//! instant of a run frozen, a few persons watched for some game minutes,
//! what they think and do told twice, as a story in plain French and as
//! a technical trace.
//!
//! **What it does.** The run is replayed to the instant asked by the
//! run's own loop. There, at the end of the turn, its state (the
//! [`World`], the [`Brains`] and the [`Turn`]) is copied. The copy left
//! as it is, the scene of origin, is played with the run's own turn
//! ([`Turn::play`]); then one copy per variant, each with one thing of
//! the frame changed through a door the world already opens (food laid,
//! a fire, a reserve of fat).
//!
//! **Its own test, the fidelity line.** The run goes on for the same
//! minutes, and the scene of origin is set against it turn by turn (every
//! decision, every body). The mark ✅ or ❌ is put there and nowhere else.
//!
//! **Its guard.** A scene sets a situation, never what a person does. It
//! holds no expected outcome, no threshold and no colour on a choice,
//! and no number is ever set from a scene; a lot's entry stays a run.
//!
//! **The story's lexicon** is one function, `words`: one entry per
//! `Fact`, each fact naming the event of the world or of the brain it
//! reads. Nothing is told that neither records: no feeling the brain
//! does not hold. The wording is fixed templates, the same twice.
//!
//! The texts are French, for the project lead; the code is English.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::time::Instant;

use sim::brain::{Brains, Decision, News, NightLived, OpenAct, PAGE_NEEDS, Page, Wake, Why};
use sim::map::Pos;
use sim::{BodyId, Content, Event, Intention, Place, Sex, World};

use crate::RunError;
use crate::turn::Turn;

/// A game minute of stillness told in the story: a watched person whose
/// head has not thought again for this long is said so (réglé: a matter
/// of what is printed, read by nothing).
const STILL_MINUTES: u64 = 10;

/// How far a fire is named in the place's line, in tiles (réglé: a
/// matter of what is printed).
const FIRE_TOLD_TILES: u64 = 30;

/// One thing of the frame changed in a copy of the instant, through a
/// door the world already opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Variant {
    /// `food <kJ> near <person>`: food laid on the ground beside it
    /// ([`World::spawn_item`]), of the food most things of the world are
    /// made of at that instant.
    Food {
        /// Its energy, in kilojoules.
        kj: u32,
        /// Beside whom.
        near: String,
    },
    /// `fire near <person>`: one branch of the tree's drop burning two
    /// metres from it ([`World::set_burning`]), the least fire there is.
    Fire {
        /// Beside whom.
        near: String,
    },
    /// `fat <percent> of <person>`: its reserve of fat set
    /// ([`World::set_reserve_percent`]); a state set by hand, said so.
    Fat {
        /// The share of its reserve left, in percent.
        percent: u32,
        /// Whose.
        of: String,
    },
}

impl Variant {
    /// A variant read from its plain form.
    ///
    /// # Errors
    ///
    /// The form is none of the three.
    pub fn parse(text: &str) -> Result<Self, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let number = |w: &str| {
            w.trim_end_matches('%')
                .parse::<u32>()
                .map_err(|_| format!("--scene-variant \"{text}\": {w} is not a number"))
        };
        match words.as_slice() {
            ["food", kj, "near", who] => Ok(Self::Food {
                kj: number(kj)?,
                near: (*who).to_owned(),
            }),
            ["fire", "near", who] => Ok(Self::Fire {
                near: (*who).to_owned(),
            }),
            ["fat", percent, "of", who] => Ok(Self::Fat {
                percent: number(percent)?.min(100),
                of: (*who).to_owned(),
            }),
            _ => Err(format!(
                "--scene-variant \"{text}\": one of \"food <kJ> near <person>\", \
                 \"fire near <person>\", \"fat <percent> of <person>\""
            )),
        }
    }
}

/// A scene asked of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    /// Its instant on the game clock: the journée (from 1), the hour and
    /// the minute.
    pub at: (u64, u32, u32),
    /// The persons watched, each by its number or its name.
    pub watch: Vec<String>,
    /// The game minutes played.
    pub minutes: u32,
    /// The variants, one copy each.
    pub variants: Vec<Variant>,
    /// The content's path, for the scene's address.
    pub content: String,
    /// The sources' git commit, for the scene's address.
    pub sources: String,
}

impl Scene {
    /// The tick the copy is taken at the end of.
    #[must_use]
    pub fn tick(&self, hours: Hours) -> u64 {
        let (day, hour, minute) = self.at;
        (day.saturating_sub(1) * hours.per_day + hours.tick_of_day(hour, minute)).max(1)
    }

    /// The turns played from there.
    #[must_use]
    pub fn turns(&self, hours: Hours) -> u64 {
        hours.ticks(self.tick(hours), u64::from(self.minutes))
    }
}

/// One played copy's two texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    /// Its folder's name: `origine`, `variante-1`…
    pub name: String,
    /// The story (`histoire.txt`).
    pub story: String,
    /// The trace (`trace.txt`).
    pub trace: String,
}

/// A scene played: its texts, and the real seconds it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    /// The scene of origin first, then each variant.
    pub texts: Vec<Text>,
    /// Whether the scene of origin replayed the run turn for turn.
    pub faithful: bool,
    /// Real seconds each copy took to play, in the texts' order.
    pub copy_s: Vec<f64>,
    /// Real seconds the run took to reach the instant.
    pub reached_s: f64,
}

/// A turn's print: what the fidelity line compares.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Print {
    decisions: Vec<(BodyId, Decision)>,
    bodies: Vec<(BodyId, u64)>,
}

impl Print {
    fn of(world: &World, decisions: &[(BodyId, Decision)]) -> Self {
        let bodies = world
            .bodies()
            .iter()
            .map(|b| {
                let mut hasher = std::hash::DefaultHasher::new();
                format!("{b:?}").hash(&mut hasher);
                (b.id(), hasher.finish())
            })
            .collect();
        Self {
            decisions: decisions.to_vec(),
            bodies,
        }
    }

    /// What differs first between two prints of one turn, in words.
    fn differs(&self, other: &Self, names: &Names) -> Option<String> {
        if self.decisions != other.decisions {
            let who = (0..self.decisions.len().max(other.decisions.len()))
                .find(|&k| self.decisions.get(k) != other.decisions.get(k))
                .and_then(|k| self.decisions.get(k).or(other.decisions.get(k)))
                .map(|d| d.0);
            return Some(format!(
                "une décision de {}",
                who.map_or_else(|| "quelqu'un".to_owned(), |w| names.numbered(w))
            ));
        }
        if self.bodies != other.bodies {
            let who = self
                .bodies
                .iter()
                .zip(&other.bodies)
                .find(|(a, b)| a != b)
                .map(|(a, _)| a.0);
            return Some(format!(
                "le corps de {}",
                who.map_or_else(
                    || "quelqu'un (né ou mort)".to_owned(),
                    |w| names.numbered(w)
                )
            ));
        }
        None
    }
}

/// The people's names and sexes at the instant.
#[derive(Debug, Clone, Default)]
struct Names(BTreeMap<BodyId, (String, bool)>);

impl Names {
    fn of(world: &World, content: &Content) -> Self {
        Self(
            world
                .bodies()
                .iter()
                .map(|b| {
                    let name = crate::spelled(world, content, b.id());
                    (b.id(), (name, b.sex() == Sex::Female))
                })
                .collect(),
        )
    }

    fn name(&self, id: BodyId) -> String {
        match self.0.get(&id) {
            Some((name, _)) if !name.is_empty() => name.clone(),
            Some(_) => format!("la personne {}", id.0),
            None => "un nouveau-né".to_owned(),
        }
    }

    /// « de Mimi », « d'Ithanul ».
    fn de(&self, id: BodyId) -> String {
        let name = self.name(id);
        let vowel = name
            .chars()
            .next()
            .is_some_and(|c| "aeiouyhAEIOUYHÉé".contains(c));
        if vowel {
            format!("d'{name}")
        } else {
            format!("de {name}")
        }
    }

    fn numbered(&self, id: BodyId) -> String {
        format!("{} ({})", self.name(id), id.0)
    }

    fn she(&self, id: BodyId) -> bool {
        self.0.get(&id).is_some_and(|p| p.1)
    }

    /// The person `asked` names: its number, or its name without regard
    /// to case.
    fn find(&self, asked: &str) -> Result<BodyId, String> {
        if let Ok(n) = asked.parse::<u64>() {
            return self
                .0
                .keys()
                .copied()
                .find(|id| u64::from(id.0) == n)
                .ok_or_else(|| {
                    format!("nobody alive bears the number {n} at the scene's instant")
                });
        }
        let found: Vec<BodyId> = self
            .0
            .iter()
            .filter(|(_, (name, _))| name.eq_ignore_ascii_case(asked))
            .map(|(id, _)| *id)
            .collect();
        match found.as_slice() {
            [one] => Ok(*one),
            [] => Err(format!(
                "nobody alive is named {asked} at the scene's instant"
            )),
            many => Err(format!(
                "{asked} names several: give a number among {}",
                many.iter()
                    .map(|id| id.0.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
}

/// A need the body feels, read on its own gauge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Need {
    Hunger,
    Thirst,
    Sleep,
    Cold,
}

const NEEDS: [Need; 4] = [Need::Hunger, Need::Thirst, Need::Sleep, Need::Cold];

/// What a watched body shows at a turn's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State {
    /// Hunger, thirst, sleep and cold as it feels them, in points (0 to
    /// 100).
    felt: [u64; 4],
    /// Its breath spent, in points.
    breath: u64,
    /// The share of its reserve of fat left, in percent.
    fat: u64,
    pain: u8,
    asleep: bool,
    thin: bool,
    weak: bool,
    posture: Posture,
    at: Pos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Posture {
    Asleep,
    Lying,
    Walking,
    Working,
    Standing,
}

impl State {
    fn of(body: &sim::Body, content: &Content) -> Self {
        let c = body.condition();
        let needs = &content.needs;
        let posture = if c.asleep {
            Posture::Asleep
        } else if body.is_lying() {
            Posture::Lying
        } else if body.is_walking() {
            Posture::Walking
        } else if body.work().is_some() {
            Posture::Working
        } else {
            Posture::Standing
        };
        Self {
            felt: [
                c.hunger_felt(needs) / 1000,
                c.thirst_felt(needs) / 1000,
                u64::from(c.fatigue.points()),
                u64::from(c.cold.points()),
            ],
            breath: u64::from(c.tiredness.points()),
            fat: c.reserve_left_j(needs) * 100 / c.reserve_j(needs).max(1),
            pain: c.pain,
            asleep: c.asleep,
            thin: c.is_thin(needs),
            weak: c.is_weak(needs),
            posture,
            at: body.pos(),
        }
    }

    /// A felt gauge's band, of five equal ones: the story's words cut
    /// each gauge alike, and say nothing of what the person does of it.
    fn band(self, need: Need) -> u8 {
        u8::try_from((self.felt[need as usize].min(99)) / 20).unwrap_or(4)
    }

    fn gauges(self) -> String {
        format!(
            "faim={} soif={} sommeil={} froid={} souffle={} graisse={}% douleur={}{}",
            self.felt[0],
            self.felt[1],
            self.felt[2],
            self.felt[3],
            self.breath,
            self.fat,
            self.pain,
            if self.asleep { " endormi" } else { "" }
        )
    }
}

/// Where a walk goes, as the story names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Goal {
    Home,
    Person(BodyId),
    Somewhere,
}

/// One thing the story tells: each names the event of the world or of
/// the brain it reads, and has one sentence in [`words`].
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fact {
    /// Reads a [`Decision`] of [`Intention::MoveTo`] with its [`Why`];
    /// `gives_up` when its walk before had not reached its end.
    Walks {
        to: Goal,
        tiles: u64,
        why: Why,
        gives_up: bool,
    },
    /// Reads a [`Decision`] of [`Intention::Sleep`].
    LiesDown { gives_up: bool },
    /// Reads a [`Decision`] of [`Intention::Wake`].
    Rises,
    /// Reads a [`Decision`] of [`Intention::Gather`].
    Gathers,
    /// Reads a [`Decision`] of [`Intention::PickUp`].
    PicksUp,
    /// Reads a [`Decision`] of [`Intention::Drop`].
    PutsDown,
    /// Reads a [`Decision`] of [`Intention::Feed`], told of the one who
    /// feeds.
    Feeds(BodyId),
    /// Reads another's [`Decision`] of [`Intention::Feed`], told of the
    /// one fed.
    FedBy(BodyId),
    /// Reads a [`Decision`] of [`Intention::Carry`].
    Carries(BodyId),
    /// Reads a [`Decision`] of [`Intention::Follow`].
    Follows(BodyId),
    /// Reads a [`Decision`] of any other gesture of the hands.
    Handles(&'static str),
    /// Reads [`Event::EmbraceAsked`], told of the one who turns.
    Asks(BodyId),
    /// Reads [`Event::EmbraceAsked`], told of the one turned to, who alone
    /// perceives it.
    AskedBy(BodyId),
    /// Reads [`Event::Embraced`]: the act for two ended, told of either.
    Together(BodyId),
    /// Reads the mind's page of a person ([`Page::answers`]): an ask made
    /// of it ended with no answer, one occasion more in what it expects
    /// of that person. The ask left and the refusal seen write the same;
    /// the refusal seen has no event of its own.
    Unanswered(BodyId),
    /// Reads [`Event::BodyAte`].
    Ate,
    /// Reads [`Event::BodyDrank`] and [`Event::DrankFrom`].
    Drank,
    /// Reads the body's sleep ([`sim::Condition::asleep`]) begun.
    FallsAsleep,
    /// Reads the body's sleep ended.
    WakesUp,
    /// Reads [`Event::WokenBy`]: another moving near woke it.
    WokenBy { by: BodyId, tiles: u64 },
    /// Reads [`Event::ActRefused`], [`Event::GatherRefused`],
    /// [`Event::DrinkRefused`] and [`Event::GestureRefused`].
    Refused,
    /// Reads [`Event::MoveRefused`] and [`Event::BodyBlocked`].
    Blocked,
    /// Reads [`Event::Burnt`].
    Burnt,
    /// Reads [`Event::BodyDied`].
    Died,
    /// Reads a felt gauge of the body passing from a band to another
    /// ([`State::band`]).
    Feels { need: Need, from: u8, to: u8 },
    /// Reads the body's pain ([`sim::Condition::pain`]) changing.
    Hurts { more: bool },
    /// Reads the mind's page of a person ([`Brains::pages_held`]): a gain
    /// written with its author.
    Good { by: BodyId, need: usize },
    /// Reads the mind's page of a person: a harm written with its author.
    Harm { by: BodyId, need: usize },
    /// Reads the expectation's news of a result far worse than usual
    /// ([`sim::brain::Expected::news`]), told only when the turn leaves
    /// no doubt whose it is.
    FarWorse,
    /// Reads [`News::Night`] of [`NightLived::WokeCold`].
    WokeCold,
    /// Reads [`News::Night`] of [`NightLived::Fear`].
    Fear,
    /// Reads [`News::Night`] of [`NightLived::FearHeard`].
    FearHeard,
    /// Reads [`News::LostInTheDark`].
    Lost,
    /// Reads [`News::CarerLost`].
    CarerLost(BodyId),
    /// Reads [`News::LaidLost`]: a thing it had laid lies there no more.
    TakenFrom(Option<BodyId>),
    /// Reads the absence of any [`News::Thought`] of the person over a
    /// span: its head did not think again, and what rose meanwhile.
    Still {
        minutes: u64,
        posture: Posture,
        rose: Vec<Need>,
    },
}

/// The words of a need at each band, for a woman or a man.
fn need_words(need: Need, band: u8, she: bool) -> String {
    let e = if she { "e" } else { "" };
    match (need, band) {
        (Need::Hunger, 0) => "n'a pas faim".to_owned(),
        (Need::Hunger, 1) => "a un peu faim".to_owned(),
        (Need::Hunger, 2) => "a faim".to_owned(),
        (Need::Hunger, 3) => "a très faim".to_owned(),
        (Need::Hunger, _) => format!("est affamé{e}"),
        (Need::Thirst, 0) => "n'a pas soif".to_owned(),
        (Need::Thirst, 1) => "a un peu soif".to_owned(),
        (Need::Thirst, 2) => "a soif".to_owned(),
        (Need::Thirst, 3) => "a très soif".to_owned(),
        (Need::Thirst, _) => format!("est assoiffé{e}"),
        (Need::Sleep, 0) => format!("est reposé{e}"),
        (Need::Sleep, 1) => format!("est un peu fatigué{e}"),
        (Need::Sleep, 2) => format!("est fatigué{e}"),
        (Need::Sleep, 3) => format!("est très fatigué{e}"),
        (Need::Sleep, _) => format!("est épuisé{e}"),
        (Need::Cold, 0) => "n'a pas froid".to_owned(),
        (Need::Cold, 1) => "a un peu froid".to_owned(),
        (Need::Cold, 2) => "a froid".to_owned(),
        (Need::Cold, 3) => "a très froid".to_owned(),
        (Need::Cold, _) => format!("est transi{e} de froid"),
    }
}

fn need_name(need: Need) -> &'static str {
    match need {
        Need::Hunger => "sa faim",
        Need::Thirst => "sa soif",
        Need::Sleep => "sa fatigue",
        Need::Cold => "le froid",
    }
}

/// A page's need in words ([`PAGE_NEEDS`]'s order: hunger, cold,
/// company, a thing of its own, its desire, its care): what was gained
/// or lost.
fn page_words(need: usize, good: bool) -> &'static str {
    match (PAGE_NEEDS.get(need).copied().unwrap_or(""), good) {
        ("hunger", true) => "sa faim calmée",
        ("hunger", false) => "de quoi manger en moins",
        ("cold", true) => "moins de froid, près de son feu",
        ("cold", false) => "plus de froid",
        ("company", true) => "une nuit moins seule",
        ("company", false) => "une nuit plus seule",
        ("own", true) => "une chose à soi retrouvée",
        ("own", false) => "une chose à soi perdue",
        ("desire", true) => "son désir calmé",
        ("care", true) => "un petit dont il s'est occupé",
        (_, true) => "un besoin calmé",
        (_, false) => "un besoin laissé sans réponse",
    }
}

/// A distance in game metres with its real equivalent (a tile is a
/// metre; a body covers 3.5 times less ground than a real one).
fn metres(tiles: u64) -> String {
    let real = tiles * 7 / 2;
    if real >= 1000 {
        format!(
            "{tiles} m (environ {},{} km réels)",
            real / 1000,
            real % 1000 / 100
        )
    } else {
        format!("{tiles} m (environ {real} m réels)")
    }
}

fn posture_words(posture: Posture, she: bool) -> &'static str {
    match (posture, she) {
        (Posture::Asleep, _) => "dort",
        (Posture::Lying, true) => "reste couchée, éveillée,",
        (Posture::Lying, false) => "reste couché, éveillé,",
        (Posture::Walking, _) => "marche",
        (Posture::Working, _) => "cueille",
        (Posture::Standing, _) => "reste sur place, debout,",
    }
}

/// The lexicon: the one French sentence of each fact, without its
/// subject's name ([`sentence`] sets it). Fixed templates, no chance.
#[allow(
    clippy::too_many_lines,
    reason = "the whole lexicon in one place, one entry a fact"
)]
fn words(fact: &Fact, she: bool, names: &Names) -> String {
    let il = if she { "elle" } else { "il" };
    let e = if she { "e" } else { "" };
    match fact {
        Fact::Walks {
            to,
            tiles,
            why,
            gives_up,
        } => {
            let goal = match to {
                Goal::Home => "son foyer".to_owned(),
                Goal::Person(p) => names.name(*p),
                Goal::Somewhere => "un endroit".to_owned(),
            };
            let reason = match why {
                Why::Thirst => " pour boire",
                Why::Hunger => " pour manger",
                Why::Explore => " pour chercher, sans savoir où",
                Why::Night => " pour la nuit",
                Why::Home => " pour rentrer",
                Why::Gather => " pour cueillir",
                Why::Hands => " pour un travail de ses mains",
                Why::Search => " à la recherche d'un proche absent",
                Why::Rest => "",
                Why::Desire => ", par désir",
                Why::Carer => " pour rester près de qui le garde",
            };
            let start = if *gives_up {
                "renonce à aller au bout de sa marche et part"
            } else {
                "se met en marche"
            };
            format!("{start} vers {goal}{reason}, à {}", metres(*tiles))
        }
        Fact::LiesDown { gives_up: true } => "renonce à sa marche et se couche pour dormir".into(),
        Fact::LiesDown { gives_up: false } => "se couche pour dormir".into(),
        Fact::Rises => "se lève".into(),
        Fact::Gathers => "se met à cueillir".into(),
        Fact::PicksUp => "ramasse quelque chose".into(),
        Fact::PutsDown => "pose ce qu'".to_owned() + il + " portait",
        Fact::Feeds(p) => format!("donne à manger à {}", names.name(*p)),
        Fact::FedBy(p) => format!("reçoit à manger {}", names.de(*p)),
        Fact::Carries(p) => format!("prend {} dans ses bras", names.name(*p)),
        Fact::Follows(p) => format!("suit {}", names.name(*p)),
        Fact::Handles(what) => (*what).to_owned(),
        Fact::Asks(p) => format!("se tourne vers {} et lui demande", names.name(*p)),
        Fact::AskedBy(p) => format!(
            "voit {} se tourner vers {} et lui demander",
            names.name(*p),
            if she { "elle" } else { "lui" }
        ),
        Fact::Together(p) => format!("et {} s'isolent un moment", names.name(*p)),
        Fact::Unanswered(p) => format!(
            "attendait une réponse {}, elle n'est pas venue : {il} est déçu{e}",
            names.de(*p)
        ),
        Fact::Ate => "mange".into(),
        Fact::Drank => "boit".into(),
        Fact::FallsAsleep => "s'endort".into(),
        Fact::WakesUp => "se réveille".into(),
        Fact::WokenBy { by, tiles } => format!(
            "est réveillé{e} par le bruit {}, qui bouge à {}",
            names.de(*by),
            metres(*tiles)
        ),
        Fact::Refused => "veut faire un geste, et le monde le lui refuse".into(),
        Fact::Blocked => "trouve son chemin barré".into(),
        Fact::Burnt => "se brûle".into(),
        Fact::Died => "meurt".into(),
        Fact::Feels { need, from, to } => {
            let now = need_words(*need, *to, she);
            if to > from {
                format!("sent {} monter : {il} {now}", need_name(*need))
            } else if *need == Need::Cold {
                format!("se réchauffe : {il} {now}")
            } else {
                format!("sent {} se calmer : {il} {now}", need_name(*need))
            }
        }
        Fact::Hurts { more: true } => "a mal".into(),
        Fact::Hurts { more: false } => "a moins mal".into(),
        Fact::Good { by, need } => format!(
            "garde un bien {} : {}",
            names.de(*by),
            page_words(*need, true)
        ),
        Fact::Harm { by, need } => format!(
            "garde un tort {} : {}",
            names.de(*by),
            page_words(*need, false)
        ),
        Fact::FarWorse => format!(
            "attendait mieux : ce qu'{il} faisait lui coûte bien plus que d'habitude sans rien \
             donner. {} est déçu{e} et y repense",
            if she { "Elle" } else { "Il" }
        ),
        Fact::WokeCold => "est réveillé".to_owned() + e + " par le froid",
        Fact::Fear => "a peur dans la nuit".into(),
        Fact::FearHeard => "entend la peur d'un autre dans la nuit".into(),
        Fact::Lost => "ne retrouve plus son chemin dans le noir".into(),
        Fact::CarerLost(p) => format!("ne voit plus {}, qui le garde", names.name(*p)),
        Fact::TakenFrom(Some(p)) => {
            format!("voit que {} a pris ce qu'{il} avait posé", names.name(*p))
        }
        Fact::TakenFrom(None) => format!("ne retrouve plus ce qu'{il} avait posé"),
        Fact::Still {
            minutes,
            posture,
            rose,
        } => {
            let mut text = format!(
                "{} sans que sa tête repense, pendant {minutes} minutes",
                posture_words(*posture, she)
            );
            if !rose.is_empty() {
                let risen: Vec<&str> = rose.iter().map(|n| need_name(*n)).collect();
                let _ = write!(text, " ; pendant ce temps, {} monte", risen.join(" et "));
            }
            text
        }
    }
}

/// What woke a thought, as the story's lead-in: only the causes that
/// are news of the body, the sky or the others ([`Wake`]).
fn lead_in(cause: Wake, she: bool) -> Option<&'static str> {
    Some(match (cause, she) {
        (Wake::Need, _) => "Un besoin a monté",
        (Wake::Drowsy, true) => "Le sommeil la gagne",
        (Wake::Drowsy, false) => "Le sommeil le gagne",
        (Wake::Dark, _) => "Le noir tombe",
        (Wake::Thirst, _) => "Son corps dit la soif, ou qu'elle cesse",
        (Wake::Hunger, _) => "Son corps dit la faim, ou qu'elle cesse",
        (Wake::DawnDusk, _) => "Le jour change",
        (Wake::Seen, true) => "Elle voit quelque chose de nouveau",
        (Wake::Seen, false) => "Il voit quelque chose de nouveau",
        (Wake::Glance, true) => "Ce qu'elle surveillait a bougé",
        (Wake::Glance, false) => "Ce qu'il surveillait a bougé",
        (Wake::Hearth, _) => "Quelque chose change à son foyer",
        (Wake::Search, _) => "Quelqu'un manque",
        (Wake::Timer, true) => "L'heure qu'elle s'était fixée arrive",
        (Wake::Timer, false) => "L'heure qu'il s'était fixée arrive",
        (Wake::Turn, _) => "C'est le moment de rentrer ou de rester dehors",
        _ => return None,
    })
}

/// What woke a thought, for the trace.
fn wake_name(cause: Wake) -> &'static str {
    match cause {
        Wake::Blocked => "barré",
        Wake::Arrived => "arrivé",
        Wake::Ate => "mangé-bu",
        Wake::Gathered => "cueillette-finie",
        Wake::Hands => "mains",
        Wake::Refused => "refus",
        Wake::DawnDusk => "aube-crépuscule",
        Wake::Need => "besoin",
        Wake::Drowsy => "somnolence",
        Wake::Dark => "noir",
        Wake::Thirst => "soif-du-corps",
        Wake::Hunger => "faim-du-corps",
        Wake::Turn => "point-de-retour",
        Wake::Timer => "heure-fixée",
        Wake::Glance => "coup-d'œil",
        Wake::Seen => "vu",
        Wake::Again => "encore",
        Wake::Hearth => "foyer",
        Wake::Search => "recherche",
        Wake::Other => "autre",
    }
}

/// A line of the story.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    tick: u64,
    who: BodyId,
    /// What makes two lines the same thing told again.
    key: String,
    text: String,
    times: u32,
    until: u64,
}

/// The game clock: the body clock's hour ([`sim::content::Sleep::hour_milli`]).
/// A journée begins at dawn; the light sets the clock at dawn and at
/// dusk and it runs evenly between, so an hour of the night and an hour
/// of the day are not the same count of ticks. A scene's minutes and the
/// story's are this clock's, so the hours printed and the durations
/// agree (elsewhere the vivarium counts the calendar's even minutes,
/// 1,440 a journée).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hours {
    per_day: u64,
    dusk_tick: u64,
    dawn_milli: u64,
    dusk_milli: u64,
}

impl Hours {
    /// The clock of the journée `day` (from 1), by its season's dusk.
    #[must_use]
    pub fn of(content: &Content, calendar: &sim::time::Calendar, day: u64) -> Self {
        let per_day = calendar.ticks_per_day().max(2);
        let season = calendar
            .time_at(sim::time::Tick(day.saturating_sub(1) * per_day))
            .season;
        let dusk = u64::from(content.needs.night_from_percent.get(season));
        let (dawn_hour, dusk_hour) = content
            .needs
            .sleep
            .as_ref()
            .map_or((6, 18), |s| (s.dawn_hour, s.dusk_hour));
        Self {
            per_day,
            dusk_tick: (per_day * dusk / 100).clamp(1, per_day - 1),
            dawn_milli: u64::from(dawn_hour) * 1000,
            dusk_milli: u64::from(dusk_hour) * 1000,
        }
    }

    fn spans(self) -> (u64, u64) {
        let day = (self.dusk_milli + 24_000 - self.dawn_milli) % 24_000;
        (day.max(1), (24_000 - day).max(1))
    }

    /// The hour of a tick, in thousandths of an hour.
    fn milli(self, tick: u64) -> u64 {
        let (day, night) = self.spans();
        let t = tick % self.per_day;
        let hour = if t < self.dusk_tick {
            self.dawn_milli + t * day / self.dusk_tick
        } else {
            self.dusk_milli + (t - self.dusk_tick) * night / (self.per_day - self.dusk_tick)
        };
        hour % 24_000
    }

    /// The hour of a tick in words: « 21 h 10 ».
    fn clock(self, tick: u64) -> String {
        let minutes = self.milli(tick) * 60 / 1000;
        format!("{} h {:02}", minutes / 60, minutes % 60)
    }

    /// The tick of the journée where the clock first shows `hour` h
    /// `minute`, counted from its dawn.
    fn tick_of_day(self, hour: u32, minute: u32) -> u64 {
        let (day, night) = self.spans();
        let asked = u64::from(hour) * 1000 + u64::from(minute) * 1000 / 60;
        let since_dawn = (asked + 24_000 - self.dawn_milli) % 24_000;
        let tick = if since_dawn < day {
            (since_dawn * self.dusk_tick).div_ceil(day)
        } else {
            self.dusk_tick + ((since_dawn - day) * (self.per_day - self.dusk_tick)).div_ceil(night)
        };
        // The first tick whose clock shows the minute asked.
        let shown = u64::from(hour) * 60 + u64::from(minute);
        let mut tick = tick.min(self.per_day - 1);
        for _ in 0..=self.per_day / 1440 {
            if tick + 1 >= self.per_day || self.milli(tick) * 60 / 1000 % 1440 >= shown {
                break;
            }
            tick += 1;
        }
        tick
    }

    /// The minutes the clock turns from the tick `from` to the tick `to`.
    fn minutes(self, from: u64, to: u64) -> u64 {
        (from..to)
            .map(|t| (self.milli(t + 1) + 24_000 - self.milli(t)) % 24_000)
            .sum::<u64>()
            * 60
            / 1000
    }

    /// The ticks the clock takes to turn `minutes` from the tick `from`.
    fn ticks(self, from: u64, minutes: u64) -> u64 {
        let mut turned = 0;
        let mut tick = from;
        while turned < minutes * 1000 / 60 && tick < from + 2 * self.per_day {
            turned += (self.milli(tick + 1) + 24_000 - self.milli(tick)) % 24_000;
            tick += 1;
        }
        (tick - from).max(1)
    }
}

fn tiles_between(a: Pos, b: Pos) -> u64 {
    let (dx, dy) = (u64::from(a.x.abs_diff(b.x)), u64::from(a.y.abs_diff(b.y)));
    (dx * dx + dy * dy).isqrt()
}

/// What one copy's play wrote.
#[derive(Debug, Clone, Default)]
struct Record {
    prints: Vec<Print>,
    lines: Vec<Line>,
    trace: Vec<String>,
}

/// A watched person, as last seen.
#[derive(Debug, Clone)]
struct Watched {
    id: BodyId,
    state: State,
    /// Its state at its last thought.
    at_thought: State,
    last_thought: u64,
    /// The gauges' tenths last written in the trace.
    tenths: [u64; 4],
    pages: BTreeMap<BodyId, Page>,
    /// Where its walk decided last goes.
    walk: Option<Pos>,
    alive: bool,
}

/// The one who watches a copy play and writes its record.
struct Watcher<'a> {
    names: &'a Names,
    content: &'a Content,
    hours: Hours,
    watched: Vec<Watched>,
    far_worse: u64,
    record: Record,
}

fn pages_of(brains: &Brains, content: &Content, id: BodyId) -> BTreeMap<BodyId, Page> {
    brains
        .pages_held(content)
        .into_iter()
        .find(|(who, ..)| *who == id)
        .map(|(_, _, pages)| pages.into_iter().collect())
        .unwrap_or_default()
}

fn far_worse_count(brains: &Brains) -> u64 {
    brains.cost().expected.news.iter().sum()
}

/// The body a piece of news is of, read from its printed form (every
/// news of one names it `body`).
fn news_body(news: &News) -> Option<u64> {
    let text = format!("{news:?}");
    let rest = text.split("body: BodyId(").nth(1)?;
    rest.split(')').next()?.parse().ok()
}

impl<'a> Watcher<'a> {
    fn new(
        (world, brains): (&World, &Brains),
        content: &'a Content,
        names: &'a Names,
        cast: &[BodyId],
        hours: Hours,
    ) -> Self {
        let now = world.tick().0;
        let watched = cast
            .iter()
            .filter_map(|&id| {
                let state = State::of(world.body(id)?, content);
                Some(Watched {
                    id,
                    state,
                    at_thought: state,
                    last_thought: now,
                    tenths: state.felt.map(|p| p / 10),
                    pages: pages_of(brains, content, id),
                    walk: None,
                    alive: true,
                })
            })
            .collect();
        Self {
            names,
            content,
            hours,
            watched,
            far_worse: far_worse_count(brains),
            record: Record::default(),
        }
    }

    fn tell(&mut self, tick: u64, who: BodyId, key: String, fact: &Fact, lead: Option<&str>) {
        let she = self.names.she(who);
        let said = words(fact, she, self.names);
        let name = self.names.name(who);
        let text = match lead {
            Some(lead) => format!("{lead} : {name} {said}."),
            None => format!("{name} {said}."),
        };
        if let Some(last) = self.record.lines.iter_mut().rev().find(|l| l.who == who)
            && last.key == key
        {
            last.times += 1;
            last.until = tick;
            return;
        }
        self.record.lines.push(Line {
            tick,
            who,
            key,
            text,
            times: 1,
            until: tick,
        });
    }

    /// A span without a thought, told when it ends.
    fn still(&mut self, k: usize, now: u64, posture: Posture) {
        let w = &self.watched[k];
        let minutes = self.hours.minutes(w.last_thought, now);
        if minutes < STILL_MINUTES {
            return;
        }
        let rose = NEEDS
            .into_iter()
            .filter(|&n| w.state.band(n) > w.at_thought.band(n))
            .collect();
        let fact = Fact::Still {
            minutes,
            posture,
            rose,
        };
        let (id, from) = (w.id, w.last_thought);
        self.tell(from, id, format!("still {from}"), &fact, None);
    }

    /// A decision as the story tells it.
    fn decided(
        &self,
        k: usize,
        (world, brains): (&World, &Brains),
        decision: &Decision,
    ) -> Option<(String, Fact)> {
        let w = &self.watched[k];
        // Its walk before had an end it does not stand at.
        let short = w.walk.is_some_and(|end| end != w.state.at);
        Some(match &decision.intention {
            Intention::MoveTo { target, .. } => {
                let to = if brains.mind(w.id).is_some_and(|m| m.home() == *target) {
                    Goal::Home
                } else if let Some(other) = world
                    .bodies()
                    .iter()
                    .find(|b| b.id() != w.id && b.pos() == *target)
                    .or_else(|| {
                        // A walk by desire ends within reach of its
                        // person: on the tile beside that person, on the
                        // walker's own side. Named when one person only
                        // stands so.
                        let here = world.body(w.id)?.pos();
                        let mut so = world.bodies().iter().filter(|b| {
                            let at = b.pos();
                            decision.why == Why::Desire
                                && b.id() != w.id
                                && target.x == at.x + (here.x - at.x).signum()
                                && target.y == at.y + (here.y - at.y).signum()
                        });
                        so.next().filter(|_| so.next().is_none())
                    })
                {
                    Goal::Person(other.id())
                } else {
                    Goal::Somewhere
                };
                (
                    // A walk after a person who moves is one walk told once.
                    match to {
                        Goal::Person(p) => format!("walk to {} {:?}", p.0, decision.why),
                        _ => format!("walk {target:?} {:?}", decision.why),
                    },
                    Fact::Walks {
                        to,
                        tiles: tiles_between(w.state.at, *target),
                        why: decision.why,
                        gives_up: short && w.walk != Some(*target),
                    },
                )
            }
            Intention::Sleep { .. } => ("sleep".into(), Fact::LiesDown { gives_up: short }),
            Intention::Wake { .. } => ("rise".into(), Fact::Rises),
            Intention::Gather { .. } => ("gather".into(), Fact::Gathers),
            Intention::PickUp { .. } => ("pick".into(), Fact::PicksUp),
            Intention::Drop { .. } => ("drop".into(), Fact::PutsDown),
            Intention::Feed { young, .. } => (format!("feed {}", young.0), Fact::Feeds(*young)),
            Intention::Carry { infant, .. } => {
                (format!("carry {}", infant.0), Fact::Carries(*infant))
            }
            Intention::Follow { leader, .. } => {
                (format!("follow {}", leader.0), Fact::Follows(*leader))
            }
            // The mouthful and the draught are told when the world makes
            // them ([`Fact::Ate`], [`Fact::Drank`]).
            // So is the turn to another and the act for two
            // ([`Fact::Asks`], [`Fact::Together`]).
            Intention::Eat { .. }
            | Intention::Drink { .. }
            | Intention::DrinkFrom { .. }
            | Intention::Embrace { .. } => {
                return None;
            }
            Intention::Cut { .. } => ("cut".into(), Fact::Handles("coupe du bois")),
            Intention::BreakOff { .. } => ("break".into(), Fact::Handles("casse une branche")),
            Intention::LayOn { .. } | Intention::LayAgainst { .. } => (
                "lay".into(),
                Fact::Handles("pose une chose contre une autre"),
            ),
            Intention::PutWater { .. } => ("water".into(), Fact::Handles("puise de l'eau")),
            Intention::Hold { .. } => ("hold".into(), Fact::Handles("prend une chose en main")),
            _ => ("hands".into(), Fact::Handles("fait un geste de ses mains")),
        })
    }

    /// The facts the step's events hold of the watched `id`.
    fn event_facts(id: BodyId, events: &[Event]) -> Vec<(String, Fact)> {
        let mut facts = Vec::new();
        for event in events {
            let fact = match event {
                Event::EmbraceAsked { body, of } if *body == id => {
                    (format!("asks {}", of.0), Fact::Asks(*of))
                }
                Event::EmbraceAsked { body, of } if *of == id => {
                    (format!("asked by {}", body.0), Fact::AskedBy(*body))
                }
                Event::Embraced { body, with, .. } if *body == id => {
                    (format!("together {}", with.0), Fact::Together(*with))
                }
                Event::Embraced { body, with, .. } if *with == id => {
                    (format!("together {}", body.0), Fact::Together(*body))
                }
                Event::BodyAte { body, .. } if *body == id => ("ate".to_owned(), Fact::Ate),
                Event::BodyDrank { body, .. } | Event::DrankFrom { body, .. } if *body == id => {
                    ("drank".to_owned(), Fact::Drank)
                }
                Event::WokenBy { body, by, tiles } if *body == id => (
                    format!("woken {}", by.0),
                    Fact::WokenBy {
                        by: *by,
                        tiles: u64::from(*tiles),
                    },
                ),
                Event::ActRefused { body, .. }
                | Event::GatherRefused { body, .. }
                | Event::DrinkRefused { body, .. }
                | Event::GestureRefused { body, .. }
                    if *body == id =>
                {
                    ("refused".to_owned(), Fact::Refused)
                }
                Event::MoveRefused { body, .. } | Event::BodyBlocked { body, .. }
                    if *body == id =>
                {
                    ("blocked".to_owned(), Fact::Blocked)
                }
                Event::Burnt { body, .. } if *body == id => ("burnt".to_owned(), Fact::Burnt),
                Event::BodyDied { body, .. } if *body == id => ("died".to_owned(), Fact::Died),
                _ => continue,
            };
            facts.push(fact);
        }
        facts
    }

    /// The facts the turn's news hold of the watched `id`.
    fn news_facts(id: BodyId, news: &[News]) -> Vec<(String, Fact)> {
        let mut facts = Vec::new();
        for n in news {
            let fact = match n {
                News::Night { body, what, .. } if *body == id => match what {
                    NightLived::WokeCold => ("woke cold".to_owned(), Fact::WokeCold),
                    NightLived::Fear { .. } => ("fear".to_owned(), Fact::Fear),
                    NightLived::FearHeard => ("fear heard".to_owned(), Fact::FearHeard),
                    NightLived::AteInTheDark => continue,
                },
                News::LostInTheDark { body, .. } if *body == id => ("lost".to_owned(), Fact::Lost),
                News::CarerLost { body, carer, .. } if *body == id => {
                    ("carer lost".to_owned(), Fact::CarerLost(*carer))
                }
                News::LaidLost { body, by, item, .. } if *body == id => {
                    (format!("taken {}", item.0), Fact::TakenFrom(*by))
                }
                _ => continue,
            };
            facts.push(fact);
        }
        facts
    }

    /// The trace's line of a thought of `k` this turn, if it had one.
    fn thought_line(
        &self,
        k: usize,
        tick: u64,
        decision: Option<&Decision>,
        news: &[News],
    ) -> Option<(String, Option<Wake>)> {
        let w = &self.watched[k];
        let cause = news.iter().find_map(|n| match n {
            News::Thought { body, cause, .. } if *body == w.id => Some(*cause),
            _ => None,
        });
        let weighed = news.iter().find_map(|n| match n {
            News::Pesee {
                body,
                step,
                rank,
                open,
                ..
            } if *body == w.id => Some((*step, *rank, open)),
            _ => None,
        });
        if cause.is_none() && weighed.is_none() && decision.is_none() {
            return None;
        }
        let mut line = format!(
            "{tick} {} {} réveil={}",
            self.hours.clock(tick),
            self.names.numbered(w.id),
            cause.map_or("?", wake_name)
        );
        match weighed {
            Some((step, rank, open)) => {
                let _ = write!(
                    line,
                    " marche={step} rang={rank:?} ouverte={:?} [",
                    open.chose
                );
                for (act, value) in OpenAct::ALL.iter().zip(open.values) {
                    let _ = match value {
                        Some(v) => write!(line, " {act:?}={v}"),
                        None => write!(line, " {act:?}=-"),
                    };
                }
                line.push_str(" ]");
            }
            None => line.push_str(" pesée=aucune (endormi ou liste tenue)"),
        }
        match decision {
            Some(d) => {
                let _ = write!(line, " acte={:?} pourquoi={:?}", d.intention, d.why);
            }
            None => line.push_str(" acte=aucun"),
        }
        let _ = write!(line, " | {}", w.state.gauges());
        Some((line, cause))
    }

    /// A turn's end, seen.
    #[allow(
        clippy::too_many_lines,
        reason = "one person's turn read top to bottom, in the order the story tells it"
    )]
    fn see(
        &mut self,
        (world, brains): (&World, &Brains),
        events: &[Event],
        decisions: &[(BodyId, Decision)],
        news: &[News],
    ) {
        let tick = world.tick().0;
        self.record.prints.push(Print::of(world, decisions));
        // The expectation's news of this turn, and whose it may be: the
        // thoughts its own thought asked for.
        let far_worse = far_worse_count(brains);
        let fresh = far_worse - self.far_worse;
        self.far_worse = far_worse;
        let again: Vec<BodyId> = news
            .iter()
            .filter_map(|n| match n {
                News::Thought {
                    body,
                    cause: Wake::Again,
                    ..
                } => Some(*body),
                _ => None,
            })
            .collect();
        let sure = fresh > 0 && u64::try_from(again.len()).is_ok_and(|n| n == fresh);
        if fresh > 0 && !sure {
            self.record.trace.push(format!(
                "{tick} {} attente : {fresh} résultat(s) bien pire(s) que d'habitude ce tour, \
                 parmi {} pensées « encore » : à qui, le compteur ne le dit pas",
                self.hours.clock(tick),
                again.len()
            ));
        }
        for k in 0..self.watched.len() {
            let id = self.watched[k].id;
            if !self.watched[k].alive {
                continue;
            }
            let Some(body) = world.body(id) else {
                self.watched[k].alive = false;
                self.tell(tick, id, "died".into(), &Fact::Died, None);
                continue;
            };
            let before = self.watched[k].state;
            let state = State::of(body, self.content);
            self.watched[k].state = state;
            let decision = decisions.iter().find(|(b, _)| *b == id).map(|(_, d)| d);
            let thought = self.thought_line(k, tick, decision, news);
            if thought.is_some() {
                self.still(k, tick, before.posture);
            }
            for (key, fact) in Self::event_facts(id, events) {
                self.tell(tick, id, key, &fact, None);
            }
            if state.asleep != before.asleep {
                let fact = if state.asleep {
                    Fact::FallsAsleep
                } else {
                    Fact::WakesUp
                };
                self.tell(tick, id, format!("asleep {}", state.asleep), &fact, None);
            }
            for need in NEEDS {
                let (from, to) = (before.band(need), state.band(need));
                if from != to {
                    let fact = Fact::Feels { need, from, to };
                    self.tell(tick, id, format!("feels {need:?} {to}"), &fact, None);
                }
            }
            if (state.pain == 0) != (before.pain == 0) {
                let more = state.pain > before.pain;
                self.tell(
                    tick,
                    id,
                    format!("pain {more}"),
                    &Fact::Hurts { more },
                    None,
                );
            }
            let pages = pages_of(brains, self.content, id);
            for (&by, page) in &pages {
                let was = self.watched[k].pages.get(&by).copied().unwrap_or_default();
                for need in 0..page.good.len() {
                    if page.good[need] > was.good[need] {
                        let fact = Fact::Good { by, need };
                        self.tell(tick, id, format!("good {} {need}", by.0), &fact, None);
                    }
                    if page.harm[need] > was.harm[need] {
                        let fact = Fact::Harm { by, need };
                        self.tell(tick, id, format!("harm {} {need}", by.0), &fact, None);
                    }
                }
                // An ask made of that person ended: one occasion more in
                // what it expects of it; with no act ended between the two
                // this turn, it had no answer.
                let occasion = page.answers.lived > was.answers.lived
                    || page.answers.swung != was.answers.swung;
                let together = events.iter().any(|e| {
                    matches!(e, Event::Embraced { body, with, .. }
                        if (*body == id && *with == by) || (*body == by && *with == id))
                });
                if occasion && !together {
                    let fact = Fact::Unanswered(by);
                    self.tell(tick, id, format!("unanswered {}", by.0), &fact, None);
                }
            }
            self.watched[k].pages = pages;
            for (key, fact) in Self::news_facts(id, news) {
                self.tell(tick, id, key, &fact, None);
            }
            if sure && again.contains(&id) {
                self.tell(tick, id, format!("far worse {tick}"), &Fact::FarWorse, None);
            }
            for (other, d) in decisions {
                if let Intention::Feed { young, .. } = &d.intention
                    && *young == id
                {
                    let fact = Fact::FedBy(*other);
                    self.tell(tick, id, format!("fed {}", other.0), &fact, None);
                }
            }
            if let Some(decision) = decision
                && let Some((key, fact)) = self.decided(k, (world, brains), decision)
            {
                let lead = thought
                    .as_ref()
                    .and_then(|(_, cause)| *cause)
                    .and_then(|c| lead_in(c, self.names.she(id)));
                self.tell(tick, id, key, &fact, lead);
            }
            if let Some(decision) = decision {
                self.watched[k].walk = match &decision.intention {
                    Intention::MoveTo { target, .. } => Some(*target),
                    _ => None,
                };
            }
            // The trace: the thought's line, the other news of the
            // person, and a gauge crossing a tenth with no thought.
            let tenths = state.felt.map(|p| p / 10);
            if let Some((line, _)) = thought {
                self.record.trace.push(line);
                self.watched[k].last_thought = tick;
                self.watched[k].at_thought = state;
            } else if tenths != self.watched[k].tenths {
                let w = &self.watched[k];
                self.record.trace.push(format!(
                    "{tick} {} {} sans pensée depuis {} : {}",
                    self.hours.clock(tick),
                    self.names.numbered(id),
                    self.hours.clock(w.last_thought),
                    state.gauges()
                ));
            }
            self.watched[k].tenths = tenths;
            for n in news {
                if news_body(n) == Some(u64::from(id.0))
                    && !matches!(n, News::Thought { .. } | News::Pesee { .. })
                {
                    let mut text = format!("{n:?}");
                    if text.len() > 240 {
                        let cut = (0..=240).rev().find(|&i| text.is_char_boundary(i));
                        text.truncate(cut.unwrap_or(0));
                        text.push('…');
                    }
                    self.record
                        .trace
                        .push(format!("{tick}   nouvelle : {text}"));
                }
            }
        }
    }

    /// The play's end: the spans without a thought still open are told.
    fn end(mut self, tick: u64) -> Record {
        for k in 0..self.watched.len() {
            if self.watched[k].alive {
                let posture = self.watched[k].state.posture;
                self.still(k, tick, posture);
            }
        }
        self.record.lines.sort_by_key(|l| l.tick);
        self.record
    }
}

/// The cast and the place, at the instant: the story's head.
#[allow(
    clippy::too_many_lines,
    reason = "the head's lines in the order they are printed"
)]
fn cast_words(
    (world, brains): (&World, &Brains),
    content: &Content,
    (names, hours): (&Names, Hours),
    (cast, partners): (&[BodyId], &BTreeMap<BodyId, BodyId>),
) -> String {
    let mut out = String::from("Les personnages\n");
    for &id in cast {
        let Some(body) = world.body(id) else {
            continue;
        };
        let she = names.she(id);
        let state = State::of(body, content);
        let years = world.age_milli(body) / 1000;
        let e = if she { "e" } else { "" };
        let mut ties = Vec::new();
        for &other in cast {
            if other == id {
                continue;
            }
            let Some(o) = world.body(other) else {
                continue;
            };
            let name = names.de(other);
            if partners.get(&id) == Some(&other) {
                ties.push(format!(
                    "{} {name}",
                    if she { "compagne" } else { "compagnon" }
                ));
            } else if body.mother() == Some(other) || body.father() == Some(other) {
                ties.push(format!("{} {name}", if she { "fille" } else { "fils" }));
            } else if o.mother() == Some(id) || o.father() == Some(id) {
                ties.push(format!("{} {name}", if she { "mère" } else { "père" }));
            }
        }
        let mut traits = vec![
            need_words(Need::Hunger, state.band(Need::Hunger), she),
            need_words(Need::Thirst, state.band(Need::Thirst), she),
            need_words(Need::Sleep, state.band(Need::Sleep), she),
            need_words(Need::Cold, state.band(Need::Cold), she),
        ];
        traits.push(if state.weak {
            format!("est affaibli{e} par la maigreur")
        } else if state.thin {
            "est maigre".to_owned()
        } else {
            format!("est bien nourri{e}")
        });
        if state.pain > 0 {
            traits.push("a mal".to_owned());
        }
        if body.pregnant().is_some() {
            traits.push("attend un enfant".to_owned());
        }
        let posture = match (state.posture, she) {
            (Posture::Asleep, true) => "endormie",
            (Posture::Asleep, false) => "endormi",
            (Posture::Lying, true) => "couchée, éveillée",
            (Posture::Lying, false) => "couché, éveillé",
            (Posture::Walking, _) => "en marche",
            (Posture::Working, _) => "en train de cueillir",
            (Posture::Standing, _) => "debout",
        };
        let home = brains
            .mind(id)
            .map(|m| tiles_between(state.at, m.home()))
            .map_or_else(String::new, |tiles| {
                if tiles == 0 {
                    ", à son foyer".to_owned()
                } else {
                    format!(", à {} de son foyer", metres(tiles))
                }
            });
        let _ = writeln!(
            out,
            "  {}, {} de {years} ans{}. {} {}. {} est {posture}{home}.",
            names.numbered(id),
            if she { "femme" } else { "homme" },
            if ties.is_empty() {
                String::new()
            } else {
                format!(", {}", ties.join(", "))
            },
            if she { "Elle" } else { "Il" },
            traits.join(", "),
            if she { "Elle" } else { "Il" },
        );
    }
    // The place: the night or the day by the world's own law, and the
    // nearest thing burning to the first of the cast.
    let first = cast
        .first()
        .and_then(|id| world.body(*id))
        .map(sim::Body::pos);
    let fire = first.and_then(|at| {
        world
            .items()
            .filter(|i| world.burning(i.id()).is_some())
            .filter_map(|i| match i.place() {
                Place::Ground { pos } => Some(tiles_between(at, pos)),
                Place::Carried { .. } => None,
            })
            .min()
            .filter(|&tiles| tiles <= FIRE_TOLD_TILES)
    });
    let _ = writeln!(
        out,
        "Le lieu et l'heure\n  Il est {}, {}{}.",
        hours.clock(world.tick().0),
        if world.is_night(content) {
            "la nuit"
        } else {
            "le jour"
        },
        match (fire, cast.first()) {
            (Some(tiles), Some(id)) =>
                format!(", un feu brûle à {} {}", metres(tiles), names.de(*id)),
            _ => ", sans feu proche".to_owned(),
        }
    );
    out
}

/// A record's story, written.
fn story_words(record: &Record, hours: Hours) -> String {
    let mut out = String::new();
    for line in &record.lines {
        let _ = write!(out, "{:>7}  {}", hours.clock(line.tick), line.text);
        if line.times > 1 {
            let _ = write!(
                out,
                " ({} fois, jusqu'à {})",
                line.times,
                hours.clock(line.until)
            );
        }
        out.push('\n');
    }
    if record.lines.is_empty() {
        out.push_str("  Rien ne se passe pour eux pendant ce temps.\n");
    }
    out
}

/// A scene being played: the instant kept, the scene of origin played,
/// the run going on beside it.
pub struct Stage {
    scene: Scene,
    cast: Vec<BodyId>,
    names: Names,
    instant: (World, Brains, Turn),
    /// Each of the cast's partner at the instant
    /// ([`crate::observed::Observed::partner`]).
    partners: BTreeMap<BodyId, BodyId>,
    turns: u64,
    hours: Hours,
    origin: Record,
    /// The run going on, turn by turn.
    run: Vec<Print>,
    address: String,
    copy_s: Vec<f64>,
}

impl Stage {
    /// The instant: the state copied at the end of its turn, and the
    /// scene of origin played at once.
    ///
    /// # Errors
    ///
    /// A watched person or a variant's person is not alive at the
    /// instant.
    pub fn open(
        scene: &Scene,
        (seed, world_name): (u64, &str),
        (world, brains, turn): (&World, &Brains, &Turn),
        (content, observed): (&Content, &crate::observed::Observed),
        hours: Hours,
    ) -> Result<Self, RunError> {
        let names = Names::of(world, content);
        let cast = scene
            .watch
            .iter()
            .map(|asked| names.find(asked))
            .collect::<Result<Vec<_>, _>>()
            .map_err(RunError::Scene)?;
        for variant in &scene.variants {
            let (Variant::Food { near: who, .. }
            | Variant::Fire { near: who }
            | Variant::Fat { of: who, .. }) = variant;
            names.find(who).map_err(RunError::Scene)?;
        }
        let (day, hour, minute) = scene.at;
        let address = format!(
            "Scène : graine {}, journée {day}, {hour} h {minute:02}, {} suivi(s) pendant {} \
             minutes de jeu · monde {} · contenu {} · sources {}",
            seed,
            cast.iter()
                .map(|id| names.numbered(*id))
                .collect::<Vec<_>>()
                .join(" et "),
            scene.minutes,
            world_name,
            scene.content,
            scene.sources,
        );
        let partners = cast
            .iter()
            .filter_map(|&id| Some((id, observed.partner(id)?)))
            .collect();
        let mut stage = Self {
            scene: scene.clone(),
            cast,
            names,
            instant: (world.clone(), brains.clone(), turn.clone()),
            partners,
            turns: scene.turns(hours),
            hours,
            origin: Record::default(),
            run: Vec::new(),
            address,
            copy_s: Vec::new(),
        };
        let started = Instant::now();
        stage.origin = stage.play(content, None)?.0;
        stage.copy_s.push(started.elapsed().as_secs_f64());
        Ok(stage)
    }

    /// The run's own turn after the instant, kept for the fidelity line.
    pub fn original(&mut self, world: &World, decisions: &[(BodyId, Decision)]) {
        self.run.push(Print::of(world, decisions));
    }

    /// One copy of the instant played: as it is, or with `variant`.
    /// Its record, and what the variant set, in words.
    fn play(
        &self,
        content: &Content,
        variant: Option<&Variant>,
    ) -> Result<(Record, String), RunError> {
        let (mut world, mut brains, mut turn) = self.instant.clone();
        // The open weighing told for the trace: in shadow, it decides
        // nothing (the fidelity line checks it against the run, where it
        // is off unless asked).
        brains.weigh_open();
        let set = match variant {
            Some(v) => self.set(v, &mut world, content)?,
            None => String::new(),
        };
        let mut watcher = Watcher::new(
            (&world, &brains),
            content,
            &self.names,
            &self.cast,
            self.hours,
        );
        let mut events = Vec::new();
        for _ in 0..self.turns {
            turn.play(
                (&mut world, &mut brains),
                content,
                &mut events,
                &mut |world, brains, events, decisions, news| {
                    watcher.see((world, brains), events, decisions, news);
                },
            );
        }
        Ok((watcher.end(world.tick().0), set))
    }

    /// A variant set in a copy's world; what was set, in words.
    fn set(
        &self,
        variant: &Variant,
        world: &mut World,
        content: &Content,
    ) -> Result<String, RunError> {
        let body = |world: &World, who: &str| {
            let id = self.names.find(who).map_err(RunError::Scene)?;
            let at = world
                .body(id)
                .map(sim::Body::pos)
                .ok_or_else(|| RunError::Scene(format!("{who} is not alive")))?;
            Ok::<_, RunError>((id, at))
        };
        // A free tile `tiles` away: walkable, nobody standing on it.
        let beside = |world: &World, at: Pos, tiles: i32| {
            [
                (1, 0),
                (0, 1),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ]
            .iter()
            .map(|(dx, dy)| Pos::new(at.x + dx * tiles, at.y + dy * tiles))
            .find(|&p| {
                world
                    .map()
                    .get(p)
                    .is_some_and(|t| content.movement.cost(t).is_some())
                    && world.bodies().iter().all(|b| b.pos() != p)
            })
            .unwrap_or(at)
        };
        match variant {
            Variant::Food { kj, near } => {
                let (id, at) = body(world, near)?;
                // The food most things are made of at this instant.
                let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
                for item in world.items() {
                    if content
                        .material(item.material())
                        .is_some_and(|m| m.food.is_some())
                    {
                        *counts.entry(item.material()).or_default() += 1;
                    }
                }
                let material = counts
                    .iter()
                    .max_by_key(|(name, n)| (**n, std::cmp::Reverse(**name)))
                    .map(|(name, _)| (*name).to_owned())
                    .or_else(|| {
                        // No food anywhere: the content's first.
                        content
                            .materials
                            .iter()
                            .find(|m| m.food.is_some())
                            .map(|m| m.id.clone())
                    })
                    .ok_or_else(|| RunError::Scene("this content has no food".into()))?;
                let per_kg = content
                    .material(&material)
                    .and_then(|m| m.food)
                    .map_or(1, |f| u64::from(f.energy_kj_per_kg).max(1));
                let grams = u32::try_from(u64::from(*kj) * 1000 / per_kg).unwrap_or(u32::MAX);
                let tile = beside(world, at, 1);
                world.spawn_item(&material, grams, tile);
                Ok(format!(
                    "{kj} kJ de nourriture ({grams} g de « {material} », la nourriture la plus \
                     présente dans le monde à cet instant) posés par terre à {} {}",
                    metres(tiles_between(at, tile)),
                    self.names.de(id)
                ))
            }
            Variant::Fire { near } => {
                let (id, at) = body(world, near)?;
                let law = content
                    .burning
                    .as_ref()
                    .ok_or_else(|| RunError::Scene("this content has no fire".into()))?;
                let tile = beside(world, at, 2);
                let item = world.spawn_item(&law.tree.drop_material, law.tree.drop_g, tile);
                let lit = world.set_burning(item, content);
                Ok(format!(
                    "une branche {} à {} {}",
                    if lit {
                        "allumée"
                    } else {
                        "posée, qui n'a pas pris feu,"
                    },
                    metres(tiles_between(at, tile)),
                    self.names.de(id)
                ))
            }
            Variant::Fat { percent, of } => {
                let (id, _) = body(world, of)?;
                world.set_reserve_percent(id, *percent, content);
                Ok(format!(
                    "la réserve de graisse {} mise à {percent} % (état posé à la main, \
                     inventé : il n'a pas été vécu)",
                    self.names.de(id)
                ))
            }
        }
    }

    /// The fidelity line: the scene of origin against the run going on.
    fn fidelity(&self) -> (bool, String) {
        let bodies = self.instant.0.bodies().len();
        let first = self
            .origin
            .prints
            .iter()
            .zip(&self.run)
            .enumerate()
            .find_map(|(k, (copy, run))| copy.differs(run, &self.names).map(|what| (k, what)));
        let from = self.instant.0.tick().0;
        match first {
            None if self.origin.prints.len() == self.run.len() => (
                true,
                format!(
                    "Fidélité : ✅ la copie intacte, jouée {} minutes ({} tours), refait le run \
                     tour pour tour (les décisions et les corps de {bodies} personnes comparés à \
                     chaque tour)",
                    self.scene.minutes, self.turns
                ),
            ),
            None => (
                false,
                format!(
                    "Fidélité : ❌ le run n'a joué que {} tours sur {}",
                    self.run.len(),
                    self.turns
                ),
            ),
            Some((k, what)) => {
                let tick = from + 1 + u64::try_from(k).unwrap_or(0);
                (
                    false,
                    format!(
                        "Fidélité : ❌ la copie intacte s'écarte du run au tour {} ({}, tick \
                         {tick}) : {what} diffère",
                        k + 1,
                        self.hours.clock(tick)
                    ),
                )
            }
        }
    }

    /// The first difference of a variant's record with the scene of
    /// origin's, in words.
    fn first_difference(&self, variant: &Record) -> String {
        let told = |r: &Record| -> Vec<(u64, String)> {
            r.lines.iter().map(|l| (l.tick, l.text.clone())).collect()
        };
        let (origin, varied) = (told(&self.origin), told(variant));
        let first = (0..origin.len().max(varied.len()))
            .find(|&at| origin.get(at) != varied.get(at))
            .map(|at| (varied.get(at), origin.get(at)));
        let mut out = String::from("Première différence avec la scène d'origine : ");
        let said = match first {
            Some((Some(here), Some(there))) if here.0 == there.0 => format!(
                "à {}, {} Dans la scène d'origine : {}",
                self.hours.clock(here.0),
                here.1,
                there.1
            ),
            Some((Some(here), Some(there))) if here.0 < there.0 => format!(
                "à {}, {} Dans la scène d'origine, rien à ce moment (sa suite, à {} : {})",
                self.hours.clock(here.0),
                here.1,
                self.hours.clock(there.0),
                there.1
            ),
            Some((Some(here), None)) => format!(
                "à {}, {} Dans la scène d'origine, plus rien.",
                self.hours.clock(here.0),
                here.1
            ),
            Some((_, Some(there))) => format!(
                "à {}, rien ici, alors que dans la scène d'origine : {}",
                self.hours.clock(there.0),
                there.1
            ),
            Some((None, None)) => String::new(),
            // Elsewhere in the world nothing is compared: a thing laid by a
            // variant shifts the numbers of the things made after it.
            None => format!(
                "aucune pour les personnes suivies pendant les {} minutes.",
                self.scene.minutes
            ),
        };
        out.push_str(&said);
        out
    }

    /// The scene's end: the fidelity line, the variants played, the
    /// texts.
    ///
    /// # Errors
    ///
    /// A variant cannot be set.
    pub fn close(mut self, content: &Content) -> Result<Played, RunError> {
        let (faithful, fidelity) = self.fidelity();
        let (world, brains, _) = &self.instant;
        let cast = cast_words(
            (world, brains),
            content,
            (&self.names, self.hours),
            (&self.cast, &self.partners),
        );
        let head = format!("{}\n{fidelity}\n", self.address);
        let mut texts = vec![Text {
            name: "origine".to_owned(),
            story: format!(
                "{head}\nLA SCÈNE D'ORIGINE (rien de changé)\n\n{cast}\nCe qui se passe\n{}",
                story_words(&self.origin, self.hours)
            ),
            trace: format!("{head}{}\n", self.origin.trace.join("\n")),
        }];
        let variants = self.scene.variants.clone();
        for (k, variant) in variants.iter().enumerate() {
            let started = Instant::now();
            let (record, set) = self.play(content, Some(variant))?;
            self.copy_s.push(started.elapsed().as_secs_f64());
            let difference = self.first_difference(&record);
            texts.push(Text {
                name: format!("variante-{}", k + 1),
                story: format!(
                    "{head}\nVARIANTE {} : {set}\n\n{cast}\nCe qui se passe\n{}\n{difference}\n",
                    k + 1,
                    story_words(&record, self.hours)
                ),
                trace: format!(
                    "{head}variante {} : {set}\n{}\n{difference}\n",
                    k + 1,
                    record.trace.join("\n")
                ),
            });
        }
        Ok(Played {
            texts,
            faithful,
            copy_s: self.copy_s,
            reached_s: 0.0,
        })
    }
}
