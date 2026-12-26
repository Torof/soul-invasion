//! The flora's foyers in shadow (D80, 26 December 2026): measures only.
//! The law of the foyers ([`sim::flora::plants_by_law`]) worked out
//! beside the placement that makes the world ([`sim::flora::plants_in`]),
//! read by nothing in the simulation.
//!
//! - **After a run** ([`camps`]): for each start camp, how far the
//!   nearest plant of each kind bearing food stands under both
//!   placements, and the kinds missing within a journée's walk
//!   ([`WALK_TILES`]).
//! - **Without a run** ([`study`], `--foyers DIR`): every chunk of the
//!   map placed both ways (the plants of each kind counted, the cost of a
//!   chunk timed), and the plants of a few views written for the sheets.
//!
//! The world is not touched: a run gives the same world with it as
//! without it.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use sim::World;
use sim::content::Content;
use sim::flora::{self, Foyers, Plant, TreeAt};
use sim::map::{CHUNK_SIZE, ChunkPos, Pos, Terrain};

/// A journée's walk from home, in tiles: nine gatherings in ten end
/// nearer their gatherer's home (`gather_tiles_p90` of the first cycle of
/// the 96-journée run of seed 611 on C′, 26 December 2026).
pub const WALK_TILES: i32 = 666;

/// A chunk's side, in tiles.
fn side() -> i32 {
    i32::try_from(CHUNK_SIZE).expect("small chunk")
}

/// Both placements of a world's chunks.
struct Both<'a> {
    world: &'a World,
    content: &'a Content,
    foyers: Foyers,
    /// Time spent placing, each way.
    spent: [Duration; 2],
}

impl<'a> Both<'a> {
    fn new(world: &'a World, content: &'a Content) -> Self {
        Self {
            world,
            content,
            foyers: Foyers::new(&content.flora),
            spent: [Duration::ZERO; 2],
        }
    }

    /// The plants of `chunk`: as the world places them, and by the law.
    fn plants(&mut self, chunk: ChunkPos) -> [Vec<Plant>; 2] {
        let around: Vec<_> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| ChunkPos::new(chunk.x + dx, chunk.y + dy)))
            .map(|near| self.world.trees_in(near))
            .collect();
        let near: Vec<TreeAt<'_>> = around
            .iter()
            .flat_map(|trees| trees.iter())
            .map(|tree| TreeAt {
                at: tree.at,
                species: self.content.species[tree.species].id.as_str(),
            })
            .collect();
        let (map, kinds, seed) = (self.world.map(), &self.content.flora, self.world.seed());
        let started = Instant::now();
        let today = flora::plants_in(map, kinds, &near, seed, chunk);
        let between = Instant::now();
        let law = flora::plants_by_law(map, kinds, &near, seed, chunk, &self.foyers);
        self.spent[0] += between - started;
        self.spent[1] += between.elapsed();
        [today, law]
    }

    /// Whether kind `k` bears food.
    fn food(&self, k: usize) -> bool {
        let id = &self.content.flora[k].id;
        self.content.crops.iter().any(|crop| &crop.on == id)
    }
}

/// The distance from `camp` to the point `(x, y)` (the map's
/// millimetres), in millimetres.
fn far(camp: Pos, x: i64, y: i64) -> u64 {
    let (dx, dy) = (
        x - i64::from(camp.x) * 1000 - 500,
        y - i64::from(camp.y) * 1000 - 500,
    );
    (dx * dx + dy * dy).unsigned_abs().isqrt()
}

/// For each of `camps`: per kind bearing food, the nearest plant within a
/// journée's walk under both placements and the nearest foyer on the map,
/// in metres; and the kinds missing within the walk, each way.
#[must_use]
pub fn camps(world: &World, content: &Content, camps: &[Pos]) -> Value {
    let mut both = Both::new(world, content);
    measure(&mut both, camps)
}

