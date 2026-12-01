//! A probe for the work on the model (`RIGID_CAUSE`, 1 December 2026):
//! what multiplies the plates' pieces and what makes the fast ground.
//! It reads and counts; it changes nothing.

use super::*;
use std::sync::Mutex;

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RIGID_CAUSE").is_some())
}

/// The phases of a tick (and of five million years) whose changes are
/// counted.
pub(crate) const PHASES: [&str; 4] = ["before", "motion+mend", "after", "rift"];

#[derive(Default)]
pub(crate) struct Tally {
    pub(crate) tick_ka: Vec<i64>,
    /// Regions (faces, an island and its surround one) gained and lost
    /// in each phase, and lines.
    pub(crate) born: [i64; 4],
    pub(crate) lost: [i64; 4],
    pub(crate) lines_born: [i64; 4],
    pub(crate) lines_lost: [i64; 4],
    /// Crossings left by the events before the motion (not mended until
    /// the motion's), and found by the motion's mend.
    pub(crate) cross_before: u32,
    pub(crate) cross_mend: u32,
    pub(crate) mends: u32,
    /// Crossings by the kinds of the two lines, ordered.
    pub(crate) cross_kind: [[u32; 4]; 4],
    /// Crossings by how far from the nearer node, km: <10, <50, <200, more.
    pub(crate) cross_near: [u32; 4],
    /// Crossings whose lines share no plate (not neighbours).
    pub(crate) cross_strangers: u32,
    /// Crossings with a line laid anew (squared, taut) this tick.
    pub(crate) cross_reshaped: u32,
    /// Faces whose sides' claims disagreed, and how they were given:
    /// to the ground under them, as a gap shared by two, as a gap whole.
    pub(crate) contested: u32,
    pub(crate) by_ground: u32,
    pub(crate) gap_shared: u32,
    pub(crate) gap_whole: u32,
    /// Contested faces given to a plate none of their sides claimed.
    pub(crate) to_stranger: u32,
    /// Regions per plate after each mend beyond one: the surplus.
    pub(crate) surplus_after_mend: Vec<i64>,
    /// The lines laid anew this tick (their names).
    pub(crate) reshaped: Vec<u32>,
    /// Ridges and fronts that turned into each other.
    pub(crate) flips: u32,
    pub(crate) squared: u32,
    /// The fastest ground each tick: speed mm/yr, and a description.
    pub(crate) fast: Vec<(i64, String)>,
    /// Sharp bends made in each part of the motion: by the lines' own
    /// rules and the junctions (before thinning), by the mend.
    pub(crate) bends_moved: i64,
    pub(crate) bends_mend: i64,
    pub(crate) bends_events: i64,
    /// Crossings of a line with itself, and of two trenches.
    pub(crate) cross_self: u32,
    /// Trench points moved across their line, this tick, further than
    /// the shorter of their two segments (a fold can start there), and
    /// all trench points moved.
    pub(crate) far_moves: u32,
    pub(crate) moves: u32,
    /// Nodes moved further than a tick's reach, and the fastest node's
    /// speed, ‰ of the fastest ground's.
    /// Contested faces given to a plate that does not even border them
    /// (a new piece of it, cut off), and their cells.
    pub(crate) island_given: u32,
    pub(crate) island_cells: Vec<i64>,
    pub(crate) fast_nodes: u32,
    pub(crate) node_ratio: i64,
}

pub(crate) static T: Mutex<Option<Tally>> = Mutex::new(None);

pub(crate) fn with(f: impl FnOnce(&mut Tally)) {
    if !on() {
        return;
    }
    let mut g = T.lock().expect("probe");
    f(g.get_or_insert_with(Tally::default));
}

/// The regions the network cuts the sphere in: E − V + 2 for a planar
/// map, each island of lines one with the face around it.
pub(crate) fn regions(net: &Net) -> i64 {
    let mut nodes = std::collections::BTreeSet::new();
    for l in &net.lines {
        nodes.insert(l.a);
        nodes.insert(l.b);
    }
    net.lines.len() as i64 - nodes.len() as i64 + 2
}

/// The forces of the last solve, per plate: the drag (area and slabs),
/// and the torques by kind: slab pull, the wedge's suction, ridge push,
/// the mantle's heat.
pub(crate) struct Forces {
    pub(crate) drag: Vec<[[i128; 3]; 3]>,
    pub(crate) tq: Vec<[[i128; 3]; 4]>,
    pub(crate) couples: Vec<[i128; 3]>,
    pub(crate) capped: Vec<u32>,
    pub(crate) last: Vec<i64>,
}

pub(crate) static F: Mutex<Option<Forces>> = Mutex::new(None);

