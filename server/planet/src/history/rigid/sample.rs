//! The grid as a sampler (the rigid model): which plate a point lies in,
//! read from the lines alone. One walks from cell to cell; where a step
//! crosses a line, one is on the side of the line one arrives at. The grid
//! owns nothing: it asks.

use super::*;

/// The lines' segments near each cell: (line, segment).
pub(crate) struct Index {
    pub(crate) at: Vec<Vec<(u32, u32)>>,
}

/// Each cell, its neighbours, and theirs.
pub(crate) fn rings(sphere: &Sphere) -> Vec<Vec<u32>> {
    (0..CELLS)
        .map(|c| {
            let mut r = vec![c as u32];
            for &(n, _) in &sphere.links[c] {
                if !r.contains(&n) {
                    r.push(n);
                }
                for &(m, _) in &sphere.links[n as usize] {
                    if !r.contains(&m) {
                        r.push(m);
                    }
                }
            }
            r
        })
        .collect()
}

impl Index {
    pub(crate) fn new(net: &Net, sphere: &Sphere, rings: &[Vec<u32>]) -> Self {
        let mut at: Vec<Vec<(u32, u32)>> = vec![Vec::new(); CELLS];
        for (k, l) in net.lines.iter().enumerate() {
            for i in 0..l.v.len() - 1 {
                let (a, b) = (l.v[i].p, l.v[i + 1].p);
                let mut seen: Vec<u32> = Vec::with_capacity(40);
                for q in [a, mid(a, b), b] {
                    for &c in &rings[sphere.cell_of(q)] {
                        if !seen.contains(&c) {
                            seen.push(c);
                            at[c as usize].push((k as u32, i as u32));
                        }
                    }
                }
            }
        }
        Self { at }
    }

    /// The plate on `to`'s side of the last line crossed walking from
    /// `from` to `to` (the segments near the cells `near`), if any.
    pub(crate) fn last_crossing(&self, net: &Net, near: &[usize], from: V3, to: V3) -> Option<u8> {
        let mut best: Option<(i64, u8)> = None;
        for &c in near {
            for &(k, i) in &self.at[c] {
                let l = &net.lines[k as usize];
                let (a, b) = (l.v[i as usize].p, l.v[i as usize + 1].p);
                if !crosses(from, to, a, b) {
                    continue;
                }
                let t = crossing_fine(from, to, a, b);
                let plate = if left_of(a, b, to) { l.left } else { l.right };
                if best.is_none_or(|(bt, _)| t > bt) {
                    best = Some((t, plate));
                }
            }
        }
        best.map(|(_, p)| p)
    }
}

/// Where a walk over the grid starts: a point on the left of one line,
/// with that line. The point a step left of a segment lies in the
/// segment's left face only if no other line passes between them (a
/// segment shorter than the step, at a junction, did not hold): so the
/// longest segment is taken, the step a tenth of it, and the path from
/// the point back to the segment checked exactly against every other
/// segment.
pub(crate) fn start_point(net: &Net) -> Option<(usize, V3)> {
    let mut segs: Vec<(i64, usize, usize)> = net
        .lines
        .iter()
        .enumerate()
        .flat_map(|(k, l)| (0..l.v.len() - 1).map(move |i| (arc_km(l.v[i].p, l.v[i + 1].p), k, i)))
        .collect();
    segs.sort_unstable_by_key(|&(km, k, i)| (std::cmp::Reverse(km), k, i));
    segs.iter().find_map(|&(km, k, i)| {
        let l = &net.lines[k];
        let (a, b) = (l.v[i].p, l.v[i + 1].p);
        let m = mid(a, b);
        let q = step(m, left_normal(a, b), (km / 10).max(1));
        let clear = det(a, b, q) > 0
            && net.lines.iter().enumerate().all(|(k2, l2)| {
                (0..l2.v.len() - 1)
                    .all(|i2| (k2, i2) == (k, i) || !crosses(q, m, l2.v[i2].p, l2.v[i2 + 1].p))
            });
        clear.then_some((k, q))
    })
}

