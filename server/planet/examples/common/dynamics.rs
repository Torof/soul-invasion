//! The plates' dynamics, measured on a history (the audit of 29 November
//! 2026, the lead: « la plaque, son côté droit, qu'est-ce qu'il fait,
//! son côté gauche, qu'est-ce qu'il fait »): `bilan --dynamics out.json`.
//!
//! - **The surface's budget**, by the crust's own names
//!   (`History::id_at`): at each step the floor made (new crust of age
//!   0), the crust that left the view (sunk at a trench, run under,
//!   hidden), the crust shown again or drawn again with no name (the
//!   grid's upkeep), and the crust that changed plate with its cause in
//!   the journal or with none.
//! - **Each plate's sides**: against each neighbour, how long, of which
//!   kinds, closing how fast.
//! - **Each plate's forces**, worked out again here from the record with
//!   the model's own laws (`forces::torques`, `forces::drive_from`): the
//!   slabs' pull and suction from the hinges kept
//!   (`History::trenches_at`), the ridges' push and the mantle's carry
//!   from the grid (an approximation: the model reads its edges' normals
//!   over a stretch of edge, this tool on a cell's own sides). Against
//!   them the turn the plate really takes at the next step.
//! - The trenches' lines (which ones touch, which ones lie doubled), the
//!   pairs of plates' edges by kind through time, the triple junctions,
//!   the margins above a trench that meet the condition to fold, the
//!   collisions.
//!
//! `--frames DIR` also writes one seed's steps as flat layers for
//! `tools/dynamique.py`, which draws the audit's figures.

#![allow(
    clippy::many_single_char_names,
    clippy::items_after_statements,
    reason = "a measuring tool: short names for positions and plates, helpers beside their use"
)]

use planet::history::{CONTINENT, History, MAXP, NONE, OCEAN, What};
use planet::{CELLS, Planet, RADIUS_KM, Settings, V3, from_lat_lon, latitude, longitude, step};
use serde_json::{Value, json};
use std::collections::HashMap;

type F3 = [f64; 3];

/// `forces::INERTIA`, `heat::HEAT_LID_KM`, `trenches::ROLLBACK_UM` and
/// the grid's step, as the model has them (they are not public).
const INERTIA: f64 = 0.4;
const HEAT_LID_KM: f64 = 2_000.0;
const ROLLBACK_MM: f64 = 10.0;
const CELL_KM: i64 = 92;
/// The families of an edge's kinds: spreading (ridge, rift), sliding,
/// subduction (either side), collision.
const FAMILIES: [&str; 4] = ["ecartement", "coulissage", "subduction", "collision"];

fn f(v: V3) -> F3 {
    let n = ((v[0] as f64).powi(2) + (v[1] as f64).powi(2) + (v[2] as f64).powi(2)).sqrt();
    if n == 0.0 {
        [0.0; 3]
    } else {
        [v[0] as f64 / n, v[1] as f64 / n, v[2] as f64 / n]
    }
}
fn cross(a: F3, b: F3) -> F3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: F3, b: F3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: F3, b: F3) -> F3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: F3, b: F3) -> F3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: F3, k: f64) -> F3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn len(a: F3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: F3) -> F3 {
    let n = len(a);
    if n == 0.0 { a } else { mul(a, 1.0 / n) }
}
fn tangent(x: F3, v: F3) -> F3 {
    sub(v, mul(x, dot(v, x)))
}
/// A turn (µm a year along its pole) as mm a year.
fn turn(w: V3) -> F3 {
    [
        w[0] as f64 / 1000.0,
        w[1] as f64 / 1000.0,
        w[2] as f64 / 1000.0,
    ]
}
/// `forces::dragged`, mm a year.
fn dragged(u: f64, v0: f64) -> f64 {
    if v0 <= 0.0 || u <= 0.0 {
        u.max(0.0)
    } else {
        ((v0 * v0 + 4.0 * u * v0).sqrt() - v0) / 2.0
    }
}
fn r1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
fn family(kind: u8) -> Option<usize> {
    match kind {
        1 | 2 => Some(0),
        3 => Some(1),
        4 | 5 => Some(2),
        6 => Some(3),
        _ => None,
    }
}

/// One planet's dynamics.
/// Each ridge object's life (birth, first and last step), and each of
/// its transform faults' (named by the ridge and the segment it leaves).
fn ridge_lives(h: &planet::History) -> Value {
    let mut ridges: std::collections::BTreeMap<u32, (String, usize, usize)> =
        std::collections::BTreeMap::new();
    let mut faults: std::collections::BTreeMap<(u32, u32), (usize, usize)> =
        std::collections::BTreeMap::new();
    for (t, crests) in h.ridges_at.iter().enumerate() {
        for c in crests {
            let r = ridges
                .entry(c.ridge)
                .or_insert_with(|| (format!("{:?}", c.birth), t, t));
            r.2 = t;
            if c.step {
                let f = faults.entry((c.ridge, c.seg)).or_insert((t, t));
                f.1 = t;
            }
        }
    }
    json!({
        "objets": ridges.iter().map(|(k, v)| json!([k, v.0, v.1, v.2])).collect::<Vec<_>>(),
        "failles": faults.values().map(|v| json!([v.0, v.1])).collect::<Vec<_>>(),
    })
}

