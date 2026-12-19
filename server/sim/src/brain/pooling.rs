//! Food laid where one sleeps, and the young fed by hand (D58, amended
//! 18 December 2026: the pile per campement removed; the design card
//! `content/ai-reserve/review/plan/bloc-4/conception-possession-2026-12-18.md`,
//! its step 1, validated by the project lead: « on veut que les gens
//! naturellement agissent et pas coder des lois »).
//!
//! The world keeps food where it is laid, and who laid it
//! ([`crate::Item::laid_by`]); a mind knows what it laid itself (its
//! hands' memory, [`super::handwork::Laid`]) and whose a thing is when it
//! saw it laid ([`super::whose`]). No reserve, no share, no hearth's due:
//!
//! - **Laying.** Back at its camp, a body lays at its home, where it
//!   sleeps (D70), what it carries beyond what it keeps: short of its
//!   store (what it carries and what it laid that it believes still lies
//!   there, against what it wants, O11), all it carries, its arms free to
//!   fetch the rest; its store reached, it keeps its store at most on
//!   itself. **An order, named** (the written step « lay at the
//!   reserve », moved to its bed): it stays until the chantier « prévoir
//!   à l'avance » makes laying a choice.
//! - **Eating.** Hungry at its camp, it eats the heaps it laid that lie in
//!   its campement, the one it believes spoils first first, by the same
//!   weighing as any meal (D61); other food it knows lies about is food
//!   lying about ([`super::whose`]: not one it saw another lay, the
//!   interim rule (b), provisional).
//! - **The young.** A grown one that sees a young one hungry near it, one
//!   that depends on others by its count (D69), feeds it as its care says
//!   (`pooling.giver_care`): from what it carries, walking to it, or a
//!   handful of a heap it laid. Who fed it is counted by the young
//!   (D69: the giver's gift).
//!
//! Every number is content (`needs.ron`, `pooling`, D30).

use std::collections::{BTreeMap, BTreeSet};

use super::{Brains, Content, Decision, Doing, HOME_TILES, Intention, Mind, News};
use crate::content::HungerTier;
use crate::map::Pos;
use crate::{Body, BodyId, ItemId, World};

/// Whether food is laid and the young fed by hand: the content's section,
/// and the evening circle it rode on.
pub(super) fn on(rules: &Content) -> bool {
    rules.needs.pooling.on() && rules.needs.fire.on()
}

/// Whether `body` is a child fed by others by age, past infancy, without
/// the dependence count (D58's `fed_until_years`): it does not gather
/// alone. With the count deciding, none (D69, step 3).
pub(super) fn fed_by_hearth(world: &World, rules: &Content, ties: &Ties, body: &Body) -> bool {
    on(rules) && hearth_fed(world, rules, ties, body)
}

/// Whether `body` depends on others (D69, step 3): with the dependence
/// count deciding, a carried infant, or one its count says depends
/// ([`super::dependence::Count::depends`], read at nightfall); no age.
/// Without the count, younger than `fallback_milli`, the written age kept
/// for a content that has none.
pub(super) fn depends(
    world: &World,
    rules: &Content,
    ties: &Ties,
    body: &Body,
    fallback_milli: u64,
) -> bool {
    if rules.needs.dependence.decides() {
        return world.is_infant(body, rules) || ties.dependent.contains_key(&body.id());
    }
    world.age_milli(body) < fallback_milli
}

/// Whether `body` is a child its hearth feeds by age, past infancy (D58's
/// `fed_until_years`): it does not gather alone and is left in camp. With
/// the dependence count deciding, none (D69, step 3, amended 3 December
/// 2026: being fed is not the voice; one that keeps to a person walks
/// with it and gathers within its sight, [`super::carer`]).
pub(super) fn hearth_fed(world: &World, rules: &Content, _ties: &Ties, body: &Body) -> bool {
    if world.is_infant(body, rules) || rules.needs.dependence.decides() {
        return false;
    }
    rules.needs.pooling.fed(world.age_milli(body))
}

