//! The census of the plates' lives and of their edges' jumps through a
//! history (29 November 2026: the lead watches the history, not only
//! today's map; « des plaques qui disparaissent, qui fusionnent, des
//! toutes petites qui apparaissent, des limites qui font des
//! zigouigouis »).
//!
//! **A plate is followed by its crust, not by its name.** The history
//! shows a plate under the name of its group (plates that move as one
//! are one plate on the maps), names are given again, and the rule that
//! cuts a plate in two gives the new name to either half. So the plate
//! at a step is the heir of the plate that held most of its crust at
//! the step before (the crust keeps its own name for good,
//! `History::id_at`); of the heirs of one plate the largest carries it
//! on, the others are born; a plate with no heir has died. The cause is
//! the journal's (`History::journal`), where an event names the plate.
//!
//! **An edge that jumps.** Between two steps an edge moves with its
//! plates: no farther than the faster of the two goes in the step. A
//! cell on an edge at a step that lies farther than that (and a cell
//! and a half of the grid) from any edge of the step before is on an
//! edge that appeared there; the same read backwards, an edge that
//! vanished. An edge may appear for a cause (a rift cut its plate, a
//! margin gave way); every other one is the plates' bookkeeping.

use planet::history::{self, CONTINENT, History, MAXP, What};
use planet::{CELLS, Planet, V3, latitude, longitude};
use serde_json::{Value, json};
use std::collections::HashMap;

/// A plate's size classes at its birth and at its death, km².
pub const SIZE_KM2: [i64; 3] = [300_000, 1_000_000, 5_000_000];
/// Why a plate was born.
pub const BORN: [&str; 5] = [
    "a rift cut its plate",
    "a margin gave way (its floor is a plate that sinks)",
    "a part cut off on the grid, 2 M km2 or more (no cause)",
    "it moves alone again (it moved as one with others)",
    "no event names it",
];
/// Why a plate died.
pub const DEAD: [&str; 6] = [
    "welded to another after their collision",
    "it moves as one with another again",
    "under 100,000 km2, given to a neighbour (a size threshold)",
    "under 5 M km2 inside one plate, given to it (a size threshold)",
    "no cell left (its floor sank, its cells were taken)",
    "no event names it",
];
/// Where a plate is when it is born or dies.
pub const PLACES: [&str; 3] = [
    "in the open ocean (no continental crust on it or beside it)",
    "at a continent's margin",
    "it carries a continent (a tenth of its area or more)",
];
/// A dead plate's life, steps.
pub const LIVES: [&str; 5] = [
    "1 step",
    "2-3 steps",
    "4-9 steps",
    "10-19 steps",
    "20 steps or more",
];
/// An edge's jump beyond what its plates' motion explains, km.
pub const JUMP_KM: [i64; 3] = [0, 200, 500];
/// The grid's own play in where an edge lies, km: a cell and a half.
const PLAY_KM: i64 = 140;
/// An edge's jumps are looked for no farther than this, km.
const FAR_KM: u32 = 3_000;

/// One planet's census (added over the planets).
#[derive(Default, Clone)]
pub struct Census {
    /// Births by cause and by size.
    pub born: [[u64; 4]; 5],
    /// Births by place, and those of them under 1 M km².
    pub born_at: [[u64; 2]; 3],
    /// Deaths by cause and by size (the plate's size at its last step).
    pub dead: [[u64; 4]; 6],
    pub dead_at: [[u64; 2]; 3],
    /// Dead plates of whose crust less than a third is left on any
    /// plate (its floor sank).
    pub swallowed: u64,
    /// Dead plates most of whose crust lies on one other plate.
    pub joined: u64,
    /// Dead plates by their life.
    pub lives: [u64; 5],
    /// Plates carried on under another name (another colour on the
    /// page: it reads as a death and a birth).
    pub renamed: u64,
    /// Plates carried on whose colour changed on the page as it was
    /// drawn until version 22 (the colour was the plate's rank by area
    /// at each step).
    pub recoloured: u64,
    /// Plates carried on, counted at each step.
    pub carried: u64,
    /// Parts of a plate given to a neighbour by the size threshold, and
    /// their km².
    pub parts: [u64; 2],
    /// Edge cells seen (each step after the first), and those on an
    /// edge that appeared beyond each of [`JUMP_KM`]: for a cause (a
    /// rift, a margin that gave way), with a plate that moves alone
    /// again or as one again, and for no cause (bookkeeping).
    pub edge: u64,
    pub appeared: [[u64; 3]; 3],
    /// The same for the edges that vanished.
    pub vanished: [[u64; 3]; 3],
    /// The sum of the jumps of the bookkeeping's edges, km.
    pub jump_km: u64,
    /// The trenches' own log, added over the steps ([`TRENCH_LOG`]), and
    /// the km of trench line and of compressive front, added over the
    /// steps.
    pub trenches: [u64; 17],
    pub lines_km: [u64; 2],
    pub steps: u64,
}

