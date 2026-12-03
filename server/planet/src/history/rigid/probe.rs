//! A probe for the work on the model (`RIGID_CAUSE`, 1 December 2026):
//! what multiplies the plates' pieces and what makes the fast ground.
//! It reads and counts; it changes nothing.

use super::*;
use std::sync::Mutex;

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        START.get_or_init(std::time::Instant::now);
        std::env::var_os("RIGID_CAUSE").is_some()
    })
}

/// The real time spent in each part of a step, ns (`RIGID_CLOCK`
/// prints it every five million years): it reads the clock and changes
/// nothing.
pub(crate) const CLOCK_PARTS: [&str; 21] = [
    "solve", "before", "move", "feed", "ribbon", "thin", "mend", "after", "place", "shown", "cool",
    "rift", "fossil", "other", "relabel", "moved", "flow", "relabel2", "backarc", "probe",
    "arc-open",
];
pub(crate) static CLOCK: Mutex<[u64; 21]> = Mutex::new([0; 21]);

/// Adds the time since `*t` to part `i`, and restarts `*t`.
pub(crate) fn clock(i: usize, t: &mut std::time::Instant) {
    let now = std::time::Instant::now();
    let ns = u64::try_from((now - *t).as_nanos()).unwrap_or(u64::MAX);
    if let Ok(mut c) = CLOCK.lock() {
        c[i] += ns;
    }
    *t = now;
}

/// Prints the clock's parts, s, and empties it.
#[allow(clippy::cast_precision_loss, reason = "seconds to print")]
pub(crate) fn clock_report(my: i64) {
    if std::env::var_os("RIGID_CLOCK").is_none() {
        return;
    }
    let Ok(mut c) = CLOCK.lock() else {
        return;
    };
    let parts: Vec<String> = CLOCK_PARTS
        .iter()
        .zip(c.iter())
        .map(|(n, ns)| format!("{n} {:.2}", *ns as f64 / 1e9))
        .collect();
    let total: u64 = c.iter().sum();
    eprintln!(
        "CLOCK my {my} total {:.2} {}",
        total as f64 / 1e9,
        parts.join(" ")
    );
    *c = [0; 21];
}

/// When the probe was first asked: real seconds are counted from there.
static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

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
    /// Back-arcs: each trench's pull across its arc, ‰ of what the arc
    /// holds (negative: pushed), and cuts that crossed another line.
    pub(crate) arc_strain: Vec<i32>,
    pub(crate) arc_blocked: u32,
    /// Back-arcs: the length of trench behind which each cut opened, km.
    pub(crate) arc_runs: Vec<i64>,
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
    /// The trenches' turning (degrees summed over their inner points)
    /// and their points turning more than 30°, changed by each part of a
    /// tick: events before the motion, the motion, thinning, the mend,
    /// events after, rifts.
    pub(crate) rough_phase: [f64; 6],
    pub(crate) sharp_phase: [i64; 6],
    /// The same, made by the trenches' own motion away from their ends:
    /// as moved, and as moved with the line's mean speed across.
    pub(crate) move_rough: [f64; 2],
    pub(crate) move_sharp: [i64; 2],
    /// The spread of a trench's speed across beyond its riding plate's,
    /// mm a year (largest gap from the line's mean), per line and tick.
    pub(crate) across_spread: Vec<i64>,
    /// Arcs' crust asked and laid, km³.
    pub(crate) arc_asked: i64,
    pub(crate) arc_given: i64,
    /// Faces whose ground two plates shared, each keeping its part.
    pub(crate) split_faces: u32,
    /// Trenches born of fronts: their corners over 30° and their turning
    /// summed (degrees), as the front lay and as laid taut.
    pub(crate) born_corners: [u32; 2],
    pub(crate) born_turn: [f64; 2],
    pub(crate) born_km: i64,
    /// Continental crust's volume changed by each part of the steps,
    /// km³: before the motion, the motion, after it (piles, scraping,
    /// flow, welds), the rifts, the floor fossilised; and the flow alone.
    pub(crate) land_phase: [i64; 6],
    /// Joint solves, and those that stopped before they settled.
    pub(crate) solves: u32,
    pub(crate) unsettled: u32,
}

