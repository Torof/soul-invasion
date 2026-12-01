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
//! Each recorded step, each trench is tried along a line parallel to it,
//! at the arc's distance behind it, tapering to its two ends: the fore-arc
//! side, cut, would it go its own way? The force the rest of the plate
//! must give it to keep it in the plate's turn is its forces' torque
//! against its drag and its slab's brakes (the same trial as a rift's,
//! [`super::rift`]); spread along the cut as a mean pull and a turn about
//! the cut's middle, its worst point is set against what the arc's
//! lithosphere holds. Held beyond that for ten million years (the rule of
//! every change of a line), the plate parts there: a ridge (pulled) or a
//! front (pushed) between a new microplate and the plate behind. The ridge
//! makes floor by the common rule, dies by the common rule into a front,
//! and the microplate welds back once nothing moves across it for ten
//! million years.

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

/// A trench shorter than this is not tried, km (its lens would be a
/// sliver under the grid's grain).
const TRENCH_MIN_KM: i64 = 600;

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

/// A cut tried behind a trench: the trench's points, their offset
/// points on the cut, the plate that rides.
struct Lens {
    trench: Vec<V3>,
    cut: Vec<V3>,
    into: Vec<V3>,
}

/// The lens of trench `l`: its fore-arc, between the trench and the cut
/// [`motion::ARC_KM`] behind it, tapering to its ends.
fn lens(l: &Line) -> Lens {
    let m = l.v.len();
    let pts: Vec<V3> = l.v.iter().map(|v| v.p).collect();
    let mut from_a = vec![0_i64; m];
    for i in 1..m {
        from_a[i] = from_a[i - 1] + arc_km(pts[i - 1], pts[i]);
    }
    let total = from_a[m - 1];
    let mut cut = Vec::with_capacity(m);
    let mut into = Vec::with_capacity(m);
    for i in 0..m {
        let n = l.normal_at(i);
        let n = if l.sinks_left { scale(n, -ONE) } else { n };
        into.push(n);
        let s = from_a[i].min(total - from_a[i]);
        let width = motion::ARC_KM * s.min(TAPER_KM) / TAPER_KM;
        cut.push(if i == 0 || i + 1 == m || width == 0 {
            pts[i]
        } else {
            step(pts[i], n, width)
        });
    }
    Lens {
        trench: pts,
        cut,
        into,
    }
}

impl Lens {
    /// Whether `x` lies in the lens (the trench's own line counts in).
    fn holds_point(&self, x: V3) -> bool {
        let m = self.trench.len();
        for i in 0..m - 1 {
            let (a, b) = (
                step(self.trench[i], self.into[i], -2),
                step(self.trench[i + 1], self.into[i + 1], -2),
            );
            let (c, d) = (self.cut[i + 1], self.cut[i]);
            if !within_km(x, self.trench[i], motion::ARC_KM + 100) {
                continue;
            }
            if in_triangle(a, b, c, x) || in_triangle(a, c, d, x) {
                return true;
            }
        }
        false
    }
}

