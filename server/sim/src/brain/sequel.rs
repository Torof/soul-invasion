//! What follows what (D76, 25 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-moment-lointain-2026-12-25.md`,
//! its lot 1, in shadow; the project lead: « Il ne prévoit pas, il ne
//! stocke pas… Ça, c'est pas normal… Donc, il faut le régler », and « un
//! système où tout nouvel ajout n'a pas besoin d'être ajouté, mais sera
//! naturellement dans ce système »).
//!
//! **The memory** ([`Sequel`]): « after this came that, at such a delay,
//! so many times; and so many times nothing came ». It is the memory of
//! the absent's return (`absences`: gone, back after so many nights, by
//! doubling lengths) made the form of everything a mind notes
//! ([`super::noted`]). How long a thing lasts needs no memory of its own:
//! it is the sequel from its beginning to its end.
//!
//! **Law 1, learnt by looking back.** When a change that touches its body
//! or its ties is noted ([`Noted::touch`], the note's own property), the
//! mind looks back at everything it noted since that same change last
//! came, and counts for each « followed by this, at that delay ». A sign
//! noted again while what followed it has not come since counts
//! « nothing ». No window, no number of ours: a sign belongs to the first
//! thing that follows it, once. The count sorts the signs that announce
//! from those that do not.
//!
//! **Law 3, recalled by the sign.** The moment a sign is noted, the
//! sequels kept under it come back, each as a far moment ([`Moment`]): the
//! thing, its delay, its chance from its counts against the prior that
//! every belief of the brain has (`moving.known_days`). Nothing recalls
//! at a date; no sign, no recall.
//!
//! **In shadow.** The far moments held and what an hour of gathering food
//! that keeps would be worth for them (law 5: the need relieved then,
//! times the chance of the sequel, the food believed to keep until then,
//! faded by the person's own patience as a stay's journées are,
//! `place::discounted`) are computed at the journée's close and counted
//! ([`Run`]). **No weighing, no list, no act reads any of it**: the world
//! is the same with or without this module.
//!
//! **Not yet** (named): a sequel is not told at the fire (law 2: the lot
//! that makes the weighing read the far moment); a moment that came far
//! worse or far sooner than held corrects nothing (law 7's second half,
//! same lot); no founder remembers any (the kit: that lot too). A tie's
//! sequel is counted by kind of note, not by person: two close ones away
//! at once blur its delay (the absences' own counts stay exact).
//!
//! Lightness: a note walks the kinds it noted (a few dozen) and its
//! sequels (`sequel.kept` at most); nothing by tick.

use super::absences::{BUCKETS, bucket};
use super::noted::{Need, Noted, Touch};
use super::{Brains, Mind, season_days, today_u32};
use crate::content::Content;
use crate::{Body, BodyId, World};

/// The journées of the delays of bucket `b`: 1, 2, 3 to 4, 5 to 8… the
/// last, open, read to twice its start.
fn span(b: usize) -> (u32, u32) {
    if b == 0 {
        return (1, 1);
    }
    let shift = u32::try_from(b).unwrap_or(31);
    ((1 << (shift - 1)) + 1, 1 << shift)
}

/// After `sign` came `thing`: the times by their delay, and the times the
/// sign came again with nothing since.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sequel {
    /// What was noted first.
    pub sign: Noted,
    /// What came after.
    pub thing: Noted,
    /// The times it came, by the delay in journées (doubling lengths).
    pub after: [u16; BUCKETS],
    /// The times the sign was noted again, the thing not come since.
    pub nothing: u16,
}

impl Sequel {
    /// The times the thing came.
    #[must_use]
    pub fn came(&self) -> u32 {
        self.after.iter().map(|&n| u32::from(n)).sum()
    }

    /// The chance, per mille, that the thing follows the sign: the times
    /// it came beside the times nothing came and the prior's `prior`
    /// journées (`belief::held`'s form).
    #[must_use]
    pub fn chance(&self, prior: u32) -> u32 {
        let came = self.came();
        let all = came + u32::from(self.nothing) + prior;
        (came * 1000).checked_div(all).unwrap_or(0)
    }

