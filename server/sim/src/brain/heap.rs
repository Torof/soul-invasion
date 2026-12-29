//! The heap measured, in shadow (25 December 2026; the model
//! `content/ai-reserve/review/plan/cerveau/modele-possession-et-valeur-2026-12-25.md`,
//! its lot 1; the project lead to its order, the heap first: « Ok, tout
//! ça c'est très bien », then « Très bien, continue. »).
//!
//! Two pieces written and **read by no choice**, and what the vivarium
//! asks of the minds to measure the heaps. The world with them is the
//! world without them.
//!
//! **« What I left, I find again »** (the model's law V5). A thing a mind
//! laid and remembers (`super::handwork::Laid`) is expected where it
//! lies, as it last saw it. Gone beyond its hands' sight and back in it,
//! it is found again: what it remembered there is the expected, what is
//! missing the gap, a share of the expected, kept in the one mechanism of
//! every expectation (`super::expect`, its holder `Holder::Left`:
//! the form of a walk's overrun, the last
//! `super::clock::RETURNS_KEPT`). Found whole, the gap is none; found
//! less, the share missing; gone, the whole. The law names no kind and no
//! act: the memory holds grams for a heap of food and the thing alone for
//! any other, and what its own hand ate or took of it is not missing. How a hope is
//! read from these gaps is the next lot's, with its reader.
//!
//! **One finding is one return, by quantity** (the lot 2's step in shadow,
//! 25 December 2026; the card `tas-lot2-2026-12-25.md`). Lot 1 wrote one
//! gap a thing found again, a small heap eaten up weighing as a great one
//! found whole: nearly a yes or a no (64 % whole, 26 % gone), and the
//! law's own reader of a usual (`super::clock::usual`, its will between
//! the worst and the middle of its last lived) picked 0 or all. A person
//! coming back looks at what it left there and sees « a quarter is
//! missing »: all it left that comes back into its hands' sight at one
//! look is one finding, the grams it remembered against the grams there
//! (`Look`). The holder keeps that gap; the gap a thing (lot 1's
//! grain) and the returns' gaps apart for what stays where it sleeps and
//! for the rest are kept beside, for the measure alone (`Shadow`).
//!
//! **What it counted for a far moment, when the moment comes** (the same
//! step). A share missing at a return of a few hours says nothing of a
//! moment twenty journées off. The expectation that matters is the one
//! the far moment carries: « what I count as laid for it will be there ».
//! While a mind holds a far moment, the most it counted as laid for it is
//! kept; the moment come (its thing noted) or let go, what it then counts
//! as laid and still good is the found, what is missing the gap, a share
//! of the expected, in the one mechanism (`Holder::Counted`, its address
//! the moment's thing: `moments_gone`, `moments_counted`). No kind
//! and no act named; nothing is written on any person.
//!
//! **What it sees its heaps lose** (a display): at each look of its
//! hands, what is missing of the food it laid against what it remembered
//! there, its own eating apart, summed in kilojoules (`Shadow::melt`).
//!
//! //! Simplifications, named: what a hollow it laid holds is not compared
//! (the hollow is found or not); a thing it is taking up itself as its
//! hands look is no finding; a thing forgotten out of its sight
//! (`hands.laid_days`) was never found again and leaves no gap.
//!
//! **What the weighing would have counted with the true load.** Every
//! walk of a list is priced at load zero (`shadow::Laws::exertion`, a
//! falsity the model's lot 3 removes). When its body carries something,
//! the weighing reads its lists once more by the same laws with its
//! body's load (`load_permille`, as its body's walk reads it), and
//! keeps its winner as counted and as loaded, and whether another list
//! would have won (`Loaded`). Its load is its load now for the whole
//! list (what it would lay or take on the way is the lot 3's).

//!
//! **Whose a thing is, and what « take » would have weighed** (the model
//! « whose a thing is », its lot 1 in shadow, 25 December 2026, D78
//! amended). A mind believes a thing laid of whoever it saw sleep there
//! (`super::whose::Believed`); no choice reads it. For a meal eaten off
//! a heap, the measure asks what « take » would have weighed with the
//! model's law, by quantities and functions that exist
//! ([`Brains::would_take`]). **Its gain**: what it believes the bite
//! feeds, as its share of its own day of need (the pot's form,
//! `super::shadow`). **Against it**: what it believes the owner loses,
//! imagined from itself: what the heap as it sees it would leave to its
//! own far moments in the owner's place (`super::far::Fars::worth`, the
//! heap counted where its own is, if it believes the food keeps till
//! then), before the bite less after; a loss of what is one's own, by
//! the loss law (`super::whose::owner_loss`, its own fear of losing);
//! at its tie with the one it believes it of (`super::others::tie`).
//! Simplifications, named: a heap believed of several is lost by them in
//! equal shares, each at its tie (its own share, sleeping there itself,
//! is no loss; the strongest tie is counted beside); its moments are the
//! far ones it holds, tonight and tomorrow are not replayed; one it holds
//! no tie to, or does not know, weighs nothing.

