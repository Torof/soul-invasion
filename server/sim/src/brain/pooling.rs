//! Food pooled at the hearth (D58; « la mise en commun », validated by the
//! project lead on 25 November 2026, with his corrections the same day).
//!
//! **The hearth** (« le foyer », never « le feu ») is everyone who lies
//! down at the camp's evening gathering: the circle of the home's place
//! (D55, amended 24 November 2026). It has **one reserve**, at the camp:
//! heaps of food at one tile, the home of the first who put food there.
//! **A ledger** (the project lead, 25 November 2026: « c'est simplement
//! un bookkeeping »): a heap laid there leaves the world's items for a
//! record the world keeps off the ground ([`Intention::Keep`],
//! [`World::kept`]), which no look reads; it spoils there as food does
//! anywhere (D45); eaten, it feeds the body with no item made; taken
//! away (the hands may), it is an item again. **Heaps** (amended 26
//! November 2026: « 125 noisettes, ce n'est pas 125 fois une noisette
//! mais une fois 125 noisettes »): what is laid joins the record of the
//! same food there that spoils the same journée, so a reserve holds one
//! record a kind of food and journée; it spoils whole at its journée's
//! start, a bite is one of the items it was laid as, and a hand takes a
//! handful of it. The brain remembers which records are
//! the hearth's (giving outside the hearth is not built), and what they
//! hold while the world's records do not change.
//!
//! - **Carrying for its own.** While a body owes its hearth (what it set
//!   out at dawn to gather for it, below), of each gather its own's share,
//!   `owed / (store + owed)`, is carried for the hearth: not its own to
//!   eat on the way. (Decided in the build: the bodies came home at
//!   nightfall with half a day's food and ate it on the way, never holding
//!   the three days of their store, so « beyond its store » alone put next
//!   to nothing down and the young would have starved.)
//! - **Putting down.** Back at its camp (home from the day, or at night),
//!   before it eats, a body puts down there what it carries for its hearth
//!   and what it carries beyond its own store (its stock way, about three
//!   days): one heap a thought, what spoils first first.
//! - **The store counts what is laid at home** (amended 25 November 2026):
//!   a body's store is what it carries **and its share of its hearth's
//!   reserve** (what the reserve holds divided by those who lay down in
//!   its circle at dawn; nothing without a hearth). It gathers until both
//!   reach its stock way and what it owes; at its camp, its store short,
//!   it keeps nothing on itself and lays all it carries down, its arms
//!   free to fetch the rest; its store reached, it keeps its store at most
//!   on itself, as before.
//! - **Eating: taking from the common reserve**, the hearth's own act
//!   (named so 26 November 2026; distinct from the hands' pick-up, which
//!   never touches a store, and from a family's own stash at home, not
//!   built). Hungry at its camp, a body eats from the reserve before
//!   it eats its own, what spoils first first. **The young first** (the
//!   project lead, 25 November 2026): an older body eats there only
//!   what the reserve holds beyond what the young of the hearth (under
//!   `young_first_until_years`, twelve since the life lot of the same day;
//!   sixteen before) can still eat today; a child from `fed_until_years`
//!   to that age only beyond what the younger ones can.
//! - **The hunger bar** (the project lead, 25 November 2026: "avoir très
//!   très faim, mourir de faim et avoir de la nourriture, ça personne ne le
//!   fera jamais, on mange la nourriture"). How hungry a body is, read by
//!   the share of its fat reserve left (its hunger gauge is full for days
//!   before it dies): from `very_hungry_fat_percent` up it is hungry, and
//!   carries home and leaves the young first as above; below, very hungry,
//!   it eats what it carries for its hearth, and from the reserve despite
//!   the young, unless its will keeps it (`keep_percent_by_will`, drawn
//!   once a game day); below `starving_fat_percent`, starving, it eats it,
//!   always. A child the hearth feeds is not concerned: nobody is ahead
//!   of it.
//! - **The young are fed by the hearth** until `fed_until_years`: they do
//!   not gather alone (a weaned child of two gathered for itself).
//! - **What a body sees** (two true perceptions, both approved): at dawn,
//!   at its hearth, the reserve, and the hunger of its own present (its
//!   spouse, its children under sixteen). One that sees its own hungry
//!   and the reserve short gathers for them too, as many days of their
//!   need as it stores for itself, less what the reserve holds: its true
//!   need, not a steer.
//! - **The care for the young's coming days** (the project lead, 25
//!   November 2026, « les jeunes d'abord », a human trait he asked for):
//!   a body past the young's age counts in its own store a share of what
//!   the reserve leaves uncovered of the young of its hearth's next
//!   `care_days` of need. The share is innate, drawn from the run's seed and its id
//!   (`care_percent`), and greater for its own children
//!   (`own_care_percent`). It gathers the greater of the two, never both:
//!   they weigh the same children.
//!
//! Every number is content (`needs.ron`, `pooling`, D30). It rides on the
//! evening circle: without the fire there is no hearth, nothing pooled.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use super::{
    Brains, Content, Decision, Doing, HOME_TILES, HUNGRY, Intention, Mind, News, need_kj_per_day,
};
use crate::content::HungerTier;
use crate::map::{ChunkPos, Pos};
use crate::{Body, BodyId, ItemId, World};

/// The age under which a child is one of its parent's own, whose hunger
/// the parent sees at dawn, in thousandths of a year (as the brain counts
/// it elsewhere): sixteen. Not « the young first » of the hearth, which is
/// the content's `young_first_until_years` (twelve).
const OWN_CHILD_MILLI: u64 = 16_000;

/// Whether food is pooled: the content's section, and the evening circle
/// it rides on.
pub(super) fn on(rules: &Content) -> bool {
    rules.needs.pooling.on() && rules.needs.fire.on()
}

/// Whether `body` is a child fed by its hearth: weaned, younger than the
/// content's `fed_until_years`, and of a hearth: it lay down in its camp's
/// circle last night (before the first dawn, every child is). It does not
/// gather alone. A child that slept away from its camp (lost on its
/// mother's way, out with her) has no hearth that day and fends for itself.
pub(super) fn fed_by_hearth(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    body: &Body,
) -> bool {
    on(rules)
        && hearth_fed(world, rules, reserves, body)
        && (!reserves.dawned
            || reserves
                .young
                .values()
                .any(|young| young.contains(&(body.id(), true))))
}

/// Whether `body` depends on others (D69, step 3): with the dependence
/// count deciding, a carried infant, or one its count says depends
/// ([`super::dependence::Count::depends`], read at nightfall); no age.
/// Without the count, younger than `fallback_milli`, the written age kept
/// for a content that has none.
pub(super) fn depends(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    body: &Body,
    fallback_milli: u64,
) -> bool {
    if rules.needs.dependence.decides() {
        return world.is_infant(body, rules) || reserves.dependent.contains_key(&body.id());
    }
    world.age_milli(body) < fallback_milli
}

/// Whether `body` is a child its hearth feeds by age, past infancy (D58's
/// `fed_until_years`): it does not gather alone and is left in camp. With
/// the dependence count deciding, none (D69, step 3, amended 3 December
/// 2026: being fed is not the voice; one that keeps to a person walks
/// with it and gathers within its sight, [`super::carer`]).
pub(super) fn hearth_fed(
    world: &World,
    rules: &Content,
    _reserves: &Reserves,
    body: &Body,
) -> bool {
    if world.is_infant(body, rules) || rules.needs.dependence.decides() {
        return false;
    }
    rules.needs.pooling.fed(world.age_milli(body))
}

/// Whether `body` is a dependent not carried (D69, step 3): it gives
/// nothing, gathers for nobody, bears no hunger bar; without the count,
/// younger than `fed_until_years`.
pub(super) fn fed_young(world: &World, rules: &Content, reserves: &Reserves, body: &Body) -> bool {
    if rules.needs.dependence.decides() {
        return !world.is_infant(body, rules) && reserves.dependent.contains_key(&body.id());
    }
    rules.needs.pooling.fed(world.age_milli(body))
}

/// Whether `body` may give food to a young one ([`feed_young`]): not an
/// infant, not fed by others ([`fed_young`]); with the dependence count
/// deciding, of an age to mate besides (`life.mate_years`, the law of the
/// body the child's leash already reads for a grown one, D69). **Provisional**
/// (D69, amended 8 December 2026, the project lead: « en attendant pour que
/// ça soit rapide, cette limite… ça devrait être naturel »): without it a
/// weaned toddler that fed itself handed its elder sister 117 mouthfuls in
/// a journée; giving is to come from the giver's care against its own
/// hunger (the objectives plan, lot « young and kin »).
fn may_give(world: &World, rules: &Content, reserves: &Reserves, body: &Body) -> bool {
    if world.is_infant(body, rules) || fed_young(world, rules, reserves, body) {
        return false;
    }
    !rules.needs.dependence.decides()
        || world.age_milli(body) >= u64::from(rules.needs.life.mate_years.0) * 1000
}

/// Whether `body` is fed by others past infancy, the mark of the dawn's
/// list of the young ([`Reserves`]'s `young`): one a grown one seeing it
/// hungry feeds ([`feed_young`]). [`fed_young`], an infant left out (as
/// the age-based mark always left it out).
fn fed_by_others(world: &World, rules: &Content, reserves: &Reserves, body: &Body) -> bool {
    !world.is_infant(body, rules) && fed_young(world, rules, reserves, body)
}

/// Whether `body`, with its own `mind`, is a dependent past infancy by
/// its own count (D69, step 3), as it knows itself this hour; without the
/// count, younger than `fed_until_years`.
pub(super) fn fed_by_own_count(world: &World, rules: &Content, body: &Body, mind: &Mind) -> bool {
    if rules.needs.dependence.decides() {
        return !world.is_infant(body, rules) && mind.dependence.depends(&rules.needs.dependence);
    }
    rules.needs.pooling.fed(world.age_milli(body))
}

/// Whether `body` is among the young who eat first (D58; D69, step 3):
/// with the count deciding, it depends; else younger than
/// `young_first_until_years`.
pub(super) fn young_first(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    body: &Body,
) -> bool {
    if rules.needs.dependence.decides() {
        return depends(world, rules, reserves, body, 0);
    }
    rules.needs.pooling.young_first(world.age_milli(body))
}

/// The camp of a home: its campement's fire, the home of its oldest
/// resident, the circle's and the hearth's key (D55, D58, amended by D64
/// on 2 December 2026); a home no sync has seen yet is its own camp.
pub(super) fn camp_of(reserves: &Reserves, home: Pos) -> Pos {
    reserves.camps.fire_of_home(home).unwrap_or(home)
}

/// One hearth's reserve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Reserve {
    /// The tiles it lies at: the first is where food is laid, its fire
    /// when it was opened or when the fire last moved (D64); the others,
    /// fires it lay at before, while heaps still lie there.
    tiles: Vec<Pos>,
    /// Its heaps: records the world keeps ([`World::kept`]), one by kind
    /// of food and day it spoils (the world joins what is laid to the
    /// heap it matches), read by their ids, never by a scan; each once,
    /// however often taken and laid again.
    items: BTreeSet<ItemId>,
    /// How many times its heaps or its tiles changed here (a heap put,
    /// joined, let go; a tile let go): its own count of changes, beside
    /// the world's of its records ([`Read::holds`]).
    edits: u64,
    /// Its heaps as last read, while its records did not change.
    read: Option<Read>,
}

/// A reserve's heaps as read ([`Reserve::read`]): kept while its records
/// do not change, so that knowing what a reserve holds costs nothing; the
/// heaps that spoil meanwhile, the first of the list, are left out at
/// each look. A change to one heap reads that heap again, in place
/// ([`Reserve::read_again`]), not the others (lesson 4 of the price of a
/// thought, 7 December 2026: every reserve was read whole again at every
/// bite eaten from any of them).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Read {
    /// [`World::kept_changes`] when read, or when last found to hold.
    changes: u64,
    /// [`Reserve::edits`] when read.
    edits: u64,
    /// The chunks its heaps may lie in (on a tile of the reserve or
    /// beside one), each with [`World::kept_changes_in`] when read.
    chunks: Vec<(ChunkPos, u64)>,
    /// Each heap of the reserve when read, by id, with its
    /// [`World::kept_stamp`] then.
    stamps: Vec<(ItemId, Option<u64>)>,
    /// The heaps lying in the reserve, not spoiled when read, what spoils
    /// first first (then by id).
    heaps: Vec<Heap>,
    /// Their kilojoules in all.
    kj: u64,
}

impl Read {
    /// Whether this reading is still what `reserve` holds: nothing changed
    /// in the reserve itself, and nothing in the world's records since, or
    /// none in the chunks its heaps may lie in.
    fn holds(&self, reserve: &Reserve, world: &World) -> bool {
        self.edits == reserve.edits
            && (self.changes == world.kept_changes()
                || self
                    .chunks
                    .iter()
                    .all(|&(chunk, changes)| world.kept_changes_in(chunk) == changes))
    }
}

impl Reserve {
    /// A reserve opened at `tile`, holding nothing yet.
    fn new(tile: Pos) -> Self {
        Self {
            tiles: vec![tile],
            items: BTreeSet::new(),
            edits: 0,
            read: None,
        }
    }

    /// Reads the heaps of the reserve from the world's records.
    fn read(&self, world: &World, rules: &Content) -> Read {
        self.read_with(world, rules, None)
    }

    /// Reads the reserve again after `old`: only the heaps whose records
    /// changed since, or that it holds anew; the others as `old` read them.
    fn read_again(&self, world: &World, rules: &Content, old: &Read) -> Read {
        self.read_with(world, rules, Some(old))
    }

    /// The reading of the reserve: each heap from its record, or as `old`
    /// read it when its record did not change since (the same record, the
    /// same heap, its spoiling told now).
    fn read_with(&self, world: &World, rules: &Content, old: Option<&Read>) -> Read {
        let now = world.tick().0;
        let lies = |h: &Heap| {
            h.at.is_some_and(|at| self.tiles.iter().any(|&t| near(at, t)))
        };
        let mut stamps = Vec::with_capacity(self.items.len());
        let mut heaps = Vec::new();
        for &item in &self.items {
            let stamp = world.kept_stamp(item);
            stamps.push((item, stamp));
            let unchanged = old.and_then(|old| {
                let i = old.stamps.binary_search_by_key(&item, |s| s.0).ok()?;
                (old.stamps[i].1 == stamp)
                    .then(|| old.heaps.iter().find(|h| h.item == item).copied())
            });
            heaps.extend(match unchanged {
                Some(heap) => heap.filter(|h| h.ends > now),
                None => kept_heap(world, rules, item).filter(lies),
            });
        }
        heaps.sort_by_key(|h| (h.ends, h.item));
        Read {
            changes: world.kept_changes(),
            edits: self.edits,
            chunks: self.chunks(world),
            stamps,
            kj: heaps.iter().map(|h| h.kj).sum(),
            heaps,
        }
    }

    /// The chunks its heaps may lie in (on a tile of it or beside one),
    /// with [`World::kept_changes_in`] now.
    fn chunks(&self, world: &World) -> Vec<(ChunkPos, u64)> {
        let mut chunks: Vec<ChunkPos> = self
            .tiles
            .iter()
            .flat_map(|t| {
                [-1, 1].into_iter().flat_map(move |dx| {
                    [-1, 1]
                        .into_iter()
                        .map(move |dy| Pos::new(t.x + dx, t.y + dy).chunk())
                })
            })
            .collect();
        chunks.sort_unstable();
        chunks.dedup();
        chunks
            .into_iter()
            .map(|chunk| (chunk, world.kept_changes_in(chunk)))
            .collect()
    }
}

/// Every hearth's reserve, and the young each hearth saw at dawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Reserves {
    by_camp: BTreeMap<Pos, Reserve>,
    /// Every heap of a reserve, with its camp: found by the heap's number
    /// (lot 2 of the tables, 8 December 2026: a look asks it of each
    /// piece of food it sees).
    camp_of: crate::table::ById<ItemId, Pos>,
    /// The campements (D64): which fire each home is of, and the homes of
    /// each; kept here, beside the reserves keyed by their fires.
    pub(super) camps: crate::campement::Campements,
    /// The young of each hearth at dawn: each, and whether it is fed by
    /// others past infancy ([`fed_young`]: by the dependence count, D69,
    /// step 3; without it, under `fed_until_years`), one a grown one
    /// seeing it hungry feeds ([`feed_young`]). Not whether it keeps to
    /// its camp ([`hearth_fed`], the voice, none under the count): read
    /// for that before 8 December 2026, no young one was ever fed by hand
    /// under the count.
    young: BTreeMap<Pos, Vec<(BodyId, bool)>>,
    /// Whether a dawn has been seen: before it, no circle says who is of a
    /// hearth.
    dawned: bool,
    /// How many lay down in each hearth's circle at dawn: who eats from
    /// its reserve, the divisor of a body's share of it.
    eaters: BTreeMap<Pos, u64>,
    /// The young handed food this turn (step 5): their meal wakes none
    /// of them.
    handed: BTreeSet<BodyId>,
    /// What each body saw each young of a hearth eat at its camp since
    /// dawn, in kilojoules (step 5; amended 1 December 2026, no
    /// telepathy: each counts the meals it saw, never one count for all),
    /// by (who saw, the young).
    young_ate: BTreeMap<(BodyId, BodyId), u64>,
    /// The food a body set out to feed a young one by hand, by the item,
    /// with the giver (the dependence count): the meal it makes is the
    /// giver's gift. Cleared at nightfall.
    pub(super) feeding: BTreeMap<ItemId, BodyId>,
    /// Who depends on others by its dependence count, with its bond (D69,
    /// step 3), read at nightfall ([`super::Brains::see_dependent`]): it
    /// replaces the written ages of who is fed by its hearth (8), eats
    /// first (12), is a parent's own and is grown (16).
    pub(super) dependent: BTreeMap<BodyId, super::dependence::Bond>,
    /// The fires passed to another home of their campement (N2a): the
    /// day, the residents; and the bodies that came to lay food where
    /// they last saw the reserve and found none (a measure).
    pub(super) fire_moves: FireMoves,
    /// The heaps taken from a reserve to eat or to feed, and of them those
    /// not the world's first to spoil there: the meal order believed (a
    /// measure, 3 December 2026).
    pub(super) meal_order: (u64, u64),
}