    /// The delay it came at most often, the shortest of equals.
    fn usual(&self) -> usize {
        let most = self.after.iter().copied().max().unwrap_or(0);
        self.after.iter().position(|&n| n == most).unwrap_or(0)
    }
}

/// A far moment held: a thing a sign recalled, where and how sure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// The sign that recalled it.
    pub sign: Noted,
    /// The thing expected.
    pub thing: Noted,
    /// The journée the sign was noted.
    pub since: u32,
    /// The latest delay it ever came at, in journées.
    pub latest: u32,
    /// The middle of the delay it came at most often.
    pub usual: u32,
    /// Its chance, per mille.
    pub chance: u32,
}

impl Moment {
    /// The journées left to its usual delay on `day`.
    fn left(&self, day: u32) -> u32 {
        (self.since + self.usual).saturating_sub(day)
    }
}

/// The caps and the prior a note is counted with.
#[derive(Debug, Clone, Copy)]
pub struct Caps {
    /// The sequels kept.
    pub kept: usize,
    /// The far moments held.
    pub held: usize,
    /// The prior's journées.
    pub prior: u32,
}

impl Caps {
    /// The content's, when it has the section.
    pub(super) fn of(rules: &Content) -> Option<Caps> {
        let s = rules.needs.sequel.as_ref()?;
        Some(Caps {
            kept: usize::try_from(s.kept).unwrap_or(usize::MAX),
            held: usize::try_from(s.held).unwrap_or(usize::MAX),
            prior: rules.needs.moving.known_days,
        })
    }
}

