//! The trench born from the tissue (hybrid plan, step 4, 2 December
//! 2026).
//!
//! A link that closes is a trench when one of its cells is ocean floor
//! heavier than the mantle under it, and neither the light side: its
//! floor dips (the heavier one when both could). Two light sides make a
//! collision, which the tissue already does (the crust thickens).
//!
//! What dips is a **slab**, a state of the trench, not a label of a cell:
//! the length gone down, the age of the floor that went down (weighted by
//! length), the light crust that reached it, and the side it dips to. It
//! sits on its link until the floor of the cell it faces has all gone
//! down: the overriding plate's matter, which waited at the trench (it
//! does not mix with the floor that goes down), then takes that cell, and
//! the slab moves to the next link along its dip (or back, when the
//! overriding cell is the one that went away). A closing link with a
//! heavy side and no slab near starts one, with nothing gone down: it
//! pulls nothing and lives only while the forces keep closing it. The
//! link a slab sits on is the plates' interface: as weak as a fully
//! damaged fault, and its slip damages neither plate.
//!
//! The slab gives its dipping cell step 1's coupled slab row, with its own
//! pull ([`super::slab_net`] of its age and length), its width and its
//! place in it read along the chain of trench links that touch.
//!
//! Across a closing trench link nothing passes at the surface beyond the
//! overriding plate's own motion; what the convergence pushes in from the
//! dipping cell goes down (area, ocean crust, age, damage: counted out of
//! the ledgers). Continental crust never goes down: it stays in its cell,
//! counted as reaching the trench.

use std::collections::HashMap;

use super::net::{GS, W, wdot, wnorm, wsub, wunit};
use super::{Globe, Trench};
use crate::history::rigid_laws::{
    CONTINENT_KG, HISTORY_MY, OCEAN_KG, START_EXCESS_K, breaks_ticks, plate_m, slab_kg_m,
};
use crate::history::{CONTINENT_THICK, SLAB_FULL_KM};
use crate::math::RADIUS_KM;
use crate::tissue::DAMAGE_FULL;
use crate::tissue::Mode;

/// Continental or arc crust thicker than this, m, is too light to go down
/// (Cloos 1993: about 15 km).
pub const LIGHT_M: i64 = 15_000;

/// The megathrust, the fault a slab slides down under the overriding
/// plate: an effective friction of 0.03, pore pressure included (0.03 to
/// 0.05: Wang and Hu 2006; Gao and Wang 2014), ppm; on the lithostatic
/// load of a forearc of 2,800 kg/m³; down to 40 km, where the interface
/// stops sticking; along a plane dipping 20° (the seismogenic megathrust
/// dips 10 to 30°, Hayes et al. 2018, Slab2). No ductile layer: the hot
/// mantle wedge under it does not hold. Its mean shear stress, μ'ρgD/2,
/// is 16.5 megapascals (Lamb 2006 found 7 to 15 from the forearcs' relief).
pub const MEGATHRUST_MU_PPM: i64 = 30_000;
/// See [`MEGATHRUST_MU_PPM`].
pub const FOREARC_KG_M3: i64 = 2_800;
/// See [`MEGATHRUST_MU_PPM`].
pub const MEGATHRUST_KM: i64 = 40;
/// sin 20°, ppm. See [`MEGATHRUST_MU_PPM`].
pub const MEGATHRUST_SIN_PPM: i64 = 342_020;

/// What the megathrust holds against the slab's slip, kg a m of trench
/// (force over g): μ' ρ D² / (2 sin θ), the friction on the load summed
/// down the plane to the depth D.
#[must_use]
pub fn megathrust_kg_m() -> i64 {
    let d = i128::from(MEGATHRUST_KM * 1000);
    (i128::from(MEGATHRUST_MU_PPM) * i128::from(FOREARC_KG_M3) * d * d
        / (2 * i128::from(MEGATHRUST_SIN_PPM))) as i64
}

/// A slab: what has gone down at a stretch of trench.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slab {
    /// The side it dips to: from the overriding cell toward the dipping
    /// one, a unit vector (GS).
    pub dip: W,
    /// The link it sits on.
    pub link: u32,
    /// Its overriding cell and its dipping cell.
    pub over: u32,
    /// See [`Slab::over`].
    pub under: u32,
    /// Km of trench it holds.
    pub km: i64,
    /// Length gone down, m.
    pub down_m: i64,
    /// The age of the floor gone down × its length, My × m.
    pub age_mm: i64,
    /// Continental crust that reached the trench and stayed, m of
    /// thickness × m of convergence.
    pub light_mm: i64,
    /// When it began, thousands of years.
    pub born_kyr: i64,
    /// When light crust first reached it, thousands of years.
    pub contact_kyr: Option<i64>,
}

impl Slab {
    /// The mean age of the floor gone down, My.
    #[must_use]
    pub fn age_my(&self) -> i64 {
        if self.down_m > 0 {
            self.age_mm / self.down_m
        } else {
            0
        }
    }

    /// Length gone down, km.
    #[must_use]
    pub fn down_km(&self) -> i64 {
        self.down_m / 1000
    }
}

/// What a step did at the trenches, for the probes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Trenches {
    /// Slabs, and those whose link closes.
    pub slabs: usize,
    /// See [`Trenches::slabs`].
    pub closing: usize,
    /// Slabs moved a cell this step.
    pub hopped: usize,
    /// Slabs started, merged, and dropped (begun, never gone down).
    pub born: usize,
    /// See [`Trenches::born`].
    pub merged: usize,
    /// See [`Trenches::born`].
    pub dropped: usize,
    /// Closing links with no heavy side (collisions).
    pub collisions: usize,
    /// Area gone down this step, m².
    pub down_m2: i64,
    /// Slabs broken off this step (held up by their crust, or torn).
    pub broken: usize,
    /// Tears stopped this step by a slab that tears its plate (STEP).
    pub steps: usize,
}

/// A tear's front, running along the slabs from one that broke off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tear {
    /// The dipping cell of the last slab it broke.
    pub cell: u32,
    /// How far it has run past that slab, m.
    pub reach_m: i64,
}

/// A tear runs along its slab this fast, m a thousand years (100 to 150
/// mm a year after a collision, van Hunen and Allen 2011, 3-D models; the
/// middle, under today's mantle: the tissue has no mantle heat yet).
pub const TEAR_M_KYR: i64 = 125;

/// What a slab `age_my` old, `down_km` long, with `light_m2` of
/// continental crust pushed in pulls with, ‰ of `whole` (a whole slab
/// of the settings' age, kg a m): its net weight less the crust's buoyancy, 500 kg/m³
/// (2,800 against 3,300) × its section (Cloos 1993; the rigid model's
/// `held_net`), over a mantle `excess_k` hotter than today's. Nothing
/// once the crust holds it all.
#[must_use]
pub fn held_net(whole: i64, age_my: i64, down_km: i64, light_m2: i64, excess_k: i64) -> i64 {
    let whole = i128::from(whole);
    let me = i128::from(slab_kg_m(age_my, down_km.min(SLAB_FULL_KM), excess_k))
        - i128::from(OCEAN_KG - CONTINENT_KG) * i128::from(light_m2);
    (me * 1000 / whole.max(1)).max(0) as i64
}

