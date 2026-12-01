//! What the forces and the motion cause (the rigid model): fronts that
//! give way and become trenches, trenches and ridges that die, ridges
//! laid square to their parting; continental crust that reaches a line it
//! cannot pass piles up or is scraped off; slabs that break; plates that
//! weld or vanish.

use super::*;

/// How fast two plates close across line `l` at its point `i`, µm a
/// year (the right plate toward the left; negative: they part).
pub(crate) fn closing(w: &Rigid, l: &Line, i: usize) -> i64 {
    let x = l.v[i].p;
    let rel = sub(
        w.plates[l.right as usize].omega,
        w.plates[l.left as usize].omega,
    );
    dot(velocity(rel, x), l.normal_at(i))
}

/// A change (a front giving way, a line dying) must hold this long, My.
const HOLDS_MY: i64 = 10;

/// A ridge is laid square again when its parting's pole has turned more
/// than 10° (cos, at [`ONE`]).
const TURNED_COS: i64 = 984_808;

/// A front gives way once this much of it fails, km (or half of it).
const FAILS_KM: i64 = 300;

/// A trench's line is born taut: straight through the floor that gave
/// way, bending only where the front bends more than this, km.
const TRENCH_TAUT_KM: i64 = 100;

/// A trench whose slab pulls less than this, ‰ of a whole old slab, on
/// the whole of its length, two steps running, dies.
const TRENCH_DIES: i64 = 100;

/// Plates part (or close) across a ridge (or a front) faster than this,
/// µm a year, two steps running, for it to change.
const PARTS_UM: i64 = 2_000;

/// Cut line `k` into runs where `flag` changes (a flag a point, for the
/// piece after it); returns the lines and their flags.
fn runs(w: &mut Rigid, k: usize, flag: &[bool]) -> Vec<(usize, bool)> {
    let n = flag.len();
    let mut cuts: Vec<usize> = (1..n - 1).filter(|&i| flag[i] != flag[i - 1]).collect();
    // A run of one piece at an end is not worth a node.
    cuts.retain(|&i| i >= 2 && i + 2 < n);
    let mut out = Vec::new();
    let mut first_flags = flag[0];
    for &i in cuts.iter().rev() {
        let (_, second) = w.net.split(k, i);
        out.push((second, flag[i]));
        first_flags = flag[0];
    }
    out.push((k, first_flags));
    out
}

