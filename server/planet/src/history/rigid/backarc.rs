//! Back-arcs and fore-arc microplates (the rigid model; step 4 of the
//! study of 1 December 2026, brought forward on 2 December).
//!
//! A trench is its riding plate's edge, and the mantle that must flow
//! around the slab brakes that edge ([`forces::slab_brakes`]). On the
//! Earth the plate behind is not pinned by it: the arc's lithosphere is
//! hot and weak, and the plate parts there. Where it is pulled apart a
//! back-arc basin opens: a ridge in the arc cuts the arc in two, the
//! fore-arc and the arc go with the trench as a rigid microplate (the
//! Tonga arc turns as one block about a pole at the end of the Lau basin,
//! Bevis et al. 1995), and the new floor is youngest in the middle of the
//! basin. Where it is pushed together, the arc gives way in shortening
//! (the Andes thicken behind their arc). Either way the line through the
//! arc decouples the plate behind from the hinge: the brake then holds
//! the microplate, not the whole plate.
//!
//! Each recorded step, each trench is tried point by point along a line
//! parallel to it, at the arc's distance behind it: the fore-arc there,
//! cut, would it go its own way? The force the rest of the plate must
//! give it to keep it in the plate's turn is its forces' torque against
//! its drag and its slab's brakes (the same trial as a rift's,
//! [`super::rift`]), read as a pull across the arc and set against what
//! the arc's lithosphere holds. A back-arc opens on a part of a trench,
//! not the whole (the Lau and Mariana basins, the Japan Sea; the Andes
//! shortening along the same margin): where a run of points has been
//! held beyond that for ten million years (the rule of every change of a
//! line), the trench is cut at the run's ends and the plate parts behind
//! the run, along a lens that closes to its two ends: a ridge (pulled) or
//! a front (pushed) between a new microplate and the plate behind. The
//! ridge makes floor by the common rule, dies by the common rule into a
//! front, and the microplate welds back once nothing moves across it for
//! ten million years.

use super::*;

/// The arc's lithosphere holds what a front of floor this old holds, My:
/// back-arcs are hot, some 80 mW/m² of heat flow, their lithosphere some
/// 60 km thick, as far as 1,000 km behind the arc (Currie and Hyndman
/// 2006, JGR 111 B08404); floor whose plate is 60 km thick ([`forces::
/// plate_m`]) is 21 My old. Decided by us.
pub(crate) const ARC_LITHO_AGE_MY: i64 = 21;

/// The cut tapers to the trench's ends over this length, km (the basin
/// closes at the slab's edges: Lau's pole lies at its tip).
const TAPER_KM: i64 = 2 * motion::ARC_KM;

/// A run of trench shorter than this is not cut, and a trench shorter
/// than this not tried, km (its lens would be a sliver under the grid's
/// grain).
const RUN_MIN_KM: i64 = 600;

/// The arc at a point is tried as one block with this length of the
/// fore-arc on either side, km (a block some ten cells of the grid,
/// about four times as long as it is wide). Decided by us.
const WINDOW_KM: i64 = 300;

/// What lies this near the cut goes with both sides, km (half a cell
/// and some: the fore-arc is only [`motion::ARC_KM`] wide).
const STRADDLE_KM: i64 = 60;

/// What the plate carried this near its trench, km, goes with the
/// fore-arc (a cell's half-width and some).
const EDGE_KM: i64 = 70;

/// Plate names kept free for rifts, out of [`MAXP`].
const SPARE_PLATES: usize = 8;

/// A change of a line must hold this long, My (as in `events`).
const HOLDS_MY: i64 = 10;

/// What the arc's lithosphere at `x` holds against a pull or a push
/// across it, a km, in the forces' units: a front's hold for floor
/// [`ARC_LITHO_AGE_MY`] old, less where the mantle is warm, weakened as
/// the whole planet's lithosphere is by a hotter mantle.
pub(crate) fn arc_holds(w: &Rigid, x: V3) -> i64 {
    let heat = w.heat[w.sphere.cell_of(x)];
    forces::holds(w.s, ARC_LITHO_AGE_MY, heat) * w.strength() / 1000
}

/// A cut tried behind a run of trench: the trench's points, their offset
/// points on the cut, the way into the plate that rides.
struct Lens {
    trench: Vec<V3>,
    cut: Vec<V3>,
    into: Vec<V3>,
}

