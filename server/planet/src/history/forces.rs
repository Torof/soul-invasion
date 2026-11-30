//! The forces on the plates and their turns: slab pull, trench suction,
//! ridge push, the mantle's drag, the weight of a collision's pile; what the plates
//! do at their boundaries (`look`).

use super::*;

/// A suture's tensions are found in at most this many rounds over its
/// cells, and a cell that parts slower than this, µm a year, is held:
/// limits of the arithmetic.
const STITCH_ROUNDS: usize = 32;
const STITCH_SLIPS_UM: i64 = 100;

/// A slab younger than this, millions of years, is too light to pull.
pub const SLAB_YOUNG_MY: i64 = 10;
/// The most an old slab pulls, per mille of the pull at
/// [`Settings::slab_age_my`].
pub(super) const SLAB_MOST: i64 = 1_500;
/// A plate keeps this much of its last motion each step, per mille (the
/// rest comes from the forces of the step).
pub(super) const INERTIA: i64 = 400;
/// Convergence a trench needs to begin where no slab hangs yet, and
/// divergence a ridge needs, µm a year. A slab that hangs needs none: it
/// pulls by its weight, and is lost only where the plates part this fast.
pub(super) const FORCE_LEAST_UM: i64 = 2_000;

/// The section of a continent's crust, km² (its thickness times the
/// length of it gone under, for each km of front), whose buoyancy holds
/// a slab of full weight: crust of 2.8 in a mantle of 3.3 (the
/// densities of [`ISOSTASY_M`]) floats with 500 kg a m³; a section of
/// 14,000 km² of it on a slab dipping 45° pushes back 4.9 × 10¹³ N for
/// each m of trench, the pull of an old slab (Turcotte and Schubert,
/// *Geodynamics*, 6.21). That is 400 km of a whole crust, 700 km of a
/// margin stretched to 20 km: what the Earth's collisions swallowed
/// before their slabs broke off (India's thinned margin, some 10 to 25
/// My after the first contact; van Hunen and Allen 2011).
pub(super) const CRUST_FLOATS_KM2: i64 = 14_000;

/// How hard a slab of this age, millions of years, pulls, per mille of
/// the pull at `full_my`: the floor's weight in the mantle. A floor
/// younger than [`SLAB_YOUNG_MY`] is too light to pull.
pub(super) fn slab_weight(age: i64, full_my: i64) -> i64 {
    ((age - SLAB_YOUNG_MY) * 1000 / (full_my - SLAB_YOUNG_MY).max(1)).clamp(0, SLAB_MOST)
}

/// A cell where a force acts on its plate, the force's direction and its
/// weight, per mille.
pub(super) type Spot = (usize, u8, V3, i64);

/// A cell on a collision's front: its plate, the plate it meets, the
/// normal toward it, and how fast they close, µm a year.
pub(super) type Front = (usize, u8, u8, V3, i64);

/// A side of a cell on a collision's front, where two plates' continents
/// touch: the cell, its plate, the plate it meets, the normal toward it,
/// the weight of the pile there, ‰ ([`pile_weight`]), and whether the two
/// are in a collision (continents that had parted and met again: plates
/// a rift has cut and that press on each other again are held apart by
/// their pile, and stay two).
pub(super) type Pile = (usize, u8, u8, V3, i64, bool);

/// A side of a compressive front (version 23): a cell on an edge with no
/// trench, its plate, the plate across, the normal toward it, and what
/// the floor holds there ([`holds`], the weaker of its two sides).
pub(crate) type FrontSide = (usize, u8, u8, V3, i64);

/// A cell on a suture, the front of a collision that has closed: the
/// cell, its plate, the plate it is joined to, the normal toward it, and
/// what the section of crust that joins them there holds of a pull
/// ([`holds`], the weaker of its two sides).
pub(super) type Suture = (usize, u8, u8, V3, i64);

/// How hard thickened crust pushes back on the plates that thicken it, ‰
/// of the push of a crust twice a continent's thickness: a column of
/// crust `thick` (tenths of a km) stands higher and reaches deeper than
/// the plain continent beside it, and its weight pushes outward with the
/// difference of the squares of their thicknesses (the weight of a
/// column grows with its height, and so does the face it pushes on). To
/// shorten the crust further the plates must push harder than that.
pub(super) fn pile_weight(thick: i64) -> i64 {
    let whole = i64::from(CONTINENT_THICK);
    let more = (thick - whole).max(0);
    more * (2 * whole + more) * 1000 / (3 * whole * whole)
}

/// The piles between two plates: the pair, the torque their push puts on
/// the second (and, reversed, on the first), each side's place and
/// normal from the first toward the second, and whether the two are in
/// a collision.
type PileFront = ((usize, usize), V3, Vec<(V3, V3)>, bool);

/// The suture between two plates: the pair, and each of its cells'
/// place, normal from the first toward the second, and what the crust
/// holds there.
type Seam = ((usize, usize), Vec<(V3, V3, i64)>);

/// A suture under the forces of a step ([`stitch`]).
struct Stitch {
    /// The torque its crust puts on the first plate (and, reversed, on
    /// the second), in the torques' units.
    torque: V3,
    /// Whether the plates would part at one of its cells at least.
    pulled: bool,
    /// Whether one of its cells at least is pulled with all it holds
    /// and parts all the same: the suture tears there.
    torn: bool,
    /// The fastest its cells still close, µm a year.
    closes: i64,
    /// The tension over all its cells, and all they hold together.
    pull: (i64, i64),
    /// How fast its fastest cell would part with nothing to hold it,
    /// µm a year.
    opens: i64,
}

/// A suture the forces pulled on at a step (version 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pull {
    /// What became of it: [`SUTURE_ONE`] or one of the next two.
    pub what: u8,
    /// Its cells.
    pub cells: u32,
    /// What its cells hold, each, ‰ of what a cell of the strongest
    /// crust holds (the mean).
    pub holds: i64,
    /// The tension it would take to hold it wherever it is pulled, ‰ of
    /// what all its cells hold together (over 1000 with all cells
    /// pulled alike: it tears; a suture pulled at one end tears there
    /// under less).
    pub needs: i64,
    /// The drag the two plates share, in cells of ocean floor: about
    /// the size of the smaller one.
    pub shared: i64,
    /// How fast its fastest cell would part with nothing to hold it,
    /// µm a year.
    pub opens: i64,
}

/// What became of a suture under a pull ([`Pull::what`]): it held
/// and nothing closes along it, the two plates are one.
pub const SUTURE_ONE: u8 = 0;
/// See [`SUTURE_ONE`]: it held wherever it was pulled, and the front
/// goes on closing elsewhere.
pub const SUTURE_HINGE: u8 = 1;
/// See [`SUTURE_ONE`]: pulled with more than it holds at one cell at
/// least, it tears there.
pub const SUTURE_TORN: u8 = 2;

