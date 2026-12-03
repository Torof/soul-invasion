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
    3_124_440 * dt * t * (1_000_000 + 27 * dt) / 1_000_000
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

/// Continental crust is lighter than the mantle by this much, kg/m³
/// (2,800 against 3,300: what holds a continent up, Cloos 1993).
const CRUST_LIGHTER_KG: i64 = OCEAN_KG - CONTINENT_KG;

/// What the slab at a trench's point pulls with, ‰ of a whole slab
/// ([`slab_net`]), less what the light crust it swallowed holds up: the
/// crust's buoyancy, ρ difference × its cross-section, against the
/// slab's net weight (Cloos 1993: a continent's crust swallowed at a
/// trench holds its slab up; the weight it bears is not passed on to the
/// plates). Nothing once the crust holds the whole slab.
pub(crate) fn held_net(s: &Settings, v: &Vx, excess_k: i64) -> i64 {
    let whole = i128::from(slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0));
    let hang = i64::from(v.slab_km).min(SLAB_FULL_KM);
    let me = i128::from(slab_kg_m(i64::from(v.slab_age), hang, excess_k))
        - i128::from(CRUST_LIGHTER_KG) * i128::from(v.crust_in) * 1_000_000;
    (me * 1000 / whole.max(1)).max(0) as i64
}

/// The model's continental crust, m (`CONTINENT_THICK`, tenths of a km).
const CONTINENT_M: i64 = super::super::crust::CONTINENT_THICK as i64 * 100;

/// The weight of a range of continental crust thickened to `h_m`, kg a m
/// (the force over g): its excess potential energy over a crust of
/// [`CONTINENT_M`] in isostasy, ½ ρc (1 − ρc / ρm) (H² − H₀²) (Molnar
/// and Lyon-Caen 1988: Tibet's, some 5 to 7 × 10¹² N a m, is what India
/// pushes against). A range pushes its two sides apart: a collision
/// holds the more, the thicker its crust has grown.
pub(crate) fn range_kg_m(h_m: i64) -> i64 {
    let d = i128::from((h_m * h_m - CONTINENT_M * CONTINENT_M).max(0));
    (d * i128::from(CONTINENT_KG) * i128::from(CRUST_LIGHTER_KG) / i128::from(OCEAN_KG) / 2) as i64
}

/// The crust a plate shows at `x`, m thick (a continent's, if it shows
/// no column).
fn crust_m_at(w: &Rigid, p: u8, x: V3) -> i64 {
    match w.carried.at(w.sphere, p, x, w.tick) {
        Shown::Col(i) => i64::from(w.carried.cols[i].rock.thick) * 100,
        _ => CONTINENT_M,
    }
}

/// What a collision holds per km, two continents against each other,
/// nothing able to sink, in the forces' units (before the mantle's
/// heat): the continental lithosphere's strength, as a front's of the
/// age at which floor stops thickening (the choice of section 20), and
/// the weight of the range its crust has grown into, the thicker side's
/// (1 December 2026, step 2 of the study: before, three whole slabs, a
/// wall no force could move, and no collision ever ended).
pub(crate) fn collision_holds(w: &Rigid, l: &Line, x: V3, n: V3) -> i64 {
    let s = w.s;
    let heat = w.heat[w.sphere.cell_of(x)];
    let h = crust_m_at(w, l.left, step(x, n, 40)).max(crust_m_at(
        w,
        l.right,
        step(x, scale(n, -ONE), 40),
    ));
    let whole = slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0);
    let range =
        (i128::from(slab_full(s)) * i128::from(range_kg_m(h)) / i128::from(whole.max(1))) as i64;
    holds(s, FLAT_MY, heat) * w.strength() / 1000 + range
}

/// The mantle that must flow around a slab's edges to let its hinge go
/// back or forth resists it. A point of the hinge `d` km from the nearer
/// edge of a slab `W` km wide pushes its mantle sideways to that edge:
/// the toroidal cell's resistance there goes as d (W − d) / W, nothing at
/// the edges, most in the middle, W / 6 on the mean, so a whole slab's
/// brake goes as W², its weight as W, and its hinge's speed as 1 / W
/// (Schellart et al. 2010, Science 329:316: Vsp ∝ W^(2/3), Vt ∝ 1/W);
/// the trench retreats fast only near its slab's edges and the middle of
/// a wide slab stands nearly still (Schellart et al. 2007, Nature
/// 446:308: narrow slabs of 1,500 km or less retreat fast, slabs of
/// 4,000 km or more nearly stationary in the middle; retreat of 60 to
/// 160 mm a year seen only within 1,200 km of an edge, under 20 mm a
/// year past 2,000 km; Stegman et al. 2006, G³ 7 Q03012). Per km of
/// trench, the brake is the slab's own Stokes drag sinking edgewise
/// (`k_slab`) times d (W − d) / W over this length, km: a hinge left to
/// its own slab alone then goes back at the slab's free sinking speed
/// times this length over d (W − d) / W, 50 mm a year × 1,000 km / d near
/// an edge, which passes through the fastest retreat measured on the
/// Earth (Tonga, 165 mm a year 300 km from its slab's northern edge) and
/// under 25 mm a year past 2,000 km (Schellart et al. 2008, Earth-Sci.
/// Rev. 88:118, the Indo-Atlantic hotspot frame). Fitted by us on those
/// two readings.
const TOROIDAL_KM: i64 = 1_000;

/// How far a point lies into its slab: `l` and `r` km of slab on either
/// side of it, d (W − d) / W, km.
pub(crate) fn into_slab_km(l: i64, r: i64) -> i64 {
    let (l, r) = (l.max(0), r.max(0));
    if l + r == 0 { 0 } else { l * r / (l + r) }
}

/// The depth at which the rising mantle starts to melt, m, over a
/// mantle `x_k` hotter than today's: its potential temperature over a
/// solidus of 1,100 °C at the surface rising 3.5 K a km faster than the
/// adiabat (71 km today).
pub(crate) fn melt_m(x_k: i64) -> i64 {
    (MANTLE_K + x_k - 1_100).max(0) * 1000 * 2 / 7
}