/// The force across the cut behind trench `k`, in the forces' units a km
/// of cut, at its worst point: positive when the fore-arc is pulled away
/// from the plate behind, negative when pushed into it; and what the cut
/// holds there.
fn strain(w: &Rigid, k: usize, z: &Lens, widths: &[i64]) -> (i64, i64) {
    let s = w.s;
    let sphere = w.sphere;
    let l = &w.net.lines[k];
    let p = l.riding();
    let one = i128::from(ONE);
    let viscosity = w.viscosity();
    // The fore-arc's cells: its drag against the mantle.
    let mut drag = [[0_i128; 3]; 3];
    let mut seen: Vec<usize> = Vec::new();
    let m = z.trench.len();
    for i in 0..m - 1 {
        let centre = mid(z.trench[i], z.cut[i + 1]);
        for &c in &w.rings[sphere.cell_of(centre)] {
            let c = c as usize;
            if w.plate[c] != p || seen.contains(&c) || !z.holds_point(sphere.centre[c]) {
                continue;
            }
            seen.push(c);
            let x = sphere.centre[c];
            let a = i128::from(sphere.area_km2[c]) * i128::from(forces::drag_of(s, w.class[c]))
                / 1000
                * i128::from(viscosity)
                / 1000;
            for r in 0..3 {
                for q in 0..3 {
                    let d = if r == q { one * one } else { 0 };
                    drag[r][q] += a * (d - i128::from(x[r]) * i128::from(x[q])) / (one * one);
                }
            }
        }
    }
    // Its forces (the last solve's, on the plate, inside the lens).
    let mut tq = [0_i128; 3];
    let reach = l.km() / 2 + motion::ARC_KM + 100;
    let centre = z.trench[m / 2];
    for &(q, x, t) in &w.parts {
        if q != p || !within_km(x, centre, reach) || !z.holds_point(x) {
            continue;
        }
        for j in 0..3 {
            tq[j] += t[j];
        }
    }
    // Its slab's brakes: the link to the sinking plate (its turn as it
    // is) and the mantle's around the slab.
    let x_k = w.excess_k();
    let melt = forces::melt_m(x_k);
    let om_s = w.plates[l.sinking() as usize].omega;
    for i in 0..m - 1 {
        let (a, b) = (l.v[i].p, l.v[i + 1].p);
        let x = mid(a, b);
        let km = arc_km(a, b);
        let n = left_normal(a, b);
        let into_rider = if l.sinks_left { scale(n, -ONE) } else { n };
        let (k_link, k_tor) = forces::slab_brakes(s, &l.v[i], km, widths[k], viscosity, melt);
        let mm = cross(x, into_rider).map(i128::from);
        let kk = k_link + k_tor;
        for r in 0..3 {
            for q in 0..3 {
                drag[r][q] += kk * mm[r] * mm[q] / (one * one);
            }
        }
        // The link pulls the rider with the sinking plate's closing.
        let close_s = (0..3).map(|j| i128::from(om_s[j]) * mm[j]).sum::<i128>() / one;
        for j in 0..3 {
            tq[j] += k_link * close_s * mm[j] / one;
        }
    }
    // What the plate behind must give it: the drag at the plate's turn
    // less its own forces.
    let om = w.plates[p as usize].omega;
    let mut need = [0_i128; 3];
    for r in 0..3 {
        let d: i128 = (0..3).map(|q| drag[r][q] * i128::from(om[q])).sum();
        need[r] = d - tq[r];
    }
    // Spread along the cut as a pull across it growing linearly along it,
    // f(s) = a + b s (s from the cut's middle, km; positive toward the
    // plate behind: the plate holds the fore-arc back), and a shear along
    // it: the three unknowns whose torque, summed along the cut as it
    // lies (curved), is what the plate behind must give. Its worst point
    // is at an end: a + |b| L/2.
    let mc = z.cut.len();
    let mut from = vec![0_i64; mc];
    for i in 1..mc {
        from[i] = from[i - 1] + arc_km(z.cut[i - 1], z.cut[i]);
    }
    let len = from[mc - 1].max(1);
    let mut basis = [[0_i128; 3]; 3];
    for i in 0..mc - 1 {
        let (u, v) = (z.cut[i], z.cut[i + 1]);
        let x = mid(u, v);
        let ds = i128::from(arc_km(u, v));
        if ds == 0 {
            continue;
        }
        let sm = i128::from(i64::midpoint(from[i], from[i + 1]) - len / 2);
        let n = normalize(add(z.into[i], z.into[i + 1]));
        let t = normalize(sub(v, u));
        let across = cross(x, n).map(i128::from);
        let along = cross(x, t).map(i128::from);
        for j in 0..3 {
            basis[j][0] += across[j] * ds;
            basis[j][1] += across[j] * ds * sm / 1000;
            basis[j][2] += along[j] * ds;
        }
    }
    let rhs = need.map(|v| v * one);
    let Some(fit) = solve3(basis, rhs) else {
        return (0, 1);
    };
    let (mean, slope) = (i128::from(fit[0]), i128::from(fit[1]));
    let ends = slope.abs() * i128::from(len) / 2 / 1000;
    let worst = if mean >= 0 { mean + ends } else { mean - ends };
    if std::env::var_os("RIGID_BACKARC").is_some() {
        eprintln!(
            "  arc line {} rider {p} cells {} km {len} mean {mean} ends {ends} shear {}",
            l.name,
            seen.len(),
            fit[2]
        );
    }
    // What the cut holds, a km, its mean along it.
    let held = z.cut.iter().map(|&x| arc_holds(w, x)).sum::<i64>() / z.cut.len().max(1) as i64;
    (
        worst.clamp(i128::from(-i64::MAX), i128::from(i64::MAX)) as i64,
        held,
    )
}

