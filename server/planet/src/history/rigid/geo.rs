//! Spherical geometry in integers (D24): points on the unit sphere at
//! length [`ONE`], decisions (which side, do two arcs cross, is a point
//! in a triangle) taken exactly with 128-bit products, never rounded.

use super::*;

/// The triple product `a · (b × c)`, exact: positive when `c` lies to the
/// left of the great circle from `a` to `b`, seen from outside the
/// sphere.
pub(crate) fn det(a: V3, b: V3, c: V3) -> i128 {
    let w = |i: usize| i128::from(a[i]);
    let bx = [i128::from(b[0]), i128::from(b[1]), i128::from(b[2])];
    let cx = [i128::from(c[0]), i128::from(c[1]), i128::from(c[2])];
    w(0) * (bx[1] * cx[2] - bx[2] * cx[1])
        + w(1) * (bx[2] * cx[0] - bx[0] * cx[2])
        + w(2) * (bx[0] * cx[1] - bx[1] * cx[0])
}

/// Whether `x` lies to the left of the arc from `a` to `b` (on the arc
/// counts as left: one fixed rule, so that a point is never on both
/// sides).
pub(crate) fn left_of(a: V3, b: V3, x: V3) -> bool {
    det(a, b, x) >= 0
}

/// Exact dot product (no rescaling), for sign tests.
pub(crate) fn dot_exact(a: V3, b: V3) -> i128 {
    (0..3).map(|i| i128::from(a[i]) * i128::from(b[i])).sum()
}

/// Whether the short arcs `a`–`b` and `c`–`d` cross (each under a
/// quarter of the sphere). Touching at an end counts by the fixed side
/// rule of [`left_of`].
pub(crate) fn crosses(a: V3, b: V3, c: V3, d: V3) -> bool {
    if dot_exact(a, c) <= 0 && dot_exact(a, d) <= 0 {
        return false;
    }
    left_of(a, b, c) != left_of(a, b, d) && left_of(c, d, a) != left_of(c, d, b)
}

/// Where along `a`–`b` the arc `c`–`d` crosses it, ‰ (for ordering).
pub(crate) fn crossing_at(a: V3, b: V3, c: V3, d: V3) -> i64 {
    let da = det(c, d, a);
    let db = det(c, d, b);
    let den = da - db;
    if den == 0 {
        return 500;
    }
    (da * 1000 / den).clamp(0, 1000) as i64
}

/// Where along `a`–`b` the arc `c`–`d` crosses it, in billionths (fine
/// enough to order many crossings on one segment).
pub(crate) fn crossing_fine(a: V3, b: V3, c: V3, d: V3) -> i64 {
    let da = det(c, d, a);
    let db = det(c, d, b);
    let den = da - db;
    if den == 0 {
        return 500_000_000;
    }
    (da * 1_000_000_000 / den).clamp(0, 1_000_000_000) as i64
}

/// The point where the arc `c`–`d` crosses `a`–`b`: the point of `a`–`b`
/// on the plane of `c`–`d`, worked in 128 bits.
pub(crate) fn crossing_point(a: V3, b: V3, c: V3, d: V3) -> V3 {
    let da = det(c, d, a);
    let db = det(c, d, b);
    let (wa, wb) = if da >= 0 { (-db, da) } else { (db, -da) };
    let x: [i128; 3] = std::array::from_fn(|i| i128::from(a[i]) * wa + i128::from(b[i]) * wb);
    let big = x.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let mut shift = 0;
    while (big >> shift) > 1_000_000_000_000 {
        shift += 1;
    }
    let p = normalize(std::array::from_fn(|i| (x[i] >> shift) as i64));
    if p == [0, 0, 0] { mid(a, b) } else { p }
}

/// Whether `x` lies in the triangle `a`, `b`, `c` (either winding).
pub(crate) fn in_triangle(a: V3, b: V3, c: V3, x: V3) -> bool {
    if dot_exact(a, x) <= 0 {
        return false;
    }
    let s = det(a, b, c);
    if s == 0 {
        return false;
    }
    let (p, q, r) = (det(a, b, x), det(b, c, x), det(c, a, x));
    if s > 0 {
        p >= 0 && q >= 0 && r >= 0
    } else {
        p <= 0 && q <= 0 && r <= 0
    }
}

/// The weights of `x` on the triangle `a`, `b`, `c`, ‰ (for a point
/// inside it).
pub(crate) fn weights(a: V3, b: V3, c: V3, x: V3) -> [i64; 3] {
    let (wa, wb, wc) = (det(x, b, c), det(a, x, c), det(a, b, x));
    let sum = wa + wb + wc;
    if sum == 0 {
        return [333, 333, 334];
    }
    let wa = (wa * 1000 / sum) as i64;
    let wb = (wb * 1000 / sum) as i64;
    [wa, wb, 1000 - wa - wb]
}

/// The point halfway along the arc.
pub(crate) fn mid(a: V3, b: V3) -> V3 {
    normalize(add(a, b))
}

/// The point at `t` ‰ along the arc from `a` to `b` (by chord).
pub(crate) fn along(a: V3, b: V3, t: i64) -> V3 {
    normalize(add(scale(a, (1000 - t) * 1000), scale(b, t * 1000)))
}

/// The unit normal to the arc from `a` to `b`, pointing to its left.
pub(crate) fn left_normal(a: V3, b: V3) -> V3 {
    normalize(cross(a, b))
}

/// The turn a plate turning by `omega` (µm a year, a vector along its
/// pole) makes in `d` ticks ([`TICKS_MY`] a million years).
pub(crate) fn stage(omega: V3, d: i64) -> M3 {
    let speed = norm(omega);
    if speed == 0 {
        return IDENTITY;
    }
    rotation(
        normalize(omega),
        speed * d * ONE / (1000 * TICKS_MY * RADIUS_KM),
    )
}

