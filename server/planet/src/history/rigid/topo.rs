//! The network's topology after a tick (the rigid model): one mechanism
//! for every meeting of lines. When lines cross after the plates moved,
//! they are cut at every crossing; the pieces make a map on the sphere
//! whose faces are found by walking it, each piece's sides claiming the
//! plates they had. A face all of whose sides claim one plate is that
//! plate's; a face claimed by several (a strip of plate overrun, a plate
//! swallowed, a junction gone past) goes to the plate whose crust is
//! there, the plate that rides a trench before the one that sinks, the
//! longest claim last. A piece with one plate on both sides is gone; a
//! plate with no face left has died, and what it carried leaves it.

use super::*;

/// How strongly a piece's side claims the face beside it: the plate that
/// rides a trench first, the one that sinks under it last.
fn score(l: &Line, left: bool) -> i64 {
    match l.kind {
        LineKind::Trench => {
            if left == l.sinks_left {
                1
            } else {
                5
            }
        }
        LineKind::Collision => 4,
        LineKind::Front => 3,
        LineKind::Ridge => 2,
    }
}

/// A line that runs back over itself (a spike of no width) or stays on a
/// point is no edge: such vertices go.
fn tidy(net: &mut Net) {
    // A line's end lies on its node (an end that drifted a little away is
    // laid back on it).
    let mut on: std::collections::BTreeMap<u32, V3> = std::collections::BTreeMap::new();
    for l in &mut net.lines {
        let m = l.v.len();
        let pa = *on.entry(l.a).or_insert(l.v[0].p);
        l.v[0].p = pa;
        let pb = *on.entry(l.b).or_insert(l.v[m - 1].p);
        l.v[m - 1].p = pb;
    }
    // A node is a point: two nodes on one point are one node.
    let mut id: std::collections::BTreeMap<V3, u32> = std::collections::BTreeMap::new();
    let mut at: std::collections::BTreeMap<u32, V3> = std::collections::BTreeMap::new();
    for k in 0..net.lines.len() {
        for end in [0, 1] {
            let l = &net.lines[k];
            let (p, n) = if end == 0 {
                (l.v[0].p, l.a)
            } else {
                (l.v[l.v.len() - 1].p, l.b)
            };
            let n = if let Some(&m) = id.get(&p) {
                m
            } else {
                let m = if at.get(&n).is_none_or(|&q| q == p) {
                    n
                } else {
                    net.node(p)
                };
                id.insert(p, m);
                at.insert(m, p);
                net.nodes[m as usize].p = p;
                net.nodes[m as usize].alive = true;
                m
            };
            let l = &mut net.lines[k];
            if end == 0 {
                l.a = n;
            } else {
                l.b = n;
            }
        }
    }
    for l in &mut net.lines {
        l.v.dedup_by(|x, y| x.p == y.p);
        loop {
            let m = l.v.len();
            let at = (1..m.saturating_sub(1)).find(|&i| {
                let (u, v) = (sub(l.v[i].p, l.v[i - 1].p), sub(l.v[i + 1].p, l.v[i].p));
                u == [0, 0, 0] || v == [0, 0, 0] || dot(normalize(u), normalize(v)) < -999_000
            });
            match at {
                Some(i) => {
                    l.v.remove(i);
                }
                None => break,
            }
        }
    }
    // A piece with no length joins its two nodes into one.
    while let Some(k) = net
        .lines
        .iter()
        .position(|l| l.a != l.b && l.v.windows(2).all(|s| s[0].p == s[1].p))
    {
        let (a, b) = (net.lines[k].a, net.lines[k].b);
        net.lines.swap_remove(k);
        for l in &mut net.lines {
            if l.a == b {
                l.a = a;
            }
            if l.b == b {
                l.b = a;
            }
        }
    }
    net.lines
        .retain(|l| l.v.len() >= 2 && l.v.windows(2).any(|s| s[0].p != s[1].p));
}

/// Whether two pieces leave one node along one same direction: a strip
/// of no width (a sliver of plate whose two edges were laid onto each
/// other, two lines thinned onto one same arc). It crosses nothing, yet
/// its claims contradict each other on either side: the faces are read.
fn doubled(net: &Net) -> bool {
    let mut first: std::collections::BTreeMap<u32, Vec<V3>> = std::collections::BTreeMap::new();
    for l in &net.lines {
        let m = l.v.len();
        let (o, p) = (l.v[0].p, l.v[1].p);
        let (oe, pe) = (l.v[m - 1].p, l.v[m - 2].p);
        for (node, o, p) in [(l.a, o, p), (l.b, oe, pe)] {
            let d = sub(p, o);
            let list = first.entry(node).or_default();
            if list
                .iter()
                .any(|&e| det(o, add(o, e), add(o, d)) == 0 && dot_exact(e, d) > 0)
            {
                return true;
            }
            list.push(d);
        }
    }
    false
}