/// A trench segment's slab brakes, `km` long, at point `v`, `into_km`
/// into its slab ([`into_slab_km`]): the viscous link between its two
/// plates (the slab's Stokes drag and the plate's bending) and the
/// mantle's brake on the riding plate's motion across it (the flow
/// around the slab's edges).
pub(crate) fn slab_brakes(
    s: &Settings,
    v: &Vx,
    km: i64,
    into_km: i64,
    viscosity: i64,
    melt_m: i64,
) -> (i128, i128) {
    let full = slab_full(s);
    // The slab sinks through the mantle against its drag (Stokes: as the
    // viscosity, the slab's length and its speed; a whole slab sinks free
    // at [`motion::SLAB_DRAIN_UM`] under today's mantle), at the speed the
    // two plates close: the brake is between them. No wedge suction
    // besides: the weight of a slab in the upper mantle is passed to the
    // plates whole, as pull (Conrad and Lithgow-Bertelloni 2002); the
    // wedge's flow is how part of it reaches the rider, already counted in
    // the push (2 December 2026, decision 2).
    let hang = i64::from(v.slab_km).min(SLAB_FULL_KM);
    let k_slab = i128::from(full) * i128::from(viscosity) / 1000 * i128::from(hang)
        / i128::from(SLAB_FULL_KM)
        * i128::from(km)
        / i128::from(motion::SLAB_DRAIN_UM);
    // The hinge goes back or forth with the rider: the mantle around the
    // slab's edges brakes the rider's motion across the trench (decision 1
    // of 2 December 2026, the brake of step 4 brought forward).
    let k_tor = k_slab * i128::from(into_km) / i128::from(TOROIDAL_KM);
    // The plate bends into its trench against its own stiffness (Conrad
    // and Hager 1999: dissipation as η_l u² (h/R)³, some 40 % of an old
    // slab's pull at 50 mm a year), u the speed it goes through the hinge,
    // the plates' closing. Its stiff lid is as thick as its cold or as the
    // mantle melted dry under its ridge, whichever is more (Korenaga 2006).
    let h = i128::from(plate_m(i64::from(v.slab_age)).max(melt_m));
    let h0 = i128::from(plate_m(s.slab_age_my).max(1));
    let k_bend = i128::from(full) * i128::from(BEND_SHARE) / 1000 * h * h / h0 * h / h0 / h0
        * i128::from(km)
        / i128::from(BEND_AT_UM);
    (k_slab + k_bend, k_tor)
}

/// The root of `x` in a union of sets.
fn find(up: &mut [usize], x: usize) -> usize {
    let mut r = x;
    while up[r] != r {
        r = up[r];
    }
    let mut y = x;
    while up[y] != r {
        let z = up[y];
        up[y] = r;
        y = z;
    }
    r
}

/// Each line's slab width, km: the length of trench, continuous through
/// the network's nodes, under which one same plate sinks, between the
/// slab's true edges (where that plate stops sinking along the trench),
/// not between two nodes. Zero for lines that are not trenches.
pub(crate) fn slab_widths(net: &Net) -> Vec<i64> {
    let n = net.lines.len();
    let sinks = |l: &Line| matches!(l.kind, LineKind::Trench | LineKind::Collision);
    let mut up: Vec<usize> = (0..n).collect();
    let mut at: std::collections::BTreeMap<(u32, u8), usize> = std::collections::BTreeMap::new();
    for (k, l) in net.lines.iter().enumerate() {
        if !sinks(l) {
            continue;
        }
        for node in [l.a, l.b] {
            match at.get(&(node, l.sinking())) {
                Some(&j) => {
                    let (a, b) = (find(&mut up, j), find(&mut up, k));
                    up[a] = b;
                }
                None => {
                    at.insert((node, l.sinking()), k);
                }
            }
        }
    }
    let mut km = vec![0_i64; n];
    for (k, l) in net.lines.iter().enumerate() {
        if sinks(l) {
            let r = find(&mut up, k);
            km[r] += l.km();
        }
    }
    (0..n)
        .map(|k| {
            if sinks(&net.lines[k]) {
                km[find(&mut up, k)]
            } else {
                0
            }
        })
        .collect()
}

/// Each line's slab beyond its two ends, km: the trench and collision
/// under which the same plate sinks, continuing through the node at its
/// first point (`.0`) and through the node at its last (`.1`), the line
/// itself not counted. A point `s` km along a line `L` km long has
/// `.0 + s` km of its slab on one side and `.1 + L − s` on the other
/// ([`into_slab_km`]). (0, 0) for the other lines. Where a slab forks,
/// both branches count; a ring counts twice.
pub(crate) fn slab_reach(net: &Net) -> Vec<(i64, i64)> {
    let n = net.lines.len();
    let sinks = |l: &Line| matches!(l.kind, LineKind::Trench | LineKind::Collision);
    let km: Vec<i64> = net.lines.iter().map(Line::km).collect();
    let mut at: std::collections::BTreeMap<(u32, u8), Vec<usize>> =
        std::collections::BTreeMap::new();
    for (k, l) in net.lines.iter().enumerate() {
        if sinks(l) {
            for node in [l.a, l.b] {
                at.entry((node, l.sinking())).or_default().push(k);
            }
        }
    }
    let mut seen = vec![false; n];
    let mut beyond = |k: usize, node: u32| -> i64 {
        let p = net.lines[k].sinking();
        seen.fill(false);
        seen[k] = true;
        let mut todo = vec![node];
        let mut sum = 0;
        while let Some(x) = todo.pop() {
            for &j in at.get(&(x, p)).map_or(&[][..], Vec::as_slice) {
                if seen[j] {
                    continue;
                }
                seen[j] = true;
                sum += km[j];
                let l = &net.lines[j];
                todo.push(if l.a == x { l.b } else { l.a });
            }
        }
        sum
    };
    (0..n)
        .map(|k| {
            let l = &net.lines[k];
            if sinks(l) {
                (beyond(k, l.a), beyond(k, l.b))
            } else {
                (0, 0)
            }
        })
        .collect()
}

/// Faults on the plates' edges are weak: their friction, with the water
/// in them, is some 0.03 to 0.2 in the global models of the lithosphere
/// that fit the plates' motions and stresses (Bird 1998), far below
/// Byerlee's 0.6 to 0.85 in the laboratory, as the heat flow of mature
/// faults also says (Lachenbruch and Sass 1980). Decided by us: 0.1, ‰.
const FAULT_FRICTION: i64 = 100;
/// A fault slips by friction down to the depth where its rock flows:
/// the 600 °C isotherm in the ocean's mantle (oceanic transforms quake no
/// deeper, Abercrombie and Ekström 2001), some 15 to 20 km in continental
/// crust (quartz flows past ~350 °C). Decided by us: 20 km, m.
pub(crate) const CONTINENT_BRITTLE_M: i64 = 20_000;
/// Rock densities over the brittle depth, kg/m³: the ocean's lithosphere
/// (mostly mantle), continental crust.
pub(crate) const OCEAN_KG: i64 = 3_300;
pub(crate) const CONTINENT_KG: i64 = 2_800;
/// √(κ · 1 My), m (κ = 10⁻⁶ m²/s).
pub(crate) const DIFFUSION_M: i64 = 5_618;

/// The depth of the 600 °C isotherm under floor `age_my` old, m, given
/// erf⁻¹(600 / ΔT) in millionths (the half-space: z = 2 √(κt) erf⁻¹(T/ΔT),
/// no deeper than the plate model lets it go).
pub(crate) fn brittle_m(age_my: i64, erfinv: i64) -> i64 {
    2 * DIFFUSION_M * (age_my.clamp(0, FLAT_MY) * 1_000_000).isqrt() / 1000 * erfinv / 1_000_000
}

