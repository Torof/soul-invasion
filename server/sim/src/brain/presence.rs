//! The presence of its own in its night: the first caller of the lack of
//! what is expected ([`super::lack`]; D79, step 1, in shadow, 26
//! December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-le-manque-de-l-autre-2026-12-26.md`
//! § 2).
//!
//! **The thing expected** is one of its notebook lying in its night; **the
//! occasion** is the night, read at dawn where the brain already reads
//! who lay within the fire's reach ([`super::Brains::feel_company`]);
//! **the need served** is what a move's ties are weighed in, the
//! intimate, the relational and the night's safety, and its care for a
//! child of its own, by the one function that says what a presence
//! fills ([`worlds::ties`]): expected, each of
//! its notebook near by the chance it comes; received, those who lay
//! there, whole. The union law makes a need filled by whoever is there.
//!
//! **When a night without one is a disappointment** (the model's doubt
//! 3, a reading of this shadow, flagged to the project lead): when the
//! mind counted on it. It does not while one of its close is away no
//! longer than it has known it stay away and come back
//! ([`super::search::KinSeen::counted_on`]); it does at once when that
//! one said it goes to live elsewhere, was searched, was not seen where
//! the mind believed it ([`super::others::see_own`]), or is believed
//! dead. The lack itself rises through a usual absence: the bed is empty.
//!
//! **One believed dead stays counted on** until the expectation of it is
//! worn to nothing: the notebook strikes it at dawn
//! ([`Mind::circle_dawn`]), so this shadow keeps what the notebook held
//! of it, faded as the notebook fades one lived apart, and reads the
//! needs with it put back. Nothing is written in the notebook.
//!
//! **The founders** hold the memory their kit already gives: the nights
//! lain against their spouse ([`super::founders_nights`]), each one an
//! occasion it came.
//!
//! **In shadow**: read by no choice; told to the measure
//! ([`super::News::Lack`]).

use std::borrow::Cow;

use super::Mind;
use super::circle::Close;
use super::lack::{Awaited, Level};
use super::soi::At;
use super::worlds::{self, Lives, Worlds};
use crate::{Body, BodyId, Content, World};

/// The needs a presence serves, by their names in the report: its own
/// three, and its care for a child of its own (the child's figure's
/// part, at its care by the curve at its age, D69).
pub const LACK_NEEDS: [&str; 4] = ["intimate", "relational", "collective", "care"];

/// What a mind holds of the presences it expects (in shadow).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    /// The chance each of its notebook lies in its night.
    awaited: Awaited<BodyId>,
    /// Its lack in each need ([`LACK_NEEDS`]), per mille of a day of need.
    levels: [Level; 4],
    /// Those it believes dead and still counts on, as its notebook held
    /// them.
    gone: Vec<Close>,
}

impl Held {
    /// The founders' kit: `who` lay in its night `nights` thousandths of
    /// a night before the world began.
    pub(super) fn kit(&mut self, who: BodyId, nights: u64, at: At) {
        self.awaited.remembered(who, nights, at);
    }
}

/// One of its notebook at a night's reading (the measure).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LackFed {
    /// Who.
    pub who: BodyId,
    /// The chance it came, as the mind held it lying down, per mille.
    pub chance: i64,
    /// It lay in its night.
    pub came: bool,
    /// The mind counted on it this night: the night moved its chance.
    pub counted: bool,
    /// Believed dead.
    pub gone: bool,
    /// What its absence alone left lacking of what was expected, the
    /// needs together, per mille of a day of need.
    pub share: i64,
}

/// A night's reading of a mind's lack (the measure): each need by
/// [`LACK_NEEDS`], per mille of a day of need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LackNight {
    /// The level after the night.
    pub level: [i64; 4],
    /// What was expected of the night.
    pub expected: [i64; 4],
    /// What was received.
    pub received: [i64; 4],
    /// Each one it expected at all or who came.
    pub fed: Vec<LackFed>,
}

/// What those near fill of `body`'s needs ([`LACK_NEEDS`]), each of its
/// notebook near by `near` per mille, against nobody near, in per mille
/// of a day of need: the one reading of what a presence fills
/// ([`worlds::ties`], the union law; a world of presences with no
/// places, [`Lives::Near`]), the night's ([`night`]) and the hour's
/// ([`super::company_day`]). `alive` says whom it believes alive.
pub(super) fn filled(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    near: &dyn Fn(BodyId) -> i64,
    alive: &dyn Fn(BodyId) -> bool,
) -> [i64; 4] {
    let here = body.pos();
    worlds::ties(
        world,
        rules,
        (body, mind),
        &Worlds {
            from: here,
            to: here,
            seen: &[],
            lives: &|b| Some(Lives::Near(0, near(b))),
            alive,
        },
    )
    .needs
}