/// The lens behind the trench through `pts` (its rider on its right if
/// `sinks_left`): its fore-arc, between the trench and the cut
/// [`motion::ARC_KM`] behind it; if `taper`, closing to its two ends
/// over [`TAPER_KM`] (the lens a run is cut along), else as wide all
/// along (the strips a trench is tried on).
fn lens(pts: &[V3], sinks_left: bool, taper: bool) -> Lens {
    let m = pts.len();
    let mut from_a = vec![0_i64; m];
    for i in 1..m {
        from_a[i] = from_a[i - 1] + arc_km(pts[i - 1], pts[i]);
    }
    let total = from_a[m - 1];
    let mut cut = Vec::with_capacity(m);
    let mut into = Vec::with_capacity(m);
    for i in 0..m {
        let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(m - 1)]);
        let n = left_normal(a, b);
        let n = if sinks_left { scale(n, -ONE) } else { n };
        into.push(n);
        let width = if taper {
            let s = from_a[i].min(total - from_a[i]);
            motion::ARC_KM * s.min(TAPER_KM) / TAPER_KM
        } else {
            motion::ARC_KM
        };
        cut.push(if taper && (i == 0 || i + 1 == m) || width == 0 {
            pts[i]
        } else {
            step(pts[i], n, width)
        });
    }
    Lens {
        trench: pts.to_vec(),
        cut,
        into,
    }
}

impl Lens {
    /// Whether `x` lies in the strip of the lens behind segment `i` (the
    /// trench's own line counts in).
    fn in_strip(&self, i: usize, x: V3) -> bool {
        if !within_km(x, self.trench[i], motion::ARC_KM + 100) {
            return false;
        }
        let (a, b) = (
            step(self.trench[i], self.into[i], -2),
            step(self.trench[i + 1], self.into[i + 1], -2),
        );
        let (c, d) = (self.cut[i + 1], self.cut[i]);
        in_triangle(a, b, c, x) || in_triangle(a, c, d, x)
    }

    /// Whether `x` lies in the lens.
    fn holds_point(&self, x: V3) -> bool {
        (0..self.trench.len() - 1).any(|i| self.in_strip(i, x))
    }
}

