//! Company, a signal of the body that runs all day as by night (D85, lot
//! 1 of « être ensemble », 28 December 2026, in shadow; the card
//! `content/ai-reserve/review/plan/cerveau/etre-ensemble-reel-2026-12-28.md`,
//! law 1; the project lead, 23 December 2026: the body's signals and
//! laws are written fully and from sources, what the brain thinks and
//! chooses is never written).
//!
//! **One law with the night's.** What a presence fills of a body's needs
//! is said once ([`presence::filled`]: [`super::worlds::ties`], the
//! union law, the intimate, the relational, the collective and its care
//! for a child of its own), and a lack rises and is answered by one
//! mechanism ([`Level::occasion`], D79: what is received answers the
//! level carried in the share it gives of what was expected, then what
//! was expected and not received is added).
//!
//! **Expected by the hour of the journée** (D85 amended, lot 3 of « être
//! ensemble », 28 December 2026, in shadow; the card's last section, « La
//! forme du signal »): D79 word for word, the occasion being this hour of
//! the journée. A body expects of a moment what it lived at that same
//! moment the journées before: the chance each of its notebook is with it
//! at this hour is a counted belief ([`Awaited`], by the hour and the one;
//! the last result weighing more than the old ones and fading), lived
//! once a journée. **Expected**, what those of its notebook would fill,
//! each near by that chance; **received**, what those within earshot of
//! where it stands fill (`trials.imitate_tiles`, the reach the night reads
//! its company in), awake or asleep, whoever they are and wherever that
//! is; then the hour itself moves each expectation, it came or it did not
//! ([`Held::lived`]). Company is people: the law names no place and no
//! kind of person. An expectation worn feeds the lack no more: away from
//! its own it rises, peaks and falls, as D79's night does; an hour it is
//! used to spend alone costs nothing. It replaces lot 1's « wanted, what
//! the whole notebook would fill », which never wore.
//!
//! **The ground, a need of one's own that never wears** (D85 amended, lot
//! 4 of « être ensemble », 28 December 2026, in shadow; the project lead,
//! asked whether the need of the others never dies out wholly, even in
//! one used to being alone: « Je suis complètement d'accord. »). One law,
//! one level, a greater and never a sum: at each hour a body wants of its
//! own, in each need, the greater of what it expected of this hour and of
//! its **ground**, a share of what all those of its notebook would fill
//! (so by its sociability, by the union law). What it receives answers
//! the level carried in the share it gives of what was wanted; what was
//! wanted and not received is added ([`Level::occasion`], unchanged). No
//! hour is counted twice: while the habit stands above the ground the
//! level is the expectation's alone; once it has worn under it the ground
//! holds, answered by whoever of its own is near. No ceiling is written:
//! the level's own fading (half at a season) balances what the ground
//! raises. **Its size** ([`ground_ppm`]) is réglé by analogy with
//! hunger's ceiling, computed from figures that exist and no new one:
//! the share at which the ground alone settles, for the most sociable,
//! at a day of need (`company.alone_permille`, what the night's law says
//! being alone costs; where the pressing hunger tops, `liver_empties`),
//! 86 per mille with a season of sixteen journées. No source gives it.
//!
//! **Three readings, the coordinator's, open for the project lead**:
//! D79's guard of the usual absence ([`super::search::KinSeen::counted_on`])
//! is not read here, the expectation by the hour already holds the habit;
//! a presence nothing was expected of answers nothing of the lack carried
//! at once, it raises that hour's expectation (above the ground: any of
//! its own answers the ground's share); and the expectation alone makes
//! no pull toward a company never lived, which the ground now holds.
//!
//! **Its rise** is the one number (`company.alone_hour_percent`, réglé):
//! an hour with none of those it expected raises it, at its emptiest, as
//! an hour of a fast raises the pressing hunger
//! ([`crate::content::Needs::liver_stretch`] of a full liver). Its source
//! says a signal of the same kind as hunger, not of the same strength
//! (Tomova et al. 2020: ten hours alone, a social craving of 66 against a
//! food craving of 80 after ten hours of fasting). The needs share it by
//! the weights a move's ties already hold, by its sociability. One who
//! holds nobody expects nothing, and nothing rises.
//!
//! **Where each of its own is today** (D85 amended, lot 2 of « être
//! ensemble », 28 December 2026, in shadow; the project lead's yes: « Allez,
//! ensuite, et oui. »). Company is answered by whoever of its own is near,
//! so a head must hold where each is, not only where each lives. It
//! believes one of its own ([`Spot`], [`Reader::spot`]): where it **heard**
//! it say at the fire that it goes today (the evening's word, said for the
//! morrow: [`Held::heard`], kept by whom its ears heard, the place said);
//! else where it **saw** it this journée (its last sighting,
//! [`Close::seen`]); else where it **lives** ([`Close::believed_at`]). The
//! word ends with its journée; the word and the sighting end when what it
//! sees contradicts them, as its home's belief does (D79 amended): standing
//! where it believed it, and not seeing it ([`look`]). Nothing is read of
//! another's body out of its sight, nor of another's mind.
//!
//! **What a list costs of company** ([`Reader::price`]): the signal's own
//! law read forward over the list's hours, each hour by what it expects of
//! that hour of the journée, each stretch answered by those believed where
//! it is spent: an outing with those it expected costs no company, a lone
//! one costs what its hours expected. No number added.
//!
//! **In shadow**: read by no choice; told to the measure when asked
//! ([`super::Brains::trace_company`]: [`super::News::CompanyDay`], and
//! at a set-off home what its level would be answered there against
//! what the walk costs, [`super::News::CompanyHome`]).

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::circle::Close;
use super::lack::{Awaited, Level};
use super::presence;
use super::shadow::Kind;
use super::soi::At;
use super::{
    Mind, PlaceKey, place_centre, place_of, place_side, sight_at, today_u32, within, worth,
};
use crate::{Body, BodyId, Content, Pos, World};

