//! Temporary probe (v26): cells on the wrong side of a line, at the end of a step.
use super::*;

/// The plate a cell should be by the nearest line within a cell and a
/// half, and the cell's plate is one of that line's two.
/// 0 right, 1 sinking floor behind a trench, 2 riding floor before it, 3 wrong side of a ridge.
fn kind(world: &World, q: usize) -> Option<u8> {
    let x = world.sphere.centre[q];
    let p = world.plate[q];
    let near: Vec<u8> = world.sphere.links[q]
        .iter()
        .flat_map(|&(m, _)| {
            std::iter::once(m as usize).chain(world.sphere.links[m as usize].iter().map(|l| l.0 as usize))
        })
        .map(|m| world.plate[m])
        .collect();
    let mut best: Option<(i64, u8)> = None;
    for h in &world.trenches.hinges {
        if h.over != p && h.under != p || !near.contains(&h.over) || !near.contains(&h.under) {
            continue;
        }
        let (along, across) = h.offsets(x);
        if along.abs() > (h.m / 2000).max(CELL_KM / 2) || across.abs() > 3 * CELL_KM / 2 {
            continue;
        }
        let right = if across < 0 { h.over } else { h.under };
        let d = along.abs() + across.abs();
        let k = if right == p || across.abs() <= CELL_KM / 2 { 0 } else if p == h.under { 1 } else { 2 };
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, k));
        }
    }
    for c in world.ridges.crests.iter().filter(|c| !c.step) {
        if c.a != p && c.b != p || !near.contains(&c.a) || !near.contains(&c.b) {
            continue;
        }
        let d = km_between(c.pos, x);
        if d > 3 * CELL_KM / 2 {
            continue;
        }
        let across = dot(sub(x, c.pos), c.normal) * RADIUS_KM / ONE;
        let right = if across > 0 { c.b } else { c.a };
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, if right == p || across.abs() <= CELL_KM / 2 { 0 } else { 3 }));
        }
    }
    best.map(|b| b.1)
}


pub(super) fn state(world: &World) {
    if std::env::var_os("SONDE").is_none() {
        return;
    }
    let mut k = [0_u32; 5];
    for q in 0..CELLS {
        match kind(world, q) {
            Some(x) => k[x as usize] += 1,
            None => k[4] += 1,
        }
    }
    eprintln!("ETAT {} {} {} {}", k[0], k[1], k[2], k[3]);
}
