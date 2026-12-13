//! Natural items: what the ground itself drops (dead wood under the trees,
//! pebbles by the water), made per chunk from the seed and the content's
//! spawn rules, never stored (D31). Only what a body touches becomes a
//! stored item; the natural ones taken are remembered, with the journée
//! they were taken, so they do not come back before their rule's law
//! brings them back (the dead wood, block 2, lot B1). A chunk's natural
//! items depend on its tiles, their neighbourhood and the meadow trees
//! around ([`Crowns`]) alone: any chunk, in any order, gives the same
//! items.

use crate::content::{ByHabitat, Spawn};
use crate::r#gen::hash;
use crate::r#gen::scatter::purpose;
use crate::map::{CHUNK_SIZE, ChunkPos, Map, Pos, Terrain};
use crate::woods::Habitat;
use crate::{Item, ItemId, Place, Tick};

/// The bit that marks a natural item's id; below it, the chunk (two
/// fields of `CHUNK_BITS`) and the slot (`SLOT_BITS`). All of it under
/// 2^53, so a client reading JSON numbers as floats keeps ids exact.
pub const NATURAL: u64 = 1 << 52;
/// Bits per chunk coordinate: chunks 0 to 262,143 on each axis, 8,388 km.
const CHUNK_BITS: u32 = 18;
/// Bits of a slot: the tile in its chunk (10 bits) and the spawn rule (6).
const SLOT_BITS: u32 = 16;
const RULE_BITS: u32 = 6;
/// Spawn rules a natural item's id can tell apart.
pub const MOST_RULES: usize = 1 << RULE_BITS;

/// The id of the natural item of `rule` on `tile`, or `None` outside the
/// chunks ids can name.
#[must_use]
pub fn natural_id(tile: Pos, rule: usize) -> Option<ItemId> {
    let chunk = tile.chunk();
    let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
    let limit = 1_i64 << CHUNK_BITS;
    if !(0..limit).contains(&i64::from(chunk.x))
        || !(0..limit).contains(&i64::from(chunk.y))
        || rule >= MOST_RULES
    {
        return None;
    }
    let origin = chunk.origin();
    let index =
        u64::try_from((tile.y - origin.y) * side + (tile.x - origin.x)).expect("in its chunk");
    let slot = index << RULE_BITS | u64::try_from(rule).expect("few rules");
    let cx = u64::try_from(chunk.x).expect("checked");
    let cy = u64::try_from(chunk.y).expect("checked");
    Some(ItemId(
        NATURAL | cx << (CHUNK_BITS + SLOT_BITS) | cy << SLOT_BITS | slot,
    ))
}

/// Whether `id` names a natural item.
#[must_use]
pub fn is_natural(id: ItemId) -> bool {
    id.0 & NATURAL != 0 && id.0 < NATURAL << 1
}

/// The chunk a natural item's id names (where it lies until taken).
#[must_use]
pub fn chunk_of(id: ItemId) -> ChunkPos {
    let mask = (1_u64 << CHUNK_BITS) - 1;
    let x = (id.0 >> (CHUNK_BITS + SLOT_BITS)) & mask;
    let y = (id.0 >> SLOT_BITS) & mask;
    ChunkPos::new(
        i32::try_from(x).expect("18 bits"),
        i32::try_from(y).expect("18 bits"),
    )
}

/// The slot of a natural item's id in its chunk: its tile and its spawn
/// rule, what [`crate::changes::ChunkChanges::taken`] remembers.
#[must_use]
pub fn slot_of(id: ItemId) -> u16 {
    u16::try_from(id.0 & ((1 << SLOT_BITS) - 1)).expect("sixteen bits")
}

/// The id of the natural item in `slot` of `chunk` ([`slot_of`]), or
/// `None` outside the chunks ids can name.
#[must_use]
pub fn natural_in_slot(chunk: ChunkPos, slot: u16) -> Option<ItemId> {
    let limit = 1_i64 << CHUNK_BITS;
    if !(0..limit).contains(&i64::from(chunk.x)) || !(0..limit).contains(&i64::from(chunk.y)) {
        return None;
    }
    let cx = u64::try_from(chunk.x).expect("checked");
    let cy = u64::try_from(chunk.y).expect("checked");
    Some(ItemId(
        NATURAL | cx << (CHUNK_BITS + SLOT_BITS) | cy << SLOT_BITS | u64::from(slot),
    ))
}