/// A fault's resistance to sliding, kg a m (the force over g): Coulomb's
/// friction on its plane, the rock's weight pressing it, from the surface
/// to the depth its rock flows: μ ρ g H² / 2, H and ρ the mean of its
/// two walls (a fault's heat is its walls' mean).
pub(crate) fn shear_kg_m(walls: [(u8, i64); 2], erfinv: i64) -> i64 {
    let (mut h, mut rho) = (0, 0);
    for (class, age) in walls {
        if class == OCEAN {
            h += brittle_m(age, erfinv);
            rho += OCEAN_KG;
        } else {
            h += CONTINENT_BRITTLE_M;
            rho += CONTINENT_KG;
        }
    }
    let (h, rho) = (h / 2, rho / 2);
    (i128::from(FAULT_FRICTION) * i128::from(rho) * i128::from(h) * i128::from(h) / 2 / 1000) as i64
}

/// The megathrust, the fault a slab slides down under the riding plate
/// (carried from the tissue, 2 December 2026; step R1 of the rigid plan):
/// an effective friction of 0.03, pore pressure included (0.03 to 0.05:
/// Wang and Hu 2006; Gao and Wang 2014), ppm; on the lithostatic load of
/// a fore-arc of 2,800 kg/m³; down to 40 km, where the interface stops
/// sticking; along a plane dipping 20° (the seismogenic megathrust dips 10
/// to 30°, Hayes et al. 2018, Slab2). No ductile layer: the hot mantle
/// wedge under it does not hold. Its mean shear stress, μ'ρgD/2, is 16.5
/// megapascals (Lamb 2006 found 7 to 15 from the fore-arcs' relief).
pub(crate) const MEGATHRUST_MU_PPM: i64 = 30_000;
/// See [`MEGATHRUST_MU_PPM`].
pub(crate) const FOREARC_KG_M3: i64 = 2_800;
/// See [`MEGATHRUST_MU_PPM`].
pub(crate) const MEGATHRUST_KM: i64 = 40;
/// sin 20°, ppm. See [`MEGATHRUST_MU_PPM`].
pub(crate) const MEGATHRUST_SIN_PPM: i64 = 342_020;

/// What the megathrust holds against the slab's slip, kg a m of trench
/// (force over g): μ' ρ D² / (2 sin θ), the friction on the load summed
/// down the plane to the depth D. It holds the same across the trench
/// (the slab going down) and along it (an oblique slab's strike-slip):
/// each way is held as by its own fault, so an oblique slip is held up
/// to √2 more than one Coulomb fault would hold it (simplified: the
/// rigid model's couples are one-way).
pub(crate) fn megathrust_kg_m() -> i64 {
    let d = i128::from(MEGATHRUST_KM * 1000);
    (i128::from(MEGATHRUST_MU_PPM) * i128::from(FOREARC_KG_M3) * d * d
        / (2 * i128::from(MEGATHRUST_SIN_PPM))) as i64
}

/// The megathrust's hold in the forces' units (`full`, a whole slab's
/// pull, for `whole` kg a m).
pub(crate) fn megathrust_holds(full: i64, whole: i64) -> i64 {
    (i128::from(full) * i128::from(megathrust_kg_m()) / i128::from(whole.max(1))) as i64
}

/// A front's stiffness: it closes at 1 mm a year when it bears what it
/// holds.
pub(crate) const STIFF_UM: i64 = 1_000;

/// At most this many steps of the joint solve.
const GUESSES: usize = 60;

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
    /// A fault's friction against its plates sliding along it (`m` is
    /// then `x × t`, t along the line): it resists both ways and never
    /// opens.
    shear: bool,
}

/// A slab's brake between its two plates, the riding one `a` and the
/// sinking one `b`: a viscous link, its force `k` times their closing
/// across the trench, `(ω_b − ω_a) · m` with `m = x × u`, u toward the
/// riding plate; it bears both ways and never yields.
struct Link {
    a: u8,
    b: u8,
    m: V3,
    k: i128,
}

/// A plate's turn, the mantle's (none) for [`NONE`].
fn turn_of(om: &[V3], p: u8) -> V3 {
    if p == NONE { [0; 3] } else { om[p as usize] }
}

/// How fast a couple's plates close at the turns `om`.
fn closing(om: &[V3], c: &Couple) -> i64 {
    dot(sub(turn_of(om, c.right), turn_of(om, c.left)), c.m)
}

/// How fast a link's plates close at the turns `om`.
fn link_closing(om: &[V3], l: &Link) -> i64 {
    dot(sub(turn_of(om, l.b), turn_of(om, l.a)), l.m)
}