use super::expect::{Holder, Holds};
use super::noted::Noted;
use super::soi::At;
use super::whose::{self, Believed};
use super::{Brains, Mind, clock, expect, others, pooling, season_days, today_u32};
use crate::content::Content;
use crate::{Body, BodyId, Event, ItemId, Pos, World};

/// What a mind found again of what it left, since its birth: the
/// findings whole, less, and gone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Found {
    /// Found as it remembered it, or more.
    pub whole: u32,
    /// Found less.
    pub less: u32,
    /// Gone.
    pub gone: u32,
}

/// A far moment lived by a mind that had counted food laid for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// Who noted the moment's thing, and its number there.
    pub thing: (&'static str, u16),
    /// The journée it first counted something as laid for it.
    pub since: u32,
    /// The journée it came or was let go.
    pub day: u32,
    /// The most it had counted as laid for it, kJ.
    pub counted_kj: u64,
    /// What it counted as laid and still good then, kJ.
    pub there_kj: u64,
    /// Its thing came (noted); else it was let go.
    pub came: bool,
}

/// What a mind keeps in shadow beside its holders (the module's text):
/// written by its hands' look and by its far moments' reading, read by
/// this module's measure and by no choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Shadow {
    /// Its last gaps a thing found again (lot 1's grain), in thousandths.
    items: Vec<u64>,
    /// Its last returns' gaps, of what stays where it sleeps and of the
    /// rest, in thousandths.
    places: [Vec<u64>; 2],
    /// Its returns since its birth: whole, less, gone.
    returns: Found,
    /// The far moments it holds, each with the most it counted as laid
    /// for it, kJ, and the journée it first counted something for it.
    counted: Vec<(Noted, u64, u32)>,
    /// Its last far moments lived with something counted for them.
    outcomes: Vec<Outcome>,
    /// The far moments lived since its birth with something counted.
    lived: u32,
    /// What it saw missing of the food it laid, since its birth, kJ.
    melt_kj: u64,
}

impl Shadow {
    /// It sees `grams` missing of a food of `material` it laid (a
    /// display): their kilojoules, as the food holds them.
    pub(super) fn melt(&mut self, rules: &Content, material: u16, grams: u64) {
        let food = rules
            .materials
            .get(usize::from(material))
            .and_then(|m| m.food.as_ref());
        let grams = u32::try_from(grams).unwrap_or(u32::MAX);
        let kj = food.map_or(0, |f| u64::from(f.energy_kj(grams)));
        self.melt_kj = self.melt_kj.saturating_add(kj);
    }
}

/// A mind's expectation of what it left, as the measure reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftMeasure {
    /// Its will (0 the cautious, 100 the bold): what picks its usual.
    pub will: u8,
    /// Its last lived gaps, one a return, each the share missing of what
    /// it remembered there, in thousandths (the newest last).
    pub gaps: Vec<u64>,
    /// The same of what stays where it sleeps, and of the rest.
    pub places: [Vec<u64>; 2],
    /// Its last gaps one a thing found again (lot 1's grain).
    pub items: Vec<u64>,
    /// Its findings since its birth, one a thing.
    pub found: Found,
    /// Its returns since its birth.
    pub returns: Found,
    /// What it expects to find again of what it left, in thousandths, by
    /// the law's reader of a usual: on its returns, on those where it
    /// sleeps, on the rest, on the things (lot 1's grain); none lived,
    /// none.
    pub hope: [Option<u64>; 4],
    /// The gaps of what it counted for its far moments come or let go, in
    /// thousandths (the newest last), and the same reader's hope of them.
    pub counted_gaps: Vec<u64>,
    /// The hope of what it counts for a far moment, by the same reader.
    pub counted_hope: Option<u64>,
    /// Its last far moments lived with something counted for them.
    pub outcomes: Vec<Outcome>,
    /// The far moments lived since its birth with something counted.
    pub moments_lived: u32,
    /// The far moments it holds now with something counted, and the most
    /// it counted for one of them, kJ.
    pub moments_held: (u32, u64),
    /// The food it remembers laid, as it last saw it, kJ.
    pub heaps_kj: u64,
    /// What it saw missing of the food it laid since its birth, kJ.
    pub melt_kj: u64,
}