/// The natural items of `chunk` on `map`, under the `spawns` rules and the
/// world's `seed`, in slot order: on each tile, for each rule of its
/// terrain (or habitat, [`Spawn::by_habitat`]) whose `near` holds, a
/// piece with the rule's chance; `crowns` the meadow trees' around.
#[must_use]
pub fn natural_items(
    map: &Map,
    spawns: &[Spawn],
    (seed, crowns): (u64, &Crowns),
    chunk: ChunkPos,
) -> Vec<Item> {
    natural_spots(map, spawns, (seed, crowns), chunk)
        .into_iter()
        .map(|spot| item_of(spawns, spot))
        .collect()
}

/// The item a spot of [`natural_spots`] names.
pub(crate) fn item_of(spawns: &[Spawn], (id, tile, rule): Spot) -> Item {
    Item::natural(id, &spawns[rule], tile)
}

/// Where the ground drops a thing in a chunk ([`natural_spots`]): the
/// natural item's id, its tile and the spawn rule that drops it.
pub type Spot = (ItemId, Pos, usize);

/// The things the ground itself drops in `chunk`, taken or not, as
/// [`natural_items`] makes them, tile after tile (rows first) and rule
/// after rule, without making the items: what a body's hands read near it
/// (lesson 3, 7 December 2026).
#[must_use]
pub fn natural_spots(
    map: &Map,
    spawns: &[Spawn],
    (seed, crowns): (u64, &Crowns),
    chunk: ChunkPos,
) -> Vec<Spot> {
    let mut out = Vec::new();
    let origin = chunk.origin();
    let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
    let mut near = NearChunk::new(map, spawns, origin);
    for dy in 0..side {
        for dx in 0..side {
            let tile = Pos::new(origin.x + dx, origin.y + dy);
            let Some(terrain) = map.get(tile) else {
                continue;
            };
            for (rule, spawn) in spawns.iter().enumerate() {
                let chance = chance(map, spawn, (tile, terrain), crowns);
                if chance == 0 || roll(seed, tile, rule) >= u64::from(chance) {
                    continue;
                }
                if near.holds(tile, spawn)
                    && let Some(id) = natural_id(tile, rule)
                {
                    out.push((id, tile, rule));
                }
            }
        }
    }
    out
}

/// The pieces a thousand tiles `spawn` drops on `tile`, of `terrain`: its
/// `per_thousand` on its terrain; for a rule by habitat, its habitat's
/// stock, or a meadow tree's under its crown, on grass or forest. A map
/// with no woods (a filled one) counts its forest as wood.
fn chance(map: &Map, spawn: &Spawn, (tile, terrain): (Pos, Terrain), crowns: &Crowns) -> u32 {
    let Some(by) = &spawn.by_habitat else {
        return if spawn.terrain == terrain {
            spawn.per_thousand
        } else {
            0
        };
    };
    if !matches!(terrain, Terrain::Grass | Terrain::Forest) {
        return 0;
    }
    let habitat = match map.habitat(tile) {
        Habitat::None if terrain == Terrain::Forest => Habitat::Wood,
        habitat => habitat,
    };
    let kg = by.kg_per_ha.get(&habitat).copied().unwrap_or(0);
    let kg = if crowns.holds(tile) {
        kg.max(by.lone_kg_per_ha)
    } else {
        kg
    };
    ByHabitat::per_thousand(kg, spawn.piece_g)
}

