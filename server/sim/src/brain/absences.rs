//! Lost long, assumed dead (7 December 2026; the project lead: « perdu
//! pendant longtemps et assumé mort », and of the two versions, « la
//! version apprise… plus juste »). Before, a death was known only by
//! seeing the body or being told it (D49, D56), and a couple parted after
//! twelve dawns apart, a written count; one lost far away was never
//! mourned and stayed in its kin's minds for ever.
//!
//! - **What a mind learns**: of the absences of its close ones it lived
//!   (it sat at a dawn's fire without them), how long each was out when
//!   it came back (seen, sat with, found or told alive), by doubling
//!   lengths ([`bucket`]: lengths are felt on a scale of ratios, Weber),
//!   and how many died while away (seen, found or told dead). Nine
//!   counts, kept for life; a death it only assumed teaches nothing.
//! - **What it reads**: a dead one never comes back, so it is still out
//!   at any length. Of those it knew out as long as this one is now
//!   (its length's bucket and longer), did more come back than die while
//!   away? Fewer came back: it believes the close one dead ([`hopes`]),
//!   Bayes' rule read on counts, nothing written. Read each dawn at the
//!   fire, on a close one missed whose absence was noticed once (it was
//!   searched, or nobody went): one worries and looks first, then
//!   despairs. A mind that never lived nor heard of a death while away
//!   hopes.
//! - **What it does then**: it mourns it, the cause unknown (a news: no
//!   belief is strengthened, nothing of how is known); a spouse is free
//!   again ([`Brains::take_unlinked`], `World::unlink`); it misses and
//!   searches it no more, believes it dead in its ties, and frees its
//!   record, keeping only who and since when ([`ASSUMED_KEPT`] at most),
//!   to know it back.
//! - **Back alive**: seen at a fire, it is alive again; the mind counts a
//!   return as long as it was out. A spouse whose link was undone by it
//!   finds itself unlinked too: it may wed again, the other may have.
//! - **Told at the fire**: the facts only, never the belief. Who lived
//!   the end of an absence tells it at its next fire, the longest since it
//!   last told: « came back after n nights », « found dead after n
//!   nights »; the others count it, save the absent's own close ones, who
//!   lived it.
//! - **The founders** of the content's age remember the absences of the
//!   world before (`search.starting`), each count drawn for each; the
//!   young learn by living and hearing.
//!
//! Lightness: nine counts, a tale and four names a mind; read at the
//! dawn's fire, on the few close ones missed.

use std::collections::BTreeSet;

use super::noted::{Noted, Source};
use super::{Brains, Mind, News, SearchStep, Tie, today_u32};
use crate::content::Content;
use crate::r#gen::scatter::{self, purpose};
use crate::{BodyId, World};

/// The lengths a mind tells apart: 1, 2, 3 to 4, 5 to 8, 9 to 16, 17 to
/// 32, 33 to 64, 65 nights and more.
pub(super) const BUCKETS: usize = 8;

/// The close ones a mind keeps believing dead by its own reading, to know
/// them back; one more lets the oldest go.
const ASSUMED_KEPT: usize = 4;

/// The bucket of an absence of `nights`: doubling lengths.
pub(super) fn bucket(nights: u32) -> usize {
    if nights <= 1 {
        return 0;
    }
    let bits = u32::BITS - (nights - 1).leading_zeros();
    usize::try_from(bits).unwrap_or(BUCKETS).min(BUCKETS - 1)
}

/// A close one a mind believes dead by its own reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Assumed {
    who: BodyId,
    /// The day it last saw it.
    since: u32,
    /// The mind was its spouse, and undid its link.
    widowed: bool,
}

/// An absence ended, to tell at the next fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tale {
    who: BodyId,
    nights: u32,
    dead: bool,
}

/// What a mind learnt of absences (7 December 2026).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Absences {
    /// The close ones come back, by the length they were out.
    back: [u16; BUCKETS],
    /// The close ones dead while away.
    dead: u16,
    /// Those it believes dead by its own reading.
    assumed: Vec<Assumed>,
    /// The longest absence ended since it last told one.
    tale: Option<Tale>,
    /// What it lived of absences since the last turn, for what follows
    /// what (D76, [`super::sequel`]): a close one missed, back, dead.
    pub(super) noted: Vec<Noted>,
}

