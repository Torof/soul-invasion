//! The rigid model's start (amended 30 November 2026, the lead: « on
//! avait dit que c'était pas obligé d'avoir un supercontinent »): a young
//! hot planet at its first plates, basalt everywhere and no continent,
//! small plates on the cells of a Voronoi diagram, their first motions
//! drawn from a random convection and their edges classed by them (a
//! ridge where they part, a trench where they close, a front where they
//! slide). The continents grow from what makes them; the start is
//! thrown away.

use super::*;

/// The start's ocean floor spread from its ridges at the mean of the
/// first motions drawn ([`FIRST_UM`]), km a million years, and is this
/// old at a ridge.
const START_KM_MY: i64 = FIRST_UM / 2_000;
const START_MY: i64 = 5;

/// The convex hull's faces of points (each a direction, any length):
/// triples whose plane leaves every other point inside. Exact.
fn hull(p: &[V3]) -> Vec<[usize; 3]> {
    let n = p.len();
    let mut faces = Vec::new();
    let w = |v: V3| [i128::from(v[0]), i128::from(v[1]), i128::from(v[2])];
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (a, b, c) = (w(p[i]), w(p[j]), w(p[k]));
                let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let mut nrm = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                // Outward: away from the centre.
                if nrm[0] * a[0] + nrm[1] * a[1] + nrm[2] * a[2] < 0 {
                    nrm = nrm.map(|x| -x);
                }
                let all_in = (0..n).filter(|&l| l != i && l != j && l != k).all(|l| {
                    let d = w(p[l]);
                    let e = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
                    e[0] * nrm[0] + e[1] * nrm[1] + e[2] * nrm[2] < 0
                });
                if all_in {
                    faces.push([i, j, k]);
                }
            }
        }
    }
    faces
}

/// The direction of a face's outward normal: a node of the Voronoi.
fn corner(p: &[V3], f: [usize; 3]) -> V3 {
    let a = p[f[0]];
    let u = sub(p[f[1]], a);
    let v = sub(p[f[2]], a);
    let w = |x: V3| [i128::from(x[0]), i128::from(x[1]), i128::from(x[2])];
    let (u, v, a) = (w(u), w(v), w(a));
    let mut n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    if n[0] * a[0] + n[1] * a[1] + n[2] * a[2] < 0 {
        n = n.map(|x| -x);
    }
    let big = n.iter().map(|x| x.abs()).max().unwrap_or(1).max(1);
    let k = (big / 1_000_000_000).max(1);
    normalize(n.map(|x| (x / k) as i64))
}

/// The first plates' seeds stand at least this far apart, km (decided by
/// us: smaller plates than today's on a hotter mantle).
const SEEDS_APART_KM: i64 = 2_500;
/// The first motions: a turn of up to this, µm a year.
const FIRST_UM: i64 = 50_000;