pub fn dynamics(world: &Planet, s: &Settings, frames: Option<&str>) -> Value {
    let h: &History = &world.history;
    let sphere = &world.sphere;
    let links = &sphere.links;
    let last = h.last();
    let km2 = |c: usize| i64::from(sphere.area_km2[c]);
    let x_of: Vec<F3> = sphere.centre.iter().map(|&v| f(v)).collect();
    let step_my = s.step_my as f64;
    let v0 = s.mantle_drag_mm as f64;
    let mut steps_out = Vec::new();
    // Lines of plates, followed by their crust as the census does.
    let mut line_of = [usize::MAX; MAXP];
    let mut lines: Vec<Value> = Vec::new();
    let mut line_steps: Vec<Vec<Value>> = Vec::new();
    let mut line_born: Vec<(usize, String)> = Vec::new();
    let mut line_dead: Vec<Option<(usize, String, usize)>> = Vec::new();
    // Pairs of plates: the family of their edge at the step before, and
    // for how long.
    let mut pair_was: HashMap<(u8, u8), (usize, usize)> = HashMap::new();
    let mut transitions = [[0_u64; 5]; 5];
    let mut episodes: [Vec<usize>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut ridge_births = [0_u64; 4];
    // Trenches by number: birth, first and last step, most km.
    let mut trench_seen: HashMap<u32, (String, usize, usize, u32)> = HashMap::new();
    let mut cluster_was: HashMap<u32, usize> = HashMap::new();
    let mut made_by_pair: HashMap<(u8, u8), [i64; 2]> = HashMap::new();
    for t in 0..=last {
        let plate = &h.plate[t];
        let class = &h.class[t];
        let kind = &h.kind[t];
        let used = |p: u8| turn(h.motion[t][p as usize].omega);
        let next = |p: u8| {
            if t < last {
                turn(h.turned_at[t + 1][p as usize])
            } else {
                turn(h.motion[t][p as usize].omega)
            }
        };
        let vel = |w: F3, x: F3| cross(w, x);
        // Areas.
        let (mut area, mut cont, mut cells, mut cont_cells) =
            ([0_i64; MAXP], [0_i64; MAXP], [0_f64; MAXP], [0_f64; MAXP]);
        for c in 0..CELLS {
            let p = plate[c] as usize;
            area[p] += km2(c);
            cells[p] += 1.0;
            if class[c] != OCEAN {
                cont[p] += km2(c);
                cont_cells[p] += 1.0;
            }
        }
        // The sides: each edge cell against the plate most of its
        // foreign neighbours belong to.
        #[derive(Default, Clone)]
        struct Side {
            cells: u32,
            kinds: [u32; 7],
            closing: f64,
            slide: f64,
            mid: F3,
        }
        let mut sides: HashMap<(u8, u8), Side> = HashMap::new();
        let mut tq = vec![[[0.0_f64; 3]; 4]; MAXP];
        let mut ridge_cells = 0_u32;
        let mut edge_other = vec![NONE; CELLS];
        let mut edge_normal = vec![[0.0_f64; 3]; CELLS];
        for c in 0..CELLS {
            let g = plate[c];
            let mut tally: Vec<(u8, u32)> = Vec::new();
            for &(m, _) in &links[c] {
                let o = plate[m as usize];
                if o == g {
                    continue;
                }
                match tally.iter_mut().find(|x| x.0 == o) {
                    Some(x) => x.1 += 1,
                    None => tally.push((o, 1)),
                }
            }
            let Some(&(o, _)) = tally.iter().max_by_key(|x| (x.1, std::cmp::Reverse(x.0))) else {
                continue;
            };
            let x = x_of[c];
            let mut dir = [0.0; 3];
            for &(m, _) in &links[c] {
                if plate[m as usize] == o {
                    dir = add(dir, sub(x_of[m as usize], x));
                }
            }
            let n = unit(tangent(x, dir));
            edge_other[c] = o;
            edge_normal[c] = n;
            let rel = sub(vel(used(g), x), vel(used(o), x));
            let closing = dot(rel, n);
            let slide = len(sub(rel, mul(n, closing)));
            let e = sides.entry((g, o)).or_default();
            e.cells += 1;
            e.kinds[(kind[c] as usize).min(6)] += 1;
            e.closing += closing;
            e.slide += slide;
            e.mid = add(e.mid, x);
            if kind[c] == 1 {
                ridge_cells += 1;
            }
            // The ridge's push (`forces::look`).
            if class[c] == OCEAN && closing <= -2.0 && -2.0 * closing >= slide {
                tq[g as usize][2] = add(
                    tq[g as usize][2],
                    mul(cross(x, mul(n, -1.0)), s.ridge_push as f64),
                );
            }
        }
        // The mantle's carry under the continents (`forces::torques`).
        let heat = &h.heat_at[t];
        for c in 0..CELLS {
            if class[c] == OCEAN || s.heat_push == 0 {
                continue;
            }
            let x = x_of[c];
            let mut slope = [0.0; 3];
            for &(m, km) in &links[c] {
                let d = f64::from(heat[m as usize]) - f64::from(heat[c]);
                if d != 0.0 {
                    let dir = unit(tangent(x, sub(x_of[m as usize], x)));
                    slope = add(slope, mul(dir, d * 1000.0 / f64::from(km).max(1.0)));
                }
            }
            let n = links[c].len() as f64 * 1000.0;
            let force = mul(slope, -2.0 * HEAT_LID_KM * s.heat_push as f64 / n / 1000.0);
            let g = plate[c] as usize;
            tq[g][3] = add(tq[g][3], cross(x, force));
        }
        // The hinges: the slabs' pull and suction, what sinks at the
        // lines, how the lines move.
        let hinges = &h.trenches_at[t];
        let mut sunk_line = [0.0_f64; MAXP];
        let mut pull_sum = vec![(0.0_f64, [0.0_f64; 3], 0.0_f64, 0.0_f64); MAXP];
        let mut over_sum = vec![(0.0_f64, 0.0_f64); MAXP];
        let (mut trench_km, mut retreat_w, mut retreat_km, mut advancing_km) = (0.0, 0.0, 0.0, 0.0);
        let mut age_sunk = (0.0_f64, 0.0_f64);
        let mut hinge_cell: Vec<usize> = Vec::with_capacity(hinges.len());
        for tp in hinges {
            let (x, n) = (f(tp.at), f(tp.normal));
            let down = sphere.cell_of(step(tp.at, tp.normal, CELL_KM / 2));
            let up = sphere.cell_of(step(tp.at, tp.normal, -CELL_KM / 2));
            hinge_cell.push(sphere.cell_of(tp.at));
            let (gu, go) = (plate[down], plate[up]);
            let km = f64::from(tp.km);
            let pull = f64::from(tp.pull) / 1000.0;
            let (vu, vo) = (vel(used(tp.under), x), vel(used(tp.over), x));
            let closing = -dot(sub(vu, vo), n);
            trench_km += km;
            // The line goes with the plate that rides: toward the plate
            // that sinks (the hinge falls back, positive) or away.
            let back = dot(vo, n);
            retreat_w += back * km;
            retreat_km += km;
            if back < 0.0 {
                advancing_km += km;
            }
            if gu != go {
                tq[gu as usize][0] = add(
                    tq[gu as usize][0],
                    mul(cross(x, mul(n, -1.0)), s.slab_pull as f64 * pull),
                );
                tq[go as usize][1] = add(
                    tq[go as usize][1],
                    mul(cross(x, n), s.slab_suction as f64 * pull),
                );
                sunk_line[gu as usize] += closing.max(0.0) * km * step_my;
                let e = &mut pull_sum[gu as usize];
                e.0 += pull * km;
                e.1 = add(e.1, mul(n, -pull * km));
                // (Whether the plate goes toward its trench at the
                // next step, as its slab pulls it.)
                e.2 += dot(vel(next(gu), x), mul(n, -1.0)) * pull * km;
                e.3 += km;
                let o = &mut over_sum[go as usize];
                o.0 += dot(vel(next(go), x), n) * km;
                o.1 += km;
                if class[down] == OCEAN {
                    age_sunk.0 += f64::from(h.age[t][down]) * closing.max(0.0) * km;
                    age_sunk.1 += closing.max(0.0) * km;
                }
            }
            let e = trench_seen
                .entry(tp.trench)
                .or_insert((format!("{:?}", tp.birth), t, t, 0));
            e.2 = t;
        }
        let mut km_of: HashMap<u32, u32> = HashMap::new();
        for tp in hinges {
            *km_of.entry(tp.trench).or_default() += u32::from(tp.km);
        }
        for (id, km) in &km_of {
            let e = trench_seen.get_mut(id).expect("seen");
            e.3 = e.3.max(*km);
        }
        // The trenches' lines: hinges in cells that touch are one line.
        let mut seat: HashMap<usize, Vec<usize>> = HashMap::new();
        for (k, &c) in hinge_cell.iter().enumerate() {
            seat.entry(c).or_default().push(k);
        }
        let mut cluster = vec![usize::MAX; hinges.len()];
        let mut clusters = 0;
        for k0 in 0..hinges.len() {
            if cluster[k0] != usize::MAX {
                continue;
            }
            cluster[k0] = clusters;
            let mut todo = vec![k0];
            while let Some(k) = todo.pop() {
                let c = hinge_cell[k];
                for m in std::iter::once(c).chain(links[c].iter().map(|l| l.0 as usize)) {
                    for &j in seat.get(&m).map_or(&[][..], Vec::as_slice) {
                        if cluster[j] == usize::MAX {
                            cluster[j] = clusters;
                            todo.push(j);
                        }
                    }
                }
            }
            clusters += 1;
        }
        // Trenches of the step before that now touch and did not.
        let mut cluster_now: HashMap<u32, usize> = HashMap::new();
        for (k, tp) in hinges.iter().enumerate() {
            cluster_now.entry(tp.trench).or_insert(cluster[k]);
        }
        let mut merged = 0_u32;
        let ids: Vec<u32> = cluster_now.keys().copied().collect();
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                if cluster_now[a] == cluster_now[b]
                    && let (Some(ca), Some(cb)) = (cluster_was.get(a), cluster_was.get(b))
                    && ca != cb
                {
                    merged += 1;
                }
            }
        }
        cluster_was = cluster_now;
        // Lines that lie doubled: a hinge with a hinge of another line
        // or of other plates 100 to 400 km across its own line.
        let mut doubled_km = 0.0;
        for (k, tp) in hinges.iter().enumerate() {
            let (x, n) = (f(tp.at), f(tp.normal));
            let along = cross(x, n);
            let twin = hinges.iter().enumerate().any(|(j, o)| {
                if j == k {
                    return false;
                }
                let d = sub(f(o.at), x);
                let (al, ac) = (
                    dot(d, along) * RADIUS_KM as f64,
                    dot(d, n) * RADIUS_KM as f64,
                );
                al.abs() < 100.0 && ac.abs() > 150.0 && ac.abs() < 400.0 && len(d) < 0.08
            });
            if twin {
                doubled_km += f64::from(tp.km);
            }
        }
        // The budget, by the crust's names.
        let mut made = [0_i64; MAXP];
        let mut shown_again = [[0_i64; 2]; MAXP];
        let mut far = [0_i64; 2];
        let mut nameless = [0_i64; MAXP];
        let mut lost = [[0_i64; 2]; MAXP];
        let mut kept = vec![[0_i64; MAXP]; MAXP];
        let mut area_was = [0_i64; MAXP];
        if t > 0 {
            let before = &h.plate[t - 1];
            let was: HashMap<u32, u8> = (0..CELLS)
                .filter(|&c| h.id_at[t - 1][c] != u32::MAX)
                .map(|c| (h.id_at[t - 1][c], before[c]))
                .collect();
            let now: std::collections::HashSet<u32> = h.id_at[t].iter().copied().collect();
            // Within six cells of a hinge of this step or the last.
            let mut near = vec![false; CELLS];
            let mut ring: Vec<usize> = hinge_cell.clone();
            ring.extend(h.trenches_at[t - 1].iter().map(|p| sphere.cell_of(p.at)));
            for &c in &ring {
                near[c] = true;
            }
            for _ in 0..6 {
                let mut out = Vec::new();
                for &c in &ring {
                    for &(m, _) in &links[c] {
                        if !near[m as usize] {
                            near[m as usize] = true;
                            out.push(m as usize);
                        }
                    }
                }
                ring = out;
            }
            for c in 0..CELLS {
                let p = plate[c] as usize;
                area_was[before[c] as usize] += km2(c);
                let id = h.id_at[t][c];
                if id == u32::MAX {
                    nameless[p] += km2(c);
                } else if let Some(&a) = was.get(&id) {
                    kept[a as usize][p] += km2(c);
                } else if class[c] == OCEAN && h.age[t][c] == 0 {
                    made[p] += km2(c);
                    // Which ridge made it: the other plate nearest.
                    let o = links[c]
                        .iter()
                        .flat_map(|&(m, _)| {
                            std::iter::once(m).chain(links[m as usize].iter().map(|l| l.0))
                        })
                        .map(|m| plate[m as usize])
                        .find(|&o| o as usize != p);
                    if let Some(o) = o {
                        let key = (o.min(p as u8), o.max(p as u8));
                        made_by_pair.entry(key).or_default()[usize::from(p as u8 == key.1)] +=
                            km2(c);
                    }
                } else {
                    shown_again[p][usize::from(class[c] != OCEAN)] += km2(c);
                    if class[c] == OCEAN && !near[c] {
                        far[1] += km2(c);
                    }
                }
                let old = h.id_at[t - 1][c];
                let a = before[c] as usize;
                if old == u32::MAX {
                    nameless[a] -= km2(c);
                } else if !now.contains(&old) {
                    lost[a][usize::from(h.class[t - 1][c] != OCEAN)] += km2(c);
                    if h.class[t - 1][c] == OCEAN && !near[c] {
                        far[0] += km2(c);
                    }
                }
            }
        }
        // Lines: parent and heir, as the census.
        let mut next_line = [usize::MAX; MAXP];
        if t == 0 {
            for p in 0..MAXP {
                if area[p] > 0 {
                    next_line[p] = lines.len();
                    lines.push(json!(p));
                    line_steps.push(Vec::new());
                    line_born.push((0, "au depart".to_owned()));
                    line_dead.push(None);
                }
            }
        } else {
            for p in 0..MAXP {
                if area[p] > 0 && area_was[p] > 0 && (0..MAXP).all(|a| kept[a][p] == 0) {
                    kept[p][p] = 1;
                }
            }
            let parent: Vec<Option<usize>> = (0..MAXP)
                .map(|b| {
                    (0..MAXP)
                        .filter(|&a| kept[a][b] > 0)
                        .max_by_key(|&a| (kept[a][b], std::cmp::Reverse(a)))
                })
                .collect();
            let heir: Vec<Option<usize>> = (0..MAXP)
                .map(|a| {
                    (0..MAXP)
                        .filter(|&b| area[b] > 0 && parent[b] == Some(a))
                        .max_by_key(|&b| (kept[a][b], std::cmp::Reverse(b)))
                })
                .collect();
            let journal = &h.journal[t];
            let named = |p: usize, whats: &[(What, &str)]| {
                whats
                    .iter()
                    .find(|w| {
                        journal.iter().any(|e| {
                            e.what == w.0 && (e.plate as usize == p || e.other as usize == p)
                        })
                    })
                    .map_or("sans cause", |w| w.1)
                    .to_owned()
            };
            for b in (0..MAXP).filter(|&b| area[b] > 0) {
                if let Some(a) = parent[b].filter(|&a| heir[a] == Some(b))
                    && line_of[a] != usize::MAX
                {
                    next_line[b] = line_of[a];
                    continue;
                }
                next_line[b] = lines.len();
                lines.push(json!(b));
                line_steps.push(Vec::new());
                line_born.push((
                    t,
                    named(
                        b,
                        &[
                            (What::BornOfRift, "un rift a coupe sa plaque"),
                            (What::BornOfTrench, "une marge a cede"),
                            (What::BornCutOff, "morceau coupe du reste (seuil)"),
                            (What::MovesAlone, "bouge seule a nouveau"),
                        ],
                    ),
                ));
                line_dead.push(None);
            }
            for a in (0..MAXP).filter(|&a| area_was[a] > 0 && heir[a].is_none()) {
                if line_of[a] != usize::MAX {
                    let most = (0..MAXP).max_by_key(|&b| kept[a][b]).unwrap_or(0);
                    line_dead[line_of[a]] = Some((
                        t,
                        named(
                            a,
                            &[
                                (What::EndedWelded, "soudee apres collision"),
                                (What::MovesWith, "bouge avec une autre"),
                                (What::EndedCrumb, "donnee a la voisine (seuil 100 000 km2)"),
                                (
                                    What::EndedEnclosed,
                                    "donnee a la plaque qui l'entoure (seuil)",
                                ),
                                (What::EndedNoCell, "plus aucune case"),
                            ],
                        ),
                        most,
                    ));
                }
            }
        }
        line_of = next_line;
        // The crust that changed plate, by the journal's cause.
        let mut handed: HashMap<&str, i64> = HashMap::new();
        if t > 0 {
            let journal = &h.journal[t];
            for a in 0..MAXP {
                for b in 0..MAXP {
                    if a == b || kept[a][b] <= 1 {
                        continue;
                    }
                    let has = |whats: &[What]| {
                        journal.iter().any(|e| {
                            whats.contains(&e.what)
                                && [a, b].contains(&(e.plate as usize))
                                && ([a, b].contains(&(e.other as usize)) || e.other == NONE)
                        })
                    };
                    let why = if has(&[What::MovesWith, What::MovesAlone]) {
                        "plaques qui bougent ensemble ou se separent (nom)"
                    } else if has(&[What::BornOfRift]) {
                        "un rift coupe la plaque"
                    } else if has(&[What::BornOfTrench]) {
                        "une marge cede"
                    } else if has(&[What::EndedWelded]) {
                        "soudure apres collision"
                    } else if has(&[
                        What::BornCutOff,
                        What::PartTaken,
                        What::EndedCrumb,
                        What::EndedEnclosed,
                    ]) {
                        "seuils de taille (morceau coupe, miette, enclave)"
                    } else if has(&[What::Docked]) {
                        "bloc accoste"
                    } else {
                        "aucun evenement (relecture du bord)"
                    };
                    *handed.entry(why).or_default() += kept[a][b];
                }
            }
        }
        // The pairs' edges by family.
        let mut pair_now: HashMap<(u8, u8), [u32; 4]> = HashMap::new();
        for (&(g, o), side) in &sides {
            let e = pair_now.entry((g.min(o), g.max(o))).or_default();
            for k in 1..7 {
                if let Some(fam) = family(k as u8) {
                    e[fam] += side.kinds[k];
                }
            }
        }
        let mut pair_next: HashMap<(u8, u8), (usize, usize)> = HashMap::new();
        for (&key, n) in &pair_now {
            let total: u32 = n.iter().sum();
            if total < 8 {
                continue;
            }
            let fam = (0..4)
                .max_by_key(|&k| (n[k], std::cmp::Reverse(k)))
                .unwrap_or(1);
            match pair_was.get(&key) {
                Some(&(was, since)) if was == fam => {
                    pair_next.insert(key, (fam, since));
                    transitions[was][fam] += 1;
                }
                Some(&(was, since)) => {
                    transitions[was][fam] += 1;
                    episodes[was].push(t - since);
                    pair_next.insert(key, (fam, t));
                    if fam == 0 {
                        ridge_births[3] += 1;
                    }
                }
                None => {
                    transitions[4][fam] += 1;
                    pair_next.insert(key, (fam, t));
                    if fam == 0 {
                        let rifted = t > 0
                            && h.journal[t].iter().any(|e| {
                                matches!(e.what, What::BornOfRift | What::Opened)
                                    && (e.plate == key.0
                                        || e.plate == key.1
                                        || e.other == key.0
                                        || e.other == key.1)
                            });
                        ridge_births[if t == 0 {
                            0
                        } else if rifted {
                            1
                        } else {
                            2
                        }] += 1;
                    }
                }
            }
        }
        for (key, &(was, since)) in &pair_was {
            if !pair_next.contains_key(key) {
                transitions[was][4] += 1;
                episodes[was].push(t - since);
            }
        }
        pair_was = pair_next;
        // Triple junctions: cells with three plates around, by clusters.
        let mut junction = vec![0_u8; CELLS];
        for c in 0..CELLS {
            let mut around = vec![plate[c]];
            for &(m, _) in &links[c] {
                if !around.contains(&plate[m as usize]) {
                    around.push(plate[m as usize]);
                }
            }
            junction[c] = around.len() as u8;
        }
        let (mut triples, mut fours) = (0_u32, 0_u32);
        let mut seen_j = vec![false; CELLS];
        for c0 in 0..CELLS {
            if junction[c0] < 3 || seen_j[c0] {
                continue;
            }
            seen_j[c0] = true;
            let mut stack = vec![c0];
            let mut plates_here: Vec<u8> = Vec::new();
            while let Some(c) = stack.pop() {
                for m in std::iter::once(c).chain(links[c].iter().map(|l| l.0 as usize)) {
                    if !plates_here.contains(&plate[m]) {
                        plates_here.push(plate[m]);
                    }
                    if junction[m] >= 3 && !seen_j[m] {
                        seen_j[m] = true;
                        stack.push(m);
                    }
                }
            }
            if plates_here.len() >= 4 {
                fours += 1;
            } else {
                triples += 1;
            }
        }
        // Each plate's forces and turn.
        let mut w_free = vec![[0.0_f64; 3]; MAXP];
        let mut w_push = vec![[0.0_f64; 3]; MAXP];
        let mut plate_rows: Vec<(usize, Value)> = Vec::new();
        for g in 0..MAXP {
            if area[g] == 0 {
                continue;
            }
            let resist = cells[g] + s.continent_drag as f64 / 1000.0 * cont_cells[g];
            let w: Vec<F3> = (0..4).map(|k| mul(tq[g][k], 1.0 / resist)).collect();
            let all = add(add(w[0], w[1]), add(w[2], w[3]));
            let u = len(all);
            let reached = if u > 0.0 {
                mul(all, dragged(u, v0) / u)
            } else {
                all
            };
            let pred = add(mul(used(g as u8), INERTIA), mul(reached, 1.0 - INERTIA));
            w_free[g] = pred;
            let no_suction = add(w[0], add(w[2], w[3]));
            let un = len(no_suction);
            w_push[g] = if un > 0.0 {
                mul(no_suction, dragged(un, v0) / un)
            } else {
                no_suction
            };
            let act = next(g as u8);
            let dir = unit(act);
            let cosine = if len(pred) > 0.0 && len(act) > 0.0 {
                dot(pred, act) / (len(pred) * len(act))
            } else {
                0.0
            };
            let mut my_sides: Vec<Value> = sides
                .iter()
                .filter(|(k, _)| k.0 as usize == g)
                .map(|(k, sd)| {
                    let m = unit(sd.mid);
                    json!({
                        "autre": k.1, "cases": sd.cells, "km": sd.cells * CELL_KM as u32,
                        "natures": sd.kinds[1..7],
                        "rapprochement_mm": r1(sd.closing / f64::from(sd.cells)),
                        "glissement_mm": r1(sd.slide / f64::from(sd.cells)),
                        "ou": [r1(m[2].asin().to_degrees()), r1(m[1].atan2(m[0]).to_degrees())],
                    })
                })
                .collect();
            my_sides.sort_by_key(|v| std::cmp::Reverse(v["cases"].as_u64()));
            let ps = &pull_sum[g];
            let got: Vec<Value> = (0..MAXP)
                .filter(|&a| a != g && kept[a][g] > 1)
                .map(|a| json!([a, kept[a][g]]))
                .collect();
            let gave: Vec<Value> = (0..MAXP)
                .filter(|&b| b != g && kept[g][b] > 1)
                .map(|b| json!([b, kept[g][b]]))
                .collect();
            plate_rows.push((g, json!({
                "t": t, "ma": (last - t) as i64 * s.step_my, "nom": g,
                "km2": area[g], "continent_km2": cont[g],
                "fabrique_km2": made[g], "remontre_ocean_km2": shown_again[g][0], "remontre_continent_km2": shown_again[g][1], "sans_nom_km2": nameless[g],
                "perdu_ocean_km2": lost[g][0], "perdu_continent_km2": lost[g][1],
                "englouti_aux_lignes_km2": sunk_line[g].round(),
                "recu": got, "donne": gave,
                "cotes": my_sides,
                "forces_mm": {
                    "traction": r1(len(w[0])), "succion": r1(len(w[1])),
                    "dorsales": r1(len(w[2])), "manteau": r1(len(w[3])),
                    "somme": r1(u), "apres_frein": r1(len(reached)),
                },
                "dans_le_sens_du_mouvement_mm": [
                    r1(dot(w[0], dir)), r1(dot(w[1], dir)), r1(dot(w[2], dir)), r1(dot(w[3], dir)),
                ],
                "vitesse_prevue_mm": r1(len(pred)),
                "vitesse_reelle_mm": r1(len(act)),
                "vitesse_du_pas_mm": r1(len(used(g as u8))),
                "accord_prevu_reel": r1(cosine * 100.0) / 100.0,
                "ecart_mm": r1(len(sub(pred, act))),
                "fosse_ou_elle_plonge_km": r1(ps.3),
                "tractions_opposees": if ps.0 > 0.0 { r1(len(ps.1) / ps.0 * 100.0) / 100.0 } else { -1.0 },
                "va_vers_sa_fosse_mm": if ps.0 > 0.0 { r1(ps.2 / ps.0) } else { 0.0 },
                "fosse_ou_elle_chevauche_km": r1(over_sum[g].1),
                "avance_sur_sa_fosse_mm": if over_sum[g].1 > 0.0 { r1(over_sum[g].0 / over_sum[g].1) } else { 0.0 },
            })));
        }
        for (g, row) in plate_rows {
            if line_of[g] != usize::MAX {
                line_steps[line_of[g]].push(row);
            }
        }
        // The margins above a trench: who meets the condition to fold
        // at the next step (`trenches::margins_fold`).
        let mut fold = [0_u32; 4];
        let mut owed = 0.0;
        for c in 0..CELLS {
            if kind[c] != 5 || class[c] != CONTINENT {
                continue;
            }
            let g = plate[c];
            let x = x_of[c];
            let mut toward = [0.0; 3];
            for &(m, _) in &links[c] {
                let m = m as usize;
                if class[m] == OCEAN && plate[m] != g {
                    toward = add(toward, sub(x_of[m], x));
                }
            }
            if len(toward) == 0.0 {
                continue;
            }
            let n = unit(tangent(x, toward));
            let real = dot(vel(next(g), x), n);
            let pushed = dot(vel(w_push[g as usize], x), n);
            fold[0] += 1;
            fold[1] += u32::from(real > ROLLBACK_MM);
            fold[2] += u32::from(pushed > ROLLBACK_MM);
            fold[3] += u32::from(real.min(pushed) > ROLLBACK_MM);
            owed += (real.min(pushed) - ROLLBACK_MM).max(0.0) / 2.0;
        }
        let total = |v: &[i64; MAXP]| v.iter().sum::<i64>();
        let log = &h.trench_log[t];
        let high = |least: i64| {
            (0..CELLS)
                .filter(|&c| class[c] != OCEAN && i64::from(h.thick_at[t][c]) >= least)
                .count()
        };
        steps_out.push(json!({
            "t": t, "ma": (last - t) as i64 * s.step_my,
            "fabrique_km2": total(&made),
            "remontre_ocean_km2": shown_again.iter().map(|l| l[0]).sum::<i64>(),
            "remontre_continent_km2": shown_again.iter().map(|l| l[1]).sum::<i64>(),
            "loin_des_fosses_perdu_ocean_km2": far[0], "loin_des_fosses_remontre_ocean_km2": far[1],
            "sans_nom_net_km2": total(&nameless),
            "perdu_ocean_km2": lost.iter().map(|l| l[0]).sum::<i64>(),
            "perdu_continent_km2": lost.iter().map(|l| l[1]).sum::<i64>(),
            "englouti_aux_lignes_km2": sunk_line.iter().sum::<f64>().round(),
            "change_de_plaque_km2": handed,
            "continent_km2": h.continental_km2[t],
            "plisse_km2": h.folded_km2.get(t).copied().unwrap_or(0),
            "passe_dessous_km2": h.shortened_km2.get(t).copied().unwrap_or(0),
            "plancher_fabrique_modele_km2": h.made_km2.get(t).copied().unwrap_or(0),
            "fosse_km": trench_km, "cases_dorsale": ridge_cells,
            "recul_charniere_mm": if retreat_km > 0.0 { r1(retreat_w / retreat_km) } else { 0.0 },
            "fosse_qui_avance_km": advancing_km,
            "age_englouti_ma": if age_sunk.1 > 0.0 { r1(age_sunk.0 / age_sunk.1) } else { 0.0 },
            "lignes_de_fosse": clusters, "numeros_de_fosse": km_of.len(),
            "fosses_qui_se_rejoignent": merged, "fosse_doublee_km": doubled_km,
            "charnieres": {
                "nees_front": log.born_front, "nees_marge": log.born_margin, "prolongees": log.ran_on,
                "reliees": log.linked, "recalees": log.jumped, "ecartees": log.parted,
                "perdues": log.lost, "bloquees": log.jammed, "cassees": log.broke,
                "doublons": log.doubled, "jeunes": log.young, "front_km": log.fronts_km,
            },
            "volume_croute_km3": h.crust_volume[t].map(|v| v / 1000),
            "dorsales_modele": {
                "nees_depart_rift_bord": h.ridge_log[t].born, "bord_faille_rien_fosse_collision": h.ridge_log[t].born_was,
                "crêtes_allongees": h.ridge_log[t].lengthened, "fermees": h.ridge_log[t].closed,
                "cretes_avalees": h.ridge_log[t].swallowed, "cretes_perdues": h.ridge_log[t].lost,
                "cases_par_la_ligne": h.ridge_log[t].by_line, "cases_par_vote": h.ridge_log[t].by_vote,
                "segments_ecrits": h.ridge_log[t].segments, "failles_ecrites": h.ridge_log[t].steps,
                "dorsales_vivantes": h.ridges_at[t].iter().map(|c| c.ridge).collect::<std::collections::BTreeSet<u32>>().len(),
                "cretes_segment": h.ridges_at[t].iter().filter(|c| !c.step).count(),
                "cretes_faille": h.ridges_at[t].iter().filter(|c| c.step).count(),
            },
            "jonctions_triples": triples, "jonctions_quadruples": fours,
            "marge_sur_fosse": {
                "cases": fold[0], "avance_reelle_plus_de_10": fold[1],
                "poussee_hors_succion_plus_de_10": fold[2], "les_deux": fold[3],
                "raccourcissement_du_mm": if fold[0] > 0 { r1(owed / f64::from(fold[0])) } else { 0.0 },
            },
            "croute_plus_de_45_km_cases": high(450), "croute_plus_de_60_km_cases": high(600),
        }));
    }
    for (was, since) in pair_was.values() {
        episodes[*was].push(last + 1 - since);
    }
    let plates: Vec<Value> = (0..lines.len())
        .map(|k| {
            json!({
                "lignee": k, "premier_nom": lines[k],
                "nee": {"t": line_born[k].0, "cause": line_born[k].1},
                "morte": line_dead[k].as_ref().map(|d| json!({"t": d.0, "cause": d.1, "vers": d.2})),
                "pas": line_steps[k],
            })
        })
        .collect();
    let collisions: Vec<Value> = h
        .collisions
        .iter()
        .map(|c| {
            json!({
                "a": c.a, "b": c.b, "km2": [c.km2.0, c.km2.1], "debut_ma": c.from_my,
                "fin_ma": if c.ended_my == u16::MAX { Value::Null } else { json!(c.ended_my) },
                "pas": c.steps, "fin": c.end, "arretee": c.stopped, "tenue": c.held,
                "epaisseur_km": f64::from(c.thick) / 10.0, "rapproche_km": c.closed_km,
                "front_cases": c.front_cells,
            })
        })
        .collect();
    let trenches: Vec<Value> = trench_seen
        .iter()
        .map(|(id, v)| json!({"numero": id, "naissance": v.0, "premier_pas": v.1, "dernier_pas": v.2, "km_max": v.3}))
        .collect();
    let asym: Vec<Value> = made_by_pair
        .iter()
        .filter(|(_, m)| m[0] + m[1] > 500_000)
        .map(|(k, m)| json!([k.0, k.1, m[0], m[1]]))
        .collect();
    if let Some(dir) = frames {
        write_frames(world, dir);
    }
    json!({
        "pas": steps_out,
        "plaques": plates,
        "collisions": collisions,
        "fosses": trenches,
        "dorsales": ridge_lives(h),
        "formes_des_lignes": line_shapes(h),
        "bords_par_paire": {
            "familles": FAMILIES,
            "transitions (ligne: avant, colonne: apres; 5e: absent)": transitions,
            "durees_pas": episodes,
            "dorsales_nees: au depart; avec un rift ou une ouverture; sans; par changement de nature": ridge_births,
        },
        "plancher_fabrique_par_paire (a, b, km2 pour a, km2 pour b)": asym,
    })
}

