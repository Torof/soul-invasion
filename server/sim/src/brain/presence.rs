//! The presence of its own in its night: the first caller of the lack of
//! what is expected ([`super::lack`]; D79, step 1, 26 December 2026; the
//! model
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
//! **Read by the night's price** (D79 amended, 29 December 2026, the
//! appreciation's lot 5; before, in shadow): what a night would leave it
//! lacking, lain with those a place holds, is the level it carries as
//! that night would move it ([`ahead`]), read wherever a night is priced
//! ([`super::worth::night_lack`]). Told to the measure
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

/// What a mind holds of the presences it expects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    /// The chance each of its notebook lies in its night.
    awaited: Awaited<BodyId>,
    /// Its lack in each need ([`LACK_NEEDS`]), per mille of a day of need.
    levels: [Level; 4],
    /// Those it believes dead and still counts on, as its notebook held
    /// them.
    gone: Vec<Close>,
    /// What it expects of tonight, read once a tick ([`ahead`]).
    scratch: Scratch,
}

/// A reading kept for the tick it was made at: what the mind expects of
/// its night, and its notebook with those it still counts on put back.
/// Never part of what a mind holds: a copy starts empty, and two minds
/// are the same whatever they kept here.
#[derive(Default)]
struct Scratch(std::cell::RefCell<Option<Expected>>);

/// The tick, what is expected of the night in each need, the notebook
/// read (`None`: the mind's own), and what each company already read
/// this tick gives ([`Received`]).
type Expected = (u64, [i64; 4], Option<Box<Mind>>, Vec<Received>);

/// What a company gives of what is expected, kept by all the reading
/// asked: each one it asked of and whether that one lay there. Two
/// places where the same ones lie are one reading.
type Received = (Vec<(BodyId, i64)>, [i64; 4]);

impl Clone for Scratch {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Scratch {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Scratch {}

impl std::fmt::Debug for Scratch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Scratch")
    }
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
    held.scratch = Scratch::default();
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

impl Mind {
    /// Its night read ([`night`]), `others` having lain
    /// with it: each of its notebook it counted on and who did not lie
    /// there let it down ([`super::page::Pages::let_down`]) by the chance it held that
    /// one lies there (`fed`), of what its lying there would have written
    /// on its page: the night's company filled with one more, shared
    /// among them all, as the first door shares it.
    pub(super) fn night_let_down(
        &mut self,
        rules: &Content,
        others: u32,
        fed: &[LackFed],
        tally: &mut super::page::Tally,
    ) {
        let company = &rules.needs.company;
        let had_it_come = company
            .lacking_permille(self.sociable, 0)
            .saturating_sub(company.lacking_permille(self.sociable, others + 1))
            .saturating_mul(1000)
            / (u64::from(others) + 1);
        let had_it_come = i64::try_from(had_it_come).unwrap_or(i64::MAX);
        for f in fed.iter().filter(|f| f.counted && !f.came) {
            self.pages.let_down(
                super::page::Need::Company,
                f.who,
                had_it_come.saturating_mul(f.chance) / 1000,
                tally,
            );
        }
    }
}

/// What `body`'s night would leave it lacking were it lain with those
/// `lies` says lie there, the needs together, in per mille of a day of
/// need (D79 amended, 29 December 2026, the appreciation's lot 5: the
/// lack is read by a choice): the level it carries, answered by what
/// those there give of what it expects of its night, then raised by what
/// is expected and not received, as the night itself will move it
/// ([`night`], [`Level::occasion`]), written nowhere. A night with all it
/// expects ends the lack carried; a night without one it expects costs
/// what it carries of the nights before and this one more: the lack
/// accumulates with the absence, and falls back as the expectation
/// wears. Nothing names who: each of its notebook by the chance it comes
/// and by what its presence fills ([`filled`]).
pub(super) fn ahead(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    lies: &dyn Fn(BodyId) -> bool,
) -> i64 {
    let id = body.id();
    let at = At::of(world, rules);
    let held = &mind.presence;
    let tick = world.tick().0;
    let mut scratch = held.scratch.0.borrow_mut();
    if scratch.as_ref().is_none_or(|s| s.0 != tick) {
        // Its notebook with those it still counts on put back, as the
        // night reads it.
        let read = (!held.gone.is_empty()).then(|| {
            let mut with_gone = mind.clone();
            with_gone
                .own
                .retain(|c| held.gone.iter().all(|g| g.who != c.who));
            with_gone.own.extend(held.gone.iter().copied());
            Close::rank(&mut with_gone.own);
            Box::new(with_gone)
        });
        let expected = self::filled(
            world,
            rules,
            (body, read.as_deref().unwrap_or(mind)),
            &|b| {
                if b == id {
                    0
                } else {
                    held.awaited.chance(b, at)
                }
            },
            &|_| true,
        );
        *scratch = Some((tick, expected, read, Vec::new()));
    }
    let Some((_, expected, read, kept)) = scratch.as_mut() else {
        return 0;
    };
    let (expected, read) = (*expected, read.as_deref().unwrap_or(mind));
    let gone = |b: BodyId| held.gone.iter().any(|g| g.who == b);
    let near = |b: BodyId| {
        if b != id && !gone(b) && lies(b) {
            1000
        } else {
            0
        }
    };
    // What those there give, read once a tick for each company: the
    // reading is kept with every one it asked of and the answer it got,
    // and serves again while each of them answers the same (the cost
    // study of lot 5, 29 December 2026: the same night priced again for
    // the same place, or for another where the same ones lie).
    let received = if expected.iter().any(|&e| e > 0) {
        let known = kept
            .iter()
            .find(|(asked, _)| asked.iter().all(|&(b, n)| near(b) == n))
            .map(|k| k.1);
        debug_assert!(
            known.is_none_or(|k| k == self::filled(world, rules, (body, read), &near, &|_| true)),
            "a company's reading kept is the reading made afresh"
        );
        known.unwrap_or_else(|| {
            let asked = std::cell::RefCell::new(Vec::new());
            let fresh = self::filled(
                world,
                rules,
                (body, read),
                &|b| {
                    let n = near(b);
                    let mut asked = asked.borrow_mut();
                    if asked.iter().all(|&(a, _)| a != b) {
                        asked.push((b, n));
                    }
                    n
                },
                &|_| true,
            );
            kept.push((asked.into_inner(), fresh));
            fresh
        })
    } else {
        [0; 4]
    };
    held.levels
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let mut l = *l;
            l.occasion(expected[i], received[i], at)
        })
        .sum()
}