/// Record a phase's change.
pub(crate) fn phase(i: usize, before: (i64, usize), net: &Net) {
    with(|t| {
        let r = regions(net) - before.0;
        let l = net.lines.len() as i64 - before.1 as i64;
        if r > 0 {
            t.born[i] += r;
        } else {
            t.lost[i] -= r;
        }
        if l > 0 {
            t.lines_born[i] += l;
        } else {
            t.lines_lost[i] -= l;
        }
    });
}

pub(crate) fn mark(net: &Net) -> (i64, usize) {
    (regions(net), net.lines.len())
}

/// The crossings the mend found.
pub(crate) fn crossings(net: &Net, all: &[Cross]) {
    with(|t| {
        t.cross_mend += all.len() as u32;
        if !all.is_empty() {
            t.mends += 1;
        }
        for c in all {
            let (l1, l2) = (&net.lines[c.k], &net.lines[c.k2]);
            let (a, b) = (l1.kind as usize, l2.kind as usize);
            t.cross_kind[a.min(b)][a.max(b)] += 1;
            let ends = [
                net.nodes[l1.a as usize].p,
                net.nodes[l1.b as usize].p,
                net.nodes[l2.a as usize].p,
                net.nodes[l2.b as usize].p,
            ];
            let d = ends.iter().map(|&e| arc_km(e, c.x)).min().unwrap_or(0);
            t.cross_near[usize::from(d >= 10) + usize::from(d >= 50) + usize::from(d >= 200)] += 1;
            if !(l1.has(l2.left) || l1.has(l2.right)) {
                t.cross_strangers += 1;
            }
            if c.k == c.k2 {
                t.cross_self += 1;
            }
            if t.reshaped.contains(&l1.name) || t.reshaped.contains(&l2.name) {
                t.cross_reshaped += 1;
            }
        }
    });
}

/// The fastest ground at a tick's start, and why: its plate, the
/// plate's area and grid pieces, whether at a cell or on a line, its
/// turn about its own middle, and what each force alone would give
/// there.
pub(crate) fn fastest(w: &Rigid) {
    if !on() {
        return;
    }
    let mut best = (0_i64, NONE, [0; 3], false);
    for c in 0..CELLS {
        let p = w.plate[c];
        if p == NONE || !w.plates[p as usize].alive {
            continue;
        }
        let s = norm(velocity(w.plates[p as usize].omega, w.sphere.centre[c]));
        if s > best.0 {
            best = (s, p, w.sphere.centre[c], false);
        }
    }
    for l in &w.net.lines {
        for v in &l.v {
            for p in [l.left, l.right] {
                if p == NONE || !w.plates[p as usize].alive {
                    continue;
                }
                let s = norm(velocity(w.plates[p as usize].omega, v.p));
                if s > best.0 {
                    best = (s, p, v.p, true);
                }
            }
        }
    }
    let (speed, p, x, on_line) = best;
    if p == NONE {
        return;
    }
    let pu = p as usize;
    let omega = w.plates[pu].omega;
    // The plate's middle on the grid, its cells and pieces.
    let mut sum = [0_i64; 3];
    let mut cells = 0;
    for c in (0..CELLS).filter(|&c| w.plate[c] == p) {
        sum = add(sum, scale(w.sphere.centre[c], 1000));
        cells += 1;
    }
    let mid_x = normalize(sum);
    let at_mid = norm(velocity(omega, mid_x)) / 1000;
    let spin = if cells > 0 {
        dot(omega, mid_x) / 1000
    } else {
        0
    };
    let pieces = pieces_of(w, p);
    let mut lines_km = [0_i64; 4];
    for l in w.net.lines.iter().filter(|l| l.has(p)) {
        lines_km[l.kind as usize] += l.km();
    }
    let alone = F.lock().expect("probe").as_ref().map(|f| {
        let mut out = [0_i64; 8];
        let mut sum_t = [0_i128; 3];
        for k in 0..4 {
            let o = solve3(f.drag[pu], f.tq[pu][k]).unwrap_or([0; 3]);
            out[k] = norm(velocity(o, x)) / 1000;
            for j in 0..3 {
                sum_t[j] += f.tq[pu][k][j];
            }
        }
        // What the couples (fronts, collisions) gave: the rest.
        let d = f.drag[pu];
        let om = omega.map(i128::from);
        let mut rest = [0_i128; 3];
        for i in 0..3 {
            let m: i128 = (0..3).map(|j| d[i][j] * om[j]).sum::<i128>();
            rest[i] = m - sum_t[i];
        }
        let o = solve3(d, rest).unwrap_or([0; 3]);
        out[4] = norm(velocity(o, x)) / 1000;
        let o = solve3(d, f.couples[pu]).unwrap_or([0; 3]);
        out[5] = norm(velocity(o, x)) / 1000;
        out[6] = i64::from(f.capped[pu]);
        out[7] = f.last[pu] / 1000;
        out
    });
    let desc = format!(
        "plate {p} km2 {} cells {cells} pieces {pieces:?} {} omega {} at-middle {at_mid} spin {spin} lines-km(R,T,F,C) {lines_km:?} alone(pull,suction,ridge,heat,rest,couples,capped,last-round-moved) {alone:?}",
        w.plates[pu].km2,
        if on_line { "line" } else { "cell" },
        norm(omega) / 1000
    );
    with(|t| t.fast.push((speed / 1000, desc)));
}

