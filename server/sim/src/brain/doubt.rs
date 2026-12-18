//! Doubt and verification (D67; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-causes-2026-12-02.md`,
//! its §6 and second step, approved by the project lead on 2 December
//! 2026, with his correction: "quand on a trop de doutes et que le niveau
//! est trop élevé, on est dans le rejet").
//!
//! - **Trust in a teller** is its reputation (D56, what the body saw of it
//!   and was told of it) plus **its own record** of the teller
//!   ([`Vouch`]): what its own verifications found of what the teller
//!   told. Found as told, the record rises; found false, it falls more
//!   (trust is lost faster than won), by what was left of the tale's news
//!   (a place picked since is nobody's lie). A teller found false is
//!   believed less than a stranger (Koenig and Harris 2005). The trust
//!   makes every credit the body gives the teller's tales
//!   ([`crate::memory::credit`]), so the counts heard (D66), the places
//!   heard (D55) and the calls (D56) all follow it.
//! - **Doubt** of a tale is a hundred less its credit; of its own memory
//!   of a place, how old its last day there is against a season, or half
//!   when its notes are of another season ([`own_doubt`]). Never a
//!   feeling: read at the moment of deciding.
//! - **Three outcomes** (the project lead, 2 December 2026): when the truth
//!   of the tale decides (one would go if the place is as told, not if it
//!   is not), the body goes to see first when what it expects to lose by
//!   deciding blind costs more than going to see (the walk there and back
//!   and the day: [`check_cost`]). Blind, it takes the cheaper error:
//!   staying on a true tale loses what the place would give, believed at
//!   its trust; going on a false one loses what the move costs, at its
//!   doubt; each over the days the decision holds, and a body in lack
//!   loses more ([`goes_to_see`]: the value of information). Otherwise it
//!   decides on what it believes: a low doubt accepts (it goes), a high
//!   one refuses without going.
//! - **Verifying**: a day gathering at the place ([`Checking`]), then, at
//!   the next fire, its own notes decide: the tale is found as told when
//!   the place, as it saw it, is worth the move; what they found moves its
//!   record of the teller.
//! - **No written threshold** (amended 3 December 2026, N9; the project
//!   lead: « On retire les seuils écrits et on fait une estimation. »):
//!   the reach was half a day's light, a check was held three journées, a
//!   tale was confirmed at half the gain told. Now the walk weighs in the
//!   cost and only a day too short for it bars the way; a check is
//!   dropped at the fire after its journée if it saw nothing; found as
//!   told is what the decision needs.
//!
//! Lightness: a record is eight bytes a teller (sixteen tellers at most), a
//! check twenty-four; nothing runs by tick.

use super::{
    Brains, Content, Mind, News, PlaceKey, Pos, Said, Store, Walk, Weighed, activity_index,
    call_move, far, grove_side, lived_best, own_gain_since, place_centre, place_of, place_side,
    weigh_in_rounds,
};
use crate::BodyId;
use crate::World;
use std::collections::BTreeMap;

/// What a body's own verifications found of one teller at one activity
/// (D67; the study: "par activité, comme aujourd'hui": a place of food
/// told is the explorer's, a home called the "live" one): points, -100 to
/// 100, fading toward nothing a point a journée (the content's
/// `doubt.fade_per_day`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Vouch {
    who: BodyId,
    activity: u8,
    points: i16,
    day: u32,
}

impl Vouch {
    /// Its points on `today`, faded toward nothing.
    fn now(self, fade: u32, today: u32) -> i16 {
        let faded = i64::from(today.saturating_sub(self.day)) * i64::from(fade);
        let p = i64::from(self.points);
        let left = if p > 0 {
            (p - faded).max(0)
        } else {
            (p + faded).min(0)
        };
        i16::try_from(left).unwrap_or(0)
    }
}

/// A move called it goes to see before deciding (D67): the place, the gain
/// told, who told it (itself for its own memory), the journée it goes, and
/// the place it gathers at there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Checking {
    pub(super) to: Pos,
    pub(super) gain: i64,
    /// What the teller told of the place (food per mouth).
    pub(super) told: super::Told,
    pub(super) caller: BodyId,
    pub(super) day: u32,
    pub(super) spot: PlaceKey,
}

