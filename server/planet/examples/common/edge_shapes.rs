//! The shape of the plates' edges (study of 29 November 2026): how
//! ragged the lines between the plates are, measured on the line the
//! page draws (the detail stage's `plate_at` on the page's own raster,
//! the page's own colours) and on the model's grid, and the same
//! measures on the Earth's plate boundaries (Bird 2003, PB2002) read
//! from a file, so the two are compared with one ruler.
//!
//!     bilan --shapes out.json --seeds 44,31 [--shape-width 8192]
//!           [--place 44:-3.5:130:1500 --place-out place.json]
//!           [--earth PB2002_steps.dat.txt]
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::items_after_statements
)]

use planet::history::{self, MAXP};
use planet::{CELLS, Detail, Edge, Kind, ONE, Planet, V3};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

type P = [f64; 3];
const R_KM: f64 = 6371.0;
/// The lines' classes, the page's: collision, island arc (orange),
/// trench (red), ridge or rift, transform.
pub const CLASSES: [&str; 5] = [
    "collision",
    "arc-orange",
    "fosse-rouge",
    "dorsale",
    "faille",
];
/// Where a piece of line lies: open sea, near islands, near a continent.
pub const CONTEXTS: [&str; 3] = ["large", "iles", "continent"];
/// Land within this of the line, km, is near it.
const NEAR_KM: f64 = 150.0;
/// A land of less than this, km2, is an island.
const ISLAND_KM2: f64 = 1_000_000.0;
/// No line is traced beyond this latitude, degrees (the raster's pixels
/// are too narrow there).
const LAT_MOST: f64 = 72.0;

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    let n = dot(a, a).sqrt().max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}
fn km(a: P, b: P) -> f64 {
    let d = sub(a, b);
    2.0 * R_KM * (dot(d, d).sqrt() / 2.0).min(1.0).asin()
}
fn lerp(a: P, b: P, t: f64) -> P {
    unit([
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ])
}
fn of_lon_lat(lon: f64, lat: f64) -> P {
    let (lo, la) = (lon.to_radians(), lat.to_radians());
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}
fn lon_lat(p: P) -> (f64, f64) {
    (
        p[1].atan2(p[0]).to_degrees(),
        p[2].clamp(-1.0, 1.0).asin().to_degrees(),
    )
}
fn fixed(p: P) -> V3 {
    let o = ONE as f64;
    [(p[0] * o) as i64, (p[1] * o) as i64, (p[2] * o) as i64]
}

/// A line between two plates, from a junction (or the map's limit) to
/// the next: its points and each segment's class.
pub struct Chain {
    pub pair: (u16, u16),
    pub pts: Vec<P>,
    pub class: Vec<u8>,
    /// Each segment's context (see [`CONTEXTS`]).
    pub context: Vec<u8>,
    /// Each segment's motion, mm a year: closing (negative: opening)
    /// and sliding. `None`: read from the plates' turns over 100 km.
    pub motion: Option<Vec<(f64, f64)>>,
}

/// The page's raster of a planet.
pub struct Raster {
    pub w: usize,
    pub h: usize,
    /// The plate the page draws at each pixel (the detail stage's line).
    pub drawn: Vec<u8>,
    /// The plate of the model's own cell there.
    pub model: Vec<u8>,
    pub land: Vec<bool>,
    pub cell: Vec<u32>,
    /// Each pixel's land: 0 none, 1 an island, 2 a continent.
    pub size: Vec<u8>,
}

impl Raster {
    fn at(&self, x: usize, y: usize) -> P {
        let lat = 90.0 - (2 * y + 1) as f64 * 90.0 / self.h as f64;
        let lon = -180.0 + (2 * x + 1) as f64 * 180.0 / self.w as f64;
        of_lon_lat(lon, lat)
    }
    /// The point of half-pixel coordinates.
    fn half(&self, hx: u32, hy: u32) -> P {
        of_lon_lat(
            -180.0 + f64::from(hx) * 180.0 / self.w as f64,
            90.0 - f64::from(hy) * 90.0 / self.h as f64,
        )
    }
    fn pixel(&self, p: P) -> usize {
        let (lon, lat) = lon_lat(p);
        let x = (((lon + 180.0) / 360.0 * self.w as f64) as usize).min(self.w - 1);
        let y = (((90.0 - lat) / 180.0 * self.h as f64) as usize).min(self.h - 1);
        y * self.w + x
    }

