//! The bench (step R0 of the rigid plan, 3 December 2026), carried from
//! the tissue's (`tissue/bench.rs` on the archived branch
//! `probe/planet-tissue`): the Earth the model is set against, each value
//! with its source; the ground's speeds as the Earth's are measured (the
//! whole lithosphere's root mean square, each plate's, and the
//! boundaries' relative velocity); and each plate's force budget, what
//! drives it and what each kind of brake holds of it.
//!
//! It reads and counts; it changes nothing. Printed with the probe
//! (`RIGID_CAUSE`), every five million years, as the lines `BENCH`,
//! `PLATES` and `BUDGET`, and once at the start as `EARTH-REF`.

use super::*;
use std::fmt::Write as _;

/// A value of the Earth, its source, and whether it was read in the
/// source (2 and 3 December 2026) or is given from memory or from a work
/// that cites it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reference {
    /// The bench's column it is set against.
    pub(crate) column: &'static str,
    /// The value, as the source gives it.
    pub(crate) earth: &'static str,
    /// The source.
    pub(crate) source: &'static str,
    /// Read in the source (true), or from memory or a citing work.
    pub(crate) checked: bool,
}

/// The Earth the model is set against, at every step of the plan.
pub(crate) const EARTH: [Reference; 20] = [
    Reference {
        column: "plates",
        earth: "52, of which 14 large",
        source: "Bird 2003, PB2002",
        checked: true,
    },
    Reference {
        column: "boundary-km",
        earth: "260,487 km",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "ridge-km",
        earth: "67,338 km of oceanic spreading ridge (25.8 %), and 27,472 km of continental rift",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "trench-km",
        earth: "51,310 km (Bird); 53,300 km, the sum of the widths of table 1 (Schellart)",
        source: "Bird 2003, table 3; Schellart et al. 2008, table 1",
        checked: true,
    },
    Reference {
        column: "front-share",
        earth: "28.4 % transform (oceanic 47,783 + continental 26,132 km)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "collision-share",
        earth: "15.5 % convergent without subduction (continental 23,003 + oceanic 17,449 km)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "slip",
        earth: "39.6 mm a year, the boundaries' mean relative velocity (not the plates' speed)",
        source: "Bird 2003, table 3",
        checked: true,
    },
    Reference {
        column: "rms",
        earth: "43.9 mm a year, root mean square of the whole lithosphere, no-net-rotation frame",
        source: "Argus, Gordon and DeMets 2011, NNR-MORVEL56, table 1",
        checked: true,
    },
    Reference {
        column: "plate-rms",
        earth: "median of the plates' RMS speeds ~40 mm a year over 200 My; fastest ~85 (little continent, bordered by trenches), slowest 26 to 28 (much continent); under 50 % continent up to ~200, over 50 % never past ~100",
        source: "Zahirovic, Müller, Seton and Flament 2015, EPSL 418, abstract",
        checked: true,
    },
    Reference {
        column: "speed-curve",
        earth: "mean 90 to 100 mm a year from 140 to 120 Ma, 60 to 80 near 80 Ma, down to 40 to 50 near 50 Ma",
        source: "Müller et al. 2016, AREPS 44, abstract",
        checked: true,
    },
    Reference {
        column: "trench-vt",
        earth: "mean |Vt| 21 to 30 mm a year by frame (21 in the Indo-Atlantic hotspots); signed mean 13 to 15, retreating; fast retreat only under 1,500 km from a slab edge, always slow past 2,000 km",
        source: "Schellart et al. 2008, abstract and table 4",
        checked: true,
    },
    Reference {
        column: "share",
        earth: "75 to 100 % of the subduction made by the sinking plate in the centre of wide zones; ~0.8 overall",
        source: "Schellart et al. 2008, section 4.1.1; the overall 0.8 from the study of 1 December",
        checked: false,
    },
    Reference {
        column: "backarc-ext",
        earth: "extension 41 %, neutral 27 %, shortening 32 % (64, 43 and 51 of 158 transects)",
        source: "Heuret and Lallemand 2005, table 1, counted",
        checked: true,
    },
    Reference {
        column: "ba-ridge-km",
        earth: "~11,000 km of back-arc spreading centres",
        source: "Beaulieu et al. 2015, as cited by Baker et al. 2017",
        checked: false,
    },
    Reference {
        column: "floor-age",
        earth: "64.2 My",
        source: "Seton et al. 2020 (Müller et al. 2008 slightly younger)",
        checked: true,
    },
    Reference {
        column: "old180",
        earth: "almost none in place (the oldest Pacific floor, ~180 My; older only in the Mediterranean)",
        source: "textbook",
        checked: false,
    },
    Reference {
        column: "deform",
        earth: "~15 % of the surface in diffuse boundaries (0 in a rigid model)",
        source: "Gordon 1998, abstract",
        checked: true,
    },
    Reference {
        column: "col-km",
        earth: "41.1 km, the continental crust's mean thickness weighed by area (39 unweighted); additions 1.65 km³ a year (arcs and hot spots; 20 to 40 km³ a km of arc a My)",
        source: "Christensen and Mooney 1995, abstract; Reymer and Schubert 1984, abstract",
        checked: true,
    },
    Reference {
        column: "col-max",
        earth: "the thickest crust, under the Tibetan plateau: 60 to 75 km, 70 to 75 under southern Tibet, the deepest Moho ~70 to 85 km; over 60 km only under the highest plateaus",
        source: "Zhang et al. 2011, J. Asian Earth Sci. 40, review of 35 years of deep seismic soundings, abstract",
        checked: true,
    },
    Reference {
        column: "slab-tear",
        earth: "a slab breaks off 10 to 25 My after collision starts, the tear then runs along the trench at 100 to 150 km a My",
        source: "van Hunen and Allen 2011, EPSL 302, abstract",
        checked: true,
    },
];