/// The tiles of a chunk under the crown of a tree standing in the meadow
/// (a lone tree, a group by the water), where a rule by habitat drops its
/// `lone_kg_per_ha` ([`crate::content::ByHabitat`]): made from the
/// trees of the chunk and of the eight around, as the seed placed them
/// (a felled tree's wood still lies where it fell). Empty for a world
/// whose rules drop nothing under meadow trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crowns {
    origin: Pos,
    /// A bit a tile of the chunk, rows first; empty: none.
    under: Vec<u64>,
}

impl Crowns {
    /// No tile under a meadow tree.
    #[must_use]
    pub fn none() -> Self {
        Self {
            origin: Pos::new(0, 0),
            under: Vec::new(),
        }
    }

    /// How far the crowns of `spawns`' rules reach, in tiles; 0 when no
    /// rule drops anything under a meadow tree.
    #[must_use]
    pub fn reach(spawns: &[Spawn]) -> i32 {
        spawns
            .iter()
            .filter_map(|s| s.by_habitat.as_ref())
            .filter(|b| b.lone_kg_per_ha > 0)
            .map(|b| i32::try_from(b.crown_tiles).unwrap_or(0))
            .max()
            .unwrap_or(0)
    }

    /// The tiles of `chunk` within `reach` tiles (a disc) of the trunk of
    /// a meadow tree among `trees` (the chunk's and its neighbours').
    #[must_use]
    pub fn of(chunk: ChunkPos, trees: &[crate::trees::Tree], reach: i32) -> Self {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
        let origin = chunk.origin();
        let mut under = Vec::new();
        if reach <= 0 {
            return Self { origin, under };
        }
        for trunk in trees
            .iter()
            .filter(|t| t.key.grid == crate::trees::TreeGrid::Meadow)
            .map(|t| t.at.tile())
        {
            let (x0, y0) = (trunk.x - origin.x, trunk.y - origin.y);
            if x0 + reach < 0 || y0 + reach < 0 || x0 - reach >= side || y0 - reach >= side {
                continue;
            }
            if under.is_empty() {
                under = vec![0; usize::try_from(side * side / 64).expect("small")];
            }
            for y in (y0 - reach).max(0)..=(y0 + reach).min(side - 1) {
                for x in (x0 - reach).max(0)..=(x0 + reach).min(side - 1) {
                    if (x - x0).pow(2) + (y - y0).pow(2) <= reach * reach {
                        let i = usize::try_from(y * side + x).expect("in the chunk");
                        under[i / 64] |= 1 << (i % 64);
                    }
                }
            }
        }
        Self { origin, under }
    }

    /// Whether `tile`, of this chunk, lies under a meadow tree's crown.
    #[must_use]
    pub fn holds(&self, tile: Pos) -> bool {
        if self.under.is_empty() {
            return false;
        }
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
        let (x, y) = (tile.x - self.origin.x, tile.y - self.origin.y);
        if !(0..side).contains(&x) || !(0..side).contains(&y) {
            return false;
        }
        let i = usize::try_from(y * side + x).expect("in the chunk");
        self.under[i / 64] & (1 << (i % 64)) != 0
    }
}

/// The tile a natural item's id names, read from the id alone, with no
/// map and no roll: where the piece lies if the ground drops it at all.
/// `None` for an id that is not a natural item's or that names no tile of
/// its chunk. What an act on a far item is judged by before anything is
/// made of it (`World::sight`).
#[must_use]
pub fn tile_of(id: ItemId) -> Option<Pos> {
    if !is_natural(id) {
        return None;
    }
    let slot = id.0 & ((1 << SLOT_BITS) - 1);
    let index = i32::try_from(slot >> RULE_BITS).expect("a tile of its chunk");
    let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
    if index >= side * side {
        return None;
    }
    let origin = chunk_of(id).origin();
    Some(Pos::new(origin.x + index % side, origin.y + index / side))
}

/// The natural item `id` names, if the ground drops it: the very piece
/// [`natural_items`] lists for its chunk, found alone in a few hundred
/// nanoseconds instead of making the whole chunk's; `crowns` its
/// chunk's. `None` for an id that is not a natural item's, that names no
/// rule or no tile, or whose roll fails.
#[must_use]
pub fn natural_item(
    map: &Map,
    spawns: &[Spawn],
    (seed, crowns): (u64, &Crowns),
    id: ItemId,
) -> Option<Item> {
    let (tile, spawn) = natural_lies(map, spawns, (seed, crowns), id)?;
    Some(Item::natural(id, spawn, tile))
}

