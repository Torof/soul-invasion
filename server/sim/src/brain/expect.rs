//! Every objective holds its expectation (23 December 2026; the card
//! `content/ai-reserve/review/plan/cerveau/apprendre-du-pire-2026-12-23.md`
//! and the brief `brief-attente-systeme-2026-12-23.md` beside it; the
//! project lead: « Si quelque chose est énormément pire, a des résultats
//! bien pires que ceux dont on a l'habitude, on observe, on essaie de
//! comprendre et on change », and « tout acte qu'on pourrait ajouter
//! aurait naturellement ce résultat est mauvais, je le comprends et je le
//! change »).
//!
//! **The law.** Each objective of the course keeps what the weighing read
//! when it chose it: the state wanted and what it was to cost to be there
//! ([`Expectation`]). While the person serves it, it compares, in the
//! glance it already gives its needs, what it has spent with what it
//! expected ([`Serving::glance`]). The gap is a share of the expected; it
//! is « far worse than usual » when it passes the worst of its own lived
//! gaps ([`Holds::gaps`]). Then it is news, and the belief that served is
//! corrected before weighing again: what it spent without the state
//! coming is the least it expects to spend again ([`Holds::at_least`]).
//! The correction is kept with the belief's holder, and the weighing reads
//! it where it reads the belief ([`Holds::least`]).
//!
//! **One door.** The weighing's projection cannot pass a minute without
//! naming the holder of the belief that priced it (`shadow::Laws::pass`),
//! and an objective cannot be made without what the projection read of it
//! ([`Expectation::read`] takes a [`Read`], which only the projection
//! fills). The comparison, the news and the correction read « expected,
//! spent so far, state seen or not »: nothing here knows an act's name.
//!
//! **The unit** is the game minute to the state wanted: every objective
//! is, in the weighing, a walk to a place then a work there until its
//! state ([`Read`]'s two legs). Its effort and its needs' rise follow
//! those minutes by the body's laws as it believes them; their own drift
//! at equal minutes has its glance already (`shadow::Glance`) and its
//! holder (`soi`): not compared again here (named).
//!
//! **The worst of its own lived gaps**: an objective whose state came
//! keeps by how much each leg overran what it expected, a share of it, in
//! its holder's last [`super::clock::RETURNS_KEPT`] (the form of the walk
//! home's returns, `clock::overran`; the scalar property of timing,
//! Gibbon 1977: the error of an estimated duration is a share of it). A
//! founder brings the start kit's past for its walks
//! (`trips.lived_overruns_permille`, the overruns of an estimated
//! duration, Wearden 1991); for the other holders none: its first gap is
//! a surprise, one thought and no correction (it has no usual to be far
//! worse than), and its own life fills them. An objective
//! given up leaves a floor, not a gap.
//!
//! **Named limits.** An objective the weighing prices at no minute (a
//! meal or a drink at hand, staying) holds nothing to compare in time.
//! The acts the rank still orders outside the list (the search of a kin,
//! a child keeping to its carer, laying down at its hearth, feeding a
//! young one, lying down, the night's walk home) are no objectives: they
//! get the law the day they become objectives of the list.

use super::{carte, clock};

/// Who holds the belief that priced minutes of an objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    /// Its map: the time of a way.
    Way,
    /// A place: how long it takes to give what is wanted of it.
    Place,
    /// A count of its trials: the minutes of a way of doing.
    Count,
    /// The gesture under way: what is left of it.
    Gesture,
    /// Its body as it believes it: the rest between.
    Body,
    /// The sky as it knows it: the light left cut its work short of its
    /// state.
    Sky,
    /// A person: how long it takes to give what is wanted of it (the
    /// appreciation's lot 4a, 24 December 2026, law 3 of its card brought
    /// forward for this holder: « à chaque fois qu'il y a une déception,
    /// l'espoir baisse »). One more holder of the one mechanism, nothing
    /// of its own: what was spent by a person without the state coming
    /// is the least expected of it again, worn as every memory is.
    Person,
    /// A thing it left: how much of it it finds again (« what I left, I
    /// find again », law V5 of the model
    /// `modele-possession-et-valeur-2026-12-25.md`, its lot 1, 25
    /// December 2026; the project lead: « Très bien, continue. »). One
    /// more holder of the one mechanism: what it remembered there is the
    /// expected, what it finds missing the gap, a share of it
    /// (`heap::found`). **In shadow**: written by its hands'
    /// look, read by no weighing, rank or proposer (a test of
    /// `heap` holds it). Since its step in shadow of the same day, one
    /// gap is one return: all it left that comes back into its hands'
    /// sight at one look, by quantity.
    Left,
    /// What it counted as laid for a far moment it held: how much of it
    /// is there when the moment comes or is let go (25 December 2026,
    /// the heap's lot 2, its step in shadow; the outcome lived of « this
    /// heap covers that moment »). One more holder of the one mechanism:
    /// the most it counted for the moment is the expected, what is
    /// missing then the gap, a share of it (`heap::moments`); its address
    /// is the moment's thing, no kind named. **In shadow**: read by no
    /// weighing, rank or proposer (the same test of `heap` holds it).
    Counted,
}