/// Whether `body` is a dependent not carried (D69, step 3): it gives
/// nothing, gathers for nobody, bears no hunger bar; without the count,
/// younger than `fed_until_years`.
pub(super) fn fed_young(world: &World, rules: &Content, ties: &Ties, body: &Body) -> bool {
    if rules.needs.dependence.decides() {
        return !world.is_infant(body, rules) && ties.dependent.contains_key(&body.id());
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
fn may_give(world: &World, rules: &Content, ties: &Ties, body: &Body) -> bool {
    if world.is_infant(body, rules) || fed_young(world, rules, ties, body) {
        return false;
    }
    !rules.needs.dependence.decides()
        || world.age_milli(body) >= u64::from(rules.needs.life.mate_years.0) * 1000
}

/// Whether `body` is fed by others past infancy, the mark of the dawn's
/// list of the young ([`Reserves`]'s `young`): one a grown one seeing it
/// hungry feeds ([`feed_young`]). [`fed_young`], an infant left out (as
/// the age-based mark always left it out).
fn fed_by_others(world: &World, rules: &Content, ties: &Ties, body: &Body) -> bool {
    !world.is_infant(body, rules) && fed_young(world, rules, ties, body)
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

/// The camp of a home: its campement's fire, the home of its oldest
/// resident (D55, D64); a home no sync has seen yet is its own camp.
pub(super) fn camp_of(ties: &Ties, home: Pos) -> Pos {
    ties.camps.fire_of_home(home).unwrap_or(home)
}

/// What the brains keep of food given and of the campements, beside the
/// minds (D58, amended 18 December 2026: no reserve any more).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ties {
    /// The campements (D64): which fire each home is of, and the homes of
    /// each.
    pub(super) camps: crate::campement::Campements,
    /// The young handed food this turn (step 5): their meal wakes none
    /// of them.
    handed: BTreeSet<BodyId>,
    /// The food a body set out to feed a young one by hand, by the item,
    /// with the giver (the dependence count): the meal it makes is the
    /// giver's gift. Cleared at nightfall.
    pub(super) feeding: BTreeMap<ItemId, BodyId>,
    /// Who depends on others by its dependence count, with its bond (D69,
    /// step 3), read at nightfall ([`super::Brains::see_dependent`]): it
    /// replaces the written ages of who is fed by others (8) and is a
    /// parent's own (16).
    pub(super) dependent: BTreeMap<BodyId, super::dependence::Bond>,
    /// The fires passed to another home of their campement (N2a): the
    /// day, the residents (a measure).
    pub(super) fire_moves: FireMoves,
    /// The heaps taken to eat or to feed, and of them those not the
    /// world's first to spoil among the heaps it weighed: the meal order
    /// believed (a measure, 3 December 2026).
    pub(super) meal_order: (u64, u64),
}

/// The fires that passed and what the minds made of it (N2a, 3 December
/// 2026): a measure, read by no rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FireMoves {
    /// Each fire passed to another home of its campement: the journée and
    /// how many lived there.
    pub passed: Vec<(u32, u32)>,
    /// Bodies who saw their campement's fire somewhere else than they
    /// last saw it, sitting at the circle.
    pub learnt_at_circle: u64,
}

/// A heap laid, or carried: its id, where it lies, its energy,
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

/// The heaps of food `mind` laid where it slept and remembers (its hands'
/// memory, [`super::handwork::Laid`]), as it knows them from `here`: in
/// its sight, as they lie now (gone, none); beyond, as it last saw them.
/// Spoiled by its own reading of its food (a heap gone rotten is a state
/// seen when seen; beyond its sight, as old as it believes it).
fn own_heaps(world: &World, rules: &Content, here: Pos, mind: &Mind) -> Vec<Heap> {
    own_heaps_read(world, rules, here, mind, true)
}

/// [`own_heaps`], those beyond its sight read from its memory only when
/// `beyond`: without, only the heaps its eyes reach from `here`.
fn own_heaps_read(
    world: &World,
    rules: &Content,
    here: Pos,
    mind: &Mind,
    beyond: bool,
) -> Vec<Heap> {
    let laid = &mind.handwork.laid;
    if !laid.iter().any(|l| l.food.is_some()) {
        return Vec::new();
    }
    let sight = super::sight_at(world, rules, here);
    laid.iter()
        .filter_map(|l| {
            let (material, grams) = l.food?;
            if super::within(l.at, here, sight) {
                let found = world.item(l.item)?;
                (found.pos() == Some(l.at)).then_some(())?;
                return heap_of(world, rules, found);
            }
            if !beyond {
                return None;
            }
            let m = rules.materials.get(usize::from(material))?;
            let food = m.food.as_ref()?;
            let made = world.item(l.item).map_or(l.seen, |i| i.made().0);
            Some(Heap {
                item: l.item,
                at: Some(l.at),
                kj: u64::from(food.energy_kj(grams)),
                grams: u64::from(grams),
                ends: u64::MAX,
                material: Some(material),
                made,
            })
        })
        .collect()
}

/// What `mind` believes the heaps it laid hold, as it knows them from
/// `here` ([`own_heaps`]), each worth what it believes a kilogram of its
/// food feeds (N3, K3), in kilojoules: what counts in its store beside
/// what it carries (D58, amended 18 December 2026; before, its share of
/// its hearth's reserve).
pub(super) fn laid_kj(world: &World, rules: &Content, here: Pos, mind: &Mind) -> u64 {
    if !on(rules) {
        return 0;
    }
    own_heaps(world, rules, here, mind)
        .iter()
        .filter_map(|h| Some(mind.stores.kj_of(h.material?, h.grams)))
        .sum()
}

/// [`laid_kj`] of the heaps its eyes reach from `here` alone, as they lie
/// now: its store as it is seen where it stands (21 December 2026, the
/// project lead: « On calcule pas dans sa tête ce qu'il y a à la réserve
/// au préalable quand on est en train de cueillir »). Out of sight of
/// its camp, none: a trip ends on what it carries, its room, the light
/// and the places against the walk (the central place, Orians and
/// Pearson 1979); back at its camp, it sees its heaps and its want, and
/// sets off again or not.
pub(super) fn seen_laid_kj(world: &World, rules: &Content, here: Pos, mind: &Mind) -> u64 {
    if !on(rules) {
        return 0;
    }
    own_heaps_read(world, rules, here, mind, false)
        .iter()
        .filter_map(|h| Some(mind.stores.kj_of(h.material?, h.grams)))
        .sum()
}

/// What a trip for its store from its camp brings that it will eat
/// before it spoils ([`camp_room_kj`]), at most what its arms or its
/// hollow still take of the food it reckons its store by ([`Mind::room_g`];
/// no food in mind yet, nothing to bound it by).
pub(super) fn trip_worth_kj(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
) -> u64 {
    let room = camp_room_kj(world, rules, ties, (id, here), mind);
    if room == 0 {
        return 0;
    }
    let (food, _, _) = super::store::store_horizon(world, rules, id, mind);
    let bring = food.map_or(u64::MAX, |m| mind.stores.kj_of(m, u64::from(mind.room_g)));
    room.min(bring)
}

/// What a trip for its store is worth at its camp, in kilojoules (21
/// December 2026, the project lead on Bortor's journée: « il faut réussir
/// à trouver un moyen de faire qu'il ne retourne pas cueillir quand il a
/// assez »): what it will eat of the food it would bring before that food
/// spoils, by its own beliefs. At its camp it sees the camp's food whole:
/// the food lying in its campement within its sight, its own heaps and
/// the others', for the mouths it lives with there (the campement's
/// people past infancy, each a mouth eating as it eats: a simplification,
/// named), and what it carries, its own mouth's alone. What it counts is not what it takes: the
/// interim rule (b) is untouched.
///
/// Its share of each heap is eaten, the one it believes spoils first
/// first, each only until it spoils; the food it would bring, fresh,
/// spoiling when it believes its food keeps, comes after those that spoil
/// before it, over the journées its store is for (the lean season it
/// knows, at most that keep, [`super::store::store_horizon`]), each eaten
/// as it believes it eats at its camp in that journée's season
/// ([`super::store::Stores::eating_ahead`], amended the same day: before,
/// its whole usual eating, while most of it is eaten in the trees). What
/// is left of those journées is what the trip's food feeds: food brought
/// beyond it rots, worth nothing. Knowing nothing of its eating, none. A
/// trip brings at most what its arms or its hollow still take
/// ([`trip_worth_kj`]).
pub(super) fn camp_room_kj(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (id, here): (BodyId, Pos),
    mind: &mut Mind,
) -> u64 {
    let need = mind.stores.need_kj();
    if !on(rules) || need == 0 {
        return 0;
    }
    let (_, keep, horizon) = super::store::store_horizon(world, rules, id, mind);
    let per_day = world.calendar().ticks_per_day().max(1);
    let now = world.tick().0;
    let bring_ends = now.saturating_add(u64::from(keep) * per_day);
    let ahead = mind
        .stores
        .eating_ahead(world.calendar(), super::store::today_of(world), horizon);
    let wanted: u64 = ahead.iter().sum();
    if wanted == 0 {
        return 0;
    }
    // What it eats of its camp's food from now to `t`, the journées ahead
    // counted from now.
    let eaten_by = |t: u64| -> u64 {
        let span = t.saturating_sub(now);
        ahead
            .iter()
            .enumerate()
            .map(|(d, &kj)| {
                let from = u64::try_from(d).unwrap_or(u64::MAX).saturating_mul(per_day);
                let part = span.saturating_sub(from).min(per_day);
                u64::try_from(u128::from(kj) * u128::from(part) / u128::from(per_day))
                    .unwrap_or(u64::MAX)
            })
            .sum()
    };
    let camp = ties
        .camps
        .camp_by_chain(mind.ways.home, rules.needs.camps.chain_tiles);
    let mouths = camp.map_or(1, |c| {
        c.members
            .iter()
            .filter_map(|&m| world.body(m))
            .filter(|b| !world.is_infant(b, rules))
            .count()
            .max(1)
    });
    let mouths = u64::try_from(mouths).unwrap_or(1);
    let in_camp = camp_reach(rules, ties, mind);
    let sight = super::sight_at(world, rules, here);
    let (low, high) = (
        Pos::new(here.x - sight, here.y - sight).chunk(),
        Pos::new(here.x + sight, here.y + sight).chunk(),
    );
    let mut heaps: Vec<Heap> = Vec::new();
    for y in low.y..=high.y {
        for x in low.x..=high.x {
            heaps.extend(
                world
                    .laid_in(crate::map::ChunkPos::new(x, y))
                    .filter(|i| {
                        i.pos()
                            .is_some_and(|p| super::within(p, here, sight) && in_camp(p))
                    })
                    .filter_map(|i| heap_of(world, rules, i)),
            );
        }
    }
    // What it carries is its own mouth's alone, whole.
    let carried: Vec<Heap> = world.body(id).map_or_else(Vec::new, |body| {
        body.inventory()
            .filter_map(|item| heap(world, rules, item))
            .collect()
    });
    let mut ends: Vec<(u64, ItemId, u64)> = heaps
        .iter()
        .map(|h| (h, mouths))
        .chain(carried.iter().map(|h| (h, 1)))
        .filter_map(|(h, mouths)| {
            let end = h.believed_end(mind, per_day);
            let kj = mind.stores.kj_of(h.material?, h.grams) / mouths;
            (end > now && end <= bring_ends && kj > 0).then_some((end, h.item, kj))
        })
        .collect();
    ends.sort_unstable();
    // What its shares feed so far, of what it will eat ahead.
    let mut fed = 0u64;
    for (end, _, kj) in ends {
        let can = eaten_by(end);
        if can <= fed {
            continue;
        }
        fed += kj.min(can - fed);
        if fed >= wanted {
            return 0;
        }
    }
    wanted - fed
}

/// [`laid_kj`] of the heaps lying where `at` holds (decision lot 2: what
/// it would leave going to live elsewhere), with the food lying in the
/// hollows it laid there as it last saw it (D57, amended 20 December
/// 2026, the project lead: « à partir du moment où on le met dans la
/// boîte, c'est ce qu'on ramène au camp »): left behind, it is lost alike.
pub(super) fn laid_kj_where(
    world: &World,
    rules: &Content,
    here: Pos,
    mind: &Mind,
    at: impl Fn(Pos) -> bool,
) -> u64 {
    if !on(rules) {
        return 0;
    }
    let hollows: u64 = mind
        .handwork
        .laid
        .iter()
        .filter(|l| at(l.at))
        .filter_map(|l| l.held)
        .map(|(material, grams)| mind.stores.kj_of(material, u64::from(grams)))
        .sum();
    own_heaps(world, rules, here, mind)
        .iter()
        .filter(|h| h.at.is_some_and(&at))
        .filter_map(|h| Some(mind.stores.kj_of(h.material?, h.grams)))
        .sum::<u64>()
        .saturating_add(hollows)
}

/// Whether `here` is the heap `mind` was walking to (amended 3 December
/// 2026): standing there it is at its camp, to lay or eat, whatever the
/// few tiles of its own home.
pub(super) fn at_heap_walked_to(here: Pos, mind: &Mind) -> bool {
    matches!(mind.doing, Doing::ToHeap(at) if near(at, here))
}

fn near(a: Pos, b: Pos) -> bool {
    (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1
}

impl Ties {
    /// Its lists that can grow, added to `inv` (a measure: the
    /// vivarium's inventory, [`crate::inventory`]).
    pub(super) fn inventory(&self, inv: &mut crate::inventory::Inventory) {
        inv.add("brains/ties/handed", self.handed.len());
        inv.add("brains/ties/feeding", self.feeding.len());
        inv.add("brains/ties/dependent", self.dependent.len());
        inv.add("events/brains/fire_moves", self.fire_moves.passed.len());
        self.camps.inventory(inv);
    }

    /// A heap taken to eat or to feed: `not_the_worlds` when it is not the
    /// world's first to spoil among those weighed (a measure).
    fn counted_meal(&mut self, not_the_worlds: bool) {
        self.meal_order.0 += 1;
        self.meal_order.1 += u64::from(not_the_worlds);
    }

    /// The young handed food since the last call (step 5).
    pub(super) fn take_handed(&mut self) -> BTreeSet<BodyId> {
        std::mem::take(&mut self.handed)
    }
}

/// Whether a body standing at `here` is at its camp: at the heap it
/// walked to, or within its campement ([`in_camp`]).
/// The one « at camp », read by every act done there (study of the
/// reaches, 15 December 2026): before, the weighing offered the meal at
/// the hearth within six tiles of a home, its proposer at the heap it
/// walked to as well, and a heap beyond the first reach was walked to and
/// left all night.
pub(super) fn at_camp(rules: &Content, ties: &Ties, here: Pos, mind: &Mind) -> bool {
    at_heap_walked_to(here, mind) || in_camp(rules, ties, mind, here)
}

/// Whether `p` lies within the campement of `mind`: at its home
/// ([`super::fire::at_home`]: its home's reach or its camp bed's), or
/// within a home's reach of a home of its campement or of its fire (D64;
/// its campement known by the chain from its home, as [`super::fire`]
/// reads its fires: a home moved since the last count is still of it).
/// Before 2 December 2026, on its home's 16-tile place; before 15
/// December 2026, its campement only when its home was of the last count.
pub(super) fn in_camp(rules: &Content, ties: &Ties, mind: &Mind, p: Pos) -> bool {
    camp_reach(rules, ties, mind)(p)
}

/// [`in_camp`] read of `mind` once, for places read while its mind is
/// borrowed elsewhere.
pub(super) fn camp_reach<'a>(
    rules: &Content,
    ties: &'a Ties,
    mind: &Mind,
) -> impl Fn(Pos) -> bool + use<'a> {
    let at_home = super::fire::home_reach(mind);
    let camp = ties
        .camps
        .camp_by_chain(mind.ways.home, rules.needs.camps.chain_tiles);
    move |p: Pos| {
        let near_to =
            |at: Pos| (p.x - at.x).abs() <= HOME_TILES && (p.y - at.y).abs() <= HOME_TILES;
        at_home(p) || camp.is_some_and(|c| near_to(c.fire) || c.homes.iter().any(|&h| near_to(h)))
    }
}