impl Globe {
    /// Whether cell `c`'s crust is too light to go down.
    #[must_use]
    pub fn light(&self, c: usize) -> bool {
        self.cont[c] / self.area[c].max(1) > LIGHT_M
    }

    /// What a metre of cell `c`'s floor would weigh beyond the mantle,
    /// its edge bent down as deep as its plate is thick, kg a m
    /// (positive: it would sink), or `None` for light crust. The rigid
    /// model's birth of a trench (`born_of_front`, variant C): the edge's
    /// cold and, below 60 km, its eclogite against its basalt and its
    /// depleted mantle. (Weighed on 1 km before, 2 December 2026: above
    /// the eclogite, so that over a hot mantle no floor could ever sink.)
    fn sinks(&self, c: usize) -> Option<i64> {
        if self.light(c) {
            return None;
        }
        let age = self.age_my(c);
        let w = slab_kg_m(age, plate_m(age) / 1000, self.excess_k());
        (w > 0).then_some(w)
    }

    /// The slabs at the step's modes: two on one link merge (weighted by
    /// their trench's length); one begun on a link that no longer closes,
    /// with nothing gone down, was never a slab; a closing link with a
    /// heavy side and no slab near begins one. Then the dipping cells'
    /// slab rows are laid.
    pub(crate) fn follow_slabs(&mut self) -> Trenches {
        let mut out = Trenches::default();
        let net = &self.net;
        let mut slabs = std::mem::take(&mut self.slabs);
        slabs.sort_by_key(|s| (s.link, s.born_kyr));
        let mut merged: Vec<Slab> = Vec::with_capacity(slabs.len());
        for s in slabs {
            if let Some(m) = merged.last_mut().filter(|m| m.link == s.link) {
                let (a, b) = (i128::from(m.km), i128::from(s.km));
                let w = |x: i64, y: i64| ((i128::from(x) * a + i128::from(y) * b) / (a + b)) as i64;
                m.down_m = w(m.down_m, s.down_m);
                m.age_mm = w(m.age_mm, s.age_mm);
                m.light_mm = w(m.light_mm, s.light_mm);
                m.dip = wunit([0, 1, 2].map(|q| w(m.dip[q], s.dip[q])));
                m.born_kyr = m.born_kyr.min(s.born_kyr);
                m.contact_kyr = match (m.contact_kyr, s.contact_kyr) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                out.merged += 1;
            } else {
                merged.push(s);
            }
        }
        let mut dropped = Vec::new();
        merged.retain(|s| {
            let keep = s.down_m > 0 || self.mode[s.link as usize] == Mode::Closes;
            if !keep {
                dropped.push(*s);
            }
            keep
        });
        out.dropped = dropped.len();
        // The cells of a trench and their neighbours: a closing link there
        // is the same trench's band, not a new one.
        let mut near = vec![false; net.len()];
        for s in &merged {
            for c in [s.over as usize, s.under as usize] {
                near[c] = true;
                for &l in &net.at[c] {
                    near[net.across(l as usize, c).0] = true;
                }
            }
        }
        for (l, k) in net.links.iter().enumerate() {
            if k.diag || self.mode[l] != Mode::Closes {
                continue;
            }
            let (i, j) = (k.i as usize, k.j as usize);
            if near[i] || near[j] {
                continue;
            }
            let under = match (self.sinks(i), self.sinks(j)) {
                (None, None) => {
                    out.collisions += 1;
                    continue;
                }
                (Some(a), Some(b)) => {
                    if a >= b {
                        i
                    } else {
                        j
                    }
                }
                (Some(_), None) => i,
                (None, Some(_)) => j,
            };
            let over = if under == i { j } else { i };
            for c in [i, j] {
                near[c] = true;
            }
            merged.push(Slab {
                dip: wunit(wsub(net.x[under], net.x[over])),
                link: l as u32,
                over: over as u32,
                under: under as u32,
                km: k.face_km,
                down_m: 0,
                age_mm: 0,
                light_mm: 0,
                born_kyr: self.t_kyr,
                contact_kyr: None,
            });
            out.born += 1;
        }
        merged.sort_by_key(|s| s.link);
        self.slabs = merged;
        for s in dropped {
            for c in [s.over as usize, s.under as usize] {
                self.release(c);
            }
        }
        self.lay_slabs();
        out.slabs = self.slabs.len();
        out.closing = self
            .slabs
            .iter()
            .filter(|s| self.mode[s.link as usize] == Mode::Closes)
            .count();
        out
    }

    /// Cell `c`'s floor, m²: its area less what its continental crust
    /// would cover at a continent's thickness (the part that can go down).
    pub(crate) fn floor_m2(&self, c: usize) -> i64 {
        (self.area[c] - self.cont[c] / (i64::from(CONTINENT_THICK) * 100)).max(0)
    }

    /// The rigid model's start posed on the tissue (the hybrid plan's
    /// working start): each cell's floor at its age; the links between two
    /// plates damaged through (the start's edges); on each link of a
    /// start trench, a slab of the sinking plate's floor, hanging as deep
    /// as its plate is thick (the rigid start's new trench); the ridges'
    /// push and step 4's laws on.
    #[must_use]
    pub fn from_start(
        net: super::net::Net,
        start: &crate::history::StartPlates,
        setup: crate::tissue::Setup,
        s: &crate::history::Settings,
    ) -> Self {
        let scene = super::Scene {
            push: true,
            ..super::Scene::default()
        };
        let mut g = Self::new(net, setup, scene, s);
        // The start's mantle: the rigid model's young planet, hotter than
        // today's by its start's excess, cooling by its budget from the
        // start's date (step 5).
        g.set_mantle(super::Mantle {
            excess_mk: START_EXCESS_K * 1000,
            start_before_my: HISTORY_MY,
            cools: true,
        });
        let n = g.net.len();
        for i in 0..n {
            g.set_age(i, start.age_my[i].max(0));
        }
        let trench: std::collections::BTreeSet<(u8, u8)> = start.trenches.iter().copied().collect();
        let mut slabs = Vec::new();
        for (l, k) in g.net.links.iter().enumerate() {
            let (i, j) = (k.i as usize, k.j as usize);
            let (p, q) = (start.plate[i], start.plate[j]);
            if p == q {
                continue;
            }
            g.dmg[i] = DAMAGE_FULL * g.area[i];
            g.dmg[j] = DAMAGE_FULL * g.area[j];
            if k.diag || p == u8::MAX || q == u8::MAX {
                continue;
            }
            let under = if trench.contains(&(p, q)) {
                i
            } else if trench.contains(&(q, p)) {
                j
            } else {
                continue;
            };
            let over = if under == i { j } else { i };
            let age = start.age_my[under].max(0);
            let down = crate::history::rigid_laws::plate_m(age);
            slabs.push(Slab {
                dip: wunit(wsub(g.net.x[under], g.net.x[over])),
                link: l as u32,
                over: over as u32,
                under: under as u32,
                km: k.face_km,
                down_m: down,
                age_mm: age * down,
                light_mm: 0,
                born_kyr: 0,
                contact_kyr: None,
            });
        }
        g.slabs = slabs;
        g.subduction = true;
        g.lay_slabs();
        g
    }