/// Where the natural item `id` lies and the rule that drops it, if the
/// ground drops it: [`natural_item`] without making the item (its
/// material's text is not copied). `None` as for [`natural_item`].
pub(crate) fn natural_lies<'s>(
    map: &Map,
    spawns: &'s [Spawn],
    (seed, crowns): (u64, &Crowns),
    id: ItemId,
) -> Option<(Pos, &'s Spawn)> {
    if !is_natural(id) {
        return None;
    }
    let slot = id.0 & ((1 << SLOT_BITS) - 1);
    let rule = usize::try_from(slot & ((1 << RULE_BITS) - 1)).expect("few rules");
    let tile = tile_of(id)?;
    let spawn = spawns.get(rule)?;
    let terrain = map.get(tile)?;
    // The roll first: cheap, and most tiles drop nothing; the water around
    // is read only for a tile whose roll holds (the light brain, lot 4:
    // the same answer, 81 tiles read less often).
    if roll(seed, tile, rule) >= u64::from(chance(map, spawn, (tile, terrain), crowns))
        || !near_enough(map, tile, spawn)
    {
        return None;
    }
    Some((tile, spawn))
}

/// Whether the piece taken from `slot` of `chunk` comes back on the
/// journée `today`, taken on the journée `day` (block 2, lot B1): each
/// journée, a draw from the seed at the rule's chance a cycle spread over
/// the cycle's `days_per_cycle` journées, so a piece comes back after
/// `1000 / permille` cycles on average (5 at 200): the stock rots at that
/// share a year and as much falls again.
#[must_use]
pub fn comes_back(
    seed: u64,
    (chunk, slot): (ChunkPos, u16),
    (day, today): (u64, u64),
    (permille, days_per_cycle): (u32, u32),
) -> bool {
    if permille == 0 || today <= day {
        return false;
    }
    #[allow(
        clippy::cast_sign_loss,
        reason = "a chunk's coordinates as the hash's words, the sign kept in the bits"
    )]
    let draw = hash(&[
        seed ^ purpose::NATURAL_BACK,
        chunk.x as u64,
        chunk.y as u64,
        u64::from(slot),
        day,
        today,
    ]);
    draw % (1000 * u64::from(days_per_cycle.max(1))) < u64::from(permille)
}

impl Item {
    /// The piece `spawn` drops on `tile`: its material's mass, as old as
    /// the world (tick 0).
    fn natural(id: ItemId, spawn: &Spawn, tile: Pos) -> Self {
        Self {
            id,
            material: spawn.material.clone(),
            mass_g: spawn.piece_g.max(1),
            made: Tick(0),
            place: Place::Ground { pos: tile },
            hollow_ml: 0,
            within: None,
            laid_by: None,
        }
    }
}

/// The roll of `rule` on `tile`, 0 to 999: the piece is there when it is
/// under the rule's chance.
#[allow(
    clippy::cast_sign_loss,
    reason = "values checked non-negative by the surrounding rule"
)]
fn roll(seed: u64, tile: Pos, rule: usize) -> u64 {
    hash(&[
        seed ^ purpose::NATURAL_ITEM,
        tile.x as u64,
        tile.y as u64,
        rule as u64,
    ]) % 1000
}

/// A rule with `near` holds within that many tiles (eight-way) of its
/// terrain; one without always does.
/// The tiles of a chunk near the terrains the spawn rules ask for, as
/// [`near_enough`] tells them one by one: the chunk and the farthest
/// reach around it read once, then, for each terrain and reach asked, the
/// chunk's tiles with that terrain within their square (lot 2 of the
/// tables, 8 December 2026: the square read again around each tile cost
/// a run 0.5 % of its instructions). Read only when a tile asks.
struct NearChunk<'a> {
    map: &'a Map,
    origin: Pos,
    /// The farthest reach of the rules.
    reach: i32,
    /// The chunk and `reach` tiles around, rows first; read at the first ask.
    window: Vec<Option<Terrain>>,
    /// For each terrain and reach asked, the chunk's tiles near it, rows
    /// first.
    near: Vec<((Terrain, i32), Vec<bool>)>,
}

