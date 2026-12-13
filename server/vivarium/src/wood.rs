//! The dead wood counted (block 2, lot B1, 13 December 2026): at each
//! season's end and at the run's end, the grams of dead wood lying within
//! 20 and 100 tiles of each campement's fire, the branches kept as items
//! (lying away from every camp, lying within 20 tiles of a fire, carried) and the natural
//! items taken and not come back. Read by block 2's one measuring tool
//! (`feu.py`); it changes nothing in the run (`docs/10-vivarium-data.md`,
//! `wood`).

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::{Place, World};

/// The material of the dead wood the ground drops.
const WOOD: &str = "branch";
/// The two reaches around a fire, in tiles: the camp, and the walk for
/// wood.
const NEAR: i32 = 20;
const FAR: i32 = 100;

/// The rows taken, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WoodProbe {
    rows: Vec<Value>,
}

impl WoodProbe {
    /// Counts the dead wood now, on the journée `day`.
    pub fn take(&mut self, (world, brains): (&World, &Brains), day: u64) {
        let fires: Vec<sim::Pos> = brains.campements().camps().map(|c| c.fire).collect();
        let at_camp = |p: sim::Pos| {
            fires.iter().any(|f| {
                let (dx, dy) = (i64::from(f.x - p.x), i64::from(f.y - p.y));
                dx * dx + dy * dy <= i64::from(NEAR).pow(2)
            })
        };
        let (mut away, mut camp, mut carried) = (0_u64, 0_u64, 0_u64);
        for item in world.items().filter(|i| i.material() == WOOD) {
            match item.place() {
                Place::Ground { pos } if at_camp(pos) => camp += 1,
                Place::Ground { .. } => away += 1,
                Place::Carried { .. } => carried += 1,
            }
        }
        let camps: Vec<Value> = brains
            .campements()
            .camps()
            .map(|c| {
                json!({
                    "id": c.id,
                    "fire": [c.fire.x, c.fire.y],
                    "people": c.members.len(),
                    "g20": world.lying_g_within(c.fire, NEAR, WOOD),
                    "g100": world.lying_g_within(c.fire, FAR, WOOD),
                })
            })
            .collect();
        self.rows.push(json!({
            "day": day,
            "taken": world.taken_count(),
            "branches": { "lying_away": away, "lying_camp": camp, "carried": carried },
            "camps": camps,
        }));
    }

    /// The block written in the run's data.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({ "near_tiles": NEAR, "far_tiles": FAR, "rows": self.rows })
    }
}
