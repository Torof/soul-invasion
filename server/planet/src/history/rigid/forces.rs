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

/// A slab's crust is basalt, lighter than the mantle by this much,
/// kg/m³, down to this depth, km, and eclogite below it, heavier by
/// this much (Hacker et al. 2003; Ringwood 1975).
const BASALT_KG: i64 = 400;
const ECLOGITE_KM: i64 = 60;
const ECLOGITE_KG: i64 = 150;
/// The residue of melting is lighter than fertile mantle by β = 4 % of
/// its density per unit of melt taken (0.5 to 1 % for a fifth melted,
/// Schutt and Lesher 2006), so ρβ, kg/m³ (Korenaga 2006: a hotter
/// mantle melts more, leaves a thicker light residue, and its plates
/// sink less readily).
const DEPLETED_KG: i64 = 132;
/// A plate's bending at its trench resists, ‰ of a whole old slab's
/// pull, at this speed, µm a year (Conrad and Hager 1999).
const BEND_SHARE: i64 = 400;
const BEND_AT_UM: i64 = 50_000;

/// What a slab of floor `age_my` old hanging `hang_km` weighs beyond the
/// mantle it displaces, kg a m of trench, over a mantle `excess_k` hotter
/// than today's: its cold, ρα ΔT 2√(κt/π) a m² (the half-space, as
/// thick as the plate model lets it grow: [`plate_m`] × 0.486; ρ = 3,300,
/// α = 3 × 10⁻⁵), and its crust, buoyant above [`ECLOGITE_KM`] and
/// heavy below, as thick as the mantle melted it, and the depleted
/// mantle under it.
pub(crate) fn slab_kg_m(age_my: i64, hang_km: i64, excess_k: i64) -> i64 {
    let dt = MANTLE_K + excess_k;
    let cold = 4_815 * dt / 1000 * plate_m(age_my) / 100 * hang_km;
    let crust_m = (CRUST_M + CRUST_M_PER_K * excess_k).max(0);
    let crust = crust_m
        * (ECLOGITE_KG * (hang_km - ECLOGITE_KM).max(0) - BASALT_KG * hang_km.min(ECLOGITE_KM));
    // The mantle the crust was melted from stays in the plate, depleted
    // and lighter: ρβF over the melting column, as much as ρβ × the
    // crust's thickness, at every depth.
    let depleted = DEPLETED_KG * crust_m * hang_km;
    (cold + crust - depleted) * 1000
}

/// What a slab pulls with, ‰ of a whole slab of floor
/// [`Settings::slab_age_my`] old over today's mantle; nothing if its
/// crust holds it up.
pub(crate) fn slab_net(s: &Settings, age_my: i64, hang_km: i64, excess_k: i64) -> i64 {
    let whole = slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0);
    let me = i128::from(slab_kg_m(age_my, hang_km.min(SLAB_FULL_KM), excess_k));
    (me * 1000 / i128::from(whole.max(1))).max(0) as i64
}

/// The ridge's push on floor `age_my` old over a mantle `excess_k`
/// hotter than today's, kg a m (the force over g): ρα ΔT κt (1 +
/// 2ρα ΔT / (π (ρ − `ρ_w`))) (Turcotte and Schubert 2014, 6.405), no more
/// past the age at which the plate stops thickening.
pub(crate) fn ridge_kg_m(age_my: i64, excess_k: i64) -> i64 {
    let dt = MANTLE_K + excess_k;
    let t = age_my.clamp(0, FLAT_MY);
    // ρα κ · 1 My = 3,300 × 3 × 10⁻⁵ × 3.156 × 10⁷ m²; 2ρα / (π 2,300).
    3_124 * dt * t * (1_000_000 + 27 * dt) / 1_000_000
}