/// Whether the cut crosses another line, or leaves the riding plate.
fn cut_is_clear(w: &Rigid, k: usize, z: &Lens) -> bool {
    let l = &w.net.lines[k];
    let p = l.riding();
    let (na, nb) = (w.net.nodes[l.a as usize].p, w.net.nodes[l.b as usize].p);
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

/// Each trench tried; where the arc has given way for ten million years,
/// the plate parts there.
pub(crate) fn backarcs(w: &mut Rigid) {
    let widths = forces::slab_widths(&w.net);
    let step = (5 * TICKS_MY) as i32;
    let hold = (HOLDS_MY * TICKS_MY) as i32;
    // Plates that are already a fore-arc (a back-arc line on their edge).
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
    let mut micro = [false; MAXP];
    for l in w.net.lines.iter().filter(|l| l.backarc()) {
        micro[l.fore as usize] = true;
    }
    let mut ready: Vec<(usize, bool)> = Vec::new();
    for k in 0..w.net.lines.len() {
        let l = &w.net.lines[k];
        if l.kind != LineKind::Trench {
            continue;
        }
        let p = l.riding();
        let tried = (p as usize) < MAXP
            && w.plates[p as usize].alive
            && !micro[p as usize]
            && l.km() >= TRENCH_MIN_KM
            && l.v.len() >= 4;
        let verdict = if tried {
            let z = lens(l);
            let (f, held) = strain(w, k, &z, &widths);
            super::probe::with(|t| t.arc_strain.push((f * 1000 / held.max(1)) as i32));
            if f > held {
                1
            } else if -f > held {
                -1
            } else {
                0
            }
        } else {
            0
        };
        let l = &mut w.net.lines[k];
        let was = l.v[l.v.len() / 2].strained;
        let now = match verdict {
            1 => was.max(0).saturating_add(step),
            -1 => was.min(0).saturating_sub(step),
            _ => 0,
        };
        for v in &mut l.v {
            v.strained = now;
        }
        if now.abs() > hold {
            ready.push((k, now > 0));
        }
    }
    // The cuts, one a trench; a plate parts once in a step.
    let mut parted = [false; MAXP];
    let names: Vec<u32> = ready.iter().map(|&(k, _)| w.net.lines[k].name).collect();
    for (name, (_, pulled)) in names.into_iter().zip(ready) {
        let Some(k) = w.net.lines.iter().position(|l| l.name == name) else {
            continue;
        };
        let p = w.net.lines[k].riding();
        if parted[p as usize] {
            continue;
        }
        let alive = w.plates.iter().filter(|q| q.alive).count();
        if alive + SPARE_PLATES >= MAXP {
            break;
        }
        if open(w, k, pulled) {
            parted[p as usize] = true;
        }
    }
}

/// The plate riding trench `k` parts along the cut behind it: a ridge if
/// `pulled`, a front if pushed, between the plate and a new microplate
/// (the fore-arc and the arc), which rides the trench from now on.
fn open(w: &mut Rigid, k: usize, pulled: bool) -> bool {
    let z = lens(&w.net.lines[k]);
    if !cut_is_clear(w, k, &z) {
        super::probe::with(|t| t.arc_blocked += 1);
        for v in &mut w.net.lines[k].v {
            v.strained = 0;
        }
        return false;
    }
    let Some(q) = w.free_plate() else {
        return false;
    };
    let l = &w.net.lines[k];
    let p = l.riding();
    let (a, b) = (l.a, l.b);
    // The cut runs from the trench's first end to its last, offset toward
    // the plate that rides: the lens is on its right if the rider is on
    // the trench's left.
    let sides = if l.sinks_left { (q, p) } else { (p, q) };
    let pts: Vec<Vx> = z.cut.iter().map(|&x| Vx::at(x)).collect();
    let kind = if pulled {
        LineKind::Ridge
    } else {
        LineKind::Front
    };
    let c = w.net.add(kind, sides, (a, b), pts, w.t);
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
    // it what it carried just past the trench (a column stands for its
    // whole cell: the cells the trench crosses are the fore-arc's edge).
    let cut = z.cut.clone();
    let near_cut = |x: V3| cut.iter().any(|&y| within_km(x, y, STRADDLE_KM));
    let trench = z.trench.clone();
    let goes = |x: V3| z.holds_point(x) || trench.iter().any(|&y| within_km(x, y, EDGE_KM));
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
    fn a_fore_arc_lies_an_arc_behind_its_trench_on_the_riding_side_and_closes_at_its_ends() {
        // A trench along the equator, some 2,800 km long, east-going, its
        // rider on its left (the north).
        let mut net = Net::default();
        let pts: Vec<V3> = (0..=50).map(|i| from_lat_lon(0, i * 5)).collect();
        let (a, b) = (net.node(pts[0]), net.node(pts[50]));
        let v: Vec<Vx> = pts.iter().map(|&x| Vx::at(x)).collect();
        let k = net.add(LineKind::Trench, (1, 2), (a, b), v, 0);
        net.lines[k].sinks_left = false;
        let z = lens(&net.lines[k]);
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