/// The plates counted in the plates' speeds: from this area, km² (the
/// Earth's Juan de Fuca is ~250,000 km², its 14 large plates from ~3
/// million; Zahirovic et al. 2015 read the plates of a reconstruction,
/// small ones left aside). Decided by us.
pub(crate) const BIG_KM2: i64 = 1_000_000;

/// One plate's speed, read like the Earth's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlateSpeed {
    pub(crate) plate: u8,
    /// Its area, km², and its continent's share, ‰.
    pub(crate) km2: i64,
    pub(crate) land: i64,
    /// Its ground's root mean square speed, µm a year.
    pub(crate) rms: i64,
}

/// The ground's speeds in the mantle's frame, weighed by area: mean, root
/// mean square, fastest, µm a year; and each plate's.
#[derive(Debug, Clone, Default)]
pub(crate) struct Speeds {
    pub(crate) mean: i64,
    pub(crate) rms: i64,
    pub(crate) top: i64,
    pub(crate) plates: Vec<PlateSpeed>,
}

/// The ground's speeds: each cell of a plate moves as its plate turns
/// (`omega`, µm a year about its pole).
pub(crate) fn speeds(sphere: &Sphere, plate: &[u8], class: &[u8], omega: &[V3]) -> Speeds {
    let n = omega.len();
    let (mut sum, mut sq, mut area, mut top) = (0_i128, 0_i128, 0_i128, 0_i64);
    let mut by = vec![(0_i128, 0_i128, 0_i128); n];
    for c in 0..plate.len() {
        let p = plate[c];
        if p == NONE {
            continue;
        }
        let v = norm(velocity(omega[p as usize], sphere.centre[c]));
        let a = i128::from(sphere.area_km2[c]);
        let v2 = i128::from(v) * i128::from(v);
        sum += i128::from(v) * a;
        sq += v2 * a;
        area += a;
        top = top.max(v);
        let b = &mut by[p as usize];
        b.0 += a;
        b.1 += v2 * a;
        if class[c] != OCEAN {
            b.2 += a;
        }
    }
    let root = |x: i128| i64::try_from(x.max(0).isqrt()).unwrap_or(i64::MAX);
    let plates = by
        .iter()
        .enumerate()
        .filter(|(_, b)| b.0 > 0)
        .map(|(p, b)| PlateSpeed {
            plate: u8::try_from(p).unwrap_or(NONE),
            km2: i64::try_from(b.0).unwrap_or(i64::MAX),
            land: i64::try_from(b.2 * 1000 / b.0).unwrap_or(0),
            rms: root(b.1 / b.0),
        })
        .collect();
    Speeds {
        mean: i64::try_from(sum / area.max(1)).unwrap_or(0),
        rms: root(sq / area.max(1)),
        top,
        plates,
    }
}

/// The boundaries' relative velocity (Bird 2003's mean velocity of the
/// boundaries): the velocity of the plate on the right against the one on
/// the left at each segment's middle, weighed by its length, µm a year.
pub(crate) fn slip(net: &Net, omega: &[V3]) -> i64 {
    let (mut sum, mut len) = (0_i128, 0_i128);
    for l in &net.lines {
        if l.left == NONE || l.right == NONE {
            continue;
        }
        let rel = sub(omega[l.right as usize], omega[l.left as usize]);
        for i in 0..l.v.len().saturating_sub(1) {
            let (a, b) = (l.v[i].p, l.v[i + 1].p);
            let d = i128::from(arc_km(a, b));
            sum += i128::from(norm(velocity(rel, mid(a, b)))) * d;
            len += d;
        }
    }
    i64::try_from(sum / len.max(1)).unwrap_or(0)
}

