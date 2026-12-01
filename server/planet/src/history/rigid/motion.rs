//! The motion of a step (the rigid model): each plate turns by its
//! stage, each line moves by its kind, each node by the lines that meet
//! there; where a plate now reaches past its old edge, new floor is born.

use super::*;

/// A whole slab of old floor rolls its hinge back at this speed, µm a
/// year, in its middle (decided by us: the Earth's trenches retreat at 10 to 20 mm a
/// year on the whole, Schellart et al. 2008); a younger or shorter slab
/// less.
pub(crate) const ROLLBACK_UM: i64 = 15_000;

/// A slab no longer fed sinks away from its trench at this speed, µm a
/// year, under today's mantle (decided by us: a slab sinks through the
/// upper mantle in some 13 My, Goes et al. 2017): a stalled trench loses
/// its whole slab in that time.
pub(crate) const SLAB_DRAIN_UM: i64 = 50_000;

/// One slab's motion, for the probe: its length, km; how fast its trench
/// moves across itself in the mantle's frame, µm a year toward the plate
/// that sinks (rolling back if positive, advancing if negative); and how
/// fast it moves from the plate that rides (the back-arc opening if
/// positive, shortening if negative), both at its middle.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SlabRun {
    pub(crate) km: i64,
    pub(crate) mantle: i64,
    pub(crate) back_arc: i64,
}

/// How fast each trench moves at each of its points from the plate that
/// rides, µm a year across the line toward the plate that sinks: the
/// back-arc opening if positive, shortening if negative.
pub(crate) fn rollbacks(w: &Rigid) -> Vec<Vec<i64>> {
    slabs(w).0
}

/// How fast each trench moves at each of its points across itself in
/// the mantle's frame, µm a year toward the plate that sinks (rolling
/// back if positive), as [`rule`] moves it (for the probe's Earth table).
pub(crate) fn trench_across(w: &Rigid) -> Vec<Vec<i64>> {
    let backs = rollbacks(w);
    w.net
        .lines
        .iter()
        .zip(&backs)
        .map(|(l, b)| {
            if l.kind == LineKind::Trench {
                (0..l.v.len())
                    .map(|i| rule(w, l, i, l.v[i].p, b[i]).1)
                    .collect()
            } else {
                vec![0; l.v.len()]
            }
        })
        .collect()
}

/// Each line's trench motion in the mantle's frame, its slab's, µm a year
/// toward the plate that sinks (nothing for lines that are no trench).
pub(crate) fn mantle_motions(w: &Rigid) -> Vec<i64> {
    slabs(w).2
}