/// What happened to the trenches' hinges (`history::TrenchLog`).
pub const TRENCH_LOG: [&str; 17] = [
    "trenches born of a compressive front that gave way",
    "trenches born of a margin that gave way",
    "hinges added at a trench's tip, the front beyond it having given way (until v23: at no cost)",
    "hinges set again on an edge the plates' bookkeeping moved (memory kept)",
    "hinges lost: their plates part",
    "hinges lost: no edge of their plates near them any more (memory lost)",
    "hinges lost: crust that cannot sink stands before them (jammed)",
    "hinges lost: light crust dragged down broke the slab off",
    "hinges lost: two on one stretch of line",
    "hinges lost: the floor at the hinge too young to carry the slab",
    "hinges alive, per step",
    "hinges with no edge under them: their two plates move as one",
    "the same: only the plate that rides is there (crust added before it, or the other plate gone)",
    "the same: only the plate that sank is there (the riding plate's cells were given to it)",
    "the same: a third plate is there",
    "the same: their two plates are there, the edge farther or turned",
    "two trenches of the same plates and polarity linked end to end by a front that gave way (until v23: hinges added inside a line, which no longer happens)",
];

impl Census {
    pub fn add(&mut self, o: &Self) {
        fn sum(a: &mut [u64], b: &[u64]) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
        for k in 0..5 {
            sum(&mut self.born[k], &o.born[k]);
        }
        for k in 0..6 {
            sum(&mut self.dead[k], &o.dead[k]);
        }
        for k in 0..3 {
            sum(&mut self.born_at[k], &o.born_at[k]);
            sum(&mut self.dead_at[k], &o.dead_at[k]);
            sum(&mut self.appeared[k], &o.appeared[k]);
            sum(&mut self.vanished[k], &o.vanished[k]);
        }
        sum(&mut self.lives, &o.lives);
        sum(&mut self.parts, &o.parts);
        self.swallowed += o.swallowed;
        self.joined += o.joined;
        self.renamed += o.renamed;
        self.recoloured += o.recoloured;
        self.carried += o.carried;
        self.edge += o.edge;
        self.jump_km += o.jump_km;
        sum(&mut self.trenches, &o.trenches);
        sum(&mut self.lines_km, &o.lines_km);
        self.steps += o.steps;
    }