impl<'a> NearChunk<'a> {
    fn new(map: &'a Map, spawns: &[Spawn], origin: Pos) -> Self {
        let reach = spawns
            .iter()
            .filter_map(|s| s.near.as_ref())
            .map(|n| i32::try_from(n.within).expect("a short reach"))
            .max()
            .unwrap_or(0);
        Self {
            map,
            origin,
            reach,
            window: Vec::new(),
            near: Vec::new(),
        }
    }

    /// Whether `spawn` may drop a piece on `tile`, of this chunk, for its
    /// `near`: [`near_enough`].
    fn holds(&mut self, tile: Pos, spawn: &Spawn) -> bool {
        let Some(near) = &spawn.near else {
            return true;
        };
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
        let r = i32::try_from(near.within).expect("a short reach");
        let key = (near.terrain, r);
        let at = if let Some(at) = self.near.iter().position(|(k, _)| *k == key) {
            at
        } else {
            let tiles = self.tiles_near(key);
            self.near.push((key, tiles));
            self.near.len() - 1
        };
        let (x, y) = (tile.x - self.origin.x, tile.y - self.origin.y);
        self.near[at].1[usize::try_from(y * side + x).expect("in the chunk")]
    }

    /// The chunk's tiles with `terrain` within `r` tiles, rows first.
    fn tiles_near(&mut self, (terrain, r): (Terrain, i32)) -> Vec<bool> {
        let side = i32::try_from(CHUNK_SIZE).expect("small chunk");
        let (reach, wide) = (self.reach, side + 2 * self.reach);
        if self.window.is_empty() {
            let (map, o) = (self.map, self.origin);
            self.window = (-reach..side + reach)
                .flat_map(|y| {
                    (-reach..side + reach).map(move |x| map.get(Pos::new(o.x + x, o.y + y)))
                })
                .collect();
        }
        let at = |x: i32, y: i32| usize::try_from(y * wide + x).expect("in the window");
        // Each row of the window: the chunk's columns with the terrain
        // within `r` along the row; then down each column.
        let mut rows = vec![false; usize::try_from(wide * side).expect("small")];
        for y in 0..wide {
            for x in 0..side {
                rows[usize::try_from(y * side + x).expect("small")] = (reach + x - r
                    ..=reach + x + r)
                    .any(|wx| self.window[at(wx, y)] == Some(terrain));
            }
        }
        (0..side)
            .flat_map(|y| (0..side).map(move |x| (x, y)))
            .map(|(x, y)| {
                (reach + y - r..=reach + y + r)
                    .any(|wy| rows[usize::try_from(wy * side + x).expect("small")])
            })
            .collect()
    }
}

