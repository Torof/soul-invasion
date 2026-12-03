//! A plate torn in two (the rigid model). Each recorded step, a plate
//! that carries a continent is tried along straight cuts through the
//! warmest places under its continent, in twelve directions: if its two
//! sides, cut apart, would part (each turned by its own forces against
//! its own drag), the force that holds them together is the parting
//! speed times the drag of the smaller side; it is borne by the
//! lithosphere along the cut, which holds what a front holds
//! ([`forces::holds`]) where it is ocean, and that over the crust's
//! weakness ([`super::super::rifts::weak`]: a warm mantle, a suture, young
//! crust) where it is continent. Where the force passes what the cut
//! holds, the plate tears there: the cut, a great circle's arc from edge
//! to edge, becomes a ridge between the plate and a new one. What the
//! plate carried goes with the side it lies on; what lies across the cut
//! (a cell of the lattice) goes with both, so that each side's crust ends
//! at the cut itself, the face showing only its own side: the new coast
//! is the cut, not the lattice.

use super::*;

/// The directions tried at each place (every 15°).
const DIRECTIONS: i64 = 12;
/// The places tried on a plate: the warmest under its continent, this
/// far apart, km.
const SPOTS: usize = 6;
const SPOTS_APART_KM: i64 = 800;
/// A side smaller than this is no plate, km² (the lattice's grain: some
/// two hundred cells).
const SIDE_MIN_KM2: i64 = 2_000_000;
/// What lies this near the cut goes with both sides, km (a cell and a
/// half: every cell the cut crosses).
const STRADDLE_KM: i64 = 140;

/// One cut tried: its place, its direction, and how hard it is pulled,
/// ‰ of what it holds.
struct Cut {
    spot: V3,
    dir: V3,
    stress: i64,
}

pub(crate) fn rifts(w: &mut Rigid) {
    let x_k = w.excess_k();
    let erfinv = erfinv_micro(MECHANICAL_C * 1_000_000 / (MANTLE_K + x_k).max(MECHANICAL_C + 1));
    let opening = super::ductile::Opening::new(erfinv, MANTLE_K + x_k);
    for p in 0..MAXP {
        let pl = w.plates[p];
        if !pl.alive || pl.cont_km2 < SIDE_MIN_KM2 || pl.km2 < 2 * SIDE_MIN_KM2 {
            continue;
        }
        let best = best_cut(w, p as u8, &opening);
        if std::env::var_os("RIGID_DEBUG").is_some()
            && let Some(c) = &best
        {
            eprintln!(
                "  rift? plate {p} stress {} at {},{}",
                c.stress,
                latitude(c.spot),
                longitude(c.spot)
            );
        }
        if let Some(cut) =
            best.filter(|c| c.stress >= 1000 && std::env::var_os("X_NORIFT").is_none())
        {
            tear(w, p as u8, &cut, LineKind::Ridge);
        }
    }
}

/// The side of the great circle through `spot` along `dir` that `x` is
/// on: true on the side `cross(spot, dir)` points to.
fn side_b(nrm: V3, x: V3) -> bool {
    dot_exact(nrm, x) > 0
}

fn best_cut(w: &Rigid, p: u8, opening: &super::ductile::Opening) -> Option<Cut> {
    let sphere = w.sphere;
    // The warmest places under the plate's continent.
    let mut warm: Vec<usize> = (0..CELLS)
        .filter(|&c| w.plate[c] == p && w.class[c] != OCEAN)
        .collect();
    warm.sort_by_key(|&c| (std::cmp::Reverse(w.heat[c]), c));
    let mut spots: Vec<V3> = Vec::new();
    for c in warm {
        let x = sphere.centre[c];
        if spots.iter().all(|&y| km_between(x, y) > SPOTS_APART_KM) {
            spots.push(x);
            if spots.len() == SPOTS {
                break;
            }
        }
    }
    let cells: Vec<usize> = (0..CELLS).filter(|&c| w.plate[c] == p).collect();
    let mut best: Option<Cut> = None;
    for &spot in &spots {
        let e1 = east_at(spot);
        let e2 = north_at(spot, e1);
        for k in 0..DIRECTIONS {
            let (sin, cos) = sin_cos_15(k);
            let dir = normalize(add(scale(e1, cos), scale(e2, sin)));
            let nrm = normalize(cross(spot, dir));
            let stress = stress_of(w, p, &cells, spot, nrm, opening);
            if best.as_ref().is_none_or(|b| stress > b.stress) {
                best = Some(Cut { spot, dir, stress });
            }
        }
    }
    best
}