    /// The area the ledger cannot account for, m² (0 when nothing is
    /// lost or made from nothing).
    #[must_use]
    pub fn area_error(&self) -> i128 {
        let l = &self.ledger;
        let w: i128 = self.wait.iter().map(|w| i128::from(w[0])).sum();
        self.area.iter().map(|&a| i128::from(a)).sum::<i128>() + w + l.area_out + l.area_short
            - l.area_new
            - l.area0
    }

    /// What waits at cell `c`'s trench joins it.
    pub(crate) fn release(&mut self, c: usize) {
        let w = std::mem::take(&mut self.wait[c]);
        self.area[c] += w[0];
        self.ocean[c] += w[1];
        self.cont[c] += w[2];
        self.agem[c] += w[3];
        self.dmg[c] += w[4];
    }

    /// The trenches move a cell where the floor of the cell they face has
    /// all gone down (the overriding plate takes its place), or where the
    /// overriding cell has all gone (the floor takes its place); how many
    /// moved.
    pub(crate) fn hop_slabs(&mut self) -> usize {
        let mut hopped = 0;
        for a in 0..self.slabs.len() {
            let s = self.slabs[a];
            let (o, u) = (s.over as usize, s.under as usize);
            // A jammed trench: the dipping cell is not gone but nothing of
            // it can go down any more (its light crust stays), so what
            // waits to cross it meets its crust there (and shortens with
            // it, as any closing).
            if self.area[u] * 1000 >= self.net.area_m2[u]
                && self.floor_m2(u) == 0
                && self.wait[u][0] > 0
            {
                self.release(u);
                continue;
            }
            let gone = |c: usize| self.area[c] * 1000 < self.net.area_m2[c];
            let (from, ahead) = if gone(u) && self.wait[u][0] > 0 {
                (u, true)
            } else if gone(o) && self.wait[o][0] > 0 {
                (o, false)
            } else {
                continue;
            };
            // The link beyond, facing the dip (ahead) or against it.
            let net = &self.net;
            let other = if ahead { o } else { u };
            let mut best: Option<(i128, usize, usize)> = None;
            for &l in &net.at[from] {
                let l = l as usize;
                if net.links[l].diag {
                    continue;
                }
                let (c, v) = net.across(l, from);
                if c == other {
                    continue;
                }
                let along = wdot(v, s.dip) * 1000 / i128::from(wnorm(v).max(1));
                let key = if ahead { along } else { -along };
                if best.is_none_or(|b| key > b.0) {
                    best = Some((key, l, c));
                }
            }
            let km_of = |l: usize| net.links[l].face_km;
            let Some((key, l, c)) = best else { continue };
            if key <= 0 {
                continue;
            }
            let km = km_of(l);
            self.release(from);
            let t = &mut self.slabs[a];
            t.link = l as u32;
            t.km = km;
            if ahead {
                t.over = from as u32;
                t.under = c as u32;
            } else {
                t.under = from as u32;
                t.over = c as u32;
            }
            hopped += 1;
        }
        if hopped > 0 {
            self.lay_slabs();
        }
        hopped
    }

