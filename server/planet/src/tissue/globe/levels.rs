//! The levels of rigid motions: nodes (a merged group of cells, or a
//! whole plate) that move rigidly, three unknowns each (a rotation `Ω` on
//! the sphere; a translation and a turn on the flat sheet), with their
//! own 3 × 3 blocks and the blocks between them. A rigid motion of a
//! merged group is the same vector for all its parts, so a coarser level
//! is the sum of the blocks below (Galerkin's operator with the identity
//! between levels). These are the plates' balance between evaluations
//! (the hybrid's blocks) and the coarse levels of the multigrid that
//! preconditions an evaluation: the plan's "the coarsest level of the
//! multigrid is these rotations".

use std::collections::HashMap;

use super::par;

/// A 3 × 3 block, row by row.
pub(crate) type B3 = [i128; 9];

/// `B p`.
pub(crate) fn mul(b: &B3, p: [i128; 3]) -> [i128; 3] {
    [
        b[0] * p[0] + b[1] * p[1] + b[2] * p[2],
        b[3] * p[0] + b[4] * p[1] + b[5] * p[2],
        b[6] * p[0] + b[7] * p[1] + b[8] * p[2],
    ]
}

/// `Bᵀ p`.
pub(crate) fn mul_t(b: &B3, p: [i128; 3]) -> [i128; 3] {
    [
        b[0] * p[0] + b[3] * p[1] + b[6] * p[2],
        b[1] * p[0] + b[4] * p[1] + b[7] * p[2],
        b[2] * p[0] + b[5] * p[1] + b[8] * p[2],
    ]
}

/// The bits above 2^`keep` in the largest of some numbers.
fn excess(xs: impl Iterator<Item = i128>, keep: u32) -> u32 {
    let m = xs.map(i128::unsigned_abs).max().unwrap_or(0);
    (128 - m.leading_zeros()).saturating_sub(keep)
}

/// A block's inverse, kept as its adjugate and determinant scaled down
/// to 30 bits (a smoother's precision), and the shift taken; a block
/// with a direction it does not see (the turn of a lone cell about its
/// own centre) is first lifted by a ten-millionth of its trace there.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Inv {
    adj: B3,
    det: i128,
    shift: u32,
}

impl Inv {
    pub(crate) fn new(b: &B3) -> Self {
        let tr = (b[0] + b[4] + b[8]).max(1);
        let mut m = *b;
        let lift = (tr >> 23).max(1);
        for k in [0, 4, 8] {
            m[k] += lift;
        }
        let shift = excess(m.iter().copied(), 30);
        let m = m.map(|v| v >> shift);
        let adj = [
            m[4] * m[8] - m[5] * m[7],
            m[2] * m[7] - m[1] * m[8],
            m[1] * m[5] - m[2] * m[4],
            m[5] * m[6] - m[3] * m[8],
            m[0] * m[8] - m[2] * m[6],
            m[2] * m[3] - m[0] * m[5],
            m[3] * m[7] - m[4] * m[6],
            m[1] * m[6] - m[0] * m[7],
            m[0] * m[4] - m[1] * m[3],
        ];
        let det = (m[0] * adj[0] + m[1] * adj[3] + m[2] * adj[6]).max(1);
        Self { adj, det, shift }
    }

    /// `B⁻¹ e`.
    pub(crate) fn solve(&self, e: [i128; 3]) -> [i128; 3] {
        let t = excess(e.iter().copied(), 60);
        let e = e.map(|v| v >> t);
        let y = mul(&self.adj, e);
        y.map(|v| {
            let q = v / self.det;
            // Back to the block's scale: × 2^t / 2^shift.
            if t >= self.shift {
                q << (t - self.shift)
            } else {
                q >> (self.shift - t)
            }
        })
    }
}

/// A node's place: face, box column and row, cluster.
pub(crate) type Key = (u8, u32, u32, u32);

/// One level.
pub(crate) struct RLevel {
    pub(crate) diag: Vec<B3>,
    /// Blocks between two nodes `a < b`: row `a`, column `b`.
    pub(crate) off: Vec<(u32, u32, B3)>,
    pub(crate) key: Vec<Key>,
    inv: Vec<Inv>,
    /// The smoother's damping, ppm.
    omega: i128,
}

/// Millionths.
pub(crate) const PPM: i128 = 1_000_000;
/// Power iterations that read a level's `λmax(D⁻¹ A)`.
pub(crate) const POWER_STEPS: usize = 12;