/// How a body took a tale it weighed at a decision (D67), a measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Doubted {
    /// No doubt in the content.
    #[default]
    Off,
    /// It knows the place itself, or called it: no tale to doubt.
    Own,
    /// The tale's truth does not decide: it would go even if false, or
    /// not even if true.
    Moot,
    /// Decided on what it believes: the place believed worth it (its
    /// company and family may still keep it).
    Accepted,
    /// Goes to see before deciding.
    Verify,
    /// Decided on what it believes: the place, believed so little, not
    /// worth it; refused without going.
    Refused,
}

/// What a verification looked at (D67), a measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Checked {
    /// A place heard of, looked at in passing (D55's first look).
    Passing,
    /// A place called at the fire, gone to see before deciding.
    Call,
    /// Its own memory of a place, gone to see before calling a move.
    Own,
    /// A home trial lived after following a call (D56).
    Trial,
}

impl Mind {
    /// Its own record of `who` at `activity` on `today` (D67; `None`: a
    /// tale of no activity, a deed or a way, read in the mean of its
    /// records of `who`): 0 without the content's `doubt`, or for one it
    /// never checked.
    pub(super) fn vouched(
        &self,
        rules: &Content,
        who: BodyId,
        activity: Option<u8>,
        today: u32,
    ) -> i16 {
        vouched_in(&self.vouched, rules, (who, activity), today)
    }

    /// Its trust in `who` for a tale of `activity` (D67), -100 to 100: the
    /// reputation it holds of it ([`Mind::standing_of`]) and its own
    /// record of it ([`Mind::vouched`]). 0: a stranger.
    pub(super) fn trust_in(
        &self,
        memory: &Store,
        rules: &Content,
        (who, activity): (BodyId, Option<u8>),
        today: u32,
    ) -> i16 {
        let standing = self.standing_of(memory, &rules.needs.reputation, who, today);
        (i16::from(standing) + self.vouched(rules, who, activity, today)).clamp(-100, 100)
    }

    /// What one of its verifications found of `who` (D67): `delta` points
    /// to its record of it, kept for `doubt.tellers` tellers at most (the
    /// record nearest nothing forgotten first). Its record before and
    /// after; `None` without the content's `doubt` or with nothing to add.
    pub(super) fn vouch(
        &mut self,
        rules: &Content,
        (who, activity): (BodyId, u8),
        delta: i16,
        today: u32,
    ) -> Option<(i16, i16)> {
        let doubt = rules.needs.doubt.as_ref()?;
        if delta == 0 {
            return None;
        }
        let before = self.vouched(rules, who, Some(activity), today);
        let after = before.saturating_add(delta).clamp(-100, 100);
        self.vouched
            .retain(|v| (v.who, v.activity) != (who, activity));
        self.vouched.push(Vouch {
            who,
            activity,
            points: after,
            day: today,
        });
        let most = usize::try_from(doubt.tellers).unwrap_or(usize::MAX);
        if self.vouched.len() > most {
            let fade = doubt.fade_per_day;
            self.vouched.sort_by_key(|v| {
                (
                    std::cmp::Reverse(v.now(fade, today).unsigned_abs()),
                    v.who,
                    v.activity,
                )
            });
            self.vouched.truncate(most);
        }
        Some((before, after))
    }

    /// A place it knows in the grove of `to` (D67), not beyond an obstacle
    /// its map keeps from its home (lot 2 of the mental map), the nearest
    /// `to`: where it would go to see it. `told`: only one it holds a
    /// record of, that it can tell.
    pub(super) fn spot_at(
        &self,
        world: &World,
        rules: &Content,
        to: Pos,
        told: bool,
    ) -> Option<PlaceKey> {
        let (side, grove) = (place_side(rules), grove_side(rules));
        let cell = place_of(to, grove);
        self.places
            .iter()
            .filter(|(key, p)| {
                (!told || p.access.is_some())
                    && place_of(place_centre(**key, side), grove) == cell
                    && !self.barred_from_home(world, rules, place_centre(**key, side))
            })
            .min_by_key(|(key, _)| (far(place_centre(**key, side), to), **key))
            .map(|(key, _)| *key)
    }
}

