//! What the plates carry (the rigid model), each thing written once in a
//! frame that turns with its plate and never rewritten: columns of
//! crust (the continents' pieces, and the floor of the start) on a
//! lattice, and the ribbons of new floor as small triangles, each dated.
//! What shows at a point is the newest thing of the point's plate there.

use super::*;

/// A frame: the turn that lays it on the planet, and its plate.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub(crate) rot: M3,
    pub(crate) back: M3,
    pub(crate) plate: u8,
}

/// A column of crust at a cell of its frame's lattice (the grid's, as it
/// lay when the frame was made).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Col {
    pub(crate) frame: u32,
    pub(crate) at: u32,
    pub(crate) rock: Rock,
    /// When it was laid in this frame, a step (newer shows over older).
    pub(crate) stamp: u32,
    /// The ocean floor's birth, millions of years on the history's clock
    /// (before 0: older than the history).
    pub(crate) formed: i64,
    /// Its name, for good.
    pub(crate) id: u32,
    /// The area it stands for, km².
    pub(crate) area: u32,
    pub(crate) alive: bool,
    /// Crust laid on it too thin yet to count (less than a tenth of a
    /// km over its area), km³: kept for the next.
    pub(crate) spare_km3: i64,
}

/// A triangle of new floor, made in one step where its plate grew past
/// its old edge. Its corners in its frame; `old` marks the corners on the
/// old edge (a step older than the new one).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tri {
    pub(crate) frame: u32,
    pub(crate) p: [V3; 3],
    pub(crate) old: [bool; 3],
    /// Its birth (its new edge's), and the ticks it took ([`TICKS_MY`] a My).
    pub(crate) born: u32,
    pub(crate) span: u32,
    pub(crate) alive: bool,
    /// Steps running it has been out of its plate.
    pub(crate) unseen: u8,
}

/// The things carried, and where each shows at this step.
#[derive(Default)]
pub(crate) struct Carried {
    pub(crate) frames: Vec<Frame>,
    pub(crate) cols: Vec<Col>,
    pub(crate) slot: Slots,
    pub(crate) tris: Vec<Tri>,
    /// Each tri's corners on the planet at this step.
    pub(crate) placed: Vec<[V3; 3]>,
    /// Each tri's centre on the planet and the square of the chord that
    /// reaches its farthest corner (a quick test before the exact one).
    pub(crate) cap: Vec<(V3, i64)>,
    /// For each cell, the tris near it.
    pub(crate) near: Vec<Vec<u32>>,
    /// For each plate, its frames.
    pub(crate) of_plate: Vec<Vec<u32>>,
    pub(crate) next_id: u32,
}

/// What shows at a point.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Shown {
    Col(usize),
    /// A tri, and the floor's age there, millions of years.
    Tri(usize, i64),
    Nothing,
}