pub(crate) fn begin<'a>(
    seed: u64,
    s: &'a Settings,
    sphere: &'a Sphere,
    mosaic: &Mosaic,
) -> Rigid<'a> {
    let old = super::super::start::begin(seed, s, sphere, mosaic, None);
    let mut seeds: Vec<(V3, u8)> = Vec::new();
    for k in 0..200_000_u64 {
        if seeds.len() >= MAXP - 40 {
            break;
        }
        let x = random_unit(seed, P_RIGID_OCEAN, k + 1);
        if seeds
            .iter()
            .all(|(y, _)| km_between(*y, x) >= SEEDS_APART_KM)
        {
            seeds.push((x, seeds.len() as u8));
        }
    }
    let first: Vec<V3> = (0..seeds.len())
        .map(|p| {
            let axis = random_unit(seed, P_RIGID_OCEAN ^ 0xf1, p as u64);
            let speed = draw(seed, P_RIGID_OCEAN ^ 0xf2, p as u64, 0, FIRST_UM);
            scale(axis, speed)
        })
        .collect();
    let pts: Vec<V3> = seeds.iter().map(|s| s.0).collect();
    let faces = hull(&pts);
    let mut net = Net::default();
    let nodes: Vec<u32> = faces.iter().map(|&f| net.node(corner(&pts, f))).collect();
    let mut edges: std::collections::BTreeMap<(usize, usize), Vec<usize>> =
        std::collections::BTreeMap::default();
    for (fi, f) in faces.iter().enumerate() {
        for (i, j) in [(f[0], f[1]), (f[1], f[2]), (f[0], f[2])] {
            edges.entry((i.min(j), i.max(j))).or_default().push(fi);
        }
    }
    for (&(i, j), fs) in &edges {
        if fs.len() != 2 {
            continue;
        }
        let (na, nb) = (nodes[fs[0]], nodes[fs[1]]);
        let (a, b) = (net.nodes[na as usize].p, net.nodes[nb as usize].p);
        if a == b {
            continue;
        }
        let (left, right) = if left_of(a, b, pts[i]) {
            (i, j)
        } else {
            (j, i)
        };
        // How the two first motions meet across the edge.
        let x = mid(a, b);
        let rel = sub(first[right], first[left]);
        let closing = dot(velocity(rel, x), left_normal(a, b));
        let kind = if closing > FIRST_UM / 10 {
            LineKind::Trench
        } else if closing < -FIRST_UM / 10 {
            LineKind::Ridge
        } else {
            LineKind::Front
        };
        let k = net.add(
            kind,
            (left as u8, right as u8),
            (na, nb),
            vec![Vx::at(a), Vx::at(b)],
            0,
        );
        net.lines[k].sinks_left = draw(seed, P_RIGID_OCEAN ^ 0xf3, (i * 256 + j) as u64, 0, 1) == 0;
    }
    net.prune();
    net.join();
    net.thin();
    let rings = rings(sphere);
    let index = Index::new(&net, sphere, &rings);
    let (plate, odd) = label(&net, sphere, &index);
    let mut carried = Carried::default();
    let mut plates = vec![Plate::DEAD; MAXP];
    for (p, pl) in plates.iter_mut().enumerate().take(seeds.len()) {
        *pl = Plate {
            alive: true,
            omega: first[p],
            home: carried.frame(IDENTITY, p as u8),
            ..Plate::DEAD
        };
    }
    // The floor, as if spread from the ridges, running a little past each
    // plate's edge (two cells) so that what a plate carries ends at its
    // lines.
    let ridge_cells: Vec<(usize, u32)> = net
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Ridge)
        .flat_map(|l| l.v.iter().map(|v| (sphere.cell_of(v.p), 0)))
        .collect();
    let (from_ridge, _) = sphere.spread(&ridge_cells, |a, b| plate[a] == plate[b], 40_000);
    // A plate with no ridge of its own (only trenches and fronts around
    // it) took its floor from the nearest ridge beyond its edges: its age
    // is read from there, not left at the spread's reach (which made
    // floors of 800 My, older than the start's whole history; measured on
    // the tissue's bench, 2 December 2026).
    let (from_any, _) = sphere.spread(&ridge_cells, |_, _| true, 40_000);
    let from_ridge: Vec<u32> = from_ridge
        .iter()
        .zip(&from_any)
        .map(|(&own, &any)| if own == u32::MAX { any } else { own })
        .collect();
    for c in 0..CELLS {
        let mut near: Vec<(u8, usize)> = vec![(plate[c], c)];
        for &n in &rings[c] {
            let q = plate[n as usize];
            if !near.iter().any(|o| o.0 == q) {
                near.push((q, n as usize));
            }
        }
        for (p, from) in near {
            if p == NONE {
                continue;
            }
            let age = START_MY + i64::from(from_ridge[from].min(20_000)) / START_KM_MY;
            let mut rock = Rock::plain(OCEAN, OCEAN_THICK);
            rock.home = c as u32;
            carried.add_col(Col {
                frame: plates[p as usize].home,
                at: c as u32,
                rock,
                stamp: 0,
                formed: -age,
                id: 0,
                area: sphere.area_km2[c],
                alive: true,
                spare_km3: 0,
            });
        }
    }
    let mut w = Rigid {
        s,
        sphere,
        rings,
        net,
        plates,
        carried,
        index,
        plate,
        odd,
        shown: Vec::new(),
        empty: vec![false; CELLS],
        class: vec![OCEAN; CELLS],
        age: vec![0; CELLS],
        heat: vec![0; CELLS],
        deep: old.deep.clone(),
        hotspots: old.hotspots.clone(),
        base: Base {
            field: old.field.clone(),
            crust_cut: old.crust_cut,
            rough: old.rough.clone(),
            broad: old.broad.clone(),
            upwelling: old.upwelling,
            terranes: old.placed as usize,
        },
        parts: Vec::new(),
        t: 0,
        tick: 0,
        tick_my: TICK_MY * TICKS_MY,
        history_my: HISTORY_MY,
        end_my: 0,
        excess_mk: START_EXCESS_K * 1000,
        heat_flow: [0; 4],
        log: Log::default(),
        out: record::Out::default(),
        steps: Vec::new(),
    };
    // The slabs that hung from the rim at the start: whole, of the floor
    // that sank there.
    w.look();
    for k in 0..w.net.lines.len() {
        if w.net.lines[k].kind != LineKind::Trench {
            continue;
        }
        let sink = w.net.lines[k].sinking();
        for i in 0..w.net.lines[k].v.len() {
            let n = w.net.lines[k].normal_at(i);
            let n = if w.net.lines[k].sinks_left {
                n
            } else {
                scale(n, -ONE)
            };
            let x = step(w.net.lines[k].v[i].p, n, 60);
            let (_, age) = w.crust_at(sink, x);
            let v = &mut w.net.lines[k].v[i];
            // A new trench: only its edge, bent as deep as the plate is
            // thick, hangs.
            v.slab_km = (forces::plate_m(age) / 1000) as i32;
            v.slab_age = age as i32;
        }
    }
    if std::env::var_os("X_TOPO_CHECK").is_some() {
        topo::mend(&mut w);
    }
    w
}