impl Absences {
    /// Whether one out `nights` nights still comes back, as it learnt:
    /// of those it knew out that long, no fewer came back than died
    /// while away. Never lived nor heard a death while away: it hopes.
    pub(super) fn hopes(&self, nights: u32) -> bool {
        let back: u32 = self.back[bucket(nights)..]
            .iter()
            .map(|&n| u32::from(n))
            .sum();
        back >= u32::from(self.dead)
    }

    /// A close one is missed, its absence beginning (D76).
    pub(super) fn missed(&mut self) {
        self.noted.push(Noted::of(Source::Close, 0, true));
    }

    /// Whether it believes `who` dead by its own reading.
    pub(super) fn assumes(&self, who: BodyId) -> bool {
        self.assumed.iter().any(|a| a.who == who)
    }

    /// It lived `who` come back after `nights` nights out.
    pub(super) fn back_after(&mut self, who: BodyId, nights: u32) {
        self.noted.push(Noted::of(Source::Close, 0, false));
        self.heard(false, nights);
        self.keep_tale(Tale {
            who,
            nights,
            dead: false,
        });
    }

    /// It learnt `who` died while away, `nights` nights after it last saw
    /// it.
    fn dead_after(&mut self, who: BodyId, nights: u32) {
        self.noted.push(Noted::of(Source::Dead, 0, true));
        self.heard(true, nights);
        self.keep_tale(Tale {
            who,
            nights,
            dead: true,
        });
    }

    /// Counted, lived or heard.
    fn heard(&mut self, dead: bool, nights: u32) {
        let count = if dead {
            &mut self.dead
        } else {
            &mut self.back[bucket(nights)]
        };
        *count = count.saturating_add(1);
    }

    fn keep_tale(&mut self, tale: Tale) {
        if self.tale.is_none_or(|t| tale.nights >= t.nights) {
            self.tale = Some(tale);
        }
    }
}

/// `mind` learnt the death of `dead` today (seen, found or told): its
/// record is freed; died while away (an absence it lived, or one it
/// believed dead already), it counts it.
pub(super) fn close_one_dead(mind: &mut Mind, dead: BodyId, day: u32) {
    if let Some(seen) = mind.kin.remove(&dead)
        && let Some(nights) = seen.out_nights(day)
    {
        mind.absences.dead_after(dead, nights);
    }
    if let Some(i) = mind.absences.assumed.iter().position(|a| a.who == dead) {
        let a = mind.absences.assumed.remove(i);
        mind.absences
            .dead_after(dead, day.saturating_sub(a.since).max(1));
    }
}

/// Whether `a`, with `mind`, lived `b`'s absence itself: it holds a
/// record of it as a close one (its refuge, its parent, its child: lot
/// 9, step 4, 30 December 2026; before, `a`'s spouse in the world), or
/// knows it its parent or its child (the father is a belief, 29
/// December 2026: before, read in the world's register). **Stays of the
/// world's label**: the dead read as they were, whose spouse `a` was;
/// a head keeps nothing of a dead refuge once its record is freed and
/// its notebook has dropped it, so the tale of its own dead would be
/// told to it and counted twice (leaves with the label, step 6).
fn close(world: &World, (a, mind): (BodyId, Option<&Mind>), b: BodyId) -> bool {
    mind.is_some_and(|m| m.kin.contains_key(&b) || m.knows_lineage(b))
        || world
            .body(b)
            .filter(|y| y.condition().vitality.points() == 0)
            .or_else(|| world.fallen(b))
            .is_some_and(|y| y.spouse() == Some(a))
}

/// A close one `p` now believes dead: who, its tie, the nights since it
/// saw it, the day it saw it last.
pub(super) type Lost = (BodyId, BodyId, Tie, u32, u32);