impl Holder {
    /// Every holder, in the order of the measures.
    pub const ALL: [Holder; 9] = [
        Holder::Way,
        Holder::Place,
        Holder::Count,
        Holder::Gesture,
        Holder::Body,
        Holder::Sky,
        Holder::Person,
        Holder::Left,
        Holder::Counted,
    ];

    /// Whether the minutes its belief prices reach the state wanted: a
    /// way to its end, a place or a person until it gave what was wanted. A count and
    /// a gesture price the step under way of a work, not the work to its
    /// state (`shadow`: « no worth of the gesture is kept: its time », a
    /// simplification, named), its body's rest is no cost, and a work the
    /// light cuts short is not read to its state: nothing to compare to
    /// the state.
    const fn to_state(self) -> bool {
        matches!(self, Holder::Way | Holder::Place | Holder::Person)
    }

    /// Its name in the report.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Holder::Way => "way",
            Holder::Place => "place",
            Holder::Count => "count",
            Holder::Gesture => "gesture",
            Holder::Body => "body",
            Holder::Sky => "sky",
            Holder::Person => "person",
            Holder::Left => "left",
            Holder::Counted => "counted",
        }
    }
}

/// Where a belief applies, as its holder keys it: the point a way goes
/// to, a grove, the point of a deed, a person ([`person`]).
pub(super) type Address = ((i32, i32), (i32, i32));

/// The address of what is expected of the person `who`.
pub(super) fn person(who: crate::BodyId) -> Address {
    ((0, 0), (i32::try_from(who.0).unwrap_or(i32::MAX), 0))
}

/// Minutes of an objective and who priced them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Leg {
    minutes: u64,
    by: Holder,
    address: Address,
}

/// What the projection read of a piece as it priced it: the minutes of
/// its walk, the minutes of its work, each with its holder and where.
/// Filled by `shadow::Laws::pass` and by nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Read {
    walk: Option<Leg>,
    work: Option<Leg>,
}

impl Read {
    /// `minutes` priced by `by` at `address`: its map's, its walk; its
    /// body's rest is no cost of the objective; any other's, its work.
    pub(super) fn priced(&mut self, minutes: u64, (by, address): (Holder, Address)) {
        let leg = match by {
            Holder::Way => &mut self.walk,
            Holder::Body => return,
            _ => &mut self.work,
        };
        let before = leg.map_or(0, |l| l.minutes);
        *leg = Some(Leg {
            minutes: before.saturating_add(minutes),
            by,
            address,
        });
    }
}

/// What the weighing read of an objective when it chose it: the minutes
/// of its walk and of its work to the state it wants, each with the
/// holder that priced it, and the net it expected of it alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Expectation {
    legs: [Option<Leg>; 2],
    net: i64,
}

impl Expectation {
    /// What the projection read of an objective, and its `net`.
    pub(super) fn read(read: Read, net: i64) -> Self {
        let timed = |leg: Option<Leg>| leg.filter(|l| l.minutes > 0 && l.by.to_state());
        Expectation {
            legs: [timed(read.walk), timed(read.work)],
            net,
        }
    }

    /// The net it expected of it alone, at its chance, in thousandths of
    /// a per mille of a day of need.
    pub(super) fn net(&self) -> i64 {
        self.net
    }

    /// Whether the weighing priced it any minute: else nothing to compare.
    pub(super) fn timed(&self) -> bool {
        self.legs.iter().any(Option::is_some)
    }

    /// An expectation of `minutes` of walk and of work, for a test.
    #[cfg(test)]
    pub(super) fn test((walk, work): (u64, u64), net: i64) -> Self {
        let mut read = Read::default();
        read.priced(walk, (Holder::Way, ((0, 0), (0, 0))));
        read.priced(work, (Holder::Place, ((0, 0), (0, 0))));
        Expectation::read(read, net)
    }
}