/// A suture held cell by cell (version 20). At each of its cells the
/// crust that joins the two plates pulls them together as hard as it
/// takes for them not to part there, up to what that cell holds
/// (`strongest` times its [`holds`](super::holds)), and never pushes:
/// against closing there is the pile. `w`: the turns the other forces
/// give the two plates; `rs`: their drags; `reach`: what each plate
/// really does of a turn (the mantle's drag, its last motion). The
/// tensions are found cell after cell, each on what the others leave
/// (a few rounds: they share the pull). A front whose one end would
/// open is held at that end, and its plates can only close about it,
/// as a door on its hinge: until version 20 the suture held or let go
/// whole, on the mean along the front, so a front that closed at one
/// end and opened faster at the other let go, and one that closed more
/// than it opened held nothing and opened at its end like scissors.
fn stitch(
    sides: &[(V3, V3, i64)],
    w: (V3, V3),
    rs: (i64, i64),
    strongest: i64,
    reach: (&dyn Fn(V3) -> V3, &dyn Fn(V3) -> V3),
) -> Stitch {
    let shared = i128::from(rs.0) * i128::from(rs.1) / i128::from((rs.0 + rs.1).max(1));
    let arm: Vec<V3> = sides.iter().map(|&(x, n, _)| cross(x, n)).collect();
    let mut pull = vec![0_i64; sides.len()];
    let mut torque = [0_i64; 3];
    // How fast the two part at a cell, µm a year, under a torque.
    let parting = |k: usize, tq: V3| {
        let wa = reach.0(add(w.0, tq.map(|v| v * 1000 / rs.0.max(1))));
        let wb = reach.1(sub(w.1, tq.map(|v| v * 1000 / rs.1.max(1))));
        -dot(
            sub(cross(wa, sides[k].0), cross(wb, sides[k].0)),
            sides[k].1,
        )
    };
    let opens = (0..sides.len())
        .map(|k| parting(k, torque))
        .max()
        .unwrap_or(0);
    let pulled = opens > 0;
    if pulled {
        for _ in 0..STITCH_ROUNDS {
            let mut moved = 0;
            for k in 0..sides.len() {
                let most = strongest * sides[k].2 / 100;
                let more = (i128::from(parting(k, torque)) * shared / 1000) as i64;
                let now = (pull[k] + more).clamp(0, most);
                moved = moved.max((now - pull[k]).abs() * 1000 / most.max(1));
                torque = add(torque, scale(arm[k], now - pull[k]));
                pull[k] = now;
            }
            if moved == 0 {
                break;
            }
        }
    }
    let mut torn = false;
    let mut closes = i64::MIN;
    for k in 0..sides.len() {
        let parts = parting(k, torque);
        torn |= parts > STITCH_SLIPS_UM && pull[k] >= strongest * sides[k].2 / 100;
        closes = closes.max(-parts);
    }
    Stitch {
        torque,
        pulled,
        torn,
        closes,
        pull: (
            pull.iter().sum(),
            sides.iter().map(|x| strongest * x.2 / 100).sum(),
        ),
        opens,
    }
}

/// How a pair of plates is held by the crust that still joins them: a
/// matrix on their relative turn.
type Hold = [[i128; 3]; 3];

/// Crust that still joins two plates a rift has cut (version 12): the
/// two plates, where it is, and how well it holds, ‰: what it would not
/// let through over what it would, shared among all the cells of its
/// trough (as the crust gives way along the trough, less and less holds).
/// It holds as well against closing: where two plates a rift has cut
/// press on each other, their crust meets as in any collision.
pub(super) type Bridge = (u8, u8, V3, i64);

/// The part of `v` tangent to the sphere at `x`.
pub(super) fn tangent(x: V3, v: V3) -> V3 {
    sub(v, scale(x, dot(v, x)))
}

/// The speed a plate reaches against a mantle whose drag grows with
/// speed: `u` the speed the forces alone would give against a plain drag,
/// `v0` the speed at which the drag has doubled, both µm a year.
pub(super) fn dragged(u: i64, v0: i64) -> i64 {
    if v0 <= 0 || u <= 0 {
        return u.max(0);
    }
    let root = (i128::from(v0) * i128::from(v0) + 4 * i128::from(u) * i128::from(v0))
        .cast_unsigned()
        .isqrt() as i64;
    (root - v0) / 2
}

/// The plates' turns at a step, and which plates move as one.
pub(super) struct Drive {
    /// Each plate's turn, µm a year about its pole (a vector along it).
    pub(super) omega: Vec<V3>,
    /// Each plate's group, named by its least id: plates whose continents
    /// have not parted move as one while the forces press them together.
    pub(super) group: [u8; MAXP],
    /// The pairs of plates a collision has made one: its pile holds all
    /// the forces press them together with, or (the third: true) its
    /// suture holds all they would part with; they turn as one.
    pub(super) locked: Vec<(u8, u8, bool)>,
    /// The sutures the forces pulled on at this step.
    pub(super) pulls: Vec<Pull>,
    /// The pairs of plates (the lower name first) whose compressive
    /// front the forces press harder than it holds: they go on
    /// closing against it.
    pub(super) overwhelmed: Vec<(u8, u8)>,
}

/// The forces at the plates' edges, read at the last step: the slabs
/// (on the plate that sinks), their suction (on the plate riding over
/// them), the ridges, and the collisions' piles.
#[derive(Clone, Copy)]
pub(super) struct Edges<'a> {
    pub(super) slab: &'a [Spot],
    pub(super) suction: &'a [Spot],
    pub(super) ridge: &'a [Spot],
    pub(super) piles: &'a [Pile],
    pub(super) sutures: &'a [Suture],
    pub(super) bridges: &'a [Bridge],
    /// The edges with no trench: compressive fronts where the forces
    /// press their two plates on each other.
    pub(super) fronts: &'a [FrontSide],
}

/// The plates' turns from the forces on them. Plates whose continents
/// touch and have not parted (`held`) are held together while the forces
/// press them together: a boundary inside a continent exists only once
/// it opens (the supercontinent breaks only by opening).
pub(super) fn drive(
    sphere: &Sphere,
    s: &Settings,
    plate: &[u8],
    rock: &[Rock],
    heat: &[i32],
    edges: Edges,
    prev: Option<&[V3]>,
    held: &[[bool; MAXP]],
) -> Drive {
    let mut torque = vec![[0_i64; 3]; MAXP];
    let mut cells = [0_i64; MAXP];
    let mut cont = [0_i64; MAXP];
    let (cell_tq, edge_tq) = torques(sphere, s, rock, heat, edges);
    for c in 0..CELLS {
        let p = plate[c] as usize;
        cells[p] += 1;
        if rock[c].class != OCEAN {
            cont[p] += 1;
        }
        torque[p] = add(torque[p], cell_tq[c]);
    }
    for &(_, p, tq) in &edge_tq {
        torque[p as usize] = add(torque[p as usize], tq);
    }
    drive_from(
        sphere,
        s,
        plate,
        rock,
        edges,
        prev,
        held,
        (torque, cells, cont),
    )
}

/// The forces on the plates, as torques: each cell's, on its own plate
/// (the mantle's heat under a continent), and the edges' (a cell, the
/// plate it acts on, the torque): slabs, their suction, ridges.
pub(super) fn torques(
    sphere: &Sphere,
    s: &Settings,
    rock: &[Rock],
    heat: &[i32],
    edges: Edges,
) -> (Vec<V3>, Vec<(u32, u8, V3)>) {
    let mut cell_tq = vec![[0_i64; 3]; CELLS];
    let mut edge_tq = Vec::new();
    for c in 0..CELLS {
        let x = sphere.centre[c];
        let mut f = [0_i64; 3];
        if rock[c].class != OCEAN && s.pole_flight != 0 {
            let z = x[2];
            let across = (ONE * ONE - z * z).max(0).isqrt();
            let m = s.pole_flight * 1000 * 2 * z / ONE * across / ONE;
            let dir = normalize(tangent(x, [0, 0, -ONE]));
            f = add(f, scale(dir, m));
        }
        // The mantle carries a continent down the slope of its heat: away
        // from where it is warm (under a large continent), toward where
        // it is cold (where slabs sink).
        if rock[c].class != OCEAN && s.heat_push != 0 {
            let mut slope = [0_i64; 3];
            for &(n, km) in &sphere.links[c] {
                let d = i64::from(heat[n as usize]) - i64::from(heat[c]);
                if d != 0 {
                    let dir = normalize(tangent(x, sub(sphere.centre[n as usize], x)));
                    slope = add(slope, scale(dir, d * 1000 / i64::from(km).max(1)));
                }
            }
            let n = sphere.links[c].len() as i64 * 1000;
            f = add(f, slope.map(|v| -v * 2 * HEAT_LID_KM * s.heat_push / n));
        }
        cell_tq[c] = cross(x, f);
    }
    for (spots, strength) in [
        (edges.slab, s.slab_pull),
        (edges.suction, s.slab_suction),
        (edges.ridge, s.ridge_push),
    ] {
        for &(c, p, dir, weight) in spots {
            let f = scale(dir, strength * weight);
            edge_tq.push((c as u32, p, cross(sphere.centre[c], f)));
        }
    }
    (cell_tq, edge_tq)
}

/// A load on a plate: where, its torque, the drag it adds, and whether
/// it is a cell of continent.
pub(super) type Load = (V3, V3, i64, bool);

