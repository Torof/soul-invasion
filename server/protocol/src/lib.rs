//! Client <-> server protocol for Soul Invasion.
//!
//! Architecture decisions D25 and D26: WebSocket transport, JSON encoding
//! confined to this crate (and to one module on the client side), every
//! message carries its protocol version. Clients only ever send
//! *intentions*; the server only ever sends what the player's body perceives.
//!
//! The ground travels in chunks (D08, D31): after [`ServerMessage::Welcome`]
//! and [`ServerMessage::WorldState`], the client receives one chunk frame
//! per chunk around its body, then more as the body walks, and
//! [`ServerMessage::View`] for the window it holds: those outside are left
//! behind. A chunk the client still holds at the right version is not
//! sent again ([`ServerMessage::ChunkSame`], D4). A chunk is the
//! one message sent in binary ([`encode_chunk`], the layout in
//! [`ChunkFrame`]'s doc); every other message is JSON. The bodies standing
//! in a chunk follow its frame in [`ServerMessage::ChunkBodies`]. Bodies
//! are only reported while they stand within the creatures' range of the
//! client's body (about 150 m, D5), in a chunk it holds.
//!
//! Any change to this crate is a protected area (see `CODEOWNERS`).

use serde::{Deserialize, Serialize};

/// Protocol version. Bump on any incompatible change.
///
/// - v2: the ground travels in chunks around the body instead of whole.
/// - v3: chunks carry the items lying in them; `world_state` carries the
///   catalogue of materials they are made of.
/// - v4: bodies stand at fine positions and walk along routes of straight
///   segments (`body_walks`, `body_stopped`) instead of tile by tile.
/// - v5: bodies have a condition (needs, vitality, sleep) told to their
///   pilot; they eat and sleep; they die and their pilot is given another;
///   items appear and vanish; night falls.
/// - v6: `world_state` carries the clock (tick, ticks per second and per
///   day, pace), so clients can show the time of day between messages.
/// - v7: materials carry their mass and a description, for tooltips.
/// - v8: bodies pick up, hold, stow and drop items; the pilot is told its
///   inventory, everyone what a body holds in hand; `act_refused` replaces
///   `eat_refused`.
/// - v9: the `brook` terrain, water one or two tiles wide that is walked
///   through.
/// - v10: chunks carry the trees standing in them; `world_state` carries
///   the kinds of tree, with their height.
/// - v11: chunks carry where their water runs (`currents`).
/// - v12: development tools, on only when the server runs with `--dev`:
///   `dev_overview` (the whole map, coarse) and `dev_teleport`.
/// - v13: the flora: `world_state` lists its kinds (`flora`), chunks carry
///   their plants (`plants`, a kind's index and a place each).
/// - v14: `far_view`, the land around the body, coarse, drawn past the
///   chunks held.
/// - v15: `chunk_outline`, a chunk of the ring around the view: its ground,
///   currents, trees and tall plants, drawn fading into the haze.
/// - v16: `chunk_outline` is gone: the view's last tiles fade into a fog
///   inside the chunks held, so no ring is sent around them.
/// - v17: a chunk travels as a binary frame ([`ChunkFrame`]), with its
///   version; the bodies standing in it follow in `chunk_bodies`.
/// - v18: never resend what the client holds (D4): `world_state` names its
///   world (`world`); `chunk_same` instead of a frame the client keeps at
///   that version, `chunk_missing` when it does not; `hello` tells the
///   chunks a reconnecting client holds (`held`); `view`, the window
///   held, replaces `chunk_hidden`.
/// - v19: interest by place (D5, A6): bodies are told within the
///   creatures' range of the client's body (150 m between chunk centres),
///   not across the whole view: `chunk_bodies` follows only the frames
///   within it, and comes too for a chunk held that comes within it as
///   the body walks; `body_left` when a body walks out of it or it moves
///   away. `body_walks` is sent again each time a walking body walks into
///   another chunk, never at each tile: the client walks it along its
///   route in between, by time: `body_walks` and `chunk_bodies`' bodies
///   carry the tick each waypoint is reached (`arrivals`), the route
///   holding the points where the pace changes with the terrain.
/// - v20: `body_blocked`, to the pilot alone: its body stopped for good
///   short of where it was sent, and what it sees barring its way (D32).
/// - v21: `move_refused` carries a `reason`, as `body_blocked` does: a new
///   order that cannot even set off says what the body sees barring its
///   way (D32).
/// - v22: `body_thinks`, to the pilot alone: what its body thinks as it
///   decides how to go on (D32): it skirts an obstacle to one side, it
///   sees a way, it does not know where to go.
/// - v23: an item weighs its own grams (D35): `mass_g` on every item
///   (`ItemView`, `ItemState`) and on the stored items of a chunk frame
///   (`id u64, dx u8, dy u8, material u16, mass_g u32`); a natural item
///   weighs its material's `mass_g`.
/// - v24: the year and thirst (D09, D34): the clock carries the year's
///   length (`days_per_year`), so a client knows the season and the year
///   of any tick; `season_started` at the dawn of each season; the
///   condition carries `thirst`; `drink` at running water within reach,
///   `drink_refused` with the reason (`not_water` joins the refusals);
///   a body may die `dehydrated`.
/// - v25: the mountain (D43, 14 November 2026): a chunk frame may carry
///   its tiles' heights (flag 1, `heights`), one `i16` a tile in
///   decimetres above the sea, after the currents; a world with no
///   relief (the valley, every world but the test worlds, `--world
///   test:*`) sends none and its frames are byte for byte as before.
/// - v26: the fruit a tree shows (D48, 17 November 2026): each tree of a
///   chunk frame carries one byte more, its fruit (0 none, 1 a third, 2
///   laden), after its species.
/// - v27: the berries a shrub shows (D48, 18 November 2026): each plant
///   of a chunk frame carries one byte more, its fruit, after its kind,
///   as a tree's.
/// - v28: a load, not three states (D48, 18 November 2026): the fruit
///   byte of a tree and of a plant is the level of the fruit it shows, 0
///   (none) to [`FRUIT_LEVELS`] (a rich year at its peak); the layout is
///   v27's.
/// - v29: the fruit alone (D48, 19 November 2026): when only the fruit
///   of a chunk the client holds moved (a dawn), `chunk_fruit` carries
///   its trees' and plants' levels, one digit each, instead of its whole
///   frame; nothing goes for a chunk whose levels did not move.
/// - v30: compact frames and room to grow (19 November 2026): a binary
///   message starts with its kind ([`BINARY_CHUNK`], [`BINARY_FAR_VIEW`]);
///   a chunk frame's tiles go as a palette and runs, its trees' and
///   plants' kinds through a palette of `u16` indices (a planet's
///   species), their fruit byte keeps its high four bits for a growth
///   stage (0 today), and the length of its ground is in its head; the
///   far view is a binary message of runs ([`FarView`]) instead of JSON.
/// - v31: who holds it (N1, 10 December 2026): `item_added` and
///   `item_removed` name the body that laid, took or ate the thing
///   (`by`), left out when it was the world's own (a fire, rot); a thing
///   lying that grew or lightened (a heap joined, a bite, a handful) is
///   told as removed and added again, as before.
/// - v32: thirst runs to death (lot S1, 15 December 2026): the `thirst`
///   gauge of a condition is the water lost, its top (100) the loss that
///   kills, felt from the tenth of it; `vitality` no longer falls at full
///   thirst. The layout is v31's.
/// - v33: the marsh (D71, 26 December 2026): a chunk frame's palette may
///   hold one more terrain, `marsh` (code 7): grass whose ground is
///   waterlogged, so that the client draws the marsh's ground there. A
///   chunk with no marsh is byte for byte as before; the layout is v32's.
pub const PROTOCOL_VERSION: u32 = 33;

/// Chunks whose frames a client keeps after they left its view, the
/// least recently hidden forgotten first (D4): about 3 MB of frames. The
/// server mirrors this cache per connection by the same rule, to know
/// when [`ServerMessage::ChunkSame`] is enough.
pub const CHUNK_CACHE_CHUNKS: usize = 1500;

/// Entries of [`HeldChunks`] read at most: the chunks of a
/// view and of the cache ([`CHUNK_CACHE_CHUNKS`]) fit.
pub const HELD_CHUNKS_MAX: usize = 2048;

/// A tile on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Terrain {
    /// Open ground.
    Grass,
    /// Trees.
    Forest,
    /// The river; not walkable.
    Water,
    /// A shallow crossing of the river.
    Ford,
    /// A brook, one or two tiles wide; walked through.
    Brook,
    /// The cliff; not walkable.
    Rock,
    /// Grass whose ground is waterlogged: the view's word for the marsh
    /// (D71). The world keeps it as grass with a flag; it is walked as
    /// grass.
    Marsh,
}

/// A fine position: millimetres from the grid's origin. Tile (x, y)
/// spans `(x × 1000 .. (x + 1) × 1000, y × 1000 .. (y + 1) × 1000)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Millimetres east.
    pub x: i32,
    /// Millimetres south.
    pub y: i32,
}

/// An item as a client refers to it when it is not on the ground.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemView {
    /// Item id.
    pub id: u64,
    /// Content id of its material, found in [`ServerMessage::WorldState`].
    pub material: String,
    /// Its mass, in grams.
    pub mass_g: u32,
}

/// A body as the client sees it: where it stands and where it is going.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyState {
    /// Body id.
    pub id: u32,
    /// Where it stands.
    pub at: Point,
    /// Waypoints still ahead, nearest first; empty when standing still.
    /// Where it turns and where its pace changes (the terrain): between
    /// two of them it walks straight at one pace.
    pub route: Vec<Point>,
    /// The tick it stands at each waypoint of `route`: move it by time
    /// between them, from `at` now.
    pub arrivals: Vec<u64>,
    /// Nominal walking speed, on open ground; terrain slows it.
    pub speed_cm_per_s: u32,
    /// Lying asleep?
    pub asleep: bool,
    /// What it holds in hand, visible to all.
    pub holds: Option<ItemView>,
}

/// What a body can do with an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemAct {
    /// Take it off the ground.
    PickUp,
    /// Lay it on the ground.
    Drop,
    /// Take it in hand.
    Hold,
    /// Put it away, out of the hand.
    Stow,
    /// Eat it.
    Eat,
}

/// Why an act on an item was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No such item.
    Unknown,
    /// Not on the body's tile nor next to it.
    OutOfReach,
    /// The body does not have it.
    NotCarried,
    /// It would exceed what the body can carry.
    TooHeavy,
    /// It is not food.
    NotFood,
    /// No running water there to drink.
    NotWater,
}

/// What a body that stopped for good sees barring its way (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blockage {
    /// Water too deep to walk through.
    Water,
    /// The cliff.
    Rock,
    /// Nothing it may not enter right ahead, yet no way it can see.
    NoWay,
}

/// What a body thinks as it decides how to go on toward where it was
/// sent (D32).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Thought {
    /// No way here: it walks along the obstacle, to that side.
    Skirting {
        /// Which way, as it faces where it was sent.
        side: Side,
    },
    /// It sees a way on and takes it.
    WaySeen,
    /// It sees no way and stops: it does not know where to go.
    NoWay,
}