/// The plates' turns at this step.
pub(crate) fn solve(w: &mut Rigid) {
    let s = w.s;
    let sphere = w.sphere;
    // Drag, and the forces on the area.
    let (viscosity, x_k) = (w.viscosity(), w.excess_k());
    let full = slab_full(s);
    let whole = slab_kg_m(s.slab_age_my, SLAB_FULL_KM, 0);
    // The depth at which the rising mantle starts to melt, m: its
    // potential temperature over a solidus of 1,100 °C at the surface
    // rising 3.5 K a km faster than the adiabat (71 km today).
    let melt_m = melt_m(x_k);
    let erfinv = erfinv_micro(MECHANICAL_C * 1_000_000 / (MANTLE_K + x_k).max(MECHANICAL_C + 1));
    // Each run of cells and of lines on its own thread; the sums are
    // exact (integers), the lists kept in order.
    let zero = || {
        (
            vec![[[0_i128; 3]; 3]; MAXP],
            vec![[0_i128; 3]; MAXP],
            Vec::<(u8, V3, [i128; 3])>::new(),
            vec![[[0_i128; 3]; 4]; MAXP],
        )
    };
    let cells = {
        let w = &*w;
        par::runs(CELLS, |r| {
            let (mut drag, mut tq, mut parts, mut by_kind) = zero();
            for c in r {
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
                        by_kind[p as usize][3][i] += t[i];
                    }
                    parts.push((p, x, t));
                }
            }
            (drag, tq, parts, by_kind)
        })
    };
    let reach = slab_reach(&w.net);
    let lines = {
        let w = &*w;
        let reach = &reach;
        par::runs_least(w.net.lines.len(), 8, |r| {
            let (_, mut tq, mut parts, mut by_kind) = zero();
            let mut couples: Vec<Couple> = Vec::new();
            let mut links: Vec<Link> = Vec::new();
            let mut slabs: Vec<(u8, V3, i128)> = Vec::new();
            for k in r {
                let l = &w.net.lines[k];
                let total = l.km();
                let mut along = 0_i64;
                for i in 0..l.v.len() - 1 {
                    let (a, b) = (l.v[i].p, l.v[i + 1].p);
                    let x = mid(a, b);
                    let km = arc_km(a, b);
                    let s_mid = along + km / 2;
                    along += km;
                    let n = left_normal(a, b);
                    let mut add_force = |p: u8, f: V3, kind: usize| {
                        let t = torque(x, f).map(|v| v * i128::from(km));
                        for j in 0..3 {
                            tq[p as usize][j] += t[j];
                            by_kind[p as usize][kind][j] += t[j];
                        }
                        parts.push((p, x, t));
                    };
                    // Ridge push: the lithosphere's weight, thickening as it ages,
                    // pushes each column toward older floor (Turcotte and Schubert
                    // 2014, 6.405). Summed over a rigid plate, the push of its
                    // inside cancels column against column and what is left is
                    // its edge's (Stokes's theorem on the sphere: ∫ x × ∇U dA =
                    // ∮ U x × ν ds): on each side of each line, the plate is
                    // pushed out across it as much as its floor there weighs
                    // beyond a ridge's. A continent's edge is counted as standing
                    // as high as a ridge (a continent a few hundred metres high
                    // has a ridge's potential energy, Coblentz et al. 1994).
                    let mut walls = [(OCEAN, 0_i64); 2];
                    for (k, (p, inward)) in [(l.left, n), (l.right, scale(n, -ONE))]
                        .into_iter()
                        .enumerate()
                    {
                        if p == NONE || !w.plates[p as usize].alive {
                            continue;
                        }
                        let (class, age) = w.crust_at(p, step(x, inward, 40));
                        walls[k] = (class, age);
                        if class != OCEAN {
                            continue;
                        }
                        let u = i128::from(ridge_kg_m(age, x_k));
                        let mag = (i128::from(full) * u / i128::from(whole)) as i64;
                        add_force(p, scale(inward, -mag), 2);
                    }
                    // Friction on the fault, against the two plates sliding
                    // along it: on fronts, collisions, trenches (along their
                    // strike) and the transform faults of ridges; a ridge's
                    // spreading piece is molten and holds nothing. Its slip is
                    // (ω_right − ω_left) × x · t = (ω_right − ω_left) · (x × t),
                    // t along the line, and x × t is the left normal itself.
                    if l.kind != LineKind::Ridge || l.v[i].transform {
                        // A trench slides on its megathrust, not on a
                        // fault through its two plates' columns.
                        let f = if l.kind == LineKind::Trench {
                            megathrust_kg_m()
                        } else {
                            shear_kg_m(walls, erfinv)
                        };
                        let holds = (i128::from(full) * i128::from(f) / i128::from(whole)) as i64;
                        if holds > 0 {
                            couples.push(Couple {
                                left: l.left,
                                right: l.right,
                                m: n,
                                km,
                                holds,
                                line: k,
                                at: i,
                                extra: 0,
                                shear: true,
                            });
                        }
                    }
                    match l.kind {
                        LineKind::Trench | LineKind::Collision => {
                            let v = &l.v[i];
                            let net = held_net(s, v, x_k);
                            let pull = full / 1000 * net;
                            // The slab is a motor and a brake between its two
                            // plates (1 December 2026, decision 1 of the
                            // study): a trench is the riding plate's edge, so
                            // the slab sinks as fast as the two plates close
                            // across it, Vs = Vsp + Vt, the sinking plate
                            // coming on and the hinge going back with the
                            // plate that rides (Schellart et al. 2008). Its
                            // weight's work is its net weight times Vs: it
                            // pushes the two plates toward each other with
                            // that weight, toward the riding plate on the
                            // plate that sinks, toward the trench on the
                            // plate that rides. One weight, shared as each
                            // side resists, not a pull on the one plate and a
                            // rollback of its own besides.
                            let into_rider = if l.sinks_left { scale(n, -ONE) } else { n };
                            add_force(l.sinking(), scale(into_rider, pull), 0);
                            add_force(l.riding(), scale(into_rider, -pull), 0);
                            // The slab's brakes: between its plates, and the
                            // mantle's on the rider ([`slab_brakes`]).
                            let into = into_slab_km(reach[k].0 + s_mid, reach[k].1 + total - s_mid);
                            let (k_link, k_tor) = slab_brakes(s, v, km, into, viscosity, melt_m);
                            let m = cross(x, n);
                            links.push(Link {
                                a: l.riding(),
                                b: l.sinking(),
                                m: cross(x, into_rider),
                                k: k_link,
                            });
                            slabs.push((l.riding(), m, k_tor));
                            // The megathrust holds the slab's going down:
                            // it resists the plates closing across the
                            // trench, up to what its friction holds, and
                            // so presses the fore-arc toward the plate
                            // behind it.
                            if l.kind == LineKind::Trench {
                                couples.push(Couple {
                                    left: l.left,
                                    right: l.right,
                                    m: cross(x, n),
                                    km,
                                    holds: megathrust_holds(full, whole),
                                    line: k,
                                    at: i,
                                    extra: 0,
                                    shear: false,
                                });
                            }
                            if l.kind == LineKind::Collision {
                                couples.push(Couple {
                                    left: l.left,
                                    right: l.right,
                                    m: cross(x, n),
                                    km,
                                    holds: collision_holds(w, l, x, n),
                                    line: k,
                                    at: i,
                                    extra: 0,
                                    shear: false,
                                });
                            }
                        }
                        LineKind::Ridge => {}
                        LineKind::Front => {
                            let (hold, extra) = front_hold(w, l, x, n);
                            couples.push(Couple {
                                left: l.left,
                                right: l.right,
                                m: cross(x, n),
                                km,
                                holds: hold,
                                line: k,
                                at: i,
                                extra,
                                shear: false,
                            });
                        }
                    }
                }
            }
            (tq, parts, by_kind, couples, links, slabs)
        })
    };
    let (mut drag, mut tq, mut parts, mut by_kind) = zero();
    let mut couples: Vec<Couple> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    let mut slabs: Vec<(u8, V3, i128)> = Vec::new();
    let sum = |t: &[[i128; 3]],
               b: &[[[i128; 3]; 4]],
               tq: &mut Vec<[i128; 3]>,
               by: &mut Vec<[[i128; 3]; 4]>| {
        for p in 0..MAXP {
            for j in 0..3 {
                tq[p][j] += t[p][j];
                for kind in 0..4 {
                    by[p][kind][j] += b[p][kind][j];
                }
            }
        }
    };
    for (d, t, pa, b) in cells {
        for p in 0..MAXP {
            for i in 0..3 {
                for j in 0..3 {
                    drag[p][i][j] += d[p][i][j];
                }
            }
        }
        sum(&t, &b, &mut tq, &mut by_kind);
        parts.extend(pa);
    }
    for (t, pa, b, c, li, sl) in lines {
        sum(&t, &b, &mut tq, &mut by_kind);
        parts.extend(pa);
        couples.extend(c);
        links.extend(li);
        slabs.extend(sl);
    }
    w.parts = parts;
    let one = i128::from(ONE);
    let mut tor = vec![[[0_i128; 3]; 3]; MAXP];
    for (p, m, k) in slabs {
        let mm = m.map(i128::from);
        for i in 0..3 {
            for j in 0..3 {
                drag[p as usize][i][j] += k * mm[i] * mm[j] / (one * one);
                tor[p as usize][i][j] += k * mm[i] * mm[j] / (one * one);
            }
        }
    }
    // The joint solve. A front or a collision bears what stops its two
    // plates closing, as stiff as the lithosphere, and never more than it
    // holds; it never pulls. The plates' turns are the one set at which
    // every plate's forces, drag and couples balance, found together:
    // each couple's state (open, bearing, yielding) is guessed, the
    // linear system of all plates solved at once, the states read again
    // from the turns found, until they hold.
    let alive: Vec<usize> = (0..MAXP)
        .filter(|&p| w.plates[p].alive && w.plates[p].km2 > 0)
        .collect();
    let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
    let start: Vec<V3> = (0..MAXP).map(|p| w.plates[p].omega).collect();
    let (omega, rounds, settled) = joint(&alive, &drag, &tq, &couples, &links, &stiff, &start);
    if super::probe::on() {
        // What the couples give each plate at the turns found.
        let mut capped = vec![0_u32; MAXP];
        let mut ctq = vec![[0_i128; 3]; MAXP];
        // The same by kind: slab links, faults, fronts, collisions,
        // megathrusts (across and along their trench).
        let mut by_couple = vec![[[0_i128; 3]; 5]; MAXP];
        for c in &couples {
            let kind = if w.net.lines[c.line].kind == LineKind::Trench {
                4
            } else if c.shear {
                1
            } else if w.net.lines[c.line].kind == LineKind::Collision {
                3
            } else {
                2
            };
            let closing = closing(&omega, c);
            if closing <= 0 && !c.shear {
                continue;
            }
            let k = stiff(c);
            let most = i128::from(c.holds) * i128::from(c.km);
            for p in [c.left, c.right] {
                if p != NONE && (k * i128::from(closing)).abs() > most {
                    capped[p as usize] += 1;
                }
            }
            let force = (k * i128::from(closing)).clamp(-most, most);
            for j in 0..3 {
                let f = force * i128::from(c.m[j]) / i128::from(ONE);
                ctq[c.right as usize][j] -= f;
                by_couple[c.right as usize][kind][j] -= f;
                if c.left != NONE {
                    ctq[c.left as usize][j] += f;
                    by_couple[c.left as usize][kind][j] += f;
                }
            }
        }
        // The slabs' brakes count with the couples.
        for lk in &links {
            let force = lk.k * i128::from(link_closing(&omega, lk));
            for j in 0..3 {
                let f = force * i128::from(lk.m[j]) / i128::from(ONE);
                ctq[lk.b as usize][j] -= f;
                ctq[lk.a as usize][j] += f;
                by_couple[lk.b as usize][0][j] -= f;
                by_couple[lk.a as usize][0][j] += f;
            }
        }
        let last = vec![if settled { 0 } else { 1000 * rounds as i64 }; MAXP];
        *super::probe::F.lock().expect("probe") = Some(super::probe::Forces {
            drag: drag.clone(),
            tq: by_kind,
            tor,
            by_couple,
            couples: ctq,
            capped,
            last,
        });
    }
    super::probe::with(|t| {
        t.solves += 1;
        t.unsettled += u32::from(!settled);
    });
    // The fronts' loads: how hard each is pushed, ‰ of what it holds.
    let trench: Vec<bool> = w
        .net
        .lines
        .iter()
        .map(|l| l.kind == LineKind::Trench)
        .collect();
    for c in couples
        .iter()
        .filter(|c| !c.shear && c.left != NONE && !trench[c.line])
    {
        let closing = i128::from(closing(&omega, c)).max(0);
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
    let (x_k, strength) = (w.excess_k(), w.strength());
    // A back-arc's front lies in the arc's hot lithosphere, whatever its
    // crust: it holds what the arc holds, and no edge weighs on it.
    if l.backarc() {
        return (super::backarc::arc_holds(w, x), 0);
    }
    match (lc == OCEAN, rc == OCEAN) {
        // Two continents: nothing can sink; it piles, and holds what a
        // collision holds.
        (false, false) => (collision_holds(w, l, x, n), 0),
        (true, false) => (
            holds(s, la, heat) * strength / 1000,
            edge_weight(s, la, x_k),
        ),
        (false, true) => (
            holds(s, ra, heat) * strength / 1000,
            edge_weight(s, ra, x_k),
        ),
        (true, true) => {
            let (old, young) = if la >= ra { (la, ra) } else { (ra, la) };
            (
                holds(s, old, heat) * strength / 1000,
                (edge_weight(s, old, x_k) - edge_weight(s, young, x_k)).max(0),
            )
        }
    }
}