/// The p-th percentile of sorted values (0 for none).
pub(crate) fn pct(v: &[i64], p: usize) -> i64 {
    if v.is_empty() {
        return 0;
    }
    v[(v.len() - 1) * p / 100]
}

/// The kinds of brake in a plate's budget: the mantle under its area,
/// the mantle around the slabs it rides (the hinge's brake), its slabs'
/// links to the plates they sink under, fault friction, fronts,
/// collisions, megathrusts (across and along their trench).
pub(crate) const BRAKES: [&str; 7] = [
    "drag",
    "hinge",
    "links",
    "faults",
    "fronts",
    "collisions",
    "megathrust",
];

/// How much of the torque `d` the torque `b` holds, ‰ (its projection
/// on `d`, over `d`'s size).
pub(crate) fn share(d: [i128; 3], b: [i128; 3]) -> i64 {
    let s = 1_i128 << 40;
    let big = d.iter().chain(&b).map(|x| x.abs()).max().unwrap_or(0);
    let k = (big / s).max(1);
    let (d, b) = (d.map(|x| x / k), b.map(|x| x / k));
    let dd: i128 = d.iter().map(|x| x * x).sum();
    let db: i128 = d.iter().zip(&b).map(|(x, y)| x * y).sum();
    i64::try_from(db * 1000 / dd.max(1)).unwrap_or(0)
}

/// Each plate's budget at the turns found: what drives it (its slab
/// pull, ridge push and heat, as one torque), and the share of it each
/// brake holds, ‰ (they sum to 1,000 when the solve settled).
pub(crate) fn budget(f: &super::probe::Forces, omega: &[V3], p: usize) -> [i64; 7] {
    let mut drive = [0_i128; 3];
    for k in 0..4 {
        for j in 0..3 {
            drive[j] += f.tq[p][k][j];
        }
    }
    let om = omega[p].map(i128::from);
    let apply = |m: &[[i128; 3]; 3]| -> [i128; 3] {
        let mut out = [0_i128; 3];
        for i in 0..3 {
            out[i] = (0..3).map(|j| m[i][j] * om[j]).sum();
        }
        out
    };
    let hinge = apply(&f.tor[p]);
    let all = apply(&f.drag[p]);
    let area = [all[0] - hinge[0], all[1] - hinge[1], all[2] - hinge[2]];
    let mut out = [0_i64; 7];
    out[0] = share(drive, area);
    out[1] = share(drive, hinge);
    for k in 0..5 {
        out[2 + k] = -share(drive, f.by_couple[p][k]);
    }
    out
}

/// Prints the Earth's references, once.
pub(crate) fn references() {
    for e in &EARTH {
        eprintln!(
            "EARTH-REF {} | {} | {} | {}",
            e.column,
            e.earth,
            e.source,
            if e.checked { "checked" } else { "from memory" }
        );
    }
}