/// The force across the arc behind trench `k` at each of its points, in
/// the forces' units a km of arc: positive where the fore-arc is pulled
/// away from the plate behind, negative where pushed into it; and what
/// the arc holds there. The fore-arc is cut into strips, one behind each
/// segment of the trench; at each point, the strips within
/// [`WINDOW_KM`] along the trench are one block: what the plate behind
/// must give it to keep it in the plate's turn is its drag at that turn
/// and its slab's brakes, less its own forces (the slab's pull, the
/// ridges' push), and that torque is read as a pull across the arc,
/// even along the block (`reach`: its slab beyond the line's two ends,
/// [`forces::slab_reach`]; `parts`: the last solve's forces on the
/// plate that rides).
fn strains(w: &Rigid, k: usize, reach: (i64, i64), parts: &[usize]) -> Vec<(i64, i64)> {
    let s = w.s;
    let sphere = w.sphere;
    let l = &w.net.lines[k];
    let p = l.riding();
    let one = i128::from(ONE);
    let viscosity = w.viscosity();
    let pts: Vec<V3> = l.v.iter().map(|v| v.p).collect();
    let z = lens(&pts, l.sinks_left, false);
    let m = pts.len();
    let segs = m - 1;
    let mut drag = vec![[[0_i128; 3]; 3]; segs];
    let mut tq = vec![[0_i128; 3]; segs];
    // The fore-arc's cells: their drag against the mantle.
    let mut seen = std::collections::BTreeSet::new();
    for j in 0..segs {
        let centre = mid(z.trench[j], z.cut[j + 1]);
        for &c in &w.rings[sphere.cell_of(centre)] {
            let c = c as usize;
            let x = sphere.centre[c];
            if w.plate[c] != p || !z.in_strip(j, x) || !seen.insert(c) {
                continue;
            }
            let a = i128::from(sphere.area_km2[c]) * i128::from(forces::drag_of(s, w.class[c]))
                / 1000
                * i128::from(viscosity)
                / 1000;
            for r in 0..3 {
                for q in 0..3 {
                    let d = if r == q { one * one } else { 0 };
                    drag[j][r][q] += a * (d - i128::from(x[r]) * i128::from(x[q])) / (one * one);
                }
            }
        }
    }
    // Its forces (the last solve's, on the plate, in each strip).
    let reach_km = l.km() / 2 + motion::ARC_KM + 100;
    let centre = pts[m / 2];
    for &i in parts {
        let (_, x, t) = w.parts[i];
        if !within_km(x, centre, reach_km) {
            continue;
        }
        if let Some(j) = (0..segs).find(|&j| z.in_strip(j, x)) {
            for r in 0..3 {
                tq[j][r] += t[r];
            }
        }
    }
    // Its slab's brakes: the link to the sinking plate (its turn as it
    // is) and the mantle's around the slab.
    let melt = forces::melt_m(w.excess_k());
    let mega = forces::megathrust_holds(
        forces::slab_full(s),
        forces::slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0),
    );
    let om_s = w.plates[l.sinking() as usize].omega;
    let total = l.km();
    let mut along = vec![0_i64; m];
    for j in 0..segs {
        let (a, b) = (pts[j], pts[j + 1]);
        let x = mid(a, b);
        let km = arc_km(a, b);
        along[j + 1] = along[j] + km;
        let s_mid = along[j] + km / 2;
        let into = forces::into_slab_km(reach.0 + s_mid, reach.1 + total - s_mid);
        let n = left_normal(a, b);
        let into_rider = if l.sinks_left { scale(n, -ONE) } else { n };
        let (k_link, k_tor) = forces::slab_brakes(s, &l.v[j], km, into, viscosity, melt);
        let mm = cross(x, into_rider).map(i128::from);
        let kk = k_link + k_tor;
        for r in 0..3 {
            for q in 0..3 {
                drag[j][r][q] += kk * mm[r] * mm[q] / (one * one);
            }
        }
        // The link pulls the rider with the sinking plate's closing.
        let close_s = (0..3).map(|r| i128::from(om_s[r]) * mm[r]).sum::<i128>() / one;
        for r in 0..3 {
            tq[j][r] += k_link * close_s * mm[r] / one;
        }
        // The megathrust presses the fore-arc as the plates close across
        // the trench, as the solve's couple does ([`forces::solve`]).
        let mc = cross(x, n);
        let closing = i128::from(dot(
            sub(
                w.plates[l.right as usize].omega,
                w.plates[l.left as usize].omega,
            ),
            mc,
        ));
        if closing > 0 {
            let most = i128::from(mega) * i128::from(km);
            let f = (most * closing / i128::from(forces::STIFF_UM)).min(most);
            let sign = if l.right == p { -1 } else { 1 };
            for r in 0..3 {
                tq[j][r] += sign * f * i128::from(mc[r]) / one;
            }
        }
    }
    // What the plate behind must give each strip: the drag at the
    // plate's turn less its own forces; and the torque of a pull of one
    // across the arc behind it.
    let om = w.plates[p as usize].omega;
    let mut need = vec![[0_i128; 3]; segs];
    let mut unit = vec![[0_i128; 3]; segs];
    for j in 0..segs {
        for r in 0..3 {
            let d: i128 = (0..3).map(|q| drag[j][r][q] * i128::from(om[q])).sum();
            need[j][r] = d - tq[j][r];
        }
        let (u, v) = (z.cut[j], z.cut[j + 1]);
        let ds = i128::from(arc_km(u, v));
        let n = normalize(add(z.into[j], z.into[j + 1]));
        let across = cross(mid(u, v), n).map(i128::from);
        for r in 0..3 {
            unit[j][r] = across[r] * ds;
        }
    }
    let debug = std::env::var_os("RIGID_BACKARC").is_some();
    (0..m)
        .map(|i| {
            let (mut nw, mut uw) = ([0_i128; 3], [0_i128; 3]);
            for j in 0..segs {
                let s_mid = i64::midpoint(along[j], along[j + 1]);
                if (s_mid - along[i]).abs() > WINDOW_KM {
                    continue;
                }
                for r in 0..3 {
                    nw[r] += need[j][r];
                    uw[r] += unit[j][r];
                }
            }
            let uu: i128 = (0..3).map(|r| uw[r] * uw[r]).sum();
            let nu: i128 = (0..3).map(|r| nw[r] * uw[r]).sum();
            let f = if uu == 0 { 0 } else { nu * one / uu };
            let held = arc_holds(w, z.cut[i]);
            if debug && i == m / 2 {
                eprintln!(
                    "  arc line {} rider {p} cells {} km {total} middle {f} holds {held}",
                    l.name,
                    seen.len()
                );
            }
            (
                f.clamp(i128::from(-i64::MAX), i128::from(i64::MAX)) as i64,
                held,
            )
        })
        .collect()
}