/// sin and cos of `k` × 15°, at [`ONE`].
fn sin_cos_15(k: i64) -> (i64, i64) {
    const S: [i64; 12] = [
        0, 258_819, 500_000, 707_107, 866_025, 965_926, 1_000_000, 965_926, 866_025, 707_107,
        500_000, 258_819,
    ];
    let k = k.rem_euclid(12) as usize;
    let c = if k <= 6 {
        S[(k + 6) % 12]
    } else {
        -S[(k + 6) % 12]
    };
    (S[k], c)
}

/// How hard the cut through `spot` (its great circle's normal `nrm`)
/// is pulled, ‰ of what it holds.
fn stress_of(
    w: &Rigid,
    p: u8,
    cells: &[usize],
    spot: V3,
    nrm: V3,
    opening: &super::ductile::Opening,
) -> i64 {
    let s = w.s;
    let sphere = w.sphere;
    let one = i128::from(ONE);
    let mut drag = [[[0_i128; 3]; 3]; 2];
    let mut tq = [[0_i128; 3]; 2];
    let mut km2 = [0_i64; 2];
    let mut held: i128 = 0;
    let mut cut_km: i64 = 0;
    // How near the circle a cell's centre must be to lie on the cut.
    let near = i128::from(ONE) * 46 / i128::from(RADIUS_KM);
    for &c in cells {
        let x = sphere.centre[c];
        let b = usize::from(side_b(nrm, x));
        let a = i128::from(sphere.area_km2[c]) * i128::from(forces::drag_of(s, w.class[c])) / 1000;
        for i in 0..3 {
            for j in 0..3 {
                let d = if i == j { one * one } else { 0 };
                drag[b][i][j] += a * (d - i128::from(x[i]) * i128::from(x[j])) / (one * one);
            }
        }
        km2[b] += i64::from(sphere.area_km2[c]);
        if i128::from(dot(nrm, x)).abs() <= near {
            // A cell on the cut: what its lithosphere holds over a cell's
            // width.
            cut_km += CELL_KM;
            held += i128::from(holds_at(w, c, opening)) * i128::from(CELL_KM);
        }
    }
    if km2[0] < SIDE_MIN_KM2 || km2[1] < SIDE_MIN_KM2 || cut_km == 0 {
        return 0;
    }
    for &(q, x, t) in &w.parts {
        if q != p {
            continue;
        }
        let b = usize::from(side_b(nrm, x));
        for i in 0..3 {
            tq[b][i] += t[i];
        }
    }
    // The smaller side, held to the plate's motion: the force across the
    // cut is what its own forces would add to its drag at the plate's
    // turn — its speed away from the cut if it were free, beyond the
    // plate's, times its drag.
    let small = usize::from(km2[1] < km2[0]);
    let Some(free) = solve3(drag[small], tq[small]) else {
        return 0;
    };
    let whole = w.plates[p as usize].omega;
    let away = if small == 1 { nrm } else { scale(nrm, -ONE) };
    let opening = dot(velocity(sub(free, whole), spot), away);
    if opening <= 0 {
        return 0;
    }
    let area = (drag[small][0][0] + drag[small][1][1] + drag[small][2][2]) / 2;
    let force = i128::from(opening) * area;
    (force * 1000 / held.max(1)).min(i128::from(i64::MAX)) as i64
}