/// What a mind holds of its company by day (in shadow): its level in
/// each need ([`presence::LACK_NEEDS`]), in millionths of a day of need.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    levels: [Level; 4],
    /// The chance each of its notebook is with it at each hour of the
    /// journée, as it lived it.
    awaited: Awaited<(u8, BodyId)>,
    /// Its set-offs home since the last tick, for the measure.
    set_offs: Vec<SetOff>,
    /// Where it heard each of its own say it goes, and the journée said.
    words: BTreeMap<BodyId, Word>,
    /// Those it last saw where it since stood in sight of without seeing
    /// them: the tick of the sighting that no longer holds.
    unseen: BTreeMap<BodyId, u64>,
    /// Its weighings priced since the last tick, for the measure.
    weighings: Vec<CompanyWeighed>,
    /// Whether the measure is asked ([`super::Brains::trace_company`]):
    /// its weighings are priced only then.
    told: bool,
}

/// A word heard at the fire: one of its own goes to `to` on `day`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Word {
    day: u32,
    to: PlaceKey,
    /// It stood in that place on that journée and did not see it there.
    gone: bool,
}

/// Where a mind believes one of its own is today, and by what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    /// The place it heard it say it goes today.
    Said(PlaceKey),
    /// Where it last saw it this journée.
    Seen(Pos),
    /// Where it lives.
    Lives(Pos),
}

impl Spot {
    /// A point of it to walk to.
    fn point(self, side: i32) -> Pos {
        match self {
            Spot::Said(key) => place_centre(key, side),
            Spot::Seen(at) | Spot::Lives(at) => at,
        }
    }

    /// Its number in the measure: 1 said, 2 seen, 3 lives.
    fn code(self) -> u8 {
        match self {
            Spot::Said(_) => 1,
            Spot::Seen(_) => 2,
            Spot::Lives(_) => 3,
        }
    }
}

/// What `mind` sees of where it believed its own today, standing at
/// `here` (read at each thought, after [`super::others::see_own`] wrote
/// its sightings): one seen now is where it sees it; one it does not see
/// while it stands in the place it heard it say it goes today, or in sight
/// of where it last saw it, is believed there no more.
pub(super) fn look(world: &World, rules: &Content, here: Pos, mind: &mut Mind) {
    let (now, today) = (world.tick().0, today_u32(world));
    let (sight, side) = (sight_at(world, rules, here), place_side(rules));
    let held = &mut mind.company_day;
    for c in &mind.own {
        if c.seen.is_some_and(|s| s.tick == now) {
            held.unseen.remove(&c.who);
            continue;
        }
        if let Some(w) = held.words.get_mut(&c.who)
            && w.day == today
            && place_of(here, side) == w.to
        {
            w.gone = true;
        }
        if let Some(seen) = c.seen
            && within(seen.at, here, sight)
        {
            held.unseen.insert(c.who, seen.tick);
        }
    }
}

/// A weighing by day away from its home, priced by its company (the
/// measure, in shadow): its lists as the weighing valued them, each less
/// what its hours cost of company with those believed where they are
/// spent, beside two walks no list holds: home now, and to where it
/// believes one of its own today. Values and prices in millionths of a
/// day of need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanyWeighed {
    /// When.
    pub at: u64,
    /// The first act of the list the weighing chose, and where.
    pub real: (Kind, Pos),
    /// Whether that list goes on with what it held.
    pub held: bool,
    /// That list's value.
    pub real_value: i64,
    /// Its price of company.
    pub real_price: i64,
    /// What the priced weighing would choose: 0 the same list, 1 home
    /// now, 2 to where one of its own is believed today, 3 another of
    /// its lists.
    pub pick: u8,
    /// Its first act and where.
    pub pick_first: (Kind, Pos),
    /// Its value.
    pub pick_value: i64,
    /// Its price of company.
    pub pick_price: i64,
    /// Home now: its value and its price (`None`: no way home known).
    pub home: Option<(i64, i64)>,
    /// To where it believes one of its own today, neither here nor at
    /// its home: by what it believes it (1 said, 2 seen, 3 lives), its
    /// value and its price.
    pub own: Option<(u8, i64, i64)>,
    /// Its level now, the needs together.
    pub level: i64,
    /// The minutes of its walk home.
    pub home_minutes: u64,
}