/// What a mind expects to find of what it expected, in thousandths, from
/// the gaps it lived: the law's own reader of a usual
/// ([`clock::usual`]: its will between the worst and the middle of its
/// last lived); none lived, none (it expects all). **Read by the measure
/// alone.**
fn hope(gaps: &[u64], will: u8) -> Option<u64> {
    clock::usual(gaps, will).map(|gap| 1000 - gap.min(1000))
}

/// One look of a mind's hands at what it laid: what comes back into
/// their sight of what it left, summed by quantity, what stays where it
/// sleeps and the rest apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Look {
    /// Where the first thing found again lay.
    at: Option<Pos>,
    /// Expected and found, of what stays where it sleeps and of the rest.
    sums: [(u64, u64); 2],
}

impl Look {
    /// A thing it left at `at` is back in its hands' sight: `found` of
    /// the `expected` it remembered of it (grams; one for a thing it
    /// never saw the weight of), laid to stay there (`stays`) or not. Its
    /// gap a thing joins lot 1's grain and its tally.
    pub(super) fn back(
        &mut self,
        (shadow, tally): (&mut Shadow, &mut Found),
        (at, stays): (Pos, bool),
        (expected, found): (u64, u64),
    ) {
        if expected == 0 {
            return;
        }
        let found = found.min(expected);
        let missing = expected - found;
        self.at.get_or_insert(at);
        let sum = &mut self.sums[usize::from(!stays)];
        *sum = (sum.0 + expected, sum.1 + found);
        clock::overran(&mut shadow.items, missing, expected);
        tally.note(missing, expected);
    }

    /// The look is over: what came back is one return, its gap joins its
    /// lived ones as a leg lived joins its holder's.
    pub(super) fn over(self, beliefs: &mut expect::Beliefs, shadow: &mut Shadow) {
        let Some(at) = self.at else {
            return;
        };
        for (i, &(expected, found)) in self.sums.iter().enumerate() {
            if expected > 0 {
                clock::overran(&mut shadow.places[i], expected - found, expected);
            }
        }
        let expected = self.sums[0].0 + self.sums[1].0;
        let missing = expected - self.sums[0].1 - self.sums[1].1;
        beliefs
            .of_mut(Holder::Left)
            .lived(((0, 0), (at.x, at.y)), expected + missing, expected);
        shadow.returns.note(missing, expected);
    }
}

impl Found {
    /// One more finding: `missing` of `expected`.
    fn note(&mut self, missing: u64, expected: u64) {
        if missing == 0 {
            self.whole += 1;
        } else if missing == expected {
            self.gone += 1;
        } else {
            self.less += 1;
        }
    }
}

/// The address of what is expected of the far moment of `thing`.
fn moment(thing: Noted) -> expect::Address {
    (
        (thing.source as i32, i32::from(thing.begins)),
        (i32::from(thing.what), 0),
    )
}

/// The far moments `mind` held with something counted that it holds no
/// more: come (their thing noted) or let go. What it had counted as laid
/// for each, at its most, against what it counts as laid and still good
/// now: the outcome lived of « what I count for it will be there »,
/// written in the one mechanism (in shadow).
pub(super) fn moments_gone(world: &World, rules: &Content, body: &Body, mind: &mut Mind) {
    if mind.heap_shadow.counted.is_empty() {
        return;
    }
    let held = mind.sequels.held();
    if mind
        .heap_shadow
        .counted
        .iter()
        .all(|c| held.iter().any(|m| m.thing == c.0))
    {
        return;
    }
    let day = today_u32(world);
    let there = pooling::kept_kj(world, rules, body.pos(), mind, world.tick().0);
    let counted = std::mem::take(&mut mind.heap_shadow.counted);
    for (thing, most, since) in counted {
        if mind.sequels.held().iter().any(|m| m.thing == thing) {
            mind.heap_shadow.counted.push((thing, most, since));
            continue;
        }
        let missing = most.saturating_sub(there);
        mind.expect
            .of_mut(Holder::Counted)
            .lived(moment(thing), most + missing, most);
        let shadow = &mut mind.heap_shadow;
        if shadow.outcomes.len() >= clock::RETURNS_KEPT {
            shadow.outcomes.remove(0);
        }
        shadow.outcomes.push(Outcome {
            thing: (thing.source.name(), thing.what),
            since,
            day,
            counted_kj: most,
            there_kj: there.min(most),
            came: mind.sequels.came(thing, day),
        });
        shadow.lived += 1;
    }
}