/// What the lithosphere at cell `c` holds against a pull across it, a km
/// (in the forces' units): its strength envelope over the mantle as it is
/// (step R5 of the rigid plan, 3 December 2026; [`super::ductile::
/// Opening`]): the ocean's floor by its age, a continent by its crust's
/// thickness. (Before: a front's hold for the floor, a whole slab's pull
/// for a cold continent's crust, over a written weakness: warm mantle,
/// suture, young crust; and both over the mantle's written strength.)
fn holds_at(w: &Rigid, c: usize, opening: &super::ductile::Opening) -> i64 {
    let s = w.s;
    let whole = forces::slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0).max(1);
    let kg_m = if w.class[c] == OCEAN {
        opening.ocean_kg_m(w.age[c].max(1))
    } else {
        let thick = match w.shown[c] {
            Shown::Col(i) => i64::from(w.carried.cols[i].rock.thick),
            _ => i64::from(CONTINENT_THICK),
        };
        opening.land_kg_m(thick)
    };
    (i128::from(forces::slab_full(s)) * i128::from(kg_m) / i128::from(whole)) as i64
}

/// The nearest crossing of the arc from `from` along `dir` with a line of
/// plate `p`: the line, its segment, the point.
fn exit(w: &Rigid, p: u8, from: V3, dir: V3) -> Option<(usize, usize, V3)> {
    let mut a = from;
    for _ in 0..200 {
        let b = step(a, tangent_dir(a, from, dir), 100);
        let mut hit: Option<(i64, usize, usize, V3)> = None;
        for (k, l) in w.net.lines.iter().enumerate() {
            if l.left != p && l.right != p {
                continue;
            }
            for i in 0..l.v.len() - 1 {
                let (u, v) = (l.v[i].p, l.v[i + 1].p);
                if km_between(u, a) > 200 {
                    continue;
                }
                if crosses(a, b, u, v) {
                    let x = along(a, b, crossing_at(a, b, u, v));
                    let d = arc_km(a, x);
                    if hit.is_none_or(|h| d < h.0) {
                        hit = Some((d, k, i, x));
                    }
                }
            }
        }
        if let Some((_, k, i, x)) = hit {
            return Some((k, i, x));
        }
        a = b;
    }
    None
}

/// The direction along the great circle through `from` along `dir`, at
/// `a` on it.
fn tangent_dir(a: V3, from: V3, dir: V3) -> V3 {
    let nrm = cross(from, dir);
    normalize(cross(nrm, a))
}