/// The square of the chord between two points, at [`ONE`]².
fn chord2(a: V3, b: V3) -> i64 {
    let d = sub(a, b);
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

impl Carried {
    pub(crate) fn frame(&mut self, rot: M3, plate: u8) -> u32 {
        self.frames.push(Frame {
            rot,
            back: back_of(&rot),
            plate,
        });
        self.frames.len() as u32 - 1
    }

    pub(crate) fn add_col(&mut self, mut c: Col) {
        c.id = self.next_id;
        self.next_id += 1;
        let key = slot_key(c.frame, c.at);
        if let Some(&old) = self.slot.get(&key) {
            self.cols[old as usize].alive = false;
        }
        self.slot.insert(key, self.cols.len() as u32);
        self.cols.push(c);
    }

    pub(crate) fn kill_col(&mut self, i: usize) {
        let c = &mut self.cols[i];
        c.alive = false;
        let key = slot_key(c.frame, c.at);
        if self.slot.get(&key) == Some(&(i as u32)) {
            self.slot.remove(&key);
        }
    }

    /// Where things are at this step: the tris laid on the planet and
    /// indexed by cell, the frames by plate.
    pub(crate) fn place(&mut self, sphere: &Sphere, rings: &[Vec<u32>]) {
        self.of_plate = vec![Vec::new(); MAXP];
        for (k, f) in self.frames.iter().enumerate() {
            if f.plate != NONE {
                self.of_plate[f.plate as usize].push(k as u32);
            }
        }
        // Each tri placed, and the cells near it, on many threads; the
        // index filled in the tris' order.
        let (tris, frames) = (&self.tris, &self.frames);
        let parts = super::par::runs(tris.len(), |r| {
            let mut placed = Vec::with_capacity(r.len());
            let mut cap = Vec::with_capacity(r.len());
            let mut near: Vec<(u32, u32)> = Vec::new();
            for k in r {
                let t = &tris[k];
                let rot = &frames[t.frame as usize].rot;
                let w = t.p.map(|p| normalize(apply(rot, p)));
                placed.push(w);
                let g = normalize(add(add(w[0], w[1]), w[2]));
                let far = w.iter().map(|&p| chord2(g, p)).max().unwrap_or(0);
                cap.push((g, far + far / 50 + 4));
                if !t.alive {
                    continue;
                }
                let reach = w.iter().map(|&p| arc_km(g, p)).max().unwrap_or(0);
                let c = sphere.cell_of(g);
                if reach < 60 {
                    for &n in &rings[c] {
                        if within_km(sphere.centre[n as usize], g, reach + 70) {
                            near.push((n, k as u32));
                        }
                    }
                    continue;
                }
                // A wide tri: walk the cells around it.
                let mut seen = vec![c as u32];
                let mut met = std::collections::HashSet::from([c as u32]);
                let mut i = 0;
                while i < seen.len() {
                    let here = seen[i] as usize;
                    i += 1;
                    near.push((here as u32, k as u32));
                    for &(n, _) in &sphere.links[here] {
                        if !met.contains(&n) && within_km(sphere.centre[n as usize], g, reach + 70)
                        {
                            met.insert(n);
                            seen.push(n);
                        }
                    }
                }
            }
            (placed, cap, near)
        });
        self.near = vec![Vec::new(); CELLS];
        self.placed = Vec::with_capacity(self.tris.len());
        self.cap = Vec::with_capacity(self.tris.len());
        for (placed, cap, near) in parts {
            self.placed.extend(placed);
            self.cap.extend(cap);
            for (c, k) in near {
                self.near[c as usize].push(k);
            }
        }
    }

    /// Floor older than `after` ticks laid once on its frame's lattice, as
    /// columns: the lattice's cells its triangles cover (by their centre,
    /// or by a part of the cell at its edge, where nothing else of the
    /// frame lies). The triangles stay exact while they are young, where
    /// the lines are; the old floor far from them keeps its age at the
    /// lattice's grain, in the frame it was made in.
    pub(crate) fn fossilize(&mut self, sphere: &Sphere, tick: u32, after: u32) {
        let mut best: std::collections::HashMap<(u32, u32), (bool, u32, i64)> =
            std::collections::HashMap::default();
        let old: Vec<usize> = (0..self.tris.len())
            .filter(|&k| self.tris[k].alive && tick >= self.tris[k].born + after)
            .collect();
        // The cells each tri covers, on many threads; kept in the tris'
        // order.
        let tris = &self.tris;
        let covers = super::par::map(old.len(), |j| {
            let t = &tris[old[j]];
            let [a, b, c] = t.p;
            let g = normalize(add(add(a, b), c));
            let reach = t.p.iter().map(|&p| arc_km(g, p)).max().unwrap_or(0);
            let c0 = sphere.cell_of(g);
            let mut cells: Vec<u32> = vec![c0 as u32];
            let mut met = std::collections::HashSet::from([c0 as u32]);
            let mut i = 0;
            while i < cells.len() {
                let here = cells[i] as usize;
                i += 1;
                for &(n, _) in &sphere.links[here] {
                    if !met.contains(&n) && within_km(sphere.centre[n as usize], g, reach + 70) {
                        met.insert(n);
                        cells.push(n);
                    }
                }
            }
            let mut out: Vec<(u32, bool, i64)> = Vec::new();
            for n in cells {
                let x = sphere.centre[n as usize];
                let inside = in_triangle(a, b, c, x);
                let touch = inside
                    || sphere.links[n as usize]
                        .iter()
                        .any(|&(m, _)| in_triangle(a, b, c, mid(x, sphere.centre[m as usize])));
                if !touch {
                    continue;
                }
                let wt = weights(a, b, c, x).map(|v| v.clamp(0, 1000));
                let sum = wt.iter().sum::<i64>().max(1);
                let old: i64 =
                    (0..3).filter(|&i| t.old[i]).map(|i| wt[i]).sum::<i64>() * 1000 / sum;
                let formed = (i64::from(t.born) - old * i64::from(t.span) / 1000) / TICKS_MY;
                out.push((n, inside, formed));
            }
            out
        });
        for (&k, cover) in old.iter().zip(covers) {
            let t = &mut self.tris[k];
            t.alive = false;
            for (n, inside, formed) in cover {
                let e = best.entry((t.frame, n)).or_insert((inside, t.born, formed));
                if (inside, t.born) > (e.0, e.1) {
                    *e = (inside, t.born, formed);
                }
            }
        }
        self.tris.retain(|t| t.alive);
        let mut keys: Vec<_> = best.into_iter().collect();
        keys.sort_unstable_by_key(|(k, _)| *k);
        for ((frame, at), (inside, born, formed)) in keys {
            if let Some(&i) = self.slot.get(&slot_key(frame, at)) {
                let there = &self.cols[i as usize];
                if there.alive && (!inside || there.stamp > born || there.rock.class != OCEAN) {
                    continue;
                }
            }
            let mut rock = Rock::plain(OCEAN, OCEAN_THICK);
            rock.home = at;
            self.add_col(Col {
                frame,
                at,
                rock,
                stamp: born,
                formed,
                id: 0,
                area: sphere.area_km2[at as usize],
                alive: true,
                spare_km3: 0,
            });
        }
    }

    /// What plate `p` shows at `x`, at step `t` (each step `step_my`).
    pub(crate) fn at(&self, sphere: &Sphere, p: u8, x: V3, t: u32) -> Shown {
        let mut best: Option<(u32, Shown)> = None;
        let c = sphere.cell_of(x);
        for &k in &self.near[c] {
            let tri = &self.tris[k as usize];
            if !tri.alive || self.frames[tri.frame as usize].plate != p {
                continue;
            }
            if best.is_some_and(|(b, _)| b >= tri.born) {
                continue;
            }
            let (g, r2) = self.cap[k as usize];
            if chord2(g, x) > r2 {
                continue;
            }
            let w = &self.placed[k as usize];
            if !in_triangle(w[0], w[1], w[2], x) {
                continue;
            }
            let wt = weights(w[0], w[1], w[2], x);
            let old: i64 = (0..3).filter(|&i| tri.old[i]).map(|i| wt[i]).sum();
            let age = (i64::from(t - tri.born) + old * i64::from(tri.span) / 1000) / TICKS_MY;
            best = Some((tri.born, Shown::Tri(k as usize, age)));
        }
        for &f in &self.of_plate[p as usize] {
            let y = apply(&self.frames[f as usize].back, x);
            let at = sphere.cell_of(y) as u32;
            if let Some(&i) = self.slot.get(&slot_key(f, at)) {
                let col = &self.cols[i as usize];
                if col.alive && best.is_none_or(|(b, _)| col.stamp >= b) {
                    best = Some((col.stamp, Shown::Col(i as usize)));
                }
            }
        }
        best.map_or(Shown::Nothing, |(_, s)| s)
    }
}
