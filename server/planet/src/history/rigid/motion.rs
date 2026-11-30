//! The motion of a step (the rigid model): each plate turns by its
//! stage, each line moves by its kind, each node by the lines that meet
//! there; where a plate now reaches past its old edge, new floor is born.

use super::*;

/// A whole slab of old floor rolls its hinge back at this speed, µm a
/// year (decided by us: the Earth's trenches retreat at 10 to 20 mm a
/// year on the whole, Schellart et al. 2008); a younger or shorter slab
/// less.
pub(crate) const ROLLBACK_UM: i64 = 15_000;

/// A slab no longer fed sinks away from its trench at this speed, µm a
/// year (decided by us: a slab sinks through the upper mantle in some
/// 13 My, Goes et al. 2017): a stalled trench loses its whole slab in
/// that time.
pub(crate) const SLAB_DRAIN_UM: i64 = 50_000;

/// How fast a hinge rolls back, µm a year across the trench toward the
/// plate that sinks: the slab sinks of its own weight, and what the plate
/// behind it does not feed by moving toward the trench, the hinge gives by
/// retreating (a plate that runs into its trench feeds its slab and holds
/// the hinge).
pub(crate) fn hinge_back(w: &Rigid, l: &Line, i: usize, x: V3, n: V3) -> i64 {
    let vs = velocity(w.plates[l.sinking() as usize].omega, x);
    let feed = (-dot(vs, n)).max(0);
    (rollback(w, &l.v[i]) - feed).max(0)
}

/// How fast a slab sinks back from its hinge, µm a year, from what hangs
/// from it and the mantle it sinks through.
pub(crate) fn rollback(w: &Rigid, v: &Vx) -> i64 {
    // A body sinks through a viscous mantle as its weight over the
    // viscosity (Stokes).
    let net = forces::slab_net(
        w.s,
        i64::from(v.slab_age),
        i64::from(v.slab_km),
        w.excess_k(),
    );
    ROLLBACK_UM * net / 1000 * 1000 / w.viscosity().max(1)
}

fn mean_omega(a: V3, b: V3) -> V3 {
    [
        a[0].midpoint(b[0]),
        a[1].midpoint(b[1]),
        a[2].midpoint(b[2]),
    ]
}

/// An arc stands this far behind its trench, km, and makes this much
/// crust, km³ a thousand km² of floor that sinks (decided by us: the
/// Earth's arcs make some 1.65 km³ a year along ~43,000 km of trenches
/// that swallow ~50 mm a year, Reymer and Schubert 1984).
pub(crate) const ARC_KM: i64 = 150;
pub(crate) const ARC_PER_KM2: i64 = 770;
/// Crust this thick floats: continental, tenths of a km.
pub(crate) const FLOATS_THICK: u16 = 250;

/// `km3` of new crust laid on plate `p` at `x` (an arc).
fn arc(w: &mut Rigid, p: u8, x: V3, km3: i64) {
    if km3 <= 0 {
        return;
    }
    let home = w.plates[p as usize].home;
    let at = w
        .sphere
        .cell_of(apply(&w.carried.frames[home as usize].back, x)) as u32;
    let now = i64::from(w.tick) / TICKS_MY;
    let add = |r: &mut Rock, area: u32| {
        let tenths = km3 * 10 / i64::from(area.max(1));
        r.thick = (i64::from(r.thick) + tenths).min(i64::from(u16::MAX)) as u16;
        if r.thick >= FLOATS_THICK && r.class == OCEAN {
            r.class = CONTINENT;
        }
    };
    if let Some(&i) = w.carried.slot.get(&slot_key(home, at)) {
        let col = &mut w.carried.cols[i as usize];
        if col.alive {
            add(&mut col.rock, col.area);
            col.stamp = w.tick;
            return;
        }
    }
    let (class, age) = w.crust_at(p, x);
    let mut rock = Rock::plain(
        class,
        if class == OCEAN {
            OCEAN_THICK
        } else {
            CONTINENT_THICK
        },
    );
    rock.home = at;
    let area = w.sphere.area_km2[at as usize];
    add(&mut rock, area);
    w.carried.add_col(Col {
        frame: home,
        at,
        rock,
        stamp: w.tick,
        formed: now - age,
        id: 0,
        area,
        alive: true,
    });
}