/// How a couple stands at a set of turns: open (its plates part or keep
/// their distance), bearing (closing, it holds them as a stiff spring),
/// yielding (it bears what it holds and no more).
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Bears,
    /// Yielding, its force on the right plate against its closing (or
    /// its slip), or the other way (a fault slipping back).
    Yields,
    YieldsBack,
}

/// The plates' turns at which drag, forces and couples balance, all
/// plates together, from the turns `start`; how many steps it took, and
/// whether it was found exactly (else the last, closer than any before).
///
/// The balance is the lowest point of one convex sum: the drag's work,
/// less the forces', plus each couple's (nothing while open, a spring's
/// while bearing, its strength times its closing once yielding). Each
/// step guesses the couples' states where it stands and solves the
/// linear system of all plates at once (Newton's step), then goes along
/// it only as far as the sum still falls (a couple guessed bearing that
/// would open, or yield, is caught there): the turns never jump past the
/// balance, and the states settle.
fn joint(
    alive: &[usize],
    drag: &[[[i128; 3]; 3]],
    tq: &[[i128; 3]],
    couples: &[Couple],
    links: &[Link],
    stiff: &dyn Fn(&Couple) -> i128,
    start: &[V3],
) -> (Vec<V3>, usize, bool) {
    let mut omega: Vec<V3> = vec![[0; 3]; MAXP];
    let mut at = [usize::MAX; MAXP];
    for (i, &p) in alive.iter().enumerate() {
        at[p] = i;
        omega[p] = start[p];
    }
    let n = 3 * alive.len();
    if n == 0 {
        return (omega, 0, true);
    }
    let one = i128::from(ONE);
    // How fast a step `d` closes a couple.
    let rate_of = |d: &[V3], c: &Couple| dot(sub(turn_of(d, c.right), turn_of(d, c.left)), c.m);
    let state_at = |om: &[V3], c: &Couple| {
        let closing = closing(om, c);
        let most = i128::from(c.holds) * i128::from(c.km);
        if closing <= 0 && !c.shear {
            State::Open
        } else if stiff(c) * i128::from(closing) > most {
            State::Yields
        } else if stiff(c) * i128::from(closing) < -most {
            State::YieldsBack
        } else {
            State::Bears
        }
    };
    // The slope of the sum along `d` at `om`: the drag's and forces'
    // part, and each couple's force times how fast `d` closes it.
    let slope = |om: &[V3], d: &[V3]| -> i128 {
        let mut s = 0_i128;
        for &p in alive {
            for r in 0..3 {
                let row: i128 = (0..3).map(|c| drag[p][r][c] * i128::from(om[p][c])).sum();
                s += i128::from(d[p][r]) * (row - tq[p][r]);
            }
        }
        for c in couples {
            let closing = closing(om, c);
            if closing <= 0 && !c.shear {
                continue;
            }
            let most = i128::from(c.holds) * i128::from(c.km);
            let f = (stiff(c) * i128::from(closing)).clamp(-most, most);
            s += f * i128::from(rate_of(d, c));
        }
        for l in links {
            s += l.k * i128::from(link_closing(om, l)) * i128::from(link_closing(d, l));
        }
        s
    };
    let mut steps = 0;
    let mut settled = false;
    while steps < GUESSES {
        steps += 1;
        let state: Vec<State> = couples.iter().map(|c| state_at(&omega, c)).collect();
        let mut a = vec![vec![0_i128; n]; n];
        let mut b = vec![0_i128; n];
        for (i, &p) in alive.iter().enumerate() {
            for r in 0..3 {
                for c in 0..3 {
                    a[3 * i + r][3 * i + c] = drag[p][r][c];
                }
                b[3 * i + r] = tq[p][r];
            }
        }
        // The slabs' links: −k (m mᵀ)(ω_b − ω_a) on b, the opposite on a.
        // A plate not solved (no area) stands still.
        for lk in links {
            let (ia, ib) = (at[lk.a as usize], at[lk.b as usize]);
            let mm: [i128; 3] = lk.m.map(i128::from);
            for i in 0..3 {
                for j in 0..3 {
                    let kk = lk.k * mm[i] * mm[j] / (one * one);
                    if ib != usize::MAX {
                        a[3 * ib + i][3 * ib + j] += kk;
                        if ia != usize::MAX {
                            a[3 * ib + i][3 * ia + j] -= kk;
                        }
                    }
                    if ia != usize::MAX {
                        a[3 * ia + i][3 * ia + j] += kk;
                        if ib != usize::MAX {
                            a[3 * ia + i][3 * ib + j] -= kk;
                        }
                    }
                }
            }
        }
        for (c, st) in couples.iter().zip(&state) {
            let index = |p: u8| {
                if p == NONE {
                    usize::MAX
                } else {
                    at[p as usize]
                }
            };
            let (r, l) = (index(c.right), index(c.left));
            let mm: [i128; 3] = c.m.map(i128::from);
            match st {
                State::Open => {}
                State::Bears => {
                    // −k (m mᵀ)(ω_right − ω_left) on the right plate, the
                    // opposite on the left.
                    let k = stiff(c);
                    for i in 0..3 {
                        for j in 0..3 {
                            let kk = k * mm[i] * mm[j] / (one * one);
                            if r != usize::MAX {
                                a[3 * r + i][3 * r + j] += kk;
                                if l != usize::MAX {
                                    a[3 * r + i][3 * l + j] -= kk;
                                }
                            }
                            if l != usize::MAX {
                                a[3 * l + i][3 * l + j] += kk;
                                if r != usize::MAX {
                                    a[3 * l + i][3 * r + j] -= kk;
                                }
                            }
                        }
                    }
                }
                State::Yields | State::YieldsBack => {
                    let most = i128::from(c.holds) * i128::from(c.km);
                    let most = if *st == State::Yields { most } else { -most };
                    for j in 0..3 {
                        let f = most * mm[j] / one;
                        if r != usize::MAX {
                            b[3 * r + j] -= f;
                        }
                        if l != usize::MAX {
                            b[3 * l + j] += f;
                        }
                    }
                }
            }
        }
        let Some(x) = solve_n(a, b) else {
            break;
        };
        let mut d: Vec<V3> = vec![[0; 3]; MAXP];
        for (i, &p) in alive.iter().enumerate() {
            d[p] = sub([x[3 * i], x[3 * i + 1], x[3 * i + 2]], omega[p]);
        }
        if d.iter().all(|v| v.iter().all(|&e| e.abs() <= 1)) {
            settled = true;
            break;
        }
        // As far along the step as the sum falls (its slope, rising,
        // crosses zero), in 2⁻²⁰ of the step.
        let at_t = |t: i64| -> Vec<V3> {
            (0..MAXP)
                .map(|p| {
                    std::array::from_fn(|j| {
                        omega[p][j] + ((i128::from(d[p][j]) * i128::from(t)) >> 20) as i64
                    })
                })
                .collect()
        };
        let full = 1_i64 << 20;
        let t = if slope(&at_t(full), &d) <= 0 {
            full
        } else {
            let (mut lo, mut hi) = (0_i64, full);
            while hi - lo > 1 {
                let m = i64::midpoint(lo, hi);
                if slope(&at_t(m), &d) <= 0 {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            hi
        };
        omega = at_t(t);
        if t == full
            && couples
                .iter()
                .zip(&state)
                .all(|(c, s)| state_at(&omega, c) == *s)
        {
            settled = true;
            break;
        }
    }
    (omega, steps, settled)
}

/// A linear system solved by Gauss's elimination in 128-bit integers,
/// each row kept on a shared scale (its largest value near 2⁶¹, a float
/// of the row): `a x = b`, `None` if singular.
pub(crate) fn solve_n(mut a: Vec<Vec<i128>>, mut b: Vec<i128>) -> Option<Vec<i64>> {
    const TOP: i128 = 1 << 61;
    let n = b.len();
    let scale = |row: &mut Vec<i128>, rhs: &mut i128| {
        let big = row
            .iter()
            .chain(std::iter::once(&*rhs))
            .map(|v| v.abs())
            .max()
            .unwrap_or(0);
        if big == 0 {
            return;
        }
        if big > TOP {
            let mut s = 0;
            while (big >> s) > TOP {
                s += 1;
            }
            for v in row.iter_mut() {
                *v >>= s;
            }
            *rhs >>= s;
        } else {
            let mut s = 0;
            while (big << (s + 1)) <= TOP {
                s += 1;
            }
            for v in row.iter_mut() {
                *v <<= s;
            }
            *rhs <<= s;
        }
    };
    for i in 0..n {
        scale(&mut a[i], &mut b[i]);
    }
    for k in 0..n {
        let piv = (k..n).max_by_key(|&i| (a[i][k].abs(), std::cmp::Reverse(i)))?;
        if a[piv][k] == 0 {
            return None;
        }
        a.swap(k, piv);
        b.swap(k, piv);
        let (top, rest) = a.split_at_mut(k + 1);
        let pk = &top[k];
        for (r, row) in rest.iter_mut().enumerate() {
            let i = k + 1 + r;
            let f = row[k];
            if f == 0 {
                continue;
            }
            // row ← row · a_kk − row_k · a_ik, on scales below 2⁶¹ each
            // (the products below 2¹²³), then scaled back.
            let d = pk[k];
            let (d, f) = {
                let mut s = 0;
                while (d.abs() >> s) > (1 << 61) || (f.abs() >> s) > (1 << 61) {
                    s += 1;
                }
                (d >> s, f >> s)
            };
            for j in k..n {
                row[j] = (row[j] >> 1) * d - (pk[j] >> 1) * f;
            }
            b[i] = (b[i] >> 1) * d - (b[k] >> 1) * f;
            row[k] = 0;
            scale(row, &mut b[i]);
        }
    }
    // Back, the unknowns carried with 24 bits below the unit (an unknown
    // rounded too soon is passed on, amplified, to the others).
    let mut x = vec![0_i128; n];
    for k in (0..n).rev() {
        let mut s = b[k] << 24;
        for j in k + 1..n {
            s -= a[k][j] * x[j];
        }
        x[k] = s / a[k][k];
    }
    Some(
        x.iter()
            .map(|&v| {
                ((v + (1 << 23)) >> 24).clamp(-i128::from(i64::MAX), i128::from(i64::MAX)) as i64
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn a_slab_is_as_wide_as_the_trench_one_plate_sinks_under() {
        // Three trenches end to end along the equator, 20° each: plate 1
        // sinks under the first two (one slab, 40° wide, through their
        // node), plate 2 under the third (its own slab); a front beside.
        let mut net = Net::default();
        let nodes: Vec<u32> = (0..5).map(|i| net.node(from_lat_lon(0, i * 200))).collect();
        let pts = |a: i64, b: i64| -> Vec<Vx> {
            (0..=10)
                .map(|j| Vx::at(from_lat_lon(0, 10 * (a + (b - a) * j / 10))))
                .collect()
        };
        for (i, (sink, kind)) in [
            (1, LineKind::Trench),
            (1, LineKind::Trench),
            (2, LineKind::Trench),
            (2, LineKind::Front),
        ]
        .into_iter()
        .enumerate()
        {
            let k = net.add(
                kind,
                (0, sink),
                (nodes[i], nodes[i + 1]),
                pts(i as i64 * 20, i as i64 * 20 + 20),
                0,
            );
            net.lines[k].sinks_left = false;
        }
        let w = slab_widths(&net);
        let one = net.lines[0].km();
        assert_eq!(w[0], 2 * one);
        assert_eq!(w[1], 2 * one);
        assert_eq!(w[2], one);
        assert_eq!(w[3], 0);
        // About 2,200 km for each 20°.
        assert!((2_150..2_300).contains(&one), "{one}");
        // Each line's slab beyond its ends: the first two go on into each
        // other through their node; the third is a slab of its own.
        let r = slab_reach(&net);
        assert_eq!(r[0], (0, one));
        assert_eq!(r[1], (one, 0));
        assert_eq!(r[2], (0, 0));
        assert_eq!(r[3], (0, 0));
    }

    #[test]
    fn the_mantle_brakes_a_hinge_most_in_the_middle_of_a_wide_slab() {
        // Nothing at a slab's edge; near an edge, about the distance to
        // it; in the middle, a quarter of the width.
        assert_eq!(into_slab_km(0, 3_000), 0);
        assert_eq!(into_slab_km(300, 3_250), 274);
        assert_eq!(into_slab_km(3_700, 3_700), 1_850);
        // The brake goes as that: a hinge left to its slab alone goes
        // back at 50 mm a year × 1,000 km over it, the slab's own Stokes
        // drag (the link, less the bending) over this brake.
        let s = Settings::default();
        let mut v = Vx::at(from_lat_lon(0, 0));
        v.slab_km = SLAB_FULL_KM as i32;
        v.slab_age = s.slab_age_my as i32;
        let (_, near) = slab_brakes(&s, &v, 100, 500, 1000, 0);
        let (_, mid) = slab_brakes(&s, &v, 100, 2_000, 1000, 0);
        let (_, edge) = slab_brakes(&s, &v, 100, 0, 1000, 0);
        assert_eq!(edge, 0);
        assert!((mid - 4 * near).abs() <= 4, "{mid} {near}");
        let (link_a, tor_a) = slab_brakes(&s, &v, 100, 1_000, 1000, 0);
        let (link_b, _) = slab_brakes(&s, &v, 100, 0, 1000, 0);
        assert_eq!(link_a, link_b, "the link does not see the edges");
        assert!(tor_a > 0 && tor_a < link_a, "{tor_a} {link_a}");
    }

    #[test]
    fn swallowed_crust_holds_its_slab_up() {
        let s = Settings::default();
        let mut v = Vx::at(from_lat_lon(0, 0));
        v.slab_km = SLAB_FULL_KM as i32;
        v.slab_age = s.slab_age_my as i32;
        assert_eq!(held_net(&s, &v, 0), 1000);
        // Some 280 km of a 35 km crust hold a whole old slab up (its net
        // weight some 4.9 × 10¹² kg a m, 500 kg/m³ lighter crust).
        v.crust_in = 4_850;
        assert!(
            (480..520).contains(&held_net(&s, &v, 0)),
            "{}",
            held_net(&s, &v, 0)
        );
        v.crust_in = 9_800;
        assert_eq!(held_net(&s, &v, 0), 0);
    }

    #[test]
    fn a_range_weighs_as_tibet_does() {
        // A crust thickened to 70 km: some 7.6 × 10¹² N a m (Molnar and
        // Lyon-Caen 1988: 5 to 7 × 10¹²), 7.8 × 10¹¹ kg a m.
        let f = range_kg_m(70_000);
        assert!((700_000_000_000..860_000_000_000).contains(&f), "{f}");
        assert_eq!(range_kg_m(CONTINENT_M), 0);
        assert_eq!(range_kg_m(20_000), 0);
    }

    #[test]
    fn a_system_of_many_unknowns_is_solved() {
        // A stiff, symmetric system (two bodies tied a thousand times
        // harder than they drag), its answer known.
        let x = [300_000_i64, -2_000, 45_000, 299_000, -1_000, 44_000];
        let n = x.len();
        let mut a = vec![vec![0_i128; n]; n];
        for i in 0..n {
            a[i][i] = 1_000 + 1_000_000;
            let j = (i + 3) % n;
            a[i][j] = -1_000_000;
        }
        a[0][1] = 17;
        a[1][0] = 17;
        let b: Vec<i128> = (0..n)
            .map(|i| (0..n).map(|j| a[i][j] * i128::from(x[j])).sum())
            .collect();
        let got = solve_n(a, b).expect("solved");
        for i in 0..n {
            assert!((got[i] - x[i]).abs() <= 1, "{got:?}");
        }
    }

    fn couple(holds: i64) -> Couple {
        Couple {
            left: 0,
            right: 1,
            // Closing: (ω_right − ω_left) · m.
            m: [ONE, 0, 0],
            km: 1,
            holds,
            line: 0,
            at: 0,
            extra: 0,
            shear: false,
        }
    }

    fn drag() -> Vec<[[i128; 3]; 3]> {
        let d = [[1_000, 0, 0], [0, 1_000, 0], [0, 0, 1_000]];
        vec![d; MAXP]
    }

    #[test]
    fn a_front_that_holds_moves_its_plates_together() {
        // Plate 1 is pushed toward plate 0 (its turn about x closes the
        // front); the front holds far more than the push.
        let mut tq = vec![[0_i128; 3]; MAXP];
        tq[1] = [100_000_000, 0, 0];
        let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
        let (om, _, settled) = joint(
            &[0, 1],
            &drag(),
            &tq,
            &[couple(1_000_000_000)],
            &[],
            &stiff,
            &[[0; 3]; MAXP],
        );
        assert!(settled);
        // Together, at half the speed the push gives one plate alone.
        assert!((om[0][0] - 50_000).abs() < 100, "{om:?}");
        assert!((om[1][0] - 50_000).abs() < 100, "{om:?}");
    }

    #[test]
    fn a_fault_resists_its_plates_sliding_either_way() {
        let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
        let fault = Couple {
            shear: true,
            ..couple(20_000_000)
        };
        for sign in [1_i64, -1] {
            let mut tq = vec![[0_i128; 3]; MAXP];
            tq[1] = [i128::from(sign) * 100_000_000, 0, 0];
            let (om, _, settled) = joint(
                &[0, 1],
                &drag(),
                &tq,
                std::slice::from_ref(&fault),
                &[],
                &stiff,
                &[[0; 3]; MAXP],
            );
            assert!(settled);
            // It bears what it holds both ways: plate 0 is dragged along
            // by that much, plate 1 keeps the rest.
            assert!((om[0][0] - sign * 20_000).abs() < 100, "{om:?}");
            assert!((om[1][0] - sign * 80_000).abs() < 100, "{om:?}");
        }
    }

    #[test]
    fn a_fault_holds_what_friction_gives_down_to_its_brittle_depth() {
        // Floor 50 My old on both walls, today's mantle: the 600 °C
        // isotherm some 33 km down, μ ρ H² / 2 ≈ 1.8 × 10¹¹ kg a m.
        let erfinv = erfinv_micro(MECHANICAL_C * 1_000_000 / MANTLE_K);
        let f = shear_kg_m([(OCEAN, 50), (OCEAN, 50)], erfinv);
        assert!((f - 179_000_000_000).abs() < 9_000_000_000, "{f}");
        // Young floor holds little: a ridge's transform is weak.
        assert!(shear_kg_m([(OCEAN, 1), (OCEAN, 1)], erfinv) < f / 40);
    }

    #[test]
    fn a_megathrust_holds_what_its_friction_gives_and_lamb_reads() {
        // μ' ρ D² / (2 sin θ): 1.97 × 10¹¹ kg a m of trench.
        let f = megathrust_kg_m();
        assert!((f - 196_480_000_000).abs() < 1_000_000_000, "{f}");
        // Its mean shear stress on the plane, μ' ρ g D / 2: 16.5 MPa,
        // just over Lamb's (2006) 7 to 15 MPa read from fore-arcs.
        let mpa_x10 = MEGATHRUST_MU_PPM * FOREARC_KG_M3 * 98 * MEGATHRUST_KM * 1000
            / 2
            / 1_000_000
            / 1_000_000;
        assert_eq!(mpa_x10, 164);
        // A twentieth of a whole old slab's pull (660 km of 100 My floor,
        // ~3.8 × 10¹² kg a m): it brakes, it does not stop a slab.
        let whole = slab_kg_m(100, SLAB_FULL_KM, 0);
        assert!(f * 1000 / whole > 30 && f * 1000 / whole < 80, "{whole}");
    }

    #[test]
    fn a_trench_bears_its_megathrust_and_no_more() {
        // Plate 1 sinks under plate 0, pushed toward it twice as hard as
        // the megathrust holds (a whole slab's pull of 5 × 10⁸ in these
        // units): plate 0 is pressed by exactly that hold, plate 1 keeps
        // the rest.
        let mut tq = vec![[0_i128; 3]; MAXP];
        tq[1] = [100_000_000, 0, 0];
        let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
        let whole = slab_kg_m(100, SLAB_FULL_KM, 0);
        let hold = megathrust_holds(500_000_000, whole);
        assert!(hold > 10_000_000 && hold < 50_000_000, "{hold}");
        let (om, _, settled) = joint(
            &[0, 1],
            &drag(),
            &tq,
            &[couple(hold)],
            &[],
            &stiff,
            &[[0; 3]; MAXP],
        );
        assert!(settled);
        assert!((om[0][0] - hold / 1_000).abs() < 100, "{om:?} {hold}");
        assert!((om[1][0] - (100_000 - hold / 1_000)).abs() < 100, "{om:?}");
    }

    #[test]
    fn a_front_bears_what_it_holds_and_no_more() {
        let mut tq = vec![[0_i128; 3]; MAXP];
        tq[1] = [100_000_000, 0, 0];
        let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
        // It holds a fifth of the push: plate 0 is pushed by that much,
        // plate 1 keeps the rest; it never pushes them apart.
        let (om, _, settled) = joint(
            &[0, 1],
            &drag(),
            &tq,
            &[couple(20_000_000)],
            &[],
            &stiff,
            &[[0; 3]; MAXP],
        );
        assert!(settled);
        assert!((om[0][0] - 20_000).abs() < 100, "{om:?}");
        assert!((om[1][0] - 80_000).abs() < 100, "{om:?}");
        // Pulled apart, it bears nothing.
        tq[1] = [-100_000_000, 0, 0];
        let (om, _, _) = joint(
            &[0, 1],
            &drag(),
            &tq,
            &[couple(20_000_000)],
            &[],
            &stiff,
            &[[0; 3]; MAXP],
        );
        assert_eq!(om[0], [0, 0, 0]);
        assert!((om[1][0] + 100_000).abs() < 100, "{om:?}");
    }

    #[test]
    fn a_slab_shares_its_weight_between_its_plates_as_each_resists() {
        // Plate 0 rides, plate 1 sinks; the slab pushes them toward each
        // other with its weight and brakes their closing.
        let stiff = |c: &Couple| i128::from(c.holds) * i128::from(c.km) / i128::from(STIFF_UM);
        let link = Link {
            a: 0,
            b: 1,
            m: [ONE, 0, 0],
            k: 1_000,
        };
        let mut tq = vec![[0_i128; 3]; MAXP];
        tq[1] = [100_000_000, 0, 0];
        tq[0] = [-100_000_000, 0, 0];
        // Two plates dragged alike: each makes half the subduction.
        let (om, _, settled) = joint(&[0, 1], &drag(), &tq, &[], &[link], &stiff, &[[0; 3]; MAXP]);
        assert!(settled);
        assert!((om[1][0] - 33_333).abs() < 100, "{om:?}");
        assert!((om[0][0] + 33_333).abs() < 100, "{om:?}");
        // A riding plate dragged three times as much (a continent's keel):
        // the sinking plate makes three quarters, D_r / (D_s + D_r).
        let mut d = drag();
        d[0] = [[3_000, 0, 0], [0, 3_000, 0], [0, 0, 3_000]];
        let link = Link {
            a: 0,
            b: 1,
            m: [ONE, 0, 0],
            k: 1_000,
        };
        let (om, _, _) = joint(&[0, 1], &d, &tq, &[], &[link], &stiff, &[[0; 3]; MAXP]);
        assert!((om[1][0] - 42_857).abs() < 100, "{om:?}");
        assert!((om[0][0] + 14_286).abs() < 100, "{om:?}");
    }
}