/// `mind` counts `kj` as laid for the far moment of `thing` it holds:
/// the most it counted for it is kept (in shadow). Nothing counted,
/// nothing expected of it.
pub(super) fn moments_counted(mind: &mut Mind, day: u32, held: impl Iterator<Item = (Noted, u64)>) {
    for (thing, kj) in held {
        if kj == 0 {
            continue;
        }
        let counted = &mut mind.heap_shadow.counted;
        match counted.iter_mut().find(|c| c.0 == thing) {
            Some(c) => c.1 = c.1.max(kj),
            None => counted.push((thing, kj, day)),
        }
    }
}

/// The load of `body` as its walk reads it: what it carries, per mille
/// of the content's full load.
pub(super) fn load_permille(rules: &Content, body: &Body) -> u32 {
    let capacity = u64::from(rules.movement.carry_capacity_g.max(1));
    u32::try_from((u64::from(body.load_g()) * 1000 / capacity).min(1000)).unwrap_or(1000)
}

/// A winning list as its weighing counted it and as its body's load
/// would price it, in millionths of a day of need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Loaded {
    pub(super) counted: i64,
    pub(super) under_load: i64,
    /// Another list wins under the load.
    pub(super) flips: bool,
}

/// What the weighings would have counted with the true load, summed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadWeighed {
    /// The weighings that chose a list.
    pub lists: u64,
    /// Of them, made by a body carrying something.
    pub carrying: u64,
    /// Their winners as counted, summed, in millionths of a day of need.
    pub counted: i64,
    /// The same winners with their walks under the body's load.
    pub loaded: i64,
    /// Those whose winner another list beats under the load.
    pub flips: u64,
    /// The weighings where an owner's loss weighed against a list (law
    /// 3 of the belonging, D82), and those of them it decided: without
    /// it another list won.
    pub owned: u64,
    /// See [`LoadWeighed::owned`].
    pub owner_decided: u64,
}

impl LoadWeighed {
    /// A weighing made, with what its load would have changed.
    pub(super) fn note(&mut self, loaded: Option<Loaded>) {
        self.lists += 1;
        if let Some(l) = loaded {
            self.carrying += 1;
            self.counted = self.counted.saturating_add(l.counted);
            self.loaded = self.loaded.saturating_add(l.under_load);
            self.flips += u64::from(l.flips);
        }
    }

    /// An owner's loss weighed in a weighing, and whether it decided.
    pub(super) fn owner(&mut self, decided: Option<bool>) {
        if let Some(decided) = decided {
            self.owned += 1;
            self.owner_decided += u64::from(decided);
        }
    }

    /// `other` summed into it.
    pub(super) fn add(&mut self, other: Self) {
        self.owned += other.owned;
        self.owner_decided += other.owner_decided;
        self.lists += other.lists;
        self.carrying += other.carrying;
        self.counted = self.counted.saturating_add(other.counted);
        self.loaded = self.loaded.saturating_add(other.loaded);
        self.flips += other.flips;
    }
}

/// By which door a mind believed whose a thing lying was (a measure).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// Its hands remember laying it: its own.
    Own,
    /// It saw it laid, and remembers.
    SeenLaid,
    /// By whom it saw sleep there.
    Sleeper,
    /// Laid by a hand, where it knows no sleeper: someone's.
    Unknown,
    /// Laid by no hand: nobody's.
    Nobody,
}

/// What « take » would have weighed for one bite off a heap (the
/// module's text), in millionths of the eater's day of need. **A
/// measure: read by no choice.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WouldTake {
    /// By which door it believed whose the heap was.
    pub door: Door,
    /// Those it believed it of, itself apart.
    pub owners: Vec<BodyId>,
    /// It believed it its own too: it sleeps there itself.
    pub among: bool,
    /// The far moments it holds.
    pub moments: u32,
    /// The heap before the bite as it believes it feeds, kJ.
    pub heap_kj: u64,
    /// Its gain: the bite as its share of its day of need.
    pub gain: i64,
    /// What the bite takes from what the heap would leave to its own far
    /// moments in the owner's place.
    pub loss: i64,
    /// Its tie with those it believed it of, the mean, per mille.
    pub tie: i64,
    /// What weighs against: the loss as a loss of one's own, shared
    /// among those it believed it of, each at its tie.
    pub against: i64,
    /// The same, the whole of it at the strongest of its ties.
    pub against_most: i64,
}