/// Each record among `vouched` on `today`, faded: (who, activity,
/// points); none without the content's `doubt` (trust, lot 0: a
/// measure).
pub(super) fn records(vouched: &[Vouch], rules: &Content, today: u32) -> Vec<(BodyId, u8, i16)> {
    let Some(doubt) = rules.needs.doubt.as_ref() else {
        return Vec::new();
    };
    let mut out: Vec<(BodyId, u8, i16)> = vouched
        .iter()
        .map(|v| (v.who, v.activity, v.now(doubt.fade_per_day, today)))
        .collect();
    out.sort_unstable();
    out
}

/// A record of `who` at `activity` among `vouched` on `today`
/// ([`Mind::vouched`]).
pub(super) fn vouched_in(
    vouched: &[Vouch],
    rules: &Content,
    (who, activity): (BodyId, Option<u8>),
    today: u32,
) -> i16 {
    let Some(doubt) = rules.needs.doubt.as_ref() else {
        return 0;
    };
    let fade = doubt.fade_per_day;
    let mut of = vouched
        .iter()
        .filter(|v| v.who == who && activity.is_none_or(|a| v.activity == a))
        .map(|v| i64::from(v.now(fade, today)));
    let (sum, n) = of.by_ref().fold((0, 0), |(sum, n), p| (sum + p, n + 1));
    i16::try_from(sum.checked_div(n).unwrap_or(0)).unwrap_or(0)
}

/// Whether a body goes to see before deciding (D67, amended 3 December
/// 2026, N9: an estimate, no written threshold): when what it expects to
/// lose by deciding blind costs more than `check`, going there and back;
/// never with no way to see it (`None`). Deciding blind, it takes the
/// cheaper of two errors: staying when the tale is true misses what the
/// place would give a day more (`missed`, believed at a hundred less the
/// `doubt`); going when it is false wastes the move there and the walk
/// back once it finds it so (`wasted` a day, at the `doubt`); each over the
/// `days` the decision holds (the stake's horizon), and either costs a
/// body in lack its `urgency` besides (a wrong turn weighs more on one
/// already short). The value of information (Howard 1966).
#[must_use]
pub(super) fn goes_to_see(
    doubt: u8,
    (missed, wasted): (i64, i64),
    (days, urgency): (i64, i64),
    check: Option<i64>,
) -> bool {
    let Some(check) = check else {
        return false;
    };
    let doubt = i64::from(doubt.min(100));
    let missed = missed
        .max(0)
        .saturating_mul(days)
        .saturating_add(urgency.max(0));
    let wasted = wasted
        .max(0)
        .saturating_mul(days)
        .saturating_add(urgency.max(0));
    let least = (missed.saturating_mul(100 - doubt)).min(wasted.saturating_mul(doubt)) / 100;
    least > check
}

/// The three outcomes of a tale weighed (D67): `if_true` and `if_false`,
/// what the place is worth a day if it is as told or no better than home;
/// above `margin` it is worth going. The truth not deciding:
/// [`Doubted::Moot`]; else to see ([`goes_to_see`]: over `days`, with
/// the body's `urgency`; going on a false tale costs the move there and
/// back, twice what `if_false` loses), or decided on what it believes:
/// `believed` worth it, accepted; not, refused.
#[must_use]
pub(super) fn doubted(
    (if_true, if_false, margin): (i64, i64, i64),
    (doubt, days, urgency, check): (u8, i64, i64, Option<i64>),
    believed: bool,
) -> Doubted {
    if if_true <= margin || if_false > margin {
        Doubted::Moot
    } else if goes_to_see(
        doubt,
        (if_true - margin, if_false.saturating_mul(-2)),
        (days, urgency),
        check,
    ) {
        Doubted::Verify
    } else if believed {
        Doubted::Accepted
    } else {
        Doubted::Refused
    }
}