/// The age, My, at which the plate model's lithosphere stops
/// thickening ([`plate_m`] reaches 125 km).
pub(crate) const FLAT_MY: i64 = 92;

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
pub(crate) fn edge_weight(s: &Settings, age_my: i64, excess_k: i64) -> i64 {
    slab_full(s) / 1000 * slab_net(s, age_my, plate_m(age_my) / 1000, excess_k)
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
    let (viscosity, strength, x_k) = (w.viscosity(), w.strength(), w.excess_k());
    let full = slab_full(s);
    let whole = slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0);
    // The depth at which the rising mantle starts to melt, m: its
    // potential temperature over a solidus of 1,100 °C at the surface
    // rising 3.5 K a km faster than the adiabat (71 km today).
    let melt_m = (MANTLE_K + x_k - 1_100).max(0) * 1000 * 2 / 7;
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
        // Ridge push, a body force: each column of floor is pushed toward
        // older floor by the slope of what the lithosphere's thickening
        // weighs (the integral of it is the ridge's push at the plate's
        // age), within its plate.
        if w.class[c] == OCEAN && !w.empty[c] {
            let mine = ridge_kg_m(w.age[c], x_k);
            let mut g = [0_i64; 3];
            let mut k = 0_i64;
            for &(n, km) in &sphere.links[c] {
                let n = n as usize;
                if w.plate[n] != p || w.class[n] != OCEAN || w.empty[n] {
                    continue;
                }
                let df = ridge_kg_m(w.age[n], x_k) - mine;
                let dir = normalize(tangent(x, sub(sphere.centre[n], x)));
                g = add(g, scale(dir, df * 1000 / i64::from(km).max(1)));
                k += 1;
            }
            if k > 0 {
                // The gradient, kg/m a km: 2 / k of the sum over the links.
                let slope = norm(g) * 2 / k / 1000;
                let mag = (i128::from(full) * i128::from(slope) * i128::from(sphere.area_km2[c])
                    / i128::from(whole)) as i64;
                let t = torque(x, scale(normalize(g), mag));
                for i in 0..3 {
                    tq[p as usize][i] += t[i];
                }
                parts.push((p, x, t));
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
    let suction = s.slab_suction * 1000 * CELL_KM2 / CELL_KM;
    let mut couples: Vec<Couple> = Vec::new();
    let mut slabs: Vec<(u8, V3, i128)> = Vec::new();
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
                    let net = slab_net(s, i64::from(v.slab_age), i64::from(v.slab_km), x_k);
                    let pull = full / 1000 * net;
                    // Toward the plate that rides, on the plate that sinks;
                    // toward the trench, on the plate that rides.
                    let into_rider = if l.sinks_left { scale(n, -ONE) } else { n };
                    add_force(l.sinking(), scale(into_rider, pull));
                    let draw = suction / 1000 * net;
                    // The slab sinks through the mantle against its drag
                    // (Stokes: as the viscosity, the slab's length and its
                    // speed; a whole slab sinks free at
                    // [`motion::SLAB_DRAIN_UM`] under today's mantle), and
                    // the wedge's flow draws the rider at most as fast:
                    // each holds its plate's motion across the trench.
                    let hang = i64::from(v.slab_km).min(SLAB_FULL_KM);
                    let k_slab = i128::from(full) * i128::from(viscosity) / 1000 * i128::from(hang)
                        / i128::from(SLAB_FULL_KM)
                        * i128::from(km)
                        / i128::from(motion::SLAB_DRAIN_UM);
                    let k_wedge =
                        k_slab * i128::from(s.slab_suction) / i128::from(s.slab_pull.max(1));
                    // The plate bends into its trench against its own
                    // stiffness (Conrad and Hager 1999: dissipation as
                    // η_l u² (h/R)³, some 40 % of an old slab's pull at
                    // 50 mm a year). Its stiff lid is as thick as its
                    // cold or as the mantle melted dry under its ridge,
                    // whichever is more (Korenaga 2006).
                    let h = i128::from(plate_m(i64::from(v.slab_age)).max(melt_m));
                    let h0 = i128::from(plate_m(s.slab_age_my).max(1));
                    let k_bend =
                        i128::from(full) * i128::from(BEND_SHARE) / 1000 * h * h / h0 * h / h0 / h0
                            * i128::from(km)
                            / i128::from(BEND_AT_UM);
                    let m = cross(x, n);
                    slabs.push((l.sinking(), m, k_slab + k_bend));
                    slabs.push((l.riding(), m, k_wedge));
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
                LineKind::Ridge => {}
                LineKind::Front => {
                    let (hold, extra) = front_hold(w, l, x, n);
                    let (hold, extra) = (hold * strength / 1000, extra);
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
    let one = i128::from(ONE);
    for (p, m, k) in slabs {
        let mm = m.map(i128::from);
        for i in 0..3 {
            for j in 0..3 {
                drag[p as usize][i][j] += k * mm[i] * mm[j] / (one * one);
            }
        }
    }
    // The joint solve, round after round: each plate against its drag and
    // its couples, the others' turns as they last were.
    let alive: Vec<usize> = (0..MAXP)
        .filter(|&p| w.plates[p].alive && w.plates[p].km2 > 0)
        .collect();
    let mut omega: Vec<V3> = (0..MAXP).map(|p| w.plates[p].omega).collect();
    let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
    for _ in 0..ROUNDS {
        for &p in &alive {
            // The mantle's drag, Newtonian: as the speed.
            let mut m = drag[p];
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
    let x_k = w.excess_k();
    match (lc == OCEAN, rc == OCEAN) {
        // Two continents: nothing can sink; it piles.
        (false, false) => (3 * slab_full(s), 0),
        (true, false) => (holds(s, la, heat), edge_weight(s, la, x_k)),
        (false, true) => (holds(s, ra, heat), edge_weight(s, ra, x_k)),
        (true, true) => {
            let (old, young) = if la >= ra { (la, ra) } else { (ra, la) };
            (
                holds(s, old, heat),
                (edge_weight(s, old, x_k) - edge_weight(s, young, x_k)).max(0),
            )
        }
    }
}