pub(crate) fn before_motion(w: &mut Rigid) {
    let s = w.s;
    // Fronts pushed harder than they hold, two steps running, give way.
    for l in &mut w.net.lines {
        if l.kind != LineKind::Front {
            continue;
        }
        for v in &mut l.v {
            v.pressed = if v.load > 1000 {
                v.pressed.saturating_add(w.tick_my as u32)
            } else {
                0
            };
        }
    }
    let count = w.net.lines.len();
    for k in 0..count {
        if w.net.lines[k].kind != LineKind::Front {
            continue;
        }
        // The whole front gives way once a stretch of it fails: a
        // trench is born whole, between the front's two ends.
        let l = &w.net.lines[k];
        let failing: i64 = (0..l.v.len() - 1)
            .filter(|&i| i64::from(l.v[i].pressed) >= HOLDS_MY * TICKS_MY)
            .map(|i| arc_km(l.v[i].p, l.v[i + 1].p))
            .sum();
        if failing >= FAILS_KM.min(l.km() / 2) {
            born_of_front(w, k);
        }
    }
    // Trenches die where their plates part, or where the floor that comes
    // to them is too young to sink; ridges where their plates close
    // across them; fronts that open become ridges.
    let x_k = w.excess_k();
    for k in 0..w.net.lines.len() {
        let l = &w.net.lines[k];
        let n = l.v.len();
        let mean: i64 = (0..n).map(|i| closing(w, l, i)).sum::<i64>() / n as i64;
        let dying = match l.kind {
            // A trench lives while its slab pulls: it dies when its slab
            // has sunk away, broken off, or grown too young to sink.
            LineKind::Trench => {
                let pull: i64 = l
                    .v
                    .iter()
                    .map(|v| forces::slab_net(s, i64::from(v.slab_age), i64::from(v.slab_km), x_k))
                    .sum::<i64>()
                    / n as i64;
                pull < TRENCH_DIES
            }
            LineKind::Ridge => mean > PARTS_UM,
            LineKind::Front => mean < -PARTS_UM,
            LineKind::Collision => false,
        };
        let l = &mut w.net.lines[k];
        l.dying = if dying {
            l.dying.saturating_add(w.tick_my as u32)
        } else {
            0
        };
        // A ridge is one while its plates part, a front while they do not:
        // the motion decides at once. A trench lives on its slab.
        let holds = if l.kind == LineKind::Trench {
            HOLDS_MY * TICKS_MY
        } else {
            1
        };
        if i64::from(l.dying) >= holds {
            l.dying = 0;
            match l.kind {
                LineKind::Trench => {
                    l.kind = LineKind::Front;
                    w.log.trenches_died_parted += 1;
                }
                LineKind::Ridge => {
                    l.kind = LineKind::Front;
                    w.log.ridges_died += 1;
                    super::probe::with(|t| t.flips += 1);
                }
                LineKind::Front => {
                    l.kind = LineKind::Ridge;
                    l.squared = false;
                    w.log.ridges_born += 1;
                    super::probe::with(|t| t.flips += 1);
                }
                LineKind::Collision => {}
            }
            for v in &mut l.v {
                v.pressed = 0;
                v.corner = false;
                v.transform = false;
            }
        }
    }
    // Ridges laid square to their parting.
    for k in 0..w.net.lines.len() {
        let l = &w.net.lines[k];
        if l.kind != LineKind::Ridge {
            continue;
        }
        let rel = sub(
            w.plates[l.left as usize].omega,
            w.plates[l.right as usize].omega,
        );
        if norm(rel) < 3 * PARTS_UM / 2 {
            continue;
        }
        // Laid again when the parting has turned (a ridge reorganises by
        // small jumps as its plates' motion changes).
        let pole = normalize(rel);
        if l.squared && dot(pole, l.pole) >= TURNED_COS {
            continue;
        }
        // A staircase already laid is straightened past its steps first,
        // never stepped again.
        let tol = if l.squared || l.v.iter().any(|v| v.transform) {
            square::RESQUARE_KM
        } else {
            square::TAUT_KM
        };
        let pts: Vec<V3> = l.v.iter().map(|v| v.p).collect();
        let v = square::squared(&pts, pole, tol);
        motion::reshape(w, k, v);
        w.net.lines[k].squared = true;
        w.net.lines[k].pole = pole;
        w.log.ridges_squared += 1;
        super::probe::with(|t| t.squared += 1);
    }
    w.net.thin();
    w.net.join();
    let _ = s;
}

/// A front's run gave way: a trench is born along it, whole, the older
/// floor sinking (an ocean under a continent), its line taut.
fn born_of_front(w: &mut Rigid, k: usize) {
    let l = &w.net.lines[k];
    let mid_i = l.v.len() / 2;
    let x = l.v[mid_i].p;
    let n = l.normal_at(mid_i);
    let (lc, la) = w.crust_at(l.left, step(x, n, 40));
    let (rc, ra) = w.crust_at(l.right, step(x, scale(n, -ONE), 40));
    let sinks_left = match (lc == OCEAN, rc == OCEAN) {
        (false, false) => return,
        (true, false) => true,
        (false, true) => false,
        (true, true) => la >= ra,
    };
    let age = if sinks_left { la } else { ra };
    // Floor sinks where its edge, bent as deep as the plate is thick,
    // weighs more than its crust floats.
    if forces::slab_kg_m(age, forces::plate_m(age) / 1000, w.excess_k()) <= 0 {
        return;
    }
    let pts: Vec<V3> = l.v.iter().map(|v| v.p).collect();
    let keep = square::taut(&pts, TRENCH_TAUT_KM);
    if super::probe::on() {
        let kept: Vec<V3> = keep.iter().map(|&i| pts[i]).collect();
        let (a, b) = (super::probe::turns(&pts), super::probe::turns(&kept));
        super::probe::with(|t| {
            t.born_corners[0] += a.iter().filter(|&&x| x > 30.0).count() as u32;
            t.born_corners[1] += b.iter().filter(|&&x| x > 30.0).count() as u32;
            t.born_turn[0] += a.iter().sum::<f64>();
            t.born_turn[1] += b.iter().sum::<f64>();
            t.born_km += arc_km(pts[0], pts[pts.len() - 1]);
        });
    }
    let v: Vec<Vx> = keep.iter().map(|&i| Vx::at(pts[i])).collect();
    motion::reshape(w, k, v);
    let l = &mut w.net.lines[k];
    l.kind = LineKind::Trench;
    l.sinks_left = sinks_left;
    l.born = w.t;
    l.dying = 0;
    for v in &mut l.v {
        // The edge hangs as long as the plate is thick.
        v.slab_km = (forces::plate_m(age) / 1000) as i32;
        v.slab_age = age as i32;
        v.pressed = 0;
    }
    w.log.trenches_born_front += 1;
}