/// A head's outing said at the evening's talk, priced by its company (the
/// measure, in shadow): the places it weighed, each worth what it nets
/// less what its hours cost of company with those of its own it had heard
/// say they go there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanyOuting {
    /// The places it weighed.
    pub places: u32,
    /// Whether it said one of them, and then whether one of its own it
    /// had heard said that place.
    pub chose: Option<bool>,
    /// One of its own it had heard said a place it weighed.
    pub could_with: bool,
    /// The place the priced reading takes: whether another than the one
    /// said, and whether one of its own it had heard said it.
    pub priced: (bool, bool),
    /// What the place it said costs of company, in millionths of a day
    /// of need.
    pub chose_price: i64,
    /// Its outing's minutes.
    pub chose_minutes: u64,
    /// Its level then, the needs together.
    pub level: i64,
}

/// `body`'s outing at the evening's talk, priced: `list`, the places it
/// weighed, each with its outing's minutes and what it nets an hour, in
/// millionths of a day of need (the fire ranks its places by the hour);
/// `chose`, the place it said; `said`, whether it heard one say it goes
/// to a place. A place is worth what it nets an hour less what its
/// outing costs of company an hour, read from the journée's first hour.
pub(super) fn outing(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    list: &[(PlaceKey, u64, i64)],
    chose: Option<PlaceKey>,
    said: &dyn Fn(BodyId, PlaceKey) -> bool,
) -> Option<CompanyOuting> {
    let reader = Reader::of(world, rules, (body, mind))?;
    let id = body.id();
    let read: Vec<(PlaceKey, bool, i64, i64, u64)> = list
        .iter()
        .map(|&(key, minutes, net)| {
            let filled = reader.filled_by(&|b| b != id && said(b, key));
            let price = reader.price_by(0, &[(minutes, filled)]);
            let an_hour = price * 60 / i64::try_from(minutes.max(1)).unwrap_or(i64::MAX);
            let with = filled.iter().sum::<i64>() > 0;
            (key, with, net - an_hour, price, minutes)
        })
        .collect();
    let best = read.iter().rev().max_by_key(|r| r.2)?;
    let said_one = read.iter().find(|r| Some(r.0) == chose);
    Some(CompanyOuting {
        places: u32::try_from(read.len()).unwrap_or(u32::MAX),
        chose: said_one.map(|r| r.1),
        could_with: read.iter().any(|r| r.1),
        priced: (said_one.is_some_and(|r| r.0 != best.0), best.1),
        chose_price: said_one.map_or(0, |r| r.3),
        chose_minutes: said_one.map_or(0, |r| r.4),
        level: reader.level(),
    })
}

/// A head's company read forward at a thought (in shadow): what it
/// expects of each hour of the journée, and what those believed at a
/// place fill of it.
pub(super) struct Reader<'a> {
    world: &'a World,
    rules: &'a Content,
    body: &'a Body,
    mind: &'a Mind,
    /// What it wants of each hour of the journée, once read.
    wanted: RefCell<[Option<[i64; 4]>; 24]>,
    /// What all those of its notebook would fill.
    whole: [i64; 4],
    /// The minute of the journée now.
    minute: u64,
    at: At,
    today: u32,
    /// The first tick of this journée.
    dawn: u64,
    reach: i32,
    side: i32,
    read: RefCell<Vec<(Pos, [i64; 4])>>,
}

impl<'a> Reader<'a> {
    /// `body`'s reader now; `None` with the signal off or nobody held.
    pub(super) fn of(
        world: &'a World,
        rules: &'a Content,
        (body, mind): (&'a Body, &'a Mind),
    ) -> Option<Self> {
        if rules.needs.company.alone_hour_percent == 0 {
            return None;
        }
        Self::read(world, rules, (body, mind))
    }

    /// `body`'s reader for a weighing: only while the measure is asked.
    pub(super) fn asked(
        world: &'a World,
        rules: &'a Content,
        (body, mind): (&'a Body, &'a Mind),
    ) -> Option<Self> {
        mind.company_day
            .told
            .then(|| Self::of(world, rules, (body, mind)))
            .flatten()
    }

    fn read(
        world: &'a World,
        rules: &'a Content,
        (body, mind): (&'a Body, &'a Mind),
    ) -> Option<Self> {
        let whole = presence::filled(world, rules, (body, mind), &|_| 1000, &|_| true);
        if whole.iter().all(|w| *w <= 0) {
            return None;
        }
        let per_day = world.calendar().ticks_per_day().max(1);
        Some(Reader {
            world,
            rules,
            body,
            mind,
            wanted: RefCell::new([None; 24]),
            whole,
            minute: world.tick().0 % per_day * 1440 / per_day,
            at: At::of(world, rules),
            today: today_u32(world),
            dawn: world.tick().0 / per_day * per_day,
            reach: reach(rules),
            side: place_side(rules),
            read: RefCell::new(Vec::new()),
        })
    }