/// Plate `p` torn along `cut`: a ridge (a rift) or a front (a STEP).
fn tear(w: &mut Rigid, p: u8, cut: &Cut, kind: LineKind) -> bool {
    let Some(q) = w.free_plate() else {
        return false;
    };
    let back = scale(cut.dir, -ONE);
    let (Some(e1), Some(e2)) = (exit(w, p, cut.spot, back), exit(w, p, cut.spot, cut.dir)) else {
        return false;
    };
    let nrm = normalize(cross(cut.spot, cut.dir));
    // The lines cut at the two ends (the later point first on a line cut
    // twice), each end a node.
    let mut ends = [(e1.0, e1.1, e1.2), (e2.0, e2.1, e2.2)];
    if ends[0].0 == ends[1].0 && ends[0].1 > ends[1].1 {
        ends.swap(0, 1);
    }
    let mut nodes = [0_u32; 2];
    let mut order = [1, 0];
    if ends[0].0 != ends[1].0 {
        order = [0, 1];
    }
    for &e in &order {
        let (k, i, x) = ends[e];
        let l = &mut w.net.lines[k];
        let mut v = Vx::between(&l.v[i], &l.v[i + 1]);
        v.p = x;
        l.v.insert(i + 1, v);
        let (node, _) = w.net.split(k, i + 1);
        nodes[e] = node;
    }
    // The cut: from the first end to the second, along the circle.
    let (a, b) = (
        w.net.nodes[nodes[0] as usize].p,
        w.net.nodes[nodes[1] as usize].p,
    );
    let mut pts = vec![Vx::at(a)];
    let steps = (arc_km(a, cut.spot) + arc_km(cut.spot, b)) / SEG_MAX_KM + 2;
    let total = arc_km(a, cut.spot) + arc_km(cut.spot, b);
    for j in 1..steps {
        let d = total * j / steps;
        let x = if d <= arc_km(a, cut.spot) {
            along(a, cut.spot, d * 1000 / arc_km(a, cut.spot).max(1))
        } else {
            let d2 = d - arc_km(a, cut.spot);
            along(cut.spot, b, d2 * 1000 / arc_km(cut.spot, b).max(1))
        };
        pts.push(Vx::at(x));
    }
    pts.push(Vx::at(b));
    // Which side is the new plate's: the side `nrm` points to.
    let probe = step(cut.spot, nrm, 50);
    let new_left = left_of(a, cut.spot, probe) && left_of(cut.spot, b, probe);
    let sides = if new_left { (q, p) } else { (p, q) };
    let k = w.net.add(kind, sides, (nodes[0], nodes[1]), pts, w.t);
    w.net.lines[k].squared = false;
    // The plate's other lines on the new side go to the new plate: its
    // edge followed from the cut's first end, on the new side, round to
    // its second end.
    let lines_of_p = |net: &Net, n: u32| -> Vec<usize> {
        (0..net.lines.len())
            .filter(|&kk| kk != k && (net.lines[kk].left == p || net.lines[kk].right == p))
            .filter(|&kk| net.lines[kk].a == n || net.lines[kk].b == n)
            .collect()
    };
    let next_pt = |l: &Line, n: u32| {
        if l.a == n {
            l.v[1].p
        } else {
            l.v[l.v.len() - 2].p
        }
    };
    let at_start = lines_of_p(&w.net, nodes[0]);
    let Some(&first) = at_start
        .iter()
        .find(|&&kk| side_b(nrm, next_pt(&w.net.lines[kk], nodes[0])) == side_b(nrm, probe))
    else {
        w.net.lines.remove(k);
        w.net.join();
        return false;
    };
    let mut walk = vec![first];
    let mut here = first;
    let mut node = if w.net.lines[first].a == nodes[0] {
        w.net.lines[first].b
    } else {
        w.net.lines[first].a
    };
    while node != nodes[1] && walk.len() < 500 {
        let Some(&nx) = lines_of_p(&w.net, node).iter().find(|&&kk| kk != here) else {
            break;
        };
        walk.push(nx);
        here = nx;
        node = if w.net.lines[nx].a == node {
            w.net.lines[nx].b
        } else {
            w.net.lines[nx].a
        };
    }
    if node != nodes[1] {
        if std::env::var_os("RIGID_DEBUG").is_some() {
            eprintln!("  tear abandoned: the edge does not close");
        }
        w.net.lines.remove(k);
        w.net.join();
        return false;
    }
    for &kk in &walk {
        let l = &mut w.net.lines[kk];
        if l.left == p {
            l.left = q;
        } else {
            l.right = q;
        }
    }
    // The cells of the new plate, as its lines now say.
    let old_plate = w.plate.clone();
    w.relabel();
    let on_b: Vec<bool> = (0..CELLS)
        .map(|c| old_plate[c] == p && w.plate[c] == q)
        .collect();
    let near_cut = |x: V3| {
        let off = i128::from(dot(nrm, x)).abs() * i128::from(RADIUS_KM) / i128::from(ONE);
        off <= i128::from(STRADDLE_KM)
            && km_between(x, cut.spot) <= arc_km(a, cut.spot).max(arc_km(b, cut.spot)) + STRADDLE_KM
    };
    let sphere = w.sphere;
    let home = hand_over(w, p, q, |x| on_b[sphere.cell_of(x)], near_cut);
    let old = w.plates[p as usize];
    w.plates[q as usize] = Plate {
        alive: true,
        omega: old.omega,
        stage: old.stage,
        home,
        born: w.t,
        km2: 0,
        cont_km2: 0,
        died: 0,
    };
    if kind == LineKind::Ridge {
        w.log.rifts += 1;
    } else {
        w.log.step_cuts += 1;
    }
    w.net.thin();
    w.look();
    if std::env::var_os("RIGID_DEBUG").is_some() {
        let mut cols = vec![0; MAXP];
        for c in &w.carried.cols {
            if c.alive {
                cols[w.carried.frames[c.frame as usize].plate as usize] += 1;
            }
        }
        let mut cells = vec![0; MAXP];
        let mut empty = vec![0; MAXP];
        for c in 0..CELLS {
            if w.plate[c] != NONE {
                cells[w.plate[c] as usize] += 1;
                if w.empty[c] {
                    empty[w.plate[c] as usize] += 1;
                }
            }
        }
        let onb = on_b.iter().filter(|&&b| b).count();
        eprintln!(
            "  tear {p}->{q}: on_b {onb} walk {} cols p {} q {} cells p {} q {} empty p {} q {} odd {}",
            walk.len(),
            cols[p as usize],
            cols[q as usize],
            cells[p as usize],
            cells[q as usize],
            empty[p as usize],
            empty[q as usize],
            w.odd
        );
    }
    true
}

