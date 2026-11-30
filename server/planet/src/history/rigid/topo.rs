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

pub(crate) fn mend(w: &mut Rigid) {
    tidy(&mut w.net);
    let mut all = w.net.crossings();
    let check = std::env::var_os("X_TOPO_CHECK").is_some();
    if all.is_empty() && !check {
        return;
    }
    w.log.mends += 1;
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
        if cycle.iter().all(|&h| claim(h).0 == first) && (!ground || first as usize == top) {
            plate_of[f] = first;
            continue;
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
    }
    let plate_of: Vec<u8> = (0..faces.len()).map(|f| plate_of[region[f]]).collect();
    // The pieces take the plates of their faces; a piece with one plate
    // on both sides is gone.
    for k in 0..n {
        let (l, r) = (plate_of[face[2 * k]], plate_of[face[2 * k + 1]]);
        let line = &mut w.net.lines[k];
        line.left = l;
        line.right = r;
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
    let l = &net.lines[0];
    let (a, b) = (l.v[0].p, l.v[1].p);
    let q = step(mid(a, b), left_normal(a, b), 3);
    let c0 = w.sphere.cell_of(q);
    of[c0] = across(&[c0], q, w.sphere.centre[c0]).unwrap_or(face[0]);
    let mut votes = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::from([c0]);
    while let Some(c) = queue.pop_front() {
        for &(n, _) in &w.sphere.links[c] {
            let n = n as usize;
            let read = across(&[c, n], w.sphere.centre[c], w.sphere.centre[n]).unwrap_or(of[c]);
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

/// For each region, the cells in it, and how many of them each plate held
/// before this step's motion (its ground moved with it).
#[allow(clippy::type_complexity)]
fn held(
    w: &Rigid,
    net: &Net,
    of: &[usize],
    region: &[usize],
    faces: &[Vec<usize>],
    mixed: &[bool],
) -> (Vec<u32>, Vec<[u32; MAXP]>) {
    let back: Vec<M3> = (0..MAXP)
        .map(|p| {
            let o = w.plates[p].omega;
            stage([-o[0], -o[1], -o[2]], w.tick_my)
        })
        .collect();
    let mut cells = vec![0_u32; faces.len()];
    let mut count = vec![[0_u32; MAXP]; faces.len()];
    let mut seen = vec![[false; MAXP]; faces.len()];
    for (f, c) in faces.iter().enumerate() {
        let r = region[f];
        if !mixed[r] {
            continue;
        }
        for &h in c {
            let l = &net.lines[h / 2];
            for p in [l.left, l.right] {
                if p != NONE {
                    seen[r][p as usize] = true;
                }
            }
        }
    }
    let tally = |r: usize, x: V3, cells: &mut [u32], count: &mut [[u32; MAXP]]| {
        cells[r] += 1;
        for p in (0..MAXP).filter(|&p| seen[r][p]) {
            let y = apply(&back[p], x);
            if w.plate[w.sphere.cell_of(y)] as usize == p {
                count[r][p] += 1;
            }
        }
    };
    for c in 0..CELLS {
        if of[c] == usize::MAX {
            continue;
        }
        let r = region[of[c]];
        if mixed[r] {
            tally(r, w.sphere.centre[c], &mut cells, &mut count);
        }
    }
    // A region too small to hold a cell: read at its corners' mean.
    let none: Vec<usize> = (0..faces.len())
        .filter(|&r| mixed[r] && cells[r] == 0)
        .collect();
    for r in none {
        let mut sum = [0_i64; 3];
        for f in (0..faces.len()).filter(|&f| region[f] == r) {
            for &h in &faces[f] {
                let l = &net.lines[h / 2];
                let p = if h.is_multiple_of(2) {
                    l.v[0].p
                } else {
                    l.v[l.v.len() - 1].p
                };
                sum = add(sum, p);
            }
        }
        tally(r, normalize(sum), &mut cells, &mut count);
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