    /// Where it believes `c` today: the place it heard it say it goes
    /// today, not contradicted; else where it last saw it this journée,
    /// not contradicted; else where it lives.
    pub(super) fn spot(&self, c: &Close) -> Option<Spot> {
        let held = &self.mind.company_day;
        if let Some(w) = held.words.get(&c.who)
            && w.day == self.today
            && !w.gone
        {
            return Some(Spot::Said(w.to));
        }
        if let Some(seen) = c.seen
            && seen.tick >= self.dawn
            && held.unseen.get(&c.who) != Some(&seen.tick)
        {
            return Some(Spot::Seen(seen.at));
        }
        c.believed_at().map(Spot::Lives)
    }

    /// Whether one believed at `spot` is with a body at `p`: within a
    /// voice's reach of it, or in the place said.
    fn there(&self, spot: Spot, p: Pos) -> bool {
        match spot {
            Spot::Said(key) => place_of(p, self.side) == key,
            Spot::Seen(at) | Spot::Lives(at) => within(at, p, self.reach),
        }
    }

    /// What those `with` it fill of its needs.
    pub(super) fn filled_by(&self, with: &dyn Fn(BodyId) -> bool) -> [i64; 4] {
        presence::filled(
            self.world,
            self.rules,
            (self.body, self.mind),
            &|b| if with(b) { 1000 } else { 0 },
            &|_| true,
        )
    }

    /// What those it believes at `p` today fill of its needs.
    fn filled(&self, p: Pos) -> [i64; 4] {
        if let Some(known) = self.read.borrow().iter().find(|(at, _)| *at == p) {
            return known.1;
        }
        let id = self.body.id();
        let filled = self.filled_by(&|b| {
            b != id
                && self
                    .mind
                    .close(b)
                    .and_then(|c| self.spot(c))
                    .is_some_and(|s| self.there(s, p))
        });
        self.read.borrow_mut().push((p, filled));
        filled
    }

    /// Its level now, the needs together.
    pub(super) fn level(&self) -> i64 {
        let held = &self.mind.company_day;
        held.levels
            .iter()
            .map(|l| l.read(self.at.milli, self.at.day.1))
            .sum()
    }

    /// What it wants of the hour `hour` of the journée, in millionths of
    /// a day of need an hour ([`wanted`]): the greater of what those of
    /// its notebook would fill, each near by the chance it lived of it at
    /// that hour, and of its ground.
    fn wanted_at(&self, hour: u8) -> [i64; 4] {
        let slot = usize::from(hour % 24);
        if let Some(known) = self.wanted.borrow()[slot] {
            return known;
        }
        let awaited = &self.mind.company_day.awaited;
        let expected = presence::filled(
            self.world,
            self.rules,
            (self.body, self.mind),
            &|b| awaited.chance((hour % 24, b), self.at),
            &|_| true,
        );
        let ground = ground_of(self.rules, self.at);
        let mut wants = [0; 4];
        for (i, w) in wants.iter_mut().enumerate() {
            *w = wanted(
                &|need| rise(self.rules, need),
                ground,
                expected[i],
                self.whole[i],
            );
        }
        self.wanted.borrow_mut()[slot] = Some(wants);
        wants
    }

    /// What `stretches` cost of company from the minute `from` of a
    /// journée, each its minutes and what those with it then fill: its
    /// level after them less its level now, by the hour's law
    /// ([`Held::lived`]) read hour after hour, each by what it wants of
    /// that hour of the journée as it holds it now, and of the part of an
    /// hour left (its fade over the stretches left out: half at a season).
    pub(super) fn price_by(&self, from: u64, stretches: &[(u64, [i64; 4])]) -> i64 {
        let mut levels = self.mind.company_day.levels;
        let mut minute = from;
        for &(minutes, filled) in stretches {
            for step in 0..minutes.div_ceil(60) {
                let part = i64::try_from((minutes - step * 60).min(60) * 1000 / 60).unwrap_or(0);
                let hour = u8::try_from(minute / 60 % 24).unwrap_or(0);
                let wanted = self.wanted_at(hour);
                for (i, l) in levels.iter_mut().enumerate() {
                    let (expected, received) = (wanted[i], rise(self.rules, filled[i]));
                    if part == 1000 {
                        l.occasion(expected, received, self.at);
                    } else {
                        l.part(expected, received, self.at, part);
                    }
                }
                minute += 60;
            }
        }
        let after: i64 = levels
            .iter()
            .map(|l| l.read(self.at.milli, self.at.day.1))
            .sum();
        after - self.level()
    }

    /// What `stretches` cost of company, each a place and its minutes,
    /// with those it believes there today.
    pub(super) fn price(&self, stretches: &[(Pos, u64)]) -> i64 {
        let by: Vec<(u64, [i64; 4])> = stretches
            .iter()
            .map(|&(p, minutes)| (minutes, self.filled(p)))
            .collect();
        self.price_by(self.minute, &by)
    }