/// The fires that passed and what the minds made of it (N2a, 3 December
/// 2026): a measure, read by no rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FireMoves {
    /// Each fire passed to another home of its campement: the journée and
    /// how many lived there.
    pub passed: Vec<(u32, u32)>,
    /// Bodies come to lay food where they last saw the reserve, none
    /// there nor in sight.
    pub missed: u64,
    /// Bodies who saw the reserve somewhere else than they last saw it:
    /// from where they stood, or sitting at the circle.
    pub learnt_by_sight: u64,
    /// Of them, at the circle.
    pub learnt_at_circle: u64,
}

/// A heap of a reserve, or carried: its id, where it lies, its energy,
/// the tick it spoils at (the world's, read only to drop a heap gone
/// rotten, a state seen), its food and the tick it was gathered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Heap {
    item: ItemId,
    at: Option<Pos>,
    kj: u64,
    /// Its mass, what is seen of it (N3, K3).
    grams: u64,
    ends: u64,
    material: Option<u16>,
    made: u64,
}

impl Heap {
    /// When `mind` believes it spoils (the whisper line of the meal order,
    /// 3 December 2026): its age as seen (how long ago it was gathered:
    /// fresh or wilting, an evident state) and the keep `mind` believes of
    /// its food (O11). A food whose keep it does not know it believes
    /// spoiling at once: eaten, or laid, first.
    fn believed_end(&self, mind: &Mind, per_day: u64) -> u64 {
        let days = self
            .material
            .and_then(|m| mind.stores.keep(m))
            .map_or(0, |k| u64::from(k.days));
        self.made.saturating_add(days.saturating_mul(per_day))
    }
}

/// Of `heaps`, the one `mind` believes spoils first (then by id): eaten or
/// taken first.
fn believed_first(heaps: &[Heap], mind: &Mind, per_day: u64) -> Option<Heap> {
    heaps
        .iter()
        .min_by_key(|h| (h.believed_end(mind, per_day), h.item))
        .copied()
}

/// The food heap `item` as [`Heap`], unless it is not food or spoiled.
fn heap(world: &World, rules: &Content, item: ItemId) -> Option<Heap> {
    heap_of(world, rules, world.item(item)?)
}

/// The heap `item` of a reserve, kept in its ledger. One taken away is
/// no longer the reserve's, even let fall there again (amended 26
/// November 2026; laid down again, it is).
fn kept_heap(world: &World, rules: &Content, item: ItemId) -> Option<Heap> {
    heap_of(world, rules, world.kept(item)?)
}

/// [`heap`] of an item or a record found.
fn heap_of(world: &World, rules: &Content, found: &crate::Item) -> Option<Heap> {
    let food = rules.material(found.material())?.food?;
    // Spoiled as the world says it (D45; a heap of a store by the
    // journée, D58), read from the item at hand.
    let ends = world.spoils_at(found, rules)?;
    if world.tick().0 >= ends {
        return None;
    }
    Some(Heap {
        item: found.id(),
        at: found.pos(),
        kj: u64::from(food.energy_kj(found.mass_g())),
        grams: u64::from(found.mass_g()),
        ends,
        material: rules
            .materials
            .iter()
            .position(|m| m.id == found.material())
            .and_then(|i| u16::try_from(i).ok()),
        made: found.made().0,
    })
}

/// Whether `here` is the reserve `mind` was walking to from its camp
/// (amended 3 December 2026): standing there it is at its camp, to lay
/// what it carries, whatever the few tiles of its own home.
pub(super) fn at_reserve_walked_to(here: Pos, mind: &Mind) -> bool {
    matches!(mind.doing, Doing::ToReserve(at) if near(at, here))
}

fn near(a: Pos, b: Pos) -> bool {
    (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1
}

impl Reserves {
    /// Its lists that can grow, added to `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("brains/reserves/by_camp", self.by_camp.len());
        inv.add(
            "brains/reserves/heaps",
            self.by_camp.values().map(|r| r.items.len()).sum(),
        );
        inv.add(
            "brains/reserves/tiles",
            self.by_camp.values().map(|r| r.tiles.len()).sum(),
        );
        inv.add("brains/reserves/camp_of", self.camp_of.len());
        inv.add(
            "brains/reserves/young",
            self.young.values().map(Vec::len).sum(),
        );
        inv.add("brains/reserves/eaters", self.eaters.len());
        inv.add("brains/reserves/handed", self.handed.len());
        inv.add("brains/reserves/young_ate", self.young_ate.len());
        inv.add("brains/reserves/feeding", self.feeding.len());
        inv.add("brains/reserves/dependent", self.dependent.len());
        inv.add("events/brains/fire_moves", self.fire_moves.passed.len());
        self.camps.inventory(inv);
    }

    /// A heap taken from a reserve to eat or to feed: `not_the_worlds`
    /// when it is not the world's first to spoil there (a measure).
    fn counted_meal(&mut self, not_the_worlds: bool) {
        self.meal_order.0 += 1;
        self.meal_order.1 += u64::from(not_the_worlds);
    }

    /// The young handed food since the last call (step 5).
    pub(super) fn take_handed(&mut self) -> BTreeSet<BodyId> {
        std::mem::take(&mut self.handed)
    }

    /// The heaps lying in the reserve of `camp`, not spoiled, what spoils
    /// first first (then by id), and their kilojoules in all: from its
    /// last reading while its records did not change
    /// ([`Reserves::refresh`]), else read again.
    fn heaps(&self, world: &World, rules: &Content, camp: Pos) -> (Cow<'_, [Heap]>, u64) {
        let Some(reserve) = self.by_camp.get(&camp) else {
            return (Cow::Borrowed(&[]), 0);
        };
        let now = world.tick().0;
        let fresh = |read: &Read| {
            let gone = read.heaps.partition_point(|h| h.ends <= now);
            let lost: u64 = read.heaps[..gone].iter().map(|h| h.kj).sum();
            (gone, read.kj - lost)
        };
        match &reserve.read {
            Some(read) if read.holds(reserve, world) => {
                let (gone, kj) = fresh(read);
                (Cow::Borrowed(&read.heaps[gone..]), kj)
            }
            old => {
                let mut read = match old {
                    Some(old) => reserve.read_again(world, rules, old),
                    None => reserve.read(world, rules),
                };
                let (gone, kj) = fresh(&read);
                read.heaps.drain(..gone);
                (Cow::Owned(read.heaps), kj)
            }
        }
    }

    /// Reads again the reserves whose reading their records no longer
    /// match, each heap changed only: once after each tick, so that every
    /// look of the turn costs nothing.
    fn refresh(&mut self, world: &World, rules: &Content) {
        let changes = world.kept_changes();
        for reserve in self.by_camp.values_mut() {
            let read = match reserve.read.take() {
                Some(mut read) if read.holds(reserve, world) => {
                    read.changes = changes;
                    read
                }
                Some(old) => reserve.read_again(world, rules, &old),
                None => reserve.read(world, rules),
            };
            reserve.read = Some(read);
        }
    }

    /// What the reserve of `camp` holds, in kilojoules.
    pub(super) fn kj(&self, world: &World, rules: &Content, camp: Pos) -> u64 {
        self.heaps(world, rules, camp).1
    }

    /// What the reserve of `camp` holds as `beliefs` hold what a kilogram
    /// of each food feeds (N3, K3): its heaps seen, each worth what the
    /// body believes.
    pub(super) fn kj_by(
        &self,
        world: &World,
        rules: &Content,
        camp: Pos,
        beliefs: &super::Stores,
    ) -> u64 {
        self.heaps(world, rules, camp)
            .0
            .iter()
            .filter_map(|h| Some(beliefs.kj_of(h.material?, h.grams)))
            .sum()
    }

    /// The camp whose reserve holds `item`, if one does.
    pub(super) fn camp_holding(&self, item: ItemId) -> Option<Pos> {
        self.camp_of.get(&item).copied()
    }

    /// Lets go of the heaps gone (eaten whole, spoiled, taken away) or no
    /// longer lying at their reserve, and of the reserves left empty.
    fn prune(&mut self, world: &World) {
        let camp_of = &mut self.camp_of;
        self.by_camp.retain(|_, reserve| {
            let tiles = &reserve.tiles;
            let (items, before) = (reserve.items.len(), tiles.len());
            let mut used = vec![false; tiles.len()];
            reserve.items.retain(|&item| {
                let at = world.kept(item).and_then(crate::Item::pos);
                let lies = at.and_then(|at| tiles.iter().position(|&t| near(at, t)));
                if let Some(i) = lies {
                    used[i] = true;
                } else {
                    camp_of.remove(&item);
                }
                lies.is_some()
            });
            // A fire it lay at before, with no heap left there, is let go.
            let mut i = 0;
            reserve.tiles.retain(|_| {
                i += 1;
                i == 1 || used[i - 1]
            });
            // Its tiles changed: it is read whole again.
            if reserve.tiles.len() != before {
                reserve.read = None;
            }
            if (reserve.items.len(), reserve.tiles.len()) != (items, before) {
                reserve.edits += 1;
            }
            !reserve.items.is_empty()
        });
    }

    /// Where food is laid at the reserve of `camp`: at its fire (D64).
    /// Where food is laid at the reserve of the fire at `camp`.
    pub(super) fn tile_of(&self, camp: Pos) -> Pos {
        self.tile(camp)
    }

    fn tile(&self, camp: Pos) -> Pos {
        self.by_camp.get(&camp).map_or(camp, |r| r.tiles[0])
    }

    /// The fire `from` moved to `to` (D64): its reserve is now `to`'s, the
    /// food laid next at `to`, the heaps already laid still the hearth's
    /// where they lie; joined to `to`'s own reserve if it has one. All
    /// the moves are read first, so that their order does not matter.
    pub(super) fn rekey(&mut self, moves: &[(Pos, Pos)]) {
        type Taken = (
            Pos,
            Option<Reserve>,
            Option<Vec<(BodyId, bool)>>,
            Option<u64>,
        );
        let taken: Vec<Taken> = moves
            .iter()
            .map(|&(from, to)| {
                (
                    to,
                    self.by_camp.remove(&from),
                    self.young.remove(&from),
                    self.eaters.remove(&from),
                )
            })
            .collect();
        for (to, reserve, young, eaters) in taken {
            if let Some(reserve) = reserve {
                for item in &reserve.items {
                    self.camp_of.insert(*item, to);
                }
                let into = self.by_camp.entry(to).or_insert_with(|| Reserve::new(to));
                if into.tiles[0] != to {
                    into.tiles.insert(0, to);
                }
                for t in reserve.tiles {
                    if !into.tiles.contains(&t) {
                        into.tiles.push(t);
                    }
                }
                into.items.extend(reserve.items);
                into.edits += 1;
                into.read = None;
            }
            if let Some(young) = young {
                self.young.entry(to).or_default().extend(young);
            }
            if let Some(eaters) = eaters {
                *self.eaters.entry(to).or_default() += eaters;
            }
        }
    }

    /// A body's share of its hearth's reserve (D58, amended 25 November
    /// 2026: its store counts what is laid at home): what the reserve of
    /// the hearth of `home` holds, divided by those who lay down in its
    /// circle at dawn; nothing without pooling, or before a dawn saw that
    /// circle.
    pub(super) fn share_kj(&self, world: &World, rules: &Content, home: Pos) -> u64 {
        if !on(rules) {
            return 0;
        }
        let camp = camp_of(self, home);
        let Some(&eaters) = self.eaters.get(&camp) else {
            return 0;
        };
        self.kj(world, rules, camp) / eaters.max(1)
    }

    fn put(&mut self, camp: Pos, tile: Pos, item: ItemId) {
        let reserve = self
            .by_camp
            .entry(camp)
            .or_insert_with(|| Reserve::new(tile));
        reserve.items.insert(item);
        reserve.edits += 1;
        self.camp_of.insert(item, camp);
    }

    /// The record of `item` at a reserve is now held by `into` there
    /// ([`crate::Event::Kept`]): laid, `item` joined the heap `into`, and
    /// the reserve holds the heap, not it; or a hand took a part of the
    /// heap `item` (`taken`), and the rest left is `into`, the reserve's
    /// too (the part taken is followed as a heap taken whole is, till
    /// dawn). A heap another hearth holds stays that hearth's.
    fn joined(&mut self, item: ItemId, into: ItemId, taken: bool) {
        let Some(&camp) = self.camp_of.get(&item) else {
            return;
        };
        if !taken {
            self.camp_of.remove(&item);
        }
        if let Some(reserve) = self.by_camp.get_mut(&camp) {
            reserve.edits += 1;
            if !taken {
                reserve.items.remove(&item);
            }
            if !self.camp_of.contains_key(&into) {
                self.camp_of.insert(into, camp);
                reserve.items.insert(into);
            }
        }
    }

    /// The camps and what each reserve holds, in kilojoules (a measure).
    pub(super) fn all_kj(&self, world: &World, rules: &Content) -> Vec<(Pos, u64)> {
        self.by_camp
            .keys()
            .map(|&camp| (camp, self.kj(world, rules, camp)))
            .collect()
    }
}

/// What a body saw of its hearth's reserve the last time it saw it (D58,
/// the audit of wakes, step 4; the project lead, 26 November 2026: "no
/// telepathy: a person knows what is at the camp when she sees it").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct HearthSeen {
    /// What the reserve held, in kilojoules.
    kj: u64,
    /// How many lay down in its circle at dawn, if a dawn saw it.
    eaters: Option<u64>,
    /// When it saw it, the tick.
    at: u64,
}

/// A body's share of its hearth's reserve as it knows it (D58): with
/// `pooling.hearth_look`, what it saw the last time it saw the reserve,
/// divided by the circle it saw then; believed as seen, nothing projected
/// (spoiled, eaten, laid since). Without, its share now, read from
/// anywhere, the rule before ([`Reserves::share_kj`]).
pub(super) fn known_share_kj(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    mind: &Mind,
) -> u64 {
    if !rules.needs.pooling.hearth_look {
        return reserves.share_kj(world, rules, mind.ways.home);
    }
    if !on(rules) {
        return 0;
    }
    mind.hearth_seen
        .and_then(|seen| seen.eaters.map(|e| seen.kj / e.max(1)))
        .unwrap_or(0)
}

/// Who hands `body` its share at its hearth's pot (D69, amended 3
/// December 2026): its person by its count ([`super::dependence::Count::person`],
/// the one that fed it most directly lately), alive, awake and within
/// `dependence.near_tiles` of it; none else. No age read: a child its
/// mother fed is served by her while she is by it at the meal.
fn server_at_pot(
    world: &World,
    rules: &Content,
    body: BodyId,
    count: &super::dependence::Count,
    need: u64,
) -> Option<BodyId> {
    let here = world.body(body)?.pos();
    let reach = i32::try_from(rules.needs.dependence.near_tiles).unwrap_or(i32::MAX);
    count.person(need).filter(|&p| {
        p != body
            && world.body(p).is_some_and(|b| {
                let c = b.condition();
                c.vitality.points() > 0
                    && !c.asleep
                    && b.carried_by().is_none()
                    && super::within(b.pos(), here, reach)
            })
    })
}

/// A body awake at `here` sees its hearth's reserve when it stands at its
/// camp ([`at_camp`]: within six tiles of its home, or on its home's
/// place), with `pooling.hearth_look` (step 4 of the audit of wakes).
pub(super) fn see_reserve(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    here: Pos,
    mind: &mut Mind,
) {
    if !rules.needs.pooling.hearth_look || !on(rules) || !at_camp(reserves, here, mind) {
        return;
    }
    let camp = camp_of(reserves, mind.ways.home);
    mind.hearth_seen = Some(HearthSeen {
        kj: reserves.kj_by(world, rules, camp, &mind.stores),
        eaters: reserves.eaters.get(&camp).copied(),
        at: world.tick().0,
    });
}

/// Whether a body standing at `here` is at its camp: near its home, or
/// near any home of its campement, its fire's among them (D64; before 2
/// December 2026, on its home's 16-tile place).
pub(super) fn at_camp(reserves: &Reserves, here: Pos, mind: &Mind) -> bool {
    let home = mind.ways.home;
    let near_to =
        |at: Pos| (here.x - at.x).abs() <= HOME_TILES && (here.y - at.y).abs() <= HOME_TILES;
    near_to(home)
        || reserves
            .camps
            .camp_of_home(home)
            .is_some_and(|c| c.homes.iter().any(|&h| near_to(h)))
}

/// What the young ahead of `body` at its hearth can still eat today, in
/// kilojoules: for a body past `young_first_until_years` every young one
/// of the hearth; for a young one past `fed_until_years`, the younger fed
/// by the hearth; for those, nobody.
///
/// With `pooling.young_seen` (step 5 of the audit of wakes; amended 29
/// November 2026: no stomach read, even of the young at its camp), for
/// each a day of its need less what `body` itself saw it eat at the camp
/// since dawn (amended 1 December 2026); without, their stomachs (the
/// control).
fn young_ahead(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    (camp, body): (Pos, &Body),
) -> u64 {
    if fed_young(world, rules, reserves, body) {
        return 0;
    }
    let grown = !young_first(world, rules, reserves, body);
    let seen = rules.needs.pooling.young_seen;
    // A young one dead out of its sight is still ahead of it (B24,
    // amended 2 December 2026: before, its death was known at once,
    // wherever it lay): until it sees it lying, or the next dawn's circle
    // lists the young it sees.
    let dead_unseen = |y: BodyId| {
        world.fallen(y).filter(|fallen| {
            seen && !super::within(
                fallen.pos(),
                body.pos(),
                super::sight_at(world, rules, body.pos()),
            )
        })
    };
    reserves.young.get(&camp).map_or(0, |young| {
        young
            .iter()
            .filter(|&&(y, fed)| y != body.id() && (grown || fed))
            .filter_map(|&(y, _)| {
                world
                    .body(y)
                    .filter(|y| y.condition().vitality.points() > 0)
                    .or_else(|| dead_unseen(y))
            })
            .map(|y| {
                // Seen, a young one's stomach is not read, at the camp or
                // away (D58: "on voit les jeunes, pas leur estomac";
                // amended 29 November 2026, before read exactly at the
                // camp): a day's need less what it was seen to eat.
                if seen {
                    let ate = reserves
                        .young_ate
                        .get(&(body.id(), y.id()))
                        .copied()
                        .unwrap_or(0);
                    need_kj_per_day(rules, y).saturating_sub(ate)
                } else {
                    y.condition().room_j(&rules.needs) / 1000
                }
            })
            .sum()
    })
}