/// What the notes did (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counted {
    /// Notes taken, by (source's name, number, begins).
    pub notes: Vec<((&'static str, u16, bool), u32)>,
    /// Times a sequel counted the thing come.
    pub came: u32,
    /// Times a sequel counted nothing.
    pub nothing: u32,
    /// Those, by the journées since the sign's note before (doubling
    /// lengths): a sign noted again within a few journées is a belief
    /// that flickers.
    pub nothing_by_gap: [u32; BUCKETS],
    /// A note noted again, by the journées since its note before.
    pub again_by_gap: [u32; BUCKETS],
    /// Sequels that found no room, or left for a surer one.
    pub left: u32,
    /// Far moments recalled, by (the thing's source's name, number,
    /// begins).
    pub recalls: Vec<((&'static str, u16, bool), u32)>,
    /// Far moments let go because their thing came.
    pub moments_came: u32,
    /// Far moments let go past the latest delay their thing ever came at.
    pub moments_passed: u32,
}

fn bump(list: &mut Vec<((&'static str, u16, bool), u32)>, n: Noted) {
    let key = (n.source.name(), n.what, n.begins);
    match list.binary_search_by_key(&key, |e| e.0) {
        Ok(i) => list[i].1 += 1,
        Err(i) => list.insert(i, (key, 1)),
    }
}

/// What a mind remembers of what follows what.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sequels {
    /// Noted where the journée is not at hand: taken at the turn's end.
    pub(super) pending: Vec<Noted>,
    /// The last journée it noted each thing, in the notes' order.
    last: Vec<(Noted, u32)>,
    /// Its sequels.
    kept: Vec<Sequel>,
    /// The far moments it holds.
    held: Vec<Moment>,
    /// The far moments it was ever recalled (a measure).
    recalled: u32,
}

impl Sequels {
    /// Its sequels.
    #[must_use]
    pub fn kept(&self) -> &[Sequel] {
        &self.kept
    }

    /// The far moments it holds.
    #[must_use]
    pub fn held(&self) -> &[Moment] {
        &self.held
    }

    fn last_of(&self, n: Noted) -> Option<u32> {
        self.last
            .binary_search_by_key(&n, |e| e.0)
            .ok()
            .map(|i| self.last[i].1)
    }

    /// How many journées `thing` lasts, as it lived it: the middle of the
    /// delay its end most often came at after its beginning.
    fn lasts(&self, thing: Noted) -> Option<u32> {
        let end = thing.other_end();
        self.kept
            .iter()
            .find(|s| s.sign == thing && s.thing == end)
            .map(|s| {
                let (lo, hi) = span(s.usual());
                u32::midpoint(lo, hi)
            })
    }

    /// The one door: it noted `n` on `day`. What followed nothing is
    /// counted, what `n` follows is learnt if it touches its body or its
    /// ties, and what follows `n` is recalled.
    pub(super) fn note(&mut self, n: Noted, day: u32, caps: Caps, counted: &mut Counted) {
        let before = self.last_of(n);
        bump(&mut counted.notes, n);
        if let Some(b) = before {
            counted.again_by_gap[bucket(day.saturating_sub(b))] += 1;
        }
        // Noted again, what followed it not come since: nothing.
        if let Some(b) = before {
            for i in 0..self.kept.len() {
                if self.kept[i].sign != n {
                    continue;
                }
                let came = self.last_of(self.kept[i].thing).is_some_and(|t| t >= b);
                if !came {
                    self.kept[i].nothing = self.kept[i].nothing.saturating_add(1);
                    counted.nothing += 1;
                    counted.nothing_by_gap[bucket(day.saturating_sub(b))] += 1;
                }
            }
        }
        // The thing a moment held was of came: the moment is lived.
        let held = self.held.len();
        self.held.retain(|m| m.thing != n);
        counted.moments_came += u32::try_from(held - self.held.len()).unwrap_or(0);
        // It touches its body or its ties: it looks back at what it
        // noted since this last came.
        if n.touch != Touch::Outside {
            for i in 0..self.last.len() {
                let (sign, at) = self.last[i];
                if sign == n || before.is_some_and(|b| at <= b) {
                    continue;
                }
                let b = bucket(day.saturating_sub(at));
                self.count(sign, n, b, caps, counted);
            }
        }
        // What follows it comes back to mind.
        for i in 0..self.kept.len() {
            let s = self.kept[i];
            if s.sign != n || s.came() == 0 {
                continue;
            }
            let latest = s.after.iter().rposition(|&c| c > 0).unwrap_or(0);
            let (lo, hi) = span(s.usual());
            self.recall(
                Moment {
                    sign: n,
                    thing: s.thing,
                    since: day,
                    latest: span(latest).1,
                    usual: u32::midpoint(lo, hi),
                    chance: s.chance(caps.prior),
                },
                caps,
            );
            self.recalled += 1;
            bump(&mut counted.recalls, s.thing);
        }
        match self.last.binary_search_by_key(&n, |e| e.0) {
            Ok(i) => self.last[i].1 = day,
            Err(i) => self.last.insert(i, (n, day)),
        }
    }

    /// `thing` came after `sign` at the delay of bucket `b`. With no room
    /// left the least sure leaves; of equals, the one of the longest
    /// delay (what is close in time binds best).
    fn count(&mut self, sign: Noted, thing: Noted, b: usize, caps: Caps, counted: &mut Counted) {
        counted.came += 1;
        if let Some(s) = self
            .kept
            .iter_mut()
            .find(|s| s.sign == sign && s.thing == thing)
        {
            s.after[b] = s.after[b].saturating_add(1);
            return;
        }
        let mut new = Sequel {
            sign,
            thing,
            after: [0; BUCKETS],
            nothing: 0,
        };
        new.after[b] = 1;
        if self.kept.len() < caps.kept {
            self.kept.push(new);
            return;
        }
        counted.left += 1;
        let rank = |s: &Sequel| (std::cmp::Reverse(s.chance(caps.prior)), s.usual());
        let worst = (0..self.kept.len()).max_by_key(|&i| (rank(&self.kept[i]), i));
        if let Some(i) = worst
            && rank(&self.kept[i]) > rank(&new)
        {
            self.kept[i] = new;
        }
    }

    /// A far moment comes to mind: one a thing, its own sign's latest or
    /// the surer of two signs'; then the surest are held, of equals the
    /// nearest.
    fn recall(&mut self, m: Moment, caps: Caps) {
        if let Some(h) = self.held.iter_mut().find(|h| h.thing == m.thing) {
            if h.sign == m.sign || m.chance >= h.chance {
                *h = m;
            }
        } else {
            self.held.push(m);
        }
        self.held
            .sort_by_key(|h| (std::cmp::Reverse(h.chance), h.since + h.usual));
        self.held.truncate(caps.held);
    }

    /// The moments whose thing did not come by the latest delay it ever
    /// came at are let go.
    fn settle(&mut self, day: u32, counted: &mut Counted) {
        let held = self.held.len();
        self.held.retain(|m| day <= m.since + m.latest);
        counted.moments_passed += u32::try_from(held - self.held.len()).unwrap_or(0);
    }

    /// The notes waiting are taken, on `day`.
    pub(super) fn take(&mut self, day: u32, caps: Option<Caps>, counted: &mut Counted) {
        let pending = std::mem::take(&mut self.pending);
        let Some(caps) = caps else {
            return;
        };
        for n in pending {
            self.note(n, day, caps, counted);
        }
    }
}

/// What an hour of gathering food that keeps would be worth to one adult
/// at a journée's close, by law 5, beside what it costs (a measure, in
/// shadow), in per mille of a day of its need.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hour {
    /// The kilojoules it believes an hour of the best food that keeps
    /// long enough, bearing now, gives (0: none it knows).
    pub kj: u64,
    /// What that hour is worth at its far moment of hunger (0: it holds
    /// none).
    pub worth: u64,
    /// What the hour costs: its hands' effort at the fatigue it feels,
    /// and what gathering burns above rest.
    pub cost: u64,
    /// The moment's chance, per mille.
    pub chance: u32,
    /// The journées left to it.
    pub left: u32,
    /// The journées it believes it lasts.
    pub lasts: u32,
}

/// A journée's close, counted (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayRow {
    /// The journée.
    pub day: u32,
    /// The minds that closed it (infants apart).
    pub minds: u32,
    /// The far moments they held.
    pub moments: u32,
    /// The minds holding one at least.
    pub holding: u32,
    /// The adults' hours, one each.
    pub hours: Vec<Hour>,
}

/// What the run counted of the sequels (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Run {
    /// What the notes did.
    pub counted: Counted,
    /// Each journée's close.
    pub days: Vec<DayRow>,
}

/// The age, in years, from which the measure counts an adult's hour.
const ADULT_YEARS: u64 = 16;

/// The marks of its day that changed since the day before are noted:
/// `marks` in the order of [`super::noted::DAY_MARKS`].
pub(super) fn day_marks(mind: &mut Mind, source: super::noted::Source, marks: [(bool, bool); 4]) {
    for (i, (before, now)) in marks.into_iter().enumerate() {
        if before != now {
            mind.sequels
                .pending
                .push(Noted::of(source, u16::try_from(i).unwrap_or(0), now));
        }
    }
}

/// `mind`'s journée closed: its moments past are let go, and what it
/// holds is counted in `run`. Read by nothing.
pub(super) fn close(world: &World, rules: &Content, body: &Body, mind: &mut Mind, run: &mut Run) {
    let day = today_u32(world);
    mind.sequels.settle(day, &mut run.counted);
    if run.days.last().is_none_or(|r| r.day != day) {
        run.days.push(DayRow {
            day,
            ..DayRow::default()
        });
    }
    let hour =
        (world.age_milli(body) >= ADULT_YEARS * 1000).then(|| hour(world, rules, body, mind, day));
    let row = run.days.last_mut().expect("pushed");
    row.minds += 1;
    let held = u32::try_from(mind.sequels.held.len()).unwrap_or(0);
    row.moments += held;
    row.holding += u32::from(held > 0);
    row.hours.extend(hour);
}

/// [`Hour`] for `mind` on `day`.
fn hour(world: &World, rules: &Content, body: &Body, mind: &Mind, day: u32) -> Hour {
    let need = mind.stores.need_kj().max(1);
    let c = body.condition();
    let worth = &rules.needs.worth;
    let felt = u64::from(worth.felt(c.fatigue.points(), c.deep_points(&rules.needs)));
    let cost = u64::from(worth.tired_permille_per_hour) * felt / 100
        + mind.effort_j.1 / 1000 * 1000 / need;
    // The food that keeps `days` journées, bearing now as it believes:
    // the most an hour gives.
    let best = |days: u32| {
        mind.seasons
            .kinds
            .iter()
            .filter_map(|k| k.1)
            .filter_map(|b| {
                let food = super::store::crop_food(rules, b.crop)?;
                let keeps = mind.stores.keep(food)?.days;
                (keeps >= days)
                    .then(|| mind.stores.yield_kj(b.crop))
                    .flatten()
            })
            .max()
            .unwrap_or(0)
    };
    let half = mind.half_days(rules, season_days(world));
    let mut out = Hour {
        kj: best(0),
        cost,
        ..Hour::default()
    };
    for m in &mind.sequels.held {
        if m.thing.touch != Touch::Gauge(Need::Hunger) || !m.thing.begins {
            continue;
        }
        let left = m.left(day);
        let lasts = mind.sequels.lasts(m.thing).unwrap_or(1);
        let kj = best(left).min(need * u64::from(lasts));
        let fade = |v: u64| {
            if half == 0 {
                v
            } else {
                v * half / (half + u64::from(left))
            }
        };
        let worth = fade(kj * 1000 / need * u64::from(m.chance) / 1000);
        if worth >= out.worth {
            out = Hour {
                kj: best(left),
                worth,
                cost,
                chance: m.chance,
                left,
                lasts,
            };
        }
    }
    out
}

/// One mind's sequels at a moment (a measure).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    /// Who.
    pub body: BodyId,
    /// Its age, in years.
    pub years: u32,
    /// Its sequels.
    pub kept: Vec<Sequel>,
    /// The far moments it holds.
    pub held: Vec<Moment>,
    /// The far moments it was ever recalled.
    pub recalled: u32,
    /// The kinds of note it ever noted.
    pub noted: u32,
}