    /// Where it believes today the one of its own that would fill the
    /// most of its needs, neither with it at any of `not`: a point of it
    /// to walk to, and by what it believes it; the first of its notebook
    /// at a tie.
    pub(super) fn own_elsewhere(&self, not: &[Pos]) -> Option<(Pos, u8)> {
        let id = self.body.id();
        let mut best: Option<(i64, Pos, u8)> = None;
        for c in self.mind.own.iter().filter(|c| c.who != id) {
            let Some(spot) = self.spot(c) else {
                continue;
            };
            if not.iter().any(|p| self.there(spot, *p)) {
                continue;
            }
            let to = spot.point(self.side);
            let fills: i64 = self.filled(to).iter().sum();
            if fills > 0 && best.is_none_or(|b| fills > b.0) {
                best = Some((fills, to, spot.code()));
            }
        }
        best.map(|(_, to, code)| (to, code))
    }
}

/// An hour's reading of a body's company (the measure): each need by
/// [`presence::LACK_NEEDS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanyHour {
    /// The level after the hour, in millionths of a day of need.
    pub level: [i64; 4],
    /// What it expected of this hour of the journée, per mille of a day
    /// of need.
    pub expected: [i64; 4],
    /// What those within earshot fill.
    pub filled: [i64; 4],
    /// Whether it stands within a voice's reach of its home (the measure).
    pub home: bool,
}

/// What an hour raises a need wholly empty of `need` per mille of a day
/// of need, in millionths of a day of need: the pressing hunger's rise
/// in an hour of a fast, a full liver's stretch, by the content's
/// percent.
fn rise(rules: &Content, need: i64) -> i64 {
    let fast = i64::try_from(rules.needs.liver_stretch(0).0).unwrap_or(0) / 24;
    need.max(0) * fast / 1000 * i64::from(rules.needs.company.alone_hour_percent) / 100
}

/// The ground's share, in millionths of what all its own would fill:
/// the share at which the ground alone, nothing received, settles at
/// `ceiling` (millionths of a day of need) for a need wholly empty that
/// an hour raises `an_hour`. An hour adds the share of `an_hour` and the
/// level kept fades by an hour of a season ([`super::belief::aged`]), so
/// it settles at the share of `an_hour` times the hours of a season and
/// one. Réglé by analogy with hunger's ceiling; no figure of its own.
fn ground_ppm(ceiling: i64, an_hour: i64, season: u32) -> i64 {
    let hours = i64::from(season.max(1)) * 24 + 1;
    if an_hour <= 0 {
        return 0;
    }
    (i128::from(ceiling.max(0)) * 1_000_000 / (i128::from(an_hour) * i128::from(hours)))
        .min(1_000_000)
        .try_into()
        .unwrap_or(0)
}

/// The ground's share by the content, a season as `at` holds it: the
/// ceiling a day of need by `company.alone_permille` (what the night's
/// law says being alone costs the most sociable; where the pressing
/// hunger tops).
fn ground_of(rules: &Content, at: At) -> i64 {
    ground_ppm(
        i64::from(rules.needs.company.alone_permille) * 1000,
        rise(rules, 1000),
        at.day.1,
    )
}

/// What a body wants of an hour in one need, in millionths of a day of
/// need an hour: the greater of what it `expected` of this hour and of
/// its ground, `ground` millionths of what the `whole` of its notebook
/// would fill (both per mille of a day of need, raised by `rise`).
fn wanted(rise: &dyn Fn(i64) -> i64, ground: i64, expected: i64, whole: i64) -> i64 {
    let floor = i128::from(rise(whole)) * i128::from(ground) / 1_000_000;
    rise(expected).max(i64::try_from(floor).unwrap_or(0))
}

/// A voice's reach, in tiles (`trials.imitate_tiles`).
fn reach(rules: &Content) -> i32 {
    i32::try_from(rules.needs.trials.imitate_tiles).unwrap_or(i32::MAX)
}

/// What those of its notebook fill of its needs, each near by what the
/// reader given says, per mille ([`presence::filled`]).
type Fills<'a> = &'a dyn Fn(&dyn Fn(BodyId) -> i64) -> [i64; 4];

/// The hour of the journée now, 0 to 23.
fn hour_of(world: &World) -> u8 {
    let per_day = world.calendar().ticks_per_day().max(1);
    u8::try_from(world.tick().0 % per_day * 24 / per_day).unwrap_or(0)
}

