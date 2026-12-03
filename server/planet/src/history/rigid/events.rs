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

/// A trench's line is drawn taut through the floor that gave way,
/// bending only where the front bends more than this, km: a front laid
/// as a ridge's staircase is no hinge's line (its transforms would cross
/// as the hinge moves).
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
    // Fronts pushed harder than they hold bend their heavy floor down; a
    // run of it bent as deep as its plate is thick is a slab, the front
    // there a trench.
    bend_fronts(w);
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
            // A back-arc's ridge also dies when its plates no longer part
            // (the arc's tension has fallen: the rift is extinct), so that
            // its microplate can weld back.
            LineKind::Ridge => mean > PARTS_UM || (l.backarc() && mean > -PARTS_UM),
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
        // the motion decides at once. A trench lives on its slab; a
        // back-arc changes only once its change has held (a basin that
        // opened and shut at each step was the risk named by the study).
        let holds = if l.kind == LineKind::Trench || l.backarc() {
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
                    if l.backarc() {
                        w.log.backarc_flips += 1;
                    }
                    super::probe::with(|t| t.flips += 1);
                }
                LineKind::Front => {
                    l.kind = LineKind::Ridge;
                    l.squared = false;
                    if l.sutured {
                        w.log.sutures_rifted += 1;
                    }
                    l.sutured = false;
                    w.log.ridges_born += 1;
                    if l.backarc() {
                        w.log.backarc_flips += 1;
                    }
                    super::probe::with(|t| t.flips += 1);
                }
                LineKind::Collision => {}
            }
            for v in &mut l.v {
                v.pressed = 0;
                v.corner = false;
                v.transform = false;
                if l.kind != LineKind::Trench {
                    v.slab_km = 0;
                }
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

/// The side of front `l` whose floor would sink, and its age: the older
/// ocean floor (an ocean under a continent); none between continents.
fn sinking_side(w: &Rigid, l: &Line) -> Option<(bool, i64)> {
    let mid_i = l.v.len() / 2;
    let x = l.v[mid_i].p;
    let n = l.normal_at(mid_i);
    let (lc, la) = w.crust_at(l.left, step(x, n, 40));
    let (rc, ra) = w.crust_at(l.right, step(x, scale(n, -ONE), 40));
    let sinks_left = match (lc == OCEAN, rc == OCEAN) {
        (false, false) => return None,
        (true, false) => true,
        (false, true) => false,
        (true, true) => la >= ra,
    };
    Some((sinks_left, if sinks_left { la } else { ra }))
}

/// A front's floor bent down at a point over `ticks`, km: it goes down as
/// fast as its plates close while the front is pushed harder than it
/// holds (what converges goes down: Gurnis et al. 2004; Hall et al.
/// 2003), and comes back up as a slab drains (`drain`, µm a year) when it
/// is not.
pub(crate) fn bent_km(km: i64, closing_um: i64, pushed: bool, drain_um: i64, ticks: i64) -> i64 {
    if pushed && closing_um > 0 {
        km + closing_um * ticks / (1000 * TICKS_MY)
    } else {
        (km - drain_um * ticks / (1000 * TICKS_MY)).max(0)
    }
}

/// A trench is born point by point (step R4 of the rigid plan, 3
/// December 2026; the tissue's law of 2 December): where a front is
/// pushed harder than it holds and its heavier floor's edge, bent as deep
/// as its plate is thick, weighs more than its crust floats, that floor
/// goes down as the plates close across the front; a run of it bent that
/// deep is a slab, and the front there a trench, its line drawn taut through it. The
/// slab then grows from what converges ([`motion::advance`]) and lives
/// while it pulls ([`TRENCH_DIES`]): a short push leaves a slab too short
/// to go on alone. (Before: a front that had failed over 300 km for 10 My
/// became a trench whole, drawn taut, with a slab as deep as its plate
/// is thick at once.)
fn bend_fronts(w: &mut Rigid) {
    let x_k = w.excess_k();
    let drain = motion::SLAB_DRAIN_UM * motion::sinking_milli(w.viscosity()) / 1000;
    let ticks = w.tick_my;
    let count = w.net.lines.len();
    for k in 0..count {
        let l = &w.net.lines[k];
        if l.kind != LineKind::Front {
            continue;
        }
        let Some((sinks_left, age)) = sinking_side(w, l) else {
            continue;
        };
        let deep = forces::plate_m(age) / 1000;
        // The edge, bent as deep as the plate is thick, must sink.
        if forces::slab_kg_m(age, deep, x_k) <= 0 {
            continue;
        }
        let close: Vec<i64> = (0..l.v.len()).map(|i| closing(w, l, i)).collect();
        // Closing: the right plate toward the left; the sinking plate
        // comes on as fast whichever side it is.
        let l = &mut w.net.lines[k];
        for (v, &c) in l.v.iter_mut().zip(&close) {
            let km = bent_km(i64::from(v.slab_km), c, v.load > 1000, drain, ticks);
            v.slab_km = km.min(SLAB_FULL_KM) as i32;
            if km > 0 {
                v.slab_age = age as i32;
            }
        }
        let flag: Vec<bool> = l.v.iter().map(|v| i64::from(v.slab_km) >= deep).collect();
        if !flag.iter().any(|&f| f) {
            continue;
        }
        for (j, hit) in runs(w, k, &flag) {
            if !hit {
                continue;
            }
            let pts: Vec<V3> = w.net.lines[j].v.iter().map(|v| v.p).collect();
            let keep = square::taut(&pts, TRENCH_TAUT_KM);
            let v: Vec<Vx> = keep.iter().map(|&i| w.net.lines[j].v[i]).collect();
            motion::reshape(w, j, v);
            let l = &mut w.net.lines[j];
            if l.sutured {
                w.log.sutures_subducted += 1;
            }
            l.sutured = false;
            l.fore = NONE;
            l.kind = LineKind::Trench;
            l.sinks_left = sinks_left;
            l.born = w.t;
            l.dying = 0;
            for v in &mut l.v {
                v.slab_km = v.slab_km.max(deep as i32);
                v.slab_age = age as i32;
                v.pressed = 0;
            }
            w.log.trenches_born_front += 1;
            if std::env::var_os("RIGID_DEBUG").is_some() {
                let l = &w.net.lines[j];
                eprintln!(
                    "  trench born my {} line {} plates {}/{} sinks_left {} km {} of front {} points {}",
                    i64::from(w.tick) / TICKS_MY,
                    l.name,
                    l.left,
                    l.right,
                    l.sinks_left,
                    l.km(),
                    k,
                    l.v.len()
                );
            }
        }
    }
}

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
        if col.rock.class == OCEAN {
            continue;
        }
        // Crust that cannot sink: on the trench it reached, it counts
        // against the slab; it piles on the crust across, or is scraped
        // onto the plate across.
        let thick_crust = col.rock.class == CONTINENT && col.rock.thick >= 250;
        if thick_crust {
            hinge_takes(
                w,
                col.frame,
                q,
                x,
                i64::from(col.area),
                i64::from(col.rock.thick),
            );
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
    collide(w);
    break_off(w);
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

/// The trench between the column's plate and `q` nearest `x` takes the
/// crust that came to it: its volume, `km2` × `thick` (tenths of a km),
/// spread over the trench's points within half the column's width of
/// `x` (the nearest at least), as a cross-section, km² a km of trench.
/// What it holds up of the slab is [`forces::held_net`].
fn hinge_takes(w: &mut Rigid, frame: u32, q: u8, x: V3, km2: i64, thick: i64) {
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
    let Some((_, k, nearest)) = best else {
        return;
    };
    let l = &w.net.lines[k];
    let m = l.v.len() - 1;
    let half = km2.max(1).isqrt() / 2;
    let along = |i: usize| {
        i64::midpoint(
            arc_km(l.v[i.saturating_sub(1)].p, l.v[i].p),
            arc_km(l.v[i].p, l.v[(i + 1).min(m)].p),
        )
        .max(1)
    };
    let mut at: Vec<usize> = (0..=m).filter(|&i| arc_km(l.v[i].p, x) <= half).collect();
    if !at.contains(&nearest) {
        at.push(nearest);
    }
    let km: i64 = at.iter().map(|&i| along(i)).sum();
    let add = (thick * km2 / 10 / km.max(1)) as i32;
    for i in at {
        let v = &mut w.net.lines[k].v[i];
        v.crust_in = v.crust_in.saturating_add(add);
    }
}

/// Trench points whose slab the swallowed crust holds up are a
/// collision: there the slab no longer pulls, and nothing more sinks
/// (Cloos 1993: crust light enough and thick enough stops a trench).
/// Where it holds the slab only in part (a thin arc, a small block),
/// the trench lives on, and the crust that came to it is scraped onto
/// the plate that rides (an accretion: the trench goes on behind it).
fn collide(w: &mut Rigid) {
    let (s, x_k) = (w.s, w.excess_k());
    let count = w.net.lines.len();
    for k in 0..count {
        if w.net.lines[k].kind != LineKind::Trench {
            continue;
        }
        let flag: Vec<bool> = w.net.lines[k]
            .v
            .iter()
            .map(|v| v.crust_in > 0 && forces::held_net(s, v, x_k) == 0)
            .collect();
        if !flag.iter().any(|&f| f) {
            continue;
        }
        for (j, hit) in runs(w, k, &flag) {
            if hit {
                w.net.lines[j].kind = LineKind::Collision;
                for v in &mut w.net.lines[j].v {
                    v.held = 0;
                }
                w.log.collisions += 1;
            }
        }
    }
}

/// A slab held up by the crust it swallowed necks and breaks off this
/// long after, My, under today's mantle: a young weak slab sooner, an
/// old strong one later (van Hunen and Allen 2011, 3-D models: some 10
/// My for young slabs, 20 to 25 for old ones; a slab's strength matters
/// more than its weight). Decided by us: from the first, for no
/// thickness, to the second, for a plate as thick as the plate model
/// lets it grow, as its thickness.
const BREAKS_YOUNG_MY: i64 = 10;
const BREAKS_OLD_MY: i64 = 25;

/// How long a slab of floor `age_my` old held up in a mantle of
/// `viscosity` (‰ of today's) takes to break off, ticks: as the slab
/// sinks, the viscosity^-2/3 ([`motion::sinking_milli`]; a hotter mantle
/// breaks its slabs sooner, van Hunen and van den Berg 2008).
fn breaks_ticks(age_my: i64, viscosity: i64) -> i64 {
    let my_milli = BREAKS_YOUNG_MY * 1000
        + (BREAKS_OLD_MY - BREAKS_YOUNG_MY) * 1000 * forces::plate_m(age_my) / 125_000;
    my_milli * TICKS_MY / motion::sinking_milli(viscosity).max(1)
}

/// Collisions' slabs neck and break off where the crust they swallowed
/// has held them up long enough ([`breaks_ticks`]); from there the tear
/// runs along the slab ([`super::tear`], step R3 of the rigid plan, 3
/// December 2026), through the collision and the trenches of the same
/// sinking plate beside it, until it stops before a slab that tears its
/// plate instead (a STEP, cut at the next recorded step:
/// [`super::rift::steps`]). A run of a collision or a trench whose slab
/// has broken off is a suture: a front, which holds what its lithosphere
/// and its range hold ([`forces::collision_holds`]), opens into a rift,
/// gives way to a new trench, or welds its plates. (Before: each point of
/// a collision broke at its own clock alone, and only a collision broken
/// all along became a suture.)
fn break_off(w: &mut Rigid) {
    let viscosity = w.viscosity();
    let step = w.tick_my as u32;
    for l in &mut w.net.lines {
        if l.kind != LineKind::Collision {
            continue;
        }
        let mut broke = false;
        for v in &mut l.v {
            if v.slab_km == 0 {
                continue;
            }
            v.held = v.held.saturating_add(step);
            if i64::from(v.held) >= breaks_ticks(i64::from(v.slab_age), viscosity) {
                v.slab_km = 0;
                v.torn = 1;
                broke = true;
            }
        }
        if broke {
            w.log.slabs_broken += 1;
        }
    }
    tear_along(w, step);
    // The broken runs become sutures.
    let count = w.net.lines.len();
    for k in 0..count {
        let kind = w.net.lines[k].kind;
        if !matches!(kind, LineKind::Trench | LineKind::Collision) {
            continue;
        }
        let flag: Vec<bool> = w.net.lines[k]
            .v
            .iter()
            .map(|v| v.slab_km == 0 && (kind == LineKind::Collision || v.torn > 0))
            .collect();
        if !flag.iter().any(|&f| f) {
            continue;
        }
        for (j, hit) in runs(w, k, &flag) {
            if !hit {
                continue;
            }
            let l = &mut w.net.lines[j];
            l.kind = LineKind::Front;
            l.sutured = true;
            l.still = 0;
            l.dying = 0;
            for v in &mut l.v {
                v.slab_km = 0;
                v.pressed = 0;
                v.held = 0;
                v.crust_in = 0;
                v.torn = v.torn.max(1);
            }
        }
    }
}

/// The tears over a tick: the slabs' points (trenches and collisions,
/// and the sutures' as broken points), each joined to the next along its
/// line and, at a node, to the ends of the lines under which the same
/// plate sinks.
fn tear_along(w: &mut Rigid, ticks: u32) {
    let x_k = w.excess_k();
    let erfinv = erfinv_micro(MECHANICAL_C * 1_000_000 / (MANTLE_K + x_k).max(MECHANICAL_C + 1));
    let mut ids: Vec<(usize, usize)> = Vec::new();
    let mut pts: Vec<super::tear::Pt> = Vec::new();
    let mut links: Vec<Vec<(usize, i64)>> = Vec::new();
    let mut ends: std::collections::BTreeMap<u32, Vec<(usize, u8)>> =
        std::collections::BTreeMap::new();
    for (k, l) in w.net.lines.iter().enumerate() {
        let slab = matches!(l.kind, LineKind::Trench | LineKind::Collision);
        let suture = l.kind == LineKind::Front && l.sutured;
        if !slab && !suture {
            continue;
        }
        let first = pts.len();
        for (i, v) in l.v.iter().enumerate() {
            let broken = if !slab {
                v.torn.max(1)
            } else if v.slab_km == 0 {
                v.torn
            } else {
                0
            };
            pts.push(super::tear::Pt {
                broken,
                tear: v.tear,
                stops: slab
                    && l.kind == LineKind::Trench
                    && broken == 0
                    && super::tear::tears_its_plate(w, v, erfinv),
            });
            ids.push((k, i));
            let mut near = Vec::new();
            if i > 0 {
                near.push((first + i - 1, arc_km(l.v[i - 1].p, v.p).max(1)));
            }
            if i + 1 < l.v.len() {
                near.push((first + i + 1, arc_km(l.v[i + 1].p, v.p).max(1)));
            }
            links.push(near);
        }
        let sink = l.sinking();
        ends.entry(l.a).or_default().push((first, sink));
        ends.entry(l.b).or_default().push((pts.len() - 1, sink));
    }
    for at in ends.values() {
        for &(a, pa) in at {
            for &(b, pb) in at {
                if a != b && pa == pb {
                    links[a].push((b, 1));
                }
            }
        }
    }
    if pts.iter().all(|p| p.broken == 0) {
        return;
    }
    let r = super::tear::run(&mut pts, &links, ticks);
    for (id, p) in pts.iter().enumerate() {
        let (k, i) = ids[id];
        let v = &mut w.net.lines[k].v[i];
        v.tear = p.tear;
        if p.broken > 0 {
            v.torn = p.broken;
        }
    }
    for &id in &r.broke {
        let (k, i) = ids[id];
        w.net.lines[k].v[i].slab_km = 0;
        w.log.slabs_torn += 1;
    }
    for &(id, from) in &r.stopped {
        let (k, i) = ids[id];
        let (kf, f) = ids[from];
        let l = &w.net.lines[k];
        let x = if kf == k {
            mid(l.v[i].p, l.v[f].p)
        } else {
            l.v[i].p
        };
        let n = l.normal_at(i);
        let into = if l.sinks_left { n } else { scale(n, -ONE) };
        w.steps.push((l.sinking(), x, into));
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

/// The lower crust flows between the columns of light crust of a frame,
/// down the pressure their weight makes ([`super::channel`]; step R2 of
/// the rigid plan, 3 December 2026): the thicker and hotter, the faster;
/// a shield's stays, a plateau's levels out; never into thin ocean floor.
/// Crust that grows past [`motion::FLOATS_THICK`] so is continental.
/// (Before: a pile past 60 km gave a quarter of its excess to every
/// thinner neighbour, ocean floor too.)
fn flow(w: &mut Rigid) {
    let sphere = w.sphere;
    let mut table = super::channel::Table::new(MANTLE_K + w.excess_k());
    let light = super::channel::LIGHT_THICK;
    let ticks = w.tick_my;
    let mut delta: Vec<(usize, i64)> = Vec::new();
    for i in 0..w.carried.cols.len() {
        let ci = &w.carried.cols[i];
        if !ci.alive || ci.rock.thick < light {
            continue;
        }
        let (f, at, hi) = (ci.frame, ci.at as usize, i64::from(ci.rock.thick));
        let ai = i64::from(ci.area.max(1));
        // Across the cell's sides (not its corners): the nearest
        // neighbours.
        let near = sphere.links[at].iter().map(|l| l.1).min().unwrap_or(0);
        let side = i64::from(sphere.area_km2[at]).isqrt();
        for &(n, km) in &sphere.links[at] {
            if km * 10 > near * 12 {
                continue;
            }
            let Some(&j) = w.carried.slot.get(&slot_key(f, n)) else {
                continue;
            };
            let cj = &w.carried.cols[j as usize];
            if !cj.alive || cj.rock.thick < light {
                continue;
            }
            let v = super::channel::exchange_km3(
                &mut table,
                (hi, i64::from(cj.rock.thick)),
                (ai, i64::from(cj.area.max(1))),
                (side, i64::from(km)),
                ticks,
            );
            if v > 0 {
                delta.push((i, -v));
                delta.push((j as usize, v));
            }
        }
    }
    for (i, v) in delta {
        let c = &mut w.carried.cols[i];
        let area = i64::from(c.area.max(1));
        let all = v + c.spare_km3;
        let tenths = all * 10 / area;
        c.spare_km3 = all - tenths * area / 10;
        let r = &mut c.rock;
        r.thick = (i64::from(r.thick) + tenths).clamp(0, i64::from(u16::MAX)) as u16;
        if r.thick >= motion::FLOATS_THICK && r.class == OCEAN {
            r.class = CONTINENT;
        }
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

/// Two plates welded by a suture (or a fore-arc microplate and the plate
/// behind it, by its closed back-arc) weld into one once nothing moves across
/// any line between them for [`HOLDS_MY`]: closing or parting no faster
/// than [`PARTS_UM`] (a stable plate's inside deforms by a mm or two a
/// year at most), the suture's slab gone, no trench or ridge between
/// them. (Before: only collisions whose slabs were empty and whose
/// plates closed slower than 1 mm a year welded, 13 times for 2,705
/// collisions.)
fn welds(w: &mut Rigid) {
    let mut pairs: Vec<(u8, u8)> = Vec::new();
    for l in &w.net.lines {
        if l.kind == LineKind::Front && (l.sutured || l.backarc()) {
            let pair = (l.left.min(l.right), l.left.max(l.right));
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    let step = w.tick_my as u32;
    for (a, b) in pairs {
        let between: Vec<usize> = (0..w.net.lines.len())
            .filter(|&k| w.net.lines[k].has(a) && w.net.lines[k].has(b))
            .collect();
        let quiet = between.iter().all(|&k| {
            let l = &w.net.lines[k];
            l.kind == LineKind::Front && (0..l.v.len()).all(|i| closing(w, l, i).abs() < PARTS_UM)
        });
        for &k in &between {
            let l = &mut w.net.lines[k];
            l.still = if quiet {
                l.still.saturating_add(step)
            } else {
                0
            };
        }
        let held = between.iter().all(|&k| {
            let l = &w.net.lines[k];
            !(l.sutured || l.backarc()) || i64::from(l.still) >= HOLDS_MY * TICKS_MY
        });
        if quiet && held {
            if between.iter().any(|&k| w.net.lines[k].backarc()) {
                w.log.backarc_welds += 1;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two oceans pushed together for 5 My (the tissue's test, 2
    /// December): the older floor goes down as fast as they close, 49,
    /// 150, 299 km in the tissue at 10, 30, 60 mm a year. At 10, the edge
    /// is not yet bent as deep as an 80 My plate is thick: no trench, and
    /// it comes back up once the push stops. At 30, a trench whose slab
    /// pulls more than a dying trench's; at 60, twice that (a slab goes on
    /// alone past 100 to 150 km: Hall et al. 2003).
    #[test]
    fn pushed_oceans_start_a_slab() {
        let s = Settings::default();
        let five = 5 * TICKS_MY;
        let tick = TICKS_MY / 10;
        let push = |mm: i64| {
            let mut km = 0;
            for _ in 0..five / tick {
                km = bent_km(km, mm * 1000, true, 50_000, tick);
            }
            km
        };
        let (a, b, c) = (push(10), push(30), push(60));
        assert_eq!((a, b, c), (50, 150, 300));
        let deep = forces::plate_m(80) / 1000;
        assert!(a < deep && b > deep, "{deep}");
        // Unpushed, the bent edge comes back up at the drain's speed.
        assert_eq!(bent_km(a, 10_000, false, 50_000, TICKS_MY), 0);
        let pull = |km: i64| forces::slab_net(&s, 80, km, 0);
        println!(
            "pull at 150 km {}, at 300 km {} (dies under {TRENCH_DIES})",
            pull(b),
            pull(c)
        );
        assert!(pull(b) > TRENCH_DIES, "{}", pull(b));
        assert!(
            pull(c) > 2 * pull(b) - pull(b) / 5,
            "{} {}",
            pull(b),
            pull(c)
        );
    }

    #[test]
    fn a_held_slab_breaks_off_in_ten_to_twenty_five_million_years_today() {
        // Today's mantle: a young slab some 10 My, an old one up to 25.
        let milli_my = |t: i64| t * 1000 / TICKS_MY;
        let young = milli_my(breaks_ticks(1, 1000));
        assert!((10_000..12_000).contains(&young), "{young}");
        let old = milli_my(breaks_ticks(200, 1000));
        assert!((24_000..=25_000).contains(&old), "{old}");
        // The hot start's mantle (0.09 of today's viscosity): five times
        // sooner.
        let hot = milli_my(breaks_ticks(200, 90));
        assert!((4_500..5_500).contains(&hot), "{hot}");
    }
}