/// What weighs against `mind` eating `eaten` kJ of the thing `item`
/// lying (law 3 of the belonging, D82, 27 December 2026: using a thing
/// is weighed with what it does to those the head believes it of), in
/// millionths of its day of need. Of a thing it saw others lay, and no
/// hand of its own in it: what it believes they lose, a loss of what is
/// one's own (`whose::owner_loss`, its own fear of losing), each for
/// the part of the thing the effort it saw makes theirs
/// (`super::belong`), at its tie with each (`others::tie`). Of a thing
/// it saw nobody lay, nothing: it knows no one to weigh.
///
/// Simplifications, named. **A head imagines another's loss by its
/// own**: what the thing as it saw it would leave to its own far
/// moments in the owner's place (`super::far::Fars::worth`), before the
/// meal less after. A part it could not size is an equal share. What
/// it expects the owner to do is not counted: nothing answers a hand
/// yet. **Not built**: the others' part of what is « ours » (a thing
/// its own hand laid on too is eaten as its own heap).
pub(super) fn against(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    item: ItemId,
    eaten: u64,
) -> i64 {
    if mind.handwork.laid.iter().any(|l| l.item == item) {
        return 0;
    }
    let hands = mind.whose.hands(item);
    let (Some(&(_, before)), Some(thing)) = (mind.food.get(&item), world.item(item)) else {
        return 0;
    };
    if hands.is_empty() || eaten == 0 {
        return 0;
    }
    let loss = far_loss(
        world,
        rules,
        (body, mind),
        (thing.material(), thing.made()),
        (before, eaten),
    );
    if loss == 0 {
        return 0;
    }
    let parts = mind.belong.parts(item, hands, At::of(world, rules));
    hands
        .iter()
        .zip(parts)
        .map(|(&who, part)| {
            let tie = mind
                .circle(rules)
                .find(|c| c.who == who)
                .map_or(0, |c| others::tie(world, rules, (body, mind), c));
            let theirs = loss.saturating_mul(i64::try_from(part).unwrap_or(0)) / 1_000_000;
            whose::owner_loss(rules, mind, theirs, true).saturating_mul(tie) / 1000
        })
        .sum()
}

/// What `mind`'s own moments lose when `eaten` kJ leave a thing of food
/// it held to hold `before` kJ: what the thing would leave to its far
/// moments and its journées to come before, less after
/// ([`super::far::Fars::worth`]), the food keeping as it believes it
/// keeps. Nothing while what is left still covers them. A
/// simplification, named: the thing alone is read against its moments,
/// what else it has laid is not counted beside.
pub(super) fn far_loss(
    world: &World,
    rules: &Content,
    (body, mind): (&Body, &Mind),
    (material, made): (&str, crate::Tick),
    (before, eaten): (u64, u64),
) -> i64 {
    let keeps = rules
        .materials
        .iter()
        .position(|m| m.id == material)
        .and_then(|i| u16::try_from(i).ok())
        .and_then(|m| mind.stores.keep(m))
        .map_or(0, |k| u64::from(k.days));
    let per_day = world.calendar().ticks_per_day().max(1);
    let end = made.0.saturating_add(keeps.saturating_mul(per_day)) / per_day;
    let keeps = u32::try_from(end.saturating_sub(u64::from(today_u32(world)))).unwrap_or(u32::MAX);
    let need = super::need_kj_per_day(rules, body).max(1);
    let left = |kj: u64| mind.far.worth(need, (0, 0), (kj, keeps));
    (left(before) - left(before - eaten.min(before))).max(0)
}