impl Held {
    /// One hour of the journée lived (the law, D79's with the occasion
    /// « this hour of the journée »): `own`, those of its notebook, each
    /// with it or not. What it expected of this hour, each of them near
    /// by the chance it lived of it at this same hour; what it wanted,
    /// the greater of that and of its ground (`ground` millionths of what
    /// they would all fill, [`wanted`]); what it received, those with it,
    /// whole; its level in each need answered and raised by them
    /// ([`Level::occasion`], by `rise`); then each expectation of this
    /// hour moved by the hour itself. The level after, what was expected
    /// and what was received.
    fn lived(
        &mut self,
        hour: u8,
        own: &[(BodyId, bool)],
        (fills, rise, ground): (Fills, &dyn Fn(i64) -> i64, i64),
        at: At,
    ) -> [[i64; 4]; 3] {
        let awaited = &self.awaited;
        let expected = fills(&|b| awaited.chance((hour, b), at));
        let whole = fills(&|_| 1000);
        let received = fills(&|b| {
            if own.iter().any(|o| o.0 == b && o.1) {
                1000
            } else {
                0
            }
        });
        let mut level = [0; 4];
        for (i, l) in self.levels.iter_mut().enumerate() {
            let wants = wanted(rise, ground, expected[i], whole[i]);
            level[i] = l.occasion(wants, rise(received[i]), at);
        }
        for &(who, came) in own {
            self.awaited.occasion((hour, who), came, at);
        }
        self.awaited
            .retain(&|(_, who)| own.iter().any(|o| o.0 == who));
        [level, expected, received]
    }
}

/// `body`'s hour: its level in each need answered by those `with` it and
/// raised by what it wanted of this hour of the journée (what it expected
/// of it, its ground at least) and they do not fill ([`Held::lived`]). `alive` says whom it believes alive: one it
/// believes dead is expected no more.
pub(super) fn hour(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    with: &dyn Fn(BodyId) -> bool,
    alive: &dyn Fn(BodyId) -> bool,
) -> CompanyHour {
    let id = body.id();
    let own: Vec<(BodyId, bool)> = mind
        .circle(rules)
        .filter(|c| c.who != id && alive(c.who))
        .map(|c| (c.who, with(c.who)))
        .collect();
    let mut held = std::mem::take(&mut mind.company_day);
    let read = &*mind;
    let at = At::of(world, rules);
    let [level, expected, filled] = held.lived(
        hour_of(world),
        &own,
        (
            &|near| presence::filled(world, rules, (body, read), near, alive),
            &|need| rise(rules, need),
            ground_of(rules, at),
        ),
        at,
    );
    mind.company_day = held;
    CompanyHour {
        level,
        expected,
        filled,
        home: within(body.pos(), mind.ways.home, reach(rules)),
    }
}

/// What `body`'s level would be answered, in millionths of a day of
/// need, were those of its notebook `there` with it: each need's level
/// in the share they fill of what it wants of this hour of the journée
/// ([`hour`]'s answer).
pub(super) fn answered(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    there: &dyn Fn(BodyId) -> bool,
    alive: &dyn Fn(BodyId) -> bool,
) -> (i64, i64) {
    let at = At::of(world, rules);
    let (hour, awaited) = (hour_of(world), &mind.company_day.awaited);
    let expected = presence::filled(
        world,
        rules,
        (body, mind),
        &|b| awaited.chance((hour, b), at),
        alive,
    );
    let filled = presence::filled(
        world,
        rules,
        (body, mind),
        &|b| if there(b) { 1000 } else { 0 },
        alive,
    );
    let whole = presence::filled(world, rules, (body, mind), &|_| 1000, alive);
    let (rise, ground) = (|need| rise(rules, need), ground_of(rules, at));
    let (mut level, mut answered) = (0, 0);
    for (i, l) in mind.company_day.levels.iter().enumerate() {
        let kept = l.read(at.milli, at.day.1);
        level += kept;
        let wants = wanted(&rise, ground, expected[i], whole[i]);
        if wants > 0 {
            let share = i128::from(rise(filled[i]).clamp(0, wants));
            answered += i64::try_from(i128::from(kept) * share / i128::from(wants)).unwrap_or(0);
        }
    }
    (level, answered)
}

/// A set-off home, kept until told (the measure).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SetOff {
    /// When.
    pub(super) at: u64,
    /// The night come.
    pub(super) night: bool,
    /// Its level, the needs together, in millionths of a day of need.
    pub(super) level: i64,
    /// What those it believes at its home would answer of it.
    pub(super) answered: i64,
    /// What the walk costs it now, in per mille of a day of need.
    pub(super) walk: i64,
    /// The walk's minutes.
    pub(super) minutes: u64,
}

impl Held {
    /// Its set-offs home since last taken.
    pub(super) fn take_set_offs(&mut self) -> Vec<SetOff> {
        std::mem::take(&mut self.set_offs)
    }

    /// It heard `who`, one of its own, say at the fire it goes to `to` on
    /// the journée `day`: kept for that journée; the words of the journées
    /// before are dropped.
    pub(super) fn heard(&mut self, who: BodyId, day: u32, to: PlaceKey) {
        self.words.retain(|_, w| w.day >= day);
        self.words.insert(
            who,
            Word {
                day,
                to,
                gone: false,
            },
        );
    }

    /// Those of its own it holds a word of for the journée `day`, each
    /// with the place said.
    pub(super) fn words_for(&self, day: u32) -> Vec<(BodyId, PlaceKey)> {
        self.words
            .iter()
            .filter(|(_, w)| w.day == day)
            .map(|(&who, w)| (who, w.to))
            .collect()
    }