/// The law of a trench's motion (Lallemand, Heuret, Faccenna and
/// Funiciello 2008, Tectonics 27; Heuret and Lallemand 2005): a trench
/// moves in the mantle's frame, not with the plate that rides. Its hinge
/// rolls back as its slab sinks ([`rollback`], the free rollback, the
/// Stokes speed of the slab's weight), less half the speed at which the
/// sinking plate comes on (a fast plate pushes its hinge forward: the
/// Earth's neutral trenches follow Vt = 0.5 Vsub − 2.3 cm a year, advance
/// counted positive). The plate that rides goes its own way, as its
/// forces say; where it comes on faster than the trench goes back, the
/// back-arc shortens (the Andes), where slower it opens (a back-arc
/// basin). On the Earth about a third of subduction zones extend behind
/// their arc, a third are neutral, a third shorten.
///
/// A slab is one continuous sheet: its hinge cannot make a corner without
/// tearing or folding it. A slab runs on along the trenches of its
/// sinking plate from node to node as long as one trench of that plate
/// goes on at each node; where none does, or several do, it ends. At its
/// ends a slab is held by the tear that frees it from the plate beside
/// (a STEP fault, Govers and Wortel 2005): there the trench goes with the
/// riding plate. Between them the trench moves from the riding plate the
/// most in its middle, as a sine of the length from the slab's end,
/// sin(π s / L) (Schellart et al. 2007, Nature 446; Stegman et al. 2006),
/// whose peak is the slab's own motion from its riding plate: the mean
/// along it, weighted by length, of the law above. A slab with no end (a
/// ring) moves as one. Measured (1 December 2026): each point at its own
/// speed, the trenches folded (11 times more turning than the line moved
/// as one). A trench never goes forward faster than its sinking plate
/// comes on (nothing would sink): the peak is held there.
pub(crate) fn slabs(w: &Rigid) -> (Vec<Vec<i64>>, Vec<SlabRun>, Vec<i64>) {
    let lines = &w.net.lines;
    let star = w.net.star();
    let mut out: Vec<Vec<i64>> = lines.iter().map(|l| vec![0; l.v.len()]).collect();
    let mut runs: Vec<SlabRun> = Vec::new();
    let mut of_line = vec![0_i64; lines.len()];
    let trench = |k: usize| lines[k].kind == LineKind::Trench && lines[k].v.len() >= 2;
    // The slab goes on past `node` from line `k`: the one other trench of
    // its sinking plate there, and at which end.
    let on = |k: usize, node: u32| -> Option<(usize, bool)> {
        let s = lines[k].sinking();
        let mut it = star[node as usize]
            .iter()
            .filter(|&&(j, _)| j != k && trench(j) && lines[j].sinking() == s);
        match (it.next(), it.next()) {
            (Some(&o), None) => Some(o),
            _ => None,
        }
    };
    // At a point: the free rollback, the sinking plate's coming on, the
    // riding plate's going toward the trench, µm a year.
    let law = |l: &Line, i: usize| -> (i64, i64, i64) {
        let x = l.v[i].p;
        let n = l.normal_at(i);
        let n = if l.sinks_left { n } else { scale(n, -ONE) };
        let om = |p: u8| w.plates[p as usize].omega;
        (
            rollback(w, &l.v[i]),
            -dot(velocity(om(l.sinking()), x), n),
            dot(velocity(om(l.riding()), x), n),
        )
    };
    let mut seen = vec![false; lines.len()];
    for k0 in 0..lines.len() {
        if seen[k0] || !trench(k0) {
            continue;
        }
        seen[k0] = true;
        // The slab's lines in order, each with whether it runs a to b.
        let mut chain = std::collections::VecDeque::from([(k0, true)]);
        let mut ring = false;
        for forward in [true, false] {
            let (mut k, mut node) = (k0, if forward { lines[k0].b } else { lines[k0].a });
            while let Some((j, first)) = on(k, node) {
                if j == k0 {
                    ring = true;
                    break;
                }
                if seen[j] {
                    break;
                }
                seen[j] = true;
                // Going forward the line runs away from the node; going
                // back, toward it.
                let runs_ab = first == forward;
                if forward {
                    chain.push_back((j, runs_ab));
                } else {
                    chain.push_front((j, runs_ab));
                }
                node = if first { lines[j].b } else { lines[j].a };
                k = j;
            }
            if ring {
                break;
            }
        }
        // Each point's distance along the slab, and the slab's means:
        // free rollback, sinking plate's coming on, riding plate's.
        let mut sum = [0_i128; 3];
        let mut total = 0_i64;
        let mut at: Vec<Vec<i64>> = Vec::with_capacity(chain.len());
        for &(k, ab) in &chain {
            let l = &lines[k];
            let m = l.v.len();
            let mut s = vec![0_i64; m];
            let order: Vec<usize> = if ab {
                (0..m).collect()
            } else {
                (0..m).rev().collect()
            };
            let mut here = law(l, order[0]);
            s[order[0]] = total;
            for q in 1..m {
                let (i0, i1) = (order[q - 1], order[q]);
                let next = law(l, i1);
                let d = arc_km(l.v[i0].p, l.v[i1].p).max(1);
                sum[0] += i128::from(i64::midpoint(here.0, next.0)) * i128::from(d);
                sum[1] += i128::from(i64::midpoint(here.1, next.1)) * i128::from(d);
                sum[2] += i128::from(i64::midpoint(here.2, next.2)) * i128::from(d);
                total += d;
                s[i1] = total;
                here = next;
            }
            at.push(s);
        }
        let [free, comes, rides] = sum.map(|x| (x / i128::from(total.max(1))) as i64);
        // In the mantle's frame, toward the sinking plate; never forward
        // faster than the sinking plate comes on.
        let mantle = (free - comes / 2).max(-comes);
        let peak = mantle - rides;
        runs.push(SlabRun {
            km: total,
            mantle,
            back_arc: peak,
        });
        for (&(k, _), s) in chain.iter().zip(&at) {
            of_line[k] = mantle;
            for (i, &d) in s.iter().enumerate() {
                out[k][i] = if ring {
                    peak
                } else {
                    peak * sine_milli(d * 1000 / total.max(1)) / 1000
                };
            }
        }
    }
    (out, runs, of_line)
}