pub(crate) fn mend(w: &mut Rigid) {
    tidy(&mut w.net);
    let mut all = w.net.crossings();
    super::probe::crossings(&w.net, &all);
    let check = std::env::var_os("X_TOPO_CHECK").is_some();
    if all.is_empty() && !check && !doubled(&w.net) {
        return;
    }
    w.log.mends += 1;
    if std::env::var_os("RIGID_XDBG").is_some() && !all.is_empty() {
        let mut seen = std::collections::BTreeMap::new();
        for c in &all {
            let (l1, l2) = (&w.net.lines[c.k], &w.net.lines[c.k2]);
            let key = (l1.name, l2.name);
            *seen.entry(key).or_insert(0) += 1;
        }
        for ((n1, n2), c) in seen {
            let f = |n: u32| {
                let l = w.net.lines.iter().find(|l| l.name == n).expect("line");
                format!(
                    "{}:{:?}{}/{} born{} km{} pts{}",
                    n,
                    l.kind,
                    l.left,
                    l.right,
                    l.born,
                    l.km(),
                    l.v.len()
                )
            };
            eprintln!("  XCROSS tick {} x{} [{}] [{}]", w.tick, c, f(n1), f(n2));
        }
    }
    // A cut moves a line onto the crossing's point: cut again until no
    // line crosses another.
    for _ in 0..8 {
        if all.is_empty() {
            break;
        }
        cut(&mut w.net, &all);
        tidy(&mut w.net);
        all = w.net.crossings();
    }
    let net = &w.net;
    let n = net.lines.len();
    // The half-edges: 2k runs line k from a to b (its left side's face),
    // 2k + 1 from b to a (its right side's).
    let from = |h: usize| {
        let l = &net.lines[h / 2];
        if h.is_multiple_of(2) { l.a } else { l.b }
    };
    // A half-edge's start and the first point it heads for.
    let aim = |h: usize| {
        let l = &net.lines[h / 2];
        let m = l.v.len();
        let (o, others): (V3, Vec<V3>) = if h.is_multiple_of(2) {
            (l.v[0].p, l.v[1..].iter().map(|v| v.p).collect())
        } else {
            (
                l.v[m - 1].p,
                l.v[..m - 1].iter().rev().map(|v| v.p).collect(),
            )
        };
        (o, others.into_iter().find(|&p| p != o).unwrap_or(o))
    };
    let mut out: std::collections::BTreeMap<u32, Vec<usize>> = std::collections::BTreeMap::new();
    for h in 0..2 * n {
        out.entry(from(h)).or_default().push(h);
    }
    // Two pieces leaving along one same direction: the one that turns
    // left where they part comes later counterclockwise.
    let along_of = |h: usize| -> Vec<V3> {
        let l = &net.lines[h / 2];
        let mut v: Vec<V3> = l.v.iter().map(|x| x.p).collect();
        if h % 2 == 1 {
            v.reverse();
        }
        v
    };
    let apart = |h1: usize, h2: usize| {
        let (p1, p2) = (along_of(h1), along_of(h2));
        let mut i = 0;
        while i + 1 < p1.len() && i + 1 < p2.len() && p1[i + 1] == p2[i + 1] {
            i += 1;
        }
        if i + 1 >= p1.len() || i + 1 >= p2.len() {
            return std::cmp::Ordering::Equal;
        }
        let d = det(p1[i], p1[i + 1], p2[i + 1]);
        0.cmp(&d)
    };
    let mut pos = vec![0_usize; 2 * n];
    for list in out.values_mut() {
        // Counterclockwise seen from outside, from east, compared exactly;
        // two pieces leaving along one same direction (a strip of no
        // width) are ordered one way at one end and the other way at the
        // other, so the strip is a face.
        let (o, _) = aim(list[0]);
        let e1 = east_at(o);
        let e2 = north_at(o, e1);
        let keys: Vec<(usize, (i128, i128), i64)> = list
            .iter()
            .map(|&h| {
                let (o, to) = aim(h);
                let d = sub(to, o);
                let k = (h / 2) as i64;
                (
                    h,
                    (dot_exact(d, e1), dot_exact(d, e2)),
                    if h.is_multiple_of(2) { k } else { -k - 1 },
                )
            })
            .collect();
        let half = |(x, y): (i128, i128)| i32::from(!(y > 0 || (y == 0 && x > 0)));
        let mut sorted = keys.clone();
        sorted.sort_by(|a, b| {
            half(a.1)
                .cmp(&half(b.1))
                .then_with(|| (b.1.0 * a.1.1).cmp(&(a.1.0 * b.1.1)))
                .then_with(|| apart(a.0, b.0))
                .then_with(|| a.2.cmp(&b.2))
        });
        *list = sorted.iter().map(|k| k.0).collect();
        for (i, &h) in list.iter().enumerate() {
            pos[h] = i;
        }
    }
    let next = |h: usize| {
        let twin = h ^ 1;
        let list = &out[&from(twin)];
        list[(pos[twin] + list.len() - 1) % list.len()]
    };
    // The faces.
    let mut face = vec![usize::MAX; 2 * n];
    let mut faces: Vec<Vec<usize>> = Vec::new();
    for h0 in 0..2 * n {
        if face[h0] != usize::MAX {
            continue;
        }
        let id = faces.len();
        let mut cycle = Vec::new();
        let mut h = h0;
        while face[h] == usize::MAX && cycle.len() <= 2 * n {
            face[h] = id;
            cycle.push(h);
            h = next(h);
        }
        faces.push(cycle);
    }
    // Each face's plate.
    let claim = |h: usize| {
        let l = &net.lines[h / 2];
        if h.is_multiple_of(2) {
            (l.left, score(l, true))
        } else {
            (l.right, score(l, false))
        }
    };
    // Faces that are one region: a part of the network that touches the
    // rest nowhere (an island of lines) lies inside a face of the rest,
    // and its outer edge and that face bound one same ground. Found by
    // walking the grid, where the cells on one ground read two faces.
    let mut node_of: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    for (i, &k) in out.keys().enumerate() {
        node_of.insert(k, i);
    }
    let mut nup: Vec<usize> = (0..out.len()).collect();
    for l in &net.lines {
        let (a, b) = (find(&mut nup, node_of[&l.a]), find(&mut nup, node_of[&l.b]));
        nup[a] = b;
    }
    let comp: Vec<usize> = faces
        .iter()
        .map(|c| find(&mut nup, node_of[&from(c[0])]))
        .collect();
    if check {
        // A planar map: V - E + F = 2 for each part of the network.
        let parts = (0..out.len()).filter(|&i| find(&mut nup, i) == i).count();
        eprintln!(
            "  topo: {} nodes, {n} pieces, {} faces, {parts} parts, euler {}",
            out.len(),
            faces.len(),
            out.len() + faces.len() - n - 2 * parts
        );
    }
    let islands = comp.iter().any(|&c| c != comp[0]);
    let mut region: Vec<usize> = (0..faces.len()).collect();
    let pre_mixed = faces
        .iter()
        .any(|c| c.iter().any(|&h| claim(h).0 != claim(c[0]).0));
    let _ = pre_mixed;
    let of = Some(walk(w, net, &face));
    if let (true, Some((_, votes))) = (islands, of.as_ref()) {
        for &(f, g) in votes {
            if comp[f] != comp[g] {
                let (a, b) = (find(&mut region, f), find(&mut region, g));
                region[a] = b;
            }
        }
    }
    let region: Vec<usize> = (0..faces.len()).map(|f| find(&mut region, f)).collect();
    let mut cycles: Vec<Vec<usize>> = vec![Vec::new(); faces.len()];
    for (f, c) in faces.iter().enumerate() {
        cycles[region[f]].extend_from_slice(c);
    }
    let cycle_of = |r: usize| -> &Vec<usize> { &cycles[r] };
    let mixed: Vec<bool> = (0..faces.len())
        .map(|r| {
            // Every face's ground is read: the lines' claims can be
            // stale where a face was merged, and the ground decides.
            region[r] == r
        })
        .collect();
    let held = of
        .as_ref()
        .map(|(of, _)| held(w, net, of, &region, &faces, &mixed));
    let mut plate_of = vec![NONE; faces.len()];
    // A side of a piece whose plate is not its face's (see below).
    let mut over = vec![NONE; 2 * n];
    // The faces no plate's ground covers: gaps.
    let mut gap = vec![false; faces.len()];
    // How many cells each region holds.
    let mut size = vec![0_u32; faces.len()];
    if let Some((of, _)) = of.as_ref() {
        for &f in of.iter().filter(|&&f| f != usize::MAX) {
            size[region[f]] += 1;
        }
    }
    for f in (0..faces.len()).filter(|&f| region[f] == f) {
        let cycle = cycle_of(f).clone();
        let first = claim(cycle[0]).0;
        let (cells, cover) = held.as_ref().map_or((0, [0; MAXP]), |h| (h.0[f], h.1[f]));
        let covered: i64 = cover.iter().map(|&c| i64::from(c)).sum();
        let ground = cells > 0 && 2 * covered > i64::from(cells);
        let top = (0..MAXP)
            .max_by_key(|&p| (cover[p], std::cmp::Reverse(p)))
            .unwrap_or(0);
        // A probe (`RIGID_HOLEBIRTH`): a face of 20 cells or more given to
        // a plate whose ground covers less than nine tenths of it.
        let tell = |to: u8, why: &str| {
            if std::env::var_os("RIGID_HOLEBIRTH").is_some() && cells >= 20 {
                let mine = if to == NONE { 0 } else { cover[to as usize] };
                if mine * 10 < cells * 9 {
                    let mut claims: Vec<u8> = cycle.iter().map(|&h| claim(h).0).collect();
                    claims.sort_unstable();
                    claims.dedup();
                    // Pieces with both sides in the face (a bridge or a
                    // dangling piece: no boundary between its two plates).
                    let inside: Vec<(usize, char, u8, u8, i64)> = cycle
                        .iter()
                        .filter(|&&h| h % 2 == 0 && cycle.contains(&(h ^ 1)))
                        .map(|&h| {
                            let l = &net.lines[h / 2];
                            (
                                h / 2,
                                format!("{:?}", l.kind).chars().next().unwrap_or('?'),
                                l.left,
                                l.right,
                                l.km(),
                            )
                        })
                        .collect();
                    eprintln!(
                        "MEND face cells {cells} to {to} ({why}) covering {mine}; claims {claims:?} cover {:?} pieces {} two-sided {inside:?}",
                        (0..MAXP)
                            .filter(|&p| cover[p] > 0)
                            .map(|p| (p, cover[p]))
                            .collect::<Vec<_>>(),
                        cycle.len()
                    );
                }
            }
        };
        // A face whose ground two plates share, each more of it than a
        // plate can come over in a tick: its edge does not part them (a
        // piece whose two sides lie in the face, lines laid onto each
        // other, an island's inside read as its outside), and no plate
        // overran the other's part. Each side of its pieces keeps the
        // plate it claims if that plate's ground is there; the others go
        // to the plate whose ground covers most. Only what a plate's
        // ground came over changes hands: no plate goes farther than
        // [`TICK_KM`] in a tick, so what it comes over is at most a band
        // that deep along the face's edge (2 December 2026, the study's
        // P8: with a quarter of the face as the bar, plate 22's ground,
        // 1,576 cells of a 7,967-cell face, was handed whole to plate 10,
        // which carried nothing there, a hole of 1,571 cells).
        let edge_km: i64 = cycle.iter().map(|&h| net.lines[h / 2].km()).sum();
        let cell_km2 =
            (w.sphere.area_km2.iter().map(|&a| i64::from(a)).sum::<i64>() / CELLS as i64).max(1);
        let spill = (edge_km * TICK_KM / cell_km2 + 1) as u32;
        let second = (0..MAXP)
            .filter(|&p| p != top)
            .map(|p| cover[p])
            .max()
            .unwrap_or(0);
        if ground && cells >= 4 && second > spill {
            plate_of[f] = top as u8;
            for &h in &cycle {
                let p = claim(h).0;
                over[h] = if p != NONE && cover[p as usize] > spill {
                    p
                } else {
                    top as u8
                };
            }
            super::probe::with(|t| t.split_faces += 1);
            continue;
        }
        if cycle.iter().all(|&h| claim(h).0 == first) && (!ground || first as usize == top) {
            plate_of[f] = first;
            if ground {
                tell(first, "claimed");
            }
            continue;
        }
        gap[f] = !ground;
        super::probe::with(|t| {
            t.contested += 1;
            if ground {
                t.by_ground += 1;
            }
        });
        if !ground && std::env::var_os("RIGID_GAPS").is_some() {
            // The outer plates in runs along the cycle.
            let outs: Vec<u8> = cycle.iter().map(|&h| claim(h ^ 1).0).collect();
            let runs = (0..outs.len())
                .filter(|&i| outs[i] != outs[(i + 1) % outs.len()])
                .count();
            let ins: Vec<u8> = cycle.iter().map(|&h| claim(h).0).collect();
            let mut o = outs.clone();
            o.sort_unstable();
            o.dedup();
            let mut is = ins.clone();
            is.sort_unstable();
            is.dedup();
            let km: i64 = cycle.iter().map(|&h| net.lines[h / 2].km()).sum();
            eprintln!(
                "  gapface cells {cells} pieces {} km {km} outer {o:?} runs {runs} inner {is:?} cover {:?}",
                cycle.len(),
                (0..MAXP)
                    .filter(|&p| cover[p] > 0)
                    .map(|p| (p, cover[p]))
                    .collect::<Vec<_>>()
            );
        }
        // Claims that disagree. The plates on either side of the face's
        // pieces whose own ground, moved with them this step, covers most
        // of it: of these, the one that holds most of the face's edge,
        // each side weighed by how strongly it holds (the plate that
        // rides a trench over the one that sinks). If none covers it (a
        // gap), the plate its pieces' inner sides claim most strongly.
        let mut inner = [0_i64; MAXP];
        let mut both = [0_i64; MAXP];
        let mut outer = [0_i64; MAXP];
        for &h in &cycle {
            let km = net.lines[h / 2].km() + 1;
            let (p, s) = claim(h);
            let (q, t) = claim(h ^ 1);
            if p != NONE {
                inner[p as usize] += s * km;
                both[p as usize] += s * km;
            }
            if q != NONE {
                both[q as usize] += t * km;
                outer[q as usize] += km;
            }
        }
        // Ground stands where a plate's moved ground covers it: the face
        // is the plate's that covers most of it, as soon as moved ground
        // covers most of the face. Only a face most of which no ground
        // covers is a gap: plates moved apart there, and it is theirs,
        // the plates around it (its pieces' outer sides), never a rider's
        // across a trench (no ring of slabs can face inward).
        let best = if ground {
            (0..MAXP)
                .filter(|&p| cover[p] > 0)
                .max_by_key(|&p| (cover[p], both[p], std::cmp::Reverse(p)))
                .map(|p| (both[p], p as u8))
        } else if (0..MAXP).any(|p| outer[p] > 0) {
            (0..MAXP)
                .filter(|&p| outer[p] > 0)
                .max_by_key(|&p| (outer[p], std::cmp::Reverse(p)))
                .map(|p| (outer[p], p as u8))
        } else {
            (0..MAXP)
                .filter(|&p| inner[p] > 0)
                .max_by_key(|&p| (inner[p], std::cmp::Reverse(p)))
                .map(|p| (inner[p], p as u8))
        };
        plate_of[f] = best.map_or(first, |b| b.1);
        tell(plate_of[f], if ground { "ground" } else { "gap" });
        if super::probe::on() && !cycle.iter().any(|&h| claim(h).0 == plate_of[f]) {
            let touches = cycle.iter().any(|&h| claim(h ^ 1).0 == plate_of[f]);
            super::probe::with(|t| {
                t.to_stranger += 1;
                if !touches {
                    t.island_given += 1;
                    t.island_cells.push(i64::from(cells));
                }
            });
        }
    }
    // Gaps: faces no plate's ground covered, opened as the plates around
    // them moved apart. New floor fills each, dated at its opening: split
    // between the two plates that part, along a line halfway between
    // them, which is a ridge where they part across it.
    let mut fills: Vec<Fill> = Vec::new();
    let mut new_lines: Vec<NewLine> = Vec::new();
    for f in (0..faces.len()).filter(|&f| gap[f] && region[f] == f) {
        if (0..faces.len()).any(|g| g != f && region[g] == f) {
            // A gap around an island of lines: a ring, not a polygon; its
            // plate's ground stays as the claims give it.
            continue;
        }
        let cycle = &faces[f];
        let outs: Vec<u8> = cycle.iter().map(|&h| claim(h ^ 1).0).collect();
        let m = cycle.len();
        // The runs of the plates around, from a change of plate.
        let start = (0..m).find(|&i| outs[i] != outs[(i + m - 1) % m]);
        let runs: Vec<(u8, Vec<usize>)> = match start {
            None => Vec::new(),
            Some(s0) => {
                let mut runs: Vec<(u8, Vec<usize>)> = Vec::new();
                for j in 0..m {
                    let i = (s0 + j) % m;
                    match runs.last_mut() {
                        Some((p, hs)) if *p == outs[i] => hs.push(cycle[i]),
                        _ => runs.push((outs[i], vec![cycle[i]])),
                    }
                }
                runs
            }
        };
        let chain = |hs: &[usize]| -> Vec<V3> {
            let mut pts: Vec<V3> = Vec::new();
            for &h in hs {
                for p in along_of(h) {
                    if pts.last() != Some(&p) {
                        pts.push(p);
                    }
                }
            }
            pts
        };
        let two = runs.len() == 2 && runs[0].0 != NONE && runs[1].0 != NONE;
        let (a_pts, b_pts) = if two {
            (chain(&runs[0].1), chain(&runs[1].1))
        } else {
            (Vec::new(), Vec::new())
        };
        if two && a_pts.len() >= 2 && b_pts.len() >= 2 && a_pts[0] != b_pts[0] {
            // The A run goes from j1 to j2 with the gap on its left, the B
            // run back from j2 to j1. The spreading line pairs them point
            // by point, halfway.
            let (pa, pb) = (runs[0].0, runs[1].0);
            let (j1, j2) = (from(runs[0].1[0]), from(runs[1].1[0]));
            let back: Vec<V3> = b_pts.iter().rev().copied().collect();
            let k = a_pts.len().max(back.len());
            let (ea, eb) = (
                super::motion::paired(&a_pts, k),
                super::motion::paired(&back, k),
            );
            let mut ridge: Vec<V3> = (0..k).map(|i| mid(ea[i], eb[i])).collect();
            ridge[0] = a_pts[0];
            ridge[k - 1] = b_pts[0];
            let mut pts = ridge.clone();
            pts.dedup();
            if pts.len() >= 2 {
                // Each part between its plate's edge and the spreading
                // line, point by point, as a ribbon: small triangles near
                // where they lie, A's edge with the gap on its left, B's
                // (run back) with it on its right.
                fills.push(Fill {
                    plate: pa,
                    poly: Vec::new(),
                    ribbon: Some((ea, ridge.clone(), false)),
                });
                fills.push(Fill {
                    plate: pb,
                    poly: Vec::new(),
                    ribbon: Some((eb, ridge, true)),
                });
                for &h in &runs[0].1 {
                    over[h] = pa;
                }
                for &h in &runs[1].1 {
                    over[h] = pb;
                }
                super::probe::with(|t| t.gap_shared += 1);
                new_lines.push(NewLine {
                    pts,
                    left: pb,
                    right: pa,
                    a: j1,
                    b: j2,
                });
                continue;
            }
        }
        // No two plates around to share it: it is the plate's the claims
        // gave it, all new floor.
        let p = plate_of[f];
        super::probe::with(|t| t.gap_whole += 1);
        if p != NONE {
            let pts = chain(cycle);
            fills.push(Fill {
                plate: p,
                poly: pts.iter().map(|&x| (x, false)).collect(),
                ribbon: None,
            });
        }
    }
    let plate_of: Vec<u8> = (0..faces.len()).map(|f| plate_of[region[f]]).collect();
    // The pieces take the plates of their faces; a piece with one plate
    // on both sides is gone.
    for k in 0..n {
        let side = |h: usize| {
            if over[h] == NONE {
                plate_of[face[h]]
            } else {
                over[h]
            }
        };
        let (l, r) = (side(2 * k), side(2 * k + 1));
        let line = &mut w.net.lines[k];
        line.left = l;
        line.right = r;
    }
    for fill in &fills {
        accrete(w, fill);
    }
    w.log.gaps_filled += fills.len() as u32;
    for nl in new_lines {
        let v: Vec<Vx> = nl.pts.iter().map(|&p| Vx::at(p)).collect();
        let k = w
            .net
            .add(LineKind::Ridge, (nl.left, nl.right), (nl.a, nl.b), v, w.t);
        // A ridge where its plates part across it, else a front.
        let l = &w.net.lines[k];
        let closing: i64 = (0..l.v.len())
            .map(|i| super::events::closing(w, l, i))
            .sum();
        if closing >= 0 {
            w.net.lines[k].kind = LineKind::Front;
        } else {
            w.log.ridges_born_in_gaps += 1;
        }
    }
    w.net.lines.retain(|l| l.left != l.right);
    w.net.prune();
    w.net.join();
    // Plates with no face left have died.
    let mut has = [false; MAXP];
    for l in &w.net.lines {
        has[l.left as usize] = true;
        has[l.right as usize] = true;
    }
    for p in 0..MAXP {
        if w.plates[p].alive && !has[p] {
            w.plates[p].alive = false;
            w.plates[p].died = w.t;
            w.log.plates_swallowed += 1;
        }
    }
    if super::probe::on() {
        let alive = w.plates.iter().filter(|p| p.alive).count() as i64;
        let r = super::probe::regions(&w.net);
        super::probe::with(|t| t.surplus_after_mend.push(r - alive));
    }
}

