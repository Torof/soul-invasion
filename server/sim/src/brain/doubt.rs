//! Doubt and verification (D67; the study
//! `content/ai-reserve/review/vivarium/lot-5/etude-causes-2026-12-02.md`,
//! its §6 and second step, approved by the project lead on 2 December
//! 2026, with his correction: "quand on a trop de doutes et que le niveau
//! est trop élevé, on est dans le rejet").
//!
//! - **Trust in a teller** is what its trust book holds of the teller's
//!   word ([`super::book`]; amended 20 December 2026, lot 3a: before, a
//!   reputation, D56, plus its own record of the teller by activity):
//!   what its own verifications found of what the teller told, among
//!   everything it lived with it. Found as told, it rises; found false, it
//!   falls more (a wrong counts double), by what was left of the tale's
//!   news (a place picked since is nobody's lie). A teller found false is
//!   believed less than a stranger (Koenig and Harris 2005). The trust
//!   makes every credit the body gives the teller's tales
//!   ([`crate::memory::credit`]), so the counts heard (D66), the places
//!   heard (D55) and the calls (D56) all follow it.
//! - **Doubt** of a tale is a hundred less its credit; of its own memory
//!   of a place, the chance its notes do not hold, by their journées there
//!   and their age (decision lot 3c, [`super::belief`]; before, its last
//!   day's age in a straight line over a season, half for notes of another
//!   season). Never a feeling: read at the moment of deciding.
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
//!   the place, as it saw it, is worth the move; what they found goes into
//!   its book, a day lived on the teller's word.
//! - **No written threshold** (amended 3 December 2026, N9; the project
//!   lead: « On retire les seuils écrits et on fait une estimation. »):
//!   the reach was half a day's light, a check was held three journées, a
//!   tale was confirmed at half the gain told. Now the walk weighs in the
//!   cost and only a day too short for it bars the way; a check is
//!   dropped at the fire after its journée if it saw nothing; found as
//!   told is what the decision needs.
//!
//! Lightness: a check twenty-four bytes; nothing runs by tick.

use super::{
    Brains, Content, Mind, News, PlaceKey, Pos, Proposal, Said, Walk, Weighed, far, grove_side,
    own_gain_since, place_centre, place_of, place_side, weigh_in_rounds,
};
use crate::BodyId;
use crate::World;
use std::collections::BTreeMap;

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
    /// A home lived after following a call (D56; decision lot 4: before,
    /// a home trial judged).
    Lived,
}

impl Mind {
    /// Its trust in `who` on `today` (D67, amended 20 December 2026, lot
    /// 3a): what its book holds of `who`'s word ([`super::book`]), -100 to
    /// 100; 0: a stranger.
    pub(super) fn trust(&self, rules: &Content, who: BodyId, today: u32) -> i16 {
        self.book
            .trust(&rules.needs.trust, (who, self.figure == Some(who)), today)
    }

    /// Its credit in `who`'s word on `today`, 1 to 100: the word's law
    /// (lot 3b, [`crate::memory::credit`]): what its book holds of `who`,
    /// read beside the kit's « not sure » when it pays the thought of
    /// checking ([`super::willpower::checks`]), else the kit's credit
    /// for anyone. `id` is its own: its own look, 100.
    pub(super) fn credit(&self, rules: &Content, (id, who): (BodyId, BodyId), today: u32) -> u8 {
        self.credit_checked(rules, (id, who), today).0
    }

    /// [`Mind::credit`], and whether it checked.
    pub(super) fn credit_checked(
        &self,
        rules: &Content,
        (id, who): (BodyId, BodyId),
        today: u32,
    ) -> (u8, bool) {
        credit_in(
            rules,
            (&self.book, self.figure, self.will),
            (id, who),
            today,
        )
    }

    /// The weight it gives a stranger's word against an equally sure
    /// opinion of its own, in per mille (lot 3b): its reserve's dial, a
    /// child leaning toward the word by its age in thousandths of a year
    /// (`age_milli`).
    pub(super) fn word_weight(&self, rules: &Content, age_milli: u64) -> u32 {
        let t = &rules.needs.temperament;
        let z = self.dials.map_or(0, |d| d.word.z());
        let grown = u64::from(t.word_child_years) * 1000;
        let lean = if age_milli < grown {
            i64::from(t.word_child_milli) * i64::try_from(grown - age_milli).unwrap_or(0)
                / i64::try_from(grown).unwrap_or(1).max(1)
        } else {
            0
        };
        super::dials::weight_permille(t.word_median_percent, t.word_spread_milli, z + lean)
    }