/// A plate the size of two rifts' sides at least is cut at a tear's
/// stop (a STEP fault), km².
const STEP_MIN_KM2: i64 = 2 * SIDE_MIN_KM2;

/// The plates a tear stopped before a slab strong enough to tear them
/// ([`super::tear`]): each is cut by a front from the tear's stop into
/// the plate, square to its trench, a cut a step at most. The new front
/// slides as a fault; the part of the plate with its slab goes on
/// sinking, the part held by the collision stays. (The fault runs on with
/// the trench on the Earth; here it is drawn once, straight, and moves
/// with the plates as any line.)
pub(crate) fn steps(w: &mut Rigid) {
    let mut asked = std::mem::take(&mut w.steps);
    asked.sort_by_key(|s| s.0);
    asked.dedup_by_key(|s| s.0);
    for (p, x, into) in asked {
        let pl = w.plates[p as usize];
        if !pl.alive || pl.km2 < STEP_MIN_KM2 {
            continue;
        }
        let spot = step(x, into, 100);
        if w.plate[w.sphere.cell_of(spot)] != p {
            w.log.step_failed += 1;
            continue;
        }
        let cut = Cut {
            spot,
            dir: into,
            stress: 0,
        };
        if !tear(w, p, &cut, LineKind::Front) {
            w.log.step_failed += 1;
        }
    }
}

/// What plate `p` carries handed to plate `q`, torn from it: each thing
/// with its side (`goes`: whether a point now lies on `q`'s), both for what lies across
/// the cut (`near_cut`), so that each side's crust ends at the cut itself,
/// the face showing only its own side. Continental crust across the cut,
/// stretched to twice its width, is half as thick (decided by us: a
/// margin's β of 2). Returns `q`'s home frame.
pub(crate) fn hand_over(
    w: &mut Rigid,
    p: u8,
    q: u8,
    goes: impl Fn(V3) -> bool,
    near_cut: impl Fn(V3) -> bool,
) -> u32 {
    let sphere = w.sphere;
    let frames: Vec<u32> = (0..w.carried.frames.len() as u32)
        .filter(|&f| w.carried.frames[f as usize].plate == p)
        .collect();
    let mut twin = std::collections::HashMap::new();
    for &f in &frames {
        let rot = w.carried.frames[f as usize].rot;
        twin.insert(f, w.carried.frame(rot, q));
    }
    let ncols = w.carried.cols.len();
    for i in 0..ncols {
        let col = w.carried.cols[i];
        if !col.alive || !twin.contains_key(&col.frame) {
            continue;
        }
        let f = &w.carried.frames[col.frame as usize];
        let x = normalize(apply(&f.rot, sphere.centre[col.at as usize]));
        let on_new = goes(x);
        if near_cut(x) {
            let mut c2 = col;
            c2.frame = twin[&col.frame];
            if c2.rock.class != OCEAN {
                c2.rock.margins |= RIFT;
                c2.rock.thick /= 2;
                w.carried.cols[i].rock = c2.rock;
            }
            w.carried.add_col(c2);
        } else if on_new {
            w.carried.kill_col(i);
            let mut c2 = col;
            c2.frame = twin[&col.frame];
            w.carried.add_col(c2);
        }
    }
    let ntris = w.carried.tris.len();
    for i in 0..ntris {
        let t = w.carried.tris[i];
        if !t.alive || !twin.contains_key(&t.frame) {
            continue;
        }
        let f = &w.carried.frames[t.frame as usize];
        let g = normalize(apply(&f.rot, normalize(add(add(t.p[0], t.p[1]), t.p[2]))));
        let mut t2 = t;
        t2.frame = twin[&t.frame];
        if near_cut(g) {
            w.carried.tris.push(t2);
        } else if goes(g) {
            w.carried.tris[i] = t2;
        }
    }
    twin[&w.plates[p as usize].home]
}