/// A young one of its hearth `id` sees hungry near it, awake (D58, the
/// audit of wakes, step 5: the project lead, "the young are seen, not
/// their stomach"): one its circle saw at dawn, fed by the hearth, not an
/// infant (nursed), within six tiles, its hunger showing, one it `gives`
/// to; the nearest. What room is left in its stomach is not read (no
/// telepathy, amended 1 December 2026): a young one full shows no
/// hunger, and one offered more than it can eat leaves the rest.
fn hungry_young_seen(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    (id, here, camp): (BodyId, Pos, Pos),
    gives: impl Fn(&Body) -> bool,
) -> Option<(BodyId, Pos)> {
    reserves
        .young
        .get(&camp)?
        .iter()
        .filter(|&&(y, fed)| fed && y != id)
        .filter_map(|&(y, _)| world.body(y))
        .filter(|y| {
            let c = y.condition();
            c.vitality.points() > 0
                && !c.asleep
                && c.hunger.points() >= HUNGRY
                && !world.is_infant(y, rules)
                && (y.pos().x - here.x).abs() <= HOME_TILES
                && (y.pos().y - here.y).abs() <= HOME_TILES
                && gives(y)
        })
        .min_by_key(|y| (super::far(y.pos(), here), y.id()))
        .map(|y| (y.id(), y.pos()))
}

/// The next mouthful or handful for the young one is a piece of the same
/// feeding, no new thought (the light brain, lot 3): its body goes on at
/// the next turn ([`super::going::piece`]), or, seeing it cannot, it
/// thinks.
fn feeds_on(mind: &mut Mind) {
    mind.going = Some(super::going::Going::Feed);
    mind.go_on = Some(super::Wake::Hearth);
}

/// Whether [`feed_young`] could decide for `id` now (lot E of the light
/// brain, 6 December 2026), read without deciding: on its way to feed a
/// young one, or a hungry young one of its hearth seen near it, whoever
/// it is. A piece of its hands then gives way to a thought.
pub(super) fn may_feed(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
) -> bool {
    if matches!(mind.doing, Doing::ToFeed(_)) {
        return true;
    }
    if !rules.needs.pooling.young_seen
        || !on(rules)
        || body.condition().asleep
        || !may_give(world, rules, reserves, body)
    {
        return false;
    }
    let camp = camp_of(reserves, mind.ways.home);
    hungry_young_seen(world, rules, reserves, (id, here, camp), |_| true).is_some()
}

/// **Feeding the young** (D58, the audit of wakes, step 5, the project
/// lead's own point on 26 November 2026): awake, grown or past
/// `fed_until_years`, `id` sees a young one of its hearth hungry near it
/// and feeds it: from what it carries, walking to it first; or, at its
/// camp with nothing in hand, it takes a handful from its hearth's
/// reserve for it (the hearth's food, laid back when the young is fed).
/// A perception of the giver, never a wake of the young: the young eats
/// what it is given without a thought of its own. `None`: no young seen
/// hungry, `pooling.young_seen` off, or its own hunger gives way (the
/// hunger bar, [`gives_way`]): then it eats first. With
/// `pooling.giver_care`, the hunger bar no longer decides for the giver:
/// short, it feeds only a young one its care draws it to
/// ([`cares_enough`]).
pub(super) fn feed_young(
    world: &World,
    rules: &Content,
    reserves: &mut Reserves,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
) -> Option<Decision> {
    let pooling = &rules.needs.pooling;
    if !pooling.young_seen
        || !on(rules)
        || body.condition().asleep
        || !may_give(world, rules, reserves, body)
    {
        return None;
    }
    // The hunger bar holds for the giver too (D58, amended 25 November
    // 2026): hungry, and its hunger giving way, it eats; it gives nothing.
    if !pooling.giver_care
        && body.condition().hunger.points() >= HUNGRY
        && gives_way(world, rules, body, mind).is_some()
    {
        return None;
    }
    let short = pooling.giver_care && short_giver(rules, body);
    // Starving, it eats first and gives nothing, even to its own (the
    // project lead, 26 November 2026: his hunger bar kept, its floor at
    // `giver_starving_fat_percent` for the giver).
    if short && fat_left_percent(rules, body) < u64::from(pooling.giver_starving_fat_percent) {
        return None;
    }
    let gives = |young: &Body| !short || cares_enough(world, rules, (body, mind.care), young);
    let camp = camp_of(reserves, mind.ways.home);
    let Some((young, at)) = hungry_young_seen(world, rules, reserves, (id, here, camp), gives)
    else {
        if matches!(mind.doing, Doing::ToFeed(_)) {
            mind.doing = Doing::Nothing;
        }
        return None;
    };
    let decision = |intention| {
        Some(Decision {
            intention,
            why: super::Why::Hunger,
        })
    };
    let target = if let Some(item) = super::carried_food(world, rules, id) {
        if near(at, here) {
            // A mouthful at a time: it looks again at once whether the
            // young is still hungry, and gives another, or lays the rest
            // back (no event of its own follows a meal it gives: without
            // this it stood a mouthful later, the handful in its arms).
            mind.doing = Doing::Nothing;
            feeds_on(mind);
            reserves.handed.insert(young);
            if rules.needs.dependence.on() {
                reserves.feeding.insert(item, id);
            }
            return decision(Intention::Feed {
                body: id,
                young,
                item,
            });
        }
        at
    } else {
        // With no room for food (its load full: an infant carried, a
        // child's small arms), it can take no handful: the world refuses
        // a handful of nothing (fixed 8 December 2026: before, it asked
        // the heap again at every tick, 438 times in a journée on seed 733).
        if !at_camp(reserves, here, mind) || body.food_room_g(&rules.movement) == 0 {
            return None;
        }
        let (heaps, _) = reserves.heaps(world, rules, camp);
        let per_day = world.calendar().ticks_per_day();
        let first = believed_first(&heaps, mind, per_day)?;
        let heap_at = first.at?;
        let not_the_worlds = heaps.first().is_some_and(|h| h.item != first.item);
        drop(heaps);
        if near(heap_at, here) {
            reserves.counted_meal(not_the_worlds);
            // A handful for the young, the hearth's: it thinks again at
            // once, the handful in hand.
            let mass = world.kept(first.item).map_or(0, crate::Item::mass_g);
            let take = u64::from(mass.min(body.food_room_g(&rules.movement)));
            mind.hearth_carried_kj += first.kj * take / u64::from(mass.max(1));
            if let Some(seen) = mind.hearth_seen.as_mut() {
                seen.kj = seen
                    .kj
                    .saturating_sub(first.kj * take / u64::from(mass.max(1)));
            }
            mind.doing = Doing::ToFeed(young);
            feeds_on(mind);
            return decision(Intention::PickUp {
                body: id,
                item: first.item,
            });
        }
        heap_at
    };
    if mind.barred(world, rules, (here, target)) {
        // Its map holds what bars the way there: not by that line.
        if mind.doing == Doing::ToFeed(young) {
            mind.doing = Doing::Nothing;
        }
        return None;
    }
    mind.doing = Doing::ToFeed(young);
    decision(Intention::MoveTo { body: id, target })
}

/// Whether `body` is short as a giver (D58, amended 26 November 2026,
/// `pooling.giver_care`): hungry, or under `giver_short_fat_percent` of
/// its fat reserve left.
fn short_giver(rules: &Content, body: &Body) -> bool {
    body.condition().hunger.points() >= HUNGRY
        || fat_left_percent(rules, body) < u64::from(rules.needs.pooling.giver_short_fat_percent)
}

/// Whether `young` is `body`'s own to go without for: its child, or its
/// child's child, read through the young's parents still in the world
/// (a dead parent's line is not read).
fn own_young(world: &World, body: &Body, young: &Body) -> bool {
    let me = Some(body.id());
    let parents = [young.mother(), young.father()];
    parents.contains(&me)
        || parents
            .into_iter()
            .flatten()
            .filter_map(|p| world.body(p))
            .any(|p| p.mother() == me || p.father() == me)
}

/// **The giver's care** (D58, amended 26 November 2026; the project
/// lead: "an old man who goes without for his grandchildren is a story;
/// an old man who ruins himself for any child of the camp is a defect"):
/// whether `body`, short, feeds `young` this journée. Its care weighs
/// against what going without costs its own body (O20, 4 December 2026,
/// D61's frame; before, its care was the chance of a die): its innate
/// `care` (`care_percent`, drawn for life), its care for its own
/// (`own_care_percent`, at most a hundred) for a child or grandchild of
/// its own, against how deep it has sunk into its short band, in per
/// cent: nothing at `giver_short_fat_percent` of its fat reserve left, a
/// hundred at `giver_kin_only_fat_percent` for another's young, at
/// `giver_starving_fat_percent` for its own; it feeds while its care is
/// more. Under `giver_kin_only_fat_percent`, its own only; under
/// `giver_starving_fat_percent` it is never asked ([`feed_young`] has it
/// eat first).
fn cares_enough(world: &World, rules: &Content, (body, care): (&Body, u8), young: &Body) -> bool {
    let pooling = &rules.needs.pooling;
    let own = own_young(world, body, young);
    let left = fat_left_percent(rules, body);
    if !own && left < u64::from(pooling.giver_kin_only_fat_percent) {
        return false;
    }
    let care = u64::from(care);
    let care = if own {
        (care * u64::from(pooling.own_care_percent) / 100).min(100)
    } else {
        care
    };
    let bottom = if own {
        pooling.giver_starving_fat_percent
    } else {
        pooling.giver_kin_only_fat_percent
    };
    care > band_depth(left, pooling.giver_short_fat_percent, bottom)
}

/// How deep `left` per cent of a fat reserve has sunk into a band from
/// `top` down to `bottom` per cent, in per cent: 0 at or above `top`, 100
/// at or under `bottom`.
fn band_depth(left: u64, top: u32, bottom: u32) -> u64 {
    let (top, bottom) = (u64::from(top), u64::from(bottom));
    if left >= top {
        return 0;
    }
    if top <= bottom || left <= bottom {
        return 100;
    }
    (top - left) * 100 / (top - bottom)
}

/// **Taking from the common reserve** (D58, the hearth's own act, never
/// the hands' pick-up): hungry at its camp, `id` eats from its hearth's
/// reserve before its own,
/// the young first: walks to the heap that spoils first and eats it.
/// `None` when it is not at its camp, the reserve holds nothing it may
/// eat, or it could not reach it today.
///
/// The hunger bar: very hungry and not kept by its will, or starving, it
/// eats from the reserve despite the young ([`gives_way`]), and tells it.
pub(super) fn eat_at_hearth(
    world: &World,
    rules: &Content,
    (reserves, news): (&mut Reserves, &mut Vec<News>),
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
) -> Option<Decision> {
    // At the heap of its hearth's reserve it walked to, it is at its
    // hearth: a heap may still lie at a fire the camp left, beyond its
    // homes (D64; 7 December 2026, seed 512: before, arrived there it was
    // not « at its camp », walked home, was hungry at home and walked back,
    // a thousand walks a journée, 346 body-journées).
    let at_heap = matches!(mind.doing, Doing::ToReserve(at) if near(at, here));
    if !on(rules) || !at_camp(reserves, here, mind) && !at_heap {
        return None;
    }
    let camp = camp_of(reserves, mind.ways.home);
    let (heaps, holds) = reserves.heaps(world, rules, camp);
    if holds == 0 {
        return None;
    }
    // The young first, unless its hunger gives way.
    let despite = if holds <= young_ahead(world, rules, reserves, (camp, body)) {
        Some(gives_way(world, rules, body, mind)?)
    } else {
        None
    };
    // The heap it believes spoils first comes first (before, the world's
    // own spoiling tick: a whisper).
    let first = believed_first(&heaps, mind, world.calendar().ticks_per_day())?;
    let not_the_worlds = heaps.first().is_some_and(|h| h.item != first.item);
    drop(heaps);
    let at = first.at?;
    // Beyond an obstacle its map keeps from here (lot 2 of the mental
    // map, 4 December 2026; before, not again the day its walk there was
    // stopped).
    if mind.barred(world, rules, (here, at)) {
        return None;
    }
    let decision = |intention| {
        Some(Decision {
            intention,
            why: super::Why::Hunger,
        })
    };
    if near(at, here) {
        mind.doing = Doing::Nothing;
        if let Some(tier) = despite {
            news.push(News::HungerBar {
                body: id,
                starving: tier == HungerTier::Starving,
                reserve: true,
                at: world.tick().0,
            });
        }
        reserves.counted_meal(not_the_worlds);
        mind.slot.chooses(super::going::Going::Meal);
        return decision(Intention::Eat {
            body: id,
            item: first.item,
        });
    }
    if mind.doing == Doing::ToReserve(at) && mind.stopped {
        // Stopped short of it: what barred it is kept by its map (lot 2).
        mind.doing = Doing::Nothing;
        return None;
    }
    mind.doing = Doing::ToReserve(at);
    decision(Intention::MoveTo {
        body: id,
        target: at,
    })
}

/// Back at its camp, `id` puts down at its hearth's reserve a heap of
/// what it carries for its hearth or beyond its own store: walks to the
/// reserve, then lays the heap that spoils first among those it can spare
/// (a heap goes when most of it is beyond what it keeps). One heap a
/// thought; it thinks again at once for the next.
pub(super) fn put_down(
    world: &World,
    rules: &Content,
    reserves: &mut Reserves,
    (id, body, night): (BodyId, &Body, bool),
    mind: &mut Mind,
    news: &mut Vec<News>,
) -> Option<Decision> {
    if !on(rules) || body.condition().asleep {
        return None;
    }
    let mut carried: Vec<Heap> = body
        .inventory()
        .filter_map(|item| heap(world, rules, item))
        .collect();
    let total: u64 = carried.iter().map(|h| h.kj).sum();
    // What it keeps, weighed once as it comes home: its store, and of
    // what it gathered for its hearth beyond it, only its own share.
    // What it keeps: its store at most, and never what it carries for
    // its hearth.
    mind.hearth_carried_kj = mind.hearth_carried_kj.min(total);
    // Its store counts what is laid at home (amended 25 November 2026):
    // short of it, it keeps nothing on itself, its arms free to fetch the
    // rest.
    let keep = if store_short(world, rules, reserves, (id, body), mind) {
        0
    } else {
        total
            .saturating_sub(mind.hearth_carried_kj)
            .min(mind.stores.wanted())
    };
    if total <= keep {
        return None;
    }
    // What it believes spoils first goes down first.
    let per_day = world.calendar().ticks_per_day();
    carried.sort_by_key(|h| (h.believed_end(mind, per_day), h.item));
    // A heap goes down when most of it is beyond what it keeps.
    let spare = *carried.iter().find(|h| total - h.kj / 2 >= keep)?;
    let camp = camp_of(reserves, mind.ways.home);
    let here = body.pos();
    // Where it lays food is where it saw the reserve (N2a, 3 December
    // 2026): the reserve in its sight now is seen there; else it walks to
    // where it saw it last, or to its own home, and sees it on the way.
    // Before, it knew at once where the fire had passed.
    let real = reserves.tile(camp);
    if super::within(real, here, super::sight_at(world, rules, here)) {
        if mind.fire_seen.is_some_and(|f| f != real) {
            reserves.fire_moves.learnt_by_sight += 1;
        }
        mind.fire_seen = Some(real);
    }
    let tile = mind.fire_seen.unwrap_or(mind.ways.home);
    if near(tile, here) && tile != real {
        // No reserve where it looked for it, none in sight: it keeps its
        // food until it sees where the fire is (at the evening's circle
        // at the latest).
        mind.fire_seen = None;
        reserves.fire_moves.missed += 1;
        return None;
    }
    let why = if night {
        super::Why::Night
    } else {
        super::Why::Home
    };
    // Beyond an obstacle its map keeps from here (lot 2).
    if !near(tile, here) && mind.barred(world, rules, (here, tile)) {
        return None;
    }
    if near(tile, here) {
        reserves.put(camp, tile, spare.item);
        mind.hearth_put_kj += spare.kj;
        // What it laid is its own when it eats there (D69, step 3).
        if rules.needs.dependence.on() {
            mind.dependence.laid_at_hearth(spare.kj);
        }
        // Its caller of the day sees it lay it, if it stands in sight
        // (D56, amended 1 December 2026).
        if let Some(caller) = mind
            .plan
            .filter(|p| p.act == super::Act::Joined)
            .and_then(|p| p.leader)
            && world.body(caller).is_some_and(|c| {
                !c.condition().asleep
                    && super::within(c.pos(), here, super::sight_at(world, rules, here))
            })
        {
            mind.put_seen_kj += spare.kj;
        }
        if let Some(seen) = mind.hearth_seen.as_mut() {
            // It knows what it laid itself (step 4).
            seen.kj += spare.kj;
        }
        mind.hearth_carried_kj = mind.hearth_carried_kj.saturating_sub(spare.kj);
        // Laying down is held until what it lays is laid (corrected 4
        // December 2026: before, it was done after one heap, stood no
        // longer home at a reserve beyond its home's few tiles, walked
        // home and back to the reserve for the next heap).
        mind.doing = Doing::ToReserve(tile);
        // The next heap is a piece of the same laying down, no new
        // thought (the light brain, lot 3).
        mind.going = Some(super::going::Going::Lay);
        mind.go_on = Some(super::Wake::Hearth);
        news.push(News::PutDown {
            body: id,
            item: spare.item,
            camp,
            kj: spare.kj,
            at: world.tick().0,
        });
        return Some(Decision {
            intention: Intention::Keep {
                body: id,
                item: spare.item,
            },
            why,
        });
    }
    if mind.doing == Doing::ToReserve(tile) && mind.stopped {
        // Stopped short of it: what barred it is kept by its map (lot 2).
        mind.doing = Doing::Nothing;
        return None;
    }
    mind.doing = Doing::ToReserve(tile);
    Some(Decision {
        intention: Intention::MoveTo {
            body: id,
            target: tile,
        },
        why,
    })
}