/// A side, as a body faces where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// To its left.
    Left,
    /// To its right.
    Right,
}

/// What a pilot knows of its own body (D34). Nobody else is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    /// Life left, 0–100; zero is death.
    pub vitality: u32,
    /// Need for food, 0–100.
    pub hunger: u32,
    /// Need for water, 0–100.
    pub thirst: u32,
    /// Lack of warmth, 0–100.
    pub cold: u32,
    /// Need for sleep, 0–100.
    pub fatigue: u32,
    /// Asleep?
    pub asleep: bool,
}

/// The world's clock, enough to show the time of day between messages:
/// `tick` was current when sent; ticks advance at `ticks_per_second ×
/// time_scale_permille / 1000` per real second; a day is `ticks_per_day`
/// ticks and starts at dawn (D09); a year is `days_per_year` days, cut in
/// four seasons at whole days (day of the year, from 0, `× 4 /
/// days_per_year`: spring, summer, autumn, winter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// The tick current when this was sent.
    pub tick: u64,
    /// Simulation ticks per game second.
    pub ticks_per_second: u32,
    /// Ticks per game day.
    pub ticks_per_day: u64,
    /// Game days per year.
    pub days_per_year: u32,
    /// How many times faster than real time the server runs, in
    /// thousandths (1000 is real time).
    pub time_scale_permille: u32,
}

/// What killed a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeathCause {
    /// Hunger.
    Starved,
    /// Cold.
    Froze,
    /// Thirst.
    Dehydrated,
}

/// A quarter of the year (D09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    /// The first; a world is born on its first day.
    Spring,
    /// The second.
    Summer,
    /// The third.
    Autumn,
    /// The last.
    Winter,
}

/// A material as the client needs to know it: a name to show and a
/// provisional look (D27: the client never reads the content files).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialView {
    /// Content id, the key items refer to.
    pub id: String,
    /// Name shown to players.
    pub name: String,
    /// One sentence shown to players.
    pub description: String,
    /// `#rrggbb`.
    pub colour: String,
    /// Can it be eaten?
    pub edible: bool,
    /// Mass of one piece as the ground drops it, in grams: a natural
    /// item's. Other items say their own.
    pub mass_g: u32,
}

/// A piece of material lying on the ground, as the client sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemState {
    /// Item id.
    pub id: u64,
    /// Column.
    pub x: i32,
    /// Row.
    pub y: i32,
    /// Content id of its material, found in [`ServerMessage::WorldState`].
    pub material: String,
    /// Its mass, in grams.
    pub mass_g: u32,
}

/// A kind of tree, as clients need it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesView {
    /// Content id, the key trees refer to.
    pub id: String,
    /// Name shown to players.
    pub name: String,
    /// Height of a grown tree, in centimetres.
    pub height_cm: u32,
}

/// A kind of shrub, plant or mushroom, as clients need it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FloraView {
    /// Content id; the client finds its images by it.
    pub id: String,
    /// Name shown to players.
    pub name: String,
    /// `shrub`, `plant` or `mushroom`.
    pub family: String,
    /// Grown height, in centimetres.
    pub height_cm: u32,
}

/// The chunks a client still holds of a world (D4), told with
/// [`ClientMessage::Hello`] on a reconnection: the server sends
/// [`ServerMessage::ChunkSame`] for those unchanged. Ignored unless `world`
/// is the server's; at most [`HELD_CHUNKS_MAX`] entries are read. A client
/// that lies only misses what it would have been sent: nothing leaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldChunks {
    /// The world they belong to (`world_state`'s `world`).
    pub world: String,
    /// Each chunk held, the least recently hidden first and those in view
    /// last: column, row, version of its frame.
    pub chunks: Vec<(i32, i32, u32)>,
}

/// Messages sent by the client to the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// First message after connecting.
    Hello {
        /// Protocol version the client speaks.
        protocol_version: u32,
        /// The chunks a reconnecting client still holds, if any: told
        /// with the hello, so the server knows them before it sends the
        /// first chunk. The one message allowed past the usual size limit.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<HeldChunks>,
    },
    /// Liveness check.
    Ping {
        /// Echoed back in [`ServerMessage::Pong`].
        nonce: u64,
    },
    /// Intention: walk the piloted body to a tile.
    MoveTo {
        /// Column.
        x: i32,
        /// Row.
        y: i32,
    },
    /// Intention: eat an item within reach on the ground, or carried.
    Eat {
        /// The item.
        item: u64,
    },
    /// Intention: take an item off the ground within reach.
    PickUp {
        /// The item.
        item: u64,
    },
    /// Intention: lay a carried item on the body's tile.
    Drop {
        /// The item.
        item: u64,
    },
    /// Intention: take a carried item in hand.
    Hold {
        /// The item.
        item: u64,
    },
    /// Intention: put the item in hand away.
    Stow {
        /// The item.
        item: u64,
    },
    /// Intention: drink from running water (river, ford, brook) on the
    /// body's tile or next to it.
    Drink {
        /// Column of the tile of water.
        x: i32,
        /// Row.
        y: i32,
    },
    /// Intention: lie down and sleep where one stands.
    Sleep,
    /// Intention: wake up.
    Wake,
    /// Development only, ignored unless the server runs with `--dev`:
    /// stand the piloted body at once on the walkable tile nearest this
    /// one, to explore the map quickly.
    DevTeleport {
        /// Column.
        x: i32,
        /// Row.
        y: i32,
    },
    /// Answer to [`ServerMessage::ChunkSame`] when the client does not
    /// hold that chunk at that version after all: the frame follows.
    ChunkMissing {
        /// Column of chunks.
        x: i32,
        /// Row of chunks.
        y: i32,
    },
}

/// Messages sent by the server to the client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Reply to [`ClientMessage::Hello`].
    Welcome {
        /// Protocol version the server speaks.
        protocol_version: u32,
        /// Current world tick.
        tick: u64,
        /// The body this connection pilots, or `None` to only watch.
        body: Option<u32>,
    },
    /// The shape of the world, sent once after [`ServerMessage::Welcome`].
    /// The ground itself follows in chunk frames ([`encode_chunk`]).
    WorldState {
        /// Map columns.
        width: u32,
        /// Map rows.
        height: u32,
        /// Side of a chunk, in tiles.
        chunk_size: u32,
        /// Every material items may be made of.
        materials: Vec<MaterialView>,
        /// Every kind of tree chunks may hold.
        species: Vec<SpeciesView>,
        /// Every kind of shrub, plant and mushroom chunks may hold.
        flora: Vec<FloraView>,
        /// Is it night right now?
        night: bool,
        /// The clock.
        clock: Clock,
        /// The world's identity: chunks kept from another world are never
        /// shown in this one (D4).
        world: String,
    },
    /// The bodies standing in a chunk within the creatures' range, sent
    /// right after its frame ([`encode_chunk`]) when there are any, or
    /// when a chunk held comes within range.
    ChunkBodies {
        /// Column of chunks.
        x: i32,
        /// Row of chunks.
        y: i32,
        /// Every body standing in this chunk.
        bodies: Vec<BodyState>,
    },
    /// In place of a chunk's frame: the client holds it at `version`
    /// already (in view or in its cache, [`CHUNK_CACHE_CHUNKS`]) and shows
    /// it again as it is. If it does not, it answers
    /// [`ClientMessage::ChunkMissing`]. The bodies standing in it follow in
    /// [`ServerMessage::ChunkBodies`], as after a frame.
    ChunkSame {
        /// Column of chunks.
        x: i32,
        /// Row of chunks.
        y: i32,
        /// The version of its frame.
        version: u32,
    },
    /// The fruit of a chunk the client holds at `version` (D48): the level
    /// each of its trees and plants shows now, in the order of its frame,
    /// one digit each ([`fruit_digits`]). Sent in place of its frame when
    /// nothing else of it moved (a dawn), only when a level did; the
    /// client puts the levels in the frame it keeps too. If it does not
    /// hold the chunk at that version with as many trees and plants, it
    /// answers [`ClientMessage::ChunkMissing`] and gets the frame.
    ChunkFruit {
        /// Column of chunks.
        x: i32,
        /// Row of chunks.
        y: i32,
        /// The version of the frame the client holds.
        version: u32,
        /// Its trees' levels, [`FRUIT_NONE`] to [`FRUIT_LEVELS`].
        trees: String,
        /// Its plants' levels, as the trees'.
        plants: String,
    },
    /// The window of chunks the client holds, in chunks: every chunk held
    /// outside it is left (with the bodies in it), kept in the client's
    /// cache in the order of their rows, then columns. Sent each time the
    /// view moves, one message however far.
    View {
        /// First column.
        x: i32,
        /// First row.
        y: i32,
        /// Columns.
        width: u32,
        /// Rows.
        height: u32,
    },
    /// Reply to [`ClientMessage::Ping`].
    Pong {
        /// The nonce from the ping.
        nonce: u64,
    },
    /// Development only, sent after [`ServerMessage::WorldState`] when the
    /// server runs with `--dev`: the whole map, coarse, for an overview
    /// to teleport from. Its presence tells the client the development
    /// tools are on.
    DevOverview {
        /// Tiles each cell of the overview stands for, either way.
        cell: u32,
        /// Cells across.
        width: u32,
        /// Cells down.
        height: u32,
        /// One letter a cell, row by row from the north-west corner: `g`
        /// grass, `f` forest, `w` river, `o` ford, `b` brook, `r` rock.
        cells: String,
    },
    /// The client spoke a protocol version the server does not support.
    /// The server closes the connection after sending it.
    ProtocolMismatch {
        /// Version the server expected.
        expected: u32,
    },
    /// A new game day began: dawn.
    DayStarted {
        /// The day that just started (days count from 1).
        day: u64,
        /// The tick at which it started.
        tick: u64,
    },
    /// A new season began, at dawn (it follows that day's
    /// `day_started`). Between them, the clock tells the season.
    SeasonStarted {
        /// The year (years count from 1).
        year: u64,
        /// Which.
        season: Season,
    },
    /// Night fell: dark and cold until dawn.
    NightFell {
        /// The day it ends.
        day: u64,
    },
    /// How the pilot's own body fares. Sent to the pilot alone, whenever
    /// a whole point changes.
    BodyCondition {
        /// Which body.
        body: u32,
        /// Its condition.
        condition: Condition,
    },
    /// A body in a chunk the client holds lay down or got up.
    BodySleeps {
        /// Who.
        body: u32,
        /// Asleep now?
        asleep: bool,
    },
    /// A body in a chunk the client holds died; its corpse is an item
    /// (an `item_added` precedes this message).
    BodyDied {
        /// Who.
        body: u32,
        /// Of what: told to the dead body's own pilot, and to it alone; a
        /// witness gets no `cause` (the security audit of 20 November
        /// 2026, M2). The field is left out, not sent null.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cause: Option<DeathCause>,
    },
    /// The pilot's body changed: after a death, the first free body, or
    /// none to watch. The chunks around it follow.
    BodyAssigned {
        /// The body now piloted, or `None`.
        body: Option<u32>,
    },
    /// An item appeared in a chunk the client holds.
    ItemAdded {
        /// The item.
        item: ItemState,
        /// The body that laid it there, or left it lying, if any (v31).
        /// The field is left out, not sent null, when none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<u32>,
    },
    /// An item vanished from a chunk the client holds.
    ItemRemoved {
        /// Which.
        item: u64,
        /// Column it was on.
        x: i32,
        /// Row it was on.
        y: i32,
        /// The body that took or ate it, if any (v31). The field is left
        /// out, not sent null, when none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<u32>,
    },
    /// An act on an item was refused. Sent to the pilot who asked.
    ActRefused {
        /// Who.
        body: u32,
        /// What it tried.
        act: ItemAct,
        /// On what.
        item: u64,
        /// Why.
        reason: Refusal,
    },
    /// A drink was refused. Sent to the pilot who asked.
    DrinkRefused {
        /// Who.
        body: u32,
        /// Column of the tile asked.
        x: i32,
        /// Row.
        y: i32,
        /// Why: `out_of_reach`, `not_water` or `unknown`.
        reason: Refusal,
    },
    /// What the pilot's body carries. Sent to the pilot alone, whenever
    /// it changes.
    Inventory {
        /// Which body.
        body: u32,
        /// In hand.
        held: Option<ItemView>,
        /// Carried, in the order taken.
        carried: Vec<ItemView>,
        /// Grams carried in all.
        load_g: u32,
        /// Grams the body can carry.
        capacity_g: u32,
    },
    /// A body in a chunk the client holds changed what it holds in hand.
    BodyHolds {
        /// Who.
        body: u32,
        /// In hand now, if anything.
        item: Option<ItemView>,
    },
    /// A body within range set off along a route, walked into another
    /// chunk, or is seen for the first time: move it from `at` through the
    /// waypoints at its speed. Told again at each chunk it walks into
    /// (A6), never at each tile.
    BodyWalks {
        /// Who.
        body: u32,
        /// Where it is now.
        at: Point,
        /// Waypoints ahead, nearest first; the last is the destination.
        /// Where it turns and where its pace changes (the terrain).
        route: Vec<Point>,
        /// The tick it stands at each waypoint of `route`: move it by
        /// time between them, from `at` at `tick`, and it is where the
        /// world has it whatever the ground (A6).
        arrivals: Vec<u64>,
        /// Nominal walking speed, on open ground; terrain slows it.
        speed_cm_per_s: u32,
        /// When.
        tick: u64,
    },
    /// A body in a chunk the client holds stopped walking.
    BodyStopped {
        /// Who.
        body: u32,
        /// Exactly where.
        at: Point,
    },
    /// A body walked out of the creatures' range, or the range moved away
    /// from it: forget it.
    BodyLeft {
        /// Who.
        body: u32,
    },
    /// A walk could not start (impassable or unreachable target). Sent to
    /// the pilot who asked, and to nobody else.
    MoveRefused {
        /// Who.
        body: u32,
        /// Column asked.
        x: i32,
        /// Row asked.
        y: i32,
        /// What the body sees barring its way, as for `body_blocked`
        /// (`no_way` when it is not a matter of sight).
        reason: Blockage,
    },
    /// The pilot's body stopped for good short of where it was sent: it
    /// walked straight for want of a way, looked again and could get no
    /// nearer (D32). Sent to the pilot alone, after its `body_stopped`.
    BodyBlocked {
        /// Who.
        body: u32,
        /// Exactly where it stands.
        at: Point,
        /// Column it was sent to.
        x: i32,
        /// Row it was sent to.
        y: i32,
        /// What it sees barring its way.
        reason: Blockage,
    },
    /// What the pilot's body thinks as it decides how to go on (D32),
    /// about a place: where it goes, or where it stands. Sent to the pilot
    /// alone.
    BodyThinks {
        /// Who.
        body: u32,
        /// What.
        thought: Thought,
        /// About where.
        at: Point,
    },
}