/// What going to see a place `tiles` away costs a body (D67), in per mille
/// of a day of need: the walk there and back ([`Walk::round_trip`]) and
/// its day, a day of gathering there instead of here (what a day is worth
/// to it; the study's table, §6.4); `None` when its day's walk does not
/// hold the walk there and back, leaving no light there to see it: out of
/// its body's reach in a day (no age written: a small child's legs and
/// day do not carry it). Amended 3 December 2026 (N9): the reach was half
/// its day's light, a number written; now the walk weighs in the cost, and
/// only a day too short for it bars the way.
#[must_use]
pub(super) fn check_cost(walk: Walk, tiles: u64) -> Option<i64> {
    if walk.day_tiles == 0 || tiles.saturating_mul(2) >= walk.day_tiles {
        return None;
    }
    i64::try_from(walk.round_trip(tiles).saturating_add(walk.day_worth)).ok()
}

/// How far around a place called a body gone to see it looks (D67), in
/// groves: what it gathers there, about the place, is what it saw of it.
const AROUND_GROVES: i32 = 2;

/// Where, around `to`, `mind` lived a part of a day on `since` or after
/// (D67): the middle of its note of that day nearest `to`, within
/// [`AROUND_GROVES`] groves of it.
fn seen_around(rules: &Content, mind: &Mind, to: Pos, since: u32) -> Option<Pos> {
    let (side, grove) = (place_side(rules), grove_side(rules));
    let reach = i64::from(grove * AROUND_GROVES).pow(2);
    mind.lived
        .iter()
        .filter(|l| l.last >= since && l.lived() > 0)
        .map(|l| place_centre(l.place, if l.grove { grove } else { side }))
        .filter(|&at| far(at, to) <= reach)
        .min_by_key(|&at| (far(at, to), at.x, at.y))
}

/// Its doubt of its own memory of the place of `at` (D67, the study's
/// §6.10), 0 to 100, read in its notes of the place and of the grove `at`
/// stands in (a day gathering in the grove renews what it knows of the
/// place): how old its last day there is, a season fully doubted (a
/// memory fades, the place changes: Ebbinghaus; Schacter 1999), and at
/// least half when none of those notes is of this season. Simplified: a
/// straight line over a season. `sides`: the place's and the grove's.
#[must_use]
pub(super) fn own_doubt(
    mind: &Mind,
    at: Pos,
    sides: (i32, i32),
    today: u32,
    season_days: u32,
) -> u8 {
    let (place, grove) = (place_of(at, sides.0), place_of(at, sides.1));
    let notes = || {
        mind.lived.iter().filter(move |l| {
            l.lived() > 0
                && if l.grove {
                    l.place == grove
                } else {
                    l.place == place
                }
        })
    };
    let old = notes().map(|l| l.last).max().map_or(100, |last| {
        (u64::from(today.saturating_sub(last)) * 100 / u64::from(season_days.max(1))).min(100)
    });
    let other = if notes().any(|l| l.season == mind.season) {
        0
    } else {
        50
    };
    u8::try_from(old.max(other)).unwrap_or(100)
}

/// Whose home stands within a campement's reach of `to` (D64's 30 m): those
/// already living there, for the company a verifier weighs.
const LIVES_THERE_TILES: i64 = 30;