/// Whether a body's store, measured where a forager keeps it, is short
/// of what it wants (D58, amended 25 November 2026): what it carries and
/// its share of its hearth's reserve, against its stock way and what it
/// owes its hearth. Never without pooling.
pub(super) fn store_short(
    world: &World,
    rules: &Content,
    reserves: &mut Reserves,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
) -> bool {
    on(rules)
        && !fed_by_hearth(world, rules, reserves, body)
        && super::carried_believed(world, rules, id, mind)
            + known_share_kj(world, rules, reserves, mind)
            < mind.stores.wanted() + mind.hearth_owed()
}

/// The share of its fat reserve `body` has left, in per cent: what is
/// left of it (`Condition::reserve_left_j`) against its whole reserve
/// (`Condition::reserve_j`, the content's to its size). 100 with no
/// reserve at all.
pub(super) fn fat_left_percent(rules: &Content, body: &Body) -> u64 {
    let c = body.condition();
    let full = c.reserve_j(&rules.needs);
    if full == 0 {
        return 100;
    }
    c.reserve_left_j(&rules.needs) * 100 / full
}

/// The hunger bar (D58, amended 25 November 2026; the project lead:
/// "quelqu'un qui n'a pas de volonté va manger cette nourriture,
/// quelqu'un qui a beaucoup de volonté va la ramener. Par contre, avoir
/// très très faim, mourir de faim et avoir de la nourriture, ça personne
/// ne le fera jamais"): whether a hungry `body` eats its hearth's food,
/// what it carries for it or what the reserve keeps for the young, and
/// how hungry it is then. By the share of its fat reserve left: hungry,
/// it keeps it (`None`); very hungry, its hunger weighs against its will
/// (O19, 4 December 2026, D61's frame; before, a die on its will drawn
/// once a game day): how deep it has sunk into the very hungry band, in
/// per cent (nothing at `very_hungry_fat_percent`, a hundred at
/// `starving_fat_percent`), against what its will holds
/// (`keep_percent_by_will`); it eats once its hunger is deeper. Starving,
/// it eats it. A child the hearth feeds is not concerned.
pub(super) fn gives_way(
    world: &World,
    rules: &Content,
    body: &Body,
    mind: &Mind,
) -> Option<HungerTier> {
    let pooling = &rules.needs.pooling;
    // A dependent bears no hunger bar (D69, step 3).
    if !on(rules) || fed_by_own_count(world, rules, body, mind) {
        return None;
    }
    let left = fat_left_percent(rules, body);
    match pooling.tier(left) {
        HungerTier::Hungry => None,
        HungerTier::Starving => Some(HungerTier::Starving),
        HungerTier::VeryHungry => {
            let depth = band_depth(
                left,
                pooling.very_hungry_fat_percent,
                pooling.starving_fat_percent,
            );
            (depth >= pooling.keep_percent(mind.will)).then_some(HungerTier::VeryHungry)
        }
    }
}

/// What of `kj` just gathered a body carries for its hearth (D58): while
/// it owes its hearth `owed` beyond its own `store`, its own's share of it,
/// `owed / (store + owed)`, at most what it still owes. The bodies came
/// home at nightfall with half a day's food and ate it on the way, never
/// holding the three days of their store: « beyond its store » alone put
/// nothing down in a trial run, and the children of the hearth would have
/// starved.
fn for_hearth(kj: u64, store: u64, owed: u64) -> u64 {
    let share = u128::from(kj) * u128::from(owed) / u128::from((store + owed).max(1));
    owed.min(u64::try_from(share).unwrap_or(u64::MAX))
}

/// Whether `other` is one of `body`'s own: its spouse (a second wife
/// too, D49), or its child that depends on others (D69, step 3: before,
/// under sixteen; still so without the dependence count).
fn is_own(
    world: &World,
    rules: &Content,
    reserves: &Reserves,
    (body, other): (&Body, &Body),
) -> bool {
    body.spouse() == Some(other.id())
        || other.spouse() == Some(body.id())
        || ((other.mother() == Some(body.id()) || other.father() == Some(body.id()))
            && depends(world, rules, reserves, other, OWN_CHILD_MILLI))
}

impl Brains {
    /// At dawn, each hearth's circle (D55) sees its reserve (D58): who lay
    /// down there sees what it holds and the hunger of its own present,
    /// and sets what it will gather today beyond its own store for them:
    /// its own seen hungry, as many days of their need as it stores for
    /// itself, less the reserve; or, the greater, its care for the young's
    /// uncovered coming days. Who lay down at no hearth saw nothing.
    pub(super) fn see_hearths(
        &mut self,
        world: &World,
        rules: &Content,
        circles: &[(Pos, Vec<BodyId>)],
    ) {
        if !on(rules) {
            return;
        }
        let pooling = &rules.needs.pooling;
        self.reserves.prune(world);
        self.reserves.refresh(world, rules);
        self.reserves.young.clear();
        self.reserves.young_ate.clear();
        self.reserves.eaters.clear();
        self.reserves.dawned = true;
        for mind in self.minds.values_mut() {
            mind.hearth_extra_kj = 0;
            mind.hearth_put_kj = 0;
            mind.put_seen_kj = 0;
        }
        let now = world.tick().0;
        for (camp, present) in circles {
            let camp = *camp;
            let reserve_kj = self.reserves.kj(world, rules, camp);
            let bodies: Vec<&Body> = present.iter().filter_map(|&b| world.body(b)).collect();
            let eaters = u64::try_from(bodies.len()).unwrap_or(u64::MAX);
            self.reserves.eaters.insert(camp, eaters);
            if pooling.hearth_look {
                // The circle sees its reserve (step 4).
                for body in &bodies {
                    if let Some(mind) = self.minds.get_mut(&body.id()) {
                        mind.hearth_seen = Some(HearthSeen {
                            kj: reserve_kj,
                            eaters: Some(eaters),
                            at: now,
                        });
                    }
                }
            }
            let young: Vec<(&Body, u64)> = bodies
                .iter()
                .filter(|b| young_first(world, rules, &self.reserves, b))
                .map(|b| (*b, need_kj_per_day(rules, b)))
                .collect();
            self.reserves.young.insert(
                camp,
                young
                    .iter()
                    .map(|(b, _)| (b.id(), fed_by_others(world, rules, &self.reserves, b)))
                    .collect(),
            );
            let days = u64::from(pooling.care_days);
            let young_need: u64 = young.iter().map(|(_, need)| need * days).sum();
            let uncovered = young_need.saturating_sub(reserve_kj);
            for body in &bodies {
                if fed_young(world, rules, &self.reserves, body) {
                    continue;
                }
                let Some(mind) = self.minds.get_mut(&body.id()) else {
                    continue;
                };
                let own_need = need_kj_per_day(rules, body).max(1);
                let stock = mind.stores.wanted();
                let hungry_own: u64 = bodies
                    .iter()
                    .filter(|o| {
                        o.id() != body.id() && is_own(world, rules, &self.reserves, (body, o))
                    })
                    .filter(|o| o.condition().hunger.points() >= HUNGRY)
                    .map(|o| need_kj_per_day(rules, o) * stock / own_need)
                    .sum();
                let seen = hungry_own.saturating_sub(reserve_kj);
                let cared = if pooling.cares()
                    && !young_first(world, rules, &self.reserves, body)
                    && uncovered > 0
                {
                    let care = u64::from(mind.care);
                    let own_care = (care * u64::from(pooling.own_care_percent) / 100).min(100);
                    let weighed: u64 = young
                        .iter()
                        .map(|(y, need)| {
                            let w = if is_own(world, rules, &self.reserves, (body, y)) {
                                own_care
                            } else {
                                care
                            };
                            need * days * w / 100
                        })
                        .sum();
                    weighed * uncovered / young_need.max(1)
                } else {
                    0
                };
                mind.hearth_extra_kj = seen.max(cared);
                if mind.hearth_extra_kj > 0 {
                    self.news.push(News::SawHearth {
                        body: body.id(),
                        camp,
                        reserve_kj,
                        seen_kj: seen,
                        cared_kj: cared,
                        at: now,
                    });
                }
            }
        }
    }

    /// The camp whose hearth's reserve holds `item`, if one does (D58, for
    /// the vivarium's food balance).
    #[must_use]
    pub fn hearth_holding(&self, item: ItemId) -> Option<Pos> {
        self.reserves.camp_holding(item)
    }

    /// What each hearth's reserve holds now, in kilojoules, by camp (D58,
    /// a measure for the vivarium).
    #[must_use]
    pub fn reserves_kj(&self, world: &World, rules: &Content) -> Vec<(Pos, u64)> {
        self.reserves.all_kj(world, rules)
    }

    /// The camp of the hearth a body whose home is `home` belongs to: its
    /// place's middle, the key of [`Brains::reserves_kj`] (D58, a measure
    /// for the vivarium).
    #[must_use]
    pub fn hearth_camp(&self, home: Pos) -> Pos {
        camp_of(&self.reserves, home)
    }
}

impl Brains {
    /// A meal of `kj` eaten by `body` off `item` counted (the dependence
    /// count, the children's lot, 3 December 2026): handed by one who
    /// fed it, that one's; from the reserve of `camp`, its hearth's as a
    /// whole, never split among those who filled it (D69, step 2, amended
    /// 3 December 2026: the pot is the hearth's, not a person's); else it
    /// fed itself.
    fn count_meal(
        &mut self,
        world: &World,
        rules: &Content,
        (body, item): (BodyId, ItemId),
        camp: Option<Pos>,
        kj: u64,
    ) {
        let dep = &rules.needs.dependence;
        if !dep.on() || !self.minds.contains_key(&body) {
            return;
        }
        let need = world.body(body).map_or(1, |b| need_kj_per_day(rules, b));
        let handed = self
            .reserves
            .feeding
            .get(&item)
            .copied()
            .filter(|&giver| giver != body);
        let Some(mind) = self.minds.get_mut(&body) else {
            return;
        };
        match (handed, camp) {
            (Some(giver), _) => {
                mind.dependence.fed_by(dep, need, giver, kj);
                if let Some(giver) = self.minds.get_mut(&giver) {
                    giver.dependence.gave_to(dep, body, kj);
                }
            }
            (None, Some(_)) => {
                // Served at the pot (D69, amended 3 December 2026, the
                // project lead: the one who hands a child its share at the
                // common pot feeds it, a direct gesture): its person,
                // awake within reach, hands it what the hearth gives
                // beyond what it laid there (a producer serves itself,
                // Kaplan et al. 2000); with nobody to serve it, the hearth
                // as a whole.
                let own = mind
                    .dependence
                    .laid_kj
                    .saturating_sub(mind.dependence.hearth_kj)
                    .min(kj);
                let server = (kj > own)
                    .then(|| server_at_pot(world, rules, body, &mind.dependence, need))
                    .flatten();
                match server {
                    Some(server) => {
                        mind.dependence.fed_by_hearth(own);
                        mind.dependence.fed_by(dep, need, server, kj - own);
                        if let Some(server) = self.minds.get_mut(&server) {
                            server.dependence.gave_to(dep, body, kj - own);
                        }
                    }
                    None => mind.dependence.fed_by_hearth(kj),
                }
            }
            (None, None) => mind.dependence.fed_self(kj),
        }
    }

    /// A young one seen eating `kj` at its camp, standing at `at` (step 5),
    /// by each awake within its sight there (amended 1 December 2026: no
    /// telepathy, each counts the meals it saw).
    fn young_seen_eating(
        &mut self,
        world: &World,
        rules: &Content,
        (young, at): (BodyId, Pos),
        kj: u32,
    ) {
        let sight = super::sight_at(world, rules, at);
        for &seer in self.minds.keys() {
            if world
                .body(seer)
                .is_some_and(|s| !s.condition().asleep && super::within(s.pos(), at, sight))
            {
                *self.reserves.young_ate.entry((seer, young)).or_insert(0) += u64::from(kj);
            }
        }
    }