    /// The dipping cells' slab rows, from the slabs: each its trench's
    /// length, its place along the chain of slabs that touch, and its own
    /// hang (age and length gone down).
    fn lay_slabs(&mut self) {
        let mut on = vec![false; self.net.links.len()];
        for s in &self.slabs {
            on[s.link as usize] = true;
        }
        self.on_slab = on;
        let net = &self.net;
        let m = self.slabs.len();
        // Slabs touch when their cells are the same or neighbours.
        let mut by_cell: HashMap<u32, Vec<usize>> = HashMap::new();
        for (a, s) in self.slabs.iter().enumerate() {
            by_cell.entry(s.over).or_default().push(a);
            by_cell.entry(s.under).or_default().push(a);
        }
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); m];
        for (a, s) in self.slabs.iter().enumerate() {
            let mut cells = vec![s.over as usize, s.under as usize];
            for c in [s.over as usize, s.under as usize] {
                cells.extend(net.at[c].iter().map(|&l| net.across(l as usize, c).0));
            }
            cells.sort_unstable();
            cells.dedup();
            for c in cells {
                if let Some(v) = by_cell.get(&(c as u32)) {
                    next[a].extend(v.iter().copied().filter(|&b| b != a));
                }
            }
            next[a].sort_unstable();
            next[a].dedup();
        }
        // Km along the chain from a slab, over the chain.
        let walk = |from: usize| -> Vec<i64> {
            let mut d = vec![i64::MAX; m];
            d[from] = 0;
            let mut queue = std::collections::VecDeque::from([from]);
            while let Some(a) = queue.pop_front() {
                for &b in &next[a] {
                    if d[b] == i64::MAX {
                        d[b] = d[a] + i64::midpoint(self.slabs[a].km, self.slabs[b].km);
                        queue.push_back(b);
                    }
                }
            }
            d
        };
        let mut seen = vec![false; m];
        let mut edges = vec![[0_i64; 2]; m];
        for a in 0..m {
            if seen[a] {
                continue;
            }
            let d0 = walk(a);
            let chain: Vec<usize> = (0..m).filter(|&b| d0[b] != i64::MAX).collect();
            let far = |d: &[i64]| *chain.iter().max_by_key(|&&b| (d[b], b)).expect("a chain");
            let e1 = far(&d0);
            let d1 = walk(e1);
            let e2 = far(&d1);
            let d2 = walk(e2);
            for &b in &chain {
                seen[b] = true;
                let half = self.slabs[b].km / 2;
                edges[b] = [d1[b] + half, d2[b] + half];
            }
        }
        self.scene.trench = self
            .slabs
            .iter()
            .zip(&edges)
            .map(|(s, &e)| {
                let u = s.under as usize;
                let into = net.lower(u, s.dip.map(|q| -q));
                let n = i128::from(isqrt(into)).max(1);
                let ppm = into.map(|q| (i128::from(q) * 1_000_000 / n) as i64);
                Trench {
                    cell: s.under,
                    km: s.km,
                    edges_km: e,
                    into: ppm,
                    turn: [-ppm[1], ppm[0]],
                    hang: Some([
                        if s.down_m > 0 {
                            s.age_my()
                        } else {
                            self.age_my(u)
                        },
                        s.down_km(),
                        s.light_mm,
                    ]),
                    rider: Some(s.over),
                }
            })
            .collect();
    }

    /// Whether slab `s`, held up by the crust it took in since its
    /// contact, has necked through by `t_kyr`: the rigid model's clock
    /// (van Hunen and Allen 2011: some 10 My for a young slab, 20 to 25
    /// for an old one, by its plate's thickness), under today's mantle.
    /// The truer law, the slab thinning by creep under its hanging weight
    /// (Schmalholz 2011), rests on a slab viscosity the tissue cannot
    /// know (10²² to 10²⁴ Pa s: 2 to 200 My): kept for later.
    fn necked(s: &Slab, t_kyr: i64) -> bool {
        s.contact_kyr
            .is_some_and(|c| t_kyr - c >= breaks_ticks(s.age_my(), 1000))
    }

    /// The slabs break off where their crust has held them up long enough, and the tears
    /// from there run along the slabs they touch over `dt` thousands of
    /// years, breaking each they pass, until a slab sinking freely (no
    /// crust taken in) that pulls more than the dipping plate holds in
    /// sliding (Govers and Wortel 2005): the plate tears there (STEP),
    /// its front cell damaged through. A broken slab's link is no longer
    /// a slab; its two cells are damaged through (the suture, to heal).
    /// The slabs broken and the plates torn.
    pub(crate) fn break_slabs(&mut self, dt: i64) -> (usize, usize) {
        let mut gone: Vec<usize> = (0..self.slabs.len())
            .filter(|&a| Self::necked(&self.slabs[a], self.t_kyr))
            .collect();
        let mut tears = std::mem::take(&mut self.tears);
        for t in &mut tears {
            t.reach_m += TEAR_M_KYR * dt;
        }
        for &a in &gone {
            tears.push(Tear {
                cell: self.slabs[a].under,
                reach_m: 0,
            });
        }
        let mut steps = 0;
        let mut broke = vec![false; self.slabs.len()];
        for &a in &gone {
            broke[a] = true;
        }
        let net = &self.net;
        let mut out = Vec::new();
        let mut at = 0;
        while at < tears.len() {
            let t = tears[at];
            at += 1;
            let c = t.cell as usize;
            let mut near = vec![c];
            near.extend(net.at[c].iter().map(|&l| net.across(l as usize, c).0));
            let next: Vec<usize> = (0..self.slabs.len())
                .filter(|&b| {
                    !broke[b]
                        && (near.contains(&(self.slabs[b].under as usize))
                            || near.contains(&(self.slabs[b].over as usize)))
                })
                .collect();
            if next.is_empty() {
                continue; // the slab's end: the tear stops
            }
            let mut waits = false;
            for b in next {
                let sl = self.slabs[b];
                let u = sl.under as usize;
                // The dipping plate between the front and this slab.
                let plate = net.at[c]
                    .iter()
                    .map(|&l| l as usize)
                    .find(|&l| net.across(l, c).0 == u)
                    .map(|l| self.intact_slide(l));
                let pull = i128::from(self.full)
                    * i128::from(held_net(
                        self.whole,
                        sl.age_my(),
                        sl.down_km(),
                        sl.light_mm,
                        self.excess_k(),
                    ))
                    / 1000
                    * i128::from(sl.km);
                if sl.light_mm == 0 && plate.is_some_and(|p| pull > i128::from(p)) {
                    self.dmg[c] = DAMAGE_FULL * self.area[c];
                    steps += 1;
                    continue;
                }
                if t.reach_m < sl.km * 1000 {
                    waits = true;
                    continue;
                }
                broke[b] = true;
                gone.push(b);
                tears.push(Tear {
                    cell: sl.under,
                    reach_m: t.reach_m - sl.km * 1000,
                });
            }
            if waits {
                out.push(t);
            }
        }
        self.tears = out;
        let broken = gone.len();
        if broken > 0 {
            gone.sort_unstable();
            for &a in gone.iter().rev() {
                let sl = self.slabs.remove(a);
                for c in [sl.over as usize, sl.under as usize] {
                    self.release(c);
                    self.dmg[c] = DAMAGE_FULL * self.area[c];
                }
            }
            self.lay_slabs();
        }
        (broken, steps)
    }

    /// The area cell `under` pushes down across slab `s`'s link this
    /// step, m², from the overriding and dipping cells' motions (`rot`, as
    /// the flux reads them) over `dt` thousands of years.
    pub(crate) fn pushed_down(&self, s: &Slab, rot: &[W], dt: i64) -> i64 {
        let k = &self.net.links[s.link as usize];
        let (o, u) = (s.over as usize, s.under as usize);
        let r = wsub(rot[u], rot[o]);
        // Positive from i to j; the convergence carries `u` toward `o`.
        let sw = (wdot(r, k.flux) * i128::from(RADIUS_KM) * i128::from(dt)
            / (i128::from(GS) * i128::from(super::VS))) as i64;
        let toward = if u == k.i as usize { sw } else { -sw };
        toward.max(0)
    }
}

fn isqrt(v: [i64; 2]) -> i64 {
    super::isqrt2(v[0], v[1])
}

#[cfg(test)]
fn st_err(g: &Globe) -> i128 {
    let l = &g.ledger;
    let w: i128 = g.wait.iter().map(|w| i128::from(w[0])).sum();
    g.area.iter().map(|&a| i128::from(a)).sum::<i128>() + w + l.area_out + l.area_short
        - l.area_new
        - l.area0
}

#[cfg(test)]
mod tests {
    use super::super::{Scene, blocks::Hybrid, net::Net, own_terms};
    use super::*;
    use crate::history::Settings;
    use crate::tissue::{Drive, Setup, VS};