    pub fn new(world: &Planet, detail: Option<&Detail>, w: usize, threads: usize) -> Self {
        let h = w / 2;
        let mut r = Self {
            w,
            h,
            drawn: Vec::with_capacity(w * h),
            model: Vec::with_capacity(w * h),
            land: Vec::with_capacity(w * h),
            cell: Vec::with_capacity(w * h),
            size: vec![0; w * h],
        };
        let rows: Vec<usize> = (0..h).collect();
        let done = crate::par::par_map(&rows, threads, |&y| {
            (0..w)
                .map(|x| {
                    let p = fixed(r.at(x, y));
                    let c = world.sphere.cell_of(p);
                    match detail {
                        Some(d) => {
                            let g = d.at(p);
                            (g.plate, world.plate[c], g.land, c as u32)
                        }
                        None => (world.plate[c], world.plate[c], world.dry(c), c as u32),
                    }
                })
                .collect::<Vec<_>>()
        });
        for row in done {
            for (d, m, l, c) in row {
                r.drawn.push(d);
                r.model.push(m);
                r.land.push(l);
                r.cell.push(c);
            }
        }
        // The lands: islands and continents.
        let mut seen = vec![false; w * h];
        for i0 in 0..w * h {
            if !r.land[i0] || seen[i0] {
                continue;
            }
            seen[i0] = true;
            let (mut todo, mut all, mut area) = (vec![i0], Vec::new(), 0.0);
            while let Some(i) = todo.pop() {
                all.push(i);
                let (x, y) = (i % w, i / w);
                let lat = (90.0 - (2 * y + 1) as f64 * 90.0 / h as f64).to_radians();
                let side = std::f64::consts::PI * R_KM / h as f64;
                area += side * side * lat.cos();
                let mut go = |j: usize| {
                    if r.land[j] && !seen[j] {
                        seen[j] = true;
                        todo.push(j);
                    }
                };
                go(y * w + (x + 1) % w);
                go(y * w + (x + w - 1) % w);
                if y > 0 {
                    go(i - w);
                }
                if y + 1 < h {
                    go(i + w);
                }
            }
            let size = if area < ISLAND_KM2 { 1 } else { 2 };
            for i in all {
                r.size[i] = size;
            }
        }
        r
    }

    /// The context of a point: the largest land within [`NEAR_KM`].
    fn context(&self, p: P) -> u8 {
        let (lon, lat) = lon_lat(p);
        let px = std::f64::consts::PI * R_KM / self.h as f64;
        let dy = (NEAR_KM / px).ceil() as i64;
        let dx = (NEAR_KM / px / lat.to_radians().cos().max(0.05)).ceil() as i64;
        let x0 = ((lon + 180.0) / 360.0 * self.w as f64) as i64;
        let y0 = ((90.0 - lat) / 180.0 * self.h as f64) as i64;
        let mut best = 0;
        let stride = (dy / 8).max(1) as usize;
        for y in (y0 - dy..=y0 + dy).step_by(stride) {
            if y < 0 || y >= self.h as i64 {
                continue;
            }
            for x in (x0 - dx..=x0 + dx).step_by(stride) {
                let xx = x.rem_euclid(self.w as i64) as usize;
                let s = self.size[y as usize * self.w + xx];
                if s > best && km(self.at(xx, y as usize), p) <= NEAR_KM {
                    best = s;
                    if best == 2 {
                        return 2;
                    }
                }
            }
        }
        best
    }

    /// The lines between the pixels whose plates differ, as the page
    /// draws them (`atlas::lines`), joined into chains.
    pub fn trace(&self, plate: &[u8], class: &(dyn Fn(usize, usize) -> u8 + Sync)) -> Vec<Chain> {
        let (w, h) = (self.w, self.h);
        let j_from = ((90.0 - LAT_MOST) / 180.0 * h as f64) as usize;
        let j_to = h - 1 - j_from;
        type Node = (u32, u32);
        let mut segs: Vec<(Node, Node, u8, (u16, u16))> = Vec::new();
        let wrap = |x: usize| (x % (2 * w)) as u32;
        for j in j_from..j_to {
            for i in 0..w {
                let (p00, p10) = (j * w + i, j * w + (i + 1) % w);
                let (p01, p11) = (p00 + w, p10 + w);
                let (x, y) = (2 * i + 2, (2 * j + 2) as u32);
                let sides = [
                    (p00, p10, (wrap(x), y - 1)),
                    (p01, p11, (wrap(x), y + 1)),
                    (p00, p01, (wrap(x - 1), y)),
                    (p10, p11, (wrap(x + 1), y)),
                ];
                let found: Vec<(u8, Node, (u16, u16))> = sides
                    .iter()
                    .filter(|s| plate[s.0] != plate[s.1])
                    .map(|s| {
                        let (a, b) = (u16::from(plate[s.0]), u16::from(plate[s.1]));
                        (class(s.0, s.1), s.2, (a.min(b), a.max(b)))
                    })
                    .collect();
                if found.len() == 2 {
                    // (The page gives the segment the larger class.)
                    let c = found[0].0.max(found[1].0);
                    segs.push((found[0].1, found[1].1, c, found[0].2));
                } else {
                    for f in &found {
                        segs.push((f.1, (wrap(x), y), f.0, f.2));
                    }
                }
            }
        }
        let mut at: HashMap<Node, Vec<u32>> = HashMap::new();
        for (k, s) in segs.iter().enumerate() {
            at.entry(s.0).or_default().push(k as u32);
            at.entry(s.1).or_default().push(k as u32);
        }
        let through = |n: &Node| {
            let v = &at[n];
            v.len() == 2 && segs[v[0] as usize].3 == segs[v[1] as usize].3
        };
        let mut used = vec![false; segs.len()];
        let mut chains = Vec::new();
        let walk = |start: Node, first: u32, used: &mut Vec<bool>| {
            let mut nodes = vec![start];
            let mut classes = Vec::new();
            let (mut node, mut k) = (start, first);
            loop {
                used[k as usize] = true;
                let s = &segs[k as usize];
                node = if s.0 == node { s.1 } else { s.0 };
                nodes.push(node);
                classes.push(s.2);
                if !through(&node) || node == start {
                    break;
                }
                let v = &at[&node];
                k = if v[0] == k { v[1] } else { v[0] };
                if used[k as usize] {
                    break;
                }
            }
            let pts: Vec<P> = nodes.iter().map(|n| self.half(n.0, n.1)).collect();
            Chain {
                pair: segs[first as usize].3,
                context: Vec::new(),
                pts,
                class: classes,
                motion: None,
            }
        };
        let mut starts: Vec<Node> = at.keys().filter(|n| !through(n)).copied().collect();
        starts.sort_unstable();
        for n in starts {
            for &k in &at[&n] {
                if !used[k as usize] {
                    chains.push(walk(n, k, &mut used));
                }
            }
        }
        for k in 0..segs.len() {
            if !used[k] {
                chains.push(walk(segs[k].0, k as u32, &mut used));
            }
        }
        for c in &mut chains {
            c.context = (0..c.class.len())
                .map(|i| self.context(lerp(c.pts[i], c.pts[i + 1], 0.5)))
                .collect();
        }
        chains
    }
}

