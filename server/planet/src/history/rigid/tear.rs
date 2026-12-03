//! A slab's tear (step R3 of the rigid plan, 3 December 2026; carried
//! from the archived tissue's `break_slabs`).
//!
//! After a collision a slab held up by the crust it swallowed necks and
//! breaks off at one place first ([`super::events`]'s clock, 10 to 25 My
//! after the contact). From there the tear runs along the slab, roughly
//! horizontally, at 100 to 150 km a My (van Hunen and Allen 2011, EPSL
//! 302: 3-D models): the slab's weight left hanging beside the break
//! loads the tear's tip. It runs on through collisions and through the
//! slabs of the same plate that sink beside them, and stops at the slab's
//! end, or before a slab that sinks freely (no light crust taken in) and
//! pulls more than the plate that sinks holds in sliding: there the plate
//! itself tears instead, along a fault that runs on with the trench (a
//! STEP, Govers and Wortel 2005), and its oceanic part goes on sinking.
//!
//! Behind the tear the slab no longer pulls: a collision's broken run is
//! a suture (a front), a trench's broken run a front.

use super::*;

/// The tear runs along a slab this fast, km a My (van Hunen and Allen
/// 2011: 100 to 150).
pub(crate) const TEAR_KM_MY: i64 = 125;

/// A tear's tip lives this long after the point behind it broke, My: a
/// tip that has not moved on by then has stopped (it stood before a slab
/// it could not tear). Decided by us: it keeps an old suture from tearing
/// a slab born beside it long after.
pub(crate) const TIP_LIVES_MY: i64 = 10;

/// A point of a slab, as the tear sees it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Pt {
    /// Ticks since its slab broke here (0: it has not).
    pub(crate) broken: u32,
    /// Ticks the tear has been running toward it from a broken
    /// neighbour.
    pub(crate) tear: u32,
    /// A slab sinking freely here that pulls more than its plate holds in
    /// sliding: the tear stops before it.
    pub(crate) stops: bool,
}

/// The tear over `ticks` (of [`TICKS_MY`] a My) on a slab's points and
/// their neighbours (`links[i]`: each neighbour and its distance, km):
/// the points it breaks, and the points it stopped before (a STEP), each
/// with the broken neighbour it stopped beside.
pub(crate) fn run(pts: &mut [Pt], links: &[Vec<(usize, i64)>], ticks: u32) -> TearStep {
    let lives = u32::try_from(TIP_LIVES_MY * TICKS_MY).unwrap_or(u32::MAX);
    let mut out = TearStep::default();
    // The tips: broken points whose break is young enough.
    let tip = |p: &Pt| p.broken > 0 && p.broken <= lives;
    let before: Vec<Pt> = pts.to_vec();
    for i in 0..pts.len() {
        if pts[i].broken > 0 {
            continue;
        }
        let near: Vec<(usize, i64)> = links[i]
            .iter()
            .copied()
            .filter(|&(j, _)| tip(&before[j]))
            .collect();
        let Some(&(from, km)) = near.iter().min_by_key(|n| n.1) else {
            pts[i].tear = 0;
            continue;
        };
        if pts[i].stops {
            out.stopped.push((i, from));
            continue;
        }
        pts[i].tear = pts[i].tear.saturating_add(ticks);
        if i64::from(pts[i].tear) * TEAR_KM_MY >= km * TICKS_MY {
            out.broke.push(i);
        }
    }
    for p in pts.iter_mut().filter(|p| p.broken > 0) {
        p.broken = p.broken.saturating_add(ticks);
    }
    for &i in &out.broke {
        pts[i].broken = 1;
        pts[i].tear = 0;
    }
    out
}

/// What a tear did in a step.
#[derive(Debug, Clone, Default)]
pub(crate) struct TearStep {
    pub(crate) broke: Vec<usize>,
    pub(crate) stopped: Vec<(usize, usize)>,
}

/// Whether the slab at `v` sinks freely and pulls more than its plate
/// holds in sliding (Govers and Wortel 2005): its net pull, ‰ of a whole
/// slab's, against the plate's fault friction down to its brittle depth
/// on the floor going down there, in the same ‰.
pub(crate) fn tears_its_plate(w: &Rigid, v: &Vx, erfinv: i64) -> bool {
    if v.crust_in > 0 || v.slab_km <= 0 {
        return false;
    }
    let pull = forces::held_net(w.s, v, w.excess_k());
    let age = i64::from(v.slab_age);
    let whole = forces::slab_kg_m(w.s.slab_age_my, SLAB_FULL_KM, 0).max(1);
    let holds = forces::shear_kg_m([(OCEAN, age), (OCEAN, age)], erfinv) * 1000 / whole;
    pull > holds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(n: usize, km: i64) -> Vec<Vec<(usize, i64)>> {
        (0..n)
            .map(|i| {
                let mut v = Vec::new();
                if i > 0 {
                    v.push((i - 1, km));
                }
                if i + 1 < n {
                    v.push((i + 1, km));
                }
                v
            })
            .collect()
    }

    /// A slab broken at one end tears along at 125 km a My: points 100
    /// km apart, the tear passes 1,000 km in 8 My, and stops before a
    /// slab that tears its plate instead (a STEP), whose point then waits.
    #[test]
    fn a_tear_runs_along_its_slab_and_stops_before_a_free_one() {
        let links = chain(16, 100);
        let mut pts = vec![Pt::default(); 16];
        pts[0].broken = 1;
        pts[12].stops = true;
        let tick = u32::try_from(TICKS_MY / 10).expect("ticks");
        let mut broke_at = [None; 16];
        let mut stopped = Vec::new();
        for k in 1..=200 {
            let r = run(&mut pts, &links, tick);
            for i in r.broke {
                broke_at[i] = Some(k);
            }
            stopped.extend(r.stopped);
        }
        // Tenths of a My: 100 km at 125 km a My is 0.8 My a point.
        assert_eq!(broke_at[1], Some(8));
        assert_eq!(broke_at[10], Some(80));
        assert_eq!(broke_at[11], Some(88));
        assert_eq!(broke_at[12], None);
        assert_eq!(broke_at[13], None);
        assert!(stopped.contains(&(12, 11)));
    }

    /// A tip that stood still past its life is no tip: an old suture does
    /// not tear a slab born beside it.
    #[test]
    fn an_old_break_tears_nothing() {
        let links = chain(3, 100);
        let mut pts = vec![Pt::default(); 3];
        pts[0].broken = u32::try_from(TIP_LIVES_MY * TICKS_MY).expect("ticks") + 1;
        let r = run(&mut pts, &links, 1_000);
        assert!(r.broke.is_empty() && r.stopped.is_empty());
        assert_eq!(pts[1].tear, 0);
    }
}