/// New floor to lay in a gap: a polygon (its inside on the left of each
/// edge), each corner marked if it lies on the plate's edge (the floor
/// there is as old as the tick) or on the spreading line (born now).
struct Fill {
    plate: u8,
    poly: Vec<(V3, bool)>,
    /// Or a plate's edge and the spreading line, paired point by point,
    /// and whether the plate lies on the edge's left.
    ribbon: Option<(Vec<V3>, Vec<V3>, bool)>,
}

/// A line born across a gap.
struct NewLine {
    pts: Vec<V3>,
    left: u8,
    right: u8,
    a: u32,
    b: u32,
}

/// A gap's floor laid in its plate's frame, as triangles cut from the
/// polygon by its ears, dated like a ribbon's: born at this tick, its
/// corners on the plate's edge older by the tick.
fn accrete(w: &mut Rigid, fill: &Fill) {
    if let Some((edge, line, on_left)) = &fill.ribbon {
        super::motion::ribbon(w, fill.plate, *on_left, edge, line, 0);
        return;
    }
    let pts: Vec<V3> = fill.poly.iter().map(|x| x.0).collect();
    let home = w.plates[fill.plate as usize].home;
    let back = w.carried.frames[home as usize].back;
    for [i, j, k] in ears(&pts) {
        let tri = [pts[i], pts[j], pts[k]];
        // Under a km² is a sliver of rounding (as for a ribbon).
        if det(tri[0], tri[1], tri[2]).abs() < 49_000_000_000 {
            continue;
        }
        w.carried.tris.push(Tri {
            frame: home,
            p: tri.map(|x| apply(&back, x)),
            old: [fill.poly[i].1, fill.poly[j].1, fill.poly[k].1],
            born: w.tick,
            alive: true,
            unseen: 0,
            span: w.tick_my as u32,
        });
    }
}

