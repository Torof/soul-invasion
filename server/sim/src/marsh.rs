//! The marsh as the world knows it: where moss lies and where open water
//! lies on waterlogged ground (`content/marsh.ron`, D27; D71, amended 26
//! December 2026).
//!
//! The client draws waterlogged ground with six tiles of moss and shallow
//! water, one a square of 16 m of the map, chosen by a hash of the square
//! taken in a sheared space (`client/world/ground.gdshader`, `marsh_at`;
//! `ChunkView.marsh_tile_at`). The world makes the same choice here, in
//! whole numbers, and reads of the tile's mask whether a point is on open
//! water or on an island of moss, and how deep in the island. Nothing of
//! it goes on the wire and nothing is stored: both sides work it out.
//!
//! **The tiles' order and the shear are law of the world**: changed here,
//! in `content/marsh.ron` and in the client together, or not at all. The
//! squares of `content/references/marsh-squares.txt` pin both sides to
//! the same choice (a test here, one in `client/tests`).
//!
//! Read by no rule yet.

use serde::{Deserialize, Serialize};

use crate::map::FinePos;

/// Metres of ground a tile covers either way (`ChunkView.MARSH_TILE_M`).
pub const TILE_M: i32 = 16;
/// Cells a tile's mask holds either way, each 25 cm.
pub const CELLS: usize = 64;
/// A cell's side, in millimetres.
pub const CELL_MM: i64 = 250;
const _: () = assert!(CELL_MM * 64 == TILE_M as i64 * 1000 && CELLS == 64);
/// The shear the tiles are laid with, as a fraction: each column of the
/// map lies `SHEAR.0 / SHEAR.1` of a tile further south in the tiles'
/// space (`ChunkView.MARSH_SHEAR`, the shader's `marsh_shear`: 0.5).
pub const SHEAR: (i64, i64) = (1, 2);
/// The deepest a mask tells a cell in its island, in cells.
pub const DEEPEST: u8 = 15;

/// One tile as `content/marsh.ron` writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Written {
    /// The tile's image, without its extension.
    image: String,
    /// [`CELLS`] rows of [`CELLS`] hex digits, north to south.
    rows: Vec<String>,
}

/// `content/marsh.ron` as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct File {
    tiles: Vec<Written>,
}

/// One tile's mask: each cell's depth in its island of moss, 0 on open
/// water, row by row from the north.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tile {
    image: String,
    depths: Vec<u8>,
}

/// The marsh's tiles, in the order the hash chooses among.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marsh {
    tiles: Vec<Tile>,
}

/// What is wrong with a `marsh.ron`.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MarshError {
    /// Not RON of the expected shape.
    #[error("marsh.ron: {0}")]
    Ron(String),
    /// A tile's mask is wrong.
    #[error("marsh.ron, tile {tile}: {what}")]
    Tile {
        /// The tile's place in the list, from 0.
        tile: usize,
        /// What is wrong.
        what: &'static str,
    },
    /// No tile at all.
    #[error("marsh.ron holds no tile")]
    Empty,
}

impl Marsh {
    /// Reads a `marsh.ron`.
    ///
    /// # Errors
    ///
    /// Text that is not the file's shape, no tile, or a tile whose mask is
    /// not [`CELLS`] rows of [`CELLS`] hex digits.
    pub fn parse(text: &str) -> Result<Self, MarshError> {
        let file: File = ron::from_str(text).map_err(|e| MarshError::Ron(e.to_string()))?;
        if file.tiles.is_empty() {
            return Err(MarshError::Empty);
        }
        let mut tiles = Vec::with_capacity(file.tiles.len());
        for (tile, written) in file.tiles.into_iter().enumerate() {
            let wrong = |what| MarshError::Tile { tile, what };
            if written.image.is_empty() {
                return Err(wrong("image is empty"));
            }
            if written.rows.len() != CELLS {
                return Err(wrong("rows must be 64"));
            }
            let mut depths = Vec::with_capacity(CELLS * CELLS);
            for row in &written.rows {
                if row.len() != CELLS {
                    return Err(wrong("a row must be 64 hex digits"));
                }
                for digit in row.bytes() {
                    let depth = match digit {
                        b'0'..=b'9' => digit - b'0',
                        b'a'..=b'f' => digit - b'a' + 10,
                        _ => return Err(wrong("a cell must be a hex digit, 0 to f")),
                    };
                    depths.push(depth);
                }
            }
            tiles.push(Tile {
                image: written.image,
                depths,
            });
        }
        Ok(Self { tiles })
    }

    /// How many tiles there are.
    #[must_use]
    pub fn tiles(&self) -> usize {
        self.tiles.len()
    }

    /// The tiles' images, in order, without their extension.
    pub fn images(&self) -> impl Iterator<Item = &str> {
        self.tiles.iter().map(|t| t.image.as_str())
    }

    /// How deep in its island of moss `at` lies, in cells of 25 cm from
    /// the island's edge (1 at the edge, [`DEEPEST`] for as much and
    /// more); 0 on open water. What the tile laid there shows, whether or
    /// not the ground there is waterlogged: the caller asks the map.
    #[must_use]
    pub fn depth(&self, at: FinePos) -> u8 {
        let (u, v) = sheared(at);
        let side = i64::from(TILE_M) * 1000;
        let tile = &self.tiles[tile_of(square(at), self.tiles.len())];
        let cell = |mm: i64| usize::try_from(mm.rem_euclid(side) / CELL_MM).expect("in the tile");
        tile.depths[cell(v) * CELLS + cell(u)]
    }