impl Brains {
    /// Those who chose to go and see a move called before deciding (D67):
    /// each goes tomorrow to a place it knows there, or to the one the
    /// teller gathered at (`spot`, held by `holder`), heard tonight; a day
    /// gathering there ([`Mind::to_see`]), and it holds the call until the
    /// fire after ([`Brains::checks_due`]). One with no place to go to sees
    /// nothing and holds nothing.
    pub(super) fn go_to_check(
        &mut self,
        (world, rules): (&World, &Content),
        (camp, day): (Pos, u32),
        (teller, holder): (&dyn Fn(BodyId) -> BodyId, BodyId),
        (to, (gain, told), spot): (Pos, (i64, super::Told), Option<PlaceKey>),
        weighed: &[Weighed],
    ) {
        let today = day.saturating_add(1);
        let record = spot.and_then(|s| {
            self.minds
                .get(&holder)?
                .places
                .get(&s)?
                .access
                .map(|a| a.record)
        });
        for w in weighed.iter().filter(|w| w.doubted == Doubted::Verify) {
            let caller = teller(w.body);
            let Some(mind) = self.minds.get_mut(&w.body) else {
                continue;
            };
            let mut at = mind.spot_at(world, rules, to, false);
            if at.is_none()
                && let (Some(s), Some(record)) = (spot, record)
            {
                mind.hear(
                    &rules.needs.fire,
                    &self.food,
                    (camp, day),
                    (w.trust.max(1), record, caller),
                    &mut self.memory,
                    rules,
                );
                at = (mind.places.contains_key(&s)
                    && !mind.barred_from_home(world, rules, place_centre(s, place_side(rules))))
                .then_some(s);
            }
            let Some(at) = at else {
                continue;
            };
            mind.to_see = Some((today, at, caller));
            mind.checking = Some(Checking {
                to,
                gain,
                told,
                caller,
                day: today,
                spot: at,
            });
        }
    }