/// A power iteration on `D⁻¹ A` (Golub and Van Loan, § 8.2): its last
/// ratio `|y| / |x|`, and the scale that brings `y` back to about a
/// thousand a component.
#[derive(Debug, Default)]
pub(crate) struct Power {
    lam_ppm: i128,
    big: i128,
}

/// A vector's sum of squares, its entries shifted down by `sh` first.
fn squares(v: &[i128], sh: u32) -> i128 {
    v.iter()
        .map(|&a| (a >> sh) * (a >> sh))
        .fold(0_i128, i128::saturating_add)
}

impl Power {
    /// Reads `|y| / |x|`.
    pub(crate) fn read(&mut self, x: impl Iterator<Item = i128>, y: impl Iterator<Item = i128>) {
        let (x, y): (Vec<i128>, Vec<i128>) = (x.collect(), y.collect());
        let top = |v: &[i128]| v.iter().map(|a| a.unsigned_abs()).max().unwrap_or(0);
        let (tx, ty) = (top(&x), top(&y));
        self.big = ty.min(i128::MAX.cast_unsigned()).cast_signed().max(1);
        // Both shifted alike to 30 bits at most, so the squares fit
        // (times 10¹², for a ratio in 10⁻¹²).
        let sh = (128 - tx.max(ty).leading_zeros()).saturating_sub(30);
        let (nx, ny) = (squares(&x, sh), squares(&y, sh));
        self.lam_ppm = if nx == 0 {
            0
        } else {
            (ny.saturating_mul(PPM * PPM) / nx)
                .cast_unsigned()
                .isqrt()
                .cast_signed()
        };
    }

    /// An entry of `y` brought back to about a thousand at most.
    pub(crate) fn down(&self, a: i128) -> i128 {
        a * 1000 / self.big
    }

    /// The damping `4 / (3 λmax)`, ppm, λmax read a tenth high (a power
    /// iteration reads it from below) and never under ½.
    pub(crate) fn omega(&self) -> i128 {
        let lam = (self.lam_ppm * 11 / 10).max(PPM / 2);
        4 * PPM * PPM / (3 * lam)
    }
}

impl RLevel {
    pub(crate) fn new(diag: Vec<B3>, off: Vec<(u32, u32, B3)>, key: Vec<Key>) -> Self {
        let inv = par::map(diag.len(), |i| Inv::new(&diag[i]));
        let mut lv = Self {
            diag,
            off,
            key,
            inv,
            omega: 0,
        };
        let n = lv.len();
        let mut x: Vec<[i128; 3]> = (0..n)
            .map(|i| {
                [0, 1, 2].map(|a| i128::from(crate::hash(&[0x5eed, i as u64, a]) % 2001) - 1000)
            })
            .collect();
        let mut lam = Power::default();
        for _ in 0..POWER_STEPS {
            let h = lv.apply(&x);
            let y: Vec<[i128; 3]> = par::map(n, |i| lv.inv[i].solve(h[i]));
            lam.read(x.iter().flatten().copied(), y.iter().flatten().copied());
            x = y.iter().map(|w| w.map(|a| lam.down(a))).collect();
        }
        lv.omega = lam.omega();
        lv
    }

    /// The nodes.
    pub(crate) fn len(&self) -> usize {
        self.diag.len()
    }

    /// `A p` (the blocks between nodes chunk by chunk on the threads).
    pub(crate) fn apply(&self, p: &[[i128; 3]]) -> Vec<[i128; 3]> {
        let mut h = par::scatter(
            p.len(),
            self.off.len(),
            add3,
            |h: &mut [[i128; 3]], range| {
                for &(a, b, ref m) in &self.off[range] {
                    let (a, b) = (a as usize, b as usize);
                    let x = mul(m, p[b]);
                    let y = mul_t(m, p[a]);
                    for k in 0..3 {
                        h[a][k] += x[k];
                        h[b][k] += y[k];
                    }
                }
            },
        );
        par::for_each(&mut h, |i, hi| {
            let d = mul(&self.diag[i], p[i]);
            for k in 0..3 {
                hi[k] += d[k];
            }
        });
        h
    }

    /// Damped block-Jacobi sweeps on `A z = r`, from `z` (ω = 4 / (3
    /// λmax(D⁻¹ A)), read when the level is built).
    pub(crate) fn smooth(&self, r: &[[i128; 3]], z: &mut [[i128; 3]], sweeps: usize) {
        for _ in 0..sweeps {
            let h = self.apply(z);
            par::for_each(z, |i, zi| {
                let e = [r[i][0] - h[i][0], r[i][1] - h[i][1], r[i][2] - h[i][2]];
                let d = self.inv[i].solve(e);
                for k in 0..3 {
                    zi[k] += d[k] * self.omega / PPM;
                }
            });
        }
    }