/// `body`'s night read at dawn: what it expected of those of its
/// notebook, what it received of those `with` it, its lack moved by the
/// difference, then each expectation by the night itself. `alive` says
/// whom it believes alive.
pub(super) fn night(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    with: &dyn Fn(BodyId) -> bool,
    alive: &dyn Fn(BodyId) -> bool,
) -> LackNight {
    let id = body.id();
    let at = At::of(world, rules);
    let mut held = std::mem::take(&mut mind.presence);
    // Those it believes dead: kept as its notebook held them, faded as
    // one lived apart, while it still counts on them.
    let keep = i64::from(rules.needs.moving.circle_keep_permille.min(1000));
    for g in &mut held.gone {
        g.apart(keep);
    }
    for c in mind.own.iter().filter(|c| c.who != id && !alive(c.who)) {
        if held.gone.iter().all(|g| g.who != c.who) {
            held.gone.push(*c);
        }
    }
    let awaited = &held.awaited;
    held.gone
        .retain(|g| g.held() && awaited.chance(g.who, at) > 0);
    // Its notebook with them put back, for this reading alone.
    let read: Cow<Mind> = if held.gone.is_empty() {
        Cow::Borrowed(&*mind)
    } else {
        let mut with_gone = mind.clone();
        with_gone
            .own
            .retain(|c| held.gone.iter().all(|g| g.who != c.who));
        with_gone.own.extend(held.gone.iter().copied());
        Close::rank(&mut with_gone.own);
        Cow::Owned(with_gone)
    };
    let today = at.day.0;
    let mut fed: Vec<LackFed> = read
        .circle(rules)
        .filter(|c| c.who != id)
        .map(|c| {
            let gone = held.gone.iter().any(|g| g.who == c.who);
            let came = !gone && with(c.who);
            LackFed {
                who: c.who,
                chance: held.awaited.chance(c.who, at),
                came,
                counted: came
                    || gone
                    || c.gone_from.is_some()
                    || read.kin.get(&c.who).is_none_or(|k| k.counted_on(today)),
                gone,
                share: 0,
            }
        })
        .collect();
    // What a night fills of its needs, each of its notebook near by
    // `near` per mille, against a night with nobody.
    let filled = |near: &dyn Fn(BodyId) -> i64| -> [i64; 4] {
        self::filled(world, rules, (body, &read), near, &|_| true)
    };
    let of = |fed: &[LackFed], who: BodyId| fed.iter().find(|f| f.who == who).copied();
    let expected = filled(&|b| of(&fed, b).map_or(0, |f| f.chance));
    let received = filled(&|b| of(&fed, b).map_or(0, |f| if f.came { 1000 } else { 0 }));
    let whole: i64 = expected.iter().sum();
    for i in 0..fed.len() {
        let one = fed[i];
        if one.came || one.chance == 0 {
            continue;
        }
        let without = filled(&|b| {
            of(&fed, b)
                .filter(|f| f.who != one.who)
                .map_or(0, |f| f.chance)
        });
        fed[i].share = whole - without.iter().sum::<i64>();
    }
    drop(read);
    let mut level = [0; 4];
    for (i, l) in held.levels.iter_mut().enumerate() {
        level[i] = l.occasion(expected[i], received[i], at);
    }
    for f in fed.iter().filter(|f| f.counted) {
        held.awaited.occasion(f.who, f.came, at);
    }
    held.awaited.retain(&|k| fed.iter().any(|f| f.who == k));
    fed.retain(|f| f.came || f.chance > 0);
    mind.presence = held;
    LackNight {
        level,
        expected,
        received,
        fed,
    }
}

#[cfg(test)]
mod tests {
    /// In shadow: outside the mechanism and its callers, the brain names
    /// them only where the kit is given, the night and the hour are read
    /// and told, a set-off home is measured, a word heard at the fire is
    /// kept, what is seen of where its own were believed is read, and a
    /// weighing and an outing are priced for the measure; no weighing
    /// reads a level.
    #[test]
    fn no_weighing_reads_the_level() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![src.join("brain.rs")];
        for entry in std::fs::read_dir(src.join("brain")).unwrap() {
            files.push(entry.unwrap().path());
        }
        let allowed = [
            "mod presence;",
            "pub use presence::{LACK_NEEDS, LackFed, LackNight};",
            "presence: presence::Held,",
            "presence: presence::Held::default(),",
            "mind.presence.kit(o, nights, soi::At::of(world, rules));",
            "let night = presence::night(world, rules, (body, mind), &with, &alive);",
            "mod company_day;",
            "pub use company_day::{CompanyHour, CompanyOuting, CompanyWeighed};",
            "company_day: company_day::Held,",
            "company_day: company_day::Held::default(),",
            "let hour = company_day::hour(world, rules, (body, mind), &with, &alive);",
            "for s in mind.company_day.take_set_offs() {",
            "super::company_day::set_off(world, rules, (t.body, mind), (camp, t.night));",
            "use super::company_day::{CompanyWeighed, Reader as CompanyReader};",
            "super::company_day::look(world, rules, here, mind);",
            "mind.company_day.weighed(priced);",
            "for priced in mind.company_day.take_weighings(told) {",
            "mind.company_day.heard(who, today, key);",
            "company_day::outing(world, rules, (body, mind), &read, choice.1, &goes)",
            "words: mind.company_day.words_for(today),",
        ];
        let mut seen = 0;
        for file in files {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            if ["lack.rs", "presence.rs", "belong.rs", "company_day.rs"].contains(&name.as_str()) {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap();
            for line in text.lines().map(str::trim) {
                if line.starts_with("//") {
                    continue;
                }
                let names = ["presence", "lack::", "Level", "Awaited", "company_day"]
                    .iter()
                    .any(|w| line.contains(w));
                if names {
                    assert!(allowed.contains(&line), "{name}: {line}");
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, allowed.len());
    }
}