/// What `permille` of a night by `who` is to `body`'s lack: what it
/// expects of its night in each need (each of its notebook near by the
/// chance it comes) and what `who` alone gives of it ([`filled`]), with
/// the share. `None` when it carries no lack or `who` is not of its
/// notebook: nothing to answer.
fn by_one(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    who: BodyId,
) -> Option<([i64; 4], [i64; 4], At)> {
    let id = body.id();
    let at = At::of(world, rules);
    let held = &mind.presence;
    if who == id
        || mind.own.iter().all(|c| c.who != who)
        || held.levels.iter().all(|l| l.read(at.milli, at.day.1) == 0)
    {
        return None;
    }
    let expected = self::filled(
        world,
        rules,
        (body, mind),
        &|b| {
            if b == id {
                0
            } else {
                held.awaited.chance(b, at)
            }
        },
        &|_| true,
    );
    let received = self::filled(
        world,
        rules,
        (body, mind),
        &|b| if b == who { 1000 } else { 0 },
        &|_| true,
    );
    Some((expected, received, at))
}

/// What `permille` of a night by `who` would answer of the lack `body`
/// carries, the needs together, in per mille of a day of need (D79
/// amended, 29 December 2026, « toward whom »): what is received answers
/// the lack carried in the share it gives of what was expected, whoever
/// it comes from ([`Level::answer`]). Nothing names who: one it expects
/// nothing of answers nothing, and one who carries no lack has none
/// answered. A pure read.
pub(super) fn by(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    who: BodyId,
    permille: i64,
) -> i64 {
    let Some((expected, received, at)) = by_one(world, rules, (body, mind), who) else {
        return 0;
    };
    mind.presence
        .levels
        .iter()
        .enumerate()
        .map(|(i, l)| l.answer(expected[i], received[i], at, permille))
        .sum()
}