/// The longest run of a trench's points held past what the arc holds,
/// one way, longer than `hold` ticks: its first and last points, and
/// whether pulled. `strained` is each point's count (positive: pulled),
/// `along` its distance along the trench, km; runs shorter than
/// [`RUN_MIN_KM`] do not count.
fn longest_run(strained: &[i32], along: &[i64], hold: i32) -> Option<(usize, usize, bool)> {
    let mut best: Option<(usize, usize, bool)> = None;
    let mut i = 0;
    while i < strained.len() {
        let sign = if strained[i] > hold {
            1
        } else if strained[i] < -hold {
            -1
        } else {
            i += 1;
            continue;
        };
        let mut j = i;
        while j + 1 < strained.len() && strained[j + 1] * sign > hold {
            j += 1;
        }
        let km = along[j] - along[i];
        if km >= RUN_MIN_KM && best.is_none_or(|(a, b, _)| km > along[b] - along[a]) {
            best = Some((i, j, sign > 0));
        }
        i = j + 1;
    }
    best
}

/// Whether the cut crosses another line, or leaves plate `p`.
fn cut_is_clear(w: &Rigid, p: u8, z: &Lens) -> bool {
    let (na, nb) = (z.trench[0], z.trench[z.trench.len() - 1]);
    let m = z.cut.len();
    for i in 1..m - 1 {
        if plate_at(w.sphere, &w.net, &w.index, &w.plate, z.cut[i]) != p {
            return false;
        }
    }
    for i in 0..m - 1 {
        let (a, b) = (z.cut[i], z.cut[i + 1]);
        let c = w.sphere.cell_of(mid(a, b));
        for &(k2, i2) in &w.index.at[c] {
            let l2 = &w.net.lines[k2 as usize];
            let (u, v) = (l2.v[i2 as usize].p, l2.v[i2 as usize + 1].p);
            let shared = [u, v]
                .iter()
                .any(|&e| e == na || e == nb || e == a || e == b);
            if shared {
                continue;
            }
            if crosses(a, b, u, v) {
                return false;
            }
        }
    }
    true
}