/// The velocity a line asks of its point `i` at `x`, µm a year, and (for
/// a trench) the hinge's speed across the line toward the plate that
/// sinks.
pub(crate) fn rule(w: &Rigid, l: &Line, i: usize, x: V3) -> (V3, i64) {
    let om = |p: u8| w.plates[p as usize].omega;
    match l.kind {
        LineKind::Ridge | LineKind::Front => (velocity(mean_omega(om(l.left), om(l.right)), x), 0),
        LineKind::Collision => (velocity(om(l.riding()), x), 0),
        LineKind::Trench => {
            let n = l.normal_at(i);
            let n = if l.sinks_left { n } else { scale(n, -ONE) };
            let vo = velocity(om(l.riding()), x);
            let vn = dot(vo, n);
            let back = hinge_back(w, l, i, x, n);
            // The plate that rides pushes on the hinge: half of what it
            // overruns moves the hinge, half shortens its edge.
            let u = if vn > back {
                back + (vn - back) / 2
            } else {
                back
            };
            // Carried by the plate that rides, and moved across the line
            // by the rest: at a bend, as far across both its pieces (a
            // mitre), so that the line never folds over itself.
            let side = |a: V3, b: V3| {
                let m = left_normal(a, b);
                if l.sinks_left { m } else { scale(m, -ONE) }
            };
            let n1 = if i > 0 {
                side(l.v[i - 1].p, l.v[i].p)
            } else {
                n
            };
            let n2 = if i + 1 < l.v.len() {
                side(l.v[i].p, l.v[i + 1].p)
            } else {
                n
            };
            let c = (ONE + dot(n1, n2)).max(ONE / 4);
            let mitre = scale(add(n1, n2), ONE * 1000 / c);
            (add(vo, scale(mitre, (u - vn) / 1000)), u)
        }
    }
}

/// A node's velocity: across each line that meets there, the line's; the
/// best fit of all (`McKenzie` and Morgan 1969), held a little toward their
/// mean where they say little.
fn node_velocity(w: &Rigid, at: &[(usize, bool)], x: V3) -> V3 {
    let e1 = east_at(x);
    let e2 = north_at(x, e1);
    let (mut a11, mut a12, mut a22, mut b1, mut b2) = (0_i128, 0_i128, 0_i128, 0_i128, 0_i128);
    let mut mean = [0_i64; 3];
    for &(k, first) in at {
        let l = &w.net.lines[k];
        let i = if first { 0 } else { l.v.len() - 1 };
        let (v, _) = rule(w, l, i, x);
        mean = add(mean, v);
        let n = l.normal_at(i);
        let (c1, c2) = (i128::from(dot(n, e1)), i128::from(dot(n, e2)));
        let r = i128::from(dot(v, n));
        a11 += c1 * c1;
        a12 += c1 * c2;
        a22 += c2 * c2;
        b1 += c1 * r;
        b2 += c2 * r;
    }
    let k = at.len().max(1) as i64;
    let mean = [mean[0] / k, mean[1] / k, mean[2] / k];
    // The pull toward the mean: 5 % of one line's say.
    let one = i128::from(ONE);
    let eps = one * one / 20;
    let (m1, m2) = (i128::from(dot(mean, e1)), i128::from(dot(mean, e2)));
    a11 += eps;
    a22 += eps;
    b1 += eps * m1 / one;
    b2 += eps * m2 / one;
    let det = a11 * a22 - a12 * a12;
    if det == 0 {
        return mean;
    }
    let v1 = (b1 * a22 - b2 * a12) * one / det;
    let v2 = (a11 * b2 - a12 * b1) * one / det;
    add(scale(e1, v1 as i64), scale(e2, v2 as i64))
}

