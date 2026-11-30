//! The forces on the plates, and their turns (the rigid model). Every
//! force acts at a point of a plate and is summed as a torque about the
//! Earth's centre; the mantle's drag answers with a torque that grows with
//! the turn. A plate's Euler pole and rate are where the two balance.
//! Fronts and collisions couple the two plates they part: all plates are
//! solved together, round after round.
//!
//! Units: a force per km of line is counted as the speed it would give a
//! km² of ocean plate against the mantle's plain drag, times a km² (µm a
//! year × km² per km); a torque likewise. A plate's drag is its area
//! (more under continents).

use super::*;

/// A km² of continental keel drags this much more than ocean floor, ‰
/// (`Settings::continent_drag`).
pub(crate) fn drag_of(s: &Settings, class: u8) -> i64 {
    if class == OCEAN {
        1000
    } else {
        1000 + s.continent_drag
    }
}

/// A grid cell of the grid model is about this many km² and km across:
/// the settings' forces, given per cell there, are turned into forces per
/// km here.
const CELL_KM2: i64 = 8_500;
const CELL_KM: i64 = 92;

/// A whole slab's pull per km of trench (660 km down, of floor
/// [`Settings::slab_age_my`] old), in the forces' units.
pub(crate) fn slab_full(s: &Settings) -> i64 {
    s.slab_pull * 1000 * CELL_KM2 / CELL_KM
}

/// The thickness of oceanic lithosphere of an age, m: 2.32 √(κt), κ =
/// 10⁻⁶ m²/s (Turcotte and Schubert, 4.17), at most 125 km (Parsons and
/// Sclater 1977).
pub(crate) fn plate_m(age_my: i64) -> i64 {
    (13_034 * (age_my.max(0) * 1_000_000).isqrt() / 1000).min(125_000)
}

/// How much a slab of floor this old weighs in the mantle, ‰ of a slab
/// of [`Settings::slab_age_my`]: as its thickness (its cold); nothing
/// under [`SLAB_YOUNG_MY`].
pub(crate) fn slab_weight(s: &Settings, age_my: i64) -> i64 {
    if age_my < SLAB_YOUNG_MY {
        return 0;
    }
    plate_m(age_my) * 1000 / plate_m(s.slab_age_my).max(1)
}

/// What a compressive front's floor holds, per km, in the forces' units,
/// ‰ of a whole slab's pull for floor of [`Settings::slab_age_my`] on
/// the side that would sink (variant C: the side that sinks must bend
/// and break), less where the mantle under it is warm. Decided by us:
/// a quarter of a whole slab (about 10¹³ N a m, the force published for
/// starting a subduction at a weakness, Mueller and Phillips 1991).
pub(crate) const FRONT_HOLDS: i64 = 250;

pub(crate) fn holds(s: &Settings, age_my: i64, heat: i32) -> i64 {
    let warm = 1000 - i64::from(heat).clamp(0, 700);
    slab_full(s) / 1000 * FRONT_HOLDS * plate_m(age_my) / plate_m(s.slab_age_my).max(1) * warm
        / 1000
}

/// The weight of a floor's edge that has nothing hanging yet: a slab as
/// long as the plate is thick (variant C of the collapse).
pub(crate) fn edge_weight(s: &Settings, age_my: i64) -> i64 {
    slab_full(s) / 1000 * slab_weight(s, age_my) * plate_m(age_my) / (SLAB_FULL_KM * 1000)
}

/// A front's stiffness: it closes at 1 mm a year when it bears what it
/// holds.
const STIFF_UM: i64 = 1_000;

/// Rounds of the joint solve.
const ROUNDS: usize = 80;

/// The mantle's heat a step later, under the crust as it now lies.
pub(crate) fn warm(w: &mut Rigid) {
    let rock: Vec<Rock> = w.class.iter().map(|&c| Rock::plain(c, 0)).collect();
    let mut slab: Vec<Spot> = Vec::new();
    for l in &w.net.lines {
        if l.kind != LineKind::Trench {
            continue;
        }
        let over = l.riding();
        for (i, v) in l.v.iter().enumerate() {
            if v.slab_km < 100 {
                continue;
            }
            let n = l.normal_at(i);
            let n = if l.sinks_left { scale(n, -ONE) } else { n };
            let c = w.sphere.cell_of(step(v.p, n, 150));
            slab.push((c, over, [0; 3], 0));
        }
    }
    super::super::heat::warm(
        w.sphere,
        &rock,
        &slab,
        &w.deep,
        &mut w.heat,
        super::super::heat::HEAT_RATE,
    );
}