/// The moment of a glance or of a weighing: the tick, the ticks of a game
/// minute, and the worst of its lived gaps by holder, in thousandths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Now {
    pub(super) tick: u64,
    pub(super) per_minute: u64,
    pub(super) worst: [u64; 9],
}

/// What it spent on a leg whose state did not come: news.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rang {
    pub(super) by: Holder,
    pub(super) address: Address,
    /// Game minutes spent on the leg without its state.
    pub(super) minutes: u64,
}

/// A leg lived to its state: who priced it, where, the ticks spent and
/// the ticks expected.
pub(super) type LivedLeg = (Holder, Address, u64, u64);

/// The objective it serves, as it lives it: since when, whether it stands
/// where its work is, the tick past which it is far worse than usual, and
/// what its legs ended took against what it expected of them (the form of
/// `clock::Homeward`, for every objective).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Serving {
    since: u64,
    arrived: Option<u64>,
    due: u64,
    /// Ticks spent and expected, of its walk and of its work.
    sums: [(u64, u64); 2],
}

impl Serving {
    /// It serves `e` from `now`.
    pub(super) fn begin(e: &Expectation, now: Now) -> Self {
        let mut s = Serving {
            since: now.tick,
            arrived: e.legs[0].is_none().then_some(now.tick),
            due: u64::MAX,
            sums: [(0, 0); 2],
        };
        s.due = s.due_of(e, now);
        s
    }

    /// The tick past which the leg under way is far worse than usual: its
    /// minutes and the worst of its holder's lived gaps, a share of them.
    /// The weighing reads whole minutes: « 7 » is anything short of 8, so
    /// the minutes compared are the top of what it read (its grain, no
    /// number of ours; without it a walk read « 1 minute » was far worse
    /// than usual at 1.2).
    fn due_of(&self, e: &Expectation, now: Now) -> u64 {
        let (from, leg) = match self.arrived {
            None => (self.since, e.legs[0]),
            Some(at) => (at, e.legs[1]),
        };
        leg.map_or(u64::MAX, |l| {
            let ticks = (l.minutes + 1).saturating_mul(now.per_minute);
            let worst = now.worst[l.by as usize];
            from.saturating_add(ticks.saturating_mul(1000 + worst) / 1000)
        })
    }

    /// A weighing chose the same objective again, read `new` where `old`
    /// was: the leg under way ends against what it was the expectation of
    /// (the walk expected as it set off less the walk expected now; no
    /// less expected, the leg was no part of it, as `clock::Homeward`
    /// counts its legs home), and a new one begins.
    pub(super) fn again(&mut self, old: &Expectation, new: &Expectation, now: Now) {
        let minutes = |e: &Expectation, i: usize| e.legs[i].map_or(0, |l| l.minutes);
        let i = usize::from(self.arrived.is_some());
        let from = self.arrived.unwrap_or(self.since);
        let (was, is) = (minutes(old, i), minutes(new, i));
        if is < was {
            self.sums[i].0 += now.tick.saturating_sub(from);
            self.sums[i].1 += (was - is).saturating_mul(now.per_minute);
        }
        // A new leg begins: its work's where it stands, else its walk's.
        if self.arrived.is_some() || new.legs[0].is_none() {
            self.arrived = Some(now.tick);
        }
        self.since = now.tick;
        self.due = self.due_of(new, now);
    }

    /// The glance (each tick, no thought): standing where its work is
    /// (`at_place`), its walk ended and its work's time begins; the tick
    /// past which it is far worse than usual come, its state not there,
    /// it rings once: what it spent on the leg under way.
    pub(super) fn glance(&mut self, e: &Expectation, at_place: bool, now: Now) -> Option<Rang> {
        if at_place && self.arrived.is_none() {
            if let Some(l) = e.legs[0] {
                self.sums[0].0 += now.tick.saturating_sub(self.since);
                self.sums[0].1 += l.minutes.saturating_mul(now.per_minute);
            }
            self.arrived = Some(now.tick);
            self.due = self.due_of(e, now);
        }
        if now.tick < self.due {
            return None;
        }
        self.due = u64::MAX;
        let (from, leg) = match self.arrived {
            None => (self.since, e.legs[0]),
            Some(at) => (at, e.legs[1]),
        };
        let leg = leg?;
        Some(Rang {
            by: leg.by,
            address: leg.address,
            minutes: now.tick.saturating_sub(from) / now.per_minute.max(1),
        })
    }