fn near_enough(map: &Map, tile: Pos, spawn: &Spawn) -> bool {
    let Some(near) = &spawn.near else {
        return true;
    };
    let r = i32::try_from(near.within).expect("a short reach");
    (-r..=r).any(|dy| {
        (-r..=r).any(|dx| map.get(Pos::new(tile.x + dx, tile.y + dy)) == Some(near.terrain))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{Near, Spawn};
    use crate::map::Terrain;

    fn rules() -> Vec<Spawn> {
        vec![
            Spawn {
                material: "branch".to_owned(),
                terrain: Terrain::Forest,
                per_thousand: 60,
                near: None,
                by_habitat: None,
                back_permille_per_cycle: 0,
                piece_g: 1500,
            },
            Spawn {
                material: "pebble".to_owned(),
                terrain: Terrain::Grass,
                per_thousand: 90,
                near: Some(Near {
                    terrain: Terrain::Water,
                    within: 4,
                }),
                by_habitat: None,
                back_permille_per_cycle: 0,
                piece_g: 600,
            },
        ]
    }

    #[test]
    fn a_chunk_read_once_tells_the_tiles_near_as_each_tile_alone() {
        let map = Map::valley(256, 256, 4);
        let spawns: Vec<Spawn> = [
            (Terrain::Grass, Terrain::Water, 4),
            (Terrain::Grass, Terrain::Water, 1),
            (Terrain::Forest, Terrain::Rock, 3),
            (Terrain::Grass, Terrain::Forest, 0),
            (Terrain::Forest, Terrain::Grass, 2),
        ]
        .into_iter()
        .map(|(on, terrain, within)| Spawn {
            material: "pebble".to_owned(),
            terrain: on,
            per_thousand: 1000,
            near: Some(Near { terrain, within }),
            by_habitat: None,
            back_permille_per_cycle: 0,
            piece_g: 1,
        })
        .collect();
        for chunk in [(0, 0), (3, 4), (7, 7), (4, 0), (0, 5), (8, 2)] {
            let chunk = ChunkPos::new(chunk.0, chunk.1);
            let origin = chunk.origin();
            let mut near = NearChunk::new(&map, &spawns, origin);
            for y in 0..32 {
                for x in 0..32 {
                    let tile = Pos::new(origin.x + x, origin.y + y);
                    for spawn in &spawns {
                        assert_eq!(
                            near.holds(tile, spawn),
                            near_enough(&map, tile, spawn),
                            "{tile:?} {:?}",
                            spawn.near
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_piece_taken_comes_back_after_five_cycles_on_average_never_before_it_was_taken() {
        // Block 2, lot B1: 200 thousandths a cycle (k = 0.2 a year), a
        // cycle of 64 journées: 320 journées on average, the draw keyed
        // on the journée taken and the journée now.
        let (per_cycle, mut total, n) = (64_u32, 0_u64, 2000_u64);
        for slot in 0..n {
            let (chunk, slot) = (ChunkPos::new(3, -2), u16::try_from(slot).unwrap());
            let day = 10 + u64::from(slot % 7);
            assert!(!comes_back(9, (chunk, slot), (day, day), (200, per_cycle)));
            let back = (day + 1..day + 100_000)
                .find(|&today| comes_back(9, (chunk, slot), (day, today), (200, per_cycle)))
                .unwrap();
            total += back - day;
        }
        let mean = total / n;
        assert!((290..=350).contains(&mean), "{mean} journées");
        assert!(!comes_back(
            9,
            (ChunkPos::new(0, 0), 1),
            (0, 500),
            (0, per_cycle)
        ));
    }

    #[test]
    fn natural_ids_name_their_chunk_and_stay_under_two_to_the_53() {
        for (tile, rule) in [
            (Pos::new(0, 0), 0),
            (Pos::new(3071, 2048), 1),
            (Pos::new(8_388_000, 5), 63),
        ] {
            let id = natural_id(tile, rule).expect("in range");
            assert!(is_natural(id));
            assert!(id.0 < 1 << 53, "{id:?}");
            assert_eq!(chunk_of(id), tile.chunk());
            assert_eq!(natural_in_slot(tile.chunk(), slot_of(id)), Some(id));
        }
        assert_eq!(natural_in_slot(ChunkPos::new(-1, 0), 0), None);
        assert_eq!(natural_id(Pos::new(-1, 0), 0), None);
        assert_eq!(natural_id(Pos::new(0, 0), MOST_RULES), None);
        assert!(!is_natural(ItemId(12)));
        // Every slot of a chunk is a different id.
        let ids: std::collections::BTreeSet<_> = (0..32)
            .flat_map(|y| {
                (0..32).flat_map(move |x| (0..2).map(move |r| natural_id(Pos::new(x, y), r)))
            })
            .collect();
        assert_eq!(ids.len(), 32 * 32 * 2);
    }

    #[test]
    fn the_spots_of_a_chunk_are_its_natural_items() {
        // Lesson 3 (7 December 2026): what the hands read near them, drawn
        // once a chunk, is the chunk's natural items, in their order.
        let map = Map::valley(256, 256, 4);
        let spawns = rules();
        for cy in 0..8 {
            for cx in 0..8 {
                let chunk = ChunkPos::new(cx, cy);
                let items: Vec<(ItemId, Pos, String)> =
                    natural_items(&map, &spawns, (4, &Crowns::none()), chunk)
                        .into_iter()
                        .map(|i| (i.id, i.pos().expect("lies"), i.material))
                        .collect();
                let spots: Vec<(ItemId, Pos, String)> =
                    natural_spots(&map, &spawns, (4, &Crowns::none()), chunk)
                        .into_iter()
                        .map(|(id, at, rule)| (id, at, spawns[rule].material.clone()))
                        .collect();
                assert_eq!(spots, items, "{chunk:?}");
            }
        }
    }

    #[test]
    fn one_natural_item_is_found_alone_as_among_its_chunk() {
        let map = Map::valley(256, 256, 4);
        let spawns = rules();
        let mut listed = 0;
        for cy in 0..8 {
            for cx in 0..8 {
                let chunk = ChunkPos::new(cx, cy);
                let items = natural_items(&map, &spawns, (4, &Crowns::none()), chunk);
                let ids: std::collections::BTreeSet<ItemId> = items.iter().map(|i| i.id).collect();
                for item in &items {
                    assert_eq!(
                        natural_item(&map, &spawns, (4, &Crowns::none()), item.id).as_ref(),
                        Some(item)
                    );
                    listed += 1;
                }
                // Every other slot of the chunk names nothing.
                let origin = chunk.origin();
                for index in 0..32 * 32 {
                    for rule in 0..4 {
                        let tile = Pos::new(origin.x + index % 32, origin.y + index / 32);
                        let id = natural_id(tile, rule).expect("in range");
                        assert_eq!(
                            natural_item(&map, &spawns, (4, &Crowns::none()), id).is_some(),
                            ids.contains(&id)
                        );
                    }
                }
            }
        }
        assert!(listed > 100, "{listed} items");
        assert_eq!(
            natural_item(&map, &spawns, (4, &Crowns::none()), ItemId(12)),
            None,
            "a stored id"
        );
        assert_eq!(
            natural_item(&map, &spawns, (5, &Crowns::none()), ItemId(12)),
            None
        );
    }

    #[test]
    fn a_chunk_gives_the_same_items_alone_or_among_its_neighbours() {
        let map = Map::valley(256, 256, 4);
        let spawns = rules();
        let mut all = Vec::new();
        for cy in 0..8 {
            for cx in 0..8 {
                all.extend(natural_items(
                    &map,
                    &spawns,
                    (4, &Crowns::none()),
                    ChunkPos::new(cx, cy),
                ));
            }
        }
        // In reverse order, each chunk alone: the same items.
        let mut again = Vec::new();
        for cy in (0..8).rev() {
            for cx in (0..8).rev() {
                let mut chunk =
                    natural_items(&map, &spawns, (4, &Crowns::none()), ChunkPos::new(cx, cy));
                chunk.extend(again);
                again = chunk;
            }
        }
        assert_eq!(all.len(), again.len());
        let key = |i: &Item| i.id;
        all.sort_by_key(key);
        again.sort_by_key(key);
        assert_eq!(all, again);
        assert!(all.len() > 100, "{} items", all.len());
        // Where the rules say: branches in the forest, pebbles near water;
        // each the piece's mass, as old as the world.
        for item in &all {
            let pos = item.pos().expect("on the ground");
            match item.material() {
                "branch" => assert_eq!(map.get(pos), Some(Terrain::Forest)),
                "pebble" => assert_eq!(map.get(pos), Some(Terrain::Grass)),
                other => panic!("{other}"),
            }
            let piece = if item.material() == "branch" {
                1500
            } else {
                600
            };
            assert_eq!(item.mass_g(), piece);
            assert_eq!(item.made(), Tick(0));
            assert_eq!(chunk_of(item.id), pos.chunk());
        }
    }
}