/// How fast the two sides of a line across a plate would part if nothing
/// held them together, µm a year (negative: pressed together): each
/// side turns as the forces on it alone would turn it, against the
/// mantle's drag and no faster than a plate may go (`top`), as a plate
/// does. The line is the great circle through
/// `x` whose pole is `n`. None where a side holds no continent beyond
/// the stretched zone: a rift tears a continent, not its shore. With it,
/// the drag the two sides share (the product of their drags over their
/// sum): the tension across the line is the speed times that drag, the
/// force that must cross the line for the two sides to go on as one. A
/// small side is carried along for little: the tension across a crumb
/// is small however fast its two sides would part.
pub(super) fn parting(loads: &[Load], x: V3, n: V3, (v0, top): (i64, i64)) -> Option<(i64, i64)> {
    let band = sin(i64::from(STRETCH_KM) * ONE / RADIUS_KM);
    let mut tq = [[0_i64; 3]; 2];
    let mut rs = [0_i64; 2];
    let mut far = [false; 2];
    for &(at, t, r, cont) in loads {
        let side = dot(at, n);
        let k = usize::from(side > 0);
        tq[k] = add(tq[k], t);
        rs[k] += r;
        far[k] |= cont && side.abs() > band;
    }
    if !far[0] || !far[1] {
        return None;
    }
    let w = [0, 1].map(|k| {
        let w = tq[k].map(|v| v * 1000 / rs[k].max(1));
        let u = norm(w);
        if u > 0 {
            w.map(|v| v * dragged(u, v0).min(top) / u)
        } else {
            w
        }
    });
    let shared =
        (i128::from(rs[0]) * i128::from(rs[1]) / i128::from((rs[0] + rs[1]).max(1))) as i64;
    Some((dot(sub(cross(w[1], x), cross(w[0], x)), n), shared))
}