fn measure(both: &mut Both<'_>, camps: &[Pos]) -> Value {
    let map = both.world.map();
    let kinds = &both.content.flora;
    let walk = u64::try_from(WALK_TILES).expect("positive") * 1000;
    let last = Pos::new(
        i32::try_from(map.width()).expect("fits") - 1,
        i32::try_from(map.height()).expect("fits") - 1,
    );
    let hearts: Vec<Vec<(i64, i64, u64)>> = (0..kinds.len())
        .map(|k| {
            if both.food(k) {
                flora::foyers_within(
                    map,
                    kinds,
                    both.world.seed(),
                    &both.foyers,
                    k,
                    Pos::new(0, 0),
                    last,
                )
            } else {
                Vec::new()
            }
        })
        .collect();
    let told: Vec<Value> = camps
        .iter()
        .map(|&camp| {
            let mut nearest = vec![[u64::MAX; 2]; kinds.len()];
            let (lo, hi) = (
                Pos::new(camp.x - WALK_TILES, camp.y - WALK_TILES).chunk(),
                Pos::new(camp.x + WALK_TILES, camp.y + WALK_TILES).chunk(),
            );
            for cy in lo.y..=hi.y {
                for cx in lo.x..=hi.x {
                    for (way, plants) in both.plants(ChunkPos::new(cx, cy)).iter().enumerate() {
                        for plant in plants {
                            let k = usize::from(plant.kind);
                            let d = far(camp, i64::from(plant.at.x), i64::from(plant.at.y));
                            nearest[k][way] = nearest[k][way].min(d);
                        }
                    }
                }
            }
            let metres = |mm: u64| (mm <= walk).then_some(mm / 1000);
            let mut missing = [Vec::new(), Vec::new()];
            let mut per_kind = Vec::new();
            for (k, kind) in kinds.iter().enumerate() {
                if !both.food(k) {
                    continue;
                }
                for way in 0..2 {
                    if nearest[k][way] > walk {
                        missing[way].push(kind.id.clone());
                    }
                }
                let foyer = hearts[k].iter().map(|&(x, y, _)| far(camp, x, y)).min();
                per_kind.push(json!({
                    "id": kind.id,
                    "way": both.foyers.way(k),
                    "today_m": metres(nearest[k][0]),
                    "law_m": metres(nearest[k][1]),
                    "foyer_m": foyer.map(|mm| mm / 1000),
                }));
            }
            json!({
                "at": [camp.x, camp.y],
                "kinds": per_kind,
                "missing_today": missing[0],
                "missing_law": missing[1],
            })
        })
        .collect();
    json!({ "walk_tiles": WALK_TILES, "camps": told })
}

/// A square of the map whose plants are written for the sheets.
struct View {
    name: String,
    lo: Pos,
    side: i32,
    plants: [Vec<u8>; 2],
}

impl View {
    fn holds(&self, x: i32, y: i32) -> bool {
        (self.lo.x..self.lo.x + self.side).contains(&x)
            && (self.lo.y..self.lo.y + self.side).contains(&y)
    }

    /// Keeps the `plants` of `chunk`, placed the `way`-th way, that stand
    /// in the view.
    fn take(&mut self, chunk: ChunkPos, way: usize, plants: &[Plant]) {
        let (x, y) = (chunk.x * side(), chunk.y * side());
        if !self.holds(x, y) && !self.holds(x + side() - 1, y + side() - 1) {
            return;
        }
        for plant in plants {
            let tile = plant.at.tile();
            if self.holds(tile.x, tile.y) {
                let out = &mut self.plants[way];
                out.extend_from_slice(&plant.kind.to_le_bytes());
                out.extend_from_slice(&(plant.at.x - self.lo.x * 1000).to_le_bytes());
                out.extend_from_slice(&(plant.at.y - self.lo.y * 1000).to_le_bytes());
            }
        }
    }

    /// Writes the view's terrain, its plants each way and its foyers to
    /// `dir` (the formats: [`study`]).
    fn write(&self, dir: &Path, both: &Both<'_>) -> std::io::Result<()> {
        let kinds = &both.content.flora;
        let terrain: Vec<u8> = (0..self.side * self.side)
            .map(|i| {
                match both.world.map().get(Pos::new(
                    self.lo.x + i % self.side,
                    self.lo.y + i / self.side,
                )) {
                    Some(Terrain::Grass) => 0,
                    Some(Terrain::Forest) => 2,
                    Some(Terrain::Water | Terrain::Brook | Terrain::Ford) => 3,
                    _ => 1,
                }
            })
            .collect();
        std::fs::write(dir.join(format!("{}.terrain", self.name)), terrain)?;
        std::fs::write(dir.join(format!("{}.today", self.name)), &self.plants[0])?;
        std::fs::write(dir.join(format!("{}.law", self.name)), &self.plants[1])?;
        let mut hearts = std::fs::File::create(dir.join(format!("{}.foyers.csv", self.name)))?;
        let hi = Pos::new(self.lo.x + self.side - 1, self.lo.y + self.side - 1);
        for k in 0..kinds.len() {
            for (x, y, radius) in flora::foyers_within(
                both.world.map(),
                kinds,
                both.world.seed(),
                &both.foyers,
                k,
                self.lo,
                hi,
            ) {
                writeln!(
                    hearts,
                    "{k},{},{},{radius}",
                    x - i64::from(self.lo.x) * 1000,
                    y - i64::from(self.lo.y) * 1000
                )?;
            }
        }
        Ok(())
    }
}