    /// Whether `at` lies on the open water of the tile laid there.
    #[must_use]
    pub fn open_water(&self, at: FinePos) -> bool {
        self.depth(at) == 0
    }
}

/// `at` in the tiles' sheared space, in millimetres: east as on the map,
/// south pushed by the shear.
fn sheared(at: FinePos) -> (i64, i64) {
    let (x, y) = (i64::from(at.x), i64::from(at.y));
    (x, y + (x * SHEAR.0).div_euclid(SHEAR.1))
}

/// The square of the tiles' space `at` is in (the shader's `cell`).
#[must_use]
pub fn square(at: FinePos) -> (i32, i32) {
    let (u, v) = sheared(at);
    let side = i64::from(TILE_M) * 1000;
    let whole = |mm: i64| i32::try_from(mm.div_euclid(side)).expect("a map's square");
    (whole(u), whole(v))
}

/// Which of `tiles` tiles lies on `square`: the client's choice, bit for
/// bit (the shader's `slope_turf_hash(uint(x) ^ slope_turf_hash(uint(y)))
/// % tiles`).
///
/// # Panics
///
/// With no tile.
#[must_use]
#[allow(
    clippy::cast_sign_loss,
    reason = "the square's coordinates as the 32 bits they are, as the GPU reads them"
)]
pub fn tile_of(square: (i32, i32), tiles: usize) -> usize {
    let h = lowbias32(square.0 as u32 ^ lowbias32(square.1 as u32));
    h as usize % tiles
}

/// Wellons' lowbias32, the ground shader's `slope_turf_hash`.
const fn lowbias32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marsh() -> Marsh {
        Marsh::parse(include_str!("../../../content/marsh.ron")).expect("content/marsh.ron")
    }

    /// The marsh known by the world, its laws together: the content's
    /// file reads as six tiles of moss and water; the world lays on each
    /// square the tile the client lays (the squares both sides' tests
    /// read); and a point reads its cell of that tile, in the sheared
    /// space.
    #[test]
    fn the_world_reads_the_tile_the_client_lays() {
        let marsh = marsh();
        assert_eq!(marsh.tiles(), 6);
        let images: Vec<&str> = marsh.images().collect();
        assert_eq!(images[0], "ground_marsh_01_summer");
        assert_eq!(images[5], "ground_marsh_06_summer");
        // Each tile holds both moss and open water.
        for tile in &marsh.tiles {
            let moss = tile.depths.iter().filter(|d| **d > 0).count();
            assert!(moss > CELLS * CELLS / 10 && moss < CELLS * CELLS * 9 / 10);
        }
        // The squares pinned for both sides: `x y tile`, a map tile and
        // the tile laid on it among six.
        let pinned = include_str!("../../../content/references/marsh-squares.txt");
        let mut seen = 0;
        for line in pinned
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let n: Vec<i32> = line
                .split_whitespace()
                .map(|w| w.parse().expect("a number"))
                .collect();
            let at = FinePos::new(n[0] * 1000, n[1] * 1000);
            assert_eq!(
                tile_of(square(at), 6),
                usize::try_from(n[2]).expect("a tile"),
                "{line}"
            );
            seen += 1;
        }
        assert!(seen >= 12);
        // A point reads its cell: at the map's origin the square is
        // (0, 0) and the cell the tile's first; 25 cm east, the next one
        // of the row; a column of the map further east lies half a tile's
        // metre further south in the tile.
        let tile = &marsh.tiles[tile_of((0, 0), 6)];
        assert_eq!(marsh.depth(FinePos::new(0, 0)), tile.depths[0]);
        assert_eq!(marsh.depth(FinePos::new(250, 0)), tile.depths[1]);
        assert_eq!(marsh.depth(FinePos::new(0, 250)), tile.depths[CELLS]);
        assert_eq!(
            marsh.depth(FinePos::new(1000, 0)),
            tile.depths[2 * CELLS + 4]
        );
        assert_eq!(marsh.open_water(FinePos::new(0, 0)), tile.depths[0] == 0);
    }

    /// The edges the runs cannot show: west and north of the origin a
    /// square is floored, not truncated; and a file that is not six-by-
    /// sixty-four is refused with its tile.
    #[test]
    fn squares_floor_and_a_wrong_file_is_refused() {
        assert_eq!(square(FinePos::new(-1, -1)), (-1, -1));
        assert_eq!(square(FinePos::new(-16_000, 8_000)), (-1, 0));
        assert_eq!(square(FinePos::new(15_999, 7_999)), (0, 0));
        assert_eq!(square(FinePos::new(15_999, 8_001)), (0, 1));
        assert_eq!(Marsh::parse("(tiles: [])"), Err(MarshError::Empty));
        assert_eq!(
            Marsh::parse(r#"(tiles: [(image: "a", rows: ["0"])])"#),
            Err(MarshError::Tile {
                tile: 0,
                what: "rows must be 64"
            })
        );
    }
}
