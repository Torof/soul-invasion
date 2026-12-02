//! The planet's work shared between threads (hybrid plan, step 3, 2
//! December 2026), `std::thread::scope` only.
//!
//! Every loop is cut into the same chunks of [`CHUNK`] items whatever
//! the number of threads; the chunks are dealt to the threads in turn
//! (chunk `c` to thread `c mod t`), and what each chunk returns comes
//! back in the chunks' order. A sum is made chunk by chunk, then over the
//! chunks in their order: the same grouping on one thread or on many.
//! What threads scatter into vectors of their own (a link's force into
//! its cells) is added cell by cell at the end: integers, so the same in
//! any order (D24). The planet is the same to the bit whatever the
//! threads.
//!
//! The threads: `PLANET_THREADS`, else every core (the rigid model's
//! rule).

use std::ops::Range;

/// Items a chunk.
pub(crate) const CHUNK: usize = 2048;

#[cfg(test)]
thread_local! {
    /// A test's own thread count (0: the rule's).
    static FORCED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The threads to use.
pub(crate) fn threads() -> usize {
    #[cfg(test)]
    {
        let t = FORCED.get();
        if t > 0 {
            return t;
        }
    }
    crate::history::rigid_par::threads()
}

/// `f` run with `t` threads for the loops it starts on this thread.
#[cfg(test)]
pub(crate) fn with_threads<R>(t: usize, f: impl FnOnce() -> R) -> R {
    FORCED.set(t);
    let r = f();
    FORCED.set(0);
    r
}

/// The chunks of `0..n`.
fn chunks(n: usize) -> usize {
    n.div_ceil(CHUNK)
}

/// The threads for `c` chunks.
fn team(c: usize) -> usize {
    threads().min(c).max(1)
}

/// `work` on each chunk of `0..n`, each thread with its own `state`
/// (made by `state`); the threads' states, and the chunks' results in
/// the chunks' order.
pub(crate) fn each<S: Send, R: Send>(
    n: usize,
    state: impl Fn() -> S + Sync,
    work: impl Fn(&mut S, Range<usize>) -> R + Sync,
) -> (Vec<S>, Vec<R>) {
    let c = chunks(n);
    let t = team(c);
    let run = |w: usize| -> (S, Vec<R>) {
        let mut s = state();
        let out = (w..c)
            .step_by(t)
            .map(|k| work(&mut s, k * CHUNK..((k + 1) * CHUNK).min(n)))
            .collect();
        (s, out)
    };
    let parts: Vec<(S, Vec<R>)> = if t == 1 {
        vec![run(0)]
    } else {
        std::thread::scope(|scope| {
            let run = &run;
            let handles: Vec<_> = (1..t).map(|w| scope.spawn(move || run(w))).collect();
            let mut parts = vec![run(0)];
            parts.extend(
                handles
                    .into_iter()
                    .map(|h| h.join().expect("a worker thread")),
            );
            parts
        })
    };
    // Back in the chunks' order: chunk k is thread k mod t's (k / t)th.
    let mut states = Vec::with_capacity(t);
    let mut outs: Vec<std::vec::IntoIter<R>> = Vec::with_capacity(t);
    for (s, o) in parts {
        states.push(s);
        outs.push(o.into_iter());
    }
    let mut results = Vec::with_capacity(c);
    for k in 0..c {
        results.push(outs[k % t].next().expect("a chunk's result"));
    }
    (states, results)
}

/// `work` on every item of `0..n`, the results in order.
pub(crate) fn map<R: Send>(n: usize, work: impl Fn(usize) -> R + Sync) -> Vec<R> {
    let (_, parts) = each(n, || (), |(), r| r.map(&work).collect::<Vec<R>>());
    let mut out = Vec::with_capacity(n);
    for p in parts {
        out.extend(p);
    }
    out
}

/// `work` on every item of `items`, with its index.
pub(crate) fn for_each<T: Send>(items: &mut [T], work: impl Fn(usize, &mut T) + Sync) {
    let c = chunks(items.len());
    let t = team(c);
    if t == 1 {
        for (i, x) in items.iter_mut().enumerate() {
            work(i, x);
        }
        return;
    }
    let mut dealt: Vec<Vec<(usize, &mut [T])>> = (0..t).map(|_| Vec::new()).collect();
    for (k, part) in items.chunks_mut(CHUNK).enumerate() {
        dealt[k % t].push((k * CHUNK, part));
    }
    let run = |list: Vec<(usize, &mut [T])>| {
        for (start, part) in list {
            for (i, x) in part.iter_mut().enumerate() {
                work(start + i, x);
            }
        }
    };
    std::thread::scope(|scope| {
        let run = &run;
        let mut dealt = dealt.into_iter();
        let first = dealt.next().expect("a thread's chunks");
        let handles: Vec<_> = dealt.map(|list| scope.spawn(move || run(list))).collect();
        run(first);
        for h in handles {
            h.join().expect("a worker thread");
        }
    });
}

/// The sum of `work` over `0..n`, saturating as the serial sums it
/// replaces: chunk by chunk, then over the chunks in order.
pub(crate) fn sum(n: usize, work: impl Fn(usize) -> i128 + Sync) -> i128 {
    let (_, parts) = each(
        n,
        || (),
        |(), r| r.map(&work).fold(0_i128, i128::saturating_add),
    );
    parts.into_iter().fold(0_i128, i128::saturating_add)
}

/// The sum of `work` over `0..n`, wrapping as the serial sums it
/// replaces (an integer sum: the same in any order).
pub(crate) fn total(n: usize, work: impl Fn(usize) -> i128 + Sync) -> i128 {
    let (_, parts) = each(n, || (), |(), r| r.map(&work).sum::<i128>());
    parts.into_iter().sum()
}

/// What `work` scatters from each chunk of `0..m` into a vector of `len`
/// zeros, added up: each thread scatters into its own vector, and the
/// vectors are added item by item (integers: the same in any order).
pub(crate) fn scatter<T: Copy + Default + Send + Sync>(
    len: usize,
    m: usize,
    add: impl Fn(&mut T, &T) + Sync,
    work: impl Fn(&mut [T], Range<usize>) + Sync,
) -> Vec<T> {
    let (mut bufs, _) = each(m, || vec![T::default(); len], |b, r| work(b, r));
    let mut out = bufs.swap_remove(0);
    if !bufs.is_empty() {
        for_each(&mut out, |i, x| {
            for b in &bufs {
                add(x, &b[i]);
            }
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chunks_come_back_in_order_and_sums_do_not_depend_on_them() {
        let n = 10 * CHUNK + 7;
        assert_eq!(map(n, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
        let s = sum(n, |i| i128::from(i as u32) * 5 - 7);
        assert_eq!(
            s,
            (0..n).map(|i| i128::from(i as u32) * 5 - 7).sum::<i128>()
        );
        let mut v = vec![0_u64; n];
        for_each(&mut v, |i, x| *x = (i * i) as u64);
        assert!(v.iter().enumerate().all(|(i, &x)| x == (i * i) as u64));
        let got = scatter(
            50,
            n,
            |a: &mut i64, b: &i64| *a += *b,
            |b, r| {
                for i in r {
                    b[i % 50] += i as i64;
                }
            },
        );
        let mut want = vec![0_i64; 50];
        for i in 0..n {
            want[i % 50] += i as i64;
        }
        assert_eq!(got, want);
    }
}