    /// What a word told at `credit` is worth beside its own, in per mille
    /// of a lived one (the word's law, [`crate::memory::word_share`]).
    pub(super) fn word_share(&self, rules: &Content, credit: u8, age_milli: u64) -> u32 {
        crate::memory::word_share(
            credit,
            self.word_weight(rules, age_milli),
            rules.needs.trust.stranger_percent,
        )
    }

    /// One lived event of `who`'s word (lot 3a): found as told (`right`)
    /// or false, weighing `percent` of a unit ([`Trust::event`]), into its
    /// book. Its trust before and after; `None` with no book.
    ///
    /// [`Trust::event`]: crate::content::Trust::event
    pub(super) fn learn_of(
        &mut self,
        rules: &Content,
        who: BodyId,
        (right, percent): (bool, u64),
        today: u32,
    ) -> Option<(i16, i16)> {
        let trust = &rules.needs.trust;
        let figure = self.figure == Some(who);
        let event = trust.event(right, percent);
        let learnt = self.book.learn(trust, (who, figure), event, today);
        // Its reserve toward the word moves by what it lived (lot 3b).
        if learnt.is_some()
            && let Some(d) = self.dials.as_mut()
        {
            d.word_lived(rules, event);
        }
        learnt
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

/// [`Mind::credit_checked`] of a mind's book, attachment figure and will,
/// borrowed apart (lot 3b).
pub(super) fn credit_in(
    rules: &Content,
    (book, figure, will): (&super::book::Book, Option<BodyId>, u8),
    (id, who): (BodyId, BodyId),
    today: u32,
) -> (u8, bool) {
    if id == who {
        return (100, true);
    }
    let t = &rules.needs.trust;
    let (right, wrong) = book.held(t, (who, figure == Some(who)), today);
    let prior = u64::from(t.prior_units) * 100;
    let checks = super::willpower::checks(t, will, (right + wrong, prior));
    (
        crate::memory::credit((right, wrong), prior, t.stranger_percent, checks),
        checks,
    )
}

/// Whether a body goes to see before deciding (D67, amended 3 December
/// 2026, N9: an estimate, no written threshold): when what it expects to
/// lose by deciding blind costs more than `check`, going there and back;
/// never with no way to see it (`None`). Deciding blind, it takes the
/// cheaper of two errors: staying when the tale is true misses what the
/// place would give (`missed`, believed at a hundred less the `doubt`);
/// going when it is false wastes the move there and the walk back once it
/// finds it so (`wasted`, at the `doubt`); each over the `horizon` the
/// knowing serves, in thousandths of this decision ([`knowing_horizon`]:
/// this choice and the ones to come, decision lot 5; before, this choice
/// alone), and either costs a body in lack its `urgency` besides (a wrong
/// turn weighs more on one already short). The value of information
/// (Howard 1966), on the whole belief.
#[must_use]
pub(super) fn goes_to_see(
    doubt: u8,
    (missed, wasted): (i64, i64),
    (horizon, urgency): (i64, i64),
    check: Option<i64>,
) -> bool {
    let Some(check) = check else {
        return false;
    };
    let doubt = i64::from(doubt.min(100));
    let missed = (missed.max(0).saturating_mul(horizon) / 1000).saturating_add(urgency.max(0));
    let wasted = (wasted.max(0).saturating_mul(horizon) / 1000).saturating_add(urgency.max(0));
    let least = (missed.saturating_mul(100 - doubt)).min(wasted.saturating_mul(doubt)) / 100;
    least > check
}

/// The three outcomes of a tale weighed (D67): `if_true` and `if_false`,
/// what the place is worth if it is as told or no better than home;
/// above `margin` it is worth going. The truth not deciding:
/// [`Doubted::Moot`]; else to see ([`goes_to_see`]: over the `horizon`
/// the knowing serves, with the body's `urgency`; going on a false tale costs the move there and
/// back, twice what `if_false` loses), or decided on what it believes:
/// `believed` worth it, accepted; not, refused.
#[must_use]
pub(super) fn doubted(
    (if_true, if_false, margin): (i64, i64, i64),
    (doubt, horizon, urgency, check): (u8, i64, i64, Option<i64>),
    believed: bool,
) -> Doubted {
    if if_true <= margin || if_false > margin {
        Doubted::Moot
    } else if goes_to_see(
        doubt,
        (if_true - margin, if_false.saturating_mul(-2)),
        (horizon, urgency),
        check,
    ) {
        Doubted::Verify
    } else if believed {
        Doubted::Accepted
    } else {
        Doubted::Refused
    }
}

/// What knowing a place's truth serves `mind`, in thousandths of the
/// choice at hand (decision lot 5, curiosity: « ce que savoir vaudra aux
/// saisons qui viennent »): this choice whole, and each choice to come,
/// one each usual stay it expects (`stay` journées), while the knowing
/// stays true (its memory ages as its notes do, half at a season,
/// [`super::belief::aged`]) and counted at its patience (`half_days`,
/// [`Mind::half_days`]): `1 + Σ S/(S + kU) · H/(H + kU)`. A long patience
/// and long-kept knowing make going to see worth more; nothing written
/// for a kind of person (Wilson et al. 2014; Gopnik 2020). Not bounded by
/// the life it has left (a simplification, named).
#[must_use]
pub(super) fn knowing_horizon(stay: u64, season: u32, half_days: u64) -> i64 {
    let (s, h, u) = (u64::from(season.max(1)), half_days, stay.max(1));
    let mut sum = 1000_u64;
    for k in 1..=256_u64 {
        let t = k * u;
        let kept = s * 1000 / (s + t);
        let term = if h == 0 { kept } else { kept * h / (h + t) };
        if term == 0 {
            break;
        }
        sum += term;
    }
    i64::try_from(sum).unwrap_or(i64::MAX)
}

impl Mind {
    /// [`knowing_horizon`] for this mind on `today`: its usual stay and
    /// its patience.
    pub(super) fn knowing(&self, rules: &Content, (today, season): (u32, u32)) -> i64 {
        knowing_horizon(
            self.stay.expected(today, season),
            season,
            self.half_days(rules, season),
        )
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
    /// its day at a place it went to see. Its own memory checked is
    /// weighed at its nightfall ([`super::call_move`], decision lot 5: before,
    /// here, at the fire after, and dropped when that fire did not close
    /// it). A call checked: its own day there against the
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
        if rules.needs.doubt.is_none() {
            return news;
        }
        for &(_, id) in speakers {
            let Some(c) = self.minds.get(&id).and_then(|m| m.checking) else {
                continue;
            };
            // Its own memory checked: weighed at its next nightfall on what
            // it saw (decision lot 5, [`super::call_move`]): nothing holds it here.
            if c.day >= today || c.caller == id {
                continue;
            }
            let mind = self.minds.get_mut(&id).expect("its mind");
            mind.checking = None;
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
            // One day lived on its word (lot 3a): a unit.
            let trust = mind
                .learn_of(rules, c.caller, (confirmed, 100), today)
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
            let mut reads = Vec::new();
            let weighed = weigh_in_rounds(
                world,
                rules,
                (&self.memory, seed, today),
                &self.minds,
                &[Proposal {
                    teller: &teller,
                    told: c.told,
                    to: c.to,
                    spot: None,
                    present,
                    listeners: &listeners,
                    there: &there,
                }],
                &|_| None,
                self.trace_moves.then_some(&mut reads),
            )
            .pop()
            .unwrap_or_default();
            news.extend(reads.into_iter().map(|r| News::MoveRead(Box::new(r))));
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
    fn one_law_of_the_word_reads_the_book_checked_at_a_thoughts_price_and_weighs_it_by_the_reserve()
    {
        // Lot 3b (20 December 2026): the credit is the book's reading
        // when one pays the thought of checking, the kit's for anyone
        // when not; a word told is worth the credit weighed by one's
        // reserve beside one's own; a child leans toward the word; the
        // reserve moves by what one lives of words.
        let mut rules = Content::sample();
        rules.needs.trust = crate::content::Trust::placeholders();
        rules.needs.temperament = crate::content::Temperament::placeholders();
        let (me, teller, liar, stranger) = (BodyId(1), BodyId(7), BodyId(9), BodyId(11));
        let mut thinker = Mind::new(Pos::new(0, 0));
        thinker.dials = Some(super::super::dials::Dials::born(&rules, 3, me, 20));
        thinker.will = 20;
        let flat = thinker.word_weight(&rules, 30_000);
        thinker.learn_of(&rules, teller, (true, 400), 3);
        thinker.learn_of(&rules, liar, (false, 100), 3);
        let kit = 56;
        assert_eq!(thinker.credit(&rules, (me, stranger), 3), kit, "a stranger");
        assert_eq!(thinker.credit(&rules, (me, me), 3), 100, "its own look");
        let trusted = thinker.credit(&rules, (me, teller), 3);
        assert!(trusted > 80, "{trusted}: its book, checked");
        assert!(thinker.credit(&rules, (me, liar), 3) < kit, "found false");
        // The same book in a mind for which a thought costs dear.
        let mut follower = thinker.clone();
        follower.will = 3;
        assert_eq!(follower.credit(&rules, (me, teller), 3), kit, "not checked");
        assert_eq!(follower.credit(&rules, (me, liar), 3), kit);
        // The reserve: four units as told and one false (double) moved it
        // toward the word.
        let weight = thinker.word_weight(&rules, 30_000);
        assert!(weight > flat, "{weight} against {flat}");
        assert!(thinker.word_weight(&rules, 2_000) > weight, "a child leans");
        // A count told, from the trusted and from the liar.
        let share = |c| thinker.word_share(&rules, c, 30_000);
        assert_eq!(
            share(kit),
            weight,
            "a stranger's word: its reserve's weight"
        );
        let mut told = super::super::causes::Tally::default();
        told.lived[0] = 4;
        let from_teller = super::super::fears::heard(&told, share(trusted));
        let from_liar =
            super::super::fears::heard(&told, share(thinker.credit(&rules, (me, liar), 3)));
        assert!(from_teller.heard[0] > from_liar.heard[0]);
        assert!(from_teller.heard[0] <= 400, "never above its own");
    }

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
    fn it_goes_to_see_only_when_the_cheaper_blind_error_costs_more_than_the_walk() {
        // True, the place gives 200 a day more than home; false, going
        // there and back wastes 40 a day; the decision holds 50 days; the walk there and
        // back costs 1,000. Blind, staying misses 10,000 at its belief,
        // going wastes 2,000 at its doubt.
        let (values, walk) = ((200, 40), Some(1_000));
        // Over fifty times this choice (the horizon, in thousandths).
        let (days, calm) = ((50_000, 0), (50_000, 0));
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
        assert!(
            goes_to_see(30, values, (50_000, 1_500), walk),
            "3,500 x 30 %"
        );
        // A short horizon: little to lose.
        assert!(!goes_to_see(60, values, (5_000, 0), walk));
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
    fn knowing_serves_the_choices_to_come_while_it_holds() {
        // Decision lot 5: this choice whole, then each stay to come, the
        // knowing aged as notes are and counted at the patience. A
        // season's stay, a season's patience: 1 + Σ 1/(1+k)², about 1.64.
        let season = knowing_horizon(16, 16, 16);
        assert!((1_600..=1_660).contains(&season), "{season}");
        // More patient, it serves more; shorter stays, more choices.
        assert!(knowing_horizon(16, 16, 64) > season);
        assert!(knowing_horizon(4, 16, 16) > season);
        // No patience at all: still bounded by the knowing's age.
        assert!(knowing_horizon(16, 16, 0) > knowing_horizon(16, 16, 16));
    }

    #[test]
    fn the_truth_not_deciding_the_tale_is_moot() {
        let check = (40, 50_000, 0, Some(1_000));
        assert_eq!(doubted((5, -100, 10), check, false), Doubted::Moot);
        assert_eq!(doubted((300, 20, 10), check, true), Doubted::Moot);
        assert_eq!(doubted((300, -100, 10), check, true), Doubted::Verify);
    }
}