    /// What the world did to the reserves this tick (D58, measures): the
    /// heaps of a reserve eaten, and those spoiled.
    pub(super) fn hearth_events(
        &mut self,
        events: &[crate::Event],
        world: &World,
        rules: &Content,
    ) {
        if !on(rules) {
            return;
        }
        let at = world.tick().0;
        for event in events {
            if let crate::Event::Kept { item, into, .. } = event
                && item != into
            {
                // Laid and joined to a heap there, or a part of a heap
                // taken: the due below is the heap's hearth's.
                self.reserves
                    .joined(*item, *into, world.item(*item).is_some());
            }
        }
        for event in events {
            match event {
                crate::Event::BodyAte {
                    body,
                    item,
                    energy_kj,
                    ..
                } => {
                    if rules.needs.pooling.young_seen
                        && let (Some(mind), Some(b)) = (self.minds.get(body), world.body(*body))
                        && at_camp(&self.reserves, b.pos(), mind)
                        && self
                            .reserves
                            .young
                            .values()
                            .flatten()
                            .any(|(y, _)| y == body)
                    {
                        self.young_seen_eating(world, rules, (*body, b.pos()), *energy_kj);
                    }
                    let reserve = self.reserves.camp_holding(*item);
                    self.count_meal(world, rules, (*body, *item), reserve, u64::from(*energy_kj));
                    if let Some(camp) = reserve {
                        self.news.push(News::AteAtHearth {
                            body: *body,
                            camp,
                            kj: u64::from(*energy_kj),
                            at,
                        });
                    } else if let Some(mind) = self.minds.get_mut(body)
                        && mind.hearth_meal.is_some()
                    {
                        // Hungry, it ate of what it carried for its hearth
                        // too (amended 29 November 2026, it eats before it
                        // lays): it carries for its hearth no more than it
                        // holds now, its own eaten first; the rest it
                        // still owes.
                        mind.hearth_meal = None;
                        mind.hearth_carried_kj = mind
                            .hearth_carried_kj
                            .min(super::carried_kj(world, rules, *body));
                    }
                }
                crate::Event::Spoiled {
                    item,
                    material,
                    grams,
                    holder: None,
                } => {
                    if let Some(camp) = self.reserves.camp_holding(*item) {
                        let kj = rules
                            .material(material)
                            .and_then(|m| m.food)
                            .map_or(0, |f| u64::from(f.energy_kj(*grams)));
                        self.news.push(News::SpoiledAtHearth { camp, kj, at });
                    }
                }
                crate::Event::Kept { into: item, .. } | crate::Event::ItemAdded { item, .. }
                    if rules.needs.thought.hearth_wakes =>
                {
                    // Food laid at a reserve (kept in its ledger, joined to
                    // a heap there, or what is left of a heap after a
                    // meal; lying on the ground, one taken away let fall
                    // there) wakes nobody (amended 26 November 2026, the
                    // project lead: one goes and looks at the hearth when
                    // hungry): a hungry body thinks by its own wakes. With
                    // `thought.hearth_wakes`, the rule before it: who lives
                    // at that hearth and stands at the camp, awake or
                    // asleep, sees it and thinks again (a hungry child
                    // waiting there, its gauges unmoved, would not, and
                    // starved beside a full reserve in the first trial).
                    if let Some(camp) = self.reserves.camp_holding(*item) {
                        for (id, mind) in &mut self.minds {
                            if camp_of(&self.reserves, mind.ways.home) == camp
                                && world
                                    .body(*id)
                                    .is_some_and(|b| at_camp(&self.reserves, b.pos(), mind))
                            {
                                mind.wake(super::Wake::Hearth);
                            }
                        }
                    }
                }
                crate::Event::WorkStopped {
                    body, gives, grams, ..
                } => {
                    let Some(mind) = self.minds.get_mut(body) else {
                        continue;
                    };
                    let owed = mind.hearth_owed().saturating_sub(mind.hearth_carried_kj);
                    if owed == 0 {
                        continue;
                    }
                    let kj = rules
                        .material(gives)
                        .and_then(|m| m.food)
                        .map_or(0, |f| u64::from(f.energy_kj(*grams)));
                    mind.hearth_carried_kj += for_hearth(kj, mind.stores.wanted(), owed);
                }
                _ => {}
            }
        }
        // What the world did to the stores, read once for the whole turn.
        self.reserves.refresh(world, rules);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{BEARER_CHUNKS, Food, Land, Lru, Placed, Store, decide};
    use super::*;

    #[test]
    fn the_heap_believed_to_spoil_first_comes_first_not_the_worlds() {
        // The whisper line of the meal order (3 December 2026): its age as
        // seen and the keep it believes, not the world's spoiling tick.
        let per_day = 1440;
        let heap = |item: u64, material: u16, made: u64, ends: u64| Heap {
            item: ItemId(item),
            at: None,
            kj: 100,
            grams: 100,
            ends,
            material: Some(material),
            made,
        };
        // The world: the berries (0) spoil before the nuts (1).
        let berries = heap(1, 0, 0, 2 * per_day);
        let nuts = heap(2, 1, 0, 30 * per_day);
        let mut mind = Mind::new(Pos::new(0, 0));
        // Knowing neither keep, it believes both spoil at once: the first
        // by id.
        assert_eq!(
            believed_first(&[nuts, berries], &mind, per_day),
            Some(berries)
        );
        // Believing the berries keep long and the nuts not, it eats the
        // nuts first: its belief, not the world's.
        mind.stores.believing(0, 40);
        mind.stores.believing(1, 3);
        assert_eq!(believed_first(&[berries, nuts], &mind, per_day), Some(nuts));
        // Its belief right, the berries first; an older heap of the same
        // food before a fresher one.
        mind.stores.believing(0, 2);
        mind.stores.believing(1, 30);
        assert_eq!(
            believed_first(&[nuts, berries], &mind, per_day),
            Some(berries)
        );
        let older = heap(3, 1, 0, 30 * per_day);
        let fresher = heap(4, 1, 5 * per_day, 35 * per_day);
        assert_eq!(
            believed_first(&[fresher, older], &mind, per_day),
            Some(older)
        );
    }
    use crate::content::{Fire, Pooling};
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{Gauge, Sex};

    /// The sample content with the fire lit and the hearth's pooling on.
    fn pooled() -> Content {
        let mut rules = Content::sample();
        rules.needs.fire = Fire::placeholders();
        rules.needs.pooling = Pooling::placeholders();
        rules
    }

    /// A field of grass, the camp at (5, 5), a body at each of `at`, each
    /// `years` old, piloted.
    fn field(rules: &Content, bodies: &[(Pos, u64)]) -> (World, Brains, Vec<BodyId>) {
        let map = Map::filled(64, 64, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let year = u64::from(world.calendar().days_per_age_year());
        let ids: Vec<BodyId> = bodies
            .iter()
            .map(|&(at, years)| {
                let id = world.spawn_body(at);
                world.set_birth(id, years * year, Sex::Female);
                id
            })
            .collect();
        world.step(rules, &mut Vec::new());
        let mut brains = Brains::new(7);
        for &id in &ids {
            brains.adopt(&world, rules, id);
        }
        (world, brains, ids)
    }

    fn hungry(world: &mut World, rules: &Content, id: BodyId, points: u32) {
        let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
        body.condition.deficit_j =
            u64::from(points) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        body.condition.hunger = Gauge::at(points);
    }

    fn think(world: &World, rules: &Content, brains: &mut Brains, id: BodyId) -> Option<Decision> {
        think_told(world, rules, brains, id).0
    }

    fn think_told(
        world: &World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
    ) -> (Option<Decision>, Vec<News>) {
        let mut food = Food::default();
        food.refresh(world, rules);
        let (mut bearers, mut shores) = (Placed::new(), Lru::new(BEARER_CHUNKS));
        let (mut memory, mut news) = (Store::new(), Vec::new());
        let mut land = Land {
            groups: &mut BTreeMap::new(),
            bearers: &mut bearers,
            shores: &mut shores,
            laid_food: &mut crate::table::ByChunk::new(),
            food: &mut food,
            memory: &mut memory,
            news: &mut news,
            reserves: &mut brains.reserves,
        };
        let mind = brains.minds.get_mut(&id).unwrap();
        let decision = decide(world, rules, &mut land, id, mind, 7);
        (decision, news)
    }

    #[test]
    fn a_hungry_child_its_hearth_feeds_gathers_as_one_that_feeds_itself() {
        // D69, step 3, amended 3 December 2026: no age written, and being
        // fed is not the voice. The same child of five, in its camp's
        // circle, holding to no person: fed by its hearth or by itself,
        // hungry, it gathers (one that keeps to a person walks with it,
        // [`super::super::carer`]).
        use crate::crops::tests::{body_by, run_to, valley_with};
        for (by_hearth, gathers) in [(true, true), (false, true)] {
            let (mut world, mut rules, _, bramble) = valley_with("bramble");
            rules.needs.fire = Fire::placeholders();
            rules.needs.pooling = Pooling {
                by_count: true,
                fed_until_years: 0,
                ..Pooling::placeholders()
            };
            assert!(rules.needs.dependence.decides());
            run_to(&mut world, &rules, 28);
            let id = body_by(&mut world, &bramble);
            let year = u64::from(world.calendar().days_per_age_year());
            world.set_birth(id, 5 * year, Sex::Female);
            world.step(&rules, &mut Vec::new());
            hungry(&mut world, &rules, id, 70);
            let mut brains = Brains::new(7);
            let at = world.body(id).unwrap().pos();
            brains.adopt_at(&world, &rules, id, at);
            let need = need_kj_per_day(&rules, world.body(id).unwrap());
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.tile_umin = crate::brain::HOUR_UMIN;
            mind.dependence = super::super::DependenceCount::default();
            if by_hearth {
                mind.dependence.fed_by_hearth(need * 8);
            } else {
                mind.dependence.fed_self(need * 8);
            }
            brains.see_dependent(&world, &rules);
            brains.reserves.dawned = true;
            let camp = camp_of(&brains.reserves, brains.minds[&id].ways.home);
            let fed = hearth_fed(&world, &rules, &brains.reserves, world.body(id).unwrap());
            assert!(!fed, "no hearth-fed status under the count");
            brains.reserves.young.insert(camp, vec![(id, fed)]);
            let (mut gathered, mut events) = (false, Vec::new());
            for _ in 0..30 {
                events.clear();
                world.step(&rules, &mut events);
                for (_, d) in brains.think(&world, &rules, &events) {
                    gathered |= matches!(d.intention, Intention::Gather { .. });
                    world.queue(d.intention);
                }
            }
            assert_eq!(gathered, gathers, "fed by its hearth {by_hearth}");
        }
    }

    #[test]
    fn a_hungry_child_under_eight_does_not_gather_one_of_eight_does() {
        use crate::crops::tests::{body_by, run_to, valley_with};
        // Its hearth: none known yet (before the first dawn), lay down in
        // its camp's circle, or slept away from it (lost on its mother's
        // way, 25 November 2026: fed by no hearth, it fends for itself).
        for (years, pooling, circle, gathers) in [
            (5, true, None, false),
            (5, true, Some(true), false),
            (5, true, Some(false), true),
            (5, false, None, true),
            (9, true, Some(true), true),
        ] {
            let (mut world, mut rules, _, bramble) = valley_with("bramble");
            rules.needs.fire = Fire::placeholders();
            rules.needs.pooling = if pooling {
                Pooling::placeholders()
            } else {
                Pooling::default()
            };
            // The written age, without the dependence count (D69, step 3).
            rules.needs.dependence = crate::content::Dependence::default();
            run_to(&mut world, &rules, 28);
            let id = body_by(&mut world, &bramble);
            let year = u64::from(world.calendar().days_per_age_year());
            world.set_birth(id, years * year, Sex::Female);
            world.step(&rules, &mut Vec::new());
            hungry(&mut world, &rules, id, 70);
            let mut brains = Brains::new(7);
            // Its home by the bramble: the walk home weighs every plant
            // alike (the net rate, D53 amended 2 December 2026).
            let at = world.body(id).unwrap().pos();
            brains.adopt_at(&world, &rules, id, at);
            let mind = brains.minds.get_mut(&id).unwrap();
            // A tile of walk takes it a game hour: nearness weighs hard.
            mind.tile_umin = crate::brain::HOUR_UMIN;
            if let Some(lay) = circle {
                brains.reserves.dawned = true;
                if lay {
                    let camp = camp_of(&brains.reserves, brains.minds[&id].ways.home);
                    let fed = rules
                        .needs
                        .pooling
                        .fed(world.age_milli(world.body(id).unwrap()));
                    brains.reserves.young.insert(camp, vec![(id, fed)]);
                }
            }
            let (mut gathered, mut events) = (false, Vec::new());
            for _ in 0..30 {
                events.clear();
                world.step(&rules, &mut events);
                for (_, d) in brains.think(&world, &rules, &events) {
                    gathered |= matches!(d.intention, Intention::Gather { .. });
                    world.queue(d.intention);
                }
            }
            assert_eq!(
                gathered, gathers,
                "{years} years, pooling {pooling}, in its circle {circle:?}"
            );
        }
    }

    #[test]
    fn hungry_at_its_camp_it_eats_from_the_reserve_before_its_own() {
        let rules = pooled();
        let (mut world, mut brains, ids) = field(&rules, &[(Pos::new(5, 5), 30)]);
        let id = ids[0];
        let own = world.spawn_item("berries", 200, Pos::new(5, 5));
        world.queue(Intention::PickUp {
            body: id,
            item: own,
        });
        world.step(&rules, &mut Vec::new());
        assert!(world.body(id).unwrap().inventory().any(|i| i == own));
        let camp = camp_of(&brains.reserves, Pos::new(5, 5));
        let pooled = world.spawn_kept("berries", 200, Pos::new(7, 5));
        brains.reserves.put(camp, Pos::new(7, 5), pooled);
        hungry(&mut world, &rules, id, 70);
        let decision = think(&world, &rules, &mut brains, id).unwrap();
        assert_eq!(
            decision.intention,
            Intention::MoveTo {
                body: id,
                target: Pos::new(7, 5)
            },
            "to the reserve first"
        );
        // Not seen as food lying about: only the hearth's way eats it.
        assert!(!brains.minds[&id].food.contains_key(&pooled));
        // Without pooling it eats its own.
        let mut plain = rules.clone();
        plain.needs.pooling = Pooling::default();
        let decision = think(&world, &plain, &mut brains, id).unwrap();
        assert_eq!(
            decision.intention,
            Intention::Eat {
                body: id,
                item: own
            }
        );
    }

    #[test]
    fn a_bite_from_a_heap_reads_that_heap_again_and_the_reserve_is_as_read_whole() {
        // Lesson 4 of the price of a thought (7 December 2026): a reserve
        // is read again only when its own records change, and then only
        // the heap that changed; what it holds is what a reading of all
        // its heaps finds.
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        let camp = camp_of(&brains.reserves, at);
        let heaps: Vec<ItemId> = [(50_000, at), (200, Pos::new(6, 5)), (100, Pos::new(5, 6))]
            .into_iter()
            .map(|(grams, tile)| {
                let heap = world.spawn_kept("berries", grams, tile);
                brains.reserves.put(camp, at, heap);
                heap
            })
            .collect();
        brains.reserves.refresh(&world, &rules);
        let holds = |brains: &super::super::Brains, world: &World| {
            let reserve = &brains.reserves.by_camp[&camp];
            reserve
                .read
                .as_ref()
                .is_some_and(|r| r.holds(reserve, world))
        };
        assert!(holds(&brains, &world));
        // Food kept at another hearth, far: the world's stores changed,
        // not this reserve's.
        let changes = world.kept_changes();
        world.spawn_kept("berries", 100, Pos::new(at.x + 1000, at.y));
        assert!(world.kept_changes() > changes);
        assert!(holds(&brains, &world), "kept elsewhere, its reading holds");
        // A bite from its first heap.
        hungry(&mut world, &rules, id, 70);
        world.queue(Intention::Eat {
            body: id,
            item: heaps[0],
        });
        world.step(&rules, &mut Vec::new());
        assert!(world.kept(heaps[0]).is_some_and(|h| h.mass_g() < 50_000));
        assert!(!holds(&brains, &world), "eaten from, read again");
        brains.reserves.refresh(&world, &rules);
        let reserve = &brains.reserves.by_camp[&camp];
        let (kept, whole) = (reserve.read.clone().unwrap(), reserve.read(&world, &rules));
        assert_eq!(kept.heaps.len(), 3);
        assert_eq!((kept.heaps, kept.kj), (whole.heaps, whole.kj));
    }

    #[test]
    fn hungry_at_a_heap_of_its_reserve_beyond_its_homes_it_eats_there() {
        // 7 December 2026 (seed 512): a heap of its hearth's reserve lay at
        // a fire the camp had left, beyond its homes; arrived there to eat,
        // it walked home, hungry at home walked back, again and again.
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        let camp = camp_of(&brains.reserves, at);
        let old_fire = Pos::new(at.x + HOME_TILES + 20, at.y);
        let pooled = world.spawn_kept("berries", 200, old_fire);
        brains.reserves.put(camp, old_fire, pooled);
        hungry(&mut world, &rules, id, 70);
        let walk = think(&world, &rules, &mut brains, id).expect("to the reserve");
        assert_eq!(
            walk.intention,
            Intention::MoveTo {
                body: id,
                target: old_fire
            }
        );
        world.teleport(id, old_fire, &rules, &mut Vec::new());
        let meal = think(&world, &rules, &mut brains, id).expect("it eats");
        assert_eq!(
            meal.intention,
            Intention::Eat {
                body: id,
                item: pooled
            },
            "it eats there, no walk home first"
        );
    }

    #[test]
    fn the_young_eat_from_a_short_reserve_first() {
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (at, 5)]);
        let (grown, child) = (ids[0], ids[1]);
        let camp = camp_of(&brains.reserves, at);
        // 100 g of berries, 250 kJ: less than the hungry child can eat.
        let pooled = world.spawn_kept("berries", 100, at);
        brains.reserves.put(camp, at, pooled);
        brains.reserves.young.insert(camp, vec![(child, true)]);
        hungry(&mut world, &rules, grown, 70);
        hungry(&mut world, &rules, child, 70);
        let decision = think(&world, &rules, &mut brains, grown);
        assert!(
            !decision.is_some_and(|d| d.intention
                == Intention::Eat {
                    body: grown,
                    item: pooled
                }),
            "the grown leaves it to the child"
        );
        let decision = think(&world, &rules, &mut brains, child).unwrap();
        assert_eq!(
            decision.intention,
            Intention::Eat {
                body: child,
                item: pooled
            }
        );
        // The child fed, the grown eats from it.
        let c = &mut world
            .bodies
            .iter_mut()
            .find(|b| b.id() == child)
            .unwrap()
            .condition;
        c.deficit_j = 0;
        c.hunger = Gauge::at(0);
        let decision = think(&world, &rules, &mut brains, grown).unwrap();
        assert_eq!(
            decision.intention,
            Intention::Eat {
                body: grown,
                item: pooled
            }
        );
    }