/// Encodes a message to its JSON wire form.
pub fn encode<T: Serialize>(message: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(message)
}

/// Decodes a message from its JSON wire form.
pub fn decode<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, serde_json::Error> {
    serde_json::from_str(text)
}

/// The fields of `text` that `decoded`, read from it, does not know: a
/// newer client's, or a probe's. They are ignored when decoding (D26: the
/// protocol stays forward compatible), and the server tells them once a
/// connection (the security audit of 20 November 2026, finding N10). The
/// known fields are those `decoded` writes back, so a field written only
/// when set (`hello`'s `held`) is not told as known when absent.
#[must_use]
pub fn unknown_fields<T: Serialize>(text: &str, decoded: &T) -> Vec<String> {
    let Ok(serde_json::Value::Object(given)) = serde_json::from_str::<serde_json::Value>(text)
    else {
        return Vec::new();
    };
    let Ok(serde_json::Value::Object(known)) = serde_json::to_value(decoded) else {
        return Vec::new();
    };
    given
        .keys()
        .filter(|key| !known.contains_key(key.as_str()))
        .cloned()
        .collect()
}

/// A plant in a [`ChunkFrame`]: where it stands in its chunk, its kind,
/// its growth stage and the fruit it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    /// Millimetres east of the chunk's north-west corner.
    pub dx: u16,
    /// Millimetres south of it.
    pub dy: u16,
    /// Its kind, an index into [`ServerMessage::WorldState`]'s `flora`.
    pub kind: u16,
    /// Its growth stage, [`STAGE_GROWN`] for every plant today: room kept
    /// on the wire for the stages to come (at most [`STAGE_MOST`]).
    pub stage: u8,
    /// The fruit it shows (D48), as a tree's ([`StandingTree::fruit`]): a
    /// berry shrub's; [`FRUIT_NONE`] for a kind without a fruit window.
    pub fruit: u8,
}

/// A tree in a [`ChunkFrame`]: where it stands in its chunk, its species,
/// its growth stage and the fruit it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandingTree {
    /// Millimetres east of the chunk's north-west corner.
    pub dx: u16,
    /// Millimetres south of it.
    pub dy: u16,
    /// Its species, an index into [`ServerMessage::WorldState`]'s
    /// `species`.
    pub kind: u16,
    /// Its growth stage, [`STAGE_GROWN`] for every tree today: room kept
    /// on the wire for the stages to come (at most [`STAGE_MOST`]).
    pub stage: u8,
    /// The fruit it shows (D48): its level, [`FRUIT_NONE`] to
    /// [`FRUIT_LEVELS`]; the client hangs that share of its fruit.
    pub fruit: u8,
}

/// The growth stage of every tree and plant today ([`StandingTree::stage`]):
/// grown. The stages to come will be told by number.
pub const STAGE_GROWN: u8 = 0;
/// The highest growth stage a frame can carry: four bits.
pub const STAGE_MOST: u8 = 15;

/// A tree or a plant shows no fruit ([`StandingTree::fruit`],
/// [`Standing::fruit`]).
pub const FRUIT_NONE: u8 = 0;
/// A tree or a plant shows the load of a rich year at its peak: the top
/// level of its fruit (`sim::crops::LEVELS`).
pub const FRUIT_LEVELS: u8 = 8;

// A level is one digit on the wire ([`fruit_digits`]).
const _: () = assert!(FRUIT_LEVELS <= 9);

/// Fruit levels as [`ServerMessage::ChunkFruit`] carries them: one digit
/// a tree or a plant, `'0'` for [`FRUIT_NONE`].
#[must_use]
pub fn fruit_digits(levels: &[u8]) -> String {
    levels
        .iter()
        .map(|&level| char::from(b'0' + level.min(FRUIT_LEVELS)))
        .collect()
}

/// The levels of [`fruit_digits`]; `None` if a character is not a level.
#[must_use]
pub fn fruit_levels(digits: &str) -> Option<Vec<u8>> {
    digits
        .bytes()
        .map(|c| c.checked_sub(b'0').filter(|&level| level <= FRUIT_LEVELS))
        .collect()
}

/// A natural item in a [`ChunkFrame`]: what the ground itself drops. Its
/// id and its tile follow from the chunk and the slot (`sim::items`): id
/// `2^52 | chunk x << 34 | chunk y << 16 | slot`, tile `slot >> 6` in the
/// chunk, row by row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NaturalItem {
    /// Its slot in the chunk.
    pub slot: u16,
    /// Its material, an index into [`ServerMessage::WorldState`]'s
    /// `materials`.
    pub material: u8,
}

/// An item men laid on the ground, in a [`ChunkFrame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredItem {
    /// Item id.
    pub id: u64,
    /// Its tile's column in the chunk.
    pub dx: u8,
    /// Its tile's row in the chunk.
    pub dy: u8,
    /// Its material, an index into [`ServerMessage::WorldState`]'s
    /// `materials`.
    pub material: u16,
    /// Its mass, in grams.
    pub mass_g: u32,
}

/// A chunk of ground the client now holds, sent as a binary frame
/// ([`encode_chunk`], [`decode_chunk`]): what lies and stands in it, the
/// bodies apart ([`ServerMessage::ChunkBodies`]). Chunk (0, 0) holds tiles
/// `(0..side, 0..side)`.
///
/// The frame, little-endian (protocol v30), a binary message of kind
/// [`BINARY_CHUNK`]:
///
/// - header, 16 bytes: `kind u8` (0), `flags u8` (bit 0: the chunk has
///   water, so currents follow the tiles; bit 1: it has heights, which
///   follow the currents), `side u8`, a byte 0, `x i32`, `y i32`,
///   `version u32`;
/// - `ground u32`: the bytes of the tiles, currents and heights that
///   follow, so that a reader of what stands on it skips them at once;
/// - tiles, as a palette and runs: `k u8` and the `k` [`Terrain`] codes
///   ([`terrain_code`]) the chunk holds, in the order they first come;
///   then, when `k` is more than 1, runs `(index u8, length varint)` of
///   tiles of the same palette entry, row by row from the north-west
///   corner, until the `side × side` tiles are told (when `k` is 1 every
///   tile is that one); a varint is LEB128, seven bits a byte, the low
///   ones first;
/// - currents, when flag 0 is set: one `u16` per water tile (river, ford,
///   brook) in tile order;
/// - heights, when flag 1 is set: one `i16` per tile in tile order, in
///   decimetres above the sea (2 KB a chunk of 32 × 32);
/// - trees: `n u16`, then, when `n` is not 0, the palette of their
///   species, `k u8` and `k × species u16` (indices into `WorldState`'s
///   `species`, in the order they first come), then `n × (dx u16, dy u16,
///   palette index u8, growth u8)`; the growth byte holds the fruit level
///   in its low four bits and the growth stage in its high four;
/// - plants: the same, their kinds indices into `WorldState`'s `flora`;
/// - natural items: `n u16`, then `n × (slot u16, material u8)`;
/// - stored items: `n u16`, then `n × (id u64, dx u8, dy u8, material u16,
///   mass_g u32)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkFrame {
    /// Column of chunks.
    pub x: i32,
    /// Row of chunks.
    pub y: i32,
    /// The chunk's version: how many times men changed it, 0 while it is
    /// as the seed made it.
    pub version: u32,
    /// `side × side` tiles, row by row from the north-west corner; rock
    /// where the chunk reaches past the map.
    pub tiles: Vec<Terrain>,
    /// Where the water runs, tile by tile like `tiles`: 0 where it does
    /// not, always on dry tiles (land, rock); else its heading times 256
    /// plus its speed in centimetres a second (1 to 255). Heading h, from
    /// 0 to 15, points along (sin(h × 22.5°), cos(h × 22.5°)) in tiles: 0
    /// down the map (+y), 4 along +x.
    pub currents: Vec<u16>,
    /// The ground's height, tile by tile like `tiles`, in decimetres
    /// above the sea; empty in a world with no relief (every world but
    /// the test worlds').
    pub heights: Vec<i16>,
    /// Every tree standing in this chunk.
    pub trees: Vec<StandingTree>,
    /// Every plant standing in this chunk.
    pub plants: Vec<Standing>,
    /// The ground's own items still lying in this chunk.
    pub natural: Vec<NaturalItem>,
    /// The items men laid in this chunk.
    pub stored: Vec<StoredItem>,
}