impl Brains {
    /// `id`, a founder of the content's age, remembers the absences of
    /// the world before (`search.starting`): each count drawn for it
    /// between the content's two thousandths of it. Never called for a
    /// body born in the world.
    pub(super) fn start_absences(&mut self, world: &World, rules: &Content, id: BodyId) {
        let Some(start) = rules
            .needs
            .search
            .as_ref()
            .and_then(|s| s.starting.as_ref())
        else {
            return;
        };
        let (Some(mind), Some(body)) = (self.minds.get_mut(&id), world.body(id)) else {
            return;
        };
        if world.age_milli(body) < u64::from(start.from_years) * 1000 {
            return;
        }
        let (low, high) = start.spread_permille;
        let span = u64::from(high.saturating_sub(low)) + 1;
        let seed = self.seed;
        let drawn = |what: u64, count: u32| -> u16 {
            let factor = u64::from(low)
                + scatter::roll(seed, purpose::SEARCH_START, &[u64::from(id.0), what]) % span;
            u16::try_from((u64::from(count) * factor + 500) / 1000).unwrap_or(u16::MAX)
        };
        for (i, &count) in start.returns.iter().take(BUCKETS).enumerate() {
            mind.absences.back[i] = drawn(u64::try_from(i).unwrap_or(u64::MAX), count);
        }
        mind.absences.dead = drawn(u64::try_from(BUCKETS).unwrap_or(u64::MAX), start.dead);
    }

    /// `id` learnt the death of `dead` ([`close_one_dead`]).
    pub(super) fn learnt_close_dead(&mut self, world: &World, id: BodyId, dead: BodyId) {
        if let Some(mind) = self.minds.get_mut(&id) {
            close_one_dead(mind, dead, today_u32(world));
            // Its figure dead, learnt: let go (E4, 12 December 2026).
            if mind.figure == Some(dead) {
                (mind.figure, mind.figure_seen) = (None, None);
            }
        }
    }

    /// Each close one now believed dead: mourned, the cause unknown; its
    /// record freed; a spouse free again; its death no longer waited for.
    pub(super) fn assume_dead(&mut self, world: &World, lost: Vec<Lost>) {
        let now = world.tick().0;
        for (p, k, tie, nights, since) in lost {
            let Some(mind) = self.minds.get_mut(&p) else {
                continue;
            };
            mind.kin.remove(&k);
            let widowed = world.body(p).is_some_and(|b| b.spouse() == Some(k));
            let assumed = &mut mind.absences.assumed;
            assumed.retain(|a| a.who != k);
            if assumed.len() >= ASSUMED_KEPT {
                assumed.remove(0);
            }
            assumed.push(Assumed {
                who: k,
                since,
                widowed,
            });
            self.deaths.unheard.retain(|&(w, d, _)| !(w == p && d == k));
            self.unmourned.retain(|&(w, d, _)| !(w == p && d == k));
            if widowed {
                self.unlinked.push((p, k));
            }
            self.news.push(News::Search {
                body: p,
                who: k,
                step: SearchStep::AssumedDead {
                    tie,
                    nights,
                    widowed,
                },
                at: now,
            });
        }
    }

    /// Who of `present` sees a close one it believed dead sit at the
    /// fire: alive again, a return as long as it was out. One whose
    /// spouse undid its link by it finds itself unlinked too.
    pub(super) fn came_back(&mut self, world: &World, present: &[BodyId]) {
        let (day, now) = (today_u32(world), world.tick().0);
        for &p in present {
            let Some(mind) = self.minds.get_mut(&p) else {
                continue;
            };
            if mind.absences.assumed.is_empty() {
                continue;
            }
            let (back, kept): (Vec<Assumed>, Vec<Assumed>) = mind
                .absences
                .assumed
                .iter()
                .partition(|a| self.ears.hears(p, a.who));
            if back.is_empty() {
                continue;
            }
            mind.absences.assumed = kept;
            for a in back {
                let nights = day.saturating_sub(a.since).saturating_sub(1).max(1);
                mind.absences.back_after(a.who, nights);
                if a.widowed
                    && world.body(a.who).is_some_and(|b| b.spouse() == Some(p))
                    && world.body(p).is_none_or(|b| b.spouse() != Some(a.who))
                {
                    self.unlinked.push((a.who, p));
                }
                self.news.push(News::Search {
                    body: p,
                    who: a.who,
                    step: SearchStep::CameBack { nights },
                    at: now,
                });
            }
        }
    }