/// The triangles of new floor where `p` (on the left of the line if
/// `on_left`) reaches past its old edge `old` (as carried by its turn)
/// to its new edge `new`, the two paired point by point.
pub(crate) fn ribbon(w: &mut Rigid, p: u8, on_left: bool, old: &[V3], new: &[V3], _name: u32) {
    let home = w.plates[p as usize].home;
    let back = w.carried.frames[home as usize].back;
    let born = w.tick;
    let n = old.len().min(new.len());
    for i in 0..n.saturating_sub(1) {
        let (o0, o1, n0, n1) = (old[i], old[i + 1], new[i], new[i + 1]);
        for (tri, olds) in [
            ([o0, o1, n1], [true, true, false]),
            ([o0, n1, n0], [true, false, false]),
        ] {
            let d = det(tri[0], tri[1], tri[2]);
            // Growth: the new edge outside the old, seen from the plate.
            let grows = if on_left { d < 0 } else { d > 0 };
            // Under a km² is a sliver of rounding.
            if !grows || d.abs() < 49_000_000_000 {
                continue;
            }
            w.carried.tris.push(Tri {
                frame: home,
                p: tri.map(|x| apply(&back, x)),
                old: olds,
                born,
                alive: true,
                unseen: 0,
                span: w.tick_my as u32,
            });
        }
    }
}

/// Points paired by length along two lines with the same ends: `old`
/// laid again with as many points as `new`.
pub(crate) fn paired(old: &[V3], new_len: usize) -> Vec<V3> {
    let mut acc = vec![0_i64];
    for w in old.windows(2) {
        acc.push(acc.last().copied().unwrap_or(0) + arc_km(w[0], w[1]).max(1));
    }
    let total = *acc.last().unwrap_or(&1);
    (0..new_len)
        .map(|k| {
            let at = total * k as i64 / (new_len.max(2) - 1) as i64;
            let i = acc.partition_point(|&a| a <= at).clamp(1, old.len() - 1) - 1;
            let span = (acc[i + 1] - acc[i]).max(1);
            along(old[i], old[i + 1], (at - acc[i]) * 1000 / span)
        })
        .collect()
}

/// A line laid anew in place (a ridge squared, a trench born taut): the
/// floor between its old and new shapes goes to the plate that gains it.
pub(crate) fn reshape(w: &mut Rigid, k: usize, v: Vec<Vx>) {
    let old: Vec<V3> = w.net.lines[k].v.iter().map(|x| x.p).collect();
    let new: Vec<V3> = v.iter().map(|x| x.p).collect();
    let old = paired(&old, new.len());
    let (left, right, name) = (
        w.net.lines[k].left,
        w.net.lines[k].right,
        w.net.lines[k].name,
    );
    ribbon(w, left, true, &old, &new, name);
    ribbon(w, right, false, &old, &new, name);
    w.net.lines[k].v = v;
}