/// A polyline's turning at its inner points, degrees.
#[allow(
    clippy::cast_precision_loss,
    reason = "a probe's reading of angles, outside the model"
)]
pub(crate) fn turns(p: &[V3]) -> Vec<f64> {
    (1..p.len().saturating_sub(1))
        .map(|i| {
            let (u, v) = (sub(p[i], p[i - 1]), sub(p[i + 1], p[i]));
            let (u, v) = (u.map(|x| x as f64), v.map(|x| x as f64));
            let (nu, nv) = (
                (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt(),
                (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(),
            );
            if nu == 0.0 || nv == 0.0 {
                return 0.0;
            }
            let c = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) / (nu * nv);
            c.clamp(-1.0, 1.0).acos().to_degrees()
        })
        .collect()
}

/// All trenches' turning, degrees summed, and their points turning more
/// than 30°.
pub(crate) fn rough(net: &Net) -> (f64, u32) {
    if !on() {
        return (0.0, 0);
    }
    let mut out = (0.0, 0);
    for l in net.lines.iter().filter(|l| l.kind == LineKind::Trench) {
        let p: Vec<V3> = l.v.iter().map(|v| v.p).collect();
        for a in turns(&p) {
            out.0 += a;
            out.1 += u32::from(a > 30.0);
        }
    }
    out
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
    /// The part of the drag that is the mantle's brake on the hinges a
    /// plate rides (its slabs' toroidal flow).
    pub(crate) tor: Vec<[[i128; 3]; 3]>,
    /// What the couples give each plate, by kind: slab links, faults,
    /// fronts, collisions, megathrusts.
    pub(crate) by_couple: Vec<[[i128; 3]; 5]>,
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
        "CAUSE my {my} contested {} ground {} gap-shared {} gap-whole {} to-stranger {} split {} surplus-after-mend(mean) {surplus} flips {} squared {}",
        t.contested,
        t.by_ground,
        t.gap_shared,
        t.gap_whole,
        t.to_stranger,
        t.split_faces,
        t.flips,
        t.squared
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
    trench_shape(w, &t);
    spin(w);
    eprintln!(
        "SOLVE my {} solves {} unsettled {}",
        i64::from(w.tick) / TICKS_MY,
        t.solves,
        t.unsettled
    );
    land(w, &t);
    ARCS_KM3.fetch_add(t.arc_given, std::sync::atomic::Ordering::Relaxed);
    earth(w, plates, pieces, &t);
    super::bench::report(w);
    eprintln!(
        "TIME my {my} {}",
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_secs()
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

/// The trenches' shape now (turning at inner points, by angle, near an
/// end or away, segments' lengths), and what each part of the ticks did
/// to it.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a probe's reading of angles, outside the model"
)]
fn trench_shape(w: &Rigid, t: &Tally) {
    let my = i64::from(w.tick) / TICKS_MY;
    // Bins: <5, <15, <30, <60, <120, more; near (within 100 km of an end)
    // and away.
    let edges = [5.0, 15.0, 30.0, 60.0, 120.0];
    let mut hist = [[0_u32; 6]; 2];
    let (mut km, mut pts, mut zig, mut big) = (0_i64, 0_u32, 0_u32, 0_u32);
    let mut seg = [0_u32; 4];
    for l in w.net.lines.iter().filter(|l| l.kind == LineKind::Trench) {
        let p: Vec<V3> = l.v.iter().map(|v| v.p).collect();
        let m = p.len();
        km += l.km();
        let mut from_a = vec![0_i64; m];
        for i in 1..m {
            let s = arc_km(p[i - 1], p[i]);
            from_a[i] = from_a[i - 1] + s;
            seg[usize::from(s >= 10) + usize::from(s >= 30) + usize::from(s >= 60)] += 1;
        }
        let total = from_a[m - 1];
        let tu = turns(&p);
        // Signed turning, to find zigzags: two neighbours turning more
        // than 15° each, the opposite ways.
        let signed: Vec<i64> = (1..m.saturating_sub(1))
            .map(|i| {
                let d = det(p[i - 1], p[i], p[i + 1]);
                i64::from(d > 0) - i64::from(d < 0)
            })
            .collect();
        for (k, a) in tu.iter().enumerate() {
            let i = k + 1;
            pts += 1;
            let near = usize::from(from_a[i].min(total - from_a[i]) >= 100);
            let b = edges.iter().filter(|&&e| *a >= e).count();
            hist[near][b] += 1;
            if *a > 30.0 {
                big += 1;
            }
            if k > 0 && *a > 15.0 && tu[k - 1] > 15.0 && signed[k] * signed[k - 1] < 0 {
                zig += 1;
            }
        }
    }
    // The turning where two lines meet at a node of their own (a change
    // of kind along one edge), trenches and collisions only, and the
    // sharp inner points by their distance to their line's ends.
    let star = w.net.star();
    let mut at_nodes = [0_u32; 6];
    let mut node_kinds = [[0_u32; 4]; 4];
    for at in &star {
        if at.len() != 2 {
            continue;
        }
        let dir = |&(k, first): &(usize, bool)| {
            let l = &w.net.lines[k];
            let m = l.v.len();
            let (a, b) = if first {
                (l.v[0].p, l.v[1].p)
            } else {
                (l.v[m - 1].p, l.v[m - 2].p)
            };
            (a, b, l.kind as usize)
        };
        let ((x, b1, k1), (_, b2, k2)) = (dir(&at[0]), dir(&at[1]));
        if ![k1, k2]
            .iter()
            .any(|&k| k == LineKind::Trench as usize || k == LineKind::Collision as usize)
        {
            continue;
        }
        // The path b1 → x → b2 turns by this much.
        let a = turns(&[b1, x, b2])[0];
        let b = edges.iter().filter(|&&e| a >= e).count();
        at_nodes[b] += 1;
        if a >= 30.0 {
            node_kinds[k1.min(k2)][k1.max(k2)] += 1;
        }
    }
    let mut sharp_from_end = [0_u32; 5];
    for l in w.net.lines.iter().filter(|l| l.kind == LineKind::Trench) {
        let p: Vec<V3> = l.v.iter().map(|v| v.p).collect();
        let m = p.len();
        let mut from_a = vec![0_i64; m];
        for i in 1..m {
            from_a[i] = from_a[i - 1] + arc_km(p[i - 1], p[i]);
        }
        let total = from_a[m - 1];
        for (k, a) in turns(&p).iter().enumerate() {
            if *a < 30.0 {
                continue;
            }
            let e = from_a[k + 1].min(total - from_a[k + 1]);
            sharp_from_end[usize::from(e >= 100)
                + usize::from(e >= 150)
                + usize::from(e >= 300)
                + usize::from(e >= 600)] += 1;
        }
    }
    eprintln!(
        "SHAPE my {my} two-line nodes with a trench or collision: turning(<5,<15,<30,<60,<120,more) {at_nodes:?} kinds>30(R,T,F,C) {node_kinds:?}; trench points >30 by km from an end (<100,<150,<300,<600,more) {sharp_from_end:?}"
    );
    eprintln!(
        "SHAPE my {my} trenches born of fronts: corners>30 front {} taut {}; turning-deg front {} taut {}",
        t.born_corners[0],
        t.born_corners[1],
        t.born_turn[0].round() as i64,
        t.born_turn[1].round() as i64
    );
    let sp = &t.across_spread;
    let mut sp2 = sp.clone();
    sp2.sort_unstable();
    let q = |f: usize| sp2.get(sp2.len() * f / 100).copied().unwrap_or(0);
    eprintln!(
        "SHAPE my {my} trench km {km} inner points {pts} turning(<5,<15,<30,<60,<120,more) near-end {:?} away {:?} >30 {big} zigzags {zig} segments(<10,<30,<60,more km) {seg:?}",
        hist[0], hist[1]
    );
    eprintln!(
        "SHAPE my {my} made by phase(before,motion,thin,mend,after,rift) turning-deg {:?} points>30 {:?}",
        t.rough_phase.map(|x| x.round() as i64),
        t.sharp_phase
    );
    eprintln!(
        "SHAPE my {my} trench motion away from ends: as moved turning-deg {} points>30 {}; with the line's mean speed across {} / {}; spread across (mm/yr) p50 {} p90 {} max {}",
        t.move_rough[0].round() as i64,
        t.move_sharp[0],
        t.move_rough[1].round() as i64,
        t.move_sharp[1],
        q(50),
        q(90),
        sp2.last().copied().unwrap_or(0)
    );
}

/// How the plates spin about their own middles: the rate of the turn
/// about the middle times the plate's radius (√(area/π)), against the
/// speed of the middle itself.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a probe's reading of speeds, outside the model"
)]
fn spin(w: &Rigid) {
    let my = i64::from(w.tick) / TICKS_MY;
    let mut rows: Vec<(i64, u8, usize, i64, i64)> = Vec::new();
    for p in 0..MAXP {
        if !w.plates[p].alive {
            continue;
        }
        let mut sum = [0_i64; 3];
        let mut cells = 0;
        let mut top = 0;
        for c in (0..CELLS).filter(|&c| usize::from(w.plate[c]) == p) {
            sum = add(sum, scale(w.sphere.centre[c], 1000));
            cells += 1;
            top = top.max(norm(velocity(w.plates[p].omega, w.sphere.centre[c])) / 1000);
        }
        if cells == 0 {
            continue;
        }
        let mid = normalize(sum);
        let om = w.plates[p].omega;
        let r_km = ((w.plates[p].km2 as f64) / std::f64::consts::PI).sqrt();
        let spin = (dot(om, mid) as f64 * r_km / RADIUS_KM as f64 / 1000.0).abs();
        let mid_v = norm(velocity(om, mid)) / 1000;
        rows.push((spin as i64, p as u8, cells, mid_v, top));
    }
    let small: Vec<&(i64, u8, usize, i64, i64)> = rows.iter().filter(|r| r.2 < 200).collect();
    let mut s: Vec<i64> = small.iter().map(|r| r.0).collect();
    s.sort_unstable();
    let mut a: Vec<i64> = rows.iter().map(|r| r.0).collect();
    a.sort_unstable();
    let med = |v: &[i64]| v.get(v.len() / 2).copied().unwrap_or(0);
    rows.sort_by_key(|r| std::cmp::Reverse(r.0));
    eprintln!(
        "SPIN my {my} plates {} spin-at-edge mm/yr median {} max {}; small (<200 cells) {} median {} max {}; top (spin, plate, cells, middle, fastest ground) {:?}",
        a.len(),
        med(&a),
        a.last().copied().unwrap_or(0),
        s.len(),
        med(&s),
        s.last().copied().unwrap_or(0),
        &rows[..rows.len().min(5)]
    );
}