    /// The plan's small test of step 4: an overriding continent driven at 30 mm a year toward old floor held still, a weak
    /// band between them; the trench born there must follow the
    /// overriding plate cell after cell for 20 cells, its slab kept (the
    /// length gone down within 5 % of what the floor lost to it), its
    /// dipping side kept everywhere, its band steady.
    #[test]
    fn a_retreating_trench_keeps_its_slab() {
        let (cols, rows, edge) = (46_usize, 8_usize, 20_usize);
        let s = Settings::default();
        let pull = Drive {
            pull: true,
            angle_deg: 0,
        };
        let mut g = Globe::new(
            Net::plane(cols, rows, true),
            Setup::default(),
            Scene::default(),
            &s,
        );
        for i in 0..g.net.len() {
            let c = i % cols;
            g.set_age(i, if c < edge { 10 } else { 80 });
            if c < edge {
                g.set_continent(i);
            }
        }
        // The trench laid by the scene: a slab of 100 km of the old floor
        // on each row's link from the continent to the floor (the test is
        // that it follows; a trench born on its own is the next test).
        let first: i64 = 100_000;
        g.slabs = (0..g.net.links.len())
            .filter(|&l| {
                let k = &g.net.links[l];
                !k.diag && k.i as usize % cols + 1 == edge && k.j as usize % cols == edge
            })
            .map(|l| {
                let k = g.net.links[l];
                Slab {
                    dip: wunit(wsub(g.net.x[k.j as usize], g.net.x[k.i as usize])),
                    link: l as u32,
                    over: k.i,
                    under: k.j,
                    km: k.face_km,
                    down_m: first,
                    age_mm: 80 * first,
                    light_mm: 0,
                    born_kyr: 0,
                    contact_kyr: None,
                }
            })
            .collect();
        g.lay_slabs();
        // The overriding plate's drive: its drag at 30 mm a year, and the
        // weak band's hold against closing at that speed, shared.
        let k0 = g.coeffs(&s, pull);
        let band: i64 = (0..g.net.links.len())
            .filter(|&l| {
                let k = &g.net.links[l];
                !k.diag && k.i as usize % cols + 1 == edge && k.j as usize % cols == edge
            })
            .map(|l| g.link_strength_at(l, 30_000).close)
            .sum();
        // The drive follows the continent (the project lead's rule for the
        // transport, 2 December): each continental cell, wherever it is
        // now, gets its drag at 30 mm a year and its share of the band.
        let (d0, l0, v0) = (k0.drag0[0], k0.lin[0], g.v0);
        let drive = move |g: &mut Globe| {
            let n = g.net.len();
            let land = (0..n).filter(|&i| g.continental(i)).count().max(1) as i64;
            let (_, f, _) = own_terms(d0, l0, v0, 30_000 * VS, 0);
            g.scene.force = (0..n)
                .map(|i| {
                    if g.continental(i) {
                        [f[0] / VS + band / land, f[1] / VS]
                    } else {
                        [0, 0]
                    }
                })
                .collect();
        };
        drive(&mut g);
        g.subduction = true;
        let mut h = Hybrid::new(g, 5_000);
        let mut was: Option<Vec<(usize, usize)>> = None;
        let (mut worst_jaccard, mut wrong_side, mut moved_km) = (1000_i64, 0_usize, 0_i64);
        let (mut worst_spread, mut rows_missing) = (0_usize, 0_usize);
        let mut lines = Vec::new();
        let mut hops = 0;
        while moved_km < 20 * crate::tissue::CELL_KM && h.t_kyr() < 200_000 {
            drive(&mut h.globe);
            let st = h.step(&s, pull, 1000);
            let g = &h.globe;
            moved_km += g.velocity(0)[0] * st.log.dt_kyr / 1_000_000;
            hops += g.trenches.hopped;
            for sl in &g.slabs {
                if sl.over as usize % cols >= sl.under as usize % cols {
                    wrong_side += 1;
                }
            }
            // A trench that hopped at this step points at a link the step
            // classified before the hop; the next step weighs it again.
            if st.evaluated && g.trenches.hopped == 0 {
                let now: Vec<(usize, usize)> = g
                    .slabs
                    .iter()
                    .filter(|sl| g.mode[sl.link as usize] == Mode::Closes)
                    .map(|sl| (sl.over as usize / cols, sl.over as usize % cols))
                    .collect();
                // One trench: every row closing, its columns within a cell
                // (a row hops when its own floor is gone, at most a step
                // after its neighbours).
                let cs = now.iter().map(|x| x.1);
                let spread = cs.clone().max().unwrap_or(0) - cs.min().unwrap_or(0);
                worst_spread = worst_spread.max(spread);
                rows_missing = rows_missing.max(rows - now.len().min(rows));
                if let Some(b) = &was {
                    let best = (0..4)
                        .map(|shift| {
                            let moved: Vec<(usize, usize)> =
                                b.iter().map(|&(r, c)| (r, c + shift)).collect();
                            let inter = now.iter().filter(|x| moved.contains(x)).count();
                            let union = now.len() + moved.len() - inter;
                            (inter * 1000 / union.max(1)) as i64
                        })
                        .max()
                        .unwrap_or(0);
                    if best < 900 {
                        println!(
                            "   band at {} My: {best}‰, was {b:?}, now {now:?}",
                            h.t_kyr() / 1000
                        );
                    }
                    worst_jaccard = worst_jaccard.min(best);
                }
                was = Some(now);
            }
            if h.t_kyr() == 61_000 {
                let short = (g.ledger.area_short
                    / i128::from(rows as i64 * crate::tissue::CELL_KM * 1000))
                    as i64;
                lines.push(format!(
                    "      at 61 My: lost to closing {} km",
                    short / 1000
                ));
            }
            let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
            let down: i64 = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
            let lost = (g.ledger.area_out / i128::from(rows as i64 * crate::tissue::CELL_KM * 1000))
                as i64;
            lines.push(format!(
                "{:>3} My{}: {} slabs ({} closing, {} born, {} merged, {} dropped, {} hopped), trench at col {:?}, slab {} km, floor lost {} km, overriding moved {} km, vmax {}",
                h.t_kyr() / 1000,
                if st.evaluated { "*" } else { " " },
                g.trenches.slabs,
                g.trenches.closing,
                g.trenches.born,
                g.trenches.merged,
                g.trenches.dropped,
                g.trenches.hopped,
                g.slabs.iter().map(|sl| sl.over as usize % cols).min(),
                down / 1000,
                lost / 1000,
                moved_km,
                st.log.vmax
            ));
            if std::env::var_os("TRENCH_TRACE").is_some() {
                println!("{}", lines.last().expect("a line"));
            }
            if g.trenches.hopped > 0 || h.t_kyr() == 1000 {
                let sl = g.slabs[0];
                let o = sl.over as usize;
                let back = g.net.at[o]
                    .iter()
                    .map(|&l| l as usize)
                    .find(|&l| g.net.across(l, o).0 + 1 == o)
                    .expect("a link back");
                lines.push(format!(
                    "      strengths: slab link close {} (damage {}), link behind close {} (damage {})",
                    g.link_strength_at(sl.link as usize, 30_000).close,
                    g.link_damage(sl.link as usize),
                    g.link_strength_at(back, 30_000).close,
                    g.link_damage(back)
                ));
            }
            if st.evaluated {
                let cl: Vec<(usize, usize, bool, bool)> = (0..g.net.links.len())
                    .filter(|&l| g.mode[l] != Mode::Holds && !g.net.links[l].diag)
                    .map(|l| {
                        let k = &g.net.links[l];
                        (
                            k.i as usize % cols,
                            k.j as usize % cols,
                            g.mode[l] == Mode::Closes,
                            g.light(k.j as usize),
                        )
                    })
                    .take(4)
                    .collect();
                lines.push(format!(
                    "      yielding {cl:?}, collisions {}",
                    g.trenches.collisions
                ));
            }
        }
        for l in &lines {
            println!("{l}");
        }
        for sl in h.globe.slabs.iter().take(3) {
            println!(
                "slab over {} ({},{}), under {} ({},{}), link {} ({}-{}), down {} m, wait at under {:?}, area under {}",
                sl.over,
                sl.over as usize / cols,
                sl.over as usize % cols,
                sl.under,
                sl.under as usize / cols,
                sl.under as usize % cols,
                sl.link,
                h.globe.net.links[sl.link as usize].i,
                h.globe.net.links[sl.link as usize].j,
                sl.down_m,
                h.globe.wait[sl.under as usize],
                h.globe.area[sl.under as usize]
            );
        }
        let g = &h.globe;
        let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
        let down = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
        let lost =
            (g.ledger.area_out / i128::from(rows as i64 * crate::tissue::CELL_KM * 1000)) as i64;
        println!(
            "slab {down} m, floor lost {lost} m, wrong side {wrong_side}, worst band Jaccard {worst_jaccard}‰, moved {moved_km} km, {hops} hops, area error {}",
            st_err(g)
        );
        let short =
            (g.ledger.area_short / i128::from(rows as i64 * crate::tissue::CELL_KM * 1000)) as i64;
        println!("lost to closing (not gone down) {short} m");
        let land: i64 = (0..g.net.len())
            .filter(|&i| g.continental(i))
            .map(|i| g.area[i] + g.wait[i][0])
            .sum();
        let thick: i64 = (0..g.net.len())
            .filter(|&i| g.continental(i))
            .map(|i| g.cont[i] / g.area[i].max(1))
            .max()
            .unwrap_or(0);
        let sea: i64 = (0..g.net.len())
            .filter(|&i| !g.continental(i))
            .map(|i| g.area[i] + g.wait[i][0])
            .sum();
        let short_sea: i64 = (0..g.net.len())
            .filter(|&i| !g.continental(i) && i % cols < edge + 20)
            .count() as i64;
        println!(
            "floor: {} km² ({} at the start), {} km² made new, cells of floor {short_sea}",
            sea / 1_000_000,
            ((cols - edge) * rows) as i64 * g.net.area_m2[0] / 1_000_000,
            g.ledger.area_new / 1_000_000
        );
        println!(
            "continent: {} km² ({} at the start), thickest crust {thick} m",
            land / 1_000_000,
            (edge * rows) as i64 * g.net.area_m2[0] / 1_000_000
        );
        assert!(
            moved_km >= 20 * crate::tissue::CELL_KM,
            "the plate moved {moved_km} km"
        );
        assert!(
            (down - first - lost).abs() * 20 <= lost,
            "slab {down} m ({first} laid), floor lost {lost} m"
        );
        assert_eq!(wrong_side, 0);
        println!(
            "band: worst Jaccard {worst_jaccard}‰, widest {worst_spread} cells, rows missing {rows_missing}"
        );
        assert!(
            worst_spread <= 1 && rows_missing == 0,
            "band {worst_spread} cells wide, {rows_missing} rows missing"
        );
    }