    /// Its state came: each leg it lived, against what it expected of it.
    pub(super) fn came(mut self, e: &Expectation, now: Now) -> [Option<LivedLeg>; 2] {
        let i = usize::from(self.arrived.is_some());
        let from = self.arrived.unwrap_or(self.since);
        if let Some(l) = e.legs[i] {
            self.sums[i].0 += now.tick.saturating_sub(from);
            self.sums[i].1 += l.minutes.saturating_mul(now.per_minute);
        }
        let leg = |i: usize| {
            let l = e.legs[i]?;
            (self.sums[i].1 > 0).then_some((l.by, l.address, self.sums[i].0, self.sums[i].1))
        };
        [leg(0), leg(1)]
    }
}

/// What a belief's holder answers the one mechanism: its lived gaps, a
/// leg lived to its state, minutes spent without it, and the least it
/// expects at an address.
pub(super) trait Holds {
    /// Its last lived gaps, each a share of what it expected, in
    /// thousandths.
    fn gaps(&self) -> &[u64];
    /// A leg at `address` lived to its state: `spent` against `expected`;
    /// what it spent there without it before is a fact no more.
    fn lived(&mut self, address: Address, spent: u64, expected: u64);
    /// `minutes` spent at `address` without the state coming, on `day`:
    /// the least it expects to spend there again. Whether it was kept: a
    /// holder with no gap lived has no usual to be far worse than; its
    /// first surprise is one thought, nothing more.
    fn at_least(&mut self, address: Address, minutes: u64, day: u32) -> bool;
    /// The least it expects to spend at `address` on `today`, in minutes:
    /// what it spent there without the state coming, worn as a memory is
    /// ([`carte::hold`]).
    fn least(&self, address: Address, today: u32) -> u64;
}

/// Minutes spent at an address without the state coming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Least {
    address: Address,
    minutes: u64,
    day: u32,
}

/// What a holder keeps for the one mechanism, in one form for every
/// holder: its lived gaps and what it spent without the state coming.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Lived {
    gaps: Vec<u64>,
    least: Vec<Least>,
}

impl Holds for Lived {
    fn gaps(&self) -> &[u64] {
        &self.gaps
    }

    fn lived(&mut self, address: Address, spent: u64, expected: u64) {
        clock::overran(&mut self.gaps, spent.saturating_sub(expected), expected);
        self.least.retain(|l| l.address != address);
    }

    fn at_least(&mut self, address: Address, minutes: u64, day: u32) -> bool {
        if self.gaps.is_empty() {
            return false;
        }
        if let Some(l) = self.least.iter_mut().find(|l| l.address == address) {
            l.minutes = l.minutes.saturating_add(minutes);
            l.day = day;
        } else {
            self.least.push(Least {
                address,
                minutes,
                day,
            });
        }
        true
    }

    fn least(&self, address: Address, today: u32) -> u64 {
        self.least
            .iter()
            .find(|l| l.address == address)
            .map_or(0, |l| {
                l.minutes * carte::hold(1, l.day, today).isqrt() / 1000
            })
    }
}

/// Every holder's lived gaps and floors, in a mind.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Beliefs {
    held: [Lived; 9],
}

impl Beliefs {
    /// The holder `by`, for the pricing that reads its belief.
    pub(super) fn of(&self, by: Holder) -> &impl Holds {
        &self.held[by as usize]
    }

    /// What the holder `by` spent at each address without the state
    /// coming, with its journée, in its order: all [`Holds::least`] reads
    /// of it (what an answer kept is kept under, [`super::asks::WalkReads`]).
    pub(super) fn floors(&self, by: Holder) -> Vec<(Address, u64, u32)> {
        self.held[by as usize]
            .least
            .iter()
            .map(|l| (l.address, l.minutes, l.day))
            .collect()
    }

    /// The holder `by`, for the one mechanism.
    pub(super) fn of_mut(&mut self, by: Holder) -> &mut impl Holds {
        &mut self.held[by as usize]
    }

    /// The moment at `tick`, a game minute `per_minute` ticks.
    pub(super) fn now(&self, tick: u64, per_minute: u64) -> Now {
        Now {
            tick,
            per_minute: per_minute.max(1),
            // The worst of its lived gaps; none lived, none.
            worst: std::array::from_fn(|i| self.held[i].gaps().iter().copied().max().unwrap_or(0)),
        }
    }

    /// A founder's lived past for its walks (the start kit,
    /// `trips.lived_overruns_permille`: the overruns of an estimated
    /// duration). The other holders' fill by its own life, a person's
    /// too (the appreciation's lot 4a: a way's overruns were first given
    /// for it, a borrowed number, undone the same day).
    pub(super) fn kit(&mut self, overruns: &[u64]) {
        self.held[Holder::Way as usize].gaps = overruns.to_vec();
    }