impl Brains {
    /// What « take » would have weighed for `eater` biting `bite_g` off
    /// the thing `thing` (its id, where it lies, laid by a hand or not),
    /// a food of `material` holding `grams` before the bite and gathered
    /// at the tick `made` (a measure for the vivarium; the module's
    /// text). Everything is read of `eater`'s own mind.
    #[must_use]
    pub fn would_take(
        &self,
        world: &World,
        rules: &Content,
        eater: BodyId,
        thing: (ItemId, Pos, bool),
        (material, grams, bite_g, made): (&str, u64, u64, u64),
    ) -> Option<WouldTake> {
        let body = world.body(eater)?;
        let mind = self.minds.get(&eater)?;
        let (today, season) = (today_u32(world), season_days(world));
        let (door, owners, among) = match whose::believed(rules, mind, (today, season), thing) {
            Believed::Own => (Door::Own, Vec::new(), true),
            Believed::SeenLaid(hands) => (Door::SeenLaid, hands, false),
            Believed::Sleepers(who, among) => (Door::Sleeper, who, among),
            Believed::Someone => (Door::Unknown, Vec::new(), false),
            Believed::Nobody => (Door::Nobody, Vec::new(), false),
        };
        let material = rules
            .materials
            .iter()
            .position(|m| m.id == material)
            .and_then(|i| u16::try_from(i).ok())?;
        let need = super::need_kj_per_day(rules, body).max(1);
        let before = mind.stores.kj_of(material, grams);
        let bite = mind.stores.kj_of(material, bite_g.min(grams));
        let gain = i64::try_from(bite * 1_000_000 / need).unwrap_or(i64::MAX);
        // Whether it believes the heap keeps till a moment: its age as
        // seen and the keep it believes of its food, as its own heaps'.
        let per_day = world.calendar().ticks_per_day().max(1);
        let days = mind.stores.keep(material).map_or(0, |k| u64::from(k.days));
        let end = made.saturating_add(days.saturating_mul(per_day)) / per_day;
        let keeps = u32::try_from(end.saturating_sub(u64::from(today))).unwrap_or(u32::MAX);
        let left = |kj: u64| mind.far.worth(need, (0, 0), (kj, keeps));
        let loss = (left(before) - left(before - bite)).max(0);
        let ties: Vec<i64> = owners
            .iter()
            .map(|&who| {
                mind.circle(rules)
                    .find(|c| c.who == who)
                    .map_or(0, |c| others::tie(world, rules, (body, mind), c))
            })
            .collect();
        let shares = i64::try_from(owners.len() + usize::from(among)).unwrap_or(i64::MAX);
        let share = whose::owner_loss(rules, mind, loss / shares.max(1), true);
        let most = ties.iter().copied().max().unwrap_or(0);
        Some(WouldTake {
            door,
            among,
            moments: u32::try_from(mind.far.count()).unwrap_or(u32::MAX),
            heap_kj: before,
            gain,
            loss,
            tie: ties.iter().sum::<i64>() / i64::try_from(ties.len().max(1)).unwrap_or(1),
            against: ties.iter().map(|t| share.saturating_mul(*t) / 1000).sum(),
            against_most: whose::owner_loss(rules, mind, loss, true).saturating_mul(most) / 1000,
            owners,
        })
    }

    /// What each ate or took up itself of a thing it laid (in shadow:
    /// what its own hand took is not missing from what it finds again).
    pub(super) fn took_own(&mut self, events: &[Event]) {
        for event in events {
            let (body, item, grams) = match event {
                Event::ItemChanged {
                    item,
                    lost_g,
                    by: Some(by),
                    ..
                } => (by, item, *lost_g),
                // The whole of it: nothing of it is missing.
                Event::ItemRemoved {
                    item, by: Some(by), ..
                } => (by, item, u32::MAX),
                _ => continue,
            };
            if let Some(mind) = self.minds.get_mut(body) {
                mind.handwork.took_own(*item, grams);
            }
        }
    }

    /// `id`'s expectation of what it left (a measure for the vivarium).
    #[must_use]
    pub fn left_measure(&self, rules: &Content, id: BodyId) -> Option<LeftMeasure> {
        self.minds.get(&id).map(|m| {
            let shadow = &m.heap_shadow;
            let gaps = m.expect.of(Holder::Left).gaps().to_vec();
            let counted_gaps = m.expect.of(Holder::Counted).gaps().to_vec();
            let heaps_kj = m
                .handwork
                .laid
                .iter()
                .filter_map(|l| {
                    let (material, grams) = l.food?;
                    let food = rules.materials.get(usize::from(material))?.food.as_ref()?;
                    Some(u64::from(food.energy_kj(grams)))
                })
                .sum();
            LeftMeasure {
                will: m.will,
                hope: [
                    hope(&gaps, m.will),
                    hope(&shadow.places[0], m.will),
                    hope(&shadow.places[1], m.will),
                    hope(&shadow.items, m.will),
                ],
                counted_hope: hope(&counted_gaps, m.will),
                gaps,
                places: shadow.places.clone(),
                items: shadow.items.clone(),
                found: m.left_found,
                returns: shadow.returns,
                counted_gaps,
                outcomes: shadow.outcomes.clone(),
                moments_lived: shadow.lived,
                moments_held: (
                    u32::try_from(shadow.counted.len()).unwrap_or(u32::MAX),
                    shadow.counted.iter().map(|c| c.1).max().unwrap_or(0),
                ),
                heaps_kj,
                melt_kj: shadow.melt_kj,
            }
        })
    }