    /// One run of the ocean-ocean test: what it read and its checks.
    struct Pushed {
        lines: Vec<String>,
        wrong_side: usize,
        area_err: i128,
        down_m: i64,
        lost_m: i64,
        /// The slab's length when the push stopped, m.
        at_stop_m: i64,
        /// Slabs still closing at the end.
        closing: usize,
    }

    /// Old floor (80 Ma, west, free) pushed at `v_mm` a year for `push_kyr`
    /// toward younger floor (30 Ma, east, held) across a band damaged
    /// through; then left to itself until `end_kyr`. Nothing is laid: the
    /// trench must be born of the closing.
    fn pushed_oceans(v_mm: i64, push_kyr: i64, end_kyr: i64, rows: usize, wrap: bool) -> Pushed {
        let (cols, edge) = (46_usize, 23_usize);
        let s = Settings::default();
        let pull = Drive {
            pull: true,
            angle_deg: 0,
        };
        let mut g = Globe::new(
            Net::plane(cols, rows, wrap),
            Setup::default(),
            Scene::default(),
            &s,
        );
        for i in 0..g.net.len() {
            let c = i % cols;
            g.set_age(i, if c < edge { 80 } else { 30 });
            if c + 1 == edge || c == edge {
                g.set_damage(i, crate::tissue::DAMAGE_FULL);
            }
        }
        let band_links: Vec<usize> = (0..g.net.links.len())
            .filter(|&l| {
                let k = &g.net.links[l];
                !k.diag && k.i as usize % cols + 1 == edge && k.j as usize % cols == edge
            })
            .collect();
        let k0 = g.coeffs(&s, pull);
        let (d0, l0, v0) = (k0.drag0[0], k0.lin[0], g.v0);
        let v_um = v_mm * 1000;
        // The push: the force that moves the old plate (west of the
        // trench, or of the band before one is born) at `v_mm` against
        // what holds it at that speed (its drag, the band's or the
        // interface's hold, the slab's own brake: step 5), less the
        // slab's pull; shared by its cells.
        // Nothing once the push ends.
        let push_band = band_links.clone();
        let drive = move |g: &mut Globe, s: &Settings, on: bool| {
            let n = g.net.len();
            g.scene.force = vec![[0, 0]; n];
            if !on {
                return;
            }
            let west = g
                .slabs
                .iter()
                .map(|sl| sl.over as usize % cols)
                .min()
                .unwrap_or(edge);
            let cells = (0..n).filter(|&i| i % cols < west).count().max(1) as i64;
            let k = g.coeffs(s, pull);
            let hold: i64 = if g.slabs.is_empty() {
                push_band
                    .iter()
                    .map(|&l| g.link_strength_at(l, v_um).close)
                    .sum()
            } else {
                g.slabs
                    .iter()
                    .map(|sl| g.link_strength_at(sl.link as usize, v_um).close)
                    .sum()
            };
            // The slab's own brake and its whole pull on the sinking plate,
            // the pushed one; its hinge brake rides on the overriding
            // plate (step 5).
            let slab: i128 = k
                .slab
                .iter()
                .map(|r| i128::from(r.sink) * i128::from(v_um) - i128::from(r.pull[0]))
                .sum();
            let (_, f, _) = own_terms(d0, l0, v0, v_um * VS, 0);
            let rest = ((i128::from(hold) + slab).max(0) / i128::from(cells)) as i64;
            g.scene.force = (0..n)
                .map(|i| {
                    if i % cols < west {
                        [f[0] / VS + rest, f[1] / VS]
                    } else {
                        [0, 0]
                    }
                })
                .collect();
        };
        g.subduction = true;
        let mut h = Hybrid::new(g, 5_000);
        let (mut wrong_side, mut moved_km) = (0_usize, 0_i64);
        let mut born: Option<i64> = None;
        let mut at_stop_m = 0;
        let mut lines = vec![format!(
            "--- pushed at {v_mm} mm a year for {} My",
            push_kyr / 1000
        )];
        let per_row =
            |a: i128| (a / i128::from(rows as i64 * crate::tissue::CELL_KM * 1000)) as i64;
        while h.t_kyr() < end_kyr {
            let on = h.t_kyr() < push_kyr;
            drive(&mut h.globe, &s, on);
            let cap = if on {
                (push_kyr - h.t_kyr()).min(1000)
            } else {
                1000
            };
            let st = h.step(&s, pull, cap);
            let g = &h.globe;
            moved_km += g.velocity(0)[0] * st.log.dt_kyr / 1_000_000;
            for sl in &g.slabs {
                if sl.under as usize % cols >= sl.over as usize % cols {
                    wrong_side += 1;
                }
            }
            if born.is_none() && !g.slabs.is_empty() {
                born = Some(h.t_kyr());
            }
            if h.t_kyr() == push_kyr {
                let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
                at_stop_m = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
            }
            if h.t_kyr() % 1000 == 0 {
                let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
                let down = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
                let v = g.velocity(0)[0];
                lines.push(format!(
                    "{:>3} My{}: {} slabs ({} closing), trench col {:?}, slab {} km, floor lost {} km, closed {} km, west plate {} mm/yr, moved {} km",
                    h.t_kyr() / 1000,
                    if st.evaluated { "*" } else { " " },
                    g.trenches.slabs,
                    g.trenches.closing,
                    g.slabs.iter().map(|sl| sl.over as usize % cols).min(),
                    down / 1000,
                    per_row(g.ledger.area_out) / 1000,
                    per_row(g.ledger.area_short) / 1000,
                    v / 1000,
                    moved_km
                ));
            }
        }
        let g = &h.globe;
        let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
        let down_m = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
        let lost_m = per_row(g.ledger.area_out);
        lines.push(format!(
            "born at {:?} kyr, slab {down_m} m, floor lost {lost_m} m, wrong side {wrong_side}, area error {}",
            born,
            st_err(g)
        ));
        Pushed {
            lines,
            wrong_side,
            area_err: st_err(g),
            down_m,
            lost_m,
            at_stop_m,
            closing: g.trenches.closing,
        }
    }