    #[test]
    fn at_its_camp_it_puts_down_what_it_carries_beyond_its_store() {
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        // Two heaps of 750 kJ, 1000 kJ of them gathered for its hearth;
        // its store 500 kJ: it keeps 500 kJ and puts one heap down.
        for _ in 0..2 {
            let item = world.spawn_item("berries", 300, at);
            world.queue(Intention::PickUp { body: id, item });
            world.step(&rules, &mut Vec::new());
        }
        brains.minds.get_mut(&id).unwrap().stores =
            super::super::Stores::wanting(500).knowing(&rules);
        brains.minds.get_mut(&id).unwrap().hearth_extra_kj = 1000;
        brains.minds.get_mut(&id).unwrap().hearth_carried_kj = 1000;
        // Home from its day.
        brains.minds.get_mut(&id).unwrap().doing = Doing::Home;
        let (decision, news) = think_told(&world, &rules, &mut brains, id);
        let decision = decision.unwrap();
        let Intention::Keep { item, .. } = decision.intention else {
            panic!("it puts down: {decision:?}");
        };
        world.queue(decision.intention.clone());
        world.step(&rules, &mut Vec::new());
        // The ledger: the heap left the world's items for a record kept
        // at the reserve, and nothing lies on the ground.
        assert!(world.item(item).is_none(), "no item any more");
        assert_eq!(world.kept(item).map(crate::Item::mass_g), Some(300));
        assert!(world.items_in(at.chunk()).iter().all(|i| i.id() != item));
        let camp = camp_of(&brains.reserves, at);
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 750);
        assert_eq!(brains.reserves.camp_holding(item), Some(camp));
        assert_eq!(
            brains.minds[&id].hearth_owed(),
            250,
            "what it brought counts"
        );
        assert!(
            matches!(news.last(), Some(News::PutDown { kj: 750, .. })),
            "told"
        );
        // What it keeps is its own share: nothing more to put down.
        let decision = think(&world, &rules, &mut brains, id);
        assert!(
            !decision.is_some_and(|d| matches!(d.intention, Intention::Keep { .. })),
            "it keeps its store"
        );
    }

    #[test]
    fn at_a_reserve_beyond_its_home_it_lays_what_it_carries_and_does_not_walk_home_first() {
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        for _ in 0..2 {
            let item = world.spawn_item("berries", 300, at);
            world.queue(Intention::PickUp { body: id, item });
            world.step(&rules, &mut Vec::new());
        }
        // The fire, and its reserve, eight tiles from its home: beyond the
        // few tiles of its home, within its sight.
        let fire = Pos::new(at.x + HOME_TILES + 2, at.y);
        let camp = camp_of(&brains.reserves, at);
        brains.reserves.by_camp.insert(camp, Reserve::new(fire));
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.stores = super::super::Stores::wanting(500).knowing(&rules);
        (mind.hearth_extra_kj, mind.hearth_carried_kj) = (1000, 1000);
        mind.doing = Doing::Home;
        let walk = think(&world, &rules, &mut brains, id).expect("it walks to the reserve");
        assert!(
            matches!(walk.intention, Intention::MoveTo { target, .. } if target == fire),
            "{walk:?}"
        );
        // Arrived at the reserve: it lays its heap there, not a walk home.
        world.teleport(id, fire, &rules, &mut Vec::new());
        brains.minds.get_mut(&id).unwrap().stopped = true;
        let lay = think(&world, &rules, &mut brains, id).expect("it lays");
        assert!(matches!(lay.intention, Intention::Keep { .. }), "{lay:?}");
    }

    #[test]
    fn what_it_lays_down_joins_its_heap_and_a_heap_laid_again_counts_once() {
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        let camp = camp_of(&brains.reserves, at);
        // Two handfuls of the same berries, all for its hearth.
        let items: Vec<ItemId> = (0..2)
            .map(|_| {
                let item = world.spawn_item("berries", 300, at);
                world.queue(Intention::PickUp { body: id, item });
                world.step(&rules, &mut Vec::new());
                item
            })
            .collect();
        brains.minds.get_mut(&id).unwrap().stores =
            super::super::Stores::wanting(0).knowing(&rules);
        brains.minds.get_mut(&id).unwrap().hearth_extra_kj = 1500;
        brains.minds.get_mut(&id).unwrap().hearth_carried_kj = 1500;
        let lay = |world: &mut World, brains: &mut Brains| {
            brains.minds.get_mut(&id).unwrap().doing = Doing::Home;
            let decision = think(world, &rules, brains, id).unwrap();
            assert!(matches!(decision.intention, Intention::Keep { .. }));
            let mut events = Vec::new();
            world.queue(decision.intention);
            world.step(&rules, &mut events);
            brains.hearth_events(&events, world, &rules);
        };
        lay(&mut world, &mut brains);
        lay(&mut world, &mut brains);
        // One heap of the two (the world joins them), the reserve's.
        let heap = items[0];
        assert_eq!(world.kept(heap).map(crate::Item::mass_g), Some(600));
        assert!(world.kept(items[1]).is_none());
        assert_eq!(brains.reserves.by_camp[&camp].items.len(), 1);
        assert_eq!(brains.reserves.camp_holding(heap), Some(camp));
        assert_eq!(brains.reserves.camp_holding(items[1]), None);
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 1500);
        // Taken away, it is no longer there; laid again before dawn, it
        // counts once (twice in the ledger of 25 November 2026).
        let mut events = Vec::new();
        world.queue(Intention::PickUp {
            body: id,
            item: heap,
        });
        world.step(&rules, &mut events);
        brains.hearth_events(&events, &world, &rules);
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 0);
        lay(&mut world, &mut brains);
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 1500);
        assert_eq!(brains.reserves.by_camp[&camp].items.len(), 1);
        // A heap too heavy for the arms: a hand takes a part of it, the
        // rest stays the reserve's.
        let big = world.spawn_kept("berries", 40_000, at);
        brains.reserves.put(camp, at, big);
        let mut events = Vec::new();
        world.queue(Intention::PickUp {
            body: id,
            item: big,
        });
        world.step(&rules, &mut events);
        brains.hearth_events(&events, &world, &rules);
        let taken = world.item(big).map_or(0, crate::Item::mass_g);
        assert!(taken > 0 && taken < 40_000);
        let rest_kj = u64::from(40_000 - taken) * 2500 / 1000;
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 1500 + rest_kj);
        assert_eq!(brains.reserves.camp_holding(big), Some(camp));
    }

    #[test]
    fn its_hands_never_pick_up_from_a_hearth_s_reserve() {
        use super::super::handwork::{self, Deed, HandsTurn, NOTHING};
        use crate::content::Hands;
        use crate::hands::Gesture;
        let mut rules = pooled();
        rules.needs.hands = Hands::placeholders();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        // It knows to pick up berries and carries none; its hearth's
        // reserve holds a heap of them at its feet, another hearth's one
        // beside. It took from its own and laid it back, one take every
        // two ticks: 680 times in a row for an item of 11 g, up to 535,000
        // times a tribe with heaps. Taking from the common reserve is the
        // hearth's own act (eating there), never a pick-up.
        let berries = u16::try_from(
            rules
                .materials
                .iter()
                .position(|m| m.id == "berries")
                .unwrap(),
        )
        .unwrap();
        let own = world.spawn_kept("berries", 2000, at);
        brains.reserves.put(camp_of(&brains.reserves, at), at, own);
        let other = Pos::new(40, 40);
        let theirs = world.spawn_kept("berries", 2000, Pos::new(6, 6));
        brains
            .reserves
            .put(camp_of(&brains.reserves, other), Pos::new(6, 6), theirs);
        brains.minds.get_mut(&id).unwrap().ways.hands.add(Deed {
            gesture: Gesture::PickUp,
            on: berries,
            with: NOTHING,
        });
        let turn = |world: &World, brains: &mut Brains| {
            let mind = brains.minds.get_mut(&id).unwrap();
            handwork::hands_turn(world, &rules, (id, at), mind, (7, &mut Vec::new()))
        };
        assert!(
            matches!(turn(&world, &mut brains), HandsTurn::Free),
            "no reserve is picked up from"
        );
        // Berries lying loose there are picked up as before.
        let loose = world.spawn_item("berries", 100, Pos::new(6, 5));
        assert!(matches!(
            turn(&world, &mut brains),
            HandsTurn::Decide(Some(Decision {
                intention: Intention::PickUp { item, .. },
                ..
            })) if item == loose
        ));
    }

    /// The valley at midday of day 28, blackberries ripe, a fed grown
    /// body born beside a bramble, piloted, `stock` its store; its camp's
    /// circle at dawn held it and `others` more, its hearth's reserve
    /// `reserve_g` grams of berries.
    fn by_the_bramble(
        stock: u64,
        others: usize,
        reserve_g: u32,
    ) -> (World, Content, BodyId, Brains) {
        use crate::crops::tests::{body_by, run_to, valley_with};
        let (mut world, rules, _, bramble) = valley_with("bramble");
        run_to(&mut world, &rules, 28);
        let id = body_by(&mut world, &bramble);
        let mut brains = Brains::new(7);
        // Its home by the bramble (as `near_sighted`): the bramble beside
        // it stays its choice.
        let at = world.body(id).unwrap().pos();
        brains.adopt_at(&world, &rules, id, at);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.tile_umin = crate::brain::HOUR_UMIN;
        mind.stores = super::super::Stores::wanting(stock).knowing(&rules);
        let home = mind.ways.home;
        let camp = camp_of(&brains.reserves, home);
        let mut present = vec![id];
        let year = u64::from(world.calendar().days_per_age_year());
        for _ in 0..others {
            let other = world.spawn_body(home);
            world.set_birth(other, 30 * year, Sex::Female);
            present.push(other);
        }
        if reserve_g > 0 {
            let heap = world.spawn_kept("berries", reserve_g, home);
            brains.reserves.put(camp, home, heap);
        }
        brains.see_hearths(&world, &rules, &[(camp, present)]);
        (world, rules, id, brains)
    }

    /// Runs `ticks` ticks with the brain piloting: its decisions, queued.
    fn live(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        ticks: u64,
    ) -> Vec<(BodyId, Decision)> {
        let (mut decided, mut events) = (Vec::new(), Vec::new());
        for _ in 0..ticks {
            events.clear();
            world.step(rules, &mut events);
            for (body, decision) in brains.think(world, rules, &events) {
                world.queue(decision.intention.clone());
                decided.push((body, decision));
            }
        }
        decided
    }

    #[test]
    fn its_share_is_what_it_saw_of_its_reserve_the_last_time_it_saw_it() {
        // 600 g of berries, 1500 kJ, seen by its circle at dawn.
        let (mut world, mut rules, id, mut brains) = by_the_bramble(1000, 0, 600);
        rules.needs.pooling.hearth_look = true;
        let home = brains.minds[&id].ways.home;
        let camp = camp_of(&brains.reserves, home);
        brains.see_hearths(&world, &rules, &[(camp, vec![id])]);
        let known =
            |b: &Brains, w: &World, r: &Content| known_share_kj(w, r, &b.reserves, &b.minds[&id]);
        assert_eq!(known(&brains, &world, &rules), 1500);
        // Another heap laid while it does not look: the truth moves, not
        // what it knows.
        let heap = world.spawn_kept("berries", 600, home);
        brains.reserves.put(camp, home, heap);
        assert_eq!(brains.reserves.share_kj(&world, &rules, home), 3000);
        assert_eq!(known(&brains, &world, &rules), 1500);
        // Far from its camp it sees nothing of it; at its camp it sees.
        let far = Pos::new(home.x + 40, home.y + 40);
        let mind = brains.minds.get_mut(&id).unwrap();
        see_reserve(&world, &rules, &brains.reserves, far, mind);
        assert_eq!(known(&brains, &world, &rules), 1500);
        let mind = brains.minds.get_mut(&id).unwrap();
        see_reserve(&world, &rules, &brains.reserves, home, mind);
        assert_eq!(known(&brains, &world, &rules), 3000);
        // The rule before reads it from anywhere.
        rules.needs.pooling.hearth_look = false;
        brains.minds.get_mut(&id).unwrap().hearth_seen = None;
        assert_eq!(known(&brains, &world, &rules), 3000);
    }

    #[test]
    fn its_store_counts_its_share_of_its_hearth_s_reserve() {
        // 600 g of berries, 1500 kJ, at the hearth; a store of 1000 kJ.
        for (others, reserve_g, gathers) in [
            // An empty hearth: it gathers its store, as before.
            (0, 0, true),
            // Its share covers its store: it does not gather for it.
            (0, 600, false),
            // One pile for four eaters, 375 kJ each: the hearth's food is
            // not counted whole by each, and it gathers.
            (3, 600, true),
        ] {
            let (mut world, rules, id, mut brains) = by_the_bramble(1000, others, reserve_g);
            let share = brains
                .reserves
                .share_kj(&world, &rules, brains.minds[&id].ways.home);
            assert_eq!(share, u64::from(reserve_g) * 5 / 2 / (others as u64 + 1));
            let decided = live(&mut world, &rules, &mut brains, 30);
            let gathered = decided.iter().any(|(b, d)| {
                *b == id
                    && d.why == super::super::Why::Gather
                    && matches!(d.intention, Intention::Gather { .. })
            });
            assert_eq!(
                gathered, gathers,
                "{others} others, {reserve_g} g: {decided:?}"
            );
        }
    }

    #[test]
    fn with_a_store_twice_as_large_it_brings_home_more_over_days() {
        use crate::crops::tests::{body_by, run_to, valley_with};
        // What a body alone at its hearth, its home by a ripe bramble, lays
        // down there from midday to the next midday, with `stock`.
        let laid = |stock: u64| {
            let (mut world, rules, _, bramble) = valley_with("bramble");
            run_to(&mut world, &rules, 28);
            let id = body_by(&mut world, &bramble);
            let home = world.body(id).unwrap().pos();
            let mut brains = Brains::new(7);
            brains.adopt_at(&world, &rules, id, home);
            let mind = brains.minds.get_mut(&id).unwrap();
            mind.tile_umin = crate::brain::HOUR_UMIN;
            mind.stores = super::super::Stores::wanting(stock).knowing(&rules);
            brains.see_hearths(
                &world,
                &rules,
                &[(camp_of(&brains.reserves, home), vec![id])],
            );
            let day = world.calendar().ticks_per_day();
            live(&mut world, &rules, &mut brains, day);
            brains
                .news()
                .iter()
                .filter_map(|n| match n {
                    News::PutDown { body, kj, .. } if *body == id => Some(*kj),
                    _ => None,
                })
                .sum::<u64>()
        };
        // Its arms hold 1800 kJ of blackberries: a store of 3000 kJ is one
        // armful laid and one carried; twice it, more trips with full arms.
        let once = laid(3000);
        let twice = laid(6000);
        assert!(once > 0 && once < 3000, "once {once}");
        assert!(twice > once, "twice {twice} against once {once}");
    }

    #[test]
    fn at_its_camp_short_of_its_store_it_lays_down_all_it_carries() {
        let rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30)]);
        let id = ids[0];
        let item = world.spawn_item("berries", 300, at);
        world.queue(Intention::PickUp { body: id, item });
        world.step(&rules, &mut Vec::new());
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, vec![id])]);
        // 750 kJ carried, a store of 1000 kJ: short, it lays it down, though
        // its store alone would have kept it on itself.
        brains.minds.get_mut(&id).unwrap().stores =
            super::super::Stores::wanting(1000).knowing(&rules);
        let decision = think(&world, &rules, &mut brains, id).unwrap();
        assert!(
            matches!(decision.intention, Intention::Keep { item: kept, .. } if kept == item),
            "it lays it down: {decision:?}"
        );
        // A store of 500 kJ: reached by what it carries, it keeps it.
        brains.minds.get_mut(&id).unwrap().stores =
            super::super::Stores::wanting(500).knowing(&rules);
        let decision = think(&world, &rules, &mut brains, id);
        assert!(
            !decision.is_some_and(|d| matches!(d.intention, Intention::Keep { .. })),
            "it keeps its store"
        );
    }

    #[test]
    fn what_it_gathers_for_its_own_is_carried_for_them() {
        // Owing its hearth as much as its store: half of each gather.
        assert_eq!(for_hearth(1000, 30_000, 30_000), 500);
        // Never more than it still owes.
        assert_eq!(for_hearth(100_000, 30_000, 2_000), 2_000);
        assert_eq!(for_hearth(1000, 30_000, 0), 0);
    }

    /// A grown body at its camp carrying two handfuls of berries, 1500 kJ,
    /// all of it for its hearth, home from its day, `points` hungry.
    fn home_with_its_hearth_s_food(rules: &Content, points: u32) -> (World, Brains, BodyId) {
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(rules, &[(at, 30)]);
        let id = ids[0];
        for _ in 0..2 {
            let item = world.spawn_item("berries", 300, at);
            world.queue(Intention::PickUp { body: id, item });
            world.step(rules, &mut Vec::new());
        }
        hungry(&mut world, rules, id, points);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.stores = super::super::Stores::wanting(0).knowing(rules);
        mind.hearth_extra_kj = 1500;
        mind.hearth_carried_kj = 1500;
        mind.doing = Doing::Home;
        (world, brains, id)
    }

    /// Thinks and acts, home from its day, until the body lays nothing
    /// more nor eats (twelve thoughts at most): the gestures it chose, in
    /// order, `e` an eating, `k` a heap laid.
    fn eat_or_lay(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        id: BodyId,
    ) -> Vec<char> {
        let mut done = Vec::new();
        for _ in 0..12 {
            let Some(decision) = think(world, rules, brains, id) else {
                break;
            };
            match decision.intention {
                Intention::Eat { .. } => done.push('e'),
                Intention::Keep { .. } => done.push('k'),
                _ => break,
            }
            let mut events = Vec::new();
            world.queue(decision.intention);
            world.step(rules, &mut events);
            brains.hearth_events(&events, world, rules);
            brains.minds.get_mut(&id).unwrap().doing = Doing::Home;
        }
        done
    }

    /// The fire passed to another home (D64): the reserve is the new
    /// fire's, its heaps still the hearth's where they lie, the next food
    /// laid at the new fire; joined to a reserve already there.
    #[test]
    fn a_reserve_follows_its_fire_and_keeps_its_heaps_where_they_lie() {
        let rules = pooled();
        let (old, new, other) = (Pos::new(5, 5), Pos::new(12, 5), Pos::new(30, 5));
        let (mut world, mut brains, _) = field(&rules, &[(old, 30), (new, 30)]);
        let heap = world.spawn_kept("berries", 200, old);
        brains.reserves.put(old, old, heap);
        let theirs = world.spawn_kept("berries", 300, other);
        brains.reserves.put(other, other, theirs);
        let before = brains.reserves.kj(&world, &rules, old);
        assert!(before > 0);
        brains.reserves.rekey(&[(old, new)]);
        assert_eq!(brains.reserves.kj(&world, &rules, old), 0);
        assert_eq!(brains.reserves.kj(&world, &rules, new), before);
        assert_eq!(brains.reserves.tile(new), new);
        assert_eq!(brains.reserves.camp_holding(heap), Some(new));
        // Fused into another's fire: both heaps its own.
        let both = before + brains.reserves.kj(&world, &rules, other);
        brains.reserves.rekey(&[(new, other)]);
        assert_eq!(brains.reserves.kj(&world, &rules, other), both);
        assert_eq!(brains.reserves.tile(other), other);
    }

    /// N2a (3 December 2026): it lays food where it saw the reserve; come
    /// where it saw it last and finding none in sight, it keeps its food;
    /// with the reserve in sight it learns where it is and lays it there.
    #[test]
    fn it_lays_food_where_it_saw_the_reserve_and_learns_where_the_fire_went() {
        let rules = pooled();
        let map = Map::filled(512, 16, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let id = world.spawn_body(Pos::new(5, 5));
        let year = u64::from(world.calendar().days_per_age_year());
        world.set_birth(id, 30 * year, Sex::Female);
        world.step(&rules, &mut Vec::new());
        let mut brains = Brains::new(7);
        brains.adopt_at(&world, &rules, id, Pos::new(5, 5));
        let item = world.spawn_item("berries", 300, Pos::new(5, 5));
        world.queue(Intention::PickUp { body: id, item });
        world.step(&rules, &mut Vec::new());
        let sight = super::super::sight_at(&world, &rules, Pos::new(5, 5));
        // The fire passed far beyond its sight; it saw it last here.
        let far = Pos::new(5 + 3 * sight + 10, 5);
        assert!(far.x < 512, "the field is wide enough");
        let camp = camp_of(&brains.reserves, Pos::new(5, 5));
        // Its campement's reserve is now laid at the fire's new place.
        brains.reserves.by_camp.insert(camp, Reserve::new(far));
        let mind = brains.minds.get_mut(&id).unwrap();
        (mind.stores, mind.hearth_carried_kj) =
            (super::super::Stores::wanting(0).knowing(&rules), 750);
        mind.fire_seen = Some(Pos::new(5, 5));
        let body = world.body(id).unwrap().clone();
        let lay = |world: &World, brains: &mut Brains| {
            let mind = brains.minds.get_mut(&id).unwrap();
            put_down(
                world,
                &rules,
                &mut brains.reserves,
                (id, &body, false),
                mind,
                &mut Vec::new(),
            )
        };
        // The reserve is not where it saw it: nothing laid, it keeps it.
        let none = lay(&world, &mut brains);
        assert!(none.is_none(), "{none:?}");
        assert_eq!(brains.reserves.fire_moves.missed, 1);
        assert_eq!(brains.minds[&id].fire_seen, None);
        // Standing where the reserve is in its sight, it sees it there and
        // walks to lay its food.
        let near = Pos::new(far.x - 2, 5);
        world.teleport(id, near, &rules, &mut Vec::new());
        let body = world.body(id).unwrap().clone();
        let mind = brains.minds.get_mut(&id).unwrap();
        let walk = put_down(
            &world,
            &rules,
            &mut brains.reserves,
            (id, &body, false),
            mind,
            &mut Vec::new(),
        );
        assert!(
            matches!(walk.map(|d| d.intention), Some(Intention::MoveTo { target, .. }) if target == brains.reserves.tile(far)),
        );
        assert_eq!(brains.minds[&id].fire_seen, Some(brains.reserves.tile(far)));
    }

    #[test]
    fn hungry_at_its_camp_it_eats_what_it_carries_before_it_lays_the_rest() {
        let rules = pooled();
        let (mut world, mut brains, id) = home_with_its_hearth_s_food(&rules, 60);
        let done = eat_or_lay(&mut world, &rules, &mut brains, id);
        assert_eq!(done.first(), Some(&'e'), "it eats first: {done:?}");
        assert!(done.contains(&'k'), "then it lays the rest: {done:?}");
        let k = done.iter().position(|&g| g == 'k').unwrap();
        assert!(
            done[k..].iter().all(|&g| g == 'k'),
            "no meal after: {done:?}"
        );
        // Fed, it laid all it still held; what it ate it owes again.
        let held = super::super::carried_kj(&world, &rules, id);
        let camp = camp_of(&brains.reserves, Pos::new(5, 5));
        let laid = brains.reserves.kj(&world, &rules, camp);
        assert_eq!(held, 0, "nothing kept");
        assert!(laid > 0 && laid < 1500, "laid what was left: {laid}");
        assert!(world.body(id).unwrap().condition().hunger.points() < HUNGRY);
        assert_eq!(brains.minds[&id].hearth_owed(), 1500 - laid);
    }

    #[test]
    fn fed_at_its_camp_it_lays_all_it_carries_for_its_hearth() {
        let rules = pooled();
        let (mut world, mut brains, id) = home_with_its_hearth_s_food(&rules, 10);
        let done = eat_or_lay(&mut world, &rules, &mut brains, id);
        assert_eq!(done, vec!['k', 'k'], "it lays both, eats none");
        let camp = camp_of(&brains.reserves, Pos::new(5, 5));
        assert_eq!(brains.reserves.kj(&world, &rules, camp), 1500);
        assert_eq!(super::super::carried_kj(&world, &rules, id), 0);
        assert_eq!(brains.minds[&id].hearth_owed(), 0);
    }

    #[test]
    fn a_hungry_child_waiting_at_the_camp_eats_what_is_put_down() {
        // Food laid at the reserve wakes nobody (amended 26 November
        // 2026): the child eats it at its own next wake (a gauge past a
        // threshold, dawn, dusk); with `thought.hearth_wakes`
        // (`--wake-all`), as soon as it is laid.
        for wakes in [false, true] {
            let mut rules = pooled();
            rules.needs.thought.hearth_wakes = wakes;
            assert_eq!(
                put_down_for_a_waiting_child(&rules),
                (wakes, true),
                "hearth_wakes {wakes}"
            );
        }
    }

    #[test]
    fn what_the_reserve_keeps_for_the_young_reads_no_stomach_of_those_seen() {
        let at = Pos::new(5, 5);
        for seen in [false, true] {
            let mut rules = pooled();
            rules.needs.pooling.young_seen = seen;
            let away = Pos::new(50, 50);
            let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (at, 5), (away, 5)]);
            let camp = camp_of(&brains.reserves, at);
            brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
            for &child in &ids[1..] {
                hungry(&mut world, &rules, child, 70);
            }
            let room = |id| world.body(id).unwrap().condition().room_j(&rules.needs) / 1000;
            let need = need_kj_per_day(&rules, world.body(ids[2]).unwrap());
            let grown = world.body(ids[0]).unwrap();
            let ahead = young_ahead(&world, &rules, &brains.reserves, (camp, grown));
            // Seen, no stomach is read, at the camp or away (amended 29
            // November 2026): a day of its need each, nothing seen eaten.
            let expected = if seen {
                need_kj_per_day(&rules, world.body(ids[1]).unwrap()) + need
            } else {
                room(ids[1]) + room(ids[2])
            };
            assert_eq!(ahead, expected, "young_seen {seen}");
        }
    }

    #[test]
    fn a_young_one_dead_out_of_sight_is_still_ahead_until_seen_lying() {
        // B24 (amended 2 December 2026): its death is not known at once.
        let mut rules = pooled();
        rules.needs.pooling.young_seen = true;
        rules.movement.sight_tiles.insert(Terrain::Grass, 10);
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (at, 5)]);
        let (grown, child) = (ids[0], ids[1]);
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        let need = need_kj_per_day(&rules, world.body(child).unwrap());
        world.teleport(child, Pos::new(50, 50), &rules, &mut Vec::new());
        world.die(child, crate::Death::Starved, &rules, &mut Vec::new());
        assert!(world.body(child).is_none());
        let ahead = |world: &World| {
            young_ahead(
                world,
                &rules,
                &brains.reserves,
                (camp, world.body(grown).unwrap()),
            )
        };
        assert_eq!(ahead(&world), need, "dead out of its sight");
        world.teleport(grown, Pos::new(48, 50), &rules, &mut Vec::new());
        assert_eq!(ahead(&world), 0, "seen lying");
    }

    #[test]
    fn a_young_one_is_seen_hungry_by_its_hunger_not_its_stomach() {
        // No telepathy (amended 1 December 2026): the giver sees the
        // hunger the young one shows, never the room left in its stomach.
        let mut rules = pooled();
        rules.needs.pooling.young_seen = true;
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(6, 5), 5)]);
        let (grown, child) = (ids[0], ids[1]);
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        // It shows hunger, though its stomach has no room left today.
        let b = world.bodies.iter_mut().find(|b| b.id() == child).unwrap();
        b.condition.hunger = Gauge::at(70);
        b.condition.deficit_j = 0;
        assert_eq!(b.condition.room_j(&rules.needs), 0);
        let seen = hungry_young_seen(&world, &rules, &brains.reserves, (grown, at, camp), |_| {
            true
        });
        assert_eq!(seen.map(|s| s.0), Some(child), "its hunger is what is seen");
        // Showing none, it is not seen hungry.
        let b = world.bodies.iter_mut().find(|b| b.id() == child).unwrap();
        b.condition.hunger = Gauge::at(0);
        let seen = hungry_young_seen(&world, &rules, &brains.reserves, (grown, at, camp), |_| {
            true
        });
        assert_eq!(seen, None);
    }

    #[test]
    fn each_counts_only_the_meals_of_the_young_it_saw() {
        // No telepathy (amended 1 December 2026): one asleep when a young
        // one ate at the camp did not see it, and still counts its whole
        // day.
        let mut rules = pooled();
        rules.needs.pooling.young_seen = true;
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) =
            field(&rules, &[(at, 30), (Pos::new(7, 5), 30), (at, 5)]);
        let (by, away, child) = (ids[0], ids[1], ids[2]);
        world
            .bodies
            .iter_mut()
            .find(|b| b.id() == away)
            .unwrap()
            .condition
            .asleep = true;
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        let item = ItemId(999);
        let ate = crate::Event::BodyAte {
            body: child,
            item,
            material: "berries".to_owned(),
            grams: 100,
            energy_kj: 300,
        };
        brains.hearth_events(&[ate], &world, &rules);
        let need = need_kj_per_day(&rules, world.body(child).unwrap());
        let ahead = |id| {
            young_ahead(
                &world,
                &rules,
                &brains.reserves,
                (camp, world.body(id).unwrap()),
            )
        };
        assert_eq!(ahead(by), need - 300, "seen eating");
        assert_eq!(ahead(away), need, "asleep, it saw nothing");
    }

    #[test]
    fn a_starving_giver_eats_first() {
        let mut rules = pooled();
        rules.needs.pooling.young_seen = true;
        let at = Pos::new(5, 5);
        for starving in [false, true] {
            let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(6, 5), 5)]);
            let (grown, child) = (ids[0], ids[1]);
            brains.see_hearths(
                &world,
                &rules,
                &[(camp_of(&brains.reserves, at), ids.clone())],
            );
            let item = world.spawn_item("berries", 400, at);
            world.queue(Intention::PickUp { body: grown, item });
            world.step(&rules, &mut Vec::new());
            hungry(&mut world, &rules, child, 70);
            hungry(&mut world, &rules, grown, 60);
            if starving {
                // A tenth of its fat left: its hunger gives way.
                let b = world.bodies.iter_mut().find(|b| b.id() == grown).unwrap();
                b.condition.deficit_j = b.condition.reserve_j(&rules.needs) * 9 / 10;
            }
            let body = world.body(grown).unwrap();
            let mind = brains.minds.get_mut(&grown).unwrap();
            let gives = feed_young(
                &world,
                &rules,
                &mut brains.reserves,
                (grown, body, at),
                mind,
            );
            assert_eq!(
                gives
                    .as_ref()
                    .is_some_and(|d| matches!(d.intention, Intention::Feed { .. })),
                !starving,
                "starving {starving}: {gives:?}"
            );
        }
    }

    /// Whether a grown one of `care`, `hunger` points and `fat_left` per
    /// cent of its fat reserve gives a mouthful to a hungry child, a
    /// stranger (`kin` 0), its child (1) or its grandchild (2), with
    /// `giver_care`.
    fn gives_to(care: u8, kin: u8, hunger: u32, fat_left: u64) -> bool {
        let mut rules = pooled();
        rules.needs.pooling.young_seen = true;
        rules.needs.pooling.giver_care = true;
        let at = Pos::new(5, 5);
        let bodies = [(at, 50), (Pos::new(6, 5), 5), (Pos::new(40, 40), 25)];
        let (mut world, mut brains, ids) = field(&rules, &bodies);
        let (grown, child, parent) = (ids[0], ids[1], ids[2]);
        match kin {
            1 => world.set_parents(child, Some(grown), None),
            2 => {
                world.set_parents(parent, Some(grown), None);
                world.set_parents(child, Some(parent), None);
            }
            _ => {}
        }
        brains.see_hearths(
            &world,
            &rules,
            &[(camp_of(&brains.reserves, at), vec![grown, child])],
        );
        let item = world.spawn_item("berries", 400, at);
        world.queue(Intention::PickUp { body: grown, item });
        world.step(&rules, &mut Vec::new());
        hungry(&mut world, &rules, child, 70);
        hungry(&mut world, &rules, grown, hunger);
        if fat_left < 100 {
            let b = world.bodies.iter_mut().find(|b| b.id() == grown).unwrap();
            b.condition.deficit_j = b.condition.reserve_j(&rules.needs) * (100 - fat_left) / 100;
        }
        let body = world.body(grown).unwrap();
        let mind = brains.minds.get_mut(&grown).unwrap();
        mind.care = care;
        let gives = feed_young(
            &world,
            &rules,
            &mut brains.reserves,
            (grown, body, at),
            mind,
        );
        gives.is_some_and(|d| matches!(d.intention, Intention::Feed { .. }))
    }

    #[test]
    fn a_short_giver_gives_as_its_care_says() {
        // The project lead, 26 November 2026: "an old man who goes
        // without for his grandchildren is a story; an old man who ruins
        // himself for any child of the camp is a defect."
        // (care, kin, hunger, fat left %, gives)
        let cases = [
            // Not short: it gives, whatever its care.
            (0, 0, 0, 100, true),
            // Hungry: its care decides for a stranger's child.
            (0, 0, 60, 100, false),
            (100, 0, 60, 100, true),
            // Under a quarter of its fat: never for a stranger's child.
            (100, 0, 60, 20, false),
            // Its own: its care doubled.
            (50, 1, 60, 20, true),
            (50, 2, 60, 20, true),
            (0, 1, 60, 20, false),
            // Starving, under 15 %: it eats first, even its own waits (the
            // lead's hunger bar: "on mange la nourriture").
            (100, 1, 60, 10, false),
            (100, 2, 60, 10, false),
        ];
        for (care, kin, hunger, fat_left, gives) in cases {
            assert_eq!(
                gives_to(care, kin, hunger, fat_left),
                gives,
                "care {care}, kin {kin}, hunger {hunger}, fat left {fat_left}"
            );
        }
    }

    #[test]
    fn a_hungry_child_waiting_at_the_camp_is_seen_and_fed() {
        // The young are seen, not their stomach (step 5 of the audit of
        // wakes): the grown one coming home sees the child hungry and
        // feeds it what she carries, at once, no wake of the child's.
        for seen in [false, true] {
            let mut rules = pooled();
            rules.needs.pooling.young_seen = seen;
            let at = Pos::new(5, 5);
            let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(7, 6), 5)]);
            let (grown, child) = (ids[0], ids[1]);
            brains.see_hearths(
                &world,
                &rules,
                &[(camp_of(&brains.reserves, at), ids.clone())],
            );
            let item = world.spawn_item("berries", 1000, at);
            world.queue(Intention::PickUp { body: grown, item });
            world.step(&rules, &mut Vec::new());
            hungry(&mut world, &rules, child, 90);
            // It waits, its hunger already known to it: nothing wakes it.
            let past = super::super::pasts(&world, &rules, child, false);
            let child_mind = brains.minds.get_mut(&child).unwrap();
            (child_mind.due, child_mind.wake_at, child_mind.past) = (false, None, past);
            brains
                .minds
                .get_mut(&grown)
                .unwrap()
                .wake(crate::brain::Wake::Other);
            let (mut events, mut fed, mut thought) = (Vec::new(), false, false);
            for _ in 0..100 {
                events.clear();
                world.step(&rules, &mut events);
                fed |= events.iter().any(|e| {
                    matches!(e, crate::Event::BodyAte { body, item: i, .. } if *body == child && *i == item)
                });
                for (b, d) in brains.think(&world, &rules, &events) {
                    thought |= b == child;
                    world.queue(d.intention);
                }
            }
            assert_eq!(fed, seen, "young_seen {seen}: fed from her hands");
            assert!(!thought, "the child thought nothing of it");
            // A mouthful after another, until it is no longer hungry.
            let after = world.body(child).unwrap().condition().hunger.points();
            assert_eq!(after < HUNGRY, seen, "young_seen {seen}: hunger {after}");
        }
    }

    #[test]
    fn a_mother_feeds_her_hungry_child_that_keeps_to_her() {
        // D58's feeding of the young under the dependence count (D69, step
        // 3): the child fed by others is one a grown one seeing it hungry
        // feeds, whether or not it keeps to its camp. Before 8 December
        // 2026 the dawn read the voice's status (`hearth_fed`, none under
        // the count) and no young one was ever fed by hand.
        let mut rules = pooled();
        rules.needs.pooling = Pooling {
            by_count: true,
            fed_until_years: 0,
            young_seen: true,
            ..Pooling::placeholders()
        };
        rules.needs.dependence = crate::content::Dependence {
            days: 8,
            near_tiles: 2,
            people: 4,
            keeps_to_permille: 500,
            ..crate::content::Dependence::default()
        };
        assert!(rules.needs.dependence.decides());
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(7, 6), 4)]);
        let (mother, child) = (ids[0], ids[1]);
        let dep = rules.needs.dependence.clone();
        let need = need_kj_per_day(&rules, world.body(child).unwrap());
        brains
            .minds
            .get_mut(&child)
            .unwrap()
            .dependence
            .fed_by(&dep, need, mother, need * 4);
        brains.see_dependent(&world, &rules);
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        assert_eq!(brains.reserves.young[&camp], vec![(child, true)]);
        let item = world.spawn_item("berries", 1000, at);
        world.queue(Intention::PickUp { body: mother, item });
        world.step(&rules, &mut Vec::new());
        hungry(&mut world, &rules, child, 90);
        brains
            .minds
            .get_mut(&mother)
            .unwrap()
            .wake(crate::brain::Wake::Other);
        let (mut events, mut fed) = (Vec::new(), false);
        for _ in 0..100 {
            events.clear();
            world.step(&rules, &mut events);
            fed |= events.iter().any(|e| {
                matches!(e, crate::Event::BodyAte { body, item: i, .. } if *body == child && *i == item)
            });
            for (_, d) in brains.think(&world, &rules, &events) {
                world.queue(d.intention);
            }
        }
        assert!(fed, "fed from her hands");
        assert!(brains.minds[&mother].dependence.given_to(child) > 0);
    }

    #[test]
    fn a_child_that_feeds_itself_gives_no_food_to_a_young_one_a_grown_one_does() {
        // D69, amended 8 December 2026 (provisional): with the count, a
        // giver is of an age to mate; a child of ten that feeds itself
        // and carries food does not hand it to its hungry brother of four.
        for (years, gives) in [(10, false), (30, true)] {
            let mut rules = pooled();
            rules.needs.pooling = Pooling {
                by_count: true,
                fed_until_years: 0,
                young_seen: true,
                ..Pooling::placeholders()
            };
            rules.needs.dependence = crate::content::Dependence {
                days: 8,
                near_tiles: 2,
                people: 4,
                keeps_to_permille: 500,
                ..crate::content::Dependence::default()
            };
            rules.needs.life.mate_years = (16, 50);
            let at = Pos::new(5, 5);
            let (mut world, mut brains, ids) = field(&rules, &[(at, years), (Pos::new(6, 5), 4)]);
            let (giver, child) = (ids[0], ids[1]);
            let dep = rules.needs.dependence.clone();
            let need = need_kj_per_day(&rules, world.body(child).unwrap());
            brains
                .minds
                .get_mut(&child)
                .unwrap()
                .dependence
                .fed_by(&dep, need, giver, need * 4);
            brains.see_dependent(&world, &rules);
            let camp = camp_of(&brains.reserves, at);
            brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
            let item = world.spawn_item("berries", 1000, at);
            world.queue(Intention::PickUp { body: giver, item });
            world.step(&rules, &mut Vec::new());
            hungry(&mut world, &rules, child, 90);
            let mind = &brains.minds[&giver];
            let body = world.body(giver).unwrap();
            assert_eq!(
                may_feed(&world, &rules, &brains.reserves, (giver, body, at), mind),
                gives,
                "a giver of {years}"
            );
        }
    }

    #[test]
    fn with_no_room_for_food_it_takes_no_handful_for_the_young() {
        // Fixed 8 December 2026: its load full, the world refuses it a
        // handful of the reserve; it no longer asks one at every tick.
        let mut rules = pooled();
        rules.needs.pooling = Pooling {
            by_count: true,
            fed_until_years: 0,
            young_seen: true,
            ..Pooling::placeholders()
        };
        rules.needs.dependence = crate::content::Dependence {
            days: 8,
            near_tiles: 2,
            people: 4,
            keeps_to_permille: 500,
            ..crate::content::Dependence::default()
        };
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(6, 5), 4)]);
        let (mother, child) = (ids[0], ids[1]);
        let heap = world.spawn_item("berries", 300, at);
        world.queue(Intention::PickUp {
            body: mother,
            item: heap,
        });
        world.step(&rules, &mut Vec::new());
        // Home from her day, she lays it at the reserve.
        let m = brains.minds.get_mut(&mother).unwrap();
        m.stores = super::super::Stores::wanting(0).knowing(&rules);
        (m.hearth_extra_kj, m.hearth_carried_kj, m.doing) = (1000, 1000, Doing::Home);
        let keep = think(&world, &rules, &mut brains, mother)
            .unwrap()
            .intention;
        assert!(matches!(keep, Intention::Keep { item, .. } if item == heap));
        world.queue(keep);
        world.step(&rules, &mut Vec::new());
        assert!(world.kept(heap).is_some());
        let dep = rules.needs.dependence.clone();
        let need = need_kj_per_day(&rules, world.body(child).unwrap());
        brains
            .minds
            .get_mut(&child)
            .unwrap()
            .dependence
            .fed_by(&dep, need, mother, need * 4);
        brains.see_dependent(&world, &rules);
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        hungry(&mut world, &rules, child, 90);
        let takes = |world: &World, brains: &mut Brains| {
            think(world, &rules, brains, mother).is_some_and(
                |d| matches!(d.intention, Intention::PickUp { item, .. } if item == heap),
            )
        };
        assert!(takes(&world, &mut brains.clone()), "with room, a handful");
        let room = world.body(mother).unwrap().capacity_g(&rules.movement);
        let stone = world.spawn_item("flint", room, at);
        world.queue(Intention::PickUp {
            body: mother,
            item: stone,
        });
        world.step(&rules, &mut Vec::new());
        assert_eq!(world.body(mother).unwrap().food_room_g(&rules.movement), 0);
        assert!(!takes(&world, &mut brains), "no room, no handful");
    }

    /// A child of five waits hungry at the camp; a grown one comes home
    /// with food for her own and lays it down. Whether the child ate it
    /// within 300 ticks; then whether it ate it within 300 ticks of its
    /// own next wake.
    fn put_down_for_a_waiting_child(rules: &Content) -> (bool, bool) {
        let (at_once, at_its_wake, ..) = put_down_for_a_waiting_child_counted(rules, false);
        (at_once, at_its_wake)
    }

    /// [`put_down_for_a_waiting_child`], with the brains and the two
    /// bodies, the grown first; `fed_by_her`: the child's count says the
    /// grown fed it by hand these journées (its person).
    fn put_down_for_a_waiting_child_counted(
        rules: &Content,
        fed_by_her: bool,
    ) -> (bool, bool, Brains, BodyId, BodyId) {
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(rules, &[(at, 30), (Pos::new(7, 6), 5)]);
        let (grown, child) = (ids[0], ids[1]);
        let item = world.spawn_item("berries", 400, at);
        world.queue(Intention::PickUp { body: grown, item });
        world.step(rules, &mut Vec::new());
        hungry(&mut world, rules, child, 70);
        // Her store is what she carries: she keeps it until it is owed.
        brains.minds.get_mut(&grown).unwrap().stores =
            super::super::Stores::wanting(1000).knowing(rules);
        if fed_by_her {
            let dep = rules.needs.dependence.clone();
            let need = need_kj_per_day(rules, world.body(child).unwrap());
            brains
                .minds
                .get_mut(&child)
                .unwrap()
                .dependence
                .fed_by(&dep, need, grown, need * 4);
        }
        let mut events = Vec::new();
        let mut run = |world: &mut World, brains: &mut Brains, ticks: u32| {
            let mut ate = false;
            for _ in 0..ticks {
                events.clear();
                world.step(rules, &mut events);
                ate |= events.iter().any(|e| {
                    matches!(e, crate::Event::BodyAte { body, item: i, .. } if *body == child && *i == item)
                });
                for (_, d) in brains.think(world, rules, &events) {
                    world.queue(d.intention);
                }
            }
            ate
        };
        // The child waits: nothing to eat, nothing to gather.
        run(&mut world, &mut brains, 20);
        // Its mother comes home with 1000 kJ for her own.
        brains.minds.get_mut(&grown).unwrap().hearth_carried_kj = 1000;
        brains
            .minds
            .get_mut(&grown)
            .unwrap()
            .wake(crate::brain::Wake::Other);
        let at_once = run(&mut world, &mut brains, 300);
        brains
            .minds
            .get_mut(&child)
            .unwrap()
            .wake(crate::brain::Wake::Other);
        let at_its_wake = at_once || run(&mut world, &mut brains, 300);
        (at_once, at_its_wake, brains, grown, child)
    }

    #[test]
    fn a_meal_at_the_reserve_is_the_hearths_gift_never_its_fillers() {
        // The dependence count (D69, step 2, amended 3 December 2026): the
        // child that eats what the grown laid at the reserve was fed by
        // its hearth as a whole; the grown that filled it gave it nothing
        // by hand, and is not its person.
        let mut rules = pooled();
        rules.needs.thought.hearth_wakes = true;
        rules.needs.dependence = crate::content::Dependence {
            days: 8,
            near_tiles: 2,
            people: 4,
            ..crate::content::Dependence::default()
        };
        let (ate, _, brains, grown, child) = put_down_for_a_waiting_child_counted(&rules, false);
        assert!(ate);
        let count = &brains.minds[&child].dependence;
        assert!(count.hearth_kj > 0, "{count:?}");
        assert!(count.by.iter().all(|g| g.fed_kj == 0), "{count:?}");
        assert_eq!(
            count.tie(1000),
            Some(super::super::dependence::Bond::Hearth)
        );
        assert_eq!(count.strength_permille(), 1000, "{count:?}");
        assert_eq!(brains.minds[&grown].dependence.given_to(child), 0);
    }

    #[test]
    fn its_person_by_it_at_the_pot_hands_it_its_share() {
        // D69, amended 3 December 2026 (the project lead): the one who
        // hands a child its share at the common pot feeds it, a direct
        // gesture. The same child, the same meal of the reserve: its
        // person by it serves it; one it never had is no server, and the
        // hearth gave it.
        let mut rules = pooled();
        rules.needs.thought.hearth_wakes = true;
        rules.needs.dependence = crate::content::Dependence {
            days: 8,
            near_tiles: 2,
            people: 4,
            ..crate::content::Dependence::default()
        };
        let (ate, _, brains, grown, child) = put_down_for_a_waiting_child_counted(&rules, true);
        assert!(ate);
        let count = &brains.minds[&child].dependence;
        assert_eq!(count.hearth_kj, 0, "{count:?}");
        assert!(brains.minds[&grown].dependence.given_to(child) > 0);
        assert_eq!(
            count.tie(1000),
            Some(super::super::dependence::Bond::Person(grown))
        );
    }

    #[test]
    fn at_dawn_it_sees_the_reserve_its_hungry_own_and_cares_for_the_young() {
        let at = Pos::new(5, 5);
        for (care, child_hungry) in [(false, true), (true, false), (true, true)] {
            let mut rules = pooled();
            if !care {
                rules.needs.pooling.care_days = 0;
            }
            let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (at, 5)]);
            let (mother, child) = (ids[0], ids[1]);
            world.set_parents(child, Some(mother), None);
            if child_hungry {
                hungry(&mut world, &rules, child, 70);
            }
            brains.minds.get_mut(&mother).unwrap().care = 50;
            let camp = camp_of(&brains.reserves, at);
            let pooled = world.spawn_kept("berries", 400, at);
            brains.reserves.put(camp, at, pooled);
            brains.see_hearths(&world, &rules, &[(camp, vec![mother, child])]);
            let need = |id| need_kj_per_day(&rules, world.body(id).unwrap());
            let stock = brains.minds[&mother].stores.wanted();
            // Its own hungry, as many days as it stores, less the 1000 kJ.
            let seen = if child_hungry {
                (need(child) * stock / need(mother)).saturating_sub(1000)
            } else {
                0
            };
            // Its own child at twice its care (100 %): the two coming days
            // the reserve leaves uncovered.
            let cared = if care {
                (need(child) * 2).saturating_sub(1000)
            } else {
                0
            };
            assert_eq!(
                brains.minds[&mother].hearth_extra_kj,
                seen.max(cared),
                "care {care}, hungry {child_hungry}"
            );
            assert_eq!(
                brains.minds[&child].hearth_extra_kj, 0,
                "a child gathers nothing for others"
            );
            assert_eq!(brains.reserves.young[&camp], vec![(child, true)]);
        }
    }

    #[test]
    fn the_young_first_are_those_under_the_content_s_age_twelve() {
        let at = Pos::new(5, 5);
        // A woman of 30, children of 5, 11 and 13: the hearth's young are
        // those under twelve, the one of 13 eats as the grown do.
        let rules = pooled();
        assert_eq!(rules.needs.pooling.young_first_until_years, 12);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (at, 5), (at, 11), (at, 13)]);
        let (grown, small, eleven, thirteen) = (ids[0], ids[1], ids[2], ids[3]);
        let camp = camp_of(&brains.reserves, at);
        brains.see_hearths(&world, &rules, &[(camp, ids.clone())]);
        assert_eq!(
            brains.reserves.young[&camp],
            vec![(small, true), (eleven, false)],
            "under twelve only"
        );
        // A short reserve, the eleven-year-old hungry: the one of 13 leaves
        // it to it as the grown do; the eleven-year-old eats.
        let pooled = world.spawn_kept("berries", 100, at);
        brains.reserves.put(camp, at, pooled);
        for id in [grown, eleven, thirteen] {
            hungry(&mut world, &rules, id, 70);
        }
        let eats = |d: Option<Decision>, body| {
            d.is_some_and(|d| d.intention == Intention::Eat { body, item: pooled })
        };
        assert!(!eats(
            think(&world, &rules, &mut brains, thirteen),
            thirteen
        ));
        assert!(!eats(think(&world, &rules, &mut brains, grown), grown));
        assert!(eats(think(&world, &rules, &mut brains, eleven), eleven));
        // Old content, the field absent: sixteen, as before it.
        let old: Pooling = ron::from_str(
            "(fed_until_years: 8, care_percent: (0, 100), own_care_percent: 200, care_days: 2)",
        )
        .unwrap();
        assert_eq!(old.young_first_until_years, 16);
        assert!(old.young_first(15_999) && !old.young_first(16_000));
    }

    /// `id` hungry with `left` per cent of its fat reserve left.
    fn thin(world: &mut World, rules: &Content, id: BodyId, left: u64) {
        let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
        let full = body.condition.reserve_j(&rules.needs);
        body.condition.deficit_j = full * (100 - left) / 100;
        body.condition.hunger = Gauge::at(90);
    }

    /// The pooled content, its hunger bar's will table at its two
    /// extremes: the will-less always eat, the strong-willed always keep.
    fn barred() -> Content {
        let mut rules = pooled();
        rules.needs.pooling.keep_percent_by_will = vec![(0, 0), (100, 100)];
        rules
    }

    /// A grown body far from its camp carrying 1000 kJ of berries, all
    /// of it for its hearth, with `left` per cent of its fat and `will`.
    fn carrying_home(rules: &Content, left: u64, will: u8) -> (World, Brains, BodyId) {
        let at = Pos::new(40, 40);
        let (mut world, mut brains, ids) = field(rules, &[(at, 30)]);
        let id = ids[0];
        let item = world.spawn_item("berries", 400, at);
        world.queue(Intention::PickUp { body: id, item });
        world.step(rules, &mut Vec::new());
        thin(&mut world, rules, id, left);
        let mind = brains.minds.get_mut(&id).unwrap();
        mind.hearth_carried_kj = 1000;
        mind.will = will;
        (world, brains, id)
    }

    fn eats(decision: Option<&Decision>) -> bool {
        decision.is_some_and(|d| matches!(d.intention, Intention::Eat { .. }))
    }

    fn bar_told(news: &[News]) -> Option<(bool, bool)> {
        news.iter().find_map(|n| match n {
            News::HungerBar {
                starving, reserve, ..
            } => Some((*starving, *reserve)),
            _ => None,
        })
    }

    #[test]
    fn the_hunger_bar_is_read_by_the_fat_left() {
        let p = Pooling::placeholders();
        assert_eq!(p.tier(100), HungerTier::Hungry);
        assert_eq!(p.tier(50), HungerTier::Hungry);
        assert_eq!(p.tier(49), HungerTier::VeryHungry);
        assert_eq!(p.tier(25), HungerTier::VeryHungry);
        assert_eq!(p.tier(24), HungerTier::Starving);
        assert_eq!((p.keep_percent(0), p.keep_percent(50)), (10, 50));
        assert_eq!(p.keep_percent(100), 90);
        // Without the bar in the content, nobody is ever more than hungry.
        let old = Pooling {
            very_hungry_fat_percent: 0,
            starving_fat_percent: 0,
            keep_percent_by_will: Vec::new(),
            ..Pooling::placeholders()
        };
        assert_eq!(old.tier(0), HungerTier::Hungry);
        let rules = pooled();
        let (world, _, ids) = field(&rules, &[(Pos::new(5, 5), 30)]);
        let mut world = world;
        thin(&mut world, &rules, ids[0], 40);
        assert_eq!(fat_left_percent(&rules, world.body(ids[0]).unwrap()), 40);
    }

    #[test]
    fn hungry_away_it_eats_its_hearth_s_food_and_owes_it_again() {
        let rules = barred();
        let (mut world, mut brains, id) = carrying_home(&rules, 60, 100);
        let (decision, news) = think_told(&world, &rules, &mut brains, id);
        let decision = decision.unwrap();
        assert!(eats(Some(&decision)), "hungry, it eats: {decision:?}");
        assert_eq!(bar_told(&news), None, "no bar: its own hunger");
        // Eaten, it carries for its hearth no more than it holds.
        let mut events = Vec::new();
        world.queue(decision.intention);
        world.step(&rules, &mut events);
        brains.think(&world, &rules, &events);
        let held = super::super::carried_kj(&world, &rules, id);
        assert!(held < 1000, "it ate: {held}");
        assert_eq!(brains.minds[&id].hearth_carried_kj, held);
    }

    #[test]
    fn very_hungry_or_starving_it_eats_its_hearth_s_food_whatever_its_will() {
        let rules = barred();
        for (left, will) in [(40, 100), (40, 0), (22, 100)] {
            let (world, mut brains, id) = carrying_home(&rules, left, will);
            let (decision, news) = think_told(&world, &rules, &mut brains, id);
            assert!(eats(decision.as_ref()), "{left} % fat, will {will}");
            assert_eq!(bar_told(&news), None);
        }
        // The bar, still read for the reserve, weighs the hunger against
        // the will, no die (O19, 4 December 2026): deeper into the very
        // hungry band, the same will gives way.
        let rules = pooled();
        let bar = |left: u64, will: u8| {
            let (world, brains, id) = carrying_home(&rules, left, will);
            gives_way(&world, &rules, world.body(id).unwrap(), &brains.minds[&id])
        };
        assert_eq!(bar(48, 50), None, "barely very hungry: its will holds");
        assert_eq!(
            bar(27, 50),
            Some(HungerTier::VeryHungry),
            "deep: it gives way"
        );
        assert_eq!(bar(48, 0), None, "even no will holds at the band's top");
        assert_eq!(bar(40, 100), None, "a strong will holds deep");
    }

    /// A grown body and a hungry child of five at the camp, the reserve
    /// 250 kJ, less than the child can eat; the grown with `left` per cent
    /// of its fat and `will`.
    fn short_reserve(rules: &Content, left: u64, will: u8) -> (World, Brains, BodyId, ItemId) {
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(rules, &[(at, 30), (at, 5)]);
        let (grown, child) = (ids[0], ids[1]);
        let camp = camp_of(&brains.reserves, at);
        let pooled = world.spawn_kept("berries", 100, at);
        brains.reserves.put(camp, at, pooled);
        brains.reserves.young.insert(camp, vec![(child, true)]);
        hungry(&mut world, rules, child, 70);
        thin(&mut world, rules, grown, left);
        brains.minds.get_mut(&grown).unwrap().will = will;
        (world, brains, grown, pooled)
    }

    #[test]
    fn hungry_at_the_camp_it_leaves_a_short_reserve_to_the_young() {
        let rules = barred();
        let (world, mut brains, grown, pooled) = short_reserve(&rules, 60, 0);
        let decision = think(&world, &rules, &mut brains, grown);
        assert!(
            !decision.is_some_and(|d| d.intention
                == Intention::Eat {
                    body: grown,
                    item: pooled
                }),
            "hungry, the young first"
        );
    }

    #[test]
    fn very_hungry_at_the_camp_it_eats_despite_the_young_by_its_will() {
        let rules = barred();
        let (world, mut brains, grown, pooled) = short_reserve(&rules, 40, 100);
        let decision = think(&world, &rules, &mut brains, grown);
        assert!(
            !decision.is_some_and(|d| d.intention
                == Intention::Eat {
                    body: grown,
                    item: pooled
                }),
            "a strong will leaves it to the young"
        );
        let (world, mut brains, grown, pooled) = short_reserve(&rules, 40, 0);
        let (decision, news) = think_told(&world, &rules, &mut brains, grown);
        assert_eq!(
            decision.unwrap().intention,
            Intention::Eat {
                body: grown,
                item: pooled
            }
        );
        assert_eq!(bar_told(&news), Some((false, true)));
    }

    #[test]
    fn a_starving_grown_at_the_camp_eats_from_the_reserve_the_young_would_keep() {
        let rules = barred();
        let (world, mut brains, grown, pooled) = short_reserve(&rules, 22, 100);
        let (decision, news) = think_told(&world, &rules, &mut brains, grown);
        assert_eq!(
            decision.unwrap().intention,
            Intention::Eat {
                body: grown,
                item: pooled
            },
            "starving, nobody leaves food it can eat"
        );
        assert_eq!(bar_told(&news), Some((true, true)));
    }

    #[test]
    fn a_child_the_hearth_feeds_is_not_concerned_by_the_bar() {
        let rules = barred();
        let (mut world, brains, ids) = field(&rules, &[(Pos::new(5, 5), 5)]);
        thin(&mut world, &rules, ids[0], 10);
        let body = world.body(ids[0]).unwrap();
        assert_eq!(
            gives_way(&world, &rules, body, &brains.minds[&ids[0]]),
            None
        );
    }

    #[test]
    fn food_laid_at_the_reserve_wakes_nobody_at_camp_awake_or_asleep() {
        let mut rules = pooled();
        let at = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(&rules, &[(at, 30), (Pos::new(6, 5), 30)]);
        let (sleeper, waiting) = (ids[0], ids[1]);
        world.bodies[0].condition.fatigue = Gauge::at(80);
        world.queue(Intention::Sleep { body: sleeper });
        world.step(&rules, &mut Vec::new());
        hungry(&mut world, &rules, waiting, 60);
        assert!(world.body(sleeper).unwrap().condition().asleep);
        assert!(!world.body(waiting).unwrap().condition().asleep);
        // A heap laid at the hearth's reserve, at the camp where both are.
        let heap = world.spawn_kept("berries", 2000, at);
        brains.reserves.put(camp_of(&brains.reserves, at), at, heap);
        let laid = [crate::Event::Kept {
            item: heap,
            into: heap,
            material: "berries".to_owned(),
            mass_g: 2000,
            at,
        }];
        let woken = |rules: &Content, brains: &mut Brains| {
            for id in [sleeper, waiting] {
                brains.minds.get_mut(&id).unwrap().due = false;
            }
            brains.hearth_events(&laid, &world, rules);
            (brains.minds[&sleeper].due, brains.minds[&waiting].due)
        };
        // Nobody sees a fruit laid down: the hungry one awake thinks by
        // its own wakes, and then eats there
        // (`hungry_at_its_camp_it_eats_from_the_reserve_before_its_own`).
        assert!(!rules.needs.thought.hearth_wakes);
        assert_eq!(woken(&rules, &mut brains), (false, false));
        // The rule before (`--wake-all`): both, the sleeper too.
        rules.needs.thought.hearth_wakes = true;
        assert_eq!(woken(&rules, &mut brains), (true, true));
    }
}