    /// The level below: boxes twice as wide (then the faces merged), a
    /// node for each box and cluster, its blocks the sums of its nodes'
    /// and of the blocks between them; none once a node is a whole
    /// cluster.
    pub(crate) fn coarse(&self) -> Option<(Self, Vec<u32>)> {
        let n = self.len();
        let mut key = self.key.clone();
        loop {
            if key
                .iter()
                .all(|&(f, bx, by, _)| f == 0 && bx == 0 && by == 0)
            {
                return None;
            }
            let boxes = key.iter().any(|&(_, bx, by, _)| bx > 0 || by > 0);
            let mut ids: HashMap<Key, u32> = HashMap::new();
            let mut keys = Vec::new();
            let mut up = Vec::with_capacity(n);
            for &(f, bx, by, g) in &key {
                let k = if boxes {
                    (f, bx / 2, by / 2, g)
                } else {
                    (0, 0, 0, g)
                };
                let next = keys.len() as u32;
                let id = *ids.entry(k).or_insert_with(|| {
                    keys.push(k);
                    next
                });
                up.push(id);
            }
            let m = keys.len();
            if m == n {
                key = keys;
                continue;
            }
            let mut diag = vec![[0_i128; 9]; m];
            for i in 0..n {
                let a = up[i] as usize;
                for k in 0..9 {
                    diag[a][k] += self.diag[i][k];
                }
            }
            let mut at: HashMap<(u32, u32), usize> = HashMap::new();
            let mut off: Vec<(u32, u32, B3)> = Vec::new();
            for &(a, b, ref t) in &self.off {
                let (ca, cb) = (up[a as usize], up[b as usize]);
                if ca == cb {
                    // Inside a node: both halves of the pair land on its
                    // own block.
                    let d = &mut diag[ca as usize];
                    for r in 0..3 {
                        for c in 0..3 {
                            d[r * 3 + c] += t[r * 3 + c] + t[c * 3 + r];
                        }
                    }
                    continue;
                }
                let (lo, hi, tr) = if ca < cb {
                    (ca, cb, *t)
                } else {
                    (cb, ca, transpose(t))
                };
                let e = *at.entry((lo, hi)).or_insert_with(|| {
                    off.push((lo, hi, [0; 9]));
                    off.len() - 1
                });
                for k in 0..9 {
                    off[e].2[k] += tr[k];
                }
            }
            return Some((Self::new(diag, off, keys), up));
        }
    }
}

/// `a += b`, three by three.
pub(crate) fn add3(a: &mut [i128; 3], b: &[i128; 3]) {
    for k in 0..3 {
        a[k] += b[k];
    }
}

pub(crate) fn transpose(t: &B3) -> B3 {
    [t[0], t[3], t[6], t[1], t[4], t[7], t[2], t[5], t[8]]
}

/// The multigrid of rigid motions: a level and those below it.
pub(crate) struct Ladder {
    pub(crate) levels: Vec<RLevel>,
    pub(crate) ups: Vec<Vec<u32>>,
}

impl Ladder {
    pub(crate) fn new(first: RLevel) -> Self {
        let mut levels = vec![first];
        let mut ups = Vec::new();
        while let Some((c, up)) = levels[levels.len() - 1].coarse() {
            levels.push(c);
            ups.push(up);
        }
        Self { levels, ups }
    }

    /// A V-cycle from level `l`.
    pub(crate) fn vcycle(&self, l: usize, r: &[[i128; 3]]) -> Vec<[i128; 3]> {
        let lv = &self.levels[l];
        let n = r.len();
        let mut z = vec![[0_i128; 3]; n];
        if l + 1 == self.levels.len() {
            lv.smooth(r, &mut z, 40);
            return z;
        }
        lv.smooth(r, &mut z, 2);
        let h = lv.apply(&z);
        let up = &self.ups[l];
        let m = self.levels[l + 1].len();
        let c = par::scatter(m, n, add3, |c: &mut [[i128; 3]], range| {
            for i in range {
                for k in 0..3 {
                    c[up[i] as usize][k] += r[i][k] - h[i][k];
                }
            }
        });
        let e = self.vcycle(l + 1, &c);
        par::for_each(&mut z, |i, zi| {
            for k in 0..3 {
                zi[k] += e[up[i] as usize][k];
            }
        });
        lv.smooth(r, &mut z, 2);
        z
    }
}