/// Continental crust swallowed past a hinge breaks its slab off beyond
/// this, km² a km of trench (version 18 of the grid model: 400 km of a
/// whole crust).
const CRUST_FLOATS: i64 = super::super::forces::CRUST_FLOATS_KM2;

/// A pile of crust thicker than this flows out at its base, tenths of a
/// km (60 km: twice a continent's crust and more).
const FLOWS: u16 = 600;

pub(crate) fn after_motion(w: &mut Rigid) {
    let mut ck = std::time::Instant::now();
    w.relabel();
    // The plates' cells are read from the lines alone: read again only
    // if the lines changed since.
    let drawn = |net: &Net| -> Vec<(u8, u8, Vec<V3>)> {
        net.lines
            .iter()
            .map(|l| (l.left, l.right, l.v.iter().map(|v| v.p).collect()))
            .collect()
    };
    let before = drawn(&w.net);
    super::probe::clock(14, &mut ck);
    let sphere = w.sphere;
    // Columns that left their plate's face.
    let now_ago = w.record_ago();
    let w_ = &*w;
    let moved: Vec<(usize, u8, V3)> = super::par::runs(w_.carried.cols.len(), |r| {
        let mut out = Vec::new();
        for i in r {
            let c = &w_.carried.cols[i];
            if !c.alive {
                continue;
            }
            let f = &w_.carried.frames[c.frame as usize];
            let x = normalize(apply(&f.rot, sphere.centre[c.at as usize]));
            // Far from any line (its cell and the cells around all its
            // plate's) a column has not left its face.
            let cell = sphere.cell_of(x);
            if w_.plate[cell] == f.plate
                && sphere.links[cell]
                    .iter()
                    .all(|&(n, _)| w_.plate[n as usize] == f.plate)
            {
                continue;
            }
            let q = plate_at(sphere, &w_.net, &w_.index, &w_.plate, x);
            if q == f.plate {
                continue;
            }
            // A column stands for its whole cell: it has left only when
            // no part of its cell (halfway to each neighbour) is on its
            // plate.
            let part_in = sphere.links[c.at as usize].iter().any(|&(n, _)| {
                let y = normalize(apply(
                    &f.rot,
                    mid(sphere.centre[c.at as usize], sphere.centre[n as usize]),
                ));
                plate_at(sphere, &w_.net, &w_.index, &w_.plate, y) == f.plate
            });
            if !part_in {
                out.push((i, q, x));
            }
        }
        out
    })
    .into_iter()
    .flatten()
    .collect();
    super::probe::clock(15, &mut ck);
    for (i, q, x) in moved {
        let col = w.carried.cols[i];
        w.carried.kill_col(i);
        if q == NONE {
            continue;
        }
        // Crust of the riding plate that its trench came over: the back-arc
        // shortened, and its crust thickens behind the trench.
        let p = w.carried.frames[col.frame as usize].plate;
        if shortens(w, p, q, x, &col) {
            continue;
        }
        if col.rock.class == OCEAN {
            continue;
        }
        // Crust that cannot sink: on the trench it reached, it counts
        // against the slab; it piles on the crust across, or is scraped
        // onto the plate across.
        let thick_crust = col.rock.class == CONTINENT && col.rock.thick >= 250;
        if thick_crust {
            hinge_takes(w, col.frame, q, x, i64::from(col.area));
        }
        let near = nearest_col(w, q, x, 250);
        if let Some(j) = near {
            let add = i64::from(col.rock.thick) * i64::from(col.area)
                / i64::from(w.carried.cols[j].area.max(1));
            let r = &mut w.carried.cols[j].rock;
            r.thick = (i64::from(r.thick) + add).min(i64::from(u16::MAX)) as u16;
            r.orogeny = now_ago;
            r.margins |= SUTURE;
            w.log.piled_cols += 1;
        } else {
            let home = w.plates[q as usize].home;
            let y = apply(&w.carried.frames[home as usize].back, x);
            let mut rock = col.rock;
            rock.margins |= ACCRETED;
            w.carried.add_col(Col {
                frame: home,
                at: sphere.cell_of(y) as u32,
                rock,
                stamp: w.tick,
                formed: col.formed,
                id: 0,
                area: col.area,
                alive: true,
                spare_km3: 0,
            });
            w.log.accreted_cols += 1;
        }
    }
    // Trench points that took continental crust are a collision.
    let count = w.net.lines.len();
    for k in 0..count {
        if w.net.lines[k].kind != LineKind::Trench {
            continue;
        }
        let flag: Vec<bool> = w.net.lines[k].v.iter().map(|v| v.crust_in > 0).collect();
        if !flag.iter().any(|&f| f) {
            continue;
        }
        for (j, hit) in runs(w, k, &flag) {
            if hit {
                w.net.lines[j].kind = LineKind::Collision;
                w.log.collisions += 1;
            }
        }
    }
    let v0 = super::probe::land_km3(w);
    super::probe::clock(7, &mut ck);
    flow(w);
    super::probe::clock(16, &mut ck);
    let v1 = super::probe::land_km3(w);
    super::probe::with(|t| t.land_phase[5] += v1 - v0);
    welds(w);
    vanish(w);
    prune(w);
    w.net.join();
    super::probe::clock(7, &mut ck);
    if drawn(&w.net) != before {
        w.relabel();
    }
    super::probe::clock(17, &mut ck);
}