/// A point moved by a velocity `v` (µm a year, tangent at `x`) for
/// `d` ticks, along its great circle.
pub(crate) fn moved(x: V3, v: V3, d: i64) -> V3 {
    let speed = norm(v);
    if speed == 0 {
        return x;
    }
    let axis = normalize(cross(x, v));
    normalize(apply(
        &rotation(axis, speed * d * ONE / (1000 * TICKS_MY * RADIUS_KM)),
        x,
    ))
}

/// The velocity of a point `x` of a plate turning by `omega`, µm a year.
pub(crate) fn velocity(omega: V3, x: V3) -> V3 {
    cross(omega, x)
}

/// A 3 × 3 system solved exactly enough (Cramer's rule in 128 bits, the
/// matrix and the right side scaled together so that no product
/// overflows). `None` when singular.
pub(crate) fn solve3(m: [[i128; 3]; 3], r: [i128; 3]) -> Option<V3> {
    let big = m
        .iter()
        .flatten()
        .chain(r.iter())
        .map(|v| v.abs())
        .max()
        .unwrap_or(0);
    if big == 0 {
        return Some([0; 3]);
    }
    let mut shift = 0;
    while (big >> shift) > 1_000_000_000 {
        shift += 1;
    }
    let m: [[i128; 3]; 3] = m.map(|row| row.map(|v| v >> shift));
    let r: [i128; 3] = r.map(|v| v >> shift);
    let d3 = |a: &[[i128; 3]; 3]| {
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    };
    let d = d3(&m);
    if d == 0 {
        return None;
    }
    let mut out = [0_i64; 3];
    for k in 0..3 {
        let mut c = m;
        for i in 0..3 {
            c[i][k] = r[i];
        }
        out[k] = (d3(&c) / d) as i64;
    }
    Some(out)
}

/// Spherical distance in km, exact enough for any two points (the chord
/// turned into an arc).
/// `km_between(a, b) <= km`, without the square root: the same answer
/// from the squared chord (two points of the sphere, `ONE` long).
pub(crate) fn within_km(a: V3, b: V3, km: i64) -> bool {
    let d = sub(a, b);
    if d.iter().any(|v| v.unsigned_abs() >= 1_500_000_000) || km < 0 {
        return km_between(a, b) <= km;
    }
    let s: i64 = d.iter().map(|&v| v * v).sum();
    // ⌊√s⌋ R / ONE ≤ km ⟺ ⌊√s⌋ < m ⟺ s < m², m = ⌈(km + 1) ONE / R⌉.
    let m = ((km + 1) * ONE + RADIUS_KM - 1) / RADIUS_KM;
    s < m * m
}

pub(crate) fn arc_km(a: V3, b: V3) -> i64 {
    let chord = norm(sub(a, b));
    // arc = 2 asin(chord / 2); asin(y) ≈ y + y³/6 + 3y⁵/40.
    let y = i128::from(chord) / 2;
    let one = i128::from(ONE);
    let y3 = y * y / one * y / one;
    let y5 = y3 * y / one * y / one;
    let s = y + y3 / 6 + 3 * y5 / 40;
    (2 * s * i128::from(RADIUS_KM) / one) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn sides_and_crossings_are_exact() {
        let a = from_lat_lon(0, 0);
        let b = from_lat_lon(0, 100);
        let n = from_lat_lon(10, 50);
        let s = from_lat_lon(-10, 50);
        assert!(left_of(a, b, n));
        assert!(!left_of(a, b, s));
        assert!(crosses(a, b, n, s));
        assert!(!crosses(a, b, n, from_lat_lon(20, 50)));
        let t = crossing_at(a, b, n, s);
        assert!((450..=550).contains(&t), "{t}");
        assert!(in_triangle(a, b, n, from_lat_lon(3, 50)));
        assert!(!in_triangle(a, b, n, from_lat_lon(-3, 50)));
    }

    #[test]
    fn a_stage_turns_a_point_by_its_speed() {
        // 100 mm a year for 5 My: 500 km along the equator.
        let omega = [0, 0, 100_000];
        let x = from_lat_lon(0, 0);
        let y = apply(&stage(omega, 5 * TICKS_MY), x);
        let km = arc_km(x, y);
        assert!((495..=505).contains(&km), "{km}");
        let v = velocity(omega, x);
        let z = moved(x, v, 5 * TICKS_MY);
        assert!(km_between(y, z) < 2);
    }

    #[test]
    fn a_small_system_is_solved() {
        let m =
            [[4, 1, 0], [1, 3, 0], [0, 0, 2]].map(|r: [i128; 3]| r.map(|v| v * 1_000_000_000_000));
        let r = [9, 7, 4].map(|v: i128| v * 1_000_000_000_000_000);
        let x = solve3(m, r).expect("regular");
        assert_eq!(x, [1_818, 1_727, 2_000]);
    }
}

#[cfg(test)]
mod within_tests {
    use super::*;

    #[test]
    fn within_km_says_what_km_between_says() {
        let mut x = 12_345_u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % 2_000_001) as i64 - 1_000_000
        };
        for _ in 0..20_000 {
            let a = normalize([next(), next(), next()]);
            let b = normalize(add(a, [next() / 20, next() / 20, next() / 20]));
            let k = km_between(a, b);
            for km in [k - 1, k, k + 1, 0, 70, 130] {
                assert_eq!(
                    within_km(a, b, km),
                    km_between(a, b) <= km,
                    "{a:?} {b:?} {km}"
                );
            }
        }
    }
}