/// Km between two unit vectors along the sphere.
fn arc_km(a: F3, b: F3) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos() * RADIUS_KM as f64
}

/// Points of a line in their order along it (as `bounds::chain`: from
/// the point farthest from the first, each put in where it lengthens
/// the line least), cut into runs where two neighbours lie more than two
/// cells apart.
fn runs_of(pts: &[F3]) -> Vec<Vec<F3>> {
    let n = pts.len();
    if n == 0 {
        return Vec::new();
    }
    let d = |i: usize, j: usize| arc_km(pts[i], pts[j]);
    let end = (0..n)
        .max_by(|&i, &j| d(i, 0).total_cmp(&d(j, 0)))
        .unwrap_or(0);
    let mut rest: Vec<usize> = (0..n).filter(|&i| i != end).collect();
    rest.sort_by(|&i, &j| d(i, end).total_cmp(&d(j, end)));
    let mut out = vec![end];
    for i in rest {
        let mut best = (d(i, out[0]), 0);
        let last = out[out.len() - 1];
        if d(last, i) < best.0 {
            best = (d(last, i), out.len());
        }
        for j in 1..out.len() {
            let cost = d(out[j - 1], i) + d(i, out[j]) - d(out[j - 1], out[j]);
            if cost < best.0 {
                best = (cost, j);
            }
        }
        out.insert(best.1, i);
    }
    let mut runs = vec![vec![pts[out[0]]]];
    for w in out.windows(2) {
        if d(w[0], w[1]) > 2.0 * CELL_KM as f64 {
            runs.push(Vec::new());
        }
        runs.last_mut().expect("a run").push(pts[w[1]]);
    }
    runs
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The shape of the lines the model keeps (study of 29 November, version
/// 25), over the last three readings five steps apart (today, 25 and 50
/// My before for 5 My steps): how a trench winds (its length over its
/// chord on 1,000 km of line, and how much it turns per 1,000 km); a
/// ridge's segments (their length, how far their crests stray from the
/// straight line through their ends) and its transform faults (their
/// angle to the relative motion of their two plates).
fn line_shapes(h: &planet::History) -> Value {
    let last = h.last();
    let steps: Vec<usize> = [10, 5, 0]
        .iter()
        .filter(|&&k| k <= last)
        .map(|k| last - k)
        .collect();
    let (mut wind, mut turn_k, mut km) = (Vec::new(), Vec::new(), 0.0);
    let (mut seg_km, mut stray, mut angle) = (Vec::new(), Vec::new(), Vec::new());
    for &t in &steps {
        let mut by: HashMap<u32, Vec<F3>> = HashMap::new();
        for p in &h.trenches_at[t] {
            by.entry(p.trench).or_default().push(f(p.at));
        }
        for pts in by.values() {
            for q in runs_of(pts) {
                if q.len() < 2 {
                    continue;
                }
                let cum: Vec<f64> = std::iter::once(0.0)
                    .chain(q.windows(2).scan(0.0, |a, w| {
                        *a += arc_km(w[0], w[1]);
                        Some(*a)
                    }))
                    .collect();
                let path = cum[cum.len() - 1];
                km += path;
                if path < 600.0 {
                    continue;
                }
                let mut j = 0;
                for i in 0..q.len() {
                    while j + 1 < q.len() && cum[j] - cum[i] < 1000.0 {
                        j += 1;
                    }
                    if cum[j] - cum[i] >= 900.0 {
                        wind.push((cum[j] - cum[i]) / arc_km(q[i], q[j]).max(1.0));
                    }
                }
                let mut turned = 0.0;
                for i in 1..q.len() - 1 {
                    let a = tangent(q[i], sub(q[i], q[i - 1]));
                    let b = tangent(q[i], sub(q[i + 1], q[i]));
                    if len(a) > 0.0 && len(b) > 0.0 {
                        turned += (dot(a, b) / len(a) / len(b))
                            .clamp(-1.0, 1.0)
                            .acos()
                            .to_degrees();
                    }
                }
                turn_k.push(turned / path * 1000.0);
            }
        }
        let mut segs: HashMap<(u32, u32), Vec<F3>> = HashMap::new();
        let mut steps_of: HashMap<(u32, u32), (Vec<F3>, u8, u8)> = HashMap::new();
        for c in &h.ridges_at[t] {
            if c.step {
                steps_of
                    .entry((c.ridge, c.seg))
                    .or_insert_with(|| (Vec::new(), c.a, c.b))
                    .0
                    .push(f(c.at));
            } else {
                segs.entry((c.ridge, c.seg)).or_default().push(f(c.at));
            }
        }
        for pts in segs.values() {
            let q = runs_of(pts)
                .into_iter()
                .max_by_key(Vec::len)
                .unwrap_or_default();
            let path: f64 = q.windows(2).map(|w| arc_km(w[0], w[1])).sum();
            // (A crest stands for half a cell on each side.)
            seg_km.push(path + CELL_KM as f64 / 2.0);
            if q.len() >= 3 {
                let pole = unit(cross(q[0], q[q.len() - 1]));
                let most = q.iter().map(|&x| dot(x, pole).abs()).fold(0.0, f64::max);
                stray.push(most.asin() * RADIUS_KM as f64);
            }
        }
        for (pts, a, b) in steps_of.values() {
            let q = runs_of(pts)
                .into_iter()
                .max_by_key(Vec::len)
                .unwrap_or_default();
            if q.len() < 2 {
                continue;
            }
            let x = q[q.len() / 2];
            let along = tangent(x, sub(q[q.len() - 1], q[0]));
            let rel = sub(
                turn(h.motion[t][*b as usize].omega),
                turn(h.motion[t][*a as usize].omega),
            );
            let v = tangent(x, cross(rel, x));
            if len(along) > 0.0 && len(v) > 0.0 {
                angle.push(
                    (dot(along, v).abs() / len(along) / len(v))
                        .clamp(0.0, 1.0)
                        .acos()
                        .to_degrees(),
                );
            }
        }
    }
    let n = steps.len().max(1) as f64;
    let share = |v: &[f64], cut: f64| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().filter(|&&x| x > cut).count() as f64 / v.len() as f64
        }
    };
    json!({
        "fosse_km_par_lecture": r1(km / n),
        "fosse_sinuosite_1000km_mediane": (median(wind.clone()) * 1000.0).round() / 1000.0,
        "fosse_sinuosite_part_au_dela_de_1_3": (share(&wind, 1.3) * 1000.0).round() / 1000.0,
        "fosse_virage_degres_par_1000km_median": r1(median(turn_k)),
        "dorsale_segment_km_median": r1(median(seg_km.clone())),
        "dorsale_segments_de_100km_au_plus": ((1.0 - share(&seg_km, 100.0)) * 1000.0).round() / 1000.0,
        "dorsale_segment_ecart_a_la_droite_km_median": r1(median(stray)),
        "faille_angle_au_mouvement_degres_median": r1(median(angle.clone())),
        "faille_angle_au_dela_de_20_degres": (share(&angle, 20.0) * 1000.0).round() / 1000.0,
    })
}