impl ChunkFrame {
    /// The id of the natural item in `slot` of this chunk, as `sim::items`
    /// makes it: 18 bits a chunk coordinate (natural items lie only in
    /// chunks 0 to 262,143 either way).
    #[must_use]
    pub fn natural_id(&self, slot: u16) -> u64 {
        const MASK: u32 = (1 << 18) - 1;
        let cx = u64::from(self.x.cast_unsigned() & MASK);
        let cy = u64::from(self.y.cast_unsigned() & MASK);
        1 << 52 | cx << 34 | cy << 16 | u64::from(slot)
    }

    /// Every item lying in the chunk, in the order of their ids, as a
    /// client rebuilds them: their materials named from `materials`
    /// (`WorldState`'s), empty for an index past it; a natural item weighs
    /// its material's piece (0 for an index past it).
    #[must_use]
    pub fn items(&self, materials: &[MaterialView]) -> Vec<ItemState> {
        let side = self.tiles.len().isqrt().max(1);
        let (x0, y0) = (self.x * side_i32(side), self.y * side_i32(side));
        let name = |i: usize| materials.get(i).map_or_else(String::new, |m| m.id.clone());
        let mut items: Vec<ItemState> = self
            .stored
            .iter()
            .map(|i| ItemState {
                id: i.id,
                x: x0 + i32::from(i.dx),
                y: y0 + i32::from(i.dy),
                material: name(usize::from(i.material)),
                mass_g: i.mass_g,
            })
            .chain(self.natural.iter().map(|i| {
                let tile = usize::from(i.slot >> 6);
                ItemState {
                    id: self.natural_id(i.slot),
                    x: x0 + side_i32(tile % side),
                    y: y0 + side_i32(tile / side),
                    material: name(usize::from(i.material)),
                    mass_g: materials
                        .get(usize::from(i.material))
                        .map_or(0, |m| m.mass_g),
                }
            }))
            .collect();
        items.sort_by_key(|i| i.id);
        items
    }
}

/// A small count as an `i32`.
fn side_i32(n: usize) -> i32 {
    i32::try_from(n).expect("a chunk's side")
}

/// Bytes of a chunk frame's header.
pub const CHUNK_HEADER: usize = 16;
/// Flag of a chunk frame: the chunk has water, its currents follow.
pub const CHUNK_HAS_WATER: u8 = 1;
/// Flag of a chunk frame: the chunk has heights, they follow the
/// currents.
pub const CHUNK_HAS_HEIGHTS: u8 = 2;

/// The kind of a binary message, its first byte ([`binary_kind`]): a
/// chunk frame ([`encode_chunk`]).
pub const BINARY_CHUNK: u8 = 0;
/// The kind of a binary message: the far view ([`encode_far_view`]).
pub const BINARY_FAR_VIEW: u8 = 1;

/// The kind of a binary message ([`BINARY_CHUNK`], [`BINARY_FAR_VIEW`]),
/// `None` for no bytes at all.
#[must_use]
pub fn binary_kind(bytes: &[u8]) -> Option<u8> {
    bytes.first().copied()
}

/// A binary message that cannot be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// The tiles are not a square of at most 255 on a side, or the
    /// currents are not one a tile, or the heights neither none nor one a
    /// tile; or the far view's cells are not its width times its height.
    Shape,
    /// A dry tile has a current: it would be lost on the wire.
    DryCurrent,
    /// More than 65,535 of something, or more than 255 entries in a
    /// palette.
    TooMany,
    /// The bytes end too early, or go on past the message.
    Length,
    /// A tile code no terrain has.
    Terrain(u8),
    /// Runs that do not tell every tile or cell once, or a palette index
    /// past its palette.
    Runs,
    /// A fruit level or a growth stage past 15: four bits each.
    Growth,
    /// The message is not of the kind read.
    Kind(u8),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shape => write!(
                f,
                "tiles not a square, or currents or heights not one a tile, or cells not width × height"
            ),
            Self::DryCurrent => write!(f, "a current on a dry tile"),
            Self::TooMany => write!(f, "more than 65535 of a kind of thing, or 255 in a palette"),
            Self::Length => write!(f, "the message's length does not match its content"),
            Self::Terrain(code) => write!(f, "unknown terrain code {code}"),
            Self::Runs => write!(
                f,
                "runs that do not tell every tile once, or past the palette"
            ),
            Self::Growth => write!(f, "a fruit level or a growth stage past 15"),
            Self::Kind(kind) => write!(f, "a binary message of another kind ({kind})"),
        }
    }
}

impl std::error::Error for FrameError {}

/// A terrain's code in a chunk frame: the client's `TerrainGrid` codes (0
/// is no terrain).
#[must_use]
pub fn terrain_code(terrain: Terrain) -> u8 {
    match terrain {
        Terrain::Grass => 1,
        Terrain::Forest => 2,
        Terrain::Water => 3,
        Terrain::Ford => 4,
        Terrain::Brook => 5,
        Terrain::Rock => 6,
        Terrain::Marsh => 7,
    }
}

/// The terrain of a code ([`terrain_code`]), if any.
#[must_use]
pub fn terrain_of_code(code: u8) -> Option<Terrain> {
    Some(match code {
        1 => Terrain::Grass,
        2 => Terrain::Forest,
        3 => Terrain::Water,
        4 => Terrain::Ford,
        5 => Terrain::Brook,
        6 => Terrain::Rock,
        7 => Terrain::Marsh,
        _ => return None,
    })
}

/// Does water run on this terrain (its current is on the wire)?
#[must_use]
pub fn is_water(terrain: Terrain) -> bool {
    matches!(terrain, Terrain::Water | Terrain::Ford | Terrain::Brook)
}

/// A count of things, as the frame writes it.
fn count(n: usize) -> Result<[u8; 2], FrameError> {
    u16::try_from(n)
        .map(u16::to_le_bytes)
        .map_err(|_| FrameError::TooMany)
}

/// Writes `n` as a varint (LEB128: seven bits a byte, the low ones
/// first, the top bit set on every byte but the last).
fn varint(out: &mut Vec<u8>, mut n: u32) {
    while n >= 0x80 {
        out.push((n & 0x7F).to_le_bytes()[0] | 0x80);
        n >>= 7;
    }
    out.push(n.to_le_bytes()[0]);
}

/// The distinct values of `values` in the order they first come (at most
/// 255), and the index of each value into them.
fn palette<T: Copy + PartialEq>(
    values: impl Iterator<Item = T>,
) -> Result<(Vec<T>, Vec<u8>), FrameError> {
    let mut entries: Vec<T> = Vec::new();
    let mut indices = Vec::new();
    for value in values {
        let index = if let Some(i) = entries.iter().position(|&e| e == value) {
            i
        } else {
            entries.push(value);
            entries.len() - 1
        };
        indices.push(u8::try_from(index).map_err(|_| FrameError::TooMany)?);
    }
    Ok((entries, indices))
}

/// Writes `values` as runs `(value u8, length varint)`, in their order.
fn runs(out: &mut Vec<u8>, values: &[u8]) {
    let mut rest = values;
    while let Some(&first) = rest.first() {
        let length = rest.iter().take_while(|&&v| v == first).count();
        out.push(first);
        varint(
            out,
            u32::try_from(length).expect("a frame's tiles or cells"),
        );
        rest = &rest[length..];
    }
}

/// A tree or a plant as the frame writes it: `(dx, dy, kind, stage,
/// fruit)`.
type Placed = (u16, u16, u16, u8, u8);

/// Writes trees or plants: `n u16`, their kinds' palette when there are
/// any, then each one's place, palette index and growth byte. Each is
/// `(dx, dy, kind, stage, fruit)`.
fn write_standing(out: &mut Vec<u8>, standing: &[Placed]) -> Result<(), FrameError> {
    out.extend_from_slice(&count(standing.len())?);
    if standing.is_empty() {
        return Ok(());
    }
    let (kinds, indices) = palette(standing.iter().map(|s| s.2))?;
    out.push(u8::try_from(kinds.len()).map_err(|_| FrameError::TooMany)?);
    for kind in kinds {
        out.extend_from_slice(&kind.to_le_bytes());
    }
    for (&(dx, dy, _, stage, fruit), index) in standing.iter().zip(indices) {
        if stage > STAGE_MOST || fruit > 15 {
            return Err(FrameError::Growth);
        }
        out.extend_from_slice(&dx.to_le_bytes());
        out.extend_from_slice(&dy.to_le_bytes());
        out.extend_from_slice(&[index, stage << 4 | fruit]);
    }
    Ok(())
}