/// Continental crust: on the grid, and in the plates' columns, and what
/// the arcs asked and laid.
fn land(w: &Rigid, t: &Tally) {
    let my = i64::from(w.tick) / TICKS_MY;
    let cells = (0..CELLS).filter(|&c| w.class[c] != OCEAN).count();
    let mut thick = [0_u32; 6];
    let mut cont = 0;
    // Continental columns by thickness (<35, <60, <100, <200, more km),
    // and how many of their neighbours (same frame) are continental.
    let mut deep = [0_u32; 5];
    let mut alone = 0;
    let mut volume = 0_i64;
    for col in w.carried.cols.iter().filter(|c| c.alive) {
        let k = usize::from(col.rock.thick / 50).min(5);
        thick[k] += 1;
        if col.rock.class != OCEAN {
            cont += 1;
            volume += i64::from(col.area) * i64::from(col.rock.thick) / 10;
            let th = col.rock.thick;
            deep[usize::from(th >= 350)
                + usize::from(th >= 600)
                + usize::from(th >= 1000)
                + usize::from(th >= 2000)] += 1;
            let mates = w.sphere.links[col.at as usize]
                .iter()
                .filter(|&&(n, _)| {
                    w.carried
                        .slot
                        .get(&slot_key(col.frame, n))
                        .is_some_and(|&j| {
                            let o = &w.carried.cols[j as usize];
                            o.alive && o.rock.class != OCEAN
                        })
                })
                .count();
            alone += u32::from(mates == 0);
        }
    }
    eprintln!(
        "LAND my {my} continental columns by thickness (<35,<60,<100,<200,more km) {deep:?}, with no continental neighbour {alone}, volume {volume} km3"
    );
    eprintln!(
        "LAND my {my} volume made by phase(before,motion,after,rift,fossil,flow) {:?} km3",
        t.land_phase
    );
    eprintln!(
        "LAND my {my} grid cells continental {cells}; columns by crust (<5,<10,<15,<20,<25,more km) {thick:?} continental {cont}; arcs asked {} km3 laid {} km3",
        t.arc_asked, t.arc_given
    );
    // How wide the continents are: each continental cell's distance, in
    // cells, to the nearest cell that is not (1: on the coast).
    let mut depth = vec![u32::MAX; CELLS];
    let mut todo: std::collections::VecDeque<usize> = (0..CELLS)
        .filter(|&c| w.class[c] == OCEAN || w.plate[c] == NONE)
        .collect();
    for &c in &todo {
        depth[c] = 0;
    }
    while let Some(c) = todo.pop_front() {
        for &(n, _) in &w.sphere.links[c] {
            let n = n as usize;
            if depth[n] == u32::MAX {
                depth[n] = depth[c] + 1;
                todo.push_back(n);
            }
        }
    }
    let mut width = [0_u32; 5];
    for c in (0..CELLS).filter(|&c| w.class[c] != OCEAN && w.plate[c] != NONE) {
        width[(depth[c] as usize).clamp(1, 5) - 1] += 1;
    }
    eprintln!("WIDTH my {my} continental cells by cells to the coast (1,2,3,4,5+) {width:?}");
}