/// The bench's lines for this step.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "a probe's reading, outside the model"
)]
pub(crate) fn report(w: &Rigid) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(references);
    let my = i64::from(w.tick) / TICKS_MY;
    let omega: Vec<V3> = w.plates.iter().map(|p| p.omega).collect();
    let sp = speeds(w.sphere, &w.plate, &w.class, &omega);
    let slip = slip(&w.net, &omega);
    let mut big: Vec<&PlateSpeed> = sp.plates.iter().filter(|p| p.km2 >= BIG_KM2).collect();
    big.sort_by_key(|p| std::cmp::Reverse(p.km2));
    let mut all: Vec<i64> = big.iter().map(|p| p.rms).collect();
    all.sort_unstable();
    let split = |sea: bool| {
        let mut v: Vec<i64> = big
            .iter()
            .filter(|p| (p.land < 500) == sea)
            .map(|p| p.rms)
            .collect();
        v.sort_unstable();
        (v.len(), pct(&v, 50))
    };
    let (n_sea, sea) = split(true);
    let (n_land, land) = split(false);
    // The continents' crust weighed by area; the thickest column.
    let (mut a, mut at, mut thick_max, mut a60) = (0_i64, 0_i64, 0_i64, 0_i64);
    for col in w
        .carried
        .cols
        .iter()
        .filter(|c| c.alive && c.rock.class != OCEAN)
    {
        let t = i64::from(col.rock.thick);
        a += i64::from(col.area);
        at += i64::from(col.area) * t;
        thick_max = thick_max.max(t);
        if t >= 600 {
            a60 += i64::from(col.area);
        }
    }
    let um = |x: i64| format!("{}.{}", x / 1000, x % 1000 / 100);
    eprintln!(
        "BENCH my {my} excess {} mean {} rms {} top {} slip {} plates {} big {} plate-rms-p10 {} p50 {} p90 {} max {} sea {n_sea} {} land {n_land} {} col-km-area {}.{} col-max {}.{} col60-area {} broken {} torn {} step-cuts {} step-failed {}",
        w.excess_k(),
        um(sp.mean),
        um(sp.rms),
        um(sp.top),
        um(slip),
        sp.plates.len(),
        big.len(),
        um(pct(&all, 10)),
        um(pct(&all, 50)),
        um(pct(&all, 90)),
        um(all.last().copied().unwrap_or(0)),
        um(sea),
        um(land),
        at / a.max(1) / 10,
        at / a.max(1) % 10,
        thick_max / 10,
        thick_max % 10,
        a60 * 1000 / a.max(1),
        w.log.slabs_broken,
        w.log.slabs_torn,
        w.log.step_cuts,
        w.log.step_failed,
    );
    let forces = super::probe::F.lock().expect("probe");
    let mut held: Vec<[i64; 7]> = Vec::new();
    let mut row = String::new();
    for p in &big {
        let b = forces.as_ref().map(|f| budget(f, &omega, p.plate as usize));
        if let Some(b) = b {
            held.push(b);
        }
        let _ = write!(
            row,
            " | {} {} {} {} {}",
            p.plate,
            p.km2 / 1000,
            p.land,
            um(p.rms),
            b.map_or_else(|| "-".into(), |b| format!("{b:?}").replace(' ', ""))
        );
    }
    eprintln!("PLATES my {my} (plate, 1000 km², land ‰, rms mm/yr, held ‰ {BRAKES:?}){row}");
    let med: Vec<i64> = (0..7)
        .map(|k| {
            let mut v: Vec<i64> = held.iter().map(|b| b[k]).collect();
            v.sort_unstable();
            pct(&v, 50)
        })
        .collect();
    eprintln!(
        "BUDGET my {my} big {} median held ‰ {BRAKES:?} {med:?}",
        held.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    /// One plate over the whole sphere turning at 50 mm a year at its
    /// equator: its ground's mean is π/4 of that, its root mean square
    /// √(2/3) (the mean of sin² over the sphere), its fastest the whole.
    #[test]
    fn a_lone_plate_turning_gives_its_known_speeds() {
        let sphere = Sphere::new();
        let plate = vec![0_u8; CELLS];
        let class = vec![OCEAN; CELLS];
        let omega = vec![[0, 0, 50_000]];
        let s = speeds(&sphere, &plate, &class, &omega);
        // 50 × √(2/3) = 40.82; 50 × π/4 = 39.27.
        assert!((s.rms - 40_825).abs() < 150, "{}", s.rms);
        assert!((s.mean - 39_270).abs() < 150, "{}", s.mean);
        assert!(s.top > 49_800 && s.top <= 50_000, "{}", s.top);
        assert_eq!(s.plates.len(), 1);
        assert_eq!(s.plates[0].rms, s.rms);
        assert_eq!(s.plates[0].land, 0);
    }

    /// A boundary along the equator between a plate standing still and
    /// one turning about the pole at 30 mm a year slips at 30 mm a year.
    #[test]
    fn a_boundary_slips_as_its_plates_move_apart() {
        let mut net = Net::default();
        let a = net.node(from_lat_lon(0, 0));
        let b = net.node(from_lat_lon(0, 900));
        let pts: Vec<Vx> = (0..=10).map(|j| Vx::at(from_lat_lon(0, 90 * j))).collect();
        net.add(LineKind::Front, (0, 1), (a, b), pts, 0);
        let omega = vec![[0, 0, 0], [0, 0, 30_000]];
        let s = slip(&net, &omega);
        assert!((s - 30_000).abs() < 300, "{s}");
    }

    /// Every reference names its source.
    #[test]
    fn every_earth_value_has_a_source() {
        for e in &EARTH {
            assert!(!e.source.is_empty() && !e.earth.is_empty(), "{}", e.column);
        }
    }

    /// The brakes' shares: a brake that pushes straight back holds its
    /// size over the drive's; one across it holds nothing.
    #[test]
    fn a_brake_holds_its_projection_on_the_drive() {
        assert_eq!(share([1000, 0, 0], [-400, 0, 0]), -400);
        assert_eq!(share([1000, 0, 0], [0, 700, 0]), 0);
        assert_eq!(share([0, 3 << 60, 0], [0, 3 << 59, 0]), 500);
    }
}