    /// The checks that are due at this fire (D67): each present back from
    /// its day at a place it went to see. Its own memory checked: it
    /// weighs its move again on its notes now ([`call_move`]), and may
    /// call it at this fire. A call checked: its own day there against the
    /// gain told moves its record of the caller: found as told when what
    /// it saw there makes the move worth it to it (amended 3 December
    /// 2026, N9: before, at half the gain told, a number written), then it
    /// weighs the move on its own notes, with the caller if it is here;
    /// those who go, go now (as a call kept for a spouse, D56). A check
    /// whose journée passed without its seeing the place is dropped at the
    /// fire after (N9: before, held three journées). The news.
    #[allow(clippy::too_many_lines, reason = "one fire's checks, in order")]
    pub(super) fn checks_due(
        &mut self,
        world: &World,
        rules: &Content,
        (seed, today, camp, now): (u64, u32, Pos, u64),
        (present, speakers): (&[BodyId], &[(std::cmp::Reverse<u8>, BodyId)]),
        (said, moves_to, followed): (
            &mut Said,
            &mut BTreeMap<BodyId, Pos>,
            &mut BTreeMap<BodyId, BodyId>,
        ),
    ) -> Vec<News> {
        let mut news = Vec::new();
        let Some(doubt) = rules.needs.doubt.as_ref() else {
            return news;
        };
        let grove = grove_side(rules);
        for &(_, id) in speakers {
            let Some(c) = self.minds.get(&id).and_then(|m| m.checking) else {
                continue;
            };
            if c.day >= today {
                continue;
            }
            let mind = self.minds.get_mut(&id).expect("its mind");
            mind.checking = None;
            if c.caller == id {
                // Its own memory: weighed again on its notes now, unless it
                // has called or spoken already tonight.
                let day = u64::from(today.saturating_sub(1));
                let best = lived_best(world, rules, (&self.memory, seed), (id, mind));
                let called = if said.contains_key(&id) || mind.calling.is_some() {
                    Vec::new()
                } else {
                    call_move(world, rules, (&self.memory, seed), (id, day, now), mind)
                };
                let to = mind.calling.map(|k| k.to);
                news.push(News::Verified {
                    body: id,
                    from: id,
                    kind: Checked::Own,
                    told: c.gain,
                    found: best.map(|b| b.gain),
                    confirmed: to.is_some_and(|to| place_of(to, grove) == place_of(c.to, grove)),
                    trust: (0, 0),
                    to: c.to,
                    at: now,
                });
                news.extend(called);
                continue;
            }
            // Its own day there: any part of a day, at the place called or
            // around it (it looks about, it gathers where the food is), its
            // notes of that day nearest the place called.
            let own = seen_around(rules, mind, c.to, c.day)
                .and_then(|at| own_gain_since(rules, mind, at, (1, c.day)));
            let Some(found) = own else {
                news.push(News::Verified {
                    body: id,
                    from: c.caller,
                    kind: Checked::Call,
                    told: c.gain,
                    found: None,
                    confirmed: false,
                    trust: (0, 0),
                    to: c.to,
                    at: now,
                });
                continue;
            };
            // Found as told when the place, as it saw it, is worth the
            // move to it: what the tale was about.
            let worth = super::place::frame(world, rules, (&self.memory, seed), (id, mind), c.to)
                .worth(found);
            let confirmed = worth > 0;
            let delta = if confirmed {
                i16::try_from(doubt.confirmed_points).unwrap_or(0)
            } else {
                -i16::try_from(doubt.refuted_points).unwrap_or(0)
            };
            let trust = mind
                .vouch(rules, (c.caller, activity_index("live")), delta, today)
                .unwrap_or((0, 0));
            news.push(News::Verified {
                body: id,
                from: c.caller,
                kind: Checked::Call,
                told: c.gain,
                found: Some(found),
                confirmed,
                trust,
                to: c.to,
                at: now,
            });
            if said.contains_key(&id) {
                continue;
            }
            // It weighs the move on its own notes now, with the caller if
            // the caller is here and has not spoken: those living there
            // already count as gone.
            let mut listeners = vec![id];
            if c.caller != id
                && present.contains(&c.caller)
                && self.ears.hears(id, c.caller)
                && !said.contains_key(&c.caller)
            {
                listeners.push(c.caller);
            }
            let there = |b: BodyId| {
                self.minds
                    .get(&b)
                    .is_some_and(|m| far(m.ways.home, c.to) <= LIVES_THERE_TILES.pow(2))
                    && !present.contains(&b)
            };
            let teller = |m: BodyId| if m == id { c.caller } else { m };
            let weighed = weigh_in_rounds(
                world,
                rules,
                (&self.memory, seed, today),
                &self.minds,
                (&teller, c.told, c.to, None),
                (present, &listeners, 0),
                (&there, &|_| 0),
                &|_| None,
            );
            let mut first: Option<BodyId> = None;
            for &w in &weighed {
                let m = w.body;
                if w.joined {
                    followed.insert(m, teller(m));
                    if let Some(lead) = first {
                        said.insert(m, (super::Act::Joined, None, Some(lead), 0));
                    } else {
                        said.insert(m, (super::Act::Moves, None, Some(m), 0));
                        moves_to.insert(m, c.to);
                        first = Some(m);
                    }
                }
            }
            news.push(News::MoveCalled {
                caller: id,
                camp,
                to: c.to,
                gain: c.gain,
                home_fare: None,
                weighed,
                unheard: Vec::new(),
                from: Some(c.caller),
                alone: false,
                own: None,
                at: now,
            });
        }
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gone_to_see_it_saw_the_ground_around_the_place_on_its_day_there() {
        // D67: a verifier gathers where the food is, about the place
        // called; its notes of that day within two groves count, the
        // nearest first; older notes, or farther, do not (in the series of
        // 3 December 2026, 8 checks of 11 found nothing at the very place).
        let mut rules = Content::sample();
        rules.needs.doubt = Some(crate::content::Doubt::placeholders());
        let (side, grove) = (place_side(&rules), grove_side(&rules));
        let mut mind = Mind::new(Pos::new(5, 5));
        let to = Pos::new(1000, 1000);
        let note = |at: Pos, grove_note: bool, last: u32| super::super::Lived {
            place: place_of(at, if grove_note { grove } else { side }),
            grove: grove_note,
            days: 300,
            last,
            ..super::super::Lived::default()
        };
        mind.lived
            .push(note(Pos::new(1000 + grove, 1000), true, 12));
        mind.lived
            .push(note(Pos::new(1000 + 3 * grove, 1000), false, 12));
        mind.lived.push(note(to, false, 9));
        let seen = seen_around(&rules, &mind, to, 12).expect("seen around");
        assert!(far(seen, to) <= i64::from(2 * grove).pow(2), "{seen:?}");
        assert_eq!(seen_around(&rules, &mind, to, 13), None, "nothing since");
        mind.lived.remove(0);
        assert_eq!(seen_around(&rules, &mind, to, 12), None, "too far, too old");
    }

    #[test]
    fn a_record_fades_toward_nothing_from_either_side() {
        let v = |points| Vouch {
            who: BodyId(3),
            activity: 0,
            points,
            day: 10,
        };
        assert_eq!(v(20).now(1, 10), 20);
        assert_eq!(v(20).now(1, 15), 15);
        assert_eq!(v(20).now(1, 40), 0, "never past nothing");
        assert_eq!(v(-20).now(1, 15), -15);
        assert_eq!(v(-20).now(1, 40), 0);
    }

    #[test]
    fn a_record_is_kept_by_activity_and_a_tale_of_none_reads_their_mean() {
        let mut rules = Content::sample();
        rules.needs.doubt = Some(crate::content::Doubt::placeholders());
        let mut mind = Mind::new(Pos::new(5, 5));
        let who = BodyId(4);
        let live = activity_index("live");
        mind.vouch(&rules, (who, 0), 40, 3);
        mind.vouch(&rules, (who, live), -20, 3);
        assert_eq!(mind.vouched(&rules, who, Some(0), 3), 40);
        assert_eq!(mind.vouched(&rules, who, Some(live), 3), -20);
        assert_eq!(mind.vouched(&rules, who, Some(1), 3), 0, "never checked");
        assert_eq!(mind.vouched(&rules, who, None, 3), 10, "the mean");
    }

    #[test]
    fn it_goes_to_see_only_when_the_cheaper_blind_error_costs_more_than_the_walk() {
        // True, the place gives 200 a day more than home; false, going
        // there and back wastes 40 a day; the decision holds 50 days; the walk there and
        // back costs 1,000. Blind, staying misses 10,000 at its belief,
        // going wastes 2,000 at its doubt.
        let (values, walk) = ((200, 40), Some(1_000));
        let (days, calm) = ((50, 0), (50, 0));
        assert!(
            !goes_to_see(0, values, days, walk),
            "no doubt: nothing to see"
        );
        assert!(
            !goes_to_see(30, values, days, walk),
            "2,000 x 30 %: 600 < 1,000"
        );
        assert!(
            goes_to_see(60, values, calm, walk),
            "min(4,000, 1,200) > 1,000"
        );
        assert!(
            goes_to_see(80, values, calm, walk),
            "min(2,000, 1,600) > 1,000"
        );
        assert!(
            !goes_to_see(95, values, calm, walk),
            "the belief too small to look: 500 < 1,000"
        );
        assert!(!goes_to_see(60, values, calm, None), "out of reach");
        // A body in lack: a wrong turn costs it 1,500 more either way.
        assert!(goes_to_see(30, values, (50, 1_500), walk), "3,500 x 30 %");
        // A short horizon: little to lose.
        assert!(!goes_to_see(60, values, (5, 0), walk));
    }

    #[test]
    fn its_reach_is_its_days_walk_there_and_back_no_written_half() {
        let walk = Walk {
            day_tiles: 1_000,
            day_worth: 1_000,
            kilotile: 0,
            ..Walk::default()
        };
        // A third of its day's walk each way: once a written half day of
        // light barred it; now it costs more and is weighed.
        let near = check_cost(walk, 100).unwrap();
        let far = check_cost(walk, 330).unwrap();
        assert!(far > near, "{far} > {near}");
        assert_eq!(check_cost(walk, 500), None, "no light left there");
    }

    #[test]
    fn the_truth_not_deciding_the_tale_is_moot() {
        let check = (40, 50, 0, Some(1_000));
        assert_eq!(doubted((5, -100, 10), check, false), Doubted::Moot);
        assert_eq!(doubted((300, 20, 10), check, true), Doubted::Moot);
        assert_eq!(doubted((300, -100, 10), check, true), Doubted::Verify);
    }
}