    /// A weighing priced, kept until told (the measure).
    pub(super) fn weighed(&mut self, priced: CompanyWeighed) {
        self.weighings.push(priced);
    }

    /// Its weighings priced since last taken; whether the measure is
    /// asked is kept for the next ones.
    pub(super) fn take_weighings(&mut self, told: bool) -> Vec<CompanyWeighed> {
        self.told = told;
        std::mem::take(&mut self.weighings)
    }
}

/// `body` sets off home to `camp`, the `night` come or not: kept for the
/// measure, its level, what those of its notebook it believes live
/// within the fire's reach of its home would answer of it
/// ([`Close::believed_at`]), what the walk costs it now
/// ([`worth::walk_now_cost`], by the way its map knows) and the walk's
/// minutes.
pub(super) fn set_off(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    (camp, night): (Pos, bool),
) {
    let reach = reach(rules);
    let there = |b: BodyId| {
        mind.close(b)
            .and_then(Close::believed_at)
            .is_some_and(|p| within(p, camp, reach))
    };
    let (level, answered) = answered(world, rules, (body, mind), &there, &|_| true);
    let tiles = mind.walk_cost(world, rules, (body.pos(), camp));
    let walk = worth::walk_now_cost(world, rules, body, mind, tiles);
    let minutes = worth::walk_minutes(world, rules, body, tiles);
    mind.company_day.set_offs.push(SetOff {
        at: world.tick().0,
        night,
        level,
        answered,
        walk,
        minutes,
    });
}

#[cfg(test)]
mod tests {
    use super::super::lack::Level;
    use super::super::soi::At;
    use super::{Held, ground_ppm};
    use crate::BodyId;

    /// A body of the law's test: its spouse (1) and three others of its
    /// own (2, 3, 4), what each near fills of one need, summed and capped
    /// at the whole (the union law taken as proportional), by its
    /// sociability; an hour's rise a full liver's stretch (667 thousandths
    /// in 22 hours, at 100 %).
    struct Lives {
        held: Held,
        sociable: i64,
        journee: u32,
    }

    impl Lives {
        const OWN: [(u32, i64); 4] = [(1, 400), (2, 200), (3, 200), (4, 200)];

        fn new(sociable: i64) -> Self {
            Lives {
                held: Held::default(),
                sociable,
                journee: 0,
            }
        }

        /// One hour lived with those `with` says; the level after, in
        /// millionths of a day of need.
        fn hour(&mut self, hour: u8, with: &dyn Fn(u32) -> bool) -> i64 {
            let own: Vec<(BodyId, bool)> = Self::OWN
                .iter()
                .map(|&(who, _)| (BodyId(who), with(who)))
                .collect();
            let sociable = self.sociable;
            let at = At {
                day: (self.journee, 16),
                milli: u64::from(self.journee) * 1000 + u64::from(hour) * 1000 / 24,
                share: 250,
            };
            let [level, ..] = self.held.lived(
                hour,
                &own,
                (
                    &|near| {
                        let sum: i64 = Self::OWN
                            .iter()
                            .map(|&(who, fills)| fills * near(BodyId(who)) / 1000)
                            .sum();
                        [sum.min(1000) * sociable / 100, 0, 0, 0]
                    },
                    &|need| need * (667_000 * 24 / 22 / 24) / 1000,
                    ground_ppm(1_000_000, 667_000 * 24 / 22 / 24, 16),
                ),
                at,
            );
            level[0]
        }

        /// `journees` journées lived, each hour with those `with` says of
        /// it; the level at the end of each.
        fn live(&mut self, journees: u32, with: &dyn Fn(u8, u32) -> bool) -> Vec<i64> {
            (0..journees)
                .map(|_| {
                    let mut level = 0;
                    for hour in 0..24 {
                        level = self.hour(hour, &|who| with(hour, who));
                    }
                    self.journee += 1;
                    level
                })
                .collect()
        }

        /// One who lived a season among all of its own at every hour.
        fn settled(sociable: i64) -> Self {
            let mut lives = Lives::new(sociable);
            let levels = lives.live(16, &|_, _| true);
            assert!(levels.iter().all(|l| *l == 0), "{levels:?}");
            lives
        }
    }