/// `permille` of a night lived by `who`: the lack `body` carries is
/// answered by it, as [`by`] read it. What was answered.
pub(super) fn lived_by(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &mut Mind),
    who: BodyId,
    permille: i64,
) -> i64 {
    let Some((expected, received, at)) = by_one(world, rules, (body, mind), who) else {
        return 0;
    };
    mind.presence
        .levels
        .iter_mut()
        .enumerate()
        .map(|(i, l)| l.answered(expected[i], received[i], at, permille))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{Held, ahead, night};
    use crate::brain::circle::Close;
    use crate::brain::soi::At;
    use crate::brain::{Mind, worth};
    use crate::content::Content;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{BodyId, Pos, World};

    /// The lot's laws together (D79 amended, 29 December 2026): a mind
    /// used to one of its notebook in its night, that one now living at
    /// another fire. A night with it lacks nothing and a night without it
    /// lacks what was expected; the nights without it are carried, the
    /// lack rising a few nights, peaking and falling back as the
    /// expectation wears, with no peak nor length written; the price of a
    /// night reads it, dearer at home than where it believes that one
    /// sleeps. No spouse is written in this world: the law names nobody.
    #[test]
    fn the_lack_of_one_expected_is_carried_peaks_and_falls_and_the_night_s_price_reads_it() {
        let mut rules = Content::sample();
        rules.needs.company = crate::content::Company::placeholders();
        rules.needs.moving = crate::content::Moving::placeholders();
        let (home, there) = (Pos::new(10, 10), Pos::new(50, 10));
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(64, 64, Terrain::Grass),
        );
        let per_day = w.calendar().ticks_per_day();
        w.tick.0 = per_day / 2;
        let me = w.spawn_body(home);
        let other = w.spawn_body(there);
        assert_eq!(w.body(me).unwrap().spouse(), None);
        let mut mind = Mind::new(home);
        mind.attach = 100;
        mind.own.push(Close {
            who: other,
            weight: 50_000,
            peak: 50_000,
            kin: false,
            child: false,
            born: 0,
            at: Some(there),
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        mind.lay_with(&rules, other, 16_000);
        // Nothing lived of it in its night: nothing expected, no lack.
        let lack = |w: &World, mind: &Mind, with: bool| {
            ahead(w, &rules, (w.body(me).unwrap(), mind), &|_| with)
        };
        assert_eq!(lack(&w, &mind, false), 0, "nothing expected");
        mind.presence = Held::default();
        mind.presence.kit(other, 17_000, At::of(&w, &rules));
        assert_eq!(lack(&w, &mind, true), 0, "with it");
        let first = lack(&w, &mind, false);
        assert!(first > 0, "without it");
        // The night's price reads it: its night at home against its
        // night where it believes that one sleeps.
        let price = |w: &World, mind: &Mind, at: Pos| worth::night_here(w, &rules, (me, mind), at);
        assert!(
            price(&w, &mind, home).apart
                >= price(&w, &mind, there).apart + u64::try_from(first).unwrap(),
            "{:?} {:?}",
            price(&w, &mind, home),
            price(&w, &mind, there)
        );
        // Nights without it: carried, then worn.
        let mut curve = Vec::new();
        for day in 0..64u64 {
            w.tick.0 = day * per_day + per_day / 2;
            curve.push(lack(&w, &mind, false));
            if day == 3 {
                assert_eq!(lack(&w, &mind, true), 0, "one night with it ends it");
            }
            w.tick.0 = (day + 1) * per_day;
            let seen = night(
                &w,
                &rules,
                (w.body(me).unwrap(), &mut mind),
                &|_| false,
                &|_: BodyId| true,
            );
            // The night moves the level as the evening read it, less
            // the fading of the hours between.
            let (read, lived) = (curve[curve.len() - 1], seen.level.iter().sum::<i64>());
            assert!((read - lived).abs() <= read / 10 + 1, "{read} {lived}");
        }
        let peak = (0..64).max_by_key(|&n| curve[n]).unwrap();
        assert!(curve[1] > curve[0], "carried: {curve:?}");
        assert!((2..40).contains(&peak), "it peaks: {peak} {curve:?}");
        assert!(curve[63] * 3 < curve[peak], "it falls back: {curve:?}");
    }

    /// The appreciation's lot 6, « the loss seen » (D79 with a person as
    /// holder): a mind holds a page of sixteen nights with one of its
    /// notebook and is used to it in its night; that one stops coming. Each
    /// night counted on and not received lowers the good held of it, by
    /// the chance it still held: much the first nights, nothing once the
    /// expectation is worn, a few nights' worth in all, with no length
    /// written; its refuge falls faster than its memory alone fades. A
    /// night it did not count on writes nothing, nor a night with it. No
    /// spouse is written in this world.
    #[test]
    fn a_good_counted_on_and_not_received_lowers_the_page_of_the_one_counted_on() {
        use crate::brain::page::Tally;
        let mut rules = Content::sample();
        rules.needs.company = crate::content::Company::placeholders();
        rules.needs.moving = crate::content::Moving::placeholders();
        let (home, there) = (Pos::new(10, 10), Pos::new(50, 10));
        let mut w = World::empty(
            Calendar::new(1, 2400).unwrap(),
            Map::filled(64, 64, Terrain::Grass),
        );
        let per_day = w.calendar().ticks_per_day();
        let me = w.spawn_body(home);
        let other = w.spawn_body(there);
        assert_eq!(w.body(me).unwrap().spouse(), None);
        let mut mind = Mind::new(home);
        mind.attach = 100;
        mind.own.push(Close {
            who: other,
            weight: 50_000,
            peak: 50_000,
            kin: false,
            child: false,
            born: 0,
            at: Some(there),
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        mind.lay_with(&rules, other, 16_000);
        mind.sociable = 50;
        // The share of a surprise, as the content has it.
        rules.needs.surprise_share_permille = 250;
        mind.presence.kit(other, 16_000, At::of(&w, &rules));
        let one_night = mind.full_night(&rules);
        let keep = i64::from(rules.needs.moving.circle_keep_permille);
        let mut tally = Tally::default();
        // A night with it: nothing is lowered.
        w.tick.0 = per_day;
        let seen = night(
            &w,
            &rules,
            (w.body(me).unwrap(), &mut mind),
            &|_| true,
            &|_: BodyId| true,
        );
        mind.night_let_down(&rules, 1, &seen.fed, &mut tally);
        assert_eq!(tally.downs, [0; 5], "it came");
        // A night it did not count on (an absence no longer than those it
        // lived of that one): nothing is lowered.
        let mut usual = seen.fed.clone();
        (usual[0].came, usual[0].counted) = (false, false);
        mind.night_let_down(&rules, 0, &usual, &mut tally);
        assert_eq!(tally.downs, [0; 5], "not counted on");
        // It comes no more.
        let whole = mind.pages.good(other);
        let mut faded = whole;
        let mut downs = Vec::new();
        let mut refuge = Vec::new();
        for day in 2..66u64 {
            w.tick.0 = day * per_day;
            let seen = night(
                &w,
                &rules,
                (w.body(me).unwrap(), &mut mind),
                &|_| false,
                &|_: BodyId| true,
            );
            let before = tally.let_down[2];
            mind.night_let_down(&rules, 0, &seen.fed, &mut tally);
            downs.push(tally.let_down[2] - before);
            mind.pages.dawn(keep, &|_| false);
            faded = faded * keep / 1000;
            refuge.push(mind.refuge(&rules, other));
        }
        assert_eq!(downs[0], one_night, "the first night, whole: {downs:?}");
        assert!(downs[1] < downs[0] && downs[3] < downs[1], "{downs:?}");
        assert!(downs[40..].iter().all(|&d| d * 20 < one_night), "{downs:?}");
        let all: i64 = downs.iter().sum();
        assert!(
            all > 2 * one_night && all < 6 * one_night,
            "a few nights' worth: {all} {one_night}"
        );
        assert!(mind.pages.good(other) < faded, "below the memory's fade");
        assert!(
            refuge[15] < refuge[0] && refuge[63] < refuge[15],
            "{refuge:?}"
        );
        // A page never goes below nothing.
        mind.pages.let_down(
            crate::brain::page::Need::Company,
            other,
            i64::MAX,
            &mut tally,
        );
        assert_eq!(mind.pages.good(other), 0);
    }

    /// « Toward whom » (D79 and D73 amended, 29 December 2026): what the
    /// body's signal of desire awakens is weighed by what the person is
    /// worth to this mind. Two wake a man's desire, neither ever asked:
    /// one of his notebook, six tiles away, and one he holds nothing of,
    /// three tiles away. Carrying no lack, the walk decides: the nearer.
    /// The one of his notebook away from his nights, the lack he carries
    /// is answered by the act's minutes by her, in the share she gives of
    /// what he expects and for the share of a night they are: she is the
    /// one. The act made, the level falls by what was priced. No spouse
    /// is written in this world: the law names nobody.
    #[test]
    fn the_act_s_minutes_by_one_expected_answer_the_lack_carried_and_decide_toward_whom() {
        use crate::brain::desire;
        use crate::content::Sex;
        let mut rules = Content::sample();
        rules.needs = ron::from_str(include_str!("../../../../content/needs.ron")).unwrap();
        let calendar = Calendar::new(1, 2400).unwrap().with_cycle(8, 1).unwrap();
        let mut w = World::empty(calendar, Map::filled(64, 64, Terrain::Grass));
        let per_day = w.calendar().ticks_per_day();
        let year = u64::from(w.calendar().days_per_age_year());
        w.tick.0 = 40 * year * per_day + per_day / 4;
        let (home, hers, near) = (Pos::new(10, 10), Pos::new(16, 10), Pos::new(10, 13));
        let me = w.spawn_body(home);
        let own = w.spawn_body(hers);
        let stranger = w.spawn_body(near);
        w.set_birth(me, 30 * year, Sex::Male);
        w.set_birth(own, 30 * year, Sex::Female);
        w.set_birth(stranger, 30 * year, Sex::Female);
        assert_eq!(w.body(me).unwrap().spouse(), None);
        let mut mind = Mind::new(home);
        mind.attach = 100;
        mind.own.push(Close {
            who: own,
            weight: 50_000,
            peak: 50_000,
            kin: false,
            child: false,
            born: 0,
            at: Some(hers),
            seen: None,
            gone_from: None,
            seen_gone: false,
        });
        mind.lay_with(&rules, own, 16_000);
        // What a walk costs it, as it learns it at a nightfall.
        mind.walk_kilotile =
            crate::brain::walk_permille(&w, &rules, w.body(me).unwrap(), &mind.effort, 1000);
        assert!(mind.walk_kilotile > 0);
        mind.presence = Held::default();
        mind.presence.kit(own, 17_000, At::of(&w, &rules));
        let toward = |w: &World, mind: &Mind| {
            let body = w.body(me).unwrap();
            desire::offer(w, &rules, (me, body, home), mind).and_then(|(_, r)| r.piece.who())
        };
        let by = |w: &World, mind: &Mind, who| {
            super::by(w, &rules, (w.body(me).unwrap(), mind), who, 60)
        };
        // No lack carried: nothing to answer, the walk decides.
        assert_eq!(by(&w, &mind, own), 0);
        assert_eq!(toward(&w, &mind), Some(stranger));
        // Three nights without her.
        for _ in 0..3 {
            w.tick.0 += per_day;
            night(
                &w,
                &rules,
                (w.body(me).unwrap(), &mut mind),
                &|_| false,
                &|_: BodyId| true,
            );
        }
        let carried = ahead(&w, &rules, (w.body(me).unwrap(), &mind), &|_| true);
        assert_eq!(carried, 0, "a night with her would end it");
        let answered = by(&w, &mind, own);
        assert!(answered > 0, "her minutes answer it");
        assert_eq!(by(&w, &mind, stranger), 0, "nothing expected of her");
        assert_eq!(toward(&w, &mind), Some(own));
        // The act made: the level falls by what was priced, and what is
        // left answers less.
        let level = |mind: &Mind| -> i64 {
            let at = At::of(&w, &rules);
            mind.presence
                .levels
                .iter()
                .map(|l| l.read(at.milli, at.day.1))
                .sum()
        };
        let before = level(&mind);
        let fell = super::lived_by(&w, &rules, (w.body(me).unwrap(), &mut mind), own, 60);
        assert_eq!(fell, answered);
        assert_eq!(level(&mind), before - answered);
        assert!(by(&w, &mind, own) < answered);
    }

    /// Two readers, the night's price (D79 amended, 29 December 2026:
    /// [`super::ahead`], read by `worth::night_lack`) and the act's
    /// minutes by a person (the same day, « toward whom »: [`super::by`],
    /// read by `desire`, and moved by the act made); the hour's signal
    /// (D85) stays in shadow. Outside the mechanism and its callers, the
    /// brain names them only where the kit is given, the night and the
    /// hour are read and told, the night's price reads the level ahead, a
    /// set-off home is measured, a word heard at the fire is kept, what is
    /// seen of where its own were believed is read, and a weighing and an
    /// outing are priced for the measure.
    #[test]
    fn only_the_night_s_price_and_the_act_read_the_level() {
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
            "mind.presence",
            "let night = presence::night(world, rules, (body, mind), &with, &alive);",
            "let own = super::presence::ahead(world, rules, (body, mind), with);",
            "let by = |who: BodyId| super::presence::by(world, rules, (body, mind), who, share);",
            "super::presence::lived_by(world, rules, (b, mind), other, share);",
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