    /// The plan's ocean-ocean test of step 4: old floor pushed at 10, 30
    /// and 60 mm a year for 5 My into younger floor, then let go for 20
    /// My, along a trench of 4,400 km (48 rows) and along a ring of 8
    /// rows (the wrapping sheet). The checks are the ledger's (nothing
    /// lost, the old side dipping, the slab as long as the floor gone
    /// down) and the plan's: the short slab (50 km) stops with its push.
    /// Whether a longer one goes on alone is read, not checked (some 100
    /// to 150 km of forced convergence before a slab sinks on its own,
    /// Hall et al. 2003, Gurnis et al. 2004).
    #[test]
    #[ignore = "six runs; read with --nocapture"]
    fn pushed_oceans_start_a_slab() {
        for (v, rows, wrap) in [
            (10, 48, false),
            (30, 48, false),
            (60, 48, false),
            (10, 8, true),
            (30, 8, true),
            (60, 8, true),
        ] {
            let p = pushed_oceans(v, 5_000, 25_000, rows, wrap);
            for l in &p.lines {
                println!("{l}");
            }
            assert_eq!(p.area_err, 0);
            assert_eq!(p.wrong_side, 0);
            assert!(
                (p.down_m - p.lost_m).abs() * 20 <= p.lost_m.max(1),
                "slab {} m, floor lost {} m",
                p.down_m,
                p.lost_m
            );
            if v == 10 {
                assert_eq!(p.closing, 0, "the short slab still closes");
                assert_eq!(p.down_m, p.at_stop_m, "the short slab went on");
            }
        }
    }

    /// The plan's collision test of step 4: an old slab laid on a trench
    /// of 4,400 km (48 rows), its plate free, led by the slab alone; a
    /// continent on the plate's northern half, its margin three cells
    /// from the trench at the north end and farther west southward. The checks are the ledger's (nothing lost, the old side
    /// dipping), the first break 10 to 25 My after its contact, a plate
    /// torn (STEP) where the tear meets the ocean's free slab; the tear's
    /// run and the crust's thickness are read.
    #[test]
    #[ignore = "a long run; read with --nocapture"]
    fn a_continent_breaks_its_slab_off() {
        let (cols, rows, edge) = (46_usize, 48_usize, 23_usize);
        let s = Settings::default();
        let pull = Drive {
            pull: true,
            angle_deg: 0,
        };
        let mut g = Globe::new(
            Net::plane(cols, rows, false),
            Setup::default(),
            Scene::default(),
            &s,
        );
        for i in 0..g.net.len() {
            let (r, c) = (i / cols, i % cols);
            g.set_age(i, if c < edge { 80 } else { 30 });
            // The margin oblique: a cell farther west every 4 rows, so the
            // contact runs south along the trench.
            if r < rows / 2 && (14 - r / 4..20 - r / 4).contains(&c) {
                g.set_continent(i);
            }
        }
        let first: i64 = 400_000;
        g.slabs = (0..g.net.links.len())
            .filter(|&l| {
                let k = &g.net.links[l];
                !k.diag && k.i as usize % cols + 1 == edge && k.j as usize % cols == edge
            })
            .map(|l| {
                let k = g.net.links[l];
                Slab {
                    dip: wunit(wsub(g.net.x[k.i as usize], g.net.x[k.j as usize])),
                    link: l as u32,
                    over: k.j,
                    under: k.i,
                    km: k.face_km,
                    down_m: first,
                    age_mm: 80 * first,
                    light_mm: 0,
                    born_kyr: 0,
                    contact_kyr: None,
                }
            })
            .collect();
        g.lay_slabs();
        g.scene.force = vec![[0, 0]; g.net.len()];
        g.subduction = true;
        let mut h = Hybrid::new(g, 5_000);
        let mut last_my = -1;
        let row_of = |sl: &Slab| sl.over as usize / cols;
        let (mut contact, mut broken) = (vec![None; rows], vec![None; rows]);
        let (mut wrong_side, mut steps, mut reborn) = (0_usize, 0_usize, 0_usize);
        while h.t_kyr() < 80_000 {
            let st = h.step(&s, pull, 1000);
            let t = h.t_kyr();
            let g = &h.globe;
            steps += g.trenches.steps;
            reborn += g.trenches.born;
            let mut here = vec![false; rows];
            for sl in &g.slabs {
                // A slab born later may dip the other way (the overriding
                // plate's floor under the continent: a reversal).
                if sl.born_kyr == 0 && sl.under as usize % cols >= sl.over as usize % cols {
                    wrong_side += 1;
                }
                if sl.born_kyr > 0 {
                    continue;
                }
                let r = row_of(sl);
                here[r] = true;
                if sl.light_mm > 0 && contact[r].is_none() {
                    contact[r] = Some(t);
                }
            }
            for r in 0..rows {
                if !here[r] && broken[r].is_none() {
                    broken[r] = Some(t);
                }
            }
            if t / 1000 != last_my {
                last_my = t / 1000;
                let v = |r: usize| g.velocity(r * cols + 5)[0] / 1000;
                let thick = (0..g.net.len())
                    .filter(|&i| g.continental(i))
                    .map(|i| g.cont[i] / g.area[i].max(1))
                    .max()
                    .unwrap_or(0);
                let light: Vec<i64> = [5, 20, 30, 40]
                    .iter()
                    .map(|&r| {
                        g.slabs
                            .iter()
                            .find(|sl| row_of(sl) == r)
                            .map_or(-1, |sl| sl.light_mm / 1_000_000)
                    })
                    .collect();
                println!(
                    "{:>3} My{}: {} slabs, broken {}, tears {}, STEP {steps}, born {reborn}, plate north {} south {} mm/yr, crust in (km², rows 5/20/30/40) {light:?}, thickest crust {} km, dt {} kyr, vmax {}",
                    t / 1000,
                    if st.evaluated { "*" } else { " " },
                    g.slabs.len(),
                    broken.iter().filter(|b| b.is_some()).count(),
                    g.tears.len(),
                    v(10),
                    v(40),
                    thick / 1000,
                    st.log.dt_kyr,
                    st.log.vmax
                );
            }
        }
        let my = |x: Option<i64>| x.map_or("-".to_string(), |t| format!("{}", t / 1000));
        // Each row's own clock, from its contact (the slab's age then).
        let clock = |r: usize| contact[r].map(|c| c + breaks_ticks(80 + c / 1000, 1000));
        for r in (0..rows).filter(|&r| r % 4 == 0 || broken[r].is_some()) {
            println!(
                "row {r:>2}: contact {} My, own clock {} My, broken {} My{}",
                my(contact[r]),
                my(clock(r)),
                my(broken[r]),
                if broken[r] < clock(r) || clock(r).is_none() && broken[r].is_some() {
                    " (torn)"
                } else {
                    ""
                }
            );
        }
        // The tear's run: rows broken before their own clock, km over My
        // from the first row broken.
        if let Some(first) = (0..rows).filter_map(|r| broken[r].map(|b| (b, r))).min() {
            let torn: Vec<(i64, usize)> = (0..rows)
                .filter_map(|r| broken[r].map(|b| (b, r)))
                .filter(|&(b, r)| b > first.0 && clock(r).is_none_or(|c| b < c))
                .collect();
            if let Some(&(b, r)) = torn.iter().max() {
                let km = (r as i64 - first.1 as i64).abs() * crate::tissue::CELL_KM;
                println!(
                    "tear: {} rows torn, {km} km in {} kyr from row {} to row {r}: {} km/My",
                    torn.len(),
                    b - first.0,
                    first.1,
                    km * 1000 / (b - first.0).max(1)
                );
            }
        }
        let thick = (0..h.globe.net.len())
            .filter(|&i| h.globe.continental(i))
            .map(|i| h.globe.cont[i] / h.globe.area[i].max(1))
            .max()
            .unwrap_or(0);
        println!("thickest crust at the end {} km", thick / 1000);
        let (first_break, first_row) = (0..rows)
            .filter_map(|r| broken[r].map(|b| (b, r)))
            .min()
            .expect("a slab broke off");
        let since = first_break - contact[first_row].expect("its contact");
        assert!(
            (10_000..=25_000).contains(&since),
            "the first break {since} kyr after its contact"
        );
        assert!(steps >= 1, "no plate torn at the collision's end");
        let g = &h.globe;
        for sl in g.slabs.iter().filter(|sl| row_of(sl) % 8 == 5) {
            println!(
                "row {}: slab {} km of {} My, weighs {} kg/m, its crust holds {} kg/m ({} km² pushed in)",
                row_of(sl),
                sl.down_km(),
                sl.age_my(),
                slab_kg_m(sl.age_my(), sl.down_km().min(SLAB_FULL_KM), 0),
                (OCEAN_KG - CONTINENT_KG) * sl.light_mm,
                sl.light_mm / 1_000_000
            );
        }
        println!(
            "wrong side {wrong_side}, STEP {steps}, area error {}",
            st_err(g)
        );
        assert_eq!(st_err(g), 0);
        assert_eq!(wrong_side, 0);
    }