    /// The absences ended told at a fire: each of `present` tells the
    /// longest it lived since it last told, one teller an absence (the
    /// lowest id); who hears it counts it, save the absent and its close
    /// ones, who lived it. With nobody else to hear it, it waits for
    /// another fire.
    pub(super) fn tell_tales(&mut self, world: &World, present: &[BodyId]) {
        if present.len() < 2 {
            return;
        }
        let now = world.tick().0;
        let mut tellers = present.to_vec();
        tellers.sort_unstable();
        let mut told = BTreeSet::new();
        for teller in tellers {
            let Some(tale) = self
                .minds
                .get_mut(&teller)
                .and_then(|m| m.absences.tale.take())
            else {
                continue;
            };
            if told.contains(&tale.who) {
                continue;
            }
            let hearers: Vec<BodyId> = present
                .iter()
                .copied()
                .filter(|&l| {
                    self.ears.hears(l, teller)
                        && l != tale.who
                        && self.minds.contains_key(&l)
                        && !close(world, (l, self.minds.get(&l)), tale.who)
                })
                .collect();
            if hearers.is_empty() {
                // Nobody here who did not live it: kept for another fire.
                if let Some(mind) = self.minds.get_mut(&teller) {
                    mind.absences.tale = Some(tale);
                }
                continue;
            }
            told.insert(tale.who);
            for &l in &hearers {
                if let Some(mind) = self.minds.get_mut(&l) {
                    mind.absences.heard(tale.dead, tale.nights);
                }
            }
            let heard = u32::try_from(hearers.len()).unwrap_or(u32::MAX);
            self.news.push(News::Search {
                body: teller,
                who: tale.who,
                step: SearchStep::Tale {
                    dead: tale.dead,
                    nights: tale.nights,
                    heard,
                },
                at: now,
            });
        }
    }

    /// The links undone since the last call (D49, amended 7 December
    /// 2026): (who, the spouse it held), for the world to undo
    /// (`World::unlink`).
    pub fn take_unlinked(&mut self) -> Vec<(BodyId, BodyId)> {
        std::mem::take(&mut self.unlinked)
    }
}

#[cfg(test)]
mod tests {
    use super::super::search_tests::{CAMP, couple, next_day, put, steps};
    use super::*;
    use crate::content::Sex;
    use crate::map::Pos;

    fn assumed(brains: &mut Brains) -> Vec<(BodyId, BodyId, SearchStep)> {
        steps(brains)
            .into_iter()
            .filter(|t| {
                matches!(
                    t.2,
                    SearchStep::AssumedDead { .. } | SearchStep::CameBack { .. }
                )
            })
            .collect()
    }