    /// Its lists that can grow, summed into `inv` (a measure).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add(
            "mind/expect/least",
            self.held.iter().map(|h| h.least.len()).sum(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAY: Address = ((3, 4), (120, 77));

    fn now(tick: u64, worst_way: u64) -> Now {
        let mut worst = [0; 9];
        worst[Holder::Way as usize] = worst_way;
        Now {
            tick,
            per_minute: 10,
            worst,
        }
    }

    fn walk(minutes: u64) -> Expectation {
        let mut read = Read::default();
        read.priced(minutes, (Holder::Way, WAY));
        Expectation::read(read, 0)
    }

    /// The edge the runs cannot show: a walk that never ends rings when
    /// what it spent passes what it expected by the worst of its lived
    /// gaps, once; the floor kept is read as much again, so the news
    /// space themselves; a slow walk under its worst gap rings nothing
    /// and its gap joins its lived ones.
    #[test]
    fn far_worse_than_usual_rings_once_and_as_much_again_spaces_the_news() {
        let mut beliefs = Beliefs::default();
        beliefs.kit(&[0, 0, 0, 0, 20, 64, 115, 199]);
        // 7 minutes expected (short of 8), worst lived gap 199: due at 9.5.
        let e = walk(7);
        let mut s = Serving::begin(&e, beliefs.now(0, 10));
        assert_eq!(s.glance(&e, false, now(94, 199)), None);
        let rang = s.glance(&e, false, now(95, 199)).expect("far worse");
        assert_eq!((rang.by, rang.address, rang.minutes), (Holder::Way, WAY, 9));
        assert_eq!(s.glance(&e, false, now(500, 199)), None, "once");
        // The floor: at least what it spent; the next weighing reads it.
        beliefs
            .of_mut(Holder::Way)
            .at_least(rang.address, rang.minutes, 5);
        assert_eq!(beliefs.of(Holder::Way).least(WAY, 5), 9);
        let again = walk(7.max(beliefs.of(Holder::Way).least(WAY, 5)));
        s.again(&e, &again, now(95, 199));
        let rang = s.glance(&again, false, now(95 + 119, 199)).expect("again");
        beliefs
            .of_mut(Holder::Way)
            .at_least(rang.address, rang.minutes, 5);
        assert_eq!(beliefs.of(Holder::Way).least(WAY, 5), 20, "as much again");
        // Worn as a memory is; lived to its state, a fact no more.
        assert!(beliefs.of(Holder::Way).least(WAY, 40) < 20);
        beliefs.of_mut(Holder::Way).lived(WAY, 100, 90);
        assert_eq!(beliefs.of(Holder::Way).least(WAY, 5), 0);
        // The ordinary slow walk: 25 minutes expected, 27 lived.
        let e = walk(25);
        let mut s = Serving::begin(&e, now(0, 199));
        assert_eq!(s.glance(&e, false, now(269, 199)), None);
        assert_eq!(s.glance(&e, true, now(270, 199)), None, "arrived");
        let [Some((by, _, spent, expected)), None] = s.came(&e, now(270, 199)) else {
            panic!("its walk lived");
        };
        assert_eq!((by, spent, expected), (Holder::Way, 270, 250));
        beliefs.of_mut(by).lived(WAY, spent, expected);
        assert_eq!(beliefs.of(Holder::Way).gaps().last(), Some(&80));
    }

    /// An objective priced at no minute holds nothing to compare; one
    /// with no walk is at its work from the start.
    #[test]
    fn nothing_priced_nothing_compared_and_no_walk_is_at_its_work() {
        let none = Expectation::read(Read::default(), 0);
        assert!(!none.timed());
        let mut s = Serving::begin(&none, now(0, 0));
        assert_eq!(s.glance(&none, false, now(u64::MAX - 1, 0)), None);
        let mut read = Read::default();
        read.priced(90, (Holder::Place, ((0, 0), (1, 1))));
        read.priced(30, (Holder::Body, ((0, 0), (0, 0))));
        let e = Expectation::read(read, 0);
        let mut s = Serving::begin(&e, now(0, 0));
        // No gap lived for a place: its first overrun is a surprise.
        assert_eq!(s.glance(&e, false, now(909, 0)), None);
        let rang = s.glance(&e, false, now(910, 0)).expect("surprise");
        assert_eq!((rang.by, rang.minutes), (Holder::Place, 91));
    }
}