/// A young one `id` sees hungry near it, awake (D58, the audit of wakes,
/// step 5: the project lead, "the young are seen, not their stomach"):
/// one fed by others past infancy ([`fed_by_others`]: by its dependence
/// count, D69), not an infant (nursed), within six tiles, its hunger
/// showing, one it `gives` to; the nearest. Of any hearth (amended 18
/// December 2026: before, only the young its circle saw at dawn).
fn hungry_young_seen(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (id, here): (BodyId, Pos),
    gives: impl Fn(&Body) -> bool,
) -> Option<(BodyId, Pos)> {
    let seen = |y: &&Body| {
        let c = y.condition();
        y.id() != id
            && c.vitality.points() > 0
            && !c.asleep
            && (y.pos().x - here.x).abs() <= HOME_TILES
            && (y.pos().y - here.y).abs() <= HOME_TILES
            && fed_by_others(world, rules, ties, y)
            && super::hungry(world, rules, y, None)
            && gives(y)
    };
    let pick = |y: &Body| (super::far(y.pos(), here), y.id());
    let found = if rules.needs.dependence.decides() {
        ties.dependent
            .keys()
            .filter_map(|&y| world.body(y))
            .filter(|y| seen(y))
            .min_by_key(|y| pick(y))
    } else {
        world
            .bodies()
            .iter()
            .filter(|y| seen(y))
            .min_by_key(|y| pick(y))
    };
    found.map(|y| (y.id(), y.pos()))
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
/// young one, or a hungry young one seen near it, whoever it is. A piece
/// of its hands then gives way to a thought.
pub(super) fn may_feed(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &Mind,
) -> bool {
    if matches!(mind.doing, Doing::ToFeed(_)) {
        return true;
    }
    if !rules.needs.pooling.young_seen
        || !on(rules)
        || body.condition().asleep
        || !may_give(world, rules, ties, body)
    {
        return false;
    }
    hungry_young_seen(world, rules, ties, (id, here), |_| true).is_some()
}

/// **Feeding the young** (D58, the audit of wakes, step 5, the project
/// lead's own point on 26 November 2026): awake, grown, `id` sees a young
/// one hungry near it and feeds it: from what it carries, walking to it
/// first; or, at its camp with nothing in hand, a handful of a heap it
/// laid there (amended 18 December 2026: before, of its hearth's
/// reserve). A perception of the giver, never a wake of the young: the
/// young eats what it is given without a thought of its own. `None`: no
/// young seen hungry, `pooling.young_seen` off, or its own hunger gives
/// way (the hunger bar, [`gives_way`]): then it eats first. With
/// `pooling.giver_care`, the hunger bar no longer decides for the giver:
/// short, it feeds only a young one its care draws it to
/// ([`cares_enough`]).
pub(super) fn feed_young(
    world: &World,
    rules: &Content,
    ties: &mut Ties,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
) -> Option<Decision> {
    let pooling = &rules.needs.pooling;
    if !pooling.young_seen
        || !on(rules)
        || body.condition().asleep
        || !may_give(world, rules, ties, body)
    {
        return None;
    }
    // The hunger bar holds for the giver too (D58, amended 25 November
    // 2026): hungry, and its hunger giving way, it eats; it gives nothing.
    if !pooling.giver_care
        && super::hungry(world, rules, body, Some(mind))
        && gives_way(world, rules, body, mind).is_some()
    {
        return None;
    }
    let short = pooling.giver_care && short_giver(world, rules, body, mind);
    // Starving, it eats first and gives nothing, even to its own (the
    // project lead, 26 November 2026: his hunger bar kept, its floor at
    // `giver_starving_fat_percent` for the giver).
    if short && fat_left_percent(rules, body) < u64::from(pooling.giver_starving_fat_percent) {
        return None;
    }
    let gives = |young: &Body| !short || cares_enough(rules, (body, mind), young);
    let Some((young, at)) = hungry_young_seen(world, rules, ties, (id, here), gives) else {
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
            ties.handed.insert(young);
            if rules.needs.dependence.on() {
                ties.feeding.insert(item, id);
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
        if !at_camp(rules, ties, here, mind) || body.food_room_g(&rules.movement) == 0 {
            return None;
        }
        let (first, not_the_worlds) = first_heap(world, rules, ties, here, mind)?;
        let heap_at = first.at?;
        if near(heap_at, here) {
            ties.counted_meal(not_the_worlds);
            // A handful of its heap for the young: it thinks again at
            // once, the handful in hand.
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
    decision(Intention::move_to(id, target))
}

/// Whether `body` is short as a giver (D58, amended 26 November 2026,
/// `pooling.giver_care`): hungry, or under `giver_short_fat_percent` of
/// its fat reserve left.
fn short_giver(world: &World, rules: &Content, body: &Body, mind: &Mind) -> bool {
    super::hungry(world, rules, body, Some(mind))
        || fat_left_percent(rules, body) < u64::from(rules.needs.pooling.giver_short_fat_percent)
}

/// Whether `young` is its own to go without for, as `mind` knows it (H6,
/// the whisper audit, 12 December 2026: kin known by what was lived or
/// told, [`super::circle::Kinship`]; before, read through the world's
/// parents): its child, or its child's child.
fn own_young(mind: &Mind, young: &Body) -> bool {
    use super::circle::Kinship;
    mind.knows_kin(young.id(), Kinship::Child) || mind.knows_kin(young.id(), Kinship::Grandchild)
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
fn cares_enough(rules: &Content, (body, mind): (&Body, &Mind), young: &Body) -> bool {
    let pooling = &rules.needs.pooling;
    let own = own_young(mind, young);
    let left = fat_left_percent(rules, body);
    if !own && left < u64::from(pooling.giver_kin_only_fat_percent) {
        return false;
    }
    let care = u64::from(mind.care);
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

/// Of the heaps `mind` laid that lie in its campement as it knows them
/// ([`own_heaps`], [`camp_reach`]), the one it believes spoils first,
/// and whether that is not the world's first of them (a measure).
fn first_heap(
    world: &World,
    rules: &Content,
    ties: &Ties,
    here: Pos,
    mind: &Mind,
) -> Option<(Heap, bool)> {
    let in_camp = camp_reach(rules, ties, mind);
    let mut heaps = own_heaps(world, rules, here, mind);
    heaps.retain(|h| h.ends > world.tick().0 && h.at.is_some_and(&in_camp));
    let first = believed_first(&heaps, mind, world.calendar().ticks_per_day())?;
    let worlds = heaps
        .iter()
        .min_by_key(|h| (h.ends, h.item))
        .map(|h| h.item);
    Some((first, worlds != Some(first.item)))
}

/// Where `body` at `here` can eat a heap it laid now ([`heap_meal`]):
/// the heap, where the weighing prices the act (amended 18 December
/// 2026: before, its hearth's reserve priced where the body stood, and
/// with food lying a few steps away, each looked the better from the
/// other, the body walking between them all night).
pub(super) fn hearth_meal_at(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (body, here): (&Body, Pos),
    mind: &Mind,
) -> Option<Pos> {
    heap_meal(world, rules, ties, (body, here), mind).map(|(_, at, _)| at)
}

/// Whether `body` at `here` can eat a heap it laid now, and what: at its
/// camp, of the heaps it laid in its campement, the one it believes
/// spoils first, where it lies, and whether that heap is not the world's
/// first. The act's own conditions, read alike by its proposer
/// ([`eat_at_hearth`]) and by the weighing that offers it (study of the
/// reaches, 15 December 2026).
fn heap_meal(
    world: &World,
    rules: &Content,
    ties: &Ties,
    (_body, here): (&Body, Pos),
    mind: &Mind,
) -> Option<(Heap, Pos, bool)> {
    if !on(rules) || !at_camp(rules, ties, here, mind) {
        return None;
    }
    let (first, not_the_worlds) = first_heap(world, rules, ties, here, mind)?;
    let at = first.at?;
    // Beyond an obstacle its map keeps from here (lot 2 of the mental
    // map, 4 December 2026).
    if mind.barred(world, rules, (here, at)) {
        return None;
    }
    Some((first, at, not_the_worlds))
}

/// **Eating its heaps** (D58, amended 18 December 2026: before, taking
/// from the common reserve, the young first): hungry at its camp, `id`
/// eats a heap it laid there, the one it believes spoils first: walks to
/// it and eats it. `None` when it is not at its camp, it laid nothing it
/// knows lies there, or it could not reach it today.
pub(super) fn eat_at_hearth(
    world: &World,
    rules: &Content,
    ties: &mut Ties,
    (id, body, here): (BodyId, &Body, Pos),
    mind: &mut Mind,
) -> Option<Decision> {
    let (first, at, not_the_worlds) = heap_meal(world, rules, ties, (body, here), mind)?;
    let decision = |intention| {
        Some(Decision {
            intention,
            why: super::Why::Hunger,
        })
    };
    if near(at, here) {
        mind.doing = Doing::Nothing;
        ties.counted_meal(not_the_worlds);
        mind.slot.chooses(super::going::Going::Meal);
        return decision(Intention::Eat {
            body: id,
            item: first.item,
        });
    }
    if mind.doing == Doing::ToHeap(at) && mind.stopped {
        // Stopped short of it: what barred it is kept by its map (lot 2).
        mind.doing = Doing::Nothing;
        return None;
    }
    mind.doing = Doing::ToHeap(at);
    decision(Intention::move_to(id, at))
}

/// Back at its camp, `id` lays at its home, where it sleeps (D70), a heap
/// of what it carries beyond what it keeps: walks there, then lays the
/// heap it believes spoils first among those it can spare (a heap goes
/// when most of it is beyond what it keeps). One heap a thought; it
/// thinks again at once for the next. **An order, named** (D58, amended
/// 18 December 2026: the written step « lay at the reserve », moved to
/// its bed, until the chantier « prévoir à l'avance »).
pub(super) fn put_down(
    world: &World,
    rules: &Content,
    ties: &mut Ties,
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
    // Its store counts what it laid (amended 25 November 2026, then 18
    // December 2026): short of it, it keeps nothing on itself, its arms
    // free to fetch the rest; reached, its store at most.
    let keep = if store_short(world, rules, ties, (id, body), mind) {
        0
    } else {
        total.min(mind.stores.wanted())
    };
    if total <= keep {
        return None;
    }
    // What it believes spoils first goes down first.
    let per_day = world.calendar().ticks_per_day();
    carried.sort_by_key(|h| (h.believed_end(mind, per_day), h.item));
    // A heap goes down when most of it is beyond what it keeps.
    let spare = *carried.iter().find(|h| total - h.kj / 2 >= keep)?;
    let here = body.pos();
    let tile = mind.ways.home;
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
        // Laid to stay, remembered as what it laid (N1: one memory), its
        // food and grams as it lays it.
        if let Some(material) = spare.material {
            let grams = u32::try_from(spare.grams).unwrap_or(u32::MAX);
            mind.handwork
                .lay_heap(spare.item, here, (material, grams), world.tick().0);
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
        // Laying down is held until what it lays is laid (corrected 4
        // December 2026).
        mind.doing = Doing::ToHeap(tile);
        // The next heap is a piece of the same laying down, no new
        // thought (the light brain, lot 3).
        mind.going = Some(super::going::Going::Lay);
        mind.go_on = Some(super::Wake::Hearth);
        news.push(News::PutDown {
            body: id,
            item: spare.item,
            camp: camp_of(ties, mind.ways.home),
            kj: spare.kj,
            at: world.tick().0,
        });
        return Some(Decision {
            intention: Intention::Drop {
                body: id,
                item: spare.item,
            },
            why,
        });
    }
    if mind.doing == Doing::ToHeap(tile) && mind.stopped {
        // Stopped short of it: what barred it is kept by its map (lot 2).
        mind.doing = Doing::Nothing;
        return None;
    }
    mind.doing = Doing::ToHeap(tile);
    Some(Decision {
        intention: Intention::move_to(id, tile),
        why,
    })
}

/// Whether a body's store is short of what it wants (D58, amended 25
/// November 2026, then 18 December 2026, then 21 December 2026): read at
/// its camp, the camp's food seen whole, what it carries its own, short
/// while a trip would bring food it eats before it spoils
/// ([`camp_room_kj`]; before, what it carried and what it laid that it
/// believed still lay there against its store). Never without laying, nor
/// for a child fed by others by age.
pub(super) fn store_short(
    world: &World,
    rules: &Content,
    ties: &mut Ties,
    (id, body): (BodyId, &Body),
    mind: &mut Mind,
) -> bool {
    on(rules)
        && !fed_by_hearth(world, rules, ties, body)
        && camp_room_kj(world, rules, ties, (id, body.pos()), mind) > 0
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
/// ne le fera jamais"): whether a hungry `body`'s hunger gives way, and
/// how hungry it is then: read for a giver whose care is not weighed
/// (without `pooling.giver_care`). By the share of its fat reserve left: hungry,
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

impl Brains {
    /// The camp of a body whose home is `home`: its campement's fire (D64,
    /// a measure for the vivarium).
    #[must_use]
    pub fn hearth_camp(&self, home: Pos) -> Pos {
        camp_of(&self.ties, home)
    }

    /// Who remembers `item` as a heap it laid where it slept, the first
    /// by id (a measure for the vivarium).
    #[must_use]
    pub fn heap_layer(&self, item: ItemId) -> Option<BodyId> {
        self.minds
            .iter()
            .find(|(_, m)| {
                m.handwork
                    .laid
                    .iter()
                    .any(|l| l.item == item && l.food.is_some())
            })
            .map(|(&id, _)| id)
    }

    /// The heaps laid where their layers slept that lie now, each once,
    /// with the fire of its layer's campement and its kilojoules (a
    /// measure for the vivarium).
    #[must_use]
    pub fn laid_heaps(&self, world: &World, rules: &Content) -> Vec<(Pos, u64)> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for mind in self.minds.values() {
            for l in mind.handwork.laid.iter().filter(|l| l.food.is_some()) {
                if !seen.insert(l.item) {
                    continue;
                }
                if let Some(h) = world
                    .item(l.item)
                    .filter(|i| i.pos().is_some())
                    .and_then(|i| heap_of(world, rules, i))
                {
                    out.push((camp_of(&self.ties, mind.ways.home), h.kj));
                }
            }
        }
        out
    }

    /// What the heaps `body` laid and remembers hold now, as they lie, in
    /// kilojoules (a measure for the vivarium).
    #[must_use]
    pub fn laid_kj_of(&self, world: &World, rules: &Content, body: BodyId) -> u64 {
        self.minds.get(&body).map_or(0, |mind| {
            mind.handwork
                .laid
                .iter()
                .filter(|l| l.food.is_some())
                .filter_map(|l| world.item(l.item).filter(|i| i.pos().is_some()))
                .filter_map(|i| heap_of(world, rules, i))
                .map(|h| h.kj)
                .sum()
        })
    }

    /// At dawn: what each put down in its caller's sight yesterday is
    /// counted no more (D56).
    pub(super) fn dawn_laid(&mut self) {
        for mind in self.minds.values_mut() {
            mind.put_seen_kj = 0;
        }
    }

    /// A meal of `kj` eaten by `body` off `item` counted (the dependence
    /// count, the children's lot, 3 December 2026): handed by one who fed
    /// it, that one's; else it fed itself (amended 18 December 2026: the
    /// hearth's pot is gone).
    fn count_meal(
        &mut self,
        world: &World,
        rules: &Content,
        (body, item): (BodyId, ItemId),
        kj: u64,
    ) {
        let dep = &rules.needs.dependence;
        if !dep.on() || !self.minds.contains_key(&body) {
            return;
        }
        let need = world
            .body(body)
            .map_or(1, |b| super::need_kj_per_day(rules, b));
        let handed = self
            .ties
            .feeding
            .get(&item)
            .copied()
            .filter(|&giver| giver != body);
        let Some(mind) = self.minds.get_mut(&body) else {
            return;
        };
        match handed {
            Some(giver) => {
                mind.dependence.fed_by(dep, need, giver, kj);
                // Fed by a hand: an act of help seen (B's « secours »).
                mind.helped.push(giver);
                if let Some(giver) = self.minds.get_mut(&giver) {
                    giver.dependence.gave_to(dep, body, kj);
                }
            }
            None => mind.dependence.fed_self(kj),
        }
    }

    /// What the world did to the food laid this tick: each meal counted
    /// ([`Brains::count_meal`]), and a meal of a heap a body laid itself
    /// what its nightfall reads its laid food's fall for (lot 1 of the
    /// moves).
    pub(super) fn hearth_events(
        &mut self,
        events: &[crate::Event],
        world: &World,
        rules: &Content,
    ) {
        if !on(rules) {
            return;
        }
        for event in events {
            if let crate::Event::BodyAte {
                body,
                item,
                energy_kj,
                ..
            } = event
            {
                self.count_meal(world, rules, (*body, *item), u64::from(*energy_kj));
                if let Some(mind) = self.minds.get_mut(body)
                    && mind
                        .handwork
                        .laid
                        .iter()
                        .any(|l| l.item == *item && l.food.is_some())
                {
                    mind.hearth_ate_kj += u64::from(*energy_kj);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// A hunger that counts ([`super::super::hungry`]).
    const H: u32 = super::super::TEST_HUNGER;
    /// The camp of [`field`].
    const CAMP_AT: Pos = Pos::new(5, 5);
    use super::super::{BEARER_CHUNKS, Food, Land, Lru, Placed, Store, decide};
    use super::*;
    use crate::content::{Fire, Pooling};
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{Event, Gauge, Sex};

    /// The sample content with the fire lit, laying and feeding on, no
    /// thirst felt (felt, it stills the day's hunger, lot S2).
    fn laying() -> Content {
        let mut rules = Content::sample();
        rules.needs.fire = Fire::placeholders();
        rules.needs.pooling = Pooling::placeholders();
        rules.needs.pooling.young_seen = true;
        rules.needs.pooling.giver_care = true;
        rules.needs.thirst_per_day = 0;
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

    /// The store wanted is what one eats at camp (D58, amended 21 December
    /// 2026): a founder remembers its eating at camp in each season; its
    /// meals at its camp teach it, kept with their season (a meal away
    /// teaches nothing); its store reads, for each journée ahead, the
    /// belief of that journée's season; a trip for it is worth what the
    /// camp's food it sees leaves of those journées.
    #[test]
    fn meals_at_camp_teach_each_seasons_eating_there_and_a_trip_is_worth_what_the_camp_leaves() {
        use crate::time::Season;
        let rules = laying();
        let (world, mut brains, ids) = field(&rules, &[(CAMP_AT, 30), (Pos::new(40, 40), 30)]);
        let (home, away) = (ids[0], ids[1]);
        let need = brains.mind(home).unwrap().stores().need_kj();
        for season in Season::ALL {
            assert_eq!(
                brains.mind(home).unwrap().stores().camp_kj(season),
                need * 667 / 1000,
                "the kit: the field's share, each season"
            );
        }
        let berries = rules
            .materials
            .iter()
            .position(|m| m.id == "berries")
            .unwrap();
        let material = u16::try_from(berries).unwrap();
        let meal = |body| Event::BodyAte {
            body,
            item: ItemId(u64::MAX),
            material: "berries".into(),
            grams: 100,
            energy_kj: 1500,
        };
        // Four journées of spring lived, a meal a journée each.
        for _ in 0..4 {
            brains.stores_events(
                &[meal(home), meal(away), Event::DayStarted { day: 2 }],
                &world,
                &rules,
            );
        }
        let (h, a) = (
            brains.mind(home).unwrap().stores(),
            brains.mind(away).unwrap().stores(),
        );
        assert_eq!(h.camp_kj(Season::Spring), 1500, "its meals at camp");
        assert_eq!(a.camp_kj(Season::Spring), 0, "a meal away: none at camp");
        assert_eq!(
            h.camp_kj(Season::Summer),
            need * 667 / 1000,
            "summer not lived"
        );
        let last_of_spring = u64::from(world.calendar().days_per_cycle() / 4 - 1);
        assert_eq!(
            h.eating_ahead(world.calendar(), last_of_spring, 3),
            vec![1500, need * 667 / 1000, need * 667 / 1000],
            "each journée ahead by its season"
        );
        // A lean season of three journées known, berries believed to keep
        // five: its store is three journées of its eating at camp.
        let mind = brains.minds.get_mut(&home).unwrap();
        mind.stores.believing(material, 5);
        mind.stores.heard_lean(3);
        super::super::store::refresh_store(&world, &rules, home, mind);
        assert_eq!(mind.stores.wanted(), 4500, "not its whole eating");
        let ties = Ties::default();
        let room = |world: &World, mind: &mut Mind| {
            camp_room_kj(world, &rules, &ties, (home, CAMP_AT), mind)
        };
        assert_eq!(room(&world, mind), 4500, "nothing at camp: all of it");
        // Berries at camp worth two journées of it: one left to bring;
        // worth three: nothing.
        let per_kg = mind.stores.kj_per_kg(material).unwrap();
        let grams = |kj: u64| u32::try_from(kj * 1000 / per_kg + 1).unwrap();
        let mut world = world;
        world.spawn_item("berries", grams(3000), CAMP_AT);
        let mind = brains.minds.get_mut(&home).unwrap();
        let left = room(&world, mind);
        assert!(left.abs_diff(1500) < 30, "a journée left: {left}");
        world.spawn_item("berries", grams(1500), CAMP_AT);
        assert_eq!(room(&world, mind), 0, "the camp's food covers it: no trip");
    }

    fn hungry(world: &mut World, rules: &Content, id: BodyId, points: u32) {
        let body = world.bodies.iter_mut().find(|b| b.id() == id).unwrap();
        body.condition.deficit_j =
            u64::from(points) * u64::from(rules.needs.kj_per_hunger_point) * 1000;
        body.condition.hunger = Gauge::at(points);
        body.condition.thirst = Gauge::at(0);
    }

    fn think(world: &World, rules: &Content, brains: &mut Brains, id: BodyId) -> Option<Decision> {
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
            ties: &mut brains.ties,
        };
        let mind = brains.minds.get_mut(&id).unwrap();
        decide(world, rules, &mut land, id, mind, 7)
    }

    /// `ticks` of the world and its minds; who ate which thing, and
    /// whether `watched` lay on the ground as that tick began.
    fn live(
        world: &mut World,
        rules: &Content,
        brains: &mut Brains,
        (ticks, watched): (u32, ItemId),
    ) -> Vec<(BodyId, ItemId, bool)> {
        let (mut events, mut ate) = (Vec::new(), Vec::new());
        for _ in 0..ticks {
            events.clear();
            let lying = world.item(watched).and_then(crate::Item::pos).is_some();
            world.step(rules, &mut events);
            ate.extend(events.iter().filter_map(|e| match e {
                Event::BodyAte { body, item, .. } => Some((*body, *item, lying)),
                _ => None,
            }));
            for (_, d) in brains.think(world, rules, &events) {
                world.queue(d.intention);
            }
        }
        ate
    }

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

    #[test]
    fn the_store_is_read_where_it_is_seen_and_the_trip_reads_none_out_of_sight() {
        // D58, amended 21 December 2026 (the project lead: « On calcule
        // pas dans sa tête ce qu'il y a à la réserve au préalable quand on
        // est en train de cueillir »): a gatherer lays an armful at her
        // bed; out gathering beyond her sight of it, her store reads none
        // of it (her trip ends on what she carries), while the meal she
        // remembers at home still reads it as she last saw it; back at
        // her bed, she sees it as it lies: taken while she was away, none.
        let rules = laying();
        let bed = Pos::new(5, 5);
        let map = Map::filled(400, 16, Terrain::Grass).with_camp(5, 5);
        let mut world = World::empty(Calendar::new(1, 7200).unwrap(), map);
        let year = u64::from(world.calendar().days_per_age_year());
        let (mother, other) = (world.spawn_body(bed), world.spawn_body(Pos::new(6, 5)));
        for id in [mother, other] {
            world.set_birth(id, 30 * year, Sex::Female);
        }
        world.step(&rules, &mut Vec::new());
        let mut brains = Brains::new(7);
        brains.adopt(&world, &rules, mother);
        let item = world.spawn_item("berries", 1000, Pos::new(5, 6));
        world.queue(Intention::PickUp { body: mother, item });
        world.step(&rules, &mut Vec::new());
        {
            let mind = brains.minds.get_mut(&mother).unwrap();
            mind.ways.home = bed;
            mind.stores = super::super::Stores::wanting(50_000).knowing(&rules);
            mind.doing = Doing::Home;
        }
        let decision = think(&world, &rules, &mut brains, mother).unwrap();
        assert!(
            matches!(decision.intention, Intention::Drop { item: i, .. } if i == item),
            "{decision:?}"
        );
        world.queue(decision.intention);
        let mut events = Vec::new();
        world.step(&rules, &mut events);
        brains.think(&world, &rules, &events);
        let corner = Pos::new(390, 5);
        assert!(super::super::sight_at(&world, &rules, corner) < 385);
        let mind = &brains.minds[&mother];
        let at_home = seen_laid_kj(&world, &rules, bed, mind);
        assert!(at_home > 0, "at her bed she sees her heap");
        assert_eq!(at_home, laid_kj(&world, &rules, bed, mind));
        assert_eq!(
            seen_laid_kj(&world, &rules, corner, mind),
            0,
            "out of sight"
        );
        assert_eq!(laid_kj(&world, &rules, corner, mind), at_home, "remembered");
        // Taken while she is away (the world's own taking): from the
        // corner she still believes it there; at her bed she sees it gone.
        world.queue(Intention::PickUp { body: other, item });
        world.step(&rules, &mut Vec::new());
        let mind = &brains.minds[&mother];
        assert_eq!(laid_kj(&world, &rules, corner, mind), at_home);
        assert_eq!(seen_laid_kj(&world, &rules, bed, mind), 0, "seen gone");
    }

    #[test]
    fn food_lies_where_its_layer_sleeps_and_feeds_her_child_and_herself() {
        // D58, amended 18 December 2026 (the pile per campement removed):
        // a mother short of her store lays what she carries at her bed;
        // her child, who saw it laid, does not eat it (the interim rule
        // (b)), nor does the neighbour who saw it: the child hungry, she
        // hands it a handful of her heap. Her bed moved a few steps, she
        // still eats her heap when hungry.
        let rules = laying();
        let bed = Pos::new(5, 5);
        let (mut world, mut brains, ids) = field(
            &rules,
            &[(bed, 30), (Pos::new(7, 6), 5), (Pos::new(6, 8), 30)],
        );
        let (mother, child, neighbour) = (ids[0], ids[1], ids[2]);
        // Two armfuls home: short of her store, she lays at her bed all
        // she carries, the second joining the first.
        let mut berries = ItemId(0);
        for _ in 0..2 {
            let item = world.spawn_item("berries", 1000, Pos::new(5, 6));
            world.queue(Intention::PickUp { body: mother, item });
            world.step(&rules, &mut Vec::new());
            {
                let mind = brains.minds.get_mut(&mother).unwrap();
                mind.ways.home = bed;
                mind.stores = super::super::Stores::wanting(50_000).knowing(&rules);
                mind.doing = Doing::Home;
            }
            let decision = think(&world, &rules, &mut brains, mother).unwrap();
            assert!(
                matches!(decision.intention, Intention::Drop { item: i, .. } if i == item),
                "{decision:?}"
            );
            world.queue(decision.intention);
            let mut events = Vec::new();
            world.step(&rules, &mut events);
            brains.think(&world, &rules, &events);
            if berries == ItemId(0) {
                berries = item;
            }
        }
        assert_eq!(world.item(berries).and_then(crate::Item::pos), Some(bed));
        assert_eq!(world.item(berries).map(crate::Item::mass_g), Some(2000));
        assert_eq!(
            world.item(berries).and_then(crate::Item::laid_by),
            Some(mother)
        );
        let laid = brains.minds[&mother].handwork.laid.clone();
        assert!(
            laid.iter()
                .any(|l| l.item == berries && l.stays && l.food.is_some()),
            "she remembers her heap: {laid:?}"
        );
        assert!(laid_kj(&world, &rules, bed, &brains.minds[&mother]) > 0);
        for seer in [child, neighbour] {
            assert!(brains.minds[&seer].whose.another_s(berries), "seen laid");
        }
        // The child hungry, the neighbour too: neither eats it; her
        // child is handed a handful of it.
        hungry(&mut world, &rules, child, H);
        hungry(&mut world, &rules, neighbour, H);
        for id in [mother, neighbour] {
            brains
                .minds
                .get_mut(&id)
                .unwrap()
                .wake(crate::brain::Wake::Other);
        }
        let before = world.item(berries).map_or(0, crate::Item::mass_g);
        let ate = live(&mut world, &rules, &mut brains, (200, berries));
        assert!(
            !ate.contains(&(child, berries, true)),
            "the child ate no heap lying"
        );
        assert!(
            !ate.iter().any(|&(b, i, _)| b == neighbour && i == berries),
            "nor the neighbour"
        );
        assert!(
            ate.iter().any(|&(b, _, _)| b == child),
            "the child was fed: {ate:?}"
        );
        let after = world.item(berries).map_or(0, crate::Item::mass_g);
        assert!(after < before, "from her heap: {before} g, then {after} g");
        // Her bed moved three steps: hungry, she still eats her heap.
        brains.minds.get_mut(&mother).unwrap().ways.home = Pos::new(8, 5);
        hungry(&mut world, &rules, mother, H);
        brains
            .minds
            .get_mut(&mother)
            .unwrap()
            .wake(crate::brain::Wake::Other);
        let ate = live(&mut world, &rules, &mut brains, (200, berries));
        assert!(
            ate.contains(&(mother, berries, true)),
            "she ate her heap: {ate:?}"
        );
    }
}