/// A force `f` (a tangent vector) at `x`: its torque.
fn torque(x: V3, f: V3) -> [i128; 3] {
    let t = cross(x, f);
    t.map(i128::from)
}

/// One segment of a coupled line: the plates, `m = x × n` (n toward the
/// left plate), its length, and what it holds per km.
struct Couple {
    left: u8,
    right: u8,
    m: V3,
    km: i64,
    holds: i64,
    /// The line and the point it belongs to.
    line: usize,
    at: usize,
    /// The push it bears beyond the coupling (an old floor's weight).
    extra: i64,
}

/// The plates' turns at this step.
pub(crate) fn solve(w: &mut Rigid) {
    let s = w.s;
    let sphere = w.sphere;
    // Drag, and the forces on the area.
    let mut drag = vec![[[0_i128; 3]; 3]; MAXP];
    let mut tq = vec![[0_i128; 3]; MAXP];
    let mut parts: Vec<(u8, V3, [i128; 3])> = Vec::new();
    let (viscosity, buoyed, strength) = (w.viscosity(), w.buoyed(), w.strength());
    for c in 0..CELLS {
        let p = w.plate[c];
        if p == NONE {
            continue;
        }
        let x = sphere.centre[c];
        let a = i128::from(sphere.area_km2[c]) * i128::from(drag_of(s, w.class[c])) / 1000
            * i128::from(viscosity)
            / 1000;
        let one = i128::from(ONE);
        for i in 0..3 {
            for j in 0..3 {
                let d = if i == j { one * one } else { 0 };
                drag[p as usize][i][j] +=
                    a * (d - i128::from(x[i]) * i128::from(x[j])) / (one * one);
            }
        }
        // The mantle's heat carries the continents down its slope.
        if w.class[c] != OCEAN && s.heat_push != 0 {
            let mut g = [0_i64; 3];
            for &(n, km) in &sphere.links[c] {
                let dh = i64::from(w.heat[n as usize] - w.heat[c]);
                let dir = normalize(tangent(x, sub(sphere.centre[n as usize], x)));
                g = add(g, scale(dir, dh * 1000 / i64::from(km).max(1)));
            }
            let k = sphere.links[c].len().max(1) as i64;
            // Heat per 1000 km; down the slope; a slope of 500 a 1000 km
            // (a supercontinent's edge) moves a continent at `heat_push`.
            let slope = norm(g) / k;
            let mag = s.heat_push * 1000 * i64::from(sphere.area_km2[c]) * slope / 500;
            let f = scale(normalize(g), -mag);
            let t = torque(x, f);
            for i in 0..3 {
                tq[p as usize][i] += t[i];
            }
            parts.push((p, x, t));
        }
    }
    // The lines' forces.
    let full = slab_full(s);
    let suction = s.slab_suction * 1000 * CELL_KM2 / CELL_KM;
    let push = s.ridge_push * 1000 * CELL_KM2 / CELL_KM;
    let mut couples: Vec<Couple> = Vec::new();
    for (k, l) in w.net.lines.iter().enumerate() {
        for i in 0..l.v.len() - 1 {
            let (a, b) = (l.v[i].p, l.v[i + 1].p);
            let x = mid(a, b);
            let km = arc_km(a, b);
            let n = left_normal(a, b);
            let mut add_force = |p: u8, f: V3| {
                let t = torque(x, f).map(|v| v * i128::from(km));
                for j in 0..3 {
                    tq[p as usize][j] += t[j];
                }
                parts.push((p, x, t));
            };
            match l.kind {
                LineKind::Trench | LineKind::Collision => {
                    let v = &l.v[i];
                    let hang = i64::from(v.slab_km).min(SLAB_FULL_KM);
                    let pull = full * slab_weight(s, i64::from(v.slab_age)) / 1000 * hang
                        / SLAB_FULL_KM
                        * buoyed
                        / 1000;
                    // Toward the plate that rides, on the plate that sinks;
                    // toward the trench, on the plate that rides.
                    let into_rider = if l.sinks_left { scale(n, -ONE) } else { n };
                    add_force(l.sinking(), scale(into_rider, pull));
                    let draw = suction * slab_weight(s, i64::from(v.slab_age)) / 1000 * hang
                        / SLAB_FULL_KM
                        * buoyed
                        / 1000;
                    add_force(l.riding(), scale(into_rider, -draw));
                    if l.kind == LineKind::Collision {
                        couples.push(Couple {
                            left: l.left,
                            right: l.right,
                            m: cross(x, n),
                            km,
                            holds: 3 * full,
                            line: k,
                            at: i,
                            extra: 0,
                        });
                    }
                }
                LineKind::Ridge => {
                    add_force(l.left, scale(n, push));
                    add_force(l.right, scale(n, -push));
                }
                LineKind::Front => {
                    let (hold, extra) = front_hold(w, l, x, n);
                    let (hold, extra) = (hold * strength / 1000, extra * buoyed / 1000);
                    couples.push(Couple {
                        left: l.left,
                        right: l.right,
                        m: cross(x, n),
                        km,
                        holds: hold,
                        line: k,
                        at: i,
                        extra,
                    });
                }
            }
        }
    }
    w.parts = parts;
    // The joint solve, round after round: each plate against its drag and
    // its couples, the others' turns as they last were.
    let alive: Vec<usize> = (0..MAXP)
        .filter(|&p| w.plates[p].alive && w.plates[p].km2 > 0)
        .collect();
    let mut omega: Vec<V3> = (0..MAXP).map(|p| w.plates[p].omega).collect();
    let v0 = s.mantle_drag_mm * 1000;
    let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
    for _ in 0..ROUNDS {
        for &p in &alive {
            // Drag that grows with speed (doubled at `mantle_drag_mm`).
            let speed = i128::from(norm(omega[p]));
            let mut m: [[i128; 3]; 3] =
                drag[p].map(|r| r.map(|v| v * (i128::from(v0) + speed) / i128::from(v0)));
            let mut r = tq[p];
            for c in &couples {
                let (me, other, sign) = if c.right as usize == p {
                    (c.right, c.left, 1_i128)
                } else if c.left as usize == p {
                    (c.left, c.right, -1_i128)
                } else {
                    continue;
                };
                let _ = me;
                // Closing: (ω_right − ω_left) · m > 0.
                let rel = sub(omega[c.right as usize], omega[c.left as usize]);
                let closing = dot(rel, c.m);
                if closing <= 0 {
                    continue;
                }
                let k = stiff(c);
                let force = k * i128::from(closing);
                let most = i128::from(c.holds) * i128::from(c.km);
                let mm: [i128; 3] = c.m.map(i128::from);
                let one = i128::from(ONE);
                if force > most {
                    // It bears what it holds and no more.
                    for j in 0..3 {
                        r[j] -= sign * most * mm[j] / one;
                    }
                } else {
                    // Linear: −k (m mᵀ)(ω_me − ω_other) on me.
                    let om = omega[other as usize];
                    for i in 0..3 {
                        for j in 0..3 {
                            let kk = k * mm[i] * mm[j] / (one * one);
                            m[i][j] += kk;
                            r[i] += kk * i128::from(om[j]);
                        }
                    }
                }
            }
            if let Some(o) = solve3(m, r) {
                omega[p] = o;
            }
        }
    }
    // The fronts' loads: how hard each is pushed, ‰ of what it holds.
    for c in &couples {
        let rel = sub(omega[c.right as usize], omega[c.left as usize]);
        let closing = i128::from(dot(rel, c.m)).max(0);
        let force = (stiff(c) * closing / i128::from(c.km.max(1))) as i64;
        let load = (force + c.extra) * 1000 / c.holds.max(1);
        let v = &mut w.net.lines[c.line].v[c.at];
        v.load = load.clamp(0, i64::from(i32::MAX)) as i32;
    }
    for p in 0..MAXP {
        if w.plates[p].alive {
            w.plates[p].omega = if w.plates[p].km2 > 0 {
                omega[p]
            } else {
                [0; 3]
            };
            w.plates[p].stage = stage(w.plates[p].omega, w.tick_my);
        }
    }
}

/// What a front holds at `x` (its normal `n` toward the left), and the
/// push an old heavy floor adds to the plates' own (variant C: the
/// edge of old floor beside younger floor or a continent weighs).
fn front_hold(w: &Rigid, l: &Line, x: V3, n: V3) -> (i64, i64) {
    let s = w.s;
    let (lc, la) = w.crust_at(l.left, step(x, n, 40));
    let (rc, ra) = w.crust_at(l.right, step(x, scale(n, -ONE), 40));
    let heat = w.heat[w.sphere.cell_of(x)];
    match (lc == OCEAN, rc == OCEAN) {
        // Two continents: nothing can sink; it piles.
        (false, false) => (3 * slab_full(s), 0),
        (true, false) => (holds(s, la, heat), edge_weight(s, la)),
        (false, true) => (holds(s, ra, heat), edge_weight(s, ra)),
        (true, true) => {
            let (old, young) = if la >= ra { (la, ra) } else { (ra, la) };
            (
                holds(s, old, heat),
                (edge_weight(s, old) - edge_weight(s, young)).max(0),
            )
        }
    }
}