/// The arcs' crust laid since the start, km³ (for the Earth table).
static ARCS_KM3: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// The "Earth against the model" table (1 December 2026, the common
/// bench of the study's section 6.2), one line every five million years:
/// the lines' lengths, the plates and their pieces, how fast the ground
/// and the trenches move, the share of subduction the sinking plate
/// makes, the back-arcs, the floor's age, the continents against the
/// arcs, the columns' thickness. Speeds mm a year; a trench's motion is
/// across its line in the mantle's frame (positive: rolling back, toward
/// the plate that sinks); Vsp is the sinking plate coming on, Vs = Vsp +
/// Vt the subduction (Schellart et al. 2008).
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a probe's reading, outside the model"
)]
fn earth(w: &Rigid, plates: usize, pieces: usize, tally: &Tally) {
    let my = i64::from(w.tick) / TICKS_MY;
    let mut km = [0_i64; 4];
    for l in &w.net.lines {
        km[l.kind as usize] += l.km();
    }
    // The ground's speed, weighed by area.
    let (mut sum, mut area, mut top) = (0_i64, 0_i64, 0_i64);
    for c in (0..CELLS).filter(|&c| w.plate[c] != NONE) {
        let v = norm(velocity(
            w.plates[w.plate[c] as usize].omega,
            w.sphere.centre[c],
        )) / 1000;
        let a = i64::from(w.sphere.area_km2[c]);
        sum += v * a;
        area += a;
        top = top.max(v);
    }
    // Each plate's drag against the mantle (its area, more under
    // continents): two plates pushed together by a slab, braked only
    // between them, share their closing as D_r / (D_r + D_s) for the
    // sinking plate's part (the share a basal drag alone would give).
    let mut drag = vec![0_i64; MAXP];
    for c in (0..CELLS).filter(|&c| w.plate[c] != NONE) {
        drag[w.plate[c] as usize] +=
            i64::from(w.sphere.area_km2[c]) * forces::drag_of(w.s, w.class[c]) / 1000;
    }
    let mut by_drag = 0_i128;
    // The trenches, segment by segment, weighed by length.
    let across = motion::trench_across(w);
    let om = |p: u8| w.plates[p as usize].omega;
    // Back-arc lines: each microplate's parting from the plate behind,
    // µm a year (mean over its back-arc line, negative: closing).
    let mut behind = vec![0_i64; 256];
    let (mut ba_ridge, mut ba_front, mut micro) = (0_i64, 0_i64, 0_u32);
    let mut ba_part = Vec::new();
    for l in w.net.lines.iter().filter(|l| l.backarc()) {
        let n = l.v.len() as i64;
        let mean = -(0..l.v.len())
            .map(|i| super::events::closing(w, l, i))
            .sum::<i64>()
            / n.max(1);
        behind[l.fore as usize] = mean;
        micro += 1;
        if l.kind == LineKind::Ridge {
            ba_ridge += l.km();
            ba_part.push(mean / 1000);
        } else {
            ba_front += l.km();
        }
    }
    // Sutures: why the plates of each sutured pair have not welded.
    let mut pairs: Vec<(u8, u8)> = Vec::new();
    for l in w
        .net
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Front && l.sutured)
    {
        let pair = (l.left.min(l.right), l.left.max(l.right));
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    let (mut other_line, mut moving_self, mut moving_other, mut waiting) = (0, 0, 0, 0);
    let mut other_joined = 0;
    let mut moves: Vec<i64> = Vec::new();
    let mut other_kinds = [0_u32; 4];
    for &(a, b) in &pairs {
        let between: Vec<&Line> = w
            .net
            .lines
            .iter()
            .filter(|l| l.has(a) && l.has(b))
            .collect();
        if let Some(o) = between.iter().find(|l| l.kind != LineKind::Front) {
            other_line += 1;
            other_kinds[o.kind as usize] += 1;
            // The other line runs on from the suture itself, through a
            // node (one margin, partly sutured, partly still active).
            let ends = |l: &Line| [l.a, l.b];
            if between.iter().any(|o| {
                matches!(o.kind, LineKind::Trench | LineKind::Collision)
                    && between
                        .iter()
                        .filter(|l| l.sutured)
                        .any(|l| ends(l).iter().any(|e| ends(o).contains(e)))
            }) {
                other_joined += 1;
            }
            continue;
        }
        let fast = |l: &Line| {
            (0..l.v.len())
                .map(|i| super::events::closing(w, l, i).abs())
                .max()
                .unwrap_or(0)
        };
        let worst_self = between
            .iter()
            .filter(|l| l.sutured)
            .map(|l| fast(l))
            .max()
            .unwrap_or(0);
        let worst_other = between
            .iter()
            .filter(|l| !l.sutured)
            .map(|l| fast(l))
            .max()
            .unwrap_or(0);
        if worst_self >= 2_000 {
            moving_self += 1;
            moves.push(worst_self / 1000);
        } else if worst_other >= 2_000 {
            moving_other += 1;
            moves.push(worst_other / 1000);
        } else {
            waiting += 1;
        }
    }
    // The slabs: how many, how wide (each counted once, by its width).
    let widths = forces::slab_widths(&w.net);
    let mut slab_w: Vec<i64> = Vec::new();
    let mut slab_seen = std::collections::BTreeSet::new();
    for (k, l) in w.net.lines.iter().enumerate() {
        if l.kind == LineKind::Trench && slab_seen.insert((l.sinking(), widths[k])) {
            slab_w.push(widths[k]);
        }
    }
    slab_w.sort_unstable();
    let slab_p50 = slab_w.get(slab_w.len() / 2).copied().unwrap_or(0);
    moves.sort_unstable();
    let moves_p50 = moves.get(moves.len() / 2).copied().unwrap_or(0);
    ba_part.sort_unstable();
    let part_p50 = ba_part.get(ba_part.len() / 2).copied().unwrap_or(0);
    let mut strain = tally.arc_strain.clone();
    strain.sort_unstable();
    let sq = |f: usize| strain.get(strain.len() * f / 100).copied().unwrap_or(0);
    let (mut len, mut vt, mut vt_abs, mut vsp, mut vs_pos, mut vsp_pos) =
        (0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64);
    let mut back = [0_i64; 3];
    // The trenches' speed by their distance to the nearer edge of their
    // slab (Schellart et al. 2007, 2008): under 1,200 km, 1,200 to 2,000,
    // past 2,000; length, Σ |Vt| × length, the fastest retreat.
    let reach = forces::slab_reach(&w.net);
    let mut by_edge = [[0_i64; 3]; 3];
    for (k, l) in w.net.lines.iter().enumerate() {
        if l.kind != LineKind::Trench {
            continue;
        }
        let total = l.km();
        let mut along = 0_i64;
        for i in 0..l.v.len() - 1 {
            let (a, b) = (l.v[i].p, l.v[i + 1].p);
            let x = mid(a, b);
            let d = arc_km(a, b);
            {
                let s_mid = along + d / 2;
                along += d;
                let edge = (reach[k].0 + s_mid).min(reach[k].1 + total - s_mid);
                let bin = if edge < 1_200 {
                    0
                } else if edge < 2_000 {
                    1
                } else {
                    2
                };
                let t = i64::midpoint(across[k][i], across[k][i + 1]);
                by_edge[bin][0] += d;
                by_edge[bin][1] += t.abs() * d;
                by_edge[bin][2] = by_edge[bin][2].max(t);
            }
            let n = left_normal(a, b);
            let n = if l.sinks_left { n } else { scale(n, -ONE) };
            let t = i64::midpoint(across[k][i], across[k][i + 1]);
            let sp = -dot(velocity(om(l.sinking()), x), n);
            let rider = dot(velocity(om(l.riding()), x), n);
            len += d;
            vt += t * d;
            vt_abs += t.abs() * d;
            vsp += sp * d;
            if sp + t > 0 {
                vs_pos += (sp + t) * d;
                vsp_pos += sp * d;
                let (dr, ds) = (drag[l.riding() as usize], drag[l.sinking() as usize]);
                by_drag +=
                    i128::from((sp + t) * d) * i128::from(dr) * 1000 / i128::from((dr + ds).max(1));
            }
            let _ = rider;
            // The back-arc behind: the rider's parting from the plate
            // across its back-arc line, if it is a fore-arc microplate.
            let opening = behind[l.riding() as usize];
            back[if opening > 5_000 {
                0
            } else if opening < -5_000 {
                2
            } else {
                1
            }] += d;
        }
    }
    let l1 = len.max(1);
    // The ocean's floor: its mean age, and the share older than 180 My.
    let (mut age_sum, mut ocean, mut old) = (0_i64, 0_i64, 0_i64);
    for c in (0..CELLS).filter(|&c| w.plate[c] != NONE && !w.empty[c] && w.class[c] == OCEAN) {
        let a = i64::from(w.sphere.area_km2[c]);
        age_sum += w.age[c] * a;
        ocean += a;
        if w.age[c] > 180 {
            old += a;
        }
    }
    // The continents' columns.
    let (mut cols, mut deep, mut thick) = (0_i64, 0_i64, 0_i64);
    for col in w
        .carried
        .cols
        .iter()
        .filter(|c| c.alive && c.rock.class != OCEAN)
    {
        cols += 1;
        thick += i64::from(col.rock.thick);
        deep += i64::from(col.rock.thick >= 600);
    }
    eprintln!(
        "EARTH my {my} excess {} ridge-km {} trench-km {} front-km {} collision-km {} lines {} plates {plates} pieces {pieces} speed {} top {} trench-vt {} trench-abs {} vsp {} share {} share-drag {} backarc-ext {} neutral {} short {} floor-age {} old180 {} land-km3 {} arcs-km3 {} land-cols {} cols60 {} col-km {} collisions {} broken {} welds {} suture-km {} sutures-subducted {} sutures-rifted {} empty {} micro {micro} ba-ridge-km {ba_ridge} ba-front-km {ba_front} ba-part-p50 {part_p50} ba-opened {} ba-shortened {} ba-welds {} ba-flips {} ba-blocked {} arc-strain-p10 {} p50 {} p90 {} max {} suture-pairs {} why-other-line {other_line} other-joined {other_joined} other-kinds {} why-moving-self {moving_self} why-moving-other {moving_other} why-waiting {waiting} moving-p50 {moves_p50} slabs {} slab-width-p50 {slab_p50} slab-width-max {} vt-near-abs {} vt-near-max {} vt-mid-abs {} vt-mid-max {} vt-far-abs {} vt-far-max {} near-km {} far-km {} ba-runs {}",
        w.excess_k(),
        km[LineKind::Ridge as usize],
        km[LineKind::Trench as usize],
        km[LineKind::Front as usize],
        km[LineKind::Collision as usize],
        w.net.lines.len(),
        sum / area.max(1),
        top,
        vt / l1 / 1000,
        vt_abs / l1 / 1000,
        vsp / l1 / 1000,
        vsp_pos * 1000 / vs_pos.max(1),
        by_drag / i128::from(vs_pos.max(1)),
        back[0] * 1000 / l1,
        back[1] * 1000 / l1,
        back[2] * 1000 / l1,
        age_sum / ocean.max(1),
        old * 1000 / ocean.max(1),
        land_km3(w),
        ARCS_KM3.load(std::sync::atomic::Ordering::Relaxed),
        cols,
        deep * 1000 / cols.max(1),
        thick / cols.max(1) / 10,
        w.log.collisions,
        w.log.slabs_broken,
        w.log.welds,
        w.net
            .lines
            .iter()
            .filter(|l| l.sutured)
            .map(Line::km)
            .sum::<i64>(),
        w.log.sutures_subducted,
        w.log.sutures_rifted,
        w.empty.iter().filter(|&&e| e).count(),
        w.log.backarcs_opened,
        w.log.backarcs_shortened,
        w.log.backarc_welds,
        w.log.backarc_flips,
        tally.arc_blocked,
        sq(10),
        sq(50),
        sq(90),
        strain.last().copied().unwrap_or(0),
        pairs.len(),
        other_kinds
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("/"),
        slab_w.len(),
        slab_w.last().copied().unwrap_or(0),
        by_edge[0][1] / by_edge[0][0].max(1) / 1000,
        by_edge[0][2] / 1000,
        by_edge[1][1] / by_edge[1][0].max(1) / 1000,
        by_edge[1][2] / 1000,
        by_edge[2][1] / by_edge[2][0].max(1) / 1000,
        by_edge[2][2] / 1000,
        by_edge[0][0],
        by_edge[2][0],
        if tally.arc_runs.is_empty() {
            "-".to_string()
        } else {
            tally
                .arc_runs
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join("/")
        },
    );
}

/// The continental crust all the plates carry, km³.
pub(crate) fn land_km3(w: &Rigid) -> i64 {
    if !on() {
        return 0;
    }
    w.carried
        .cols
        .iter()
        .filter(|c| c.alive && c.rock.class != OCEAN)
        .map(|c| i64::from(c.area) * i64::from(c.rock.thick) / 10)
        .sum()
}