/// The shares a shortened column's crust is laid in, across its band.
const SHARES: i64 = 3;

/// Behind a trench that comes forward over its riding plate `p` (the
/// back-arc shortening, [`motion::slabs`]), the riding plate's crust that
/// the trench came over is not swallowed: the plate shortens, its crust
/// is pushed together and thickens behind the arc (the Andes: some
/// 300 km of shortening over the last 50 My, a crust thickened to 70 km,
/// Isacks 1988; Allmendinger et al. 1997). The column's crust, all of it,
/// is laid on `p` over the band where shortening gathers, the arc's hot,
/// weak lithosphere and the belt behind it: from [`motion::ARC_KM`] less
/// [`motion::ARC_BAND_KM`] to as much beyond (decided by us), in equal
/// shares. Whether `x` lies across a trench that `p` rides over `q`, and
/// the crust laid if so.
fn shortens(w: &mut Rigid, p: u8, q: u8, x: V3, col: &Col) -> bool {
    if p == NONE {
        return false;
    }
    let mut best: Option<(i64, usize, usize)> = None;
    for (k, l) in w.net.lines.iter().enumerate() {
        if !matches!(l.kind, LineKind::Trench | LineKind::Collision)
            || l.riding() != p
            || l.sinking() != q
        {
            continue;
        }
        for (i, v) in l.v.iter().enumerate() {
            let d = arc_km(v.p, x);
            if d < 300 && best.is_none_or(|(b, _, _)| d < b) {
                best = Some((d, k, i));
            }
        }
    }
    let Some((_, k, i)) = best else {
        return false;
    };
    let l = &w.net.lines[k];
    let n = l.normal_at(i);
    // Toward the riding plate.
    let back = if l.sinks_left { scale(n, -ONE) } else { n };
    let at = l.v[i].p;
    let km3 = i64::from(col.rock.thick) * i64::from(col.area) / 10 + col.spare_km3;
    let (near, far) = (
        motion::ARC_KM - motion::ARC_BAND_KM,
        motion::ARC_KM + motion::ARC_BAND_KM,
    );
    for j in 0..SHARES {
        let d = near + (far - near) * (2 * j + 1) / (2 * SHARES);
        let share = km3 * (j + 1) / SHARES - km3 * j / SHARES;
        motion::lay(w, p, step(at, back, d), share);
    }
    w.log.shortened_cols += 1;
    super::probe::with(|t| t.shortened_km3 += km3);
    true
}