/// `1000 × sin(π x / 1000)` for x in 0..=1000 (Bhaskara's
/// 16x(1 − x) / (5 − 4x(1 − x)), within 0.2 %).
fn sine_milli(x: i64) -> i64 {
    let x = x.clamp(0, 1000);
    let p = x * (1000 - x);
    16_000 * p / (5_000_000 - 4 * p)
}

/// How fast a slab rolls its hinge back, µm a year, from what hangs from
/// it and the mantle it sinks through: its net weight (growing with the
/// floor's age and the slab's length) and the mantle's viscosity, as the
/// slab sinks ([`sinking_milli`]: viscosity^-2/3; as 1/viscosity, Stokes
/// for a slab of fixed shape, the hot start's trenches rolled back at
/// 50 to 150 mm a year). A whole slab of old floor under today's mantle rolls back at
/// [`ROLLBACK_UM`]; most of the Earth's trenches move within about
/// ±20 mm a year of their upper plate (Schellart et al. 2008; Lallemand
/// et al. 2008).
pub(crate) fn rollback(w: &Rigid, v: &Vx) -> i64 {
    let net = forces::slab_net(
        w.s,
        i64::from(v.slab_age),
        i64::from(v.slab_km),
        w.excess_k(),
    );
    // A probe (`RIGID_ROLLBACK_TODAY`): the rollback under today's
    // mantle whatever its heat, to tell its speed from its law.
    let viscosity = if std::env::var_os("RIGID_ROLLBACK_TODAY").is_some() {
        1000
    } else {
        w.viscosity()
    };
    ROLLBACK_UM * net / 1000 * sinking_milli(viscosity) / 1000
}