/// Each trench tried, point by point; where the arc has given way along
/// a run of it for ten million years, the plate parts there.
pub(crate) fn backarcs(w: &mut Rigid) {
    let mut ck = std::time::Instant::now();
    let reach = forces::slab_reach(&w.net);
    let step = (5 * TICKS_MY) as i32;
    let hold = (HOLDS_MY * TICKS_MY) as i32;
    if std::env::var_os("RIGID_BACKARC").is_some() {
        for l in w.net.lines.iter().filter(|l| l.backarc()) {
            let n = l.v.len();
            let part = -(0..n).map(|i| super::events::closing(w, l, i)).sum::<i64>() / n as i64;
            let sp = |q: u8| norm(velocity(w.plates[q as usize].omega, l.v[n / 2].p)) / 1000;
            eprintln!(
                "  backarc {} {:?} {}|{} km2 {}|{} speeds {}|{} parting {} km {}",
                l.name,
                l.kind,
                l.left,
                l.right,
                w.plates[l.left as usize].km2,
                w.plates[l.right as usize].km2,
                sp(l.left),
                sp(l.right),
                part / 1000,
                l.km()
            );
        }
    }
    // A back-arc whose fore-arc is no longer on either side (its lines
    // redrawn) is one no more.
    for l in &mut w.net.lines {
        if l.backarc() && !l.has(l.fore) {
            l.fore = NONE;
        }
    }
    // Plates that are already a fore-arc (a back-arc line on their edge).
    let mut micro = [false; MAXP];
    for l in w.net.lines.iter().filter(|l| l.backarc()) {
        micro[l.fore as usize] = true;
    }
    // The last solve's forces, plate by plate.
    let mut parts: Vec<Vec<usize>> = vec![Vec::new(); MAXP];
    for (i, &(q, _, _)) in w.parts.iter().enumerate() {
        if (q as usize) < MAXP {
            parts[q as usize].push(i);
        }
    }
    let mut ready: Vec<(u32, V3, V3, bool)> = Vec::new();
    for k in 0..w.net.lines.len() {
        let l = &w.net.lines[k];
        if l.kind != LineKind::Trench {
            continue;
        }
        let p = l.riding();
        let tried = (p as usize) < MAXP
            && w.plates[p as usize].alive
            && !micro[p as usize]
            && l.km() >= RUN_MIN_KM
            && l.v.len() >= 4;
        let verdicts: Vec<i32> = if tried {
            let st = strains(w, k, reach[k], &parts[p as usize]);
            super::probe::with(|t| {
                t.arc_strain
                    .extend(st.iter().map(|&(f, held)| (f * 1000 / held.max(1)) as i32));
            });
            st.iter()
                .map(|&(f, held)| {
                    if f > held {
                        1
                    } else if -f > held {
                        -1
                    } else {
                        0
                    }
                })
                .collect()
        } else {
            vec![0; l.v.len()]
        };
        let l = &mut w.net.lines[k];
        let mut along = vec![0_i64; l.v.len()];
        for (i, &verdict) in verdicts.iter().enumerate() {
            let was = l.v[i].strained;
            l.v[i].strained = match verdict {
                1 => was.max(0).saturating_add(step),
                -1 => was.min(0).saturating_sub(step),
                _ => 0,
            };
            if i > 0 {
                along[i] = along[i - 1] + arc_km(l.v[i - 1].p, l.v[i].p);
            }
        }
        let strained: Vec<i32> = l.v.iter().map(|v| v.strained).collect();
        if let Some((i0, i1, pulled)) = longest_run(&strained, &along, hold) {
            ready.push((l.name, l.v[i0].p, l.v[i1].p, pulled));
        }
    }
    // The cuts, one a run of trench; a plate parts once in a step.
    let mut parted = [false; MAXP];
    for (name, p0, p1, pulled) in ready {
        let Some(k) = w.net.lines.iter().position(|l| l.name == name) else {
            continue;
        };
        let l = &w.net.lines[k];
        let p = l.riding();
        if parted[p as usize] {
            continue;
        }
        let alive = w.plates.iter().filter(|q| q.alive).count();
        if alive + SPARE_PLATES >= MAXP {
            break;
        }
        // The run's ends, found again (an earlier cut may have thinned
        // the line).
        let nearest = |x: V3| {
            (0..l.v.len())
                .min_by_key(|&i| arc_km(l.v[i].p, x))
                .unwrap_or(0)
        };
        let (i0, i1) = (nearest(p0), nearest(p1));
        if i1 <= i0 + 2 {
            continue;
        }
        super::probe::clock(18, &mut ck);
        let opened = open(w, k, (i0, i1), pulled);
        super::probe::clock(20, &mut ck);
        if opened {
            parted[p as usize] = true;
        }
    }
    super::probe::clock(18, &mut ck);
}