/// Writes a chunk frame (the layout in [`ChunkFrame`]'s doc).
///
/// # Errors
///
/// When the tiles are not a square of at most 255 on a side or the
/// currents not one a tile, when a dry tile has a current, when there
/// are more than 65,535 of some thing or 255 kinds in a palette, or a
/// fruit level or a growth stage is past 15.
pub fn encode_chunk(chunk: &ChunkFrame) -> Result<Vec<u8>, FrameError> {
    let side = chunk.tiles.len().isqrt();
    if side * side != chunk.tiles.len()
        || chunk.currents.len() != chunk.tiles.len()
        || !(chunk.heights.is_empty() || chunk.heights.len() == chunk.tiles.len())
    {
        return Err(FrameError::Shape);
    }
    let side = u8::try_from(side).map_err(|_| FrameError::Shape)?;
    let wet = chunk.tiles.iter().any(|&t| is_water(t));
    let high = !chunk.heights.is_empty();
    let flags = if wet { CHUNK_HAS_WATER } else { 0 } | if high { CHUNK_HAS_HEIGHTS } else { 0 };
    let mut out = Vec::with_capacity(
        CHUNK_HEADER
            + 4
            + 64
            + 2 * chunk.heights.len()
            + 64
            + 6 * chunk.trees.len()
            + 6 * chunk.plants.len()
            + 3 * chunk.natural.len()
            + 16 * chunk.stored.len(),
    );
    out.extend_from_slice(&[BINARY_CHUNK, flags, side, 0]);
    out.extend_from_slice(&chunk.x.to_le_bytes());
    out.extend_from_slice(&chunk.y.to_le_bytes());
    out.extend_from_slice(&chunk.version.to_le_bytes());
    // The ground's length, written once it is known.
    let ground_at = out.len();
    out.extend_from_slice(&[0; 4]);
    let (terrains, indices) = palette(chunk.tiles.iter().map(|&t| terrain_code(t)))?;
    out.push(u8::try_from(terrains.len()).map_err(|_| FrameError::TooMany)?);
    out.extend_from_slice(&terrains);
    if terrains.len() > 1 {
        runs(&mut out, &indices);
    }
    for (&tile, &current) in chunk.tiles.iter().zip(&chunk.currents) {
        if is_water(tile) {
            out.extend_from_slice(&current.to_le_bytes());
        } else if current != 0 {
            return Err(FrameError::DryCurrent);
        }
    }
    for height in &chunk.heights {
        out.extend_from_slice(&height.to_le_bytes());
    }
    let ground = u32::try_from(out.len() - ground_at - 4).map_err(|_| FrameError::TooMany)?;
    out[ground_at..ground_at + 4].copy_from_slice(&ground.to_le_bytes());
    let trees: Vec<_> = chunk
        .trees
        .iter()
        .map(|t| (t.dx, t.dy, t.kind, t.stage, t.fruit))
        .collect();
    write_standing(&mut out, &trees)?;
    let plants: Vec<_> = chunk
        .plants
        .iter()
        .map(|p| (p.dx, p.dy, p.kind, p.stage, p.fruit))
        .collect();
    write_standing(&mut out, &plants)?;
    out.extend_from_slice(&count(chunk.natural.len())?);
    for item in &chunk.natural {
        out.extend_from_slice(&item.slot.to_le_bytes());
        out.push(item.material);
    }
    out.extend_from_slice(&count(chunk.stored.len())?);
    for item in &chunk.stored {
        out.extend_from_slice(&item.id.to_le_bytes());
        out.extend_from_slice(&[item.dx, item.dy]);
        out.extend_from_slice(&item.material.to_le_bytes());
        out.extend_from_slice(&item.mass_g.to_le_bytes());
    }
    Ok(out)
}

/// Reads a binary message byte by byte.
struct Reader<'a> {
    bytes: &'a [u8],
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], FrameError> {
        let (head, rest) = self
            .bytes
            .split_first_chunk::<N>()
            .ok_or(FrameError::Length)?;
        self.bytes = rest;
        Ok(*head)
    }

    fn u8(&mut self) -> Result<u8, FrameError> {
        Ok(self.take::<1>()?[0])
    }

    fn u16(&mut self) -> Result<u16, FrameError> {
        self.take().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Result<u32, FrameError> {
        self.take().map(u32::from_le_bytes)
    }

    fn skip(&mut self, n: usize) -> Result<(), FrameError> {
        self.bytes = self.bytes.get(n..).ok_or(FrameError::Length)?;
        Ok(())
    }

    /// A varint ([`varint`]) of at most 32 bits.
    fn varint(&mut self) -> Result<u32, FrameError> {
        let mut n: u32 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.u8()?;
            let bits = u32::from(byte & 0x7F);
            if shift == 28 && bits > 0x0F {
                return Err(FrameError::Runs);
            }
            n |= bits << shift;
            if byte & 0x80 == 0 {
                return Ok(n);
            }
        }
        Err(FrameError::Runs)
    }

    /// Runs ([`runs`]) of `n` values in all.
    fn runs(&mut self, n: usize) -> Result<Vec<u8>, FrameError> {
        let mut values = Vec::with_capacity(n);
        while values.len() < n {
            let value = self.u8()?;
            let length = usize::try_from(self.varint()?).map_err(|_| FrameError::Runs)?;
            if length == 0 || length > n - values.len() {
                return Err(FrameError::Runs);
            }
            values.resize(values.len() + length, value);
        }
        Ok(values)
    }

    /// Trees or plants ([`write_standing`]), each `(dx, dy, kind, stage,
    /// fruit)`.
    fn standing(&mut self) -> Result<Vec<Placed>, FrameError> {
        let n = self.u16()?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let k = self.u8()?;
        let kinds = (0..k).map(|_| self.u16()).collect::<Result<Vec<_>, _>>()?;
        (0..n)
            .map(|_| {
                let (dx, dy) = (self.u16()?, self.u16()?);
                let kind = *kinds.get(usize::from(self.u8()?)).ok_or(FrameError::Runs)?;
                let growth = self.u8()?;
                Ok((dx, dy, kind, growth >> 4, growth & 0x0F))
            })
            .collect()
    }

    /// A chunk's `side × side` tiles: its palette, then its runs when the
    /// palette holds more than one terrain.
    fn tiles(&mut self, side: usize) -> Result<Vec<Terrain>, FrameError> {
        let entries = self.u8()?;
        let terrains = (0..entries)
            .map(|_| {
                let code = self.u8()?;
                terrain_of_code(code).ok_or(FrameError::Terrain(code))
            })
            .collect::<Result<Vec<_>, _>>()?;
        match terrains.as_slice() {
            [] if side == 0 => Ok(Vec::new()),
            [] => Err(FrameError::Runs),
            [only] => Ok(vec![*only; side * side]),
            _ => self
                .runs(side * side)?
                .into_iter()
                .map(|i| {
                    terrains
                        .get(usize::from(i))
                        .copied()
                        .ok_or(FrameError::Runs)
                })
                .collect(),
        }
    }

    /// A chunk frame's header and ground's length: its flags, side, x, y
    /// and version.
    fn chunk_header(&mut self) -> Result<(u8, u8, i32, i32, u32, usize), FrameError> {
        let [kind, flags, side, _] = self.take::<4>()?;
        if kind != BINARY_CHUNK {
            return Err(FrameError::Kind(kind));
        }
        let x = i32::from_le_bytes(self.take()?);
        let y = i32::from_le_bytes(self.take()?);
        let version = self.u32()?;
        let ground = usize::try_from(self.u32()?).map_err(|_| FrameError::Length)?;
        Ok((flags, side, x, y, version, ground))
    }
}

/// The fruit a chunk frame shows ([`encode_chunk`]): its trees' levels,
/// then its plants', in its order, read without decoding the rest.
///
/// # Errors
///
/// When the bytes end before its plants, or are not a chunk frame.
pub fn frame_fruit(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>), FrameError> {
    let mut r = Reader { bytes };
    let (_, _, _, _, _, ground) = r.chunk_header()?;
    r.skip(ground)?;
    let trees = r.standing()?.iter().map(|t| t.4).collect();
    let plants = r.standing()?.iter().map(|p| p.4).collect();
    Ok((trees, plants))
}

/// Reads a chunk frame ([`encode_chunk`]).
///
/// # Errors
///
/// When the bytes are not a whole frame and nothing more, a tile code is
/// no terrain's, or runs or palettes do not hold together.
pub fn decode_chunk(bytes: &[u8]) -> Result<ChunkFrame, FrameError> {
    let mut r = Reader { bytes };
    let (flags, side, x, y, version, ground) = r.chunk_header()?;
    let after_ground = r
        .bytes
        .len()
        .checked_sub(ground)
        .ok_or(FrameError::Length)?;
    let tiles = r.tiles(usize::from(side))?;
    let mut currents = vec![0; tiles.len()];
    if flags & CHUNK_HAS_WATER != 0 {
        for (current, &tile) in currents.iter_mut().zip(&tiles) {
            if is_water(tile) {
                *current = r.u16()?;
            }
        }
    }
    let heights = if flags & CHUNK_HAS_HEIGHTS != 0 {
        (0..tiles.len())
            .map(|_| r.take().map(i16::from_le_bytes))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    if r.bytes.len() != after_ground {
        return Err(FrameError::Length);
    }
    let trees = r
        .standing()?
        .into_iter()
        .map(|(dx, dy, kind, stage, fruit)| StandingTree {
            dx,
            dy,
            kind,
            stage,
            fruit,
        })
        .collect();
    let plants = r
        .standing()?
        .into_iter()
        .map(|(dx, dy, kind, stage, fruit)| Standing {
            dx,
            dy,
            kind,
            stage,
            fruit,
        })
        .collect();
    let n = r.u16()?;
    let natural = (0..n)
        .map(|_| {
            Ok(NaturalItem {
                slot: r.u16()?,
                material: r.u8()?,
            })
        })
        .collect::<Result<Vec<_>, FrameError>>()?;
    let n = r.u16()?;
    let stored = (0..n)
        .map(|_| {
            Ok(StoredItem {
                id: u64::from_le_bytes(r.take()?),
                dx: r.u8()?,
                dy: r.u8()?,
                material: r.u16()?,
                mass_g: r.u32()?,
            })
        })
        .collect::<Result<Vec<_>, FrameError>>()?;
    if !r.bytes.is_empty() {
        return Err(FrameError::Length);
    }
    Ok(ChunkFrame {
        x,
        y,
        version,
        tiles,
        currents,
        heights,
        trees,
        plants,
        natural,
        stored,
    })
}

/// Bytes of the far view's header ([`encode_far_view`]).
pub const FAR_VIEW_HEADER: usize = 16;

/// The land around the body, coarse, for the client to draw past the
/// chunks it holds (in a haze): sent after the first chunks, and again
/// when the body has gone far from its centre. What can be seen from afar
/// anyway, nothing that lies on it. A binary message of kind
/// [`BINARY_FAR_VIEW`] since protocol v30 (a JSON message before),
/// little-endian:
///
/// - header, 16 bytes: `kind u8` (1), a byte 0, `cell u16`, `x i32`,
///   `y i32`, `width u16`, `height u16`;
/// - the cells as runs `(letter u8, length varint)` row by row (the
///   varint as a chunk frame's), until the `width × height` cells are
///   told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarView {
    /// Tiles each cell stands for, either way.
    pub cell: u16,
    /// Column of the first cell, in cells (cell x spans tiles
    /// `x × cell .. (x + 1) × cell`).
    pub x: i32,
    /// Row of the first cell, in cells.
    pub y: i32,
    /// Cells across.
    pub width: u16,
    /// Cells down.
    pub height: u16,
    /// One letter a cell, row by row: `g` grass, `f` forest, `w` river,
    /// `o` ford, `b` brook, `r` rock, `.` past the map.
    pub cells: Vec<u8>,
}

/// Writes the far view (the layout in [`FarView`]'s doc).
///
/// # Errors
///
/// When its cells are not its width times its height.
pub fn encode_far_view(far: &FarView) -> Result<Vec<u8>, FrameError> {
    if far.cells.len() != usize::from(far.width) * usize::from(far.height) {
        return Err(FrameError::Shape);
    }
    let mut out = Vec::with_capacity(FAR_VIEW_HEADER + far.cells.len() / 4);
    out.extend_from_slice(&[BINARY_FAR_VIEW, 0]);
    out.extend_from_slice(&far.cell.to_le_bytes());
    out.extend_from_slice(&far.x.to_le_bytes());
    out.extend_from_slice(&far.y.to_le_bytes());
    out.extend_from_slice(&far.width.to_le_bytes());
    out.extend_from_slice(&far.height.to_le_bytes());
    runs(&mut out, &far.cells);
    Ok(out)
}