/// The step's motion.
pub(crate) fn advance(w: &mut Rigid) {
    if std::env::var_os("X_TOPO_CHECK").is_some() {
        eprintln!(" before motion:");
        topo::mend(w);
    }
    let step_my = w.tick_my;
    // Nodes.
    let star = w.net.star();
    let node_v: Vec<V3> = (0..w.net.nodes.len())
        .map(|n| {
            if star[n].is_empty() {
                [0; 3]
            } else {
                node_velocity(w, &star[n], w.net.nodes[n].p)
            }
        })
        .collect();
    // Lines.
    let mut olds: Vec<Vec<V3>> = Vec::with_capacity(w.net.lines.len());
    let mut news: Vec<Vec<V3>> = Vec::with_capacity(w.net.lines.len());
    let mut hinge: Vec<Vec<i64>> = Vec::with_capacity(w.net.lines.len());
    for l in &w.net.lines {
        let old: Vec<V3> = l.v.iter().map(|x| x.p).collect();
        let mut new = Vec::with_capacity(old.len());
        let mut us = Vec::with_capacity(old.len());
        // Within a tick's reach of a node, a line bends from its own motion
        // to its node's, so that the lines that meet there move as one
        // junction and do not sweep over each other.
        let mut from_a = vec![0_i64; old.len()];
        for i in 1..old.len() {
            from_a[i] = from_a[i - 1] + arc_km(old[i - 1], old[i]);
        }
        let total = from_a[old.len() - 1];
        for (i, &x) in old.iter().enumerate() {
            let (v, u) = rule(w, l, i, x);
            us.push(u);
            let wa = (TICK_KM - from_a[i]).max(0);
            let wb = (TICK_KM - (total - from_a[i])).max(0);
            let (wa, wb) = if wa + wb > TICK_KM {
                (wa * TICK_KM / (wa + wb), wb * TICK_KM / (wa + wb))
            } else {
                (wa, wb)
            };
            let blend = |p: V3, q: V3, r: V3| -> V3 {
                std::array::from_fn(|d| {
                    (p[d] * (TICK_KM - wa - wb) + q[d] * wa + r[d] * wb) / TICK_KM
                })
            };
            new.push(if i == 0 {
                moved(x, node_v[l.a as usize], step_my)
            } else if i + 1 == old.len() {
                moved(x, node_v[l.b as usize], step_my)
            } else {
                moved(
                    x,
                    blend(v, node_v[l.a as usize], node_v[l.b as usize]),
                    step_my,
                )
            });
        }
        olds.push(old);
        news.push(new);
        hinge.push(us);
    }
    for n in 0..w.net.nodes.len() {
        if !star[n].is_empty() {
            w.net.nodes[n].p = moved(w.net.nodes[n].p, node_v[n], step_my);
        }
    }
    // The slabs fed (read before anything turns).
    // A slab no longer fed sinks away as Stokes says.
    let drain = SLAB_DRAIN_UM * 1000 / w.viscosity().max(1);
    for k in 0..w.net.lines.len() {
        let kind = w.net.lines[k].kind;
        if matches!(kind, LineKind::Trench | LineKind::Collision) {
            let sink = w.net.lines[k].sinking();
            let vs_omega = w.plates[sink as usize].omega;
            for i in 0..olds[k].len() {
                let x = olds[k][i];
                let n = w.net.lines[k].normal_at(i);
                let n = if w.net.lines[k].sinks_left {
                    n
                } else {
                    scale(n, -ONE)
                };
                let feed = -dot(velocity(vs_omega, x), n) + hinge[k][i];
                let km = feed * step_my / (1000 * TICKS_MY);
                let (class, age) = w.crust_at(sink, step(x, n, 40));
                let v = &mut w.net.lines[k].v[i];
                if km > 0 && class == OCEAN {
                    let l = &w.net.lines[k];
                    let m = l.v.len() - 1;
                    let along_km = i64::midpoint(
                        arc_km(l.v[i.saturating_sub(1)].p, x),
                        arc_km(x, l.v[(i + 1).min(m)].p),
                    );
                    arc(
                        w,
                        l.riding(),
                        step(x, scale(n, -ONE), ARC_KM),
                        km * along_km * ARC_PER_KM2 / 1000,
                    );
                    let v = &mut w.net.lines[k].v[i];
                    let total = i64::from(v.slab_km) + km;
                    v.slab_age = ((i64::from(v.slab_age) * i64::from(v.slab_km) + age * km)
                        / total.max(1)) as i32;
                    v.slab_km = total.min(SLAB_FULL_KM) as i32;
                } else if km <= 0 {
                    let drained = i64::from(v.slab_km) - drain * step_my / (1000 * TICKS_MY);
                    v.slab_km = drained.max(0) as i32;
                }
            }
        }
    }
    // The plates turn, and all they carry.
    for f in &mut w.carried.frames {
        if f.plate == NONE {
            continue;
        }
        let pl = &w.plates[f.plate as usize];
        if !pl.alive {
            continue;
        }
        f.rot = steady(&times(&pl.stage, &f.rot));
        f.back = back_of(&f.rot);
    }
    // New floor where a plate reaches past its old edge.
    for k in 0..w.net.lines.len() {
        let (left, right, name) = (
            w.net.lines[k].left,
            w.net.lines[k].right,
            w.net.lines[k].name,
        );
        for (p, on_left) in [(left, true), (right, false)] {
            let st = w.plates[p as usize].stage;
            let carried: Vec<V3> = olds[k].iter().map(|&x| normalize(apply(&st, x))).collect();
            ribbon(w, p, on_left, &carried, &news[k], name);
        }
        for (i, x) in news[k].iter().enumerate() {
            w.net.lines[k].v[i].p = *x;
        }
    }
    w.net.thin();
    w.net.melt_short();
    if std::env::var_os("X_TOPO_CHECK").is_some() {
        eprintln!(" after motion:");
    }
    topo::mend(w);
    w.net.join();
}