/// The sequels of the living at a moment and what the run counted of
/// them (a measure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SequelsMeasure {
    /// Each living mind.
    pub heads: Vec<Head>,
    /// What the run counted.
    pub run: Run,
    /// Kinds first seen bearing: no change of a belief, so no sign.
    pub first_sights: u32,
}

impl Brains {
    /// The sequels of the living and what the run counted (the
    /// vivarium's measure).
    #[must_use]
    pub fn sequels_measure(&self, world: &World) -> SequelsMeasure {
        let heads = self
            .minds
            .iter()
            .filter_map(|(&id, mind)| {
                let body = world.body(id)?;
                Some(Head {
                    body: id,
                    years: u32::try_from(world.age_milli(body) / 1000).unwrap_or(u32::MAX),
                    kept: mind.sequels.kept.clone(),
                    held: mind.sequels.held.clone(),
                    recalled: mind.sequels.recalled,
                    noted: u32::try_from(mind.sequels.last.len()).unwrap_or(u32::MAX),
                })
            })
            .collect();
        SequelsMeasure {
            heads,
            run: self.sequel_run.clone(),
            first_sights: self.sequel_first_sights,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::noted::Source;
    use super::*;

    const CAPS: Caps = Caps {
        kept: 16,
        held: 3,
        prior: 4,
    };

    /// One of each kind of note that exists, beginning and ending.
    fn every_note() -> Vec<Noted> {
        Source::ALL
            .iter()
            .flat_map(|&s| [Noted::of(s, 0, true), Noted::of(s, 0, false)])
            .collect()
    }

    /// The same life for any sign and thing: the sign on journées 33 and
    /// 97, the thing on 57 and 121, then the sign twice more with nothing.
    fn lived(sign: Noted, thing: Noted) -> (Sequels, Counted) {
        let (mut s, mut c) = (Sequels::default(), Counted::default());
        for (n, day) in [
            (sign, 33),
            (thing, 57),
            (sign, 97),
            (thing, 121),
            (sign, 161),
            (sign, 225),
        ] {
            s.note(n, day, CAPS, &mut c);
        }
        (s, c)
    }

    #[test]
    fn every_kind_of_note_is_learnt_and_recalled_alike_and_only_what_touches_looks_back() {
        let notes = every_note();
        assert_eq!(notes.len(), Source::ALL.len() * 2);
        for &sign in &notes {
            for &thing in &notes {
                if sign == thing {
                    continue;
                }
                let (s, c) = lived(sign, thing);
                let forward = s.kept.iter().find(|q| q.sign == sign && q.thing == thing);
                if thing.touch == Touch::Outside {
                    assert!(forward.is_none(), "{thing:?} touches nothing: no look back");
                    continue;
                }
                let q = forward.unwrap_or_else(|| panic!("{sign:?} then {thing:?}"));
                let mut after = [0; BUCKETS];
                after[bucket(24)] = 2;
                assert_eq!((q.after, q.nothing), (after, 1), "{sign:?} then {thing:?}");
                assert_eq!(q.chance(CAPS.prior), 2 * 1000 / 7);
                // Recalled at each note of the sign once learnt: 97, 161, 225.
                let recalls: u32 = c
                    .recalls
                    .iter()
                    .filter(|r| r.0 == (thing.source.name(), thing.what, thing.begins))
                    .map(|r| r.1)
                    .sum();
                assert_eq!(recalls, 3, "{sign:?} then {thing:?}");
                let m = s.held.iter().find(|m| m.thing == thing).expect("held");
                assert_eq!((m.since, m.usual, m.latest), (225, 24, 32));
            }
        }
    }

    #[test]
    fn the_law_names_no_kind_of_note() {
        let text = include_str!("sequel.rs");
        let law = text.split("#[cfg(test)]").next().expect("the law");
        for s in Source::ALL {
            let name = format!("Source::{s:?}");
            assert!(!law.contains(&name), "the law names {name}");
        }
        for (mark, _) in super::super::noted::DAY_MARKS {
            assert!(
                !law.contains(&format!("\"{mark}\"")),
                "the law names {mark}"
            );
        }
    }

    #[test]
    fn a_thing_lasts_what_its_end_came_after_its_beginning() {
        let (mut s, mut c) = (Sequels::default(), Counted::default());
        let begins = Noted::of(Source::Lean, 0, true);
        s.note(begins, 57, CAPS, &mut c);
        s.note(begins.other_end(), 67, CAPS, &mut c);
        assert_eq!(s.lasts(begins), Some(12), "9 to 16 journées");
    }

    #[test]
    fn with_no_room_the_least_sure_leaves_and_of_equals_the_longest_delay() {
        let caps = Caps { kept: 2, ..CAPS };
        let (mut s, mut c) = (Sequels::default(), Counted::default());
        let thing = Noted::of(Source::Lean, 0, true);
        for (kind, day) in [(1, 10), (2, 40), (3, 50)] {
            s.note(Noted::of(Source::Crop, kind, true), day, caps, &mut c);
        }
        s.note(thing, 57, caps, &mut c);
        let signs: Vec<u16> = s.kept.iter().map(|q| q.sign.what).collect();
        assert_eq!(signs, [3, 2], "the sign 47 journées before found no room");
        assert_eq!(c.left, 1);
    }

    #[test]
    fn a_moment_goes_when_its_thing_comes_or_its_latest_delay_passes() {
        let sign = Noted::of(Source::Crop, 1, true);
        let thing = Noted::of(Source::Lean, 0, true);
        let (mut s, mut c) = lived(sign, thing);
        assert_eq!(s.held.len(), 1);
        s.settle(225 + 32, &mut c);
        assert_eq!(s.held.len(), 1);
        s.settle(225 + 33, &mut c);
        assert_eq!(s.held.len(), 0);
        assert_eq!(c.moments_passed, 1);
        // Recalled at 97, lived at 121; recalled again at 161, held when
        // the sign came again at 225 (one a thing).
        assert_eq!(c.moments_came, 1);
    }
}
