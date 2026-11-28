//! The maps' colours, one copy for every example that draws the planet
//! (the page's legends in `tools/carte.html` repeat them).

#![allow(dead_code, reason = "each example draws with some of the colours only")]

use planet::history;
use planet::{Edge, Kind};

use super::png::Rgb;

pub fn mix(a: Rgb, b: Rgb, t: i64) -> Rgb {
    let f = |x: u8, y: u8| {
        (i64::from(x) + (i64::from(y) - i64::from(x)) * t / 1000).clamp(0, 255) as u8
    };
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

/// A colour for a height, m: sea blues, then greens, ochres, greys, snow.
pub fn hypsometric(e: i64) -> Rgb {
    // One scale for every map (28 November 2026): from the trenches'
    // night blue to the shelves' pale blue, then from the low plains'
    // deep green through the hills' ochre and the ranges' brown to the
    // summits' white. The page's legend (`tools/carte.html`, `ECHELLE`)
    // repeats it.
    const SEA: [(i64, Rgb); 7] = [
        (-8000, [6, 12, 40]),
        (-6000, [12, 26, 70]),
        (-4500, [22, 48, 104]),
        (-3000, [34, 74, 138]),
        (-1500, [56, 108, 170]),
        (-200, [96, 152, 200]),
        (0, [150, 196, 224]),
    ];
    const LAND: [(i64, Rgb); 9] = [
        (0, [70, 120, 70]),
        (200, [110, 155, 85]),
        (500, [165, 180, 110]),
        (1000, [200, 180, 115]),
        (1500, [185, 145, 90]),
        (2000, [160, 110, 75]),
        (3000, [140, 105, 95]),
        (4000, [175, 165, 165]),
        (5500, [248, 248, 248]),
    ];
    let table: &[(i64, Rgb)] = if e <= 0 { &SEA } else { &LAND };
    if e <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        if e <= w[1].0 {
            let t = (e - w[0].0) * 1000 / (w[1].0 - w[0].0).max(1);
            return mix(w[0].1, w[1].1, t);
        }
    }
    table[table.len() - 1].1
}

/// The colour of a plate boundary between two cells, both sides read:
/// collision, island arc, trench, ridge or rift, transform.
pub fn boundary_colour(a: Option<Edge>, b: Option<Edge>) -> Rgb {
    let kinds: Vec<Kind> = [a, b].into_iter().flatten().map(|e| e.kind).collect();
    let any = |f: &dyn Fn(Kind) -> bool| kinds.iter().any(|&k| f(k));
    if any(&|k| k == Kind::Collision) {
        [200, 60, 230]
    } else if any(&|k| k == Kind::IslandArc) {
        [255, 150, 30]
    } else if any(&|k| matches!(k, Kind::Trench | Kind::Arc)) {
        [235, 35, 35]
    } else if any(&|k| matches!(k, Kind::Ridge | Kind::Rift)) {
        [255, 230, 70]
    } else {
        [60, 230, 120]
    }
}

/// A colour per plate.
pub const PLATE_COLOURS: [[u8; 3]; 16] = [
    [230, 120, 120],
    [120, 180, 230],
    [140, 210, 130],
    [230, 200, 110],
    [190, 140, 220],
    [110, 210, 200],
    [240, 160, 90],
    [160, 160, 230],
    [210, 120, 180],
    [170, 220, 90],
    [100, 160, 160],
    [220, 170, 170],
    [150, 200, 240],
    [200, 200, 140],
    [130, 130, 190],
    [240, 140, 140],
];

/// A piece's colour: the supercontinent's plates from a wheel, terranes
/// brown, island arcs olive.
pub fn piece_colour(p: u8) -> [u8; 3] {
    if p >= history::ARC_BASE {
        [150, 150, 80]
    } else if p >= history::TERRANE_BASE {
        [150, 115, 85]
    } else {
        PLATE_COLOURS[p as usize % 16]
    }
}

/// An ocean floor's age colour: red at the ridge, then orange, yellow,
/// green, blue, violet past 200 My (the usual map's scale).
pub fn floor_colour(age: i64) -> [u8; 3] {
    const STOPS: [(i64, [u8; 3]); 6] = [
        (0, [200, 30, 40]),
        (20, [245, 140, 40]),
        (50, [245, 225, 80]),
        (90, [110, 200, 110]),
        (140, [70, 140, 220]),
        (200, [120, 70, 170]),
    ];
    for w in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if age <= b {
            return mix(ca, cb, (age - a).max(0) * 1000 / (b - a));
        }
    }
    STOPS[5].1
}

/// A sediment's colour by its thickness, m: pale under 100 m, ochre at
/// 1 km, brown at 5 km, dark past 12.
pub fn silt_colour(m: i64) -> [u8; 3] {
    const STOPS: [(i64, [u8; 3]); 5] = [
        (0, [250, 240, 200]),
        (100, [240, 215, 140]),
        (1_000, [215, 160, 70]),
        (5_000, [150, 90, 40]),
        (12_000, [70, 35, 20]),
    ];
    for w in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if m <= b {
            return mix(ca, cb, (m - a).max(0) * 1000 / (b - a));
        }
    }
    STOPS[4].1
}

/// A last mountain building's colour: today red, 100 My orange, 200
/// yellow, older sutures (300–700 My) violet.
pub fn orogeny_colour(ago: i64) -> [u8; 3] {
    match ago {
        0..=100 => mix([235, 30, 30], [250, 150, 40], ago * 10),
        101..=250 => mix([250, 150, 40], [245, 230, 90], (ago - 100) * 1000 / 150),
        _ => mix(
            [200, 140, 230],
            [110, 60, 160],
            ((ago - 250) * 1000 / 450).min(1000),
        ),
    }
}