    #[test]
    fn one_who_never_lived_a_death_away_hopes_one_who_did_believes_the_long_absent_dead() {
        let (mut world, rules, mut brains, husband, wife) = couple();
        brains.sit_among(&[(CAMP, vec![husband, wife])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
        put(&mut world, &rules, wife, Pos::new(200, 200));
        for _ in 0..20 {
            next_day(&mut world);
            brains.sit_among(&[(CAMP, vec![husband])]);
            brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
        }
        assert_eq!(assumed(&mut brains), [], "no death lived: he hopes");
        assert!(brains.minds[&husband].kin.contains_key(&wife));
        // He lived one close one dying away: none came back from as long.
        brains.minds.get_mut(&husband).unwrap().absences.dead = 1;
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
        assert_eq!(
            assumed(&mut brains),
            [(
                husband,
                wife,
                SearchStep::AssumedDead {
                    tie: Tie::Spouse,
                    nights: 21,
                    widowed: true
                }
            )]
        );
        let mind = &brains.minds[&husband];
        assert!(!mind.kin.contains_key(&wife), "its record freed");
        assert!(mind.absences.assumes(wife));
        assert_eq!(brains.take_unlinked(), [(husband, wife)]);
        assert!(world.unlink(husband, wife));
        // Believed dead: no longer missed.
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband])]);
        assert_eq!(steps(&mut brains), []);
        // Back alive at his fire: a return as long, and she finds herself
        // his spouse no more.
        put(&mut world, &rules, wife, Pos::new(6, 5));
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband, wife])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife])]);
        assert_eq!(
            assumed(&mut brains),
            [(husband, wife, SearchStep::CameBack { nights: 22 })]
        );
        let mind = &brains.minds[&husband];
        assert!(!mind.absences.assumes(wife));
        assert_eq!(mind.absences.back[bucket(22)], 1);
        assert_eq!(brains.take_unlinked(), [(wife, husband)]);
    }

    #[test]
    fn a_return_is_told_at_the_fire_and_counted_by_who_did_not_live_it() {
        let (mut world, rules, mut brains, husband, wife) = couple();
        let stranger = world.spawn_body(Pos::new(4, 5));
        let per_year = u64::from(world.calendar().days_per_age_year());
        world.set_birth(stranger, 30 * per_year, Sex::Male);
        brains.adopt_at(&world, &rules, stranger, CAMP);
        brains.sit_among(&[(CAMP, vec![husband, wife, stranger])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, stranger])]);
        put(&mut world, &rules, wife, Pos::new(200, 200));
        for _ in 0..3 {
            next_day(&mut world);
            brains.sit_among(&[(CAMP, vec![husband, stranger])]);
            brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, stranger])]);
        }
        steps(&mut brains);
        put(&mut world, &rules, wife, Pos::new(6, 5));
        next_day(&mut world);
        brains.sit_among(&[(CAMP, vec![husband, wife, stranger])]);
        brains.fire_absent(&world, &rules, &[(CAMP, vec![husband, wife, stranger])]);
        let tales: Vec<_> = steps(&mut brains)
            .into_iter()
            .filter(|t| matches!(t.2, SearchStep::Tale { .. }))
            .collect();
        assert_eq!(
            tales,
            [(
                husband,
                wife,
                SearchStep::Tale {
                    dead: false,
                    nights: 3,
                    heard: 1
                }
            )]
        );
        assert_eq!(brains.minds[&husband].absences.back[bucket(3)], 1);
        assert_eq!(brains.minds[&stranger].absences.back[bucket(3)], 1, "heard");
        assert_eq!(brains.minds[&wife].absences, Absences::default(), "her own");
    }

    #[test]
    fn a_grown_founder_remembers_the_absences_of_the_world_before_a_child_nothing() {
        let (mut world, rules, mut brains, husband, _) = couple();
        let child = world.spawn_body(Pos::new(4, 5));
        let per_year = u64::from(world.calendar().days_per_age_year());
        world.set_birth(child, 5 * per_year, Sex::Male);
        brains.adopt_at(&world, &rules, child, CAMP);
        brains.start_absences(&world, &rules, husband);
        brains.start_absences(&world, &rules, child);
        let start = rules
            .needs
            .search
            .as_ref()
            .unwrap()
            .starting
            .clone()
            .unwrap();
        let held = &brains.minds[&husband].absences;
        for (i, &count) in start.returns.iter().enumerate() {
            let n = u32::from(held.back[i]);
            assert!(
                n * 2 + 1 >= count && n * 2 <= count * 3 + 1,
                "{i}: {n} of {count}"
            );
        }
        assert!((1..=3).contains(&held.dead));
        assert_eq!(brains.minds[&child].absences, Absences::default());
    }

    #[test]
    fn lengths_fall_in_doubling_buckets() {
        let got: Vec<usize> = [1, 2, 3, 4, 5, 8, 9, 16, 17, 32, 33, 64, 65, 500]
            .into_iter()
            .map(bucket)
            .collect();
        assert_eq!(got, vec![0, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]);
    }

    #[test]
    fn hope_holds_while_as_many_came_back_from_as_long_as_died_away() {
        let mut a = Absences::default();
        assert!(a.hopes(200), "no death lived: it hopes");
        a.back_after(BodyId(1), 1);
        a.back_after(BodyId(1), 6);
        assert!(a.hopes(40), "returns, never a death: it hopes");
        a.dead_after(BodyId(2), 3);
        assert!(a.hopes(5), "one back from five to eight, one dead");
        assert!(a.hopes(8));
        assert!(!a.hopes(9), "none back from nine, one dead");
        a.heard(true, 2);
        assert!(!a.hopes(5), "one back from five, two dead");
        assert!(a.hopes(1), "two back from one, two dead");
    }

    #[test]
    fn the_longest_ended_is_told() {
        let mut a = Absences::default();
        a.back_after(BodyId(1), 6);
        a.back_after(BodyId(2), 2);
        assert_eq!(a.tale.map(|t| (t.who, t.nights)), Some((BodyId(1), 6)));
        a.dead_after(BodyId(3), 6);
        assert_eq!(a.tale.map(|t| (t.who, t.dead)), Some((BodyId(3), true)));
    }
}