/// A simple polygon on the sphere, its inside on the left of each edge,
/// cut into triangles: an ear (a corner that turns left, no other corner
/// in it) is cut off, again and again.
fn ears(poly: &[V3]) -> Vec<[usize; 3]> {
    let mut idx: Vec<usize> = (0..poly.len()).collect();
    idx.dedup_by(|x, y| poly[*x] == poly[*y]);
    while idx.len() > 1 && poly[idx[0]] == poly[idx[idx.len() - 1]] {
        idx.pop();
    }
    let mut out = Vec::new();
    while idx.len() > 3 {
        let m = idx.len();
        let corner = |i: usize| (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
        let ear = (0..m).find(|&i| {
            let (a, b, c) = corner(i);
            let (pa, pb, pc) = (poly[a], poly[b], poly[c]);
            det(pa, pb, pc) > 0
                && idx.iter().all(|&j| {
                    let x = poly[j];
                    x == pa || x == pb || x == pc || !in_triangle(pa, pb, pc, x)
                })
        });
        if let Some(i) = ear {
            let (a, b, c) = corner(i);
            out.push([a, b, c]);
            idx.remove(i);
            continue;
        }
        // A corner on a straight run is no corner.
        match (0..m).find(|&i| {
            let (a, b, c) = corner(i);
            det(poly[a], poly[b], poly[c]) == 0
        }) {
            Some(i) => {
                idx.remove(i);
            }
            None => break,
        }
    }
    if idx.len() == 3 && det(poly[idx[0]], poly[idx[1]], poly[idx[2]]) > 0 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// Each cell's face, read by walking the grid from cell to cell crossing
/// pieces; and the pairs of faces that two ways to one cell read (one
/// ground seen from two parts of the network).
#[allow(clippy::type_complexity)]
fn walk(w: &Rigid, net: &Net, face: &[usize]) -> (Vec<usize>, Vec<(usize, usize)>) {
    let index = Index::new(net, w.sphere, &w.rings);
    let across = |near: &[usize], from: V3, to: V3| {
        let mut best: Option<(i64, usize)> = None;
        for &c in near {
            for &(k, i) in &index.at[c] {
                let l = &net.lines[k as usize];
                let (a, b) = (l.v[i as usize].p, l.v[i as usize + 1].p);
                if !crosses(from, to, a, b) {
                    continue;
                }
                let t = crossing_fine(from, to, a, b);
                let h = 2 * k as usize + usize::from(!left_of(a, b, to));
                if best.is_none_or(|(bt, _)| t > bt) {
                    best = Some((t, face[h]));
                }
            }
        }
        best.map(|b| b.1)
    };
    let mut of = vec![usize::MAX; CELLS];
    let (k0, q) = start_point(net).unwrap_or((0, net.lines[0].v[0].p));
    let c0 = w.sphere.cell_of(q);
    of[c0] = across(&[c0], q, w.sphere.centre[c0]).unwrap_or(face[2 * k0]);
    // What each step from a cell to its neighbour crosses, read on many
    // threads before the walk (the walk reads every one).
    let sphere = w.sphere;
    let reads: Vec<Vec<Option<usize>>> = super::par::map(CELLS, |c| {
        sphere.links[c]
            .iter()
            .map(|&(n, _)| {
                across(
                    &[c, n as usize],
                    sphere.centre[c],
                    sphere.centre[n as usize],
                )
            })
            .collect()
    });
    let mut votes = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::from([c0]);
    while let Some(c) = queue.pop_front() {
        for (j, &(n, _)) in w.sphere.links[c].iter().enumerate() {
            let n = n as usize;
            let read = reads[c][j].unwrap_or(of[c]);
            if of[n] == usize::MAX {
                of[n] = read;
                queue.push_back(n);
            } else if of[n] != read {
                votes.insert((read.min(of[n]), read.max(of[n])));
            }
        }
    }
    (of, votes.into_iter().collect())
}

/// For each region, the cells in it, and how many of them each plate's
/// ground covers after this step's motion: each cell a plate held before
/// it (its label), carried by the plate's turn, lands in one region.
/// Every plate counts, not only those whose lines' sides claim the
/// region: measured (2 December 2026), a plate's whole face whose lines
/// all claimed its neighbour (stale claims after a cut) was read as
/// covered by no one and given to that neighbour, which carried nothing
/// there (holes of 1,100 to 2,400 cells born in one tick).
#[allow(clippy::type_complexity)]
fn held(
    w: &Rigid,
    net: &Net,
    of: &[usize],
    region: &[usize],
    faces: &[Vec<usize>],
    mixed: &[bool],
) -> (Vec<u32>, Vec<[u32; MAXP]>) {
    let turn: Vec<M3> = (0..MAXP)
        .map(|p| stage(w.plates[p].omega, w.tick_my))
        .collect();
    let mut cells = vec![0_u32; faces.len()];
    let mut count = vec![[0_u32; MAXP]; faces.len()];
    for c in 0..CELLS {
        if of[c] == usize::MAX {
            continue;
        }
        let r = region[of[c]];
        if mixed[r] {
            cells[r] += 1;
        }
    }
    for c in 0..CELLS {
        let p = w.plate[c];
        if p == NONE || !w.plates[p as usize].alive {
            continue;
        }
        let y = apply(&turn[p as usize], w.sphere.centre[c]);
        let to = w.sphere.cell_of(y);
        if of[to] == usize::MAX {
            continue;
        }
        let r = region[of[to]];
        if mixed[r] {
            count[r][p as usize] += 1;
        }
    }
    // A region too small to hold a cell: read at its corners' mean, by
    // the plates around it, each carried back.
    let back: Vec<M3> = (0..MAXP)
        .map(|p| {
            let o = w.plates[p].omega;
            stage([-o[0], -o[1], -o[2]], w.tick_my)
        })
        .collect();
    let none: Vec<usize> = (0..faces.len())
        .filter(|&r| mixed[r] && cells[r] == 0)
        .collect();
    for r in none {
        let mut sum = [0_i64; 3];
        let mut near = [false; MAXP];
        for f in (0..faces.len()).filter(|&f| region[f] == r) {
            for &h in &faces[f] {
                let l = &net.lines[h / 2];
                let p = if h.is_multiple_of(2) {
                    l.v[0].p
                } else {
                    l.v[l.v.len() - 1].p
                };
                sum = add(sum, p);
                for q in [l.left, l.right] {
                    if q != NONE {
                        near[q as usize] = true;
                    }
                }
            }
        }
        let x = normalize(sum);
        cells[r] += 1;
        for p in (0..MAXP).filter(|&p| near[p]) {
            let y = apply(&back[p], x);
            if w.plate[w.sphere.cell_of(y)] as usize == p {
                count[r][p] += 1;
            }
        }
    }
    (cells, count)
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

/// Every line cut at every crossing, each crossing a node of both.
fn cut(net: &mut Net, all: &[Cross]) {
    let nodes: Vec<u32> = all.iter().map(|c| net.node(c.x)).collect();
    let mut at: Vec<Vec<(usize, i64, u32)>> = vec![Vec::new(); net.lines.len()];
    for (c, &nd) in all.iter().zip(&nodes) {
        at[c.k].push((c.i, c.t, nd));
        at[c.k2].push((c.i2, c.t2, nd));
    }
    let old = std::mem::take(&mut net.lines);
    for (k, line) in old.into_iter().enumerate() {
        let mut cuts = std::mem::take(&mut at[k]);
        if cuts.is_empty() {
            net.lines.push(line);
            continue;
        }
        cuts.sort_unstable();
        let mut piece = line.clone();
        piece.v = vec![line.v[0]];
        let mut first = true;
        let mut c = 0;
        for i in 0..line.v.len() - 1 {
            while c < cuts.len() && cuts[c].0 == i {
                let nd = cuts[c].2;
                let mut x = Vx::between(&line.v[i], &line.v[i + 1]);
                x.p = net.nodes[nd as usize].p;
                x.transform = line.v[i].transform;
                piece.v.push(x);
                piece.b = nd;
                if !first {
                    net.next_name += 1;
                    piece.name = net.next_name;
                }
                first = false;
                net.lines.push(piece.clone());
                piece.a = nd;
                piece.v = vec![x];
                c += 1;
            }
            piece.v.push(line.v[i + 1]);
        }
        piece.b = line.b;
        if !first {
            net.next_name += 1;
            piece.name = net.next_name;
        }
        net.lines.push(piece);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    fn at(lat: i64, lon: i64) -> V3 {
        from_lat_lon(lat * 10, lon * 10)
    }

    #[test]
    fn a_gap_is_cut_into_ears_that_cover_it_once() {
        // An L, its inside on the left of each edge; the notch is outside.
        let poly = [
            at(0, 0),
            at(0, 20),
            at(10, 20),
            at(10, 10),
            at(20, 10),
            at(20, 0),
        ];
        let tris = ears(&poly);
        assert_eq!(tris.len(), poly.len() - 2);
        let hits = |x: V3| {
            tris.iter()
                .filter(|t| in_triangle(poly[t[0]], poly[t[1]], poly[t[2]], x))
                .count()
        };
        for x in [at(5, 5), at(5, 15), at(15, 5), at(3, 18)] {
            assert_eq!(hits(x), 1, "inside, once");
        }
        assert_eq!(hits(at(15, 15)), 0, "the notch is not the gap's");
    }

    #[test]
    fn two_pieces_laid_on_one_arc_are_read() {
        let mut net = Net::default();
        let (a, b) = (net.node(at(0, 0)), net.node(at(0, 1)));
        let v = vec![Vx::at(at(0, 0)), Vx::at(at(0, 1))];
        net.add(LineKind::Trench, (1, 2), (a, b), v.clone(), 0);
        assert!(!doubled(&net));
        let mut bent = v.clone();
        bent.insert(1, Vx::at(from_lat_lon(1, 5)));
        net.add(LineKind::Front, (2, 1), (a, b), bent, 0);
        assert!(!doubled(&net), "a lens is no strip");
        net.add(LineKind::Front, (2, 1), (a, b), v, 0);
        assert!(doubled(&net), "a strip of no width");
    }
}