    /// What the weighings would have counted with the true load, since
    /// the run began (a measure for the vivarium): the journées closed,
    /// and each living mind's since.
    #[must_use]
    pub fn load_weighed(&self) -> LoadWeighed {
        let mut sum = self.load_weighed;
        for mind in self.minds.values() {
            sum.add(mind.load_weighed);
        }
        sum
    }

    /// The things lying `seer` remembers seeing `by` lay or lay onto (a
    /// measure).
    #[must_use]
    pub fn seen_laid_by(&self, seer: BodyId, by: BodyId) -> Vec<ItemId> {
        self.minds
            .get(&seer)
            .map_or_else(Vec::new, |m| m.whose.seen_laid_by(by))
    }

    /// Whether `seer` remembers having seen another lay `item`
    /// (`super::whose`; a measure).
    #[must_use]
    pub fn saw_laid(&self, seer: BodyId, item: ItemId) -> bool {
        self.minds
            .get(&seer)
            .is_some_and(|m| m.whose.another_s(item))
    }

    /// Whether `layer` remembers `item` as a heap of food it laid where
    /// it sleeps (a measure).
    #[must_use]
    pub fn laid_heap(&self, layer: BodyId, item: ItemId) -> bool {
        self.minds.get(&layer).is_some_and(|m| {
            m.handwork
                .laid
                .iter()
                .any(|l| l.item == item && l.food.is_some())
        })
    }

    /// Whether `seer` holds `item` among the food it saw lying, the food
    /// its hunger's answers read (a measure).
    #[must_use]
    pub fn food_known(&self, seer: BodyId, item: ItemId) -> bool {
        self.minds
            .get(&seer)
            .is_some_and(|m| m.food.contains_key(&item))
    }

    /// The weighing at `body`'s last thought, when it weighed there: the
    /// proposer whose answer won and what the winner does first (a
    /// measure: read by no choice).
    #[must_use]
    pub fn last_weighed(&self, body: BodyId) -> Option<(&'static str, &'static str)> {
        self.minds
            .get(&body)
            .and_then(|m| m.weighed)
            .map(|w| (w.step, w.first.kind.name()))
    }