/// Each cell's plate, and how many pairs of neighbouring cells the lines
/// do not separate consistently (a broken network: should be 0).
pub(crate) fn label(net: &Net, sphere: &Sphere, index: &Index) -> (Vec<u8>, u32) {
    let mut plate = vec![NONE; CELLS];
    let Some((k, q)) = start_point(net) else {
        return (vec![0; CELLS], 0);
    };
    let l = &net.lines[k];
    let c0 = sphere.cell_of(q);
    plate[c0] = index
        .last_crossing(net, &[c0], q, sphere.centre[c0])
        .unwrap_or(l.left);
    // What each step from a cell to its neighbour crosses, read on many
    // threads before the walk; a cell far from every line crosses
    // nothing.
    let reads: Vec<Vec<Option<u8>>> = super::par::map(CELLS, |c| {
        sphere.links[c]
            .iter()
            .map(|&(n, _)| {
                let n = n as usize;
                if index.at[c].is_empty() && index.at[n].is_empty() {
                    None
                } else {
                    index.last_crossing(net, &[c, n], sphere.centre[c], sphere.centre[n])
                }
            })
            .collect()
    });
    let mut queue = std::collections::VecDeque::from([c0]);
    while let Some(c) = queue.pop_front() {
        for (j, &(n, _)) in sphere.links[c].iter().enumerate() {
            let n = n as usize;
            if plate[n] != NONE {
                continue;
            }
            plate[n] = reads[c][j].unwrap_or(plate[c]);
            queue.push_back(n);
        }
    }
    let mut odd = 0;
    let count = std::env::var_os("RIGID_DEBUG").is_some();
    for c in (0..CELLS).filter(|_| count) {
        for &(n, _) in &sphere.links[c] {
            let n = n as usize;
            if n < c {
                continue;
            }
            let got = index
                .last_crossing(net, &[c, n], sphere.centre[c], sphere.centre[n])
                .unwrap_or(plate[c]);
            if got != plate[n] {
                odd += 1;
            }
        }
    }
    (plate, odd)
}

/// The plate at a point, exactly: its cell's plate, then the lines
/// crossed from the cell's centre to the point.
pub(crate) fn plate_at(sphere: &Sphere, net: &Net, index: &Index, plate: &[u8], x: V3) -> u8 {
    let c = sphere.cell_of(x);
    index
        .last_crossing(net, &[c], sphere.centre[c], x)
        .unwrap_or(plate[c])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn a_walk_starts_on_the_left_of_its_line() {
        // The first line's first segment is 2 km long, at a junction where
        // another line leaves at a narrow angle on its left: a step of
        // 3 km left of it lay across the other line.
        let mut net = Net::default();
        let o = from_lat_lon(0, 0);
        let near = step(o, [0, ONE, 0], 2);
        let far = from_lat_lon(0, 50);
        let (a, b, c) = (net.node(o), net.node(far), net.node(from_lat_lon(1, 50)));
        net.add(
            LineKind::Ridge,
            (1, 2),
            (a, b),
            vec![Vx::at(o), Vx::at(near), Vx::at(far)],
            0,
        );
        net.add(
            LineKind::Ridge,
            (3, 1),
            (a, c),
            vec![Vx::at(o), Vx::at(from_lat_lon(1, 50))],
            0,
        );
        let (k, q) = start_point(&net).expect("a start");
        let l = &net.lines[k];
        let seg = (0..l.v.len() - 1)
            .max_by_key(|&i| arc_km(l.v[i].p, l.v[i + 1].p))
            .expect("a segment");
        assert!(det(l.v[seg].p, l.v[seg + 1].p, q) > 0, "on its left");
        let m = mid(l.v[seg].p, l.v[seg + 1].p);
        for (k2, l2) in net.lines.iter().enumerate() {
            for i in 0..l2.v.len() - 1 {
                assert!(
                    (k2, i) == (k, seg) || !crosses(q, m, l2.v[i].p, l2.v[i + 1].p),
                    "no line between"
                );
            }
        }
    }
}