    /// The project lead's test of the form (28 December 2026: « les
    /// chasseurs qui vont chasser 3-4 jours, les explorateurs qui partent
    /// 5-6 jours… les guerriers »; « les guerriers et les chasseurs soient
    /// en groupe et ça va, manquent quand même leur conjoint à la maison…
    /// Pour l'explorateur seul, ça sera beaucoup plus acceptable si… la
    /// compagnie ne le touche pas trop »), computed by the law alone.
    /// Orders, no tuned value: away with three of its own the lack stays
    /// small and does not grow from the third journée to the sixth; alone
    /// it rises, peaks, then falls (lower at 16 journées, lower again at
    /// 32); the less sociable pays less; a lone morning that is its habit
    /// costs less than a first one. And the ground (lot 4; the project
    /// lead, 28 December 2026, on the need of the others never dying out
    /// wholly: « Je suis complètement d'accord. »): alone, the level never
    /// reaches zero for a sociability above zero and stays bounded, at the
    /// ceiling its size is computed from; in a group it stays small.
    #[test]
    fn away_in_a_group_stays_small_and_alone_rises_then_falls() {
        // The hunters and the warriors: three of its own, the spouse home.
        let mut group = Lives::settled(100);
        let group = group.live(400, &|_, who| who != 1);
        // The lone explorer.
        let mut alone = Lives::settled(100);
        let alone = alone.live(400, &|_, _| false);
        assert!(group[0] > 0, "its spouse is lacked all the same: {group:?}");
        for day in 0..6 {
            assert!(group[day] * 2 < alone[day], "{group:?} / {alone:?}");
        }
        assert!(group[5] <= group[2], "no growth from 3 to 6: {group:?}");
        let peak = (0..32).max_by_key(|&d| alone[d]).unwrap();
        assert!(peak > 0 && peak < 15, "it rises to a peak: {alone:?}");
        assert!(
            alone.windows(2).take(peak).all(|w| w[1] > w[0]),
            "{alone:?}"
        );
        assert!(alone[15] < alone[peak], "lower at 16: {alone:?}");
        assert!(alone[31] < alone[15], "lower again at 32: {alone:?}");
        // The one company touches less pays less, the least nothing.
        let mut cool = Lives::settled(20);
        let cool = cool.live(400, &|_, _| false);
        for day in 0..400 {
            assert!(cool[day] < alone[day], "{cool:?} / {alone:?}");
        }
        // The ground: alone it never reaches zero nor passes its peak,
        // and settles at a day of need for the most sociable; in a group
        // it stays small.
        assert!(alone.iter().chain(&cool).all(|l| *l > 0), "{cool:?}");
        assert!(alone.iter().all(|l| *l <= alone[peak]), "{alone:?}");
        assert!((alone[399] - 1_000_000).abs() < 50_000, "{}", alone[399]);
        assert!((cool[399] - 200_000).abs() < 10_000, "{}", cool[399]);
        for day in 0..400 {
            assert!(group[day] * 2 < alone[day], "day {day}: {}", group[day]);
        }
        let mut loner = Lives::settled(0);
        assert!(loner.live(6, &|_, _| false).iter().all(|l| *l == 0));
        // A morning of four hours alone, its own there the rest of the
        // journée: a first one, one journée in two, every journée.
        let morning = |alone_every: u32| {
            let mut lives = Lives::new(100);
            for journee in 0..16u32 {
                let lone = alone_every > 0 && journee % alone_every == 0;
                lives.live(1, &|hour, _| hour >= 4 || !lone);
            }
            lives
        };
        let lone_morning =
            |mut lives: Lives| (0..4).fold(0, |_, hour| lives.hour(hour, &|_| false));
        let (first, half, usual) = (
            lone_morning(morning(0)),
            lone_morning(morning(2)),
            lone_morning(morning(1)),
        );
        assert!(first > half && half > usual, "{first} / {half} / {usual}");
        assert!(usual > 0, "its ground, in its lone hours of habit too");
    }

    /// A list's hours read forward (D85 amended): a part of an hour moves
    /// the level by that part of what the hour would, alone as among its
    /// own; so a lone outing costs its hours and one with all of its own
    /// costs nothing and answers what it carried.
    #[test]
    fn a_part_of_an_hour_moves_it_by_that_part() {
        let at = At {
            day: (1, 16),
            milli: 1000,
            share: 250,
        };
        let mut level = Level::default();
        assert_eq!(level.occasion(10_000, 0, at), 10_000);
        let (mut alone, mut among) = (level, level);
        assert_eq!(alone.part(10_000, 0, at, 500), 15_000);
        assert_eq!(among.part(10_000, 10_000, at, 500), 5_000);
    }

    /// The hand walk of the lot: a need of 500 per mille rising 15 159
    /// millionths an hour alone (a full liver's stretch, 667 thousandths
    /// in 22 hours, at 100 %); four hours alone, then an hour among all
    /// of its own ends it, an hour among half of them halves it.
    #[test]
    fn hours_alone_raise_it_and_those_present_answer_it() {
        let per_hour = 500 * (667_000 * 24 / 22 / 24) / 1000;
        assert_eq!(per_hour, 15_159);
        let at = |hour: u64| At {
            day: (1, 16),
            milli: 1000 + hour * 1000 / 24,
            share: 250,
        };
        let mut level = Level::default();
        for h in 1..=4 {
            level.occasion(per_hour, 0, at(h));
        }
        let alone = level.read(at(4).milli, 16);
        assert_eq!(alone, 60_400, "four hours, less their fade");
        let mut half = level;
        assert_eq!(level.occasion(per_hour, per_hour, at(5)), 0);
        let halved = half.occasion(per_hour, per_hour / 2, at(5));
        assert!(
            (halved - (alone / 2 + per_hour / 2)).abs() < 100,
            "{halved}"
        );
    }
}