/// Reads the far view ([`encode_far_view`]).
///
/// # Errors
///
/// When the bytes are not a whole far view and nothing more.
pub fn decode_far_view(bytes: &[u8]) -> Result<FarView, FrameError> {
    let mut r = Reader { bytes };
    let [kind, _] = r.take::<2>()?;
    if kind != BINARY_FAR_VIEW {
        return Err(FrameError::Kind(kind));
    }
    let cell = r.u16()?;
    let x = i32::from_le_bytes(r.take()?);
    let y = i32::from_le_bytes(r.take()?);
    let (width, height) = (r.u16()?, r.u16()?);
    let cells = r.runs(usize::from(width) * usize::from(height))?;
    if !r.bytes.is_empty() {
        return Err(FrameError::Length);
    }
    Ok(FarView {
        cell,
        x,
        y,
        width,
        height,
        cells,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of each client message, with its fields filled: the round
    /// trip's list and the client's golden (`client_messages_v33.jsonl`).
    fn every_client_message() -> Vec<ClientMessage> {
        vec![
            ClientMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                held: None,
            },
            ClientMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                held: Some(HeldChunks {
                    world: "0123456789abcdef".to_owned(),
                    chunks: vec![(3, -1, 0), (4, 7, 12)],
                }),
            },
            ClientMessage::Ping { nonce: 42 },
            ClientMessage::MoveTo { x: 3, y: -1 },
            ClientMessage::Eat { item: 12 },
            ClientMessage::PickUp { item: 12 },
            ClientMessage::Drop { item: 12 },
            ClientMessage::Hold { item: 12 },
            ClientMessage::Stow { item: 12 },
            ClientMessage::Drink { x: 4, y: -2 },
            ClientMessage::Sleep,
            ClientMessage::Wake,
            ClientMessage::DevTeleport { x: 1500, y: -2 },
            ClientMessage::ChunkMissing { x: 3, y: -1 },
        ]
    }

    #[test]
    fn client_messages_round_trip() {
        for message in every_client_message() {
            let text = encode(&message).unwrap();
            let back: ClientMessage = decode(&text).unwrap();
            assert_eq!(message, back);
        }
    }

    /// The tag of a client message on the wire; exhaustive, so a new
    /// variant is added here, to [`CLIENT_KINDS`] and to
    /// [`every_client_message`] together.
    fn client_kind(message: &ClientMessage) -> &'static str {
        match message {
            ClientMessage::Hello { .. } => "hello",
            ClientMessage::Ping { .. } => "ping",
            ClientMessage::MoveTo { .. } => "move_to",
            ClientMessage::Eat { .. } => "eat",
            ClientMessage::PickUp { .. } => "pick_up",
            ClientMessage::Drop { .. } => "drop",
            ClientMessage::Hold { .. } => "hold",
            ClientMessage::Stow { .. } => "stow",
            ClientMessage::Drink { .. } => "drink",
            ClientMessage::Sleep => "sleep",
            ClientMessage::Wake => "wake",
            ClientMessage::DevTeleport { .. } => "dev_teleport",
            ClientMessage::ChunkMissing { .. } => "chunk_missing",
        }
    }

    /// Every kind of client message, as tagged on the wire.
    const CLIENT_KINDS: [&str; 13] = [
        "hello",
        "ping",
        "move_to",
        "eat",
        "pick_up",
        "drop",
        "hold",
        "stow",
        "drink",
        "sleep",
        "wake",
        "dev_teleport",
        "chunk_missing",
    ];

    /// The tag of a server message on the wire; exhaustive, so a new
    /// variant is added here, to [`SERVER_KINDS`] and to
    /// [`every_server_message`] together.
    fn server_kind(message: &ServerMessage) -> &'static str {
        match message {
            ServerMessage::Welcome { .. } => "welcome",
            ServerMessage::WorldState { .. } => "world_state",
            ServerMessage::ChunkBodies { .. } => "chunk_bodies",
            ServerMessage::ChunkSame { .. } => "chunk_same",
            ServerMessage::ChunkFruit { .. } => "chunk_fruit",
            ServerMessage::View { .. } => "view",
            ServerMessage::Pong { .. } => "pong",
            ServerMessage::DevOverview { .. } => "dev_overview",
            ServerMessage::ProtocolMismatch { .. } => "protocol_mismatch",
            ServerMessage::DayStarted { .. } => "day_started",
            ServerMessage::SeasonStarted { .. } => "season_started",
            ServerMessage::NightFell { .. } => "night_fell",
            ServerMessage::BodyCondition { .. } => "body_condition",
            ServerMessage::BodySleeps { .. } => "body_sleeps",
            ServerMessage::BodyDied { .. } => "body_died",
            ServerMessage::BodyAssigned { .. } => "body_assigned",
            ServerMessage::ItemAdded { .. } => "item_added",
            ServerMessage::ItemRemoved { .. } => "item_removed",
            ServerMessage::ActRefused { .. } => "act_refused",
            ServerMessage::DrinkRefused { .. } => "drink_refused",
            ServerMessage::Inventory { .. } => "inventory",
            ServerMessage::BodyHolds { .. } => "body_holds",
            ServerMessage::BodyWalks { .. } => "body_walks",
            ServerMessage::BodyStopped { .. } => "body_stopped",
            ServerMessage::BodyLeft { .. } => "body_left",
            ServerMessage::MoveRefused { .. } => "move_refused",
            ServerMessage::BodyBlocked { .. } => "body_blocked",
            ServerMessage::BodyThinks { .. } => "body_thinks",
        }
    }

    /// Every kind of server message, as tagged on the wire.
    const SERVER_KINDS: [&str; 28] = [
        "welcome",
        "world_state",
        "chunk_bodies",
        "chunk_same",
        "chunk_fruit",
        "view",
        "pong",
        "dev_overview",
        "protocol_mismatch",
        "day_started",
        "season_started",
        "night_fell",
        "body_condition",
        "body_sleeps",
        "body_died",
        "body_assigned",
        "item_added",
        "item_removed",
        "act_refused",
        "drink_refused",
        "inventory",
        "body_holds",
        "body_walks",
        "body_stopped",
        "body_left",
        "move_refused",
        "body_blocked",
        "body_thinks",
    ];

    /// The lists hold every kind of message, and the tags on the wire
    /// are the kinds the client switches on.
    /// Finding N10: a message with fields the protocol does not know
    /// decodes as the same message without them (D26), and the unknown
    /// fields are told by name; a message as encoded has none.
    #[test]
    fn unknown_fields_are_ignored_when_decoding_and_told_by_name() {
        let message = ClientMessage::MoveTo { x: 10, y: -3 };
        let clean = encode(&message).unwrap();
        assert_eq!(decode::<ClientMessage>(&clean).unwrap(), message);
        assert_eq!(unknown_fields(&clean, &message), Vec::<String>::new());

        let probed = clean.replacen('{', r#"{"evil":[1,2,3],"zzz":null,"#, 1);
        let decoded: ClientMessage = decode(&probed).unwrap();
        assert_eq!(decoded, message, "the unknown fields change nothing");
        assert_eq!(unknown_fields(&probed, &decoded), ["evil", "zzz"]);

        let sleep: ClientMessage = decode(r#"{"type":"sleep","x":1}"#).unwrap();
        assert_eq!(sleep, ClientMessage::Sleep);
        assert_eq!(unknown_fields(r#"{"type":"sleep","x":1}"#, &sleep), ["x"]);

        // What is not an object has no fields to tell.
        assert_eq!(unknown_fields("[1]", &message), Vec::<String>::new());
    }

    #[test]
    fn the_lists_hold_every_kind_of_message() {
        for kinds in [&CLIENT_KINDS[..], &SERVER_KINDS[..]] {
            let mut sorted = kinds.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), kinds.len(), "a kind twice: {kinds:?}");
        }
        for kind in CLIENT_KINDS {
            let message = every_client_message()
                .into_iter()
                .find(|m| client_kind(m) == kind)
                .unwrap_or_else(|| panic!("no {kind} in every_client_message"));
            assert!(
                encode(&message)
                    .unwrap()
                    .starts_with(&format!("{{\"type\":\"{kind}\"")),
                "{kind} is not its tag on the wire"
            );
        }
        for kind in SERVER_KINDS {
            let message = every_server_message()
                .into_iter()
                .find(|m| server_kind(m) == kind)
                .unwrap_or_else(|| panic!("no {kind} in every_server_message"));
            assert!(
                encode(&message)
                    .unwrap()
                    .starts_with(&format!("{{\"type\":\"{kind}\"")),
                "{kind} is not its tag on the wire"
            );
        }
    }

    /// The JSON the server writes for one of each message, kept for the
    /// client's tests (`client/tests/fixtures/*_messages_v33.jsonl`, a
    /// message a line): the client decodes every server message and reads
    /// its fields back, and builds every client message the same. A key
    /// renamed on one side only breaks this test or the client's. Written
    /// when absent, compared otherwise: a change of the wire is a change
    /// of the golden, on purpose.
    #[test]
    fn the_golden_messages_are_the_clients() {
        let fixtures =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../client/tests/fixtures");
        let server: Vec<String> = every_server_message()
            .iter()
            .map(|m| encode(m).unwrap())
            .collect();
        let client: Vec<String> = every_client_message()
            .iter()
            .map(|m| encode(m).unwrap())
            .collect();
        for (name, lines) in [
            ("server_messages_v33.jsonl", server),
            ("client_messages_v33.jsonl", client),
        ] {
            let path = fixtures.join(name);
            let text = lines.join("\n") + "\n";
            if !path.exists() {
                std::fs::write(&path, &text).unwrap();
            }
            let golden = std::fs::read_to_string(&path).expect("the golden messages, written");
            assert_eq!(golden, text, "the wire changed: write {name} again");
        }
    }

    /// One of each server message, with its fields filled: the round
    /// trip's list and the client's golden (`server_messages_v33.jsonl`).
    #[allow(
        clippy::too_many_lines,
        reason = "one straight reading, top to bottom; splitting it would scatter the rule"
    )]
    fn every_server_message() -> Vec<ServerMessage> {
        vec![
            ServerMessage::Welcome {
                protocol_version: PROTOCOL_VERSION,
                tick: 7,
                body: Some(1),
            },
            ServerMessage::Welcome {
                protocol_version: PROTOCOL_VERSION,
                tick: 7,
                body: None,
            },
            ServerMessage::WorldState {
                width: 256,
                height: 256,
                chunk_size: 32,
                materials: vec![MaterialView {
                    id: "flint".into(),
                    name: "Flint".into(),
                    description: "A hard stone.".into(),
                    colour: "#5e5a52".into(),
                    edible: false,
                    mass_g: 400,
                }],
                species: vec![SpeciesView {
                    id: "oak".into(),
                    name: "Oak".into(),
                    height_cm: 400,
                }],
                flora: vec![FloraView {
                    id: "bramble".into(),
                    name: "Bramble".into(),
                    family: "shrub".into(),
                    height_cm: 90,
                }],
                night: true,
                clock: Clock {
                    tick: 3_600,
                    ticks_per_second: 10,
                    ticks_per_day: 72_000,
                    days_per_year: 50,
                    time_scale_permille: 1000,
                },
                world: "0123456789abcdef".to_owned(),
            },
            ServerMessage::ChunkBodies {
                x: 5,
                y: -1,
                bodies: vec![BodyState {
                    id: 1,
                    at: Point { x: 160_500, y: 500 },
                    route: vec![Point { x: 170_500, y: 500 }],
                    arrivals: vec![80],
                    speed_cm_per_s: 143,
                    asleep: false,
                    holds: Some(ItemView {
                        id: 5,
                        material: "flint".into(),
                        mass_g: 400,
                    }),
                }],
            },
            ServerMessage::ChunkSame {
                x: 5,
                y: -4,
                version: 3,
            },
            ServerMessage::ChunkFruit {
                x: -5,
                y: 4,
                version: 2,
                trees: fruit_digits(&[0, 8, 3]),
                plants: String::new(),
            },
            ServerMessage::View {
                x: -2,
                y: 3,
                width: 19,
                height: 17,
            },
            ServerMessage::Pong { nonce: 42 },
            ServerMessage::DevOverview {
                cell: 8,
                width: 2,
                height: 2,
                cells: "gfwr".to_owned(),
            },
            ServerMessage::ProtocolMismatch { expected: 1 },
            ServerMessage::DayStarted {
                day: 2,
                tick: 72_000,
            },
            ServerMessage::SeasonStarted {
                year: 2,
                season: Season::Autumn,
            },
            ServerMessage::DrinkRefused {
                body: 1,
                x: 3,
                y: -4,
                reason: Refusal::NotWater,
            },
            ServerMessage::BodyWalks {
                body: 1,
                at: Point { x: 4_500, y: 5_500 },
                route: vec![Point { x: 6_500, y: 5_500 }, Point { x: 6_500, y: 9_500 }],
                arrivals: vec![23, 51],
                speed_cm_per_s: 143,
                tick: 9,
            },
            ServerMessage::BodyStopped {
                body: 1,
                at: Point { x: 6_500, y: 9_500 },
            },
            ServerMessage::NightFell { day: 3 },
            ServerMessage::BodyCondition {
                body: 1,
                condition: Condition {
                    vitality: 88,
                    hunger: 40,
                    thirst: 75,
                    cold: 0,
                    fatigue: 65,
                    asleep: false,
                },
            },
            ServerMessage::BodySleeps {
                body: 2,
                asleep: true,
            },
            ServerMessage::BodyDied {
                body: 1,
                cause: Some(DeathCause::Froze),
            },
            ServerMessage::BodyDied {
                body: 2,
                cause: None,
            },
            ServerMessage::BodyAssigned { body: Some(2) },
            ServerMessage::BodyAssigned { body: None },
            ServerMessage::ItemAdded {
                item: ItemState {
                    id: 77,
                    x: 1,
                    y: 2,
                    material: "corpse".into(),
                    mass_g: 60_000,
                },
                by: None,
            },
            ServerMessage::ItemAdded {
                item: ItemState {
                    id: 78,
                    x: 1,
                    y: 2,
                    material: "berries".into(),
                    mass_g: 900,
                },
                by: Some(4),
            },
            ServerMessage::ItemRemoved {
                item: 12,
                x: 1,
                y: 2,
                by: None,
            },
            ServerMessage::ItemRemoved {
                item: 78,
                x: 1,
                y: 2,
                by: Some(5),
            },
            ServerMessage::ActRefused {
                body: 1,
                act: ItemAct::PickUp,
                item: 12,
                reason: Refusal::TooHeavy,
            },
            ServerMessage::Inventory {
                body: 1,
                held: Some(ItemView {
                    id: 5,
                    material: "flint".into(),
                    mass_g: 400,
                }),
                carried: vec![ItemView {
                    id: 6,
                    material: "berries".into(),
                    mass_g: 100,
                }],
                load_g: 500,
                capacity_g: 20_000,
            },
            ServerMessage::BodyHolds {
                body: 1,
                item: None,
            },
            ServerMessage::BodyLeft { body: 1 },
            ServerMessage::MoveRefused {
                body: 1,
                x: 4,
                y: 5,
                reason: Blockage::Water,
            },
            ServerMessage::BodyBlocked {
                body: 1,
                at: Point {
                    x: 34_700,
                    y: 40_500,
                },
                x: 40,
                y: 40,
                reason: Blockage::Water,
            },
            ServerMessage::BodyBlocked {
                body: 1,
                at: Point { x: 0, y: 0 },
                x: 4,
                y: 5,
                reason: Blockage::NoWay,
            },
            ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::Skirting { side: Side::Left },
                at: Point { x: 7_500, y: 2_500 },
            },
            ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::Skirting { side: Side::Right },
                at: Point { x: 0, y: 0 },
            },
            ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::WaySeen,
                at: Point { x: 1, y: 2 },
            },
            ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::NoWay,
                at: Point { x: 3, y: 4 },
            },
        ]
    }

    #[test]
    fn server_messages_round_trip() {
        for message in every_server_message() {
            let text = encode(&message).unwrap();
            let back: ServerMessage = decode(&text).unwrap();
            assert_eq!(message, back);
        }
    }

    #[test]
    fn the_year_and_thirst_on_the_wire() {
        assert_eq!(
            encode(&ClientMessage::Drink { x: 4, y: 6 }).unwrap(),
            r#"{"type":"drink","x":4,"y":6}"#
        );
        assert_eq!(
            encode(&ServerMessage::SeasonStarted {
                year: 1,
                season: Season::Summer,
            })
            .unwrap(),
            r#"{"type":"season_started","year":1,"season":"summer"}"#
        );
        assert_eq!(
            encode(&ServerMessage::DrinkRefused {
                body: 1,
                x: 2,
                y: 3,
                reason: Refusal::NotWater,
            })
            .unwrap(),
            r#"{"type":"drink_refused","body":1,"x":2,"y":3,"reason":"not_water"}"#
        );
        let condition = Condition {
            vitality: 90,
            hunger: 10,
            thirst: 75,
            cold: 0,
            fatigue: 5,
            asleep: false,
        };
        assert_eq!(
            serde_json::to_string(&condition).unwrap(),
            r#"{"vitality":90,"hunger":10,"thirst":75,"cold":0,"fatigue":5,"asleep":false}"#
        );
        assert_eq!(
            serde_json::to_string(&DeathCause::Dehydrated).unwrap(),
            r#""dehydrated""#
        );
    }

    #[test]
    fn wire_format_is_tagged_snake_case() {
        let text = encode(&ClientMessage::Ping { nonce: 1 }).unwrap();
        assert_eq!(text, r#"{"type":"ping","nonce":1}"#);
        let text = encode(&ClientMessage::MoveTo { x: 2, y: 3 }).unwrap();
        assert_eq!(text, r#"{"type":"move_to","x":2,"y":3}"#);
        assert_eq!(
            encode(&ClientMessage::Sleep).unwrap(),
            r#"{"type":"sleep"}"#
        );
        assert_eq!(
            encode(&ClientMessage::Eat { item: 5 }).unwrap(),
            r#"{"type":"eat","item":5}"#
        );
        assert_eq!(
            encode(&ClientMessage::DevTeleport { x: 7, y: 9 }).unwrap(),
            r#"{"type":"dev_teleport","x":7,"y":9}"#
        );
        assert_eq!(
            encode(&ServerMessage::DevOverview {
                cell: 8,
                width: 1,
                height: 1,
                cells: "g".to_owned(),
            })
            .unwrap(),
            r#"{"type":"dev_overview","cell":8,"width":1,"height":1,"cells":"g"}"#
        );
        assert_eq!(
            encode(&ServerMessage::ActRefused {
                body: 1,
                act: ItemAct::PickUp,
                item: 5,
                reason: Refusal::OutOfReach,
            })
            .unwrap(),
            r#"{"type":"act_refused","body":1,"act":"pick_up","item":5,"reason":"out_of_reach"}"#
        );
        assert_eq!(
            encode(&ServerMessage::MoveRefused {
                body: 1,
                x: 4,
                y: 5,
                reason: Blockage::Water,
            })
            .unwrap(),
            r#"{"type":"move_refused","body":1,"x":4,"y":5,"reason":"water"}"#
        );
        assert_eq!(
            encode(&ServerMessage::BodyBlocked {
                body: 1,
                at: Point { x: 1500, y: 2500 },
                x: 9,
                y: 2,
                reason: Blockage::NoWay,
            })
            .unwrap(),
            r#"{"type":"body_blocked","body":1,"at":{"x":1500,"y":2500},"x":9,"y":2,"reason":"no_way"}"#
        );
        assert_eq!(
            encode(&ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::Skirting { side: Side::Right },
                at: Point { x: 1500, y: 2500 },
            })
            .unwrap(),
            r#"{"type":"body_thinks","body":1,"thought":{"kind":"skirting","side":"right"},"at":{"x":1500,"y":2500}}"#
        );
        assert_eq!(
            encode(&ServerMessage::BodyThinks {
                body: 1,
                thought: Thought::NoWay,
                at: Point { x: 1, y: 2 },
            })
            .unwrap(),
            r#"{"type":"body_thinks","body":1,"thought":{"kind":"no_way"},"at":{"x":1,"y":2}}"#
        );
        assert_eq!(
            encode(&ServerMessage::ChunkBodies {
                x: 1,
                y: 2,
                bodies: vec![],
            })
            .unwrap(),
            r#"{"type":"chunk_bodies","x":1,"y":2,"bodies":[]}"#
        );
    }

    #[test]
    fn unknown_messages_are_rejected() {
        assert!(decode::<ClientMessage>(r#"{"type":"teleport"}"#).is_err());
        assert!(decode::<ClientMessage>("not json").is_err());
    }
    /// The reference chunk of the golden bytes: water, dry land and marsh, trees,
    /// plants, natural and stored items, on a chunk of 4 × 4 tiles.
    fn reference_chunk() -> ChunkFrame {
        use Terrain::{Brook, Ford, Forest, Grass, Marsh, Rock, Water};
        ChunkFrame {
            x: 3,
            y: -2,
            version: 7,
            tiles: vec![
                Grass, Forest, Water, Ford, //
                Brook, Rock, Grass, Water, //
                Forest, Forest, Grass, Marsh, //
                Rock, Rock, Rock, Brook,
            ],
            currents: vec![
                0,
                0,
                4 * 256 + 35,
                50, //
                12 * 256 + 1,
                0,
                0,
                0, //
                0,
                0,
                0,
                0, //
                0,
                0,
                0,
                15 * 256 + 255,
            ],
            heights: vec![
                0, 1, -1, 7, //
                32_767, -32_768, 120, 121, //
                0, 0, 0, 0, //
                5, 4, 3, 2,
            ],
            trees: vec![
                StandingTree {
                    dx: 31_999,
                    dy: 0,
                    kind: 2,
                    stage: STAGE_GROWN,
                    fruit: FRUIT_LEVELS,
                },
                StandingTree {
                    dx: 1_500,
                    dy: 2_250,
                    kind: 0,
                    stage: STAGE_MOST,
                    fruit: 3,
                },
            ],
            plants: vec![
                Standing {
                    dx: 700,
                    dy: 3_900,
                    kind: 11,
                    stage: STAGE_GROWN,
                    fruit: FRUIT_NONE,
                },
                Standing {
                    dx: 2_000,
                    dy: 100,
                    kind: 300,
                    stage: 2,
                    fruit: 5,
                },
            ],
            natural: vec![
                NaturalItem {
                    slot: 1 << 6 | 3,
                    material: 4,
                },
                NaturalItem {
                    slot: 15 << 6,
                    material: 0,
                },
            ],
            stored: vec![StoredItem {
                id: 0x0001_0000_0000_002a,
                dx: 3,
                dy: 1,
                material: 513,
                mass_g: 70_123,
            }],
        }
    }

    #[test]
    fn fruit_levels_go_as_one_digit_each() {
        let levels: Vec<u8> = (0..=FRUIT_LEVELS).collect();
        let digits = fruit_digits(&levels);
        assert_eq!(digits, "012345678");
        assert_eq!(fruit_levels(&digits), Some(levels));
        assert_eq!(fruit_levels(""), Some(vec![]));
        assert_eq!(fruit_levels("19"), None, "past the top level");
        assert_eq!(fruit_levels("1a"), None);
        // A frame ending within its plants (the reference's last 45
        // bytes are its plants and items): no fruit read.
        let bytes = encode_chunk(&reference_chunk()).unwrap();
        assert_eq!(
            frame_fruit(&bytes[..bytes.len() - 40]),
            Err(FrameError::Length)
        );
    }

    #[test]
    fn chunk_frames_round_trip() {
        let mut dense = reference_chunk();
        dense.tiles = vec![Terrain::Forest; 32 * 32];
        dense.currents = vec![0; 32 * 32];
        dense.heights = (0..32 * 32)
            .map(|i| i16::try_from(i * 7 - 3000).unwrap())
            .collect();
        dense.trees = (0..400_u16)
            .map(|i| StandingTree {
                dx: i * 80,
                dy: 32_000 - i * 80,
                kind: i % 7 * 100,
                stage: u8::try_from(i % 16).unwrap(),
                fruit: u8::try_from(i % 9).unwrap(),
            })
            .collect();
        dense.plants = (0..2_000_u16)
            .map(|i| Standing {
                dx: i * 16,
                dy: i,
                kind: i % 255,
                stage: STAGE_GROWN,
                fruit: u8::try_from(i % 9).unwrap(),
            })
            .collect();
        let empty = ChunkFrame {
            x: 0,
            y: 0,
            version: 0,
            tiles: vec![Terrain::Grass; 32 * 32],
            currents: vec![0; 32 * 32],
            heights: vec![],
            trees: vec![],
            plants: vec![],
            natural: vec![],
            stored: vec![],
        };
        for chunk in [reference_chunk(), dense, empty] {
            let bytes = encode_chunk(&chunk).unwrap();
            assert_eq!(decode_chunk(&bytes).unwrap(), chunk);
            let fruit = frame_fruit(&bytes).unwrap();
            assert_eq!(
                fruit,
                (
                    chunk.trees.iter().map(|t| t.fruit).collect(),
                    chunk.plants.iter().map(|p| p.fruit).collect()
                ),
                "the fruit read alone is the frame's"
            );
        }
        let empty_bytes = encode_chunk(&ChunkFrame {
            x: 0,
            y: 0,
            version: 0,
            tiles: vec![Terrain::Grass; 32 * 32],
            currents: vec![0; 32 * 32],
            heights: vec![],
            trees: vec![],
            plants: vec![],
            natural: vec![],
            stored: vec![],
        })
        .unwrap();
        assert_eq!(
            empty_bytes.len(),
            CHUNK_HEADER + 4 + 2 + 4 * 2,
            "one terrain: its palette alone; a dry chunk carries no currents, a flat world no heights"
        );
        // A chunk of two terrains: its palette and two runs.
        let mut halves = decode_chunk(&empty_bytes).unwrap();
        halves.tiles[512..].fill(Terrain::Forest);
        let bytes = encode_chunk(&halves).unwrap();
        assert_eq!(bytes.len(), CHUNK_HEADER + 4 + 3 + 2 * 3 + 4 * 2);
        assert_eq!(decode_chunk(&bytes).unwrap(), halves);
        // The marsh (v33): one more terrain of the palette, code 7, laid
        // in runs as any other.
        halves.tiles[100..300].fill(Terrain::Marsh);
        let bytes = encode_chunk(&halves).unwrap();
        assert_eq!(bytes[CHUNK_HEADER + 4..CHUNK_HEADER + 4 + 4], [3, 1, 7, 2]);
        assert_eq!(decode_chunk(&bytes).unwrap(), halves);
        assert_eq!(terrain_of_code(7), Some(Terrain::Marsh));
        assert!(!is_water(Terrain::Marsh));
    }

    #[test]
    fn the_far_view_round_trips_as_runs() {
        let mut cells = vec![b'.'; 300];
        cells.extend(std::iter::repeat_n(b'g', 200));
        cells.extend(b"fwobr");
        cells.extend(std::iter::repeat_n(b'f', 495));
        let far = FarView {
            cell: 8,
            x: -3,
            y: 40,
            width: 50,
            height: 20,
            cells,
        };
        let bytes = encode_far_view(&far).unwrap();
        assert_eq!(binary_kind(&bytes), Some(BINARY_FAR_VIEW));
        // 8 runs, 3 of them longer than 127 (a varint of two bytes).
        assert_eq!(bytes.len(), FAR_VIEW_HEADER + 8 * 2 + 3);
        assert_eq!(decode_far_view(&bytes).unwrap(), far);
        assert_eq!(
            decode_far_view(&bytes[..bytes.len() - 1]),
            Err(FrameError::Length)
        );
        let mut longer = bytes.clone();
        longer.extend([b'g', 1]);
        assert_eq!(
            decode_far_view(&longer),
            Err(FrameError::Length),
            "past the cells"
        );
        let mut overlong = bytes.clone();
        // The last run, 495 cells (0xEF 0x03): one more than is left.
        let last = overlong.len() - 2;
        overlong[last] += 1;
        assert_eq!(
            decode_far_view(&overlong),
            Err(FrameError::Runs),
            "a run past the cells"
        );
        assert_eq!(decode_chunk(&bytes), Err(FrameError::Kind(BINARY_FAR_VIEW)));
        let chunk = encode_chunk(&reference_chunk()).unwrap();
        assert_eq!(binary_kind(&chunk), Some(BINARY_CHUNK));
        assert_eq!(decode_far_view(&chunk), Err(FrameError::Kind(BINARY_CHUNK)));
        let ragged = FarView { width: 49, ..far };
        assert_eq!(encode_far_view(&ragged), Err(FrameError::Shape));
        assert_eq!(binary_kind(&[]), None);
    }

    #[test]
    fn chunk_frames_refuse_what_they_cannot_carry() {
        let mut dry_current = reference_chunk();
        dry_current.currents[0] = 3;
        assert_eq!(encode_chunk(&dry_current), Err(FrameError::DryCurrent));
        let mut ragged = reference_chunk();
        ragged.tiles.pop();
        assert_eq!(encode_chunk(&ragged), Err(FrameError::Shape));
        let mut short = reference_chunk();
        short.heights.pop();
        assert_eq!(encode_chunk(&short), Err(FrameError::Shape));
        let bytes = encode_chunk(&reference_chunk()).unwrap();
        assert_eq!(
            decode_chunk(&bytes[..bytes.len() - 1]),
            Err(FrameError::Length)
        );
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(decode_chunk(&longer), Err(FrameError::Length));
        let mut unknown = bytes.clone();
        // The first terrain of the palette, after the ground's length and
        // the palette's size.
        unknown[CHUNK_HEADER + 4 + 1] = 9;
        assert_eq!(decode_chunk(&unknown), Err(FrameError::Terrain(9)));
        let mut past = bytes;
        // The first run's palette index.
        let k = usize::from(past[CHUNK_HEADER + 4]);
        past[CHUNK_HEADER + 4 + 1 + k] = 200;
        assert_eq!(decode_chunk(&past), Err(FrameError::Runs));
        // A stage or a fruit level past four bits.
        let mut grown = reference_chunk();
        grown.trees[0].stage = STAGE_MOST + 1;
        assert_eq!(encode_chunk(&grown), Err(FrameError::Growth));
        let mut laden = reference_chunk();
        laden.plants[0].fruit = 16;
        assert_eq!(encode_chunk(&laden), Err(FrameError::Growth));
        // More than 255 kinds in a chunk: past what a palette holds.
        let mut many = reference_chunk();
        many.plants = (0..256_u16)
            .map(|kind| Standing {
                dx: kind,
                dy: 0,
                kind,
                stage: STAGE_GROWN,
                fruit: FRUIT_NONE,
            })
            .collect();
        assert_eq!(encode_chunk(&many), Err(FrameError::TooMany));
        many.plants.pop();
        assert_eq!(
            decode_chunk(&encode_chunk(&many).unwrap()).unwrap(),
            many,
            "255 kinds fit"
        );
    }

    /// The far view the client's tests decode
    /// (`client/tests/fixtures/far_v33.bin`), written again as the golden
    /// chunk is (`SOUL_WRITE_GOLDEN=1`).
    #[test]
    fn the_golden_far_view_is_the_clients() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../client/tests/fixtures/far_v33.bin");
        let mut cells = b"..gggg".to_vec();
        cells.extend(std::iter::repeat_n(b'f', 130));
        cells.extend(b"wobr");
        let far = FarView {
            cell: 8,
            x: -3,
            y: 40,
            width: 20,
            height: 7,
            cells,
        };
        let bytes = encode_far_view(&far).unwrap();
        if std::env::var_os("SOUL_WRITE_GOLDEN").is_some() {
            std::fs::write(&path, &bytes).unwrap();
        }
        let golden = std::fs::read(&path).expect("the golden far view, written");
        assert_eq!(
            golden, bytes,
            "the layout changed: write the golden far view again"
        );
        assert_eq!(decode_far_view(&golden).unwrap(), far);
    }

    /// The golden bytes the client's tests decode
    /// (`client/tests/fixtures/chunk_v33.bin`): a change of the layout on
    /// this side breaks this test until the file is written again
    /// (`SOUL_WRITE_GOLDEN=1`), and then the client's test until the
    /// client reads the new layout.
    #[test]
    fn the_golden_chunk_is_the_clients() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../client/tests/fixtures/chunk_v33.bin");
        let bytes = encode_chunk(&reference_chunk()).unwrap();
        if std::env::var_os("SOUL_WRITE_GOLDEN").is_some() {
            std::fs::write(&path, &bytes).unwrap();
        }
        let golden = std::fs::read(&path).expect("the golden chunk, written");
        assert_eq!(
            golden, bytes,
            "the layout changed: write the golden chunk again"
        );
        assert_eq!(decode_chunk(&golden).unwrap(), reference_chunk());
        // The items as the client rebuilds them, ids and tiles: the same
        // numbers its test checks.
        let items: Vec<(u64, i32, i32)> = reference_chunk()
            .items(&[])
            .iter()
            .map(|i| (i.id, i.x, i.y))
            .collect();
        assert_eq!(
            items,
            [
                (281_474_976_710_698, 15, -7),
                (4_503_668_346_716_227, 13, -8),
                (4_503_668_346_717_120, 15, -5),
            ]
        );
    }
}