/// The plate's pieces on the grid, by size.
pub(crate) fn pieces_of(w: &Rigid, p: u8) -> Vec<usize> {
    let mut seen = vec![false; CELLS];
    let mut out = Vec::new();
    for c0 in (0..CELLS).filter(|&c| w.plate[c] == p) {
        if seen[c0] {
            continue;
        }
        seen[c0] = true;
        let mut todo = vec![c0];
        let mut n = 0;
        while let Some(c) = todo.pop() {
            n += 1;
            for &(m, _) in &w.sphere.links[c] {
                let m = m as usize;
                if !seen[m] && w.plate[m] == p {
                    seen[m] = true;
                    todo.push(m);
                }
            }
        }
        out.push(n);
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

/// Print and reset the tally of five million years.
pub(crate) fn report(w: &Rigid) {
    if !on() {
        return;
    }
    let Some(t) = T.lock().expect("probe").take() else {
        return;
    };
    let my = i64::from(w.tick) / TICKS_MY;
    let n = t.tick_ka.len().max(1) as i64;
    let mean = t.tick_ka.iter().sum::<i64>() / n;
    let min = t.tick_ka.iter().min().copied().unwrap_or(0);
    let plates = w.plates.iter().filter(|p| p.alive).count();
    let mut pieces = 0;
    let mut per_plate: Vec<(u8, usize)> = Vec::new();
    for p in 0..MAXP {
        if w.plates[p].alive {
            let k = pieces_of(w, p as u8).len();
            pieces += k;
            if k > 1 {
                per_plate.push((p as u8, k));
            }
        }
    }
    eprintln!(
        "CAUSE my {my} ticks {} tick-ka mean {mean} min {min} lines {} regions {} plates {plates} grid-pieces {pieces} multi {per_plate:?}",
        t.tick_ka.len(),
        w.net.lines.len(),
        regions(&w.net),
    );
    eprintln!(
        "CAUSE my {my} phases {PHASES:?} regions born {:?} lost {:?} lines born {:?} lost {:?}",
        t.born, t.lost, t.lines_born, t.lines_lost
    );
    eprintln!(
        "CAUSE my {my} crossings before-motion {} at-mend {} in {} mends; per tick {:.2}; kinds(R,T,F,C) {:?} near-node(<10,<50,<200,more km) {:?} strangers {} reshaped {}",
        t.cross_before,
        t.cross_mend,
        t.mends,
        f64::from(t.cross_mend) / f64::from(u32::try_from(n).unwrap_or(1)),
        t.cross_kind,
        t.cross_near,
        t.cross_strangers,
        t.cross_reshaped
    );
    let surplus =
        t.surplus_after_mend.iter().sum::<i64>() / (t.surplus_after_mend.len().max(1) as i64);
    eprintln!(
        "CAUSE my {my} contested {} ground {} gap-shared {} gap-whole {} to-stranger {} surplus-after-mend(mean) {surplus} flips {} squared {}",
        t.contested, t.by_ground, t.gap_shared, t.gap_whole, t.to_stranger, t.flips, t.squared
    );
    eprintln!(
        "CAUSE my {my} sharp bends made: by the motion {} by the mend {} by the events {} now(kind)[near node, away][>60,>120] {:?} self-crossings {} trench points moved across further than a segment {} of {} nodes past reach {} fastest node ‰ of ground {}",
        t.bends_moved,
        t.bends_mend,
        t.bends_events,
        bends(&w.net),
        t.cross_self,
        t.far_moves,
        t.moves,
        t.fast_nodes,
        t.node_ratio
    );
    let mut ic = t.island_cells.clone();
    ic.sort_unstable();
    eprintln!(
        "CAUSE my {my} faces given to a plate not around them {} cells (sorted) {:?}",
        t.island_given, ic
    );
    let mut fast = t.fast;
    fast.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (s, d) in fast.iter().take(3) {
        eprintln!("CAUSE my {my} fast {s} mm/yr {d}");
    }
}

/// A plate that came apart this tick (grid pieces of 20 cells and more):
/// what took the cells between its pieces, and the lines it shares with
/// that plate.
pub(crate) fn splits(w: &Rigid, before: &[u8]) {
    if !on() {
        return;
    }
    let big = |labels: &[u8], p: u8| -> Vec<usize> {
        let mut seen = vec![false; CELLS];
        let mut out = Vec::new();
        for c0 in (0..CELLS).filter(|&c| labels[c] == p) {
            if seen[c0] {
                continue;
            }
            seen[c0] = true;
            let mut todo = vec![c0];
            let mut n = 0;
            while let Some(c) = todo.pop() {
                n += 1;
                for &(m, _) in &w.sphere.links[c] {
                    let m = m as usize;
                    if !seen[m] && labels[m] == p {
                        seen[m] = true;
                        todo.push(m);
                    }
                }
            }
            if n >= 20 {
                out.push(n);
            }
        }
        out.sort_unstable_by(|a, b| b.cmp(a));
        out
    };
    for p in (0..MAXP).filter(|&p| w.plates[p].alive) {
        let p = p as u8;
        let (now, was) = (big(&w.plate, p), big(before, p));
        if now.len() <= was.len() {
            continue;
        }
        let mut lost = [0_u32; MAXP + 1];
        for c in 0..CELLS {
            if before[c] == p && w.plate[c] != p {
                lost[usize::from(w.plate[c]).min(MAXP)] += 1;
            }
        }
        let to: Vec<(usize, u32)> = (0..=MAXP)
            .filter(|&q| lost[q] > 0)
            .map(|q| (q, lost[q]))
            .collect();
        let kinds: Vec<(usize, &str, i64)> = w
            .net
            .lines
            .iter()
            .filter(|l| l.has(p) && to.iter().any(|&(q, _)| q < MAXP && l.has(q as u8)))
            .map(|l| {
                let other = if l.left == p { l.right } else { l.left };
                let k = match l.kind {
                    LineKind::Ridge => "R",
                    LineKind::Trench if l.sinking() == p => "T-sinks",
                    LineKind::Trench => "T-rides",
                    LineKind::Front => "F",
                    LineKind::Collision => "C",
                };
                (other as usize, k, l.km())
            })
            .collect();
        eprintln!(
            "SPLIT my {} tick {} plate {p} was {was:?} now {now:?} lost-to {to:?} lines {kinds:?}",
            i64::from(w.tick) / TICKS_MY,
            w.tick
        );
    }
}

/// The sharp bends of the lines (turning more than 60°, and more than
/// 120°), by kind, near a node (within 100 km) or away: where the lines
/// fold.
pub(crate) fn bends(net: &Net) -> [[[u32; 2]; 2]; 4] {
    let mut out = [[[0_u32; 2]; 2]; 4];
    for l in &net.lines {
        let m = l.v.len();
        if m < 3 {
            continue;
        }
        let mut from_a = vec![0_i64; m];
        for i in 1..m {
            from_a[i] = from_a[i - 1] + arc_km(l.v[i - 1].p, l.v[i].p);
        }
        let total = from_a[m - 1];
        for i in 1..m - 1 {
            let (u, v) = (sub(l.v[i].p, l.v[i - 1].p), sub(l.v[i + 1].p, l.v[i].p));
            if u == [0; 3] || v == [0; 3] {
                continue;
            }
            let c = dot(normalize(u), normalize(v));
            let near = usize::from(from_a[i].min(total - from_a[i]) >= 100);
            if c < ONE / 2 {
                out[l.kind as usize][near][0] += 1;
            }
            if c < -ONE / 2 {
                out[l.kind as usize][near][1] += 1;
            }
        }
    }
    out
}

/// The sharp bends, all kinds together.
pub(crate) fn sharp(net: &Net) -> i64 {
    if !on() {
        return 0;
    }
    bends(net)
        .iter()
        .flat_map(|k| k.iter().map(|n| i64::from(n[0])))
        .sum()
}

/// Every line, its kind, plates and points (tenths of a degree), written
/// at each tick into `RIGID_DUMP` (a folder) while the clock is within
/// `RIGID_DUMP_MY` (from,to): the lines' motion seen tick by tick.
pub(crate) fn dump(w: &Rigid) {
    let Some(dir) = std::env::var_os("RIGID_DUMP") else {
        return;
    };
    let span: Vec<i64> = std::env::var("RIGID_DUMP_MY")
        .ok()
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_default();
    let my = i64::from(w.tick) / TICKS_MY;
    if span.len() == 2 && (my < span[0] || my > span[1]) {
        return;
    }
    let mut out = String::new();
    for l in &w.net.lines {
        use std::fmt::Write as _;
        let _ = write!(
            out,
            "{} {} {} {} {}",
            l.kind as u8,
            l.left,
            l.right,
            u8::from(l.sinks_left),
            l.name
        );
        for v in &l.v {
            let _ = write!(out, " {},{}", crate::latitude(v.p), crate::longitude(v.p));
        }
        out.push('\n');
    }
    let path = std::path::Path::new(&dir).join(format!("tick-{:07}.txt", w.tick));
    std::fs::write(path, out).expect("dump");
}