    /// The census's rows, per planet.
    pub fn table(&self, planets: u64, cell_km: i64) -> Value {
        let per = |v: u64| (v as f64 * 1000.0 / planets.max(1) as f64).round() / 1000.0;
        let row = |v: &[u64]| v.iter().map(|&x| per(x)).collect::<Vec<f64>>();
        let named = |names: &[&str], rows: Vec<Value>| -> Value {
            Value::Object(
                names
                    .iter()
                    .zip(rows)
                    .map(|(k, v)| ((*k).to_owned(), v))
                    .collect(),
            )
        };
        let total = |m: &[[u64; 4]]| m.iter().flatten().sum::<u64>();
        let small = |m: &[[u64; 4]]| m.iter().map(|r| r[0] + r[1]).sum::<u64>();
        let km = |cells: u64| per(cells * cell_km as u64);
        let jumps = |m: &[[u64; 3]; 3]| {
            json!({
                "for a cause (a rift cut a plate, a margin gave way), km of edge beyond 0, 200 and 500 km": m[0].iter().map(|&v| km(v)).collect::<Vec<f64>>(),
                "plates that begin or stop moving as one, the same": m[1].iter().map(|&v| km(v)).collect::<Vec<f64>>(),
                "between plates that were there, for no cause (bookkeeping), the same": m[2].iter().map(|&v| km(v)).collect::<Vec<f64>>(),
            })
        };
        json!({
            "plates born, per planet": per(total(&self.born)),
            "of which under 1 M km2 at birth": per(small(&self.born)),
            "born, by cause: under 0.3 M km2, 0.3 to 1, 1 to 5, 5 or more": named(&BORN, self.born.iter().map(|r| json!(row(r))).collect()),
            "born, by place: all, under 1 M km2": named(&PLACES, self.born_at.iter().map(|r| json!(row(r))).collect()),
            "plates dead, per planet": per(total(&self.dead)),
            "of which under 1 M km2 at death": per(small(&self.dead)),
            "dead, by cause: the same four sizes": named(&DEAD, self.dead.iter().map(|r| json!(row(r))).collect()),
            "dead, by place: all, under 1 M km2": named(&PLACES, self.dead_at.iter().map(|r| json!(row(r))).collect()),
            "dead whose crust sank (under a third of it left on any plate)": per(self.swallowed),
            "dead most of whose crust lies on one other plate (joined, given)": per(self.joined),
            "dead, by life": named(&LIVES, self.lives.iter().map(|&v| json!(per(v))).collect()),
            "plates carried on under another name (a change of colour on the page), per planet": per(self.renamed),
            "plates carried on whose colour changed on the page of version 22 and before (the colour was the rank by area), per planet": per(self.recoloured),
            "parts of a plate given to a neighbour by the size threshold: per planet, M km2 per planet": [per(self.parts[0]), per(self.parts[1] / 1000) / 1000.0],
            "edge seen, km per planet (all steps after the first)": km(self.edge),
            "edges that appeared away from where their plates carried them": jumps(&self.appeared),
            "edges that vanished from where their plates carried them": jumps(&self.vanished),
            "bookkeeping's edges: per mille of the edge seen that appeared beyond 0, 200, 500 km": self.appeared[2].iter().map(|&v| (v * 10_000 / self.edge.max(1)) as f64 / 10.0).collect::<Vec<f64>>(),
            "bookkeeping's edges: their mean jump, km": self.jump_km / self.appeared[2][0].max(1),
            "the trenches' hinges, per planet": named(
                &TRENCH_LOG,
                self.trenches.iter().enumerate().map(|(k, &v)| json!(if k == 10 { v / self.steps.max(1) } else { per(v) as u64 })).collect(),
            ),
            "km of trench line, and of compressive front (plates pressed on each other, nothing sinks), mean of the steps": [self.lines_km[0] / self.steps.max(1), self.lines_km[1] / self.steps.max(1)],
        })
    }
}

/// Each cell's distance to the nearest of the cells that pass, km (up
/// to [`FAR_KM`]).
fn spread(world: &Planet, source: &[bool]) -> Vec<u32> {
    let links = &world.sphere.links;
    let mut d = vec![u32::MAX; CELLS];
    let mut heap = std::collections::BinaryHeap::new();
    for c in (0..CELLS).filter(|&c| source[c]) {
        d[c] = 0;
        heap.push((std::cmp::Reverse(0_u32), c as u32));
    }
    while let Some((std::cmp::Reverse(far), c)) = heap.pop() {
        if far > d[c as usize] {
            continue;
        }
        for &(n, km) in &links[c as usize] {
            let next = far + km;
            if next < d[n as usize] && next <= FAR_KM {
                d[n as usize] = next;
                heap.push((std::cmp::Reverse(next), n));
            }
        }
    }
    d
}