    /// The start's test of step 5: old floor (80 Ma, west, free) with a
    /// slab laid as deep as its plate is thick (the rigid start's new
    /// trench) on a trench of 4,400 km (48 rows) against younger floor
    /// held at the east edge; nothing pushes. Whether the plate starts is
    /// read (its speed each My), with the ledger's checks.
    #[test]
    #[ignore = "a run; read with --nocapture"]
    fn a_plate_thick_slab_starts_or_not() {
        // Today's mantle, then the start's (the rigid model's young
        // planet's excess). Its budget does not run: it is the whole
        // planet's, and this sheet is a small part of one.
        for mantle in [
            super::super::Mantle::default(),
            super::super::Mantle {
                excess_mk: START_EXCESS_K * 1000,
                start_before_my: HISTORY_MY,
                cools: false,
            },
        ] {
            println!(
                "--- mantle {} K hotter than today's",
                mantle.excess_mk / 1000
            );
            starts_or_not(mantle);
        }
    }

    fn starts_or_not(mantle: super::super::Mantle) {
        let (cols, rows, edge) = (46_usize, 48_usize, 23_usize);
        let s = Settings::default();
        let pull = Drive {
            pull: true,
            angle_deg: 0,
        };
        let mut g = Globe::new(
            Net::plane(cols, rows, false),
            Setup::default(),
            Scene::default(),
            &s,
        );
        for i in 0..g.net.len() {
            g.set_age(i, if i % cols < edge { 80 } else { 30 });
        }
        let first = crate::history::rigid_laws::plate_m(80);
        g.slabs = (0..g.net.links.len())
            .filter(|&l| {
                let k = &g.net.links[l];
                !k.diag && k.i as usize % cols + 1 == edge && k.j as usize % cols == edge
            })
            .map(|l| {
                let k = g.net.links[l];
                Slab {
                    dip: wunit(wsub(g.net.x[k.i as usize], g.net.x[k.j as usize])),
                    link: l as u32,
                    over: k.j,
                    under: k.i,
                    km: k.face_km,
                    down_m: first,
                    age_mm: 80 * first,
                    light_mm: 0,
                    born_kyr: 0,
                    contact_kyr: None,
                }
            })
            .collect();
        g.set_mantle(mantle);
        g.lay_slabs();
        g.scene.force = vec![[0, 0]; g.net.len()];
        g.subduction = true;
        let mut h = Hybrid::new(g, 5_000);
        let mut last = -1;
        println!("slab laid {} km", first / 1000);
        while h.t_kyr() < 30_000 {
            let st = h.step(&s, pull, 1000);
            let g = &h.globe;
            if h.t_kyr() / 1000 != last {
                last = h.t_kyr() / 1000;
                let km: i64 = g.slabs.iter().map(|sl| sl.km).sum();
                let down = g.slabs.iter().map(|sl| sl.down_m * sl.km).sum::<i64>() / km.max(1);
                println!(
                    "{:>3} My{}: plate {} mm/yr, slab {} km, {} closing, mantle +{} K",
                    last,
                    if st.evaluated { "*" } else { " " },
                    g.velocity(24 * cols + 5)[0] / 1000,
                    down / 1000,
                    g.trenches.closing,
                    g.excess_k()
                );
            }
        }
        assert_eq!(h.globe.area_error(), 0);
    }
}