/// The trench between the column's plate and `q` nearest `x` takes the
/// crust: past what floats, its slab breaks off.
fn hinge_takes(w: &mut Rigid, frame: u32, q: u8, x: V3, km2: i64) {
    let p = w.carried.frames[frame as usize].plate;
    let mut best: Option<(i64, usize, usize)> = None;
    for (k, l) in w.net.lines.iter().enumerate() {
        if !matches!(l.kind, LineKind::Trench | LineKind::Collision) || !l.has(p) || !l.has(q) {
            continue;
        }
        for (i, v) in l.v.iter().enumerate() {
            let d = arc_km(v.p, x);
            if d < 300 && best.is_none_or(|(b, _, _)| d < b) {
                best = Some((d, k, i));
            }
        }
    }
    if let Some((_, k, i)) = best {
        let v = &mut w.net.lines[k].v[i];
        v.crust_in += (km2 / SEG_MAX_KM) as i32;
        if i64::from(v.crust_in) > CRUST_FLOATS && v.slab_km > 0 {
            v.slab_km = 0;
            w.log.slabs_broken += 1;
        }
    }
}

/// The continental column of plate `q` nearest `x`, within `reach` km.
fn nearest_col(w: &Rigid, q: u8, x: V3, reach: i64) -> Option<usize> {
    let sphere = w.sphere;
    let mut best: Option<(i64, usize)> = None;
    for &f in &w.carried.of_plate[q as usize] {
        let fr = &w.carried.frames[f as usize];
        let y = apply(&fr.back, x);
        let c = sphere.cell_of(y);
        for &n in &w.rings[c] {
            if let Some(&i) = w.carried.slot.get(&slot_key(f, n)) {
                let col = &w.carried.cols[i as usize];
                if !col.alive || col.rock.class == OCEAN {
                    continue;
                }
                let d = km_between(sphere.centre[n as usize], y);
                if d <= reach && best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, i as usize));
                }
            }
        }
    }
    best.map(|(_, i)| i)
}

/// A pile thicker than [`FLOWS`] spreads a quarter of its excess to the
/// thinner crust around it in its frame, each neighbour taking as much
/// as it is thinner: its hot lower crust flows down the pressure its
/// weight makes (Bird 1991), whatever the crust beside it is. Crust that
/// grows past [`motion::FLOATS_THICK`] so is continental. (Only to
/// continental neighbours before: an arc's pile, a cell wide on ocean
/// floor, never spread, and grew past 200 km.)
fn flow(w: &mut Rigid) {
    let sphere = w.sphere;
    let thick: Vec<usize> = (0..w.carried.cols.len())
        .filter(|&i| {
            w.carried.cols[i].alive
                && w.carried.cols[i].rock.class != OCEAN
                && w.carried.cols[i].rock.thick > FLOWS
        })
        .collect();
    for i in thick {
        let (f, at, h) = (
            w.carried.cols[i].frame,
            w.carried.cols[i].at,
            i64::from(w.carried.cols[i].rock.thick),
        );
        let around: Vec<(usize, i64)> = sphere.links[at as usize]
            .iter()
            .filter_map(|&(n, _)| w.carried.slot.get(&slot_key(f, n)).map(|&j| j as usize))
            .filter(|&j| w.carried.cols[j].alive)
            .map(|j| (j, h - i64::from(w.carried.cols[j].rock.thick)))
            .filter(|&(_, d)| d > 0)
            .collect();
        let drop: i64 = around.iter().map(|&(_, d)| d).sum();
        if drop == 0 {
            continue;
        }
        let area_i = i64::from(w.carried.cols[i].area.max(1));
        let give = (h - i64::from(FLOWS)) / 4;
        let mut given = 0;
        for (j, d) in around {
            // Volume kept: tenths over this column's area, laid over the
            // neighbour's.
            let part = give * d / drop;
            if part == 0 {
                continue;
            }
            let area_j = i64::from(w.carried.cols[j].area.max(1));
            let r = &mut w.carried.cols[j].rock;
            r.thick = (i64::from(r.thick) + part * area_i / area_j).min(i64::from(u16::MAX)) as u16;
            if r.thick >= motion::FLOATS_THICK && r.class == OCEAN {
                r.class = CONTINENT;
            }
            given += part;
        }
        let r = &mut w.carried.cols[i].rock;
        r.thick = (i64::from(r.thick) - given).max(0) as u16;
    }
}