/// The conjugate gradient on the plates' level, preconditioned by the
/// V-cycle, from zero: done when the preconditioned residual rᵀM⁻¹r has
/// fallen by `share` ppm squared (its scale is the step's, whatever the
/// forces'). Every ten steps the residual is computed again from the
/// operator (residual replacement, van der Vorst and Ye 2000): the
/// carried one drifts in the rounding; if the true one has grown past
/// four times it, the best iterate so far is returned. Its steps.
///
/// Its products of a force by a motion shift each by its own scale,
/// fixed at the start (a motion is small beside a force: both shifted
/// alike, the motion read zero and the solve stopped at once).
/// `a / b` in 2^-24 fixed point, both shifted down alike first if `a`
/// would overflow.
fn ratio24(a: i128, b: i128) -> i128 {
    let s = (128 - a.unsigned_abs().leading_zeros() + 25).saturating_sub(126);
    ((a >> s) << 24) / (b >> s).max(1)
}

pub(crate) fn pcg(
    mg: &Ladder,
    r0: &[[i128; 3]],
    share: i128,
    cap: usize,
) -> (Vec<[i128; 3]>, usize) {
    let a = &mg.levels[0];
    let n = r0.len();
    let bits = |x: &[[i128; 3]]| -> u32 {
        128 - x
            .iter()
            .flatten()
            .map(|v| v.unsigned_abs())
            .max()
            .unwrap_or(0)
            .leading_zeros()
    };
    let mut d = vec![[0_i128; 3]; n];
    let mut r = r0.to_vec();
    let mut p = mg.vcycle(0, &r);
    let (sf, sv) = (bits(r0).saturating_sub(52), bits(&p).saturating_sub(52));
    // A force by a motion; a force by a force (shifted 4 bits more).
    let dot = |f: &[[i128; 3]], v: &[[i128; 3]]| -> i128 {
        (0..n)
            .map(|i| {
                (0..3)
                    .map(|k| (f[i][k] >> sf).saturating_mul(v[i][k] >> sv))
                    .fold(0_i128, i128::saturating_add)
            })
            .fold(0_i128, i128::saturating_add)
    };
    let sq = |f: &[[i128; 3]]| -> i128 {
        (0..n)
            .map(|i| {
                (0..3)
                    .map(|k| (f[i][k] >> (sf + 4)).pow(2))
                    .fold(0_i128, i128::saturating_add)
            })
            .fold(0_i128, i128::saturating_add)
    };
    let mut rz = dot(&r, &p);
    let tol = rz / 1_000_000 * share / 1_000_000 * share;
    let (mut best, mut best_rr) = (d.clone(), sq(r0));
    for it in 0..cap {
        if rz <= tol || rz <= 0 {
            return (d, it);
        }
        let h = a.apply(&p);
        let php = dot(&h, &p);
        if php <= 0 {
            return (d, it);
        }
        // α = rz / php in 2^-24 fixed point.
        let alpha = ratio24(rz, php);
        for i in 0..n {
            for k in 0..3 {
                d[i][k] += (alpha * p[i][k]) >> 24;
                r[i][k] -= (alpha * h[i][k]) >> 24;
            }
        }
        if (it + 1) % 10 == 0 {
            let ad = a.apply(&d);
            let carried = sq(&r);
            for i in 0..n {
                for k in 0..3 {
                    r[i][k] = r0[i][k] - ad[i][k];
                }
            }
            let rr = sq(&r);
            if rr < best_rr {
                (best, best_rr) = (d.clone(), rr);
            }
            if rr > carried.saturating_mul(4) && rr > best_rr {
                return (best, it + 1);
            }
        }
        let z = mg.vcycle(0, &r);
        let rz1 = dot(&r, &z);
        let beta = ratio24(rz1, rz);
        for i in 0..n {
            for k in 0..3 {
                p[i][k] = z[i][k] + ((beta * p[i][k]) >> 24);
            }
        }
        rz = rz1;
    }
    (d, cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_inverts() {
        let b: B3 = [
            4_000_000, 1_000_000, 0, 1_000_000, 3_000_000, 0, 0, 0, 2_000_000,
        ];
        let x = [7_000_i128, -3_000, 11_000];
        let e = mul(&b, x);
        let y = Inv::new(&b).solve(e);
        for k in 0..3 {
            assert!((y[k] - x[k]).abs() <= x[k].abs() / 1000 + 2, "{y:?}");
        }
    }
}