/// The plate riding trench `k` parts along the cut behind its run of
/// points `i0..=i1`: a ridge if `pulled`, a front if pushed, between the
/// plate and a new microplate (the fore-arc and the arc), which rides
/// that run of the trench from now on. The trench is cut at the run's
/// ends; the rest of it still rides the plate.
fn open(w: &mut Rigid, k: usize, (i0, i1): (usize, usize), pulled: bool) -> bool {
    let l = &w.net.lines[k];
    let p = l.riding();
    let pts: Vec<V3> = l.v[i0..=i1].iter().map(|v| v.p).collect();
    let z = lens(&pts, l.sinks_left, true);
    if !cut_is_clear(w, p, &z) {
        super::probe::with(|t| t.arc_blocked += 1);
        for v in &mut w.net.lines[k].v[i0..=i1] {
            v.strained = 0;
        }
        return false;
    }
    let Some(q) = w.free_plate() else {
        return false;
    };
    super::probe::with(|t| {
        t.arc_runs
            .push(z.trench.windows(2).map(|s| arc_km(s[0], s[1])).sum());
    });
    // The trench cut at the run's ends: the run is a line of its own.
    let last = w.net.lines[k].v.len() - 1;
    if i1 < last {
        w.net.split(k, i1);
    }
    let k = if i0 > 0 { w.net.split(k, i0).1 } else { k };
    let l = &w.net.lines[k];
    let (a, b) = (l.a, l.b);
    // The cut runs from the run's first end to its last, offset toward
    // the plate that rides: the lens is on its right if the rider is on
    // the trench's left.
    let sides = if l.sinks_left { (q, p) } else { (p, q) };
    let cut_pts: Vec<Vx> = z.cut.iter().map(|&x| Vx::at(x)).collect();
    let kind = if pulled {
        LineKind::Ridge
    } else {
        LineKind::Front
    };
    let c = w.net.add(kind, sides, (a, b), cut_pts, w.t);
    w.net.lines[c].fore = q;
    let l = &mut w.net.lines[k];
    if l.sinks_left {
        l.right = q;
    } else {
        l.left = q;
    }
    for v in &mut l.v {
        v.strained = 0;
    }
    w.relabel();
    // What the plate carried in the lens goes with the fore-arc, and with
    // it what it carried just past the run of trench, on the side that
    // sinks (a column stands for its whole cell: the cells the trench
    // crosses are the fore-arc's edge).
    let cut = z.cut.clone();
    let near_cut = |x: V3| cut.iter().any(|&y| within_km(x, y, STRADDLE_KM));
    let past = |x: V3| {
        z.trench
            .iter()
            .zip(&z.into)
            .any(|(&y, &n)| within_km(x, y, EDGE_KM) && dot(sub(x, y), n) <= 0)
    };
    let goes = |x: V3| z.holds_point(x) || past(x);
    let home = super::rift::hand_over(w, p, q, goes, near_cut);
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
    if pulled {
        w.log.backarcs_opened += 1;
    } else {
        w.log.backarcs_shortened += 1;
    }
    let before = w.empty.iter().filter(|&&e| e).count();
    w.net.thin();
    w.look();
    if std::env::var_os("RIGID_BACKARC").is_some() {
        let in_q = (0..CELLS)
            .filter(|&c| w.empty[c] && w.plate[c] == q)
            .count();
        eprintln!(
            "  backarc opened {p}->{q} pulled {pulled} empty {before} -> {} (in the microplate {in_q}) cells {}",
            w.empty.iter().filter(|&&e| e).count(),
            (0..CELLS).filter(|&c| w.plate[c] == q).count()
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn a_back_arc_opens_on_the_longest_run_of_the_trench_held_one_way() {
        // Points every 100 km; held: ten ticks.
        let along: Vec<i64> = (0..20).map(|i| i * 100).collect();
        let mut st = vec![0_i32; 20];
        // Pulled from 200 to 500 km (too short), pushed from 800 to
        // 1,600 km, pulled again from 1,700 to 1,900 km.
        for i in 2..=5 {
            st[i] = 20;
        }
        for i in 8..=16 {
            st[i] = -20;
        }
        for i in 17..=19 {
            st[i] = 20;
        }
        assert_eq!(longest_run(&st, &along, 10), Some((8, 16, false)));
        // Held not long enough: nothing.
        for s in &mut st {
            *s = s.signum() * 10;
        }
        assert_eq!(longest_run(&st, &along, 10), None);
        // A run of 600 km is enough.
        let mut st = vec![0_i32; 20];
        for i in 3..=9 {
            st[i] = 15;
        }
        assert_eq!(longest_run(&st, &along, 10), Some((3, 9, true)));
    }

    #[test]
    fn a_fore_arc_lies_an_arc_behind_its_trench_on_the_riding_side_and_closes_at_its_ends() {
        // A trench along the equator, some 2,800 km long, east-going, its
        // rider on its left (the north).
        let mut net = Net::default();
        let pts: Vec<V3> = (0..=50).map(|i| from_lat_lon(0, i * 5)).collect();
        let (a, b) = (net.node(pts[0]), net.node(pts[50]));
        let v: Vec<Vx> = pts.iter().map(|&x| Vx::at(x)).collect();
        let k = net.add(LineKind::Trench, (1, 2), (a, b), v, 0);
        net.lines[k].sinks_left = false;
        let z = lens(&pts, net.lines[k].sinks_left, true);
        assert_eq!(z.cut[0], pts[0], "the cut starts at the trench's end");
        assert_eq!(z.cut[50], pts[50], "and ends at its other end");
        let middle = z.cut[25];
        let off = arc_km(middle, pts[25]);
        assert!((off - motion::ARC_KM).abs() <= 2, "an arc behind: {off} km");
        assert!(middle[2] > 0, "on the rider's side (north)");
        // Near an end, it tapers: 55 km along, a fifth of the arc.
        let near = arc_km(z.cut[1], pts[1]);
        assert!(near < motion::ARC_KM / 4, "tapers near its end: {near} km");
        // A point between the trench and the cut lies in the lens; one
        // beyond the cut, or across the trench, does not.
        assert!(z.holds_point(from_lat_lon(5, 125)));
        assert!(!z.holds_point(from_lat_lon(20, 125)));
        assert!(!z.holds_point(from_lat_lon(-5, 125)));
    }
}