/// Weld two plates into one: `gone`'s lines and frames go to `keep`,
/// the lines between them become a suture inside `keep`.
pub(crate) fn weld(w: &mut Rigid, keep: u8, gone: u8) {
    for f in &mut w.carried.frames {
        if f.plate == gone {
            f.plate = keep;
        }
    }
    w.net.rename(gone, keep);
    w.net.prune();
    let pl = &mut w.plates[gone as usize];
    pl.alive = false;
    pl.died = w.t;
    pl.km2 = 0;
}

/// Two plates whose only meeting is a collision that has stopped weld.
fn welds(w: &mut Rigid) {
    let mut pairs: Vec<(u8, u8)> = Vec::new();
    for l in &w.net.lines {
        if l.kind == LineKind::Collision {
            let pair = (l.left.min(l.right), l.left.max(l.right));
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    for (a, b) in pairs {
        let between: Vec<&Line> = w
            .net
            .lines
            .iter()
            .filter(|l| l.has(a) && l.has(b))
            .collect();
        let all_stopped = between.iter().all(|l| {
            l.kind == LineKind::Collision
                && l.v.iter().all(|v| v.slab_km == 0)
                && (0..l.v.len()).all(|i| closing(w, l, i).abs() < 1_000)
        });
        if all_stopped {
            let (keep, gone) = if w.plates[a as usize].km2 >= w.plates[b as usize].km2 {
                (a, b)
            } else {
                (b, a)
            };
            weld(w, keep, gone);
            w.log.welds += 1;
        }
    }
}

/// A plate whose face has no area left has sunk whole: the plate it sank
/// under takes its place.
fn vanish(w: &mut Rigid) {
    let mut km2 = [0_i64; MAXP];
    for c in 0..CELLS {
        if w.plate[c] != NONE {
            km2[w.plate[c] as usize] += i64::from(w.sphere.area_km2[c]);
        }
    }
    for p in 0..MAXP {
        if !w.plates[p].alive || km2[p] > 0 {
            continue;
        }
        let p = p as u8;
        // The neighbour it sinks under, else the one it shares most line with.
        let mut by: [i64; MAXP] = [0; MAXP];
        for l in &w.net.lines {
            if !l.has(p) {
                continue;
            }
            let other = if l.left == p { l.right } else { l.left };
            let weight = if matches!(l.kind, LineKind::Trench) && l.sinking() == p {
                10
            } else {
                1
            };
            by[other as usize] += l.km() * weight;
        }
        if let Some(q) = (0..MAXP).filter(|&q| by[q] > 0).max_by_key(|&q| (by[q], q)) {
            weld(w, q as u8, p);
            w.log.plates_swallowed += 1;
        }
    }
}

/// What no plate shows is kept: new floor goes only where it sinks (a
/// column under a trench) or onto its lattice ([`Carried::fossilize`]);
/// a triangle no cell centre of its plate sees is not gone (a thin
/// ribbon at a fast ridge).
fn prune(w: &mut Rigid) {
    let sphere = w.sphere;
    for k in 0..w.carried.tris.len() {
        let t = w.carried.tris[k];
        if !t.alive {
            continue;
        }
        let f = &w.carried.frames[t.frame as usize];
        let seen = t.p.iter().any(|&y| {
            let x = normalize(apply(&f.rot, y));
            w.plate[sphere.cell_of(x)] == f.plate
        });
        let tri = &mut w.carried.tris[k];
        tri.unseen = if seen {
            0
        } else {
            tri.unseen.saturating_add(1)
        };
    }
    w.carried.tris.retain(|t| t.alive);
    if w.carried.cols.iter().filter(|c| !c.alive).count() * 4 > w.carried.cols.len() {
        w.carried.cols.retain(|c| c.alive);
        w.carried.slot.clear();
        for (i, c) in w.carried.cols.iter().enumerate() {
            w.carried.slot.insert(slot_key(c.frame, c.at), i as u32);
        }
    }
}