/// One seed's steps as flat layers, for `tools/dynamique.py`.
fn write_frames(world: &Planet, dir: &str) {
    let h = &world.history;
    let sphere = &world.sphere;
    let last = h.last();
    std::fs::create_dir_all(dir).expect("the frames' folder");
    let (w, ht) = (1440_usize, 720_usize);
    let mut raster = Vec::with_capacity(w * ht * 4);
    for j in 0..ht {
        for i in 0..w {
            let lat = 900 - (j as i64 * 1800 + 900) / ht as i64;
            let lon = (i as i64 * 3600 + 1800) / w as i64 - 1800;
            let c = sphere.cell_of(from_lat_lon(lat, lon)) as u32;
            raster.extend_from_slice(&c.to_le_bytes());
        }
    }
    std::fs::write(format!("{dir}/raster.bin"), raster).expect("the raster");
    let mut hinges = Vec::new();
    let mut crests = Vec::new();
    let mut events = Vec::new();
    for t in 0..=last {
        let mut layer: Vec<u8> = Vec::with_capacity(CELLS * 9);
        layer.extend_from_slice(&h.plate[t]);
        layer.extend_from_slice(&h.class[t]);
        layer.extend_from_slice(&h.kind[t]);
        for c in 0..CELLS {
            layer.extend_from_slice(&h.thick_at[t][c].to_le_bytes());
        }
        for c in 0..CELLS {
            layer.extend_from_slice(&h.age[t][c].to_le_bytes());
        }
        for c in 0..CELLS {
            layer.extend_from_slice(&h.high_at[t][c].to_le_bytes());
        }
        std::fs::write(format!("{dir}/pas-{t:02}.bin"), layer).expect("a layer");
        let here: Vec<Value> = h.trenches_at[t]
            .iter()
            .map(|p| {
                let to = step(p.at, p.normal, 80);
                json!([
                    latitude(p.at),
                    longitude(p.at),
                    latitude(to),
                    longitude(to),
                    p.trench,
                    p.over,
                    p.under,
                    p.km,
                    p.slab_km,
                    p.pull,
                    format!("{:?}", p.birth),
                ])
            })
            .collect();
        hinges.push(Value::Array(here));
        // The ridges' crests (version 24): segments and steps (version
        // 26: last, the point 80 km along the normal, toward `b`).
        let here: Vec<Value> = h.ridges_at[t]
            .iter()
            .map(|r| {
                json!([
                    latitude(r.at),
                    longitude(r.at),
                    r.ridge,
                    r.seg,
                    u8::from(r.step),
                    r.a,
                    r.b,
                    format!("{:?}", r.birth),
                    latitude(step(r.at, r.normal, 80)),
                    longitude(step(r.at, r.normal, 80)),
                ])
            })
            .collect();
        crests.push(Value::Array(here));
        let here: Vec<Value> = h.journal[t]
            .iter()
            .map(|e| {
                json!([
                    format!("{:?}", e.what),
                    e.plate,
                    e.other,
                    latitude(e.at),
                    longitude(e.at)
                ])
            })
            .collect();
        events.push(Value::Array(here));
    }
    let motion: Vec<Value> = (0..=last)
        .map(|t| {
            Value::Array(
                h.motion[t]
                    .iter()
                    .map(|m| json!(m.omega))
                    .collect::<Vec<Value>>(),
            )
        })
        .collect();
    let centres: Vec<Value> = sphere
        .centre
        .iter()
        .map(|&v| json!([latitude(v), longitude(v)]))
        .collect();
    std::fs::write(
        format!("{dir}/lignes.json"),
        serde_json::to_string(
            &json!({"charnieres": hinges, "cretes": crests, "evenements": events, "tours": motion, "centres": centres, "cases": CELLS}),
        )
        .expect("json"),
    )
    .expect("the lines");
}