/// Places every chunk of the world's map both ways and writes to `dir`:
/// `foyers.json` (per kind, how it is placed, whether it bears food and
/// its plants on the map each way; the time a chunk takes each way; the
/// camps' measure, [`camps`]); and for each view (the model card's 3 km
/// square, and a journée's walk around each camp) its terrain (a byte a
/// tile: 0 open, 1 bare, 2 wood, 3 water), its plants each way (records
/// of a kind, 16 bits, and a place in millimetres from the view's corner,
/// twice 32 bits, little-endian) and its foyers (`kind,x_mm,y_mm,
/// radius_mm`). A line saying what was done.
///
/// # Errors
///
/// A file that cannot be written.
pub fn study(
    world: &World,
    content: &Content,
    start_camps: &[Pos],
    dir: &Path,
) -> std::io::Result<String> {
    let started = Instant::now();
    std::fs::create_dir_all(dir)?;
    let map = world.map();
    let kinds = &content.flora;
    let mut both = Both::new(world, content);
    let mut views = vec![View {
        name: "vue".to_owned(),
        lo: Pos::new(192, 1152),
        side: 3008,
        plants: [Vec::new(), Vec::new()],
    }];
    for (i, camp) in start_camps.iter().enumerate() {
        views.push(View {
            name: format!("camp-{}", ["a", "b", "c", "d"][i.min(3)]),
            lo: Pos::new(camp.x - 704, camp.y - 704),
            side: 1408,
            plants: [Vec::new(), Vec::new()],
        });
    }
    let (wide, high) = (
        i32::try_from(map.width()).expect("fits") / side(),
        i32::try_from(map.height()).expect("fits") / side(),
    );
    let mut totals = vec![[0_u64; 2]; kinds.len()];
    // The first chunk of a new land, timed alone: its foyers are drawn.
    let first = {
        let at = Instant::now();
        let _ = both.plants(
            start_camps
                .first()
                .map_or(ChunkPos::new(0, 0), |c| c.chunk()),
        );
        let spent = both.spent;
        both.spent = [Duration::ZERO; 2];
        (at.elapsed(), spent)
    };
    for cy in 0..high {
        for cx in 0..wide {
            let chunk = ChunkPos::new(cx, cy);
            let placed = both.plants(chunk);
            for (way, plants) in placed.iter().enumerate() {
                for plant in plants {
                    totals[usize::from(plant.kind)][way] += 1;
                }
                for view in &mut views {
                    view.take(chunk, way, plants);
                }
            }
        }
    }
    let chunks = u128::try_from(wide * high).expect("positive").max(1);
    let spent = both.spent;
    for view in &views {
        view.write(dir, &both)?;
    }
    let per_kind: Vec<Value> = kinds
        .iter()
        .enumerate()
        .map(|(k, kind)| {
            json!({
                "k": k,
                "id": kind.id,
                "way": both.foyers.way(k),
                "food": both.food(k),
                "today": totals[k][0],
                "law": totals[k][1],
            })
        })
        .collect();
    let views_told: BTreeMap<&str, Value> = views
        .iter()
        .map(|v| {
            (
                v.name.as_str(),
                json!({ "lo": [v.lo.x, v.lo.y], "side": v.side }),
            )
        })
        .collect();
    let measured = measure(&mut both, start_camps);
    let told = json!({
        "map_tiles": [map.width(), map.height()],
        "chunks": wide * high,
        "kinds": per_kind,
        "chunk_micros": {
            "today": spent[0].as_micros() / chunks,
            "law": spent[1].as_micros() / chunks,
            "first_today": first.1[0].as_micros(),
            "first_law": first.1[1].as_micros(),
        },
        "views": views_told,
        "camps": measured,
    });
    std::fs::write(dir.join("foyers.json"), told.to_string())?;
    Ok(format!(
        "{} chunks placed both ways in {:.0} s: {}",
        wide * high,
        started.elapsed().as_secs_f64(),
        dir.display()
    ))
}