    /// Whether `mouth` is one of those `hand` feeds: its hand gave to it
    /// lately (`super::dependence`, as `super::eaten::asks` reads
    /// those its hand feeds; a measure).
    #[must_use]
    pub fn feeds(&self, hand: BodyId, mouth: BodyId) -> bool {
        self.minds
            .get(&hand)
            .is_some_and(|m| m.dependence.given_to(mouth) > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edges the runs cannot show: all that comes back at one look is
    /// one return, its gap the share missing by quantity, in the one
    /// mechanism's form, what stays where it sleeps and the rest apart;
    /// a thing's gap keeps lot 1's grain; nothing back, nothing written;
    /// and the law's reader of a usual gives the hope: the cautious the
    /// worst lived, the bold the middle, none lived none.
    #[test]
    fn a_return_is_one_finding_by_quantity_read_by_the_law_s_usual() {
        let mut beliefs = expect::Beliefs::default();
        let mut shadow = Shadow::default();
        let mut tally = Found::default();
        let at = Pos::new(4, 9);
        // A great heap whole and a small one gone, where it sleeps; a
        // thing gone, laid at its feet: one return, 600 of 10,500 missing.
        let mut look = Look::default();
        look.back((&mut shadow, &mut tally), (at, true), (10_000, 12_000));
        look.back((&mut shadow, &mut tally), (at, true), (400, 0));
        look.back((&mut shadow, &mut tally), (at, false), (100, 0));
        look.back((&mut shadow, &mut tally), (at, false), (0, 0));
        look.over(&mut beliefs, &mut shadow);
        // Nothing back: nothing written.
        Look::default().over(&mut beliefs, &mut shadow);
        assert_eq!(beliefs.of(Holder::Left).gaps(), [47]);
        assert_eq!(shadow.places, [vec![38], vec![1000]]);
        assert_eq!(shadow.items, [0, 1000, 1000]);
        let found = |whole, less, gone| Found { whole, less, gone };
        assert_eq!(tally, found(1, 0, 2));
        assert_eq!(shadow.returns, found(0, 1, 0));
        // The other holders lived nothing of it.
        for by in Holder::ALL {
            assert!(by == Holder::Left || beliefs.of(by).gaps().is_empty());
        }
        // The usual: the cautious expects its worst, the bold its middle.
        assert_eq!(hope(&[], 50), None);
        assert_eq!(hope(&[0, 1000, 1000], 0), Some(0));
        assert_eq!(hope(&[0, 1000, 0, 0], 100), Some(1000));
        assert_eq!(hope(&[47, 300, 120], 0), Some(700));
        assert_eq!(hope(&[47, 300, 120], 100), Some(880));
    }

    /// The guard of the shadow: no weighing, rank or proposer reads what
    /// it left. Only the one mechanism and this module name its holder,
    /// its tally is written by the hands' look and read here, and the
    /// load's measure reaches nothing but its counters.
    #[test]
    fn no_choice_reads_what_it_left_nor_the_load_measured() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![dir.join("brain.rs")];
        files.extend(
            std::fs::read_dir(dir.join("brain"))
                .expect("the brain's sources")
                .map(|e| e.expect("a file").path()),
        );
        assert!(files.len() > 60, "{}", files.len());
        let count = |text: &str, word: &str| text.matches(word).count();
        for path in files {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let text = std::fs::read_to_string(&path).expect("a source");
            // The holder is named by the mechanism and by this module.
            let holder = ["Holder", "Left"].join("::");
            if !matches!(name.as_str(), "expect.rs" | "heap.rs") {
                assert_eq!(count(&text, &holder), 0, "{name} names the holder");
            }
            // Its tally: declared and born in the mind, written by the
            // hands' look, read by this module's measure.
            let tally = ["left", "found"].join("_");
            let allowed = match name.as_str() {
                "brain.rs" => 2,
                "handwork.rs" => 1,
                _ => 0,
            };
            if name != "heap.rs" {
                assert_eq!(count(&text, &tally), allowed, "{name} reads its tally");
            }
            // The second holder, of what it counted for a far moment.
            let holder = ["Holder", "Counted"].join("::");
            if !matches!(name.as_str(), "expect.rs" | "heap.rs") {
                assert_eq!(count(&text, &holder), 0, "{name} names the holder");
            }
            // What it keeps in shadow beside them: declared and born in
            // the mind, borrowed once by the hands' look to be written,
            // read by this module's measure. The far moments' reading
            // writes it by two calls that return nothing; the reader of
            // a hope is this module's own, private to it.
            let shadow = ["heap", "shadow"].join("_");
            let allowed = match name.as_str() {
                "brain.rs" => 2,
                "handwork.rs" => 1,
                _ => 0,
            };
            if name != "heap.rs" {
                assert_eq!(count(&text, &shadow), allowed, "{name} reads the shadow");
            }
            let written = ["heap", "moments_"].join("::");
            let allowed = usize::from(name == "far.rs") * 2;
            assert_eq!(count(&text, &written), allowed, "{name} writes the moments");
            // The grams remembered of any thing: written and read by
            // the hands' look alone, for the finding.
            let grams = ["laid", "mass_g"].join(".");
            let allowed = usize::from(name == "handwork.rs") * 2;
            assert_eq!(count(&text, &grams), allowed, "{name} reads the grams");
            // The gaps of what it left leave by this module's measure.
            let measure = ["left", "measure"].join("_");
            if name != "heap.rs" {
                assert_eq!(count(&text, &measure), 0, "{name} reads the measure");
            }
            // The load measured: counted in the mind and the brains,
            // noted by the thought (and with it whether an owner's loss
            // decided, D82), never read back.
            let load = ["load", "weighed"].join("_");
            let allowed = match name.as_str() {
                "brain.rs" => 6,
                "rank.rs" => 2,
                "heap.rs" => usize::MAX,
                _ => 0,
            };
            if allowed != usize::MAX {
                assert_eq!(count(&text, &load), allowed, "{name} reads the load");
            }
        }
    }
}