/// A chain walked with a ruler of `r` km (the dividers' method): the
/// points, and for each step the segment it started in.
fn walked(c: &Chain, r: f64) -> (Vec<P>, Vec<usize>) {
    let mut out = vec![c.pts[0]];
    let mut from = Vec::new();
    let mut cur = c.pts[0];
    // `cur` lies at `t0` of segment `i`, or before it (then 0).
    let (mut i, mut t0, mut start) = (0, 0.0, 0);
    while i + 1 < c.pts.len() {
        let (a, b) = (c.pts[i], c.pts[i + 1]);
        if km(cur, b) < r {
            i += 1;
            t0 = 0.0;
            continue;
        }
        let (mut lo, mut hi) = (t0, 1.0);
        for _ in 0..30 {
            let mid = f64::midpoint(lo, hi);
            if km(cur, lerp(a, b, mid)) < r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        cur = lerp(a, b, hi);
        t0 = hi;
        out.push(cur);
        from.push(start);
        start = i;
    }
    (out, from)
}

fn quantiles(v: &mut [f64]) -> Value {
    if v.is_empty() {
        return json!(null);
    }
    v.sort_by(f64::total_cmp);
    let q = |s: f64| v[((v.len() - 1) as f64 * s) as usize];
    let r = |x: f64| (x * 1000.0).round() / 1000.0;
    json!({"n": v.len(), "mediane": r(q(0.5)), "quart-haut": r(q(0.75)), "dixieme-haut": r(q(0.9)),
           "moyenne": r(v.iter().sum::<f64>() / v.len() as f64)})
}

/// Subduction's two colours are one kind for a shape.
fn family(class: u8) -> usize {
    match class {
        0 => 0,
        1 | 2 => 1,
        3 => 2,
        _ => 3,
    }
}
const FAMILIES: [&str; 4] = ["collision", "subduction", "dorsale", "faille"];

/// The measures of a set of chains. `omega`: each plate's turn, mm a
/// year at 90 degrees from its pole; `side`: the plate at a point.
pub fn measure(
    chains: &[Chain],
    omega: &dyn Fn(u16) -> P,
    side: &dyn Fn(P) -> Option<u16>,
    fine_ruler: f64,
) -> Value {
    let round = |x: f64| (x * 1000.0).round() / 1000.0;
    let mut out = Map::new();
    // 1. The length by ruler (Richardson): what scale the wiggles are at.
    let raw: f64 = chains
        .iter()
        .map(|c| c.pts.windows(2).map(|s| km(s[0], s[1])).sum::<f64>())
        .sum();
    let mut by_ruler = Map::new();
    by_ruler.insert("trait brut".into(), json!(raw.round()));
    for r in [10.0, 25.0, 50.0, 100.0, 200.0, 400.0, 800.0] {
        let mut len = 0.0;
        for c in chains {
            let (pts, _) = walked(c, r);
            len += (pts.len() - 1) as f64 * r
                + km(
                    *pts.last().expect("a point"),
                    *c.pts.last().expect("a point"),
                );
        }
        by_ruler.insert(format!("regle {r} km"), json!(len.round()));
    }
    out.insert(
        "longueur des bords selon la regle, km".into(),
        Value::Object(by_ruler),
    );
    // 2. Sinuosity: path over chord, for stretches of 500 and 2,000 km.
    let mut sin = Map::new();
    for (span, ruler) in [
        (500.0, fine_ruler),
        (500.0, 100.0),
        (2000.0, fine_ruler),
        (2000.0, 100.0),
    ] {
        let n = (span / ruler) as usize;
        let mut all: Vec<f64> = Vec::new();
        let mut by: Vec<Vec<f64>> = vec![Vec::new(); 4 * 3 + 4 + 3];
        let (mut covered, mut total) = (0.0, 0.0);
        for c in chains {
            let (pts, from) = walked(c, ruler);
            total += (pts.len() - 1) as f64 * ruler;
            if pts.len() <= n {
                continue;
            }
            covered += (pts.len() - 1) as f64 * ruler;
            let mut i = 0;
            while i + n < pts.len() {
                let s = span / km(pts[i], pts[i + n]).max(1.0);
                let mut fam = [0_usize; 4];
                let mut ctx = 0_u8;
                for &f in &from[i..i + n] {
                    fam[family(c.class[f])] += 1;
                    ctx = ctx.max(if c.context[f] == 1 { 3 } else { c.context[f] });
                }
                // (Islands first: a stretch that passes islands is "iles".)
                let ctx = match ctx {
                    3 => 1,
                    2 => 2,
                    _ => 0,
                };
                all.push(s);
                by[12 + 4 + ctx].push(s);
                if let Some(f) = (0..4).find(|&f| fam[f] * 10 >= n * 8) {
                    by[f * 3 + ctx].push(s);
                    by[12 + f].push(s);
                }
                i += (n / 4).max(1);
            }
        }
        let mut m = Map::new();
        m.insert(
            "part des bords dans une chaine assez longue, pour mille".into(),
            json!((covered * 1000.0 / total.max(1.0)).round()),
        );
        m.insert("tous".into(), quantiles(&mut all));
        for f in 0..4 {
            m.insert(FAMILIES[f].into(), quantiles(&mut by[12 + f]));
            for x in 0..3 {
                m.insert(
                    format!("{} / {}", FAMILIES[f], CONTEXTS[x]),
                    quantiles(&mut by[f * 3 + x]),
                );
            }
        }
        for x in 0..3 {
            m.insert(
                format!("tous / {}", CONTEXTS[x]),
                quantiles(&mut by[16 + x]),
            );
        }
        sin.insert(
            format!("troncon {span} km, regle {ruler} km"),
            Value::Object(m),
        );
    }
    out.insert("sinuosite (chemin sur corde)".into(), Value::Object(sin));
    // 3. The changes of kind along the drawn line.
    let mut len_class = [[0.0_f64; 3]; 5];
    let mut changes = [[0_u32; 5]; 5];
    let mut changes_ctx = [0_u32; 3];
    let mut merged_changes = [[0_u32; 5]; 5];
    let mut runs: Vec<Vec<f64>> = vec![Vec::new(); 5];
    for c in chains {
        let mut list: Vec<(u8, f64, u8)> = Vec::new();
        for i in 0..c.class.len() {
            let l = km(c.pts[i], c.pts[i + 1]);
            len_class[c.class[i] as usize][c.context[i] as usize] += l;
            match list.last_mut() {
                Some(last) if last.0 == c.class[i] => last.1 += l,
                _ => {
                    if let Some(last) = list.last() {
                        let (a, b) = (last.0.min(c.class[i]), last.0.max(c.class[i]));
                        changes[a as usize][b as usize] += 1;
                        changes_ctx[c.context[i] as usize] += 1;
                    }
                    list.push((c.class[i], l, c.context[i]));
                }
            }
        }
        for r in &list {
            runs[r.0 as usize].push(r.1);
        }
        // The same with the bits under 30 km given to their neighbour.
        let mut kept: Vec<u8> = Vec::new();
        for r in &list {
            if r.1 >= 30.0 && kept.last() != Some(&r.0) {
                kept.push(r.0);
            }
        }
        for p in kept.windows(2) {
            merged_changes[p[0].min(p[1]) as usize][p[0].max(p[1]) as usize] += 1;
        }
    }
    let total: f64 = len_class.iter().flatten().sum();
    let per = |n: u32, l: f64| round(f64::from(n) * 1000.0 / l.max(1.0));
    let mut ch = Map::new();
    let all: u32 = changes.iter().flatten().sum();
    let all_merged: u32 = merged_changes.iter().flatten().sum();
    ch.insert("longueur, km".into(), json!(total.round()));
    ch.insert("changements par 1000 km".into(), json!(per(all, total)));
    ch.insert(
        "changements par 1000 km, bouts de moins de 30 km ignores".into(),
        json!(per(all_merged, total)),
    );
    for a in 0..5 {
        for b in a + 1..5 {
            if changes[a][b] > 0 {
                ch.insert(
                    format!(
                        "{} <-> {} par 1000 km (et sans les bouts < 30 km)",
                        CLASSES[a], CLASSES[b]
                    ),
                    json!([per(changes[a][b], total), per(merged_changes[a][b], total)]),
                );
            }
        }
    }
    for x in 0..3 {
        let l: f64 = len_class.iter().map(|v| v[x]).sum();
        ch.insert(
            format!(
                "contexte {}: km de bord; changements par 1000 km",
                CONTEXTS[x]
            ),
            json!([l.round(), per(changes_ctx[x], l)]),
        );
    }
    out.insert(
        "changements de nature sur le trait".into(),
        Value::Object(ch),
    );
    let mut lc = Map::new();
    for k in 0..5 {
        let l: f64 = len_class[k].iter().sum();
        let v = &mut runs[k];
        v.sort_by(f64::total_cmp);
        let short = v.iter().filter(|&&x| x < 100.0).count();
        let short_len: f64 = v.iter().filter(|&&x| x < 100.0).sum();
        lc.insert(
            CLASSES[k].into(),
            json!({
                "km": l.round(),
                "pour mille des bords": (l * 1000.0 / total.max(1.0)).round(),
                "km au large, pres d'iles, pres d'un continent": [len_class[k][0].round(), len_class[k][1].round(), len_class[k][2].round()],
                "troncons": v.len(),
                "troncon median, km": v.get(v.len() / 2).map(|x| x.round()),
                "troncons de moins de 100 km": short,
                "km dans ces troncons courts": short_len.round(),
            }),
        );
    }
    out.insert("par nature dessinee".into(), Value::Object(lc));
    // 4. The angle between the motion and the line, by drawn class.
    // Bins: slow (under 8 mm a year), closing head-on (under 30 degrees
    // from the line's normal), closing askew (30 to 63), sliding (63 to
    // 90, the model's own threshold: twice the closing under the
    // slide), opening askew, opening head-on.
    const BINS: [&str; 6] = [
        "lent",
        "rapproche de face",
        "rapproche de biais",
        "glisse",
        "ecarte de biais",
        "ecarte de face",
    ];
    let mut bins = [[0.0_f64; 6]; 5];
    let mut speeds: Vec<Vec<f64>> = vec![Vec::new(); 5];
    let bin = |closing: f64, slide: f64| -> usize {
        let speed = closing.hypot(slide);
        let phi = slide.abs().atan2(closing.abs()).to_degrees();
        if speed < 8.0 {
            0
        } else if phi > 63.435 {
            3
        } else if closing > 0.0 {
            if phi < 30.0 { 1 } else { 2 }
        } else if phi < 30.0 {
            5
        } else {
            4
        }
    };
    for c in chains {
        if let Some(m) = &c.motion {
            for i in 0..c.class.len() {
                bins[c.class[i] as usize][bin(m[i].0, m[i].1)] += km(c.pts[i], c.pts[i + 1]);
                speeds[c.class[i] as usize].push(m[i].0.hypot(m[i].1));
            }
            continue;
        }
        let (pts, from) = walked(c, 100.0);
        for i in 0..pts.len() - 1 {
            let m = lerp(pts[i], pts[i + 1], 0.5);
            let t = unit(sub(pts[i + 1], pts[i]));
            let n = unit(cross(t, m));
            let (a, b) = c.pair;
            // Which plate lies on the side `n` points to.
            let toward = |d: f64| side(unit([m[0] + n[0] * d, m[1] + n[1] * d, m[2] + n[2] * d]));
            let d = 25.0 / R_KM;
            let (a, b) = match (toward(d), toward(-d)) {
                (Some(p), _) if p == a => (a, b),
                (Some(p), _) if p == b => (b, a),
                (_, Some(p)) if p == a => (b, a),
                (_, Some(p)) if p == b => (a, b),
                _ => continue,
            };
            // `a` is on the side of `n`: it closes on `b` when it moves
            // against `n`.
            let v = cross(sub(omega(a), omega(b)), m);
            bins[c.class[from[i]] as usize][bin(-dot(v, n), dot(v, t))] += 100.0;
            speeds[c.class[from[i]] as usize].push(dot(v, v).sqrt());
        }
    }
    let mut ob = Map::new();
    for k in 0..5 {
        let l: f64 = bins[k].iter().sum();
        let mut m = Map::new();
        for (j, name) in BINS.iter().enumerate() {
            m.insert(
                (*name).into(),
                json!((bins[k][j] * 1000.0 / l.max(1.0)).round()),
            );
        }
        m.insert(
            "vitesse relative, mm par an".into(),
            quantiles(&mut speeds[k]),
        );
        ob.insert(CLASSES[k].into(), Value::Object(m));
    }
    out.insert(
        "mouvement reel lu sur 100 km de trait, pour mille de la longueur de chaque nature".into(),
        Value::Object(ob),
    );
    // 5. Chains and junctions.
    let mut lens: Vec<f64> = chains
        .iter()
        .map(|c| c.pts.windows(2).map(|s| km(s[0], s[1])).sum::<f64>())
        .collect();
    out.insert(
        "chaines (d'une jonction a la suivante), km".into(),
        quantiles(&mut lens),
    );
    Value::Object(out)
}

/// The page's class of the line between two pixels (`atlas`'s own
/// rule, copied: the two cells' edges against the plate across, within
/// two cells; else their plate's nearest boundary; a ridge's transform).
fn page_class(
    world: &Planet,
    r: &Raster,
    plate: &[u8],
    a: usize,
    b: usize,
    detail: Option<&Detail>,
) -> u8 {
    let sphere = &world.sphere;
    let facing = |cell: u32, me: u8, across: u8| -> Option<Edge> {
        let is = |c: usize| world.edge[c].filter(|e| world.plate[c] == me && e.other == across);
        is(cell as usize).or_else(|| {
            sphere.links[cell as usize].iter().find_map(|&(n, _)| {
                is(n as usize).or_else(|| {
                    sphere.links[n as usize]
                        .iter()
                        .find_map(|&(m, _)| is(m as usize))
                })
            })
        })
    };
    let near = |c: u32| -> Option<Edge> {
        let (_, src) = world.near[c as usize];
        (src != u32::MAX)
            .then(|| world.edge[src as usize])
            .flatten()
    };
    let (ea, eb) = (
        facing(r.cell[a], plate[a], plate[b]),
        facing(r.cell[b], plate[b], plate[a]),
    );
    let (ea, eb) = if ea.is_some() || eb.is_some() {
        (ea, eb)
    } else {
        (near(r.cell[a]), near(r.cell[b]))
    };
    let kinds: Vec<Kind> = [ea, eb].into_iter().flatten().map(|e| e.kind).collect();
    let any = |f: &dyn Fn(Kind) -> bool| kinds.iter().any(|&k| f(k));
    if any(&|k| k == Kind::Collision) {
        0
    } else if any(&|k| matches!(k, Kind::Trench | Kind::Arc)) {
        // (Class 1, the riding ocean floor drawn orange until version
        // 21, is no kind of boundary any more: a trench is one kind.)
        2
    } else if any(&|k| matches!(k, Kind::Ridge | Kind::Rift)) {
        let look = (std::f64::consts::PI * R_KM / r.h as f64 * 2.0).max(2.0) as i64;
        if detail.is_some_and(|d| d.on_transform(fixed(r.at(a % r.w, a / r.w)), look)) {
            4
        } else {
            3
        }
    } else {
        4
    }
}

/// One planet's shapes. `place`: latitude, longitude, radius (degrees,
/// km): what meets there.
pub fn planet_shapes(
    seed: u64,
    settings: &planet::Settings,
    width: usize,
    place: Option<(f64, f64, f64)>,
) -> (Value, Option<Value>) {
    let world = Planet::with(seed, settings);
    let detail = Detail::new(&world);
    let threads = crate::par::threads();
    let r = Raster::new(&world, Some(&detail), width, threads);
    let h = &world.history;
    let last = h.last();
    // Each of today's plates' turn (the history's own, not the page's).
    let mut turn = [[0.0_f64; 3]; MAXP];
    for c in 0..CELLS {
        let m = h.motion[last][h.plate[last][c] as usize];
        turn[world.plate[c] as usize] = [
            m.omega[0] as f64 / 1000.0,
            m.omega[1] as f64 / 1000.0,
            m.omega[2] as f64 / 1000.0,
        ];
    }
    // (`omega` is in micrometres a year at 90 degrees from the pole.)
    let omega = |p: u16| turn[p as usize];
    let drawn = r.trace(&r.drawn, &|a, b| {
        page_class(&world, &r, &r.drawn, a, b, Some(&detail))
    });
    let model = r.trace(&r.model, &|a, b| {
        page_class(&world, &r, &r.model, a, b, None)
    });
    let side_drawn = |p: P| Some(u16::from(r.drawn[r.pixel(p)]));
    let side_model = |p: P| Some(u16::from(r.model[r.pixel(p)]));
    let px = std::f64::consts::PI * R_KM / r.h as f64;
    let mut out = Map::new();
    out.insert("graine".into(), json!(seed));
    out.insert("pixel, km".into(), json!((px * 10.0).round() / 10.0));
    out.insert(
        "trait de la page".into(),
        measure(&drawn, &omega, &side_drawn, 25.0),
    );
    out.insert(
        "grille du modele (cases)".into(),
        measure(&model, &omega, &side_model, 25.0),
    );
    // The riding side of the subductions: with or without an arc's crust.
    let (mut island_arc, mut arc_terrane, mut arc_cont, mut arc_dry, mut ia_dry) = (0, 0, 0, 0, 0);
    for c in 0..CELLS {
        match world.edge[c].map(|e| e.kind) {
            Some(Kind::Arc) if h.class[last][c] == history::OCEAN => {
                island_arc += 1;
                ia_dry += i32::from(world.dry(c));
            }
            Some(Kind::Arc) => {
                if h.class[last][c] == history::TERRANE {
                    arc_terrane += 1;
                } else {
                    arc_cont += 1;
                }
                arc_dry += i32::from(world.dry(c));
            }
            _ => {}
        }
    }
    out.insert(
        "cases du cote qui chevauche: sur plancher nu (IslandArc avant la version 22); dont a sec; Arc sur croute d'arc ou de terrane; Arc sur continent; Arc a sec".into(),
        json!([island_arc, ia_dry, arc_terrane, arc_cont, arc_dry]),
    );
    // The trenches as the model keeps them (version 22): today's hinges
    // and what happened to them through the history.
    let today = &h.trenches_at[last];
    let line_km: u64 = today.iter().map(|p| u64::from(p.km)).sum();
    let slab_km: u64 = today
        .iter()
        .map(|p| u64::from(p.km) * u64::from(p.slab_km))
        .sum();
    let whole: u64 = today
        .iter()
        .filter(|p| i64::from(p.slab_km) >= history::SLAB_FULL_KM)
        .map(|p| u64::from(p.km))
        .sum();
    let mut ids: Vec<u32> = today.iter().map(|p| p.trench).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut log = [0_u32; 9];
    for l in &h.trench_log {
        for (k, v) in [
            l.born_closing,
            l.born_margin,
            l.ran_on,
            l.jumped,
            l.parted,
            l.lost,
            l.jammed,
            l.broke,
            l.doubled,
        ]
        .into_iter()
        .enumerate()
        {
            log[k] += v;
        }
    }
    out.insert(
        "fosses du modele aujourd'hui: lignes; points; km de ligne; longueur moyenne du morceau qui pend, km; km de ligne ou il pend en entier".into(),
        json!([ids.len(), today.len(), line_km, slab_km / line_km.max(1), whole]),
    );
    out.insert(
        "fosses du modele, histoire: nees d'un rapprochement; nees d'une marge qui cede; points ajoutes au bout; points recales sur leur bord; points perdus: plaques qui s'ecartent; bord disparu; croute qui ne plonge pas; morceau casse; doublons".into(),
        json!(log),
    );
    // Which of two ocean plates sinks, step after step: a pair's
    // polarity is the side that holds 70 % or more of the pair's trench
    // cells between two ocean floors (10 cells or more); a reversal is
    // a pair whose polarity differs from the one it last had.
    let mut had: HashMap<(u8, u8), (bool, usize)> = HashMap::new();
    let (mut pair_steps, mut reversals, mut quick) = (0, 0, 0);
    for t in 1..=last {
        let mut count: HashMap<(u8, u8), [u32; 2]> = HashMap::new();
        for c in 0..CELLS {
            if h.kind[t][c] != Kind::Trench as u8 + 1 || h.class[t][c] != history::OCEAN {
                continue;
            }
            let mine = h.plate[t][c];
            let mut tally: HashMap<u8, (u32, u32)> = HashMap::new();
            for &(n, _) in &world.sphere.links[c] {
                let n = n as usize;
                if h.plate[t][n] != mine {
                    let e = tally.entry(h.plate[t][n]).or_default();
                    e.0 += 1;
                    e.1 += u32::from(h.class[t][n] == history::OCEAN);
                }
            }
            let Some((&other, &(n, wet))) = tally
                .iter()
                .max_by_key(|(p, v)| (v.0, std::cmp::Reverse(**p)))
            else {
                continue;
            };
            if 2 * wet <= n {
                continue;
            }
            let key = (mine.min(other), mine.max(other));
            count.entry(key).or_default()[usize::from(mine != key.0)] += 1;
        }
        for (key, n) in count {
            let total = n[0] + n[1];
            if total < 10 || n[0].max(n[1]) * 10 < total * 7 {
                continue;
            }
            let low_sinks = n[0] > n[1];
            pair_steps += 1;
            if let Some(&(before, when)) = had.get(&key)
                && before != low_sinks
            {
                reversals += 1;
                quick += i32::from(t - when <= 2);
            }
            had.insert(key, (low_sinks, t));
        }
    }
    out.insert(
        "sens de plongee entre deux planchers: paires-pas ou il est net; renversements; dont moins de 10 Ma apres le dernier sens net".into(),
        json!([pair_steps, reversals, quick]),
    );
    // The journal: crust docked and parts of plates taken, in the history.
    let (mut docked, mut docked_km2, mut taken, mut taken_km2) = (0, 0_i64, 0, 0_i64);
    for e in h.journal.iter().flatten() {
        match format!("{:?}", e.what).as_str() {
            "Docked" => {
                docked += 1;
                docked_km2 += e.km2;
            }
            "PartTaken" => {
                taken += 1;
                taken_km2 += e.km2;
            }
            _ => {}
        }
    }
    out.insert(
        "journal: accostages (nombre, k km2); morceaux de plaque pris par la voisine (nombre, k km2)".into(),
        json!([docked, docked_km2 / 1000, taken, taken_km2 / 1000]),
    );
    // The model's edges through the history (the grid alone).
    let mut then = Map::new();
    for t in [1, last / 4, last / 2, 3 * last / 4, last] {
        let w = world.at_step(t);
        let rt = Raster::new(&w, None, 2048, threads);
        let mut turn = [[0.0_f64; 3]; MAXP];
        for c in 0..CELLS {
            let m = h.motion[t][h.plate[t][c] as usize];
            turn[w.plate[c] as usize] = [
                m.omega[0] as f64 / 1000.0,
                m.omega[1] as f64 / 1000.0,
                m.omega[2] as f64 / 1000.0,
            ];
        }
        let chains = rt.trace(&rt.model, &|a, b| {
            page_class(&w, &rt, &rt.model, a, b, None)
        });
        then.insert(
            format!("pas {t}"),
            measure(
                &chains,
                &|p: u16| turn[p as usize],
                &|p: P| Some(u16::from(rt.model[rt.pixel(p)])),
                100.0,
            ),
        );
    }
    out.insert(
        "grille du modele au fil de l'histoire".into(),
        Value::Object(then),
    );
    let mut area = [0_i64; MAXP];
    for c in 0..CELLS {
        area[world.plate[c] as usize] += i64::from(world.sphere.area_km2[c]);
    }
    let place_out = place.map(|(lat, lon, radius)| {
        let centre = of_lon_lat(lon, lat);
        let mut pairs: HashMap<(u16, u16), ([f64; 5], P, f64)> = HashMap::new();
        let mut lines = Vec::new();
        for (which, set) in [(0, &drawn), (1, &model)] {
            for c in set {
                for i in 0..c.class.len() {
                    let m = lerp(c.pts[i], c.pts[i + 1], 0.5);
                    if km(m, centre) > radius {
                        continue;
                    }
                    let (a, b) = (lon_lat(c.pts[i]), lon_lat(c.pts[i + 1]));
                    let rd = |x: f64| (x * 1000.0).round() / 1000.0;
                    lines.push(json!([which, rd(a.0), rd(a.1), rd(b.0), rd(b.1), c.class[i], c.pair.0, c.pair.1]));
                    if which == 0 {
                        let l = km(c.pts[i], c.pts[i + 1]);
                        let e = pairs.entry(c.pair).or_insert(([0.0; 5], [0.0; 3], 0.0));
                        e.0[c.class[i] as usize] += l;
                        e.1 = [e.1[0] + m[0] * l, e.1[1] + m[1] * l, e.1[2] + m[2] * l];
                        e.2 += l;
                    }
                }
            }
        }
        let mut plates: Vec<u16> = pairs.keys().flat_map(|p| [p.0, p.1]).collect();
        plates.sort_unstable();
        plates.dedup();
        let vel = |p: u16, at: P| cross(omega(p), at);
        let compass = |v: P, at: P| {
            let east = unit([-at[1], at[0], 0.0]);
            let north = cross(at, east);
            (dot(v, v).sqrt(), (dot(v, east).atan2(dot(v, north)).to_degrees() + 360.0) % 360.0)
        };
        let mut pair_rows = Vec::new();
        let mut keys: Vec<_> = pairs.keys().copied().collect();
        keys.sort_unstable();
        for k in keys {
            let (len, sum, l) = pairs[&k];
            let at = unit(sum);
            let (speed, az) = compass(sub(vel(k.0, at), vel(k.1, at)), at);
            let (lo, la) = lon_lat(at);
            pair_rows.push(json!({
                "plaques": [k.0, k.1], "km de trait": l.round(),
                "km par nature (collision, orange, rouge, dorsale, faille)": len.map(f64::round),
                "milieu lon, lat": [(lo * 100.0).round() / 100.0, (la * 100.0).round() / 100.0],
                "mouvement de la premiere par rapport a la seconde: mm par an, cap en degres": [speed.round(), az.round()],
            }));
        }
        let plate_rows: Vec<Value> = plates
            .iter()
            .map(|&p| {
                let (speed, az) = compass(vel(p, centre), centre);
                json!({"plaque": p, "M km2": (area[p as usize] as f64 / 1e5).round() / 10.0,
                       "vitesse au centre, mm par an; cap": [speed.round(), az.round()]})
            })
            .collect();
        // The model's cells there.
        let cells: Vec<Value> = (0..CELLS)
            .filter_map(|c| {
                let o = ONE as f64;
                let x = world.sphere.centre[c];
                let p = [x[0] as f64 / o, x[1] as f64 / o, x[2] as f64 / o];
                (km(p, centre) <= radius).then(|| {
                    let (lo, la) = lon_lat(p);
                    json!([(lo * 100.0).round() / 100.0, (la * 100.0).round() / 100.0, world.plate[c],
                           h.kind[last][c], h.class[last][c], u8::from(world.dry(c)), world.elevation[c],
                           world.edge[c].map_or(255, |e| e.other)])
                })
            })
            .collect();
        let story: Vec<Value> = (last.saturating_sub(7)..=last)
            .map(|t| {
                let rows: Vec<Value> = (0..CELLS)
                    .filter(|&c| {
                        let o = ONE as f64;
                        let x = world.sphere.centre[c];
                        km([x[0] as f64 / o, x[1] as f64 / o, x[2] as f64 / o], centre) <= radius
                    })
                    .map(|c| json!([h.plate[t][c], h.class[t][c], h.kind[t][c]]))
                    .collect();
                {
                    // Each plate's speed at the centre, mm a year, and heading.
                    let mut ids: Vec<u8> = (0..CELLS).map(|c| h.plate[t][c]).collect();
                    ids.sort_unstable();
                    ids.dedup();
                    let east = unit([-centre[1], centre[0], 0.0]);
                    let north = cross(centre, east);
                    let speeds: Vec<Value> = ids
                        .iter()
                        .map(|&p| {
                            let m = h.motion[t][p as usize].omega;
                            let v = cross([m[0] as f64 / 1000.0, m[1] as f64 / 1000.0, m[2] as f64 / 1000.0], centre);
                            json!([p, dot(v, v).sqrt().round(), ((dot(v, east).atan2(dot(v, north)).to_degrees() + 360.0) % 360.0).round()])
                        })
                        .collect();
                    {
                        // The journal's events between these two plates' ids, anywhere.
                        let events: Vec<Value> = h.journal[t]
                            .iter()
                            .map(|e| json!([format!("{:?}", e.what), e.plate, e.other, e.km2]))
                            .collect();
                        json!({"pas": t, "cases": rows, "vitesses": speeds, "journal": events})
                    }
                }
            })
            .collect();
        json!({"graine": seed, "centre lat, lon": [lat, lon], "rayon km": radius, "histoire": story,
               "plaques": plate_rows, "paires": pair_rows, "traits": lines, "cases": cells})
    });
    (Value::Object(out), place_out)
}

/// The Earth's plate boundaries (Bird 2003, `PB2002_steps.dat`) as
/// chains with the same classes, and their measures.
pub fn earth(path: &str) -> Value {
    let text = std::fs::read_to_string(path).expect("the PB2002 steps");
    let mut chains: Vec<Chain> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut last_end: Option<P> = None;
    for line in text.lines() {
        // Fixed columns: the pair's name may be glued to a mark.
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 15 {
            continue;
        }
        let name = f[1].trim_start_matches(':').to_owned();
        let num = |k: usize| f[k].parse::<f64>().expect("a number");
        let (a, b) = (of_lon_lat(num(2), num(3)), of_lon_lat(num(4), num(5)));
        let (div, lateral) = (num(10), num(11));
        let class = match f[f.len() - 1].trim_start_matches(':').trim_end_matches('*') {
            "SUB" => 2,
            "OSR" | "CRB" => 3,
            "OTF" | "CTF" => 4,
            "CCB" | "OCB" => 0,
            other => panic!("class {other}"),
        };
        let id = names.iter().position(|n| *n == name).unwrap_or_else(|| {
            names.push(name.clone());
            names.len() - 1
        }) as u16;
        let follows = last_end.is_some_and(|e| km(e, a) < 1.0)
            && chains.last().is_some_and(|c| c.pair.0 == id);
        if !follows {
            chains.push(Chain {
                pair: (id, id),
                pts: vec![a],
                class: Vec::new(),
                context: Vec::new(),
                motion: Some(Vec::new()),
            });
        }
        let c = chains.last_mut().expect("a chain");
        c.pts.push(b);
        c.class.push(class);
        c.context.push(0);
        c.motion.as_mut().expect("motions").push((-div, lateral));
        last_end = Some(b);
    }
    let mut v = measure(&chains, &|_| [0.0; 3], &|_| None, 25.0);
    if let Value::Object(m) = &mut v {
        m.insert("source".into(), json!("Bird 2003, PB2002_steps.dat: 5 819 pas; SUB = fosse, OSR/CRB = dorsale ou rift, OTF/CTF = faille, CCB/OCB = convergence sans plongee (classee collision)"));
        m.insert("paires de plaques".into(), json!(names.len()));
    }
    v
}