/// How much faster a slab sinks through a mantle of `viscosity` (‰ of
/// today's) than through today's, ‰: as the viscosity^-2/3, the law the
/// plates' own speed follows (section 12 of the design: a slab is pulled
/// by its weight, √age · ΔT, and held by Stokes' drag, η · length ·
/// speed; with the age the length over the speed, the speed goes as
/// η^-2/3). A hinge rolls back as its slab sinks.
pub(crate) fn sinking_milli(viscosity: i64) -> i64 {
    // 1000 × (1000 / η)^(2/3) = ∛(10¹⁵ / η²).
    let eta = i128::from(viscosity.max(1));
    let x = 1_000_000_000_000_000_i128 / (eta * eta);
    let (mut lo, mut hi) = (0_i128, 1_000_000_i128);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if mid * mid * mid <= x {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo as i64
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
/// An arc's magmas rise over a band this wide, km, across its line,
/// centred [`ARC_KM`] behind the trench, over the slab's ~100 km depth
/// contour (decided by us: arc volcanic fronts lie over slab depths of
/// some 70 to 170 km, Syracuse and Abers 2006, and an arc's magmatic
/// belt is 50 to 100 km wide). Laid as [`ARC_SPOTS`] equal shares across
/// it.
pub(crate) const ARC_BAND_KM: i64 = 80;
const ARC_SPOTS: i64 = 3;
/// Crust this thick floats: continental, tenths of a km.
pub(crate) const FLOATS_THICK: u16 = 250;

/// `km3` of new crust laid on plate `p` at `x` (an arc).
fn arc(w: &mut Rigid, p: u8, x: V3, km3: i64) {
    if km3 <= 0 {
        return;
    }
    super::probe::with(|t| {
        t.arc_asked += km3;
        t.arc_given += km3;
    });
    lay(w, p, x, km3);
}

/// `km3` of crust laid on plate `p` at `x`: on the column the plate shows
/// there, else on a new column of ocean crust.
pub(crate) fn lay(w: &mut Rigid, p: u8, x: V3, km3: i64) {
    if km3 <= 0 {
        return;
    }
    let home = w.plates[p as usize].home;
    let at = w
        .sphere
        .cell_of(apply(&w.carried.frames[home as usize].back, x)) as u32;
    let now = i64::from(w.tick) / TICKS_MY;
    // What is laid in tenths of a km over the column's area; what is
    // less than a tenth waits in the column for the next (a tick's arc is
    // often less: dropping it lost a third of the arcs' crust).
    let add = |c: &mut Col| {
        let area = i64::from(c.area.max(1));
        let all = km3 + c.spare_km3;
        let tenths = all * 10 / area;
        c.spare_km3 = all - tenths * area / 10;
        let r = &mut c.rock;
        r.thick = (i64::from(r.thick) + tenths).min(i64::from(u16::MAX)) as u16;
        if r.thick >= FLOATS_THICK && r.class == OCEAN {
            r.class = CONTINENT;
        }
    };
    // On the crust the plate shows there, whichever of its frames holds
    // it; else a column of the floor there, as thick as ocean crust.
    // (A column was made new, 35 km thick, wherever the crust shown was
    // continental but held in another frame than the plate's home: crust
    // out of nothing, ever more as continents grew.)
    if let Shown::Col(i) = w.carried.at(w.sphere, p, x, w.tick) {
        let col = &mut w.carried.cols[i];
        if col.alive {
            add(col);
            col.stamp = w.tick;
            return;
        }
    }
    let (_, age) = w.crust_at(p, x);
    let mut rock = Rock::plain(OCEAN, OCEAN_THICK);
    rock.home = at;
    let area = w.sphere.area_km2[at as usize];
    let mut col = Col {
        frame: home,
        at,
        rock,
        stamp: w.tick,
        formed: now - age,
        id: 0,
        area,
        alive: true,
        spare_km3: 0,
    };
    add(&mut col);
    w.carried.add_col(col);
}

/// The velocity a line asks of its point `i` at `x`, µm a year, and (for
/// a trench) its speed across the line toward the plate that sinks; `back`
/// is the trench's rollback at that point ([`rollbacks`]).
///
/// A trench goes with the plate that rides, and its hinge rolls back
/// across the line: each straight piece of the line (a segment between
/// two points) moves across itself at its rollback, and each point
/// between two pieces where both pieces go (a mitre: (n₁ + n₂) / (1 + n₁·n₂)), so the
/// line moves piece by piece, never point by point.
pub(crate) fn rule(w: &Rigid, l: &Line, i: usize, x: V3, back: i64) -> (V3, i64) {
    let om = |p: u8| w.plates[p as usize].omega;
    match l.kind {
        LineKind::Ridge | LineKind::Front => (velocity(mean_omega(om(l.left), om(l.right)), x), 0),
        LineKind::Collision => (velocity(om(l.riding()), x), 0),
        LineKind::Trench => {
            let side = |a: V3, b: V3| {
                let m = left_normal(a, b);
                if l.sinks_left { m } else { scale(m, -ONE) }
            };
            let n = l.normal_at(i);
            let n = if l.sinks_left { n } else { scale(n, -ONE) };
            let vo = velocity(om(l.riding()), x);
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
            // 1 + n₁·n₂, ONE for a right angle: held at a quarter (a
            // point turning more than 139° moves as if it turned that
            // much).
            let c = (ONE + dot(n1, n2)).max(ONE / 4);
            let mitre = scale(add(n1, n2), ONE * ONE / c);
            (add(vo, scale(mitre, back)), dot(vo, n) + back)
        }
    }
}

/// A node's velocity: across each line that meets there, the line's; the
/// best fit of all (`McKenzie` and Morgan 1969), held a little toward their
/// mean where they say little.
fn node_velocity(w: &Rigid, at: &[(usize, bool)], x: V3, backs: &[Vec<i64>]) -> V3 {
    let e1 = east_at(x);
    let e2 = north_at(x, e1);
    let (mut a11, mut a12, mut a22, mut b1, mut b2) = (0_i128, 0_i128, 0_i128, 0_i128, 0_i128);
    let mut mean = [0_i64; 3];
    for &(k, first) in at {
        let l = &w.net.lines[k];
        let i = if first { 0 } else { l.v.len() - 1 };
        let (v, _) = rule(w, l, i, x, backs[k][i]);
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
    let name_k = w.net.lines[k].name;
    super::probe::with(|t| t.reshaped.push(name_k));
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

/// A moved line's points within a tick's reach of its ends (its old
/// lengths from its first point `from_a`) laid on the straight piece from
/// its end to its first point beyond the reach.
pub(crate) fn straight_ends(new: &mut [V3], from_a: &[i64]) {
    let m = new.len();
    if m <= 2 {
        return;
    }
    let total = from_a[m - 1];
    let ia = (1..m - 1).find(|&i| from_a[i] >= TICK_KM);
    let ib = (1..m - 1).rev().find(|&i| total - from_a[i] >= TICK_KM);
    let (first, last) = (new[0], new[m - 1]);
    match (ia, ib) {
        (Some(ia), Some(ib)) if ia <= ib => {
            let (to_a, to_b) = (new[ia], new[ib]);
            for i in 1..ia {
                new[i] = along(first, to_a, from_a[i] * 1000 / from_a[ia].max(1));
            }
            for i in ib + 1..m - 1 {
                new[i] = along(
                    to_b,
                    last,
                    (from_a[i] - from_a[ib]) * 1000 / (total - from_a[ib]).max(1),
                );
            }
        }
        // A line within a tick's reach of its ends all along: the straight
        // piece between them.
        _ => {
            for i in 1..m - 1 {
                new[i] = along(first, last, from_a[i] * 1000 / total.max(1));
            }
        }
    }
}

/// The step's motion.
pub(crate) fn advance(w: &mut Rigid) {
    if std::env::var_os("X_TOPO_CHECK").is_some() {
        eprintln!(" before motion:");
        topo::mend(w);
    }
    let step_my = w.tick_my;
    let mut ck = std::time::Instant::now();
    let b0 = super::probe::sharp(&w.net);
    let q0 = super::probe::rough(&w.net);
    // Each trench's rollback, slab by slab.
    let backs = rollbacks(w);
    // Nodes.
    let star = w.net.star();
    let node_v: Vec<V3> = (0..w.net.nodes.len())
        .map(|n| {
            if star[n].is_empty() {
                [0; 3]
            } else {
                node_velocity(w, &star[n], w.net.nodes[n].p, &backs)
            }
        })
        .collect();
    if super::probe::on() {
        let mut fast_nodes = 0_u32;
        let mut top = 0_i64;
        let fastest = w.fastest_um().max(1);
        for (n, v) in node_v.iter().enumerate() {
            if star[n].is_empty() {
                continue;
            }
            let km = norm(*v) * step_my / (1000 * TICKS_MY);
            top = top.max(norm(*v) * 1000 / fastest);
            if km > TICK_KM {
                fast_nodes += 1;
            }
        }
        super::probe::with(|t| {
            t.fast_nodes += fast_nodes;
            t.node_ratio = t.node_ratio.max(top);
        });
    }
    // Lines.
    let mut olds: Vec<Vec<V3>> = Vec::with_capacity(w.net.lines.len());
    let mut news: Vec<Vec<V3>> = Vec::with_capacity(w.net.lines.len());
    let mut hinge: Vec<Vec<i64>> = Vec::with_capacity(w.net.lines.len());
    for (k, l) in w.net.lines.iter().enumerate() {
        let old: Vec<V3> = l.v.iter().map(|x| x.p).collect();
        let mut new = Vec::with_capacity(old.len());
        let mut us = Vec::with_capacity(old.len());
        // Each point moves as its line's rule says, the ends with their
        // nodes. Within a tick's reach of a node the line is laid anew,
        // straight, from where its node went to where its own motion took
        // it beyond: a junction's motion moves the end of each line that
        // meets there, and the boundary it leaves behind is the shortest
        // one (McKenzie and Morgan 1969: near a triple junction each
        // boundary is a straight piece, and the junction moves along
        // them). Bending each point from its own motion to its node's
        // folded the lines into hooks wherever the node went another way.
        let m = old.len();
        let mut from_a = vec![0_i64; m];
        for i in 1..m {
            from_a[i] = from_a[i - 1] + arc_km(old[i - 1], old[i]);
        }
        for (i, &x) in old.iter().enumerate() {
            let (v, u) = rule(w, l, i, x, backs[k][i]);
            us.push(u);
            new.push(if i == 0 {
                moved(x, node_v[l.a as usize], step_my)
            } else if i + 1 == m {
                moved(x, node_v[l.b as usize], step_my)
            } else {
                moved(x, v, step_my)
            });
        }
        straight_ends(&mut new, &from_a);
        if super::probe::on() && l.kind == LineKind::Trench {
            let m = old.len();
            let (mut far, mut all) = (0, 0);
            for i in 1..m.saturating_sub(1) {
                let seg = arc_km(old[i - 1], old[i]).min(arc_km(old[i], old[i + 1]));
                let n = l.normal_at(i);
                let carried = moved(
                    old[i],
                    velocity(w.plates[l.riding() as usize].omega, old[i]),
                    step_my,
                );
                let across = (dot(sub(new[i], carried), n) * RADIUS_KM / ONE).abs();
                all += 1;
                if across > seg {
                    far += 1;
                }
            }
            super::probe::with(|t| {
                t.far_moves += far;
                t.moves += all;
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
    super::probe::clock(2, &mut ck);
    // The slabs fed (read before anything turns).
    // A slab no longer fed sinks away as a slab sinks: as the
    // viscosity^-2/3, like its hinge's rollback ([`sinking_milli`]; as
    // 1/viscosity, the hot start's slabs drained 11 times faster than
    // today's, their rollback 5 times).
    let drain = SLAB_DRAIN_UM * sinking_milli(w.viscosity()) / 1000;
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
                    // Over the arc's band, not on one spot: each share
                    // at the middle of its part of the band.
                    let all = km * along_km * ARC_PER_KM2 / 1000;
                    let back = scale(n, -ONE);
                    let riding = l.riding();
                    for j in 0..ARC_SPOTS {
                        let d =
                            ARC_KM - ARC_BAND_KM / 2 + ARC_BAND_KM * (2 * j + 1) / (2 * ARC_SPOTS);
                        let share = all * (j + 1) / ARC_SPOTS - all * j / ARC_SPOTS;
                        arc(w, riding, step(x, back, d), share);
                    }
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
    super::probe::clock(3, &mut ck);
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
    super::probe::clock(4, &mut ck);
    let b1 = super::probe::sharp(&w.net);
    let q1 = super::probe::rough(&w.net);
    w.net.thin();
    w.net.melt_short();
    super::probe::clock(5, &mut ck);
    let q2 = super::probe::rough(&w.net);
    let b2 = super::probe::sharp(&w.net);
    if std::env::var_os("X_TOPO_CHECK").is_some() {
        eprintln!(" after motion:");
    }
    topo::mend(w);
    w.net.join();
    super::probe::clock(6, &mut ck);
    let b3 = super::probe::sharp(&w.net);
    let q3 = super::probe::rough(&w.net);
    super::probe::with(|t| {
        t.rough_phase[1] += q1.0 - q0.0;
        t.rough_phase[2] += q2.0 - q1.0;
        t.rough_phase[3] += q3.0 - q2.0;
        t.sharp_phase[1] += i64::from(q1.1) - i64::from(q0.1);
        t.sharp_phase[2] += i64::from(q2.1) - i64::from(q1.1);
        t.sharp_phase[3] += i64::from(q3.1) - i64::from(q2.1);
        t.bends_moved += b1 - b0;
        t.bends_mend += b3 - b2;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn a_line_whose_node_went_another_way_stays_straight_near_it() {
        // A line along the equator, a point every 20 km; its first node
        // moved 80 km north while the rest moved 30 km east.
        let km = |d: i64| d * 3600 / 40_030;
        let old: Vec<V3> = (0..30).map(|i| from_lat_lon(0, km(i * 200))).collect();
        let mut from_a = vec![0_i64; old.len()];
        for i in 1..old.len() {
            from_a[i] = from_a[i - 1] + arc_km(old[i - 1], old[i]);
        }
        let mut new: Vec<V3> = (0..30)
            .map(|i| from_lat_lon(0, km(i * 200 + 300)))
            .collect();
        new[0] = from_lat_lon(km(800), 0);
        straight_ends(&mut new, &from_a);
        // Near the node, every point turns the same way: no hook.
        for i in 1..6 {
            assert!(
                left_of(new[i - 1], new[i], new[i + 1]) == left_of(new[0], new[1], new[6])
                    || det(new[i - 1], new[i], new[i + 1]) == 0
            );
        }
        // And each lies between the node and the first point past the
        // reach, on the straight piece between them.
        let ia = (1..30)
            .find(|&i| from_a[i] >= TICK_KM)
            .expect("a point past the reach");
        for i in 1..ia {
            let off = det(new[0], new[ia], new[i]).abs() / i128::from(ONE);
            assert!(off * i128::from(RADIUS_KM) / i128::from(ONE) < 1, "{i}");
        }
    }

    #[test]
    fn a_hinge_rolls_back_as_the_viscosity_to_the_minus_two_thirds() {
        assert_eq!(sinking_milli(1000), 1000);
        // An eighth of today's viscosity: four times as fast.
        assert_eq!(sinking_milli(125), 4000);
        // The hot start's mantle, 0.09 of today's: about 5 times, not 11.
        assert!((4_900..5_000).contains(&sinking_milli(90)));
    }
}