/// The plates' turns from the torques on them (see [`drive`]).
pub(super) fn drive_from(
    sphere: &Sphere,
    s: &Settings,
    plate: &[u8],
    rock: &[Rock],
    edges: Edges,
    prev: Option<&[V3]>,
    held: &[[bool; MAXP]],
    (torque, cells, cont): (Vec<V3>, [i64; MAXP], [i64; MAXP]),
) -> Drive {
    let resist: Vec<i64> = (0..MAXP)
        .map(|p| cells[p] * 1000 + s.continent_drag * cont[p])
        .collect();
    let mut samples: Vec<(usize, usize)> = Vec::new();
    for c in 0..CELLS {
        if rock[c].class != CONTINENT {
            continue;
        }
        let a = plate[c] as usize;
        for &(n, _) in &sphere.links[c] {
            let n = n as usize;
            let b = plate[n] as usize;
            if b != a && rock[n].class == CONTINENT && held[a][b] {
                samples.push((c, n));
            }
        }
    }
    let mut up: [u8; MAXP] = std::array::from_fn(|k| k as u8);
    let turns = |up: &[u8; MAXP]| {
        let mut tq = vec![[0_i64; 3]; MAXP];
        let mut rs = [0_i64; MAXP];
        for p in 0..MAXP {
            let r = root(up, p as u8) as usize;
            tq[r] = add(tq[r], torque[p]);
            rs[r] += resist[p];
        }
        let w: Vec<V3> = (0..MAXP)
            .map(|r| {
                if rs[r] > 0 {
                    tq[r].map(|v| v * 1000 / rs[r])
                } else {
                    [0; 3]
                }
            })
            .collect();
        (w, rs)
    };
    let (mut w, mut rs) = turns(&up);
    loop {
        let mut close = vec![0_i64; MAXP * MAXP];
        for &(c, n) in &samples {
            let (ra, rb) = (root(&up, plate[c]) as usize, root(&up, plate[n]) as usize);
            if ra == rb {
                continue;
            }
            let x = sphere.centre[c];
            let rel = sub(cross(w[ra], x), cross(w[rb], x));
            close[ra * MAXP + rb] += dot(rel, normalize(tangent(x, sub(sphere.centre[n], x))));
        }
        let mut merged = false;
        for a in 0..MAXP {
            for b in a + 1..MAXP {
                if close[a * MAXP + b] + close[b * MAXP + a] > 0
                    && root(&up, a as u8) == a as u8
                    && root(&up, b as u8) == b as u8
                {
                    up[b] = a as u8;
                    merged = true;
                }
            }
        }
        if !merged {
            break;
        }
        (w, rs) = turns(&up);
    }
    // A collision's pile pushes back on the two plates that thicken it
    // (`pile_weight`), against their closing only: thick crust does not
    // pull. While the forces press harder than the pile pushes back, the
    // plates go on closing, slower, and the pile grows. Once the pile
    // holds all they press with, nothing moves the two plates against
    // each other across their front: one balance of forces turns them
    // both, as one. The closing is read on the speeds the plates reach
    // against the mantle's drag (`dragged`), as they will turn (version
    // 19; until then on the turns before the drag, which slows a fast
    // plate more than a slow one: a pile that held less than the forces
    // pressed with could send a small fast plate back from the large
    // slow one it was closing on, and the two parted. Most collisions of
    // two true continents ended so).
    let (v0, top) = (s.mantle_drag_mm * 1000, s.speed_mm.1 * 1000);
    let alone = |w: V3| {
        let u = norm(w);
        if u > 0 {
            w.map(|v| v * dragged(u, v0).min(top) / u)
        } else {
            w
        }
    };
    let before = up;
    let mut back: Vec<(usize, usize, V3, V3)> = Vec::new();
    loop {
        back.clear();
        let mut fronts: Vec<PileFront> = Vec::new();
        for &(c, p, o, normal, weight, met) in edges.piles {
            let (mut a, mut b) = (root(&up, p) as usize, root(&up, o) as usize);
            if a == b {
                continue;
            }
            let mut n = normal;
            if a > b {
                (a, b) = (b, a);
                n = n.map(|v| -v);
            }
            let x = sphere.centre[c];
            let at = fronts
                .iter()
                .position(|f| f.0 == (a, b))
                .unwrap_or_else(|| {
                    fronts.push(((a, b), [0; 3], Vec::new(), false));
                    fronts.len() - 1
                });
            fronts[at].1 = add(fronts[at].1, cross(x, scale(n, s.pile_push * weight)));
            fronts[at].2.push((x, n));
            fronts[at].3 |= met;
        }
        let mut merged = false;
        for ((a, b), tq, sides, met) in fronts {
            let closing = |wa: V3, wb: V3| -> i64 {
                sides
                    .iter()
                    .map(|&(x, n)| dot(sub(cross(wa, x), cross(wb, x)), n))
                    .sum()
            };
            let da = tq.map(|v| -v * 1000 / rs[a].max(1));
            let db = tq.map(|v| v * 1000 / rs[b].max(1));
            let pressed = closing(alone(w[a]), alone(w[b]));
            let left = closing(alone(add(w[a], da)), alone(add(w[b], db)));
            let held = pressed - left;
            if pressed <= 0 || held <= 0 {
                continue;
            }
            if left > 0 {
                back.push((a, b, da, db));
            } else if met {
                let (ra, rb) = (root(&up, a as u8), root(&up, b as u8));
                if ra != rb {
                    up[ra.max(rb) as usize] = ra.min(rb);
                }
                merged = true;
            } else {
                let part = |d: V3| {
                    d.map(|v| (i128::from(v) * i128::from(pressed) / i128::from(held)) as i64)
                };
                back.push((a, b, part(da), part(db)));
            }
        }
        if !merged {
            break;
        }
        (w, rs) = turns(&up);
    }
    // A suture holds (version 19), cell by cell (version 20). Where a
    // collision has closed, the crust of one continent lies under and
    // on the other's: one crust joins the two plates across their
    // front, and they part again only by tearing it, as a continent is
    // torn by a rift. Each cell of the suture holds what its section
    // holds (`holds`: young, warm, seamed crust, a tenth of a shield's,
    // by its thickness) against parting there, and nothing against
    // closing: pressed, the plates go on closing against their pile
    // (`stitch`). A suture that holds wherever it is pulled, along a
    // front that closes nowhere as fast as a boundary does, joins one
    // plate: the two turn as one. Else its tensions are forces on the
    // two plates, with the others (below). Until version 19 nothing
    // held two continents that had met: they parted at the first pull,
    // and no continent was ever made of two.
    let piled = up;
    let seams_of = |up: &[u8; MAXP]| {
        let mut seams: Vec<Seam> = Vec::new();
        for &(c, p, o, normal, holds) in edges.sutures {
            let (mut a, mut b) = (root(up, p) as usize, root(up, o) as usize);
            if a == b {
                continue;
            }
            let mut n = normal;
            if a > b {
                (a, b) = (b, a);
                n = n.map(|v| -v);
            }
            let at = seams.iter().position(|f| f.0 == (a, b)).unwrap_or_else(|| {
                seams.push(((a, b), Vec::new()));
                seams.len() - 1
            });
            seams[at].1.push((sphere.centre[c], n, holds));
        }
        seams
    };
    // What a group does of the turn the forces give it: against the
    // mantle's drag, with what it keeps of its last motion, no faster
    // than a plate may go.
    let last_of = |up: &[u8; MAXP]| {
        let mut pv = vec![[0_i64; 3]; MAXP];
        let mut pr = [0_i64; MAXP];
        if let Some(prev) = prev {
            for p in 0..MAXP {
                let r = root(up, p as u8) as usize;
                pv[r] = add(pv[r], prev[p].map(|v| v * resist[p] / 1000));
                pr[r] += resist[p];
            }
        }
        let last: Vec<Option<V3>> = (0..MAXP)
            .map(|r| (prev.is_some() && pr[r] > 0).then(|| pv[r].map(|v| v * 1000 / pr[r])))
            .collect();
        last
    };
    let reach = |w: V3, last: Option<V3>| {
        let u = norm(w);
        let mut x = if u > 0 {
            w.map(|v| v * dragged(u, v0) / u)
        } else {
            w
        };
        if let Some(q) = last {
            x = [0, 1, 2].map(|k| (q[k] * INERTIA + x[k] * (1000 - INERTIA)) / 1000);
        }
        let speed = norm(x);
        if speed > top {
            x = x.map(|v| v * top / speed);
        }
        x
    };
    let mut pulls: Vec<Pull> = Vec::new();
    // The record of a suture under a pull: what it would take to hold
    // it everywhere is worked out as if its crust held anything.
    let pull_of = |what: u8, sides: &[(V3, V3, i64)], held: &Stitch, needs: i64, rs: (i64, i64)| {
        let cells = sides.len() as i64;
        Pull {
            what,
            cells: cells as u32,
            holds: sides.iter().map(|x| x.2).sum::<i64>() / cells.max(1) / 1000,
            needs: needs * 1000 / held.pull.1.max(1),
            shared: rs.0 * rs.1 / (rs.0 + rs.1).max(1) / 1000,
            opens: held.opens,
        }
    };
    loop {
        let last = last_of(&up);
        let mut merged = false;
        for ((a, b), sides) in seams_of(&up) {
            let held = stitch(
                &sides,
                (w[a], w[b]),
                (rs[a], rs[b]),
                s.crust_holds,
                (&|x| reach(x, last[a]), &|x| reach(x, last[b])),
            );
            if held.pulled && !held.torn && held.closes < FORCE_LEAST_UM {
                let (ra, rb) = (root(&up, a as u8), root(&up, b as u8));
                if ra != rb {
                    up[ra.max(rb) as usize] = ra.min(rb);
                    pulls.push(pull_of(
                        SUTURE_ONE,
                        &sides,
                        &held,
                        held.pull.0,
                        (rs[a], rs[b]),
                    ));
                    merged = true;
                }
            }
        }
        if !merged {
            break;
        }
        (w, rs) = turns(&up);
    }
    back.retain(|&(a, b, ..)| root(&up, a as u8) != root(&up, b as u8));
    let now_one = |was: &[u8; MAXP], p: u8, o: u8| {
        root(&up, p) == root(&up, o) && root(was, p) != root(was, o)
    };
    let mut locked: Vec<(u8, u8, bool)> = edges
        .piles
        .iter()
        .filter(|f| now_one(&before, f.1, f.2))
        .map(|f| (f.1.min(f.2), f.1.max(f.2), false))
        .chain(
            edges
                .sutures
                .iter()
                .filter(|f| now_one(&piled, f.1, f.2))
                .map(|f| (f.1.min(f.2), f.1.max(f.2), true)),
        )
        .collect();
    locked.sort_unstable();
    locked.dedup_by_key(|x| (x.0, x.1));
    for &(a, b, da, db) in &back {
        let (a, b) = (root(&up, a as u8) as usize, root(&up, b as u8) as usize);
        w[a] = add(w[a], da);
        w[b] = add(w[b], db);
    }
    // The sutures that join no single plate hold where they are pulled:
    // their tensions are forces on the two plates, after the others.
    let last = last_of(&up);
    for ((a, b), sides) in seams_of(&up) {
        let held = stitch(
            &sides,
            (w[a], w[b]),
            (rs[a], rs[b]),
            s.crust_holds,
            (&|x| reach(x, last[a]), &|x| reach(x, last[b])),
        );
        if held.pulled {
            let (what, needs) = if held.torn {
                let whole = stitch(
                    &sides,
                    (w[a], w[b]),
                    (rs[a], rs[b]),
                    i64::from(i32::MAX),
                    (&|x| reach(x, last[a]), &|x| reach(x, last[b])),
                );
                (SUTURE_TORN, whole.pull.0)
            } else {
                (SUTURE_HINGE, held.pull.0)
            };
            pulls.push(pull_of(what, &sides, &held, needs, (rs[a], rs[b])));
            w[a] = add(w[a], held.torque.map(|v| v * 1000 / rs[a].max(1)));
            w[b] = sub(w[b], held.torque.map(|v| v * 1000 / rs[b].max(1)));
        }
    }
    // A compressive front resists (version 23; until then a trench was
    // born at once wherever two plates closed at 2 mm a year, with
    // nothing to resist: twice the Earth's length of trench). Where
    // the forces press two plates on each other along an edge with no
    // trench, the floor there pushes back as hard as it takes for
    // them not to close, up to what it holds (`holds`, as a suture
    // holds a pull and a margin a push): nothing sinks, the two
    // plates are held, and slow. Pressed with more than it holds, it
    // pushes back all it holds and they go on closing: overwhelmed.
    // Where an overwhelmed front has been forced to close by the slab
    // a trench begins with, it gives way, and a trench is born there
    // (`Trenches::bear`).
    let mut overwhelmed: Vec<(u8, u8)> = Vec::new();
    {
        // (The pair of groups, each side's place, normal and hold, the
        // plates' own pairs.)
        type Pressed = ((usize, usize), Vec<(V3, V3, i64)>, Vec<(u8, u8)>);
        let mut fronts: Vec<Pressed> = Vec::new();
        for &(c, p, o, normal, holds) in edges.fronts {
            let (mut a, mut b) = (root(&up, p) as usize, root(&up, o) as usize);
            if a == b {
                continue;
            }
            let mut n = normal;
            if a > b {
                (a, b) = (b, a);
                n = n.map(|v| -v);
            }
            let at = fronts
                .iter()
                .position(|f| f.0 == (a, b))
                .unwrap_or_else(|| {
                    fronts.push(((a, b), Vec::new(), Vec::new()));
                    fronts.len() - 1
                });
            fronts[at]
                .1
                .push((sphere.centre[c], n, s.crust_holds * holds / 100));
            let pair = (p.min(o), p.max(o));
            if !fronts[at].2.contains(&pair) {
                fronts[at].2.push(pair);
            }
        }
        for ((a, b), sides, pairs) in fronts {
            let closes = |k: usize, wa: V3, wb: V3| {
                dot(
                    sub(cross(wa, sides[k].0), cross(wb, sides[k].0)),
                    sides[k].1,
                )
            };
            let (wa, wb) = (alone(w[a]), alone(w[b]));
            let pressed: Vec<usize> = (0..sides.len())
                .filter(|&k| closes(k, wa, wb) >= FORCE_LEAST_UM)
                .collect();
            if pressed.is_empty() {
                continue;
            }
            let tq = pressed.iter().fold([0_i64; 3], |tq, &k| {
                add(tq, cross(sides[k].0, scale(sides[k].1, sides[k].2)))
            });
            let da = tq.map(|v| -v * 1000 / rs[a].max(1));
            let db = tq.map(|v| v * 1000 / rs[b].max(1));
            let before: i64 = pressed.iter().map(|&k| closes(k, wa, wb)).sum();
            let (ha, hb) = (alone(add(w[a], da)), alone(add(w[b], db)));
            let left: i64 = pressed.iter().map(|&k| closes(k, ha, hb)).sum();
            if before <= left {
                continue;
            }
            if left > 0 {
                w[a] = add(w[a], da);
                w[b] = add(w[b], db);
                overwhelmed.extend(pairs);
            } else {
                // It pushes back as hard as it takes for them not to
                // close, no more (the share of its hold is found by
                // halving: the mantle's drag is not a straight line).
                let part = |d: V3, share: i64| {
                    d.map(|v| ((i128::from(v) * i128::from(share)) >> 40) as i64)
                };
                let (mut low, mut high) = (0_i64, 1_i64 << 40);
                while high - low > 1 {
                    let mid = i64::midpoint(low, high);
                    let (ma, mb) = (
                        alone(add(w[a], part(da, mid))),
                        alone(add(w[b], part(db, mid))),
                    );
                    if pressed.iter().map(|&k| closes(k, ma, mb)).sum::<i64>() > 0 {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                w[a] = add(w[a], part(da, low));
                w[b] = add(w[b], part(db, low));
            }
        }
        overwhelmed.sort_unstable();
        overwhelmed.dedup();
    }
    // The crust that still joins two plates a rift has cut holds them
    // there: it lets through its weakness' share of their parting at
    // each of its cells, and leaves them free to turn about it (the
    // ocean opens like scissors, away from the crust that holds).
    let mut hold: Vec<((usize, usize), Hold)> = Vec::new();
    for &(p, o, x, k) in edges.bridges {
        let (ra, rb) = (root(&up, p) as usize, root(&up, o) as usize);
        if ra == rb {
            continue;
        }
        let key = (ra.min(rb), ra.max(rb));
        let at = hold.iter().position(|h| h.0 == key).unwrap_or_else(|| {
            hold.push((key, [[0; 3]; 3]));
            hold.len() - 1
        });
        for i in 0..3 {
            for j in 0..3 {
                let same = if i == j { ONE } else { 0 };
                hold[at].1[i][j] += i128::from(k) * i128::from(same - x[i] * x[j] / ONE);
            }
        }
    }
    for &((a, b), m) in &hold {
        let m: Hold = std::array::from_fn(|i| {
            std::array::from_fn(|j| m[i][j] / i128::from(ONE) + if i == j { 1000 } else { 0 })
        });
        let det3 = |c: &Hold| {
            c[0][0] * (c[1][1] * c[2][2] - c[1][2] * c[2][1])
                - c[0][1] * (c[1][0] * c[2][2] - c[1][2] * c[2][0])
                + c[0][2] * (c[1][0] * c[2][1] - c[1][1] * c[2][0])
        };
        let det = det3(&m);
        if det == 0 {
            continue;
        }
        let rel = sub(w[a], w[b]);
        let through: V3 = std::array::from_fn(|k| {
            let mut c = m;
            for i in 0..3 {
                c[i][k] = i128::from(rel[i]) * 1000;
            }
            (det3(&c) / det) as i64
        });
        let held_back = sub(rel, through);
        let total = (rs[a] + rs[b]).max(1);
        w[a] = sub(w[a], held_back.map(|v| v * rs[b] / total));
        w[b] = add(w[b], held_back.map(|v| v * rs[a] / total));
    }
    let mut least = [u8::MAX; MAXP];
    for p in 0..MAXP {
        let r = root(&up, p as u8) as usize;
        least[r] = least[r].min(p as u8);
    }
    let group: [u8; MAXP] = std::array::from_fn(|p| least[root(&up, p as u8) as usize]);
    let omega = (0..MAXP)
        .map(|p| {
            if cells[p] == 0 {
                return [0; 3];
            }
            let r = root(&up, p as u8) as usize;
            reach(w[r], last[r])
        })
        .collect();
    Drive {
        omega,
        group,
        locked,
        pulls,
        overwhelmed,
    }
}

/// A plate's edge is read over this many cells each way along it, not
/// on one cell's sides (version 21): a plate some 100 km thick does not
/// turn its edge within a few times its thickness, and a cell's own
/// sides only know the grid's eight directions (a straight edge cut
/// askew through the grid gave normals that swung by tens of degrees
/// from a cell to the next, and with them the edge's kind).
pub(crate) const EDGE_STRETCH: usize = 3;

/// Each boundary cell's plate across and the way to it.
pub(crate) struct Facing {
    /// The plate across ([`NONE`]: the cell is on no boundary): the one
    /// most of its foreign neighbours belong to, ties to the lower.
    pub(crate) other: Vec<u8>,
    /// How many of its neighbours are that plate's.
    pub(crate) count: Vec<u8>,
    /// The normal toward that plate, read over [`EDGE_STRETCH`] cells of
    /// the same edge each way.
    pub(crate) normal: Vec<V3>,
}

/// The plates' edges on the grid: for each cell beside a plate that
/// does not move with its own (`one`: two plates that move as one), the
/// plate across and the edge's normal there.
pub(crate) fn facing(sphere: &Sphere, plate: &[u8], one: impl Fn(u8, u8) -> bool) -> Facing {
    let mut other = vec![NONE; CELLS];
    let mut count = vec![0_u8; CELLS];
    let mut own = vec![[0_i64; 3]; CELLS];
    for c in 0..CELLS {
        let mine = plate[c];
        let mut tally: [(u8, u8); 8] = [(NONE, 0); 8];
        for &(n, _) in &sphere.links[c] {
            let o = plate[n as usize];
            if o == mine || one(o, mine) {
                continue;
            }
            if let Some(t) = tally.iter_mut().find(|t| t.0 == o || t.0 == NONE) {
                t.0 = o;
                t.1 += 1;
            }
        }
        let Some(&(o, n)) = tally
            .iter()
            .filter(|t| t.0 != NONE)
            .max_by_key(|t| (t.1, std::cmp::Reverse(t.0)))
        else {
            continue;
        };
        other[c] = o;
        count[c] = n;
        let x = sphere.centre[c];
        let mut dir = [0_i64; 3];
        for &(n, _) in &sphere.links[c] {
            if plate[n as usize] == o {
                dir = add(dir, sub(sphere.centre[n as usize], x));
            }
        }
        own[c] = normalize(tangent(x, dir));
    }
    let mut normal = vec![[0_i64; 3]; CELLS];
    let mut reached: Vec<(u32, u8)> = Vec::new();
    for c in 0..CELLS {
        if other[c] == NONE {
            continue;
        }
        // The cells of the same edge (this plate against that one)
        // within the stretch, walking along it.
        reached.clear();
        reached.push((c as u32, 0));
        let mut k = 0;
        while k < reached.len() {
            let (q, far) = reached[k];
            k += 1;
            if usize::from(far) == EDGE_STRETCH {
                continue;
            }
            for &(n, _) in &sphere.links[q as usize] {
                let m = n as usize;
                if plate[m] == plate[c] && other[m] == other[c] && !reached.iter().any(|r| r.0 == n)
                {
                    reached.push((n, far + 1));
                }
            }
        }
        let sum = reached
            .iter()
            .fold([0_i64; 3], |s, &(q, _)| add(s, own[q as usize]));
        let x = sphere.centre[c];
        let along = tangent(x, sum);
        // (An edge that closes on itself within the stretch, around a
        // speck of a plate, has no direction of its own there: the
        // cell's own sides are all there is.)
        normal[c] = if 2 * norm(along) >= reached.len() as i64 * ONE {
            normalize(along)
        } else {
            own[c]
        };
    }
    Facing {
        other,
        count,
        normal,
    }
}

/// What the plates do at a step: each cell's boundary kind and margin,
/// the slabs, the ridges and the collisions' fronts (whose forces drive
/// the next step). Marks the margins the crust takes.
pub(super) struct Look {
    pub(super) kind: Vec<u8>,
    pub(super) margin: Vec<u8>,
    pub(super) slab: Vec<Spot>,
    pub(super) suction: Vec<Spot>,
    pub(super) ridge: Vec<Spot>,
    pub(super) front: Vec<Front>,
    /// The edges with no trench (`Edges::fronts`).
    pub(super) fronts: Vec<FrontSide>,
}

/// What the motion of two plates makes of an edge that is no trench and
/// no ridge: the reading of one step's motion alone, as until version
/// 21, for the boundaries that are not objects yet (`bounds`). Two edges
/// that close with no trench between them are a collision's front if
/// both carry a continent; else nothing sinks there, and they read as a
/// fault. Two that part with no ridge between them read as a fault too
/// (version 24): a ridge is born where they part (`Ridges::read`), and
/// is read on its crests.
fn read_motion(closing: i64, slide: i64, mine_cont: bool, theirs_cont: bool) -> Kind {
    match classify(closing, slide, mine_cont, theirs_cont) {
        Kind::Trench | Kind::Arc | Kind::Ridge | Kind::Rift => Kind::Transform,
        k => k,
    }
}

/// **The trenches are read on their hinges** (version 22,
/// `bounds::trench`): which side sinks, how hard its slab pulls. A
/// trench is a state, not only a motion (version 14): where a slab
/// hangs it pulls by its weight however slowly the plates close, and is
/// lost where they part. The edge cells beside a hinge are the trench's
/// two sides, [`Kind::Trench`] where the floor sinks and [`Kind::Arc`]
/// where a plate rides over it, however askew the plates close there
/// (version 21) and whatever crust rides.
///
/// **A slab does not let go when the continents meet** (version 18;
/// until then the pull ended with the last cell of floor, so nothing
/// pressed two continents on once they touched, and two collisions in
/// three lasted one step). The slab hangs from the edge of the continent
/// that followed its floor down, and goes on pulling that plate under
/// the other one. What ends it is the crust itself: a continent's crust
/// is light, and each km of it dragged down floats against the slab
/// ([`CRUST_FLOATS_KM2`]). The pull left is the slab's weight less the
/// buoyancy of the crust dragged under since the continents met; when
/// nothing is left the slab has broken off (Davies and von Blanckenburg
/// 1995), and only the other forces on the two plates press them on,
/// against their pile. The hinge carries that crust (`Hinge::light_km2`);
/// the edge itself reads as a collision's front.
///
/// **Every other boundary is read from the motion**, as before: ridges,
/// faults, collisions' fronts (`read_motion`).
///
/// `grow`: the plates have turned since the trenches were last read
/// (their slabs are longer by what went down).
pub(super) fn look(
    sphere: &Sphere,
    plate: &[u8],
    (group, alias): (&[u8; MAXP], &[u8; MAXP]),
    (rock, heat): (&mut [Rock], &[i32]),
    omega: &[V3],
    event: &[u8],
    (trenches, grow, gives): (&mut Trenches, bool, &[(u8, u8)]),
    (ridges, last_kind, rifted, first): (&mut Ridges, &[u8], &[(u8, u8)], bool),
    (now_my, full_my, step_my): (u16, i64, i64),
) -> Look {
    let mut kind = vec![0_u8; CELLS];
    let mut margin = vec![Margin::Inland as u8; CELLS];
    let mut ridge = Vec::new();
    let mut front = Vec::new();
    let mut active = vec![false; CELLS];
    let mut arcs = vec![false; CELLS];
    let mut ocean_beside = vec![false; CELLS];
    let edge = facing(sphere, plate, |a, b| group[a as usize] == group[b as usize]);
    let (role, slab, suction, fronts) = trenches.read(
        &View {
            sphere,
            plate,
            group,
            rock: &*rock,
            omega,
            edge: &edge,
            alias,
            heat,
            gives,
            now_my,
            full_my,
            step_my,
            crests: &ridges.crests,
        },
        grow,
    );
    let crest = ridges.read(&RidgeView {
        sphere,
        plate,
        group,
        omega,
        edge: &edge,
        alias,
        trench: &role,
        last_kind,
        rifted,
        first,
        now_my,
    });
    for c in 0..CELLS {
        let mine = plate[c];
        let x = sphere.centre[c];
        let ocean_near = sphere.links[c]
            .iter()
            .any(|&(n, _)| rock[n as usize].class == OCEAN);
        let mine_cont = rock[c].class != OCEAN;
        let mut arc = false;
        if edge.other[c] != NONE {
            let other = edge.other[c];
            let cont = sphere.links[c]
                .iter()
                .filter(|&&(n, _)| plate[n as usize] == other && rock[n as usize].class != OCEAN)
                .count() as i64;
            let count = i64::from(edge.count[c]);
            let normal = edge.normal[c];
            let rel = sub(
                cross(omega[mine as usize], x),
                cross(omega[other as usize], x),
            );
            let closing = dot(rel, normal);
            let slide = norm(sub(rel, scale(normal, closing)));
            let theirs_cont = 2 * cont >= count;
            let k = match (role[c], crest[c]) {
                (SINKS, _) if !(mine_cont && theirs_cont) => Kind::Trench,
                (RIDES, _) if !(mine_cont && theirs_cont) => Kind::Arc,
                (_, SEGMENT) if mine_cont => Kind::Rift,
                (_, SEGMENT) => Kind::Ridge,
                (_, STEP) => Kind::Transform,
                _ => read_motion(closing / 1000, slide / 1000, mine_cont, theirs_cont),
            };
            kind[c] = k as u8 + 1;
            arc = k == Kind::Arc && mine_cont;
            if k == Kind::Collision {
                front.push((c, mine, other, normal, closing));
            }
            // A ridge's young floor stands high and slides off it.
            if k == Kind::Ridge {
                ridge.push((c, mine, normal.map(|v| -v), 1000));
            }
        }
        arcs[c] = arc;
        ocean_beside[c] = ocean_near;
    }
    for c in 0..CELLS {
        if rock[c].class == OCEAN {
            continue;
        }
        margin[c] = if event[c] != Margin::Inland as u8 {
            event[c]
        } else if arcs[c] {
            active[c] = true;
            Margin::Active as u8
        } else if ocean_beside[c] {
            rock[c].margins |= PASSIVE;
            Margin::Passive as u8
        } else {
            Margin::Inland as u8
        };
    }
    for c in 0..CELLS {
        if active[c] {
            rock[c].margins |= ACTIVE;
        }
    }
    Look {
        kind,
        margin,
        slab,
        suction,
        ridge,
        front,
        fronts,
    }
}

/// The pairs that may be held together: continents that have not
/// parted, across a boundary that has never opened. A boundary that has
/// opened once, or that a rift has cut, is a plate boundary for good
/// (version 12): its two plates are never one again but by a weld.
pub(super) fn held(
    parted: &[[bool; MAXP]; MAXP],
    broken: &[[bool; MAXP]; MAXP],
) -> Vec<[bool; MAXP]> {
    (0..MAXP)
        .map(|a| std::array::from_fn(|b| !parted[a][b] && !broken[a][b]))
        .collect()
}

/// Step 12. What the plates do now, read on the grid's view of the
/// pieces: the kinds of boundaries, the margins.
pub(super) fn look_at(world: &mut World) {
    let s = world.s;
    let sphere = world.sphere;
    let land = &mut world.land;
    let top = &mut world.top;
    let plate = &mut world.plate;
    let rock = &mut world.rock;
    let omega = &mut world.omega;
    let group = &mut world.group;
    let event = &mut world.event;
    let now_my = world.step.now_my;
    let seen = &mut world.step.seen;
    let margin_of = &mut world.step.margin_of;
    // 12. What the plates do now, and the forces for the next step:
    // read on the grid's view of the pieces.
    paint(&*land, &*top, &mut *plate, &mut *rock);
    for q in 0..CELLS {
        event[q] = if top[q] == NO_BIT {
            Margin::Inland as u8
        } else {
            land.cells[top[q] as usize].event
        };
    }
    // The fronts the forces overwhelm (version 24: where they have
    // been forced long enough, they give way, `Trenches::bear`; until
    // then, at two steps running whatever the rate).
    // The pairs a rift has cut apart.
    let rifted: Vec<(u8, u8)> = world
        .rifts
        .iter()
        .filter(|r| r.cut_my != NEVER)
        .map(|r| {
            let (a, b) = (
                alias_of(&world.alias, r.plate),
                alias_of(&world.alias, r.new),
            );
            (a.min(b), a.max(b))
        })
        .collect();
    let gives: Vec<(u8, u8)> = world
        .pressed
        .iter()
        .filter(|f| f.2 >= 1)
        .map(|f| (f.0, f.1))
        .collect();
    *seen = look(
        sphere,
        &*plate,
        (&*group, &world.alias),
        (&mut *rock, &world.heat),
        &*omega,
        &*event,
        (&mut world.trenches, world.step.t > 0, &gives),
        (
            &mut world.ridges,
            &world.last_kind,
            &rifted,
            world.step.t <= 1,
        ),
        (now_my, s.slab_age_my, s.step_my),
    );
    // Each cell of crust's margin: what the view saw where it draws
    // it; a cell the view does not draw has its piece's margin there.
    *margin_of = vec![u8::MAX; land.cells.len()];
    for q in 0..CELLS {
        if top[q] == NO_BIT {
            continue;
        }
        let i = top[q] as usize;
        land.cells[i].rock.margins |= rock[q].margins & (PASSIVE | ACTIVE);
        if margin_of[i] == u8::MAX || seen.margin[q] == Margin::Active as u8 {
            margin_of[i] = seen.margin[q];
        }
    }
    for i in 0..land.cells.len() {
        if margin_of[i] != u8::MAX {
            continue;
        }
        let c = land.cells[i];
        let q = c.cell as usize;
        margin_of[i] = Margin::Inland as u8;
        if top[q] != NO_BIT && !c.under {
            let o = land.cells[top[q] as usize];
            if o.frame == c.frame && o.plate == c.plate {
                margin_of[i] = seen.margin[q];
                land.cells[i].rock.margins |= o.rock.margins & (PASSIVE | ACTIVE);
            }
        }
    }
}
/// Step 12 (the forces). The plates' turns for the next step.
pub(super) fn next(world: &mut World) {
    let journal = &mut world.journal;
    let s = world.s;
    let sphere = world.sphere;
    let heat = &mut world.heat;
    let plumes = &mut world.plumes;
    let spent = &mut world.spent;
    let parted = &mut world.parted;
    let broken = &mut world.broken;
    let alias = &mut world.alias;
    let rifts = &mut world.rifts;
    let lips = &mut world.lips;
    let edges_last = &mut world.edges_last;
    let land = &mut world.land;
    let top = &mut world.top;
    let plate = &mut world.plate;
    let rock = &mut world.rock;
    let omega = &mut world.omega;
    let group = &mut world.group;
    let t = world.step.t;
    let now_my = world.step.now_my;
    let seen = &mut world.step.seen;
    let piles = &mut world.step.piles;
    // The crust that still joins the plates a rift has cut.
    let mut bridges: Vec<Bridge> = Vec::new();
    for tr in world.troughs.iter().filter(|tr| tr.cut) {
        let n = tr.path.len() as i64;
        for j in 0..tr.path.len() {
            if tr.ext[j] >= BREAK_M || tr.twin[j] == NO_BIT {
                continue;
            }
            let (c, o) = (
                &land.cells[tr.path[j] as usize],
                &land.cells[tr.twin[j] as usize],
            );
            if c.dead || o.dead || c.plate == o.plate {
                continue;
            }
            let w = necked(weak(heat[c.cell as usize], &c.rock, now_my), tr.ext[j]);
            bridges.push((c.plate, o.plate, c.pos, (1000 - w) * 1000 / (w * n)));
        }
    }
    if t < s.steps {
        let next = drive(
            sphere,
            s,
            &*plate,
            &*rock,
            &*heat,
            Edges {
                slab: &seen.slab,
                suction: &seen.suction,
                ridge: &seen.ridge,
                piles: &*piles,
                sutures: &world.step.sutures,
                bridges: &bridges,
                fronts: &seen.fronts,
            },
            Some(&*omega),
            &held(&*parted, &*broken),
        );
        *omega = next.omega;
        *group = next.group;
        world.locked = next.locked;
        // A front overwhelmed step after step: how many running.
        world.pressed = next
            .overwhelmed
            .iter()
            .map(|&(a, b)| {
                let before = world
                    .pressed
                    .iter()
                    .find(|f| (f.0, f.1) == (a, b))
                    .map_or(0, |f| f.2);
                (a, b, before.saturating_add(1))
            })
            .collect();
        world.sutures_pulled.extend(next.pulls);
        // A rift's ocean is open once its two shores touch nowhere.
        for (k, r) in rifts.iter_mut().enumerate() {
            if r.cut_my != NEVER && r.parted_my == NEVER && !world.renamed.contains(&k) {
                let (a, b) = (alias_of(&*alias, r.plate), alias_of(&*alias, r.new));
                if a != b && parted[a as usize][b as usize] {
                    r.parted_my = now_my;
                }
            }
        }
        let opened = opening(sphere, &*plate, &*rock, &*parted, &*group, &mut *broken);
        for &pair in &opened {
            journal.push(Event::plates(
                What::Opened,
                (pair.0 as usize, pair.1 as usize),
                middle(sphere, |c| {
                    plate[c] == pair.0
                        && rock[c].class == CONTINENT
                        && sphere.links[c]
                            .iter()
                            .any(|&(n, _)| plate[n as usize] == pair.1)
                }),
                0,
            ));
            for (at, km2) in flood(sphere, &mut *land, &*top, pair, &*plumes, &mut *spent) {
                journal.push(Event::plates(
                    What::Lava,
                    (pair.0 as usize, pair.1 as usize),
                    at,
                    km2,
                ));
                lips.push(Lip {
                    my: now_my,
                    at,
                    km2,
                });
            }
        }
    }
    *edges_last = (
        std::mem::take(&mut seen.slab),
        std::mem::take(&mut seen.suction),
        std::mem::take(&mut seen.ridge),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edge_askew_through_the_grid_has_one_direction() {
        let sphere = Sphere::new();
        // Two plates parted by a great circle that follows none of the
        // grid's rows.
        let axis = normalize([500_000, 866_025, 300_000]);
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(dot(sphere.centre[c], axis) > 0))
            .collect();
        let edge = facing(&sphere, &plate, |_, _| false);
        let (mut cells, mut worst) = (0, ONE);
        for c in 0..CELLS {
            if edge.other[c] == NONE {
                continue;
            }
            assert_eq!(edge.other[c], 1 - plate[c]);
            let toward = if plate[c] == 0 {
                axis
            } else {
                axis.map(|v| -v)
            };
            let truth = normalize(tangent(sphere.centre[c], toward));
            worst = worst.min(dot(edge.normal[c], truth));
            cells += 1;
        }
        assert!(cells > 800, "{cells}");
        // Within EDGE_TRUE of the circle's own normal everywhere.
        assert!(worst >= cos(crate::tenths(EDGE_TRUE)), "{worst}");
        // Two plates that move as one have no edge between them.
        let none = facing(&sphere, &plate, |_, _| true);
        assert!(none.other.iter().all(|&o| o == NONE));
    }

    /// How far the edge's normal may stray from a great circle's own,
    /// tenths of a degree (measured 17.7° at the worst cell, by a
    /// corner of the cube, 28 November 2026; a cell's own sides know
    /// eight directions, 45° apart).
    const EDGE_TRUE: i64 = 200;

    /// Two plates, each half the sphere, all ocean floor; the forces
    /// turn the second about `pole` (the north pole parts it from the
    /// first around `(0, 1, 0)` and presses it on the first on the far
    /// side). A suture of `cells` cells of their boundary around `place`,
    /// each holding `holds`: the turns they are given.
    fn driven(cells: usize, holds: i64, (pole, turn): (V3, i64), place: V3) -> Drive {
        let sphere = Sphere::new();
        let s = Settings::default();
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
        let mut edge: Vec<usize> = (0..CELLS)
            .filter(|&c| {
                plate[c] == 0 && sphere.links[c].iter().any(|&(n, _)| plate[n as usize] == 1)
            })
            .collect();
        edge.sort_by_key(|&c| (km_between(sphere.centre[c], place), c));
        let sutures: Vec<Suture> = edge[..cells]
            .iter()
            .map(|&c| (c, 0, 1, [-ONE, 0, 0], holds))
            .collect();
        let mut count = [0_i64; MAXP];
        for &p in &plate {
            count[p as usize] += 1;
        }
        let mut torque = vec![[0_i64; 3]; MAXP];
        torque[1] = scale(pole, turn * count[1]);
        drive_from(
            &sphere,
            &s,
            &plate,
            &rock,
            Edges {
                slab: &[],
                suction: &[],
                ridge: &[],
                piles: &[],
                sutures: &sutures,
                bridges: &[],
                fronts: &[],
            },
            None,
            &vec![[false; MAXP]; MAXP],
            (torque, count, [0; MAXP]),
        )
    }

    /// The same, about the north pole: do they turn as one?
    fn joined(cells: usize, holds: i64, turn: i64, far_side: bool) -> (bool, Vec<(u8, u8, bool)>) {
        let place = [0, if far_side { -ONE } else { ONE }, 0];
        let d = driven(cells, holds, ([0, 0, ONE], turn), place);
        (d.group[0] == d.group[1], d.locked)
    }

    #[test]
    fn a_suture_holds_the_end_of_a_front_that_would_open_like_scissors() {
        // The second plate turns about the middle of the suture: the
        // front closes on one side of it and opens as fast on the
        // other, and its mean neither closes nor opens.
        let middle = [0, ONE, 0];
        let opens = |d: &Drive, z: i64| {
            let x = normalize([0, ONE, z]);
            dot(sub(cross(d.omega[0], x), cross(d.omega[1], x)), [ONE, 0, 0])
        };
        // With no suture the end opens.
        let free = driven(0, 1_000_000, (middle, 2_000), middle);
        let far = ONE / 4;
        assert!(opens(&free, far).abs() > 200, "{}", opens(&free, far));
        let side = if opens(&free, far) > 0 { far } else { -far };
        // Held by its suture, it does not: the two cannot close about
        // the end that holds either, and are one plate.
        let held = driven(40, 1_000_000, (middle, 2_000), middle);
        assert_eq!(held.group[0], held.group[1]);
        assert_eq!(held.pulls.len(), 1);
        assert_eq!(held.pulls[0].what, SUTURE_ONE);
        assert!(held.pulls[0].needs < 1000);
        // A suture too weak for the pull tears, and still holds back
        // what it can: the end opens, slower than with none.
        let torn = driven(40, 20_000, (middle, 2_000), middle);
        assert_ne!(torn.group[0], torn.group[1]);
        assert_eq!(torn.pulls[0].what, SUTURE_TORN);
        assert!(torn.pulls[0].needs > 1000, "{}", torn.pulls[0].needs);
        assert!(opens(&torn, side) > 0);
        assert!(opens(&torn, side) < opens(&free, side));
        // It pulls and never pushes: the end that closes closes no
        // slower for it.
        assert!(opens(&torn, -side) <= opens(&free, -side));
    }

    #[test]
    fn a_suture_holds_a_pull_its_section_can_hold_and_tears_under_more() {
        // A pull of 20 mm a year across a suture of 40 cells of a
        // shield's strength: more than it holds, the plates part.
        assert_eq!(joined(40, 1_000_000, 20_000, false), (false, vec![]));
        // The same suture under a pull of 1 mm a year holds: the two
        // turn as one, and the record will make them one plate.
        assert_eq!(
            joined(40, 1_000_000, 1_000, false),
            (true, vec![(0, 1, true)])
        );
        // A long front holds what a point of contact does not.
        assert!(!joined(2, 1_000_000, 1_000, false).0);
        // Young, seamed crust holds a tenth of it.
        assert!(!joined(40, 100_000, 1_000, false).0);
        // Nothing holds two continents against closing: pressed on each
        // other they go on closing (against their pile).
        assert_eq!(joined(40, 1_000_000, 20_000, true), (false, vec![]));
    }

    /// Two plates, each half the sphere, all ocean floor, the second
    /// turned by the forces about the north pole (it is pressed on the
    /// first around `(0, -1, 0)`); a compressive front of `cells` cells
    /// of their edge there, each holding `holds`.
    fn pressed(cells: usize, holds: i64, turn: i64) -> (Drive, i64) {
        let sphere = Sphere::new();
        let s = Settings::default();
        let plate: Vec<u8> = (0..CELLS)
            .map(|c| u8::from(sphere.centre[c][0] < 0))
            .collect();
        let rock = vec![Rock::plain(OCEAN, OCEAN_THICK); CELLS];
        let place = [0, -ONE, 0];
        let mut edge: Vec<usize> = (0..CELLS)
            .filter(|&c| {
                plate[c] == 0 && sphere.links[c].iter().any(|&(n, _)| plate[n as usize] == 1)
            })
            .collect();
        edge.sort_by_key(|&c| (km_between(sphere.centre[c], place), c));
        let fronts: Vec<FrontSide> = edge[..cells]
            .iter()
            .map(|&c| (c, 0, 1, [-ONE, 0, 0], holds))
            .collect();
        let mut count = [0_i64; MAXP];
        for &p in &plate {
            count[p as usize] += 1;
        }
        let mut torque = vec![[0_i64; 3]; MAXP];
        torque[1] = scale([0, 0, ONE], turn * count[1]);
        let d = drive_from(
            &sphere,
            &s,
            &plate,
            &rock,
            Edges {
                slab: &[],
                suction: &[],
                ridge: &[],
                piles: &[],
                sutures: &[],
                bridges: &[],
                fronts: &fronts,
            },
            None,
            &vec![[false; MAXP]; MAXP],
            (torque, count, [0; MAXP]),
        );
        let closes = dot(
            sub(cross(d.omega[0], place), cross(d.omega[1], place)),
            [-ONE, 0, 0],
        );
        (d, closes)
    }

    #[test]
    fn a_compressive_front_holds_a_push_its_floor_can_hold_and_is_overwhelmed_by_more() {
        // With no front the two plates close.
        let (free, free_closing) = pressed(0, 1_000_000, 100_000);
        assert!(free_closing > 3_000, "{free_closing}");
        assert_eq!(free.overwhelmed, vec![]);
        // A front that holds more than the forces press with: the
        // plates do not close there, they stay two plates, and nothing
        // gives way.
        let (held, closing) = pressed(120, 1_000_000_000, 100_000);
        assert_eq!(held.overwhelmed, vec![]);
        assert_ne!(held.group[0], held.group[1]);
        assert!((0..free_closing / 20).contains(&closing), "{closing}");
        // The same length of front of plain old floor holds less than
        // that push: it pushes back all it holds, the plates close
        // slower than with none, and it is overwhelmed (two steps of
        // it and it gives way).
        let (broken, slowed) = pressed(120, 1_000_000, 100_000);
        assert_eq!(broken.overwhelmed, vec![(0, 1)]);
        assert!(
            slowed > 0 && slowed < free_closing,
            "{slowed} {free_closing}"
        );
        // Young, thin floor holds less still.
        let (young, faster) = pressed(120, 20_000, 100_000);
        assert_eq!(young.overwhelmed, vec![(0, 1)]);
        assert!(faster > slowed, "{faster} {slowed}");
        // A front never pulls: plates that part are not held.
        let (parting, closing) = pressed(120, 1_000_000_000, -100_000);
        assert_eq!(parting.overwhelmed, vec![]);
        assert!(closing < -3_000, "{closing}");
    }

    #[test]
    fn a_pile_pushes_back_as_the_difference_of_the_squares_of_the_thicknesses() {
        let whole = i64::from(CONTINENT_THICK);
        assert_eq!(pile_weight(whole), 0);
        assert_eq!(pile_weight(whole - 100), 0);
        assert_eq!(pile_weight(2 * whole), 1000);
        // 50 km of crust: (50² - 35²) / (70² - 35²).
        assert_eq!(
            pile_weight(500),
            (500 * 500 - 350 * 350) * 1000 / (3 * 350 * 350)
        );
        assert!(pile_weight(3 * whole) > 2 * pile_weight(2 * whole));
    }
}