/// A planet's census, and its events (for `--per-seed`): each birth and
/// death with its step, its name, its cause, its size and its place.
pub fn census(world: &Planet, step_my: i64) -> (Census, Vec<Value>) {
    let h: &History = &world.history;
    let sphere = &world.sphere;
    let links = &sphere.links;
    let last = h.last();
    let mut n = Census::default();
    let mut events = Vec::new();
    let km2 = |c: usize| i64::from(sphere.area_km2[c]);
    // Each living plate's line: the step it was born at.
    let mut born_t = [0_usize; MAXP];
    let size = |a: i64| SIZE_KM2.iter().filter(|&&k| a >= k).count();
    // A plate's area, its place and its middle at a step.
    let seen = |t: usize, p: u8| {
        let (mut area, mut cont, mut beside) = (0_i64, 0_i64, false);
        let mut mid = [0_i64; 3];
        for c in (0..CELLS).filter(|&c| h.plate[t][c] == p) {
            area += km2(c);
            mid = [0, 1, 2].map(|k| mid[k] + sphere.centre[c][k] / 1000);
            if h.class[t][c] == CONTINENT {
                cont += km2(c);
            } else if !beside {
                beside = links[c]
                    .iter()
                    .any(|&(m, _)| h.class[t][m as usize] == CONTINENT);
            }
        }
        let place = if 10 * cont >= area {
            2
        } else {
            usize::from(cont > 0 || beside)
        };
        (area, place, planet::normalize(mid))
    };
    let at = |v: V3| json!([latitude(v) / 10, longitude(v) / 10]);
    for t in 0..=last {
        let l = &h.trench_log[t];
        for (k, v) in [
            l.born_front,
            l.born_margin,
            l.ran_on,
            l.jumped,
            l.parted,
            l.lost,
            l.jammed,
            l.broke,
            l.doubled,
            l.young,
            h.trenches_at[t].len() as u32,
            l.loose[0],
            l.loose[1],
            l.loose[2],
            l.loose[3],
            l.loose[4],
            l.linked,
        ]
        .into_iter()
        .enumerate()
        {
            n.trenches[k] += u64::from(v);
        }
        n.lines_km[0] += h.trenches_at[t]
            .iter()
            .map(|p| u64::from(p.km))
            .sum::<u64>();
        n.lines_km[1] += u64::from(l.fronts_km);
        n.steps += 1;
    }
    for t in 1..=last {
        let (before, now) = (&h.plate[t - 1], &h.plate[t]);
        // The crust's plate at the step before.
        let was: HashMap<u32, u8> = (0..CELLS)
            .filter(|&c| h.id_at[t - 1][c] != u32::MAX)
            .map(|c| (h.id_at[t - 1][c], before[c]))
            .collect();
        let mut kept = vec![[0_i64; MAXP]; MAXP];
        let (mut area_was, mut area_now) = ([0_i64; MAXP], [0_i64; MAXP]);
        for c in 0..CELLS {
            area_was[before[c] as usize] += km2(c);
            area_now[now[c] as usize] += km2(c);
            if let Some(&a) = was.get(&h.id_at[t][c]) {
                kept[a as usize][now[c] as usize] += km2(c);
            }
        }
        // (A plate all of new floor, or too small to keep a cell of its
        // crust in view, is its own name's heir.)
        for p in 0..MAXP {
            if area_now[p] > 0 && area_was[p] > 0 && (0..MAXP).all(|a| kept[a][p] == 0) {
                kept[p][p] = 1;
            }
        }
        let parent: Vec<Option<usize>> = (0..MAXP)
            .map(|b| {
                (0..MAXP)
                    .filter(|&a| kept[a][b] > 0)
                    .max_by_key(|&a| (kept[a][b], std::cmp::Reverse(a)))
            })
            .collect();
        let heir: Vec<Option<usize>> = (0..MAXP)
            .map(|a| {
                (0..MAXP)
                    .filter(|&b| area_now[b] > 0 && parent[b] == Some(a))
                    .max_by_key(|&b| (kept[a][b], std::cmp::Reverse(b)))
            })
            .collect();
        let journal = &h.journal[t];
        let named = |p: usize, whats: &[What]| {
            whats.iter().position(|&w| {
                journal
                    .iter()
                    .any(|e| e.what == w && (e.plate as usize == p || e.other as usize == p))
            })
        };
        let mut fresh = [false; MAXP];
        let mut caused = [false; MAXP];
        let mut grouped = [false; MAXP];
        let mut next_born = born_t;
        // Births.
        for b in (0..MAXP).filter(|&b| area_now[b] > 0) {
            let line = parent[b].filter(|&a| heir[a] == Some(b));
            if let Some(a) = line {
                next_born[b] = born_t[a];
                n.carried += 1;
                n.renamed += u64::from(a != b);
                continue;
            }
            next_born[b] = t;
            let cause = named(
                b,
                &[
                    What::BornOfRift,
                    What::BornOfTrench,
                    What::BornCutOff,
                    What::MovesAlone,
                ],
            )
            .unwrap_or(4);
            let (area, place, mid) = seen(t, b as u8);
            n.born[cause][size(area)] += 1;
            n.born_at[place][0] += 1;
            n.born_at[place][1] += u64::from(area < SIZE_KM2[1]);
            fresh[b] = true;
            caused[b] = cause <= 1;
            grouped[b] = cause == 3;
            events.push(json!({
                "t": t, "my": (last - t) as i64 * step_my, "what": "born", "plate": b,
                "from": parent[b], "cause": BORN[cause], "km2": area, "place": PLACES[place], "at": at(mid),
            }));
        }
        // Deaths.
        let mut gone = [false; MAXP];
        let mut joined = [false; MAXP];
        for a in (0..MAXP).filter(|&a| area_was[a] > 0 && heir[a].is_none()) {
            let cause = named(
                a,
                &[
                    What::EndedWelded,
                    What::MovesWith,
                    What::EndedCrumb,
                    What::EndedEnclosed,
                    What::EndedNoCell,
                ],
            )
            .unwrap_or(5);
            let (area, place, mid) = seen(t - 1, a as u8);
            let left: i64 = kept[a].iter().sum();
            let most = (0..MAXP).max_by_key(|&b| kept[a][b]).unwrap_or(0);
            n.dead[cause][size(area)] += 1;
            n.dead_at[place][0] += 1;
            n.dead_at[place][1] += u64::from(area < SIZE_KM2[1]);
            n.swallowed += u64::from(3 * left < area);
            n.joined += u64::from(2 * kept[a][most] > area);
            let life = t - born_t[a];
            n.lives[[1, 3, 9, 19].iter().filter(|&&k| life > k).count()] += 1;
            gone[a] = true;
            joined[a] = cause <= 1;
            events.push(json!({
                "t": t, "my": (last - t) as i64 * step_my, "what": "dead", "plate": a,
                "to": most, "cause": DEAD[cause], "km2": area, "left_km2": left,
                "life_steps": life, "place": PLACES[place], "at": at(mid),
            }));
        }
        born_t = next_born;
        for e in journal.iter().filter(|e| e.what == What::PartTaken) {
            n.parts[0] += 1;
            n.parts[1] += e.km2 as u64;
        }
        // The edges' jumps: where the edges of the step before lie if
        // each went with one of its two plates, or half-way (a ridge).
        let on_edge = |plate: &[u8], c: usize| {
            links[c]
                .iter()
                .map(|&(m, _)| plate[m as usize])
                .find(|&o| o != plate[c])
        };
        let turned = &h.turned_at[t];
        let ways = |c: usize, a: u8, b: u8| {
            let (wa, wb) = (turned[a as usize], turned[b as usize]);
            let half = [0, 1, 2].map(|k| i64::midpoint(wa[k], wb[k]));
            [wa, wb, half].map(|w| sphere.cell_of(history::carried(w, step_my, sphere.centre[c])))
        };
        let mut carried_edge = vec![false; CELLS];
        let mut edge_now = vec![false; CELLS];
        for c in 0..CELLS {
            if let Some(o) = on_edge(before, c) {
                for q in ways(c, before[c], o) {
                    carried_edge[q] = true;
                }
            }
            edge_now[c] = on_edge(now, c).is_some();
        }
        let (from_was, from_now) = (spread(world, &carried_edge), spread(world, &edge_now));
        for c in 0..CELLS {
            if let Some(other) = on_edge(now, c) {
                n.edge += 1;
                let jump = i64::from(from_was[c].min(FAR_KM)) - PLAY_KM;
                let pair = [now[c] as usize, other as usize];
                let k = if pair.iter().any(|&p| fresh[p] && caused[p]) {
                    0
                } else if pair.iter().any(|&p| fresh[p] && grouped[p]) {
                    1
                } else {
                    2
                };
                for (j, &least) in JUMP_KM.iter().enumerate() {
                    n.appeared[k][j] += u64::from(jump > least);
                }
                if k == 2 && jump > 0 {
                    n.jump_km += jump as u64;
                }
            }
            if let Some(other) = on_edge(before, c) {
                let jump = ways(c, before[c], other)
                    .iter()
                    .map(|&q| i64::from(from_now[q].min(FAR_KM)))
                    .min()
                    .unwrap_or(0)
                    - PLAY_KM;
                let pair = [before[c] as usize, other as usize];
                let k = if pair.iter().any(|&p| gone[p] && joined[p]) {
                    1
                } else {
                    2
                };
                for (j, &least) in JUMP_KM.iter().enumerate() {
                    n.vanished[k][j] += u64::from(jump > least);
                }
            }
        }
        // The page's colours until version 22: a plate's rank by area.
        let rank = |area: &[i64; MAXP], p: usize| {
            (0..MAXP)
                .filter(|&q| {
                    area[q] > 0 && (area[q], std::cmp::Reverse(q)) > (area[p], std::cmp::Reverse(p))
                })
                .count()
        };
        for b in (0..MAXP).filter(|&b| area_now[b] > 0) {
            if let Some(a) = parent[b].filter(|&a| heir[a] == Some(b)) {
                n.recoloured += u64::from(rank(&area_was, a) % 16 != rank(&area_now, b) % 16);
            }
        }
    }
    (n, events)
}
