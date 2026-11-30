//! A ridge laid square to its parting (the rigid model). Two plates part
//! by a turn about their relative pole: a ridge's segments lie on great
//! circles through that pole (square to the parting), its transform
//! faults on small circles about it (along the parting). A line torn
//! askew becomes a staircase of the two; a line within 30° of square
//! spreads obliquely, as the Reykjanes ridge does.

use super::*;

/// A line is first straightened where it strays less than this from a
/// straight piece, km (a tear runs straight, as a crack does).
pub(crate) const TAUT_KM: i64 = 50;
/// A staircase strays at most this far from the line it replaces, km
/// (decided by us: it sets how far apart transform faults stand).
const STAIR_KM: i64 = 100;
/// A ridge laid square again is first straightened past its old
/// staircase, km.
pub(crate) const RESQUARE_KM: i64 = STAIR_KM + 20;
/// A piece within this angle of square spreads obliquely: cos 30°, ‰.
const OBLIQUE_COS: i64 = 866;
/// A piece within this angle of the parting is a transform fault: sin
/// 10°, ‰.
const SLIDE_COS: i64 = 174;

/// How far `x` lies from the great circle through `a` and `b`, km.
fn off_km(a: V3, b: V3, x: V3) -> i64 {
    let n = cross(a, b);
    let len = norm(n).max(1);
    let d = det(a, b, x).abs() / i128::from(ONE);
    (d * i128::from(RADIUS_KM) / i128::from(len)) as i64
}

/// The points of a line kept by Douglas and Peucker at `tol` km.
pub(crate) fn taut(pts: &[V3], tol: i64) -> Vec<usize> {
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0, pts.len() - 1)];
    while let Some((i, j)) = stack.pop() {
        if j <= i + 1 {
            continue;
        }
        let (mut far, mut at) = (-1, i);
        for k in i + 1..j {
            let d = off_km(pts[i], pts[j], pts[k]);
            if d > far {
                far = d;
                at = k;
            }
        }
        if far > tol {
            keep[at] = true;
            stack.push((i, at));
            stack.push((at, j));
        }
    }
    (0..pts.len()).filter(|&k| keep[k]).collect()
}

/// A point at height `u` above the pole's equator (`u = x·E`, at
/// [`ONE`]) on the meridian through the unit horizontal direction `h`.
fn at(pole: V3, u: i64, h: V3) -> V3 {
    let rest = (i128::from(ONE) * i128::from(ONE) - i128::from(u) * i128::from(u))
        .max(0)
        .cast_unsigned()
        .isqrt() as i64;
    normalize(add(scale(pole, u), scale(h, rest)))
}

fn horizontal(pole: V3, x: V3) -> V3 {
    normalize(sub(x, scale(pole, dot(x, pole))))
}

/// The line `pts` laid square to a parting about `pole`.
pub(crate) fn squared(pts: &[V3], pole: V3, tol: i64) -> Vec<Vx> {
    let keys = taut(pts, tol);
    let mut out: Vec<Vx> = vec![Vx::at(pts[0])];
    out[0].corner = true;
    let push = |p: V3, transform_before: bool, out: &mut Vec<Vx>| {
        if let Some(last) = out.last_mut() {
            if arc_km(last.p, p) < 2 {
                return;
            }
            last.transform = transform_before;
        }
        let mut v = Vx::at(p);
        v.corner = true;
        out.push(v);
    };
    for w in keys.windows(2) {
        let (a, b) = (pts[w[0]], pts[w[1]]);
        let m = mid(a, b);
        let toward = normalize(tangent(m, pole));
        let dir = normalize(tangent(m, sub(b, a)));
        let along_meridian = dot(dir, toward).abs() * 1000 / ONE;
        let len = arc_km(a, b);
        if along_meridian >= OBLIQUE_COS || toward == [0; 3] {
            push(b, false, &mut out);
            continue;
        }
        if along_meridian < SLIDE_COS {
            push(b, true, &mut out);
            continue;
        }
        let sin = ((1_000_000 - along_meridian * along_meridian) as i64).isqrt();
        // A piece that strays less than a step from square stays oblique.
        let k = (len * sin / 1000 + STAIR_KM) / (2 * STAIR_KM);
        if k < 2 {
            push(b, false, &mut out);
            continue;
        }
        let (ua, ub) = (dot(a, pole), dot(b, pole));
        let (ha, hb) = (horizontal(pole, a), horizontal(pole, b));
        let h = |j: i64| normalize(add(scale(ha, (k - 1 - j) * 1000), scale(hb, j * 1000)));
        for j in 0..k {
            let u1 = ua + (ub - ua) * (j + 1) / k;
            let end = if j + 1 == k { b } else { at(pole, u1, h(j)) };
            push(end, false, &mut out);
            if j + 1 < k {
                push(at(pole, u1, h(j + 1)), true, &mut out);
            }
        }
    }
    let last = out.len() - 1;
    out[last].p = *pts.last().expect("a line");
    out[last].transform = false;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_lat_lon;

    #[test]
    fn a_line_askew_to_the_parting_becomes_a_staircase() {
        // The pole at the north pole: segments run north–south, faults
        // east–west. A line from (0°, 0°) to (10°, 10°), 45° askew.
        let pole = [0, 0, ONE];
        let pts: Vec<V3> = (0..=20).map(|k| from_lat_lon(5 * k, 5 * k)).collect();
        let v = squared(&pts, pole, TAUT_KM);
        assert!(v.len() > 4, "{}", v.len());
        for w in v.windows(2) {
            let (a, b) = (w[0].p, w[1].p);
            let (la, lb) = (latitude(a), latitude(b));
            let (oa, ob) = (longitude(a), longitude(b));
            if w[0].transform {
                assert!((la - lb).abs() <= 1, "a fault runs along the parting");
            } else {
                // Square to it, or a piece too short to step, left askew.
                assert!(
                    (oa - ob).abs() <= 1 || arc_km(a, b) < 2 * STAIR_KM,
                    "a segment runs square to it"
                );
            }
        }
    }
}
