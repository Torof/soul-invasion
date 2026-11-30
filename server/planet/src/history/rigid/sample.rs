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

/// Each cell's plate, and how many pairs of neighbouring cells the lines
/// do not separate consistently (a broken network: should be 0).
pub(crate) fn label(net: &Net, sphere: &Sphere, index: &Index) -> (Vec<u8>, u32) {
    let mut plate = vec![NONE; CELLS];
    let Some(l) = net.lines.iter().find(|l| l.v.len() >= 2) else {
        return (vec![0; CELLS], 0);
    };
    let (a, b) = (l.v[0].p, l.v[1].p);
    let q = step(mid(a, b), left_normal(a, b), 3);
    let c0 = sphere.cell_of(q);
    plate[c0] = index
        .last_crossing(net, &[c0], q, sphere.centre[c0])
        .unwrap_or(l.left);
    let mut queue = std::collections::VecDeque::from([c0]);
    while let Some(c) = queue.pop_front() {
        for &(n, _) in &sphere.links[c] {
            let n = n as usize;
            if plate[n] != NONE {
                continue;
            }
            plate[n] = index
                .last_crossing(net, &[c, n], sphere.centre[c], sphere.centre[n])
                .unwrap_or(plate[c]);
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
