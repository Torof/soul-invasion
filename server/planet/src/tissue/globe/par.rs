//! The planet's work shared between threads (hybrid plan, step 3, 2
//! December 2026), `std::thread::scope` only.
//!
//! Every loop is cut into the same chunks of [`CHUNK`] items whatever
//! the number of threads; each thread takes the next chunk not yet taken
//! (a slow core, or one the machine lends to another run, takes fewer),
//! and what each chunk returns comes back in the chunks' order. A sum is made chunk by chunk, then over the
//! chunks in their order: the same grouping on one thread or on many.
//! What threads scatter into vectors of their own (a link's force into
//! its cells) is added cell by cell at the end: integers, so the same in
//! any order (D24). The planet is the same to the bit whatever the
//! threads.
//!
//! The threads: `PLANET_THREADS`, else every core but four (the
//! vivarium's run slots), at most eight.

use std::cell::Cell;
use std::ops::Range;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

/// What the shared loops did since the program began: a probe's measure
/// of what is shared and what threads cost (counted, never read back by
/// the model).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shared {
    /// Shared loops run (outermost only).
    pub loops: u64,
    /// Threads started for them.
    pub spawned: u64,
    /// Time inside them, ns.
    pub inside_ns: u64,
    /// Shared loops started inside another (run on its thread).
    pub nested: u64,
}

static LOOPS: AtomicU64 = AtomicU64::new(0);
static SPAWNED: AtomicU64 = AtomicU64::new(0);
static INSIDE_NS: AtomicU64 = AtomicU64::new(0);
static NESTED: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Inside a shared loop on this thread.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// What the shared loops did so far.
pub fn shared() -> Shared {
    Shared {
        loops: LOOPS.load(Ordering::Relaxed),
        spawned: SPAWNED.load(Ordering::Relaxed),
        inside_ns: INSIDE_NS.load(Ordering::Relaxed),
        nested: NESTED.load(Ordering::Relaxed),
    }
}

/// Counts one shared loop of `t` threads around `f`.
fn counted<R>(t: usize, f: impl FnOnce() -> R) -> R {
    if DEPTH.get() > 0 {
        NESTED.fetch_add(1, Ordering::Relaxed);
        return f();
    }
    DEPTH.set(1);
    let clock = Instant::now();
    let r = f();
    INSIDE_NS.fetch_add(
        u64::try_from(clock.elapsed().as_nanos()).unwrap_or(u64::MAX),
        Ordering::Relaxed,
    );
    LOOPS.fetch_add(1, Ordering::Relaxed);
    SPAWNED.fetch_add(t as u64 - 1, Ordering::Relaxed);
    DEPTH.set(0);
    r
}

/// Items a chunk.
pub(crate) const CHUNK: usize = 2048;

#[cfg(test)]
thread_local! {
    /// A test's own thread count (0: the rule's).
    static FORCED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The threads to use.
pub(crate) fn threads() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    #[cfg(test)]
    {
        let t = FORCED.get();
        if t > 0 {
            return t;
        }
    }
    *N.get_or_init(|| {
        std::env::var("PLANET_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| {
                let all = std::thread::available_parallelism().map_or(1, usize::from);
                all.saturating_sub(FREE).min(MOST)
            })
            .max(1)
    })
}

/// Cores left to the vivarium's runs (its four run slots, one thread
/// each), and the most threads by default: past 8, the one-thread share
/// (6.5 to 8.4 % of an evaluation) and the threads' start (35 to 50 µs
/// each) leave little to gain (step 3b, 2 December 2026).
const FREE: usize = 4;
const MOST: usize = 8;

/// `f` run with `t` threads for the loops it starts on this thread.
#[cfg(test)]
pub(crate) fn with_threads<R>(t: usize, f: impl FnOnce() -> R) -> R {
    FORCED.set(t);
    let r = f();
    FORCED.set(0);
    r
}

/// A fast hasher for the multigrid's maps of integer keys (the rule of
/// the Rust compiler's `FxHasher`): the maps are only looked up and filled,
/// never walked, so the hash changes the time and nothing else.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Fx(u64);

impl Fx {
    fn eat(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl std::hash::Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.eat(u64::from(b));
        }
    }
    fn write_u8(&mut self, x: u8) {
        self.eat(u64::from(x));
    }
    fn write_u32(&mut self, x: u32) {
        self.eat(u64::from(x));
    }
    fn write_u64(&mut self, x: u64) {
        self.eat(x);
    }
    fn write_usize(&mut self, x: usize) {
        self.eat(x as u64);
    }
}

/// A map hashed by [`Fx`].
pub(crate) type FxMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Fx>>;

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
    counted(t, || each_on(n, c, t, &state, &work))
}

fn each_on<S: Send, R: Send>(
    n: usize,
    c: usize,
    t: usize,
    state: &(impl Fn() -> S + Sync),
    work: &(impl Fn(&mut S, Range<usize>) -> R + Sync),
) -> (Vec<S>, Vec<R>) {
    if t == 1 {
        let mut s = state();
        let results = (0..c)
            .map(|k| work(&mut s, k * CHUNK..((k + 1) * CHUNK).min(n)))
            .collect();
        return (vec![s], results);
    }
    let next = AtomicUsize::new(0);
    let run = || -> (S, Vec<(usize, R)>) {
        let mut s = state();
        let mut out = Vec::new();
        loop {
            let k = next.fetch_add(1, Ordering::Relaxed);
            if k >= c {
                break;
            }
            out.push((k, work(&mut s, k * CHUNK..((k + 1) * CHUNK).min(n))));
        }
        (s, out)
    };
    let parts: Vec<(S, Vec<(usize, R)>)> = std::thread::scope(|scope| {
        let run = &run;
        let handles: Vec<_> = (1..t).map(|_| scope.spawn(run)).collect();
        let mut parts = vec![run()];
        parts.extend(
            handles
                .into_iter()
                .map(|h| h.join().expect("a worker thread")),
        );
        parts
    });
    // Back in the chunks' order, whichever thread made each.
    let mut states = Vec::with_capacity(t);
    let mut slots: Vec<Option<R>> = (0..c).map(|_| None).collect();
    for (s, out) in parts {
        states.push(s);
        for (k, r) in out {
            slots[k] = Some(r);
        }
    }
    let results = slots
        .into_iter()
        .map(|r| r.expect("a chunk's result"))
        .collect();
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
    counted(t, || for_each_on(items, c, t, &work));
}

fn for_each_on<T: Send>(
    items: &mut [T],
    c: usize,
    t: usize,
    work: &(impl Fn(usize, &mut T) + Sync),
) {
    if t == 1 {
        for (i, x) in items.iter_mut().enumerate() {
            work(i, x);
        }
        return;
    }
    let parts: Vec<Mutex<Option<&mut [T]>>> = items
        .chunks_mut(CHUNK)
        .map(|p| Mutex::new(Some(p)))
        .collect();
    let next = AtomicUsize::new(0);
    let run = || loop {
        let k = next.fetch_add(1, Ordering::Relaxed);
        if k >= c {
            break;
        }
        let part = parts[k]
            .lock()
            .expect("a chunk")
            .take()
            .expect("a chunk taken once");
        for (i, x) in part.iter_mut().enumerate() {
            work(k * CHUNK + i, x);
        }
    };
    std::thread::scope(|scope| {
        let run = &run;
        let handles: Vec<_> = (1..t).map(|_| scope.spawn(run)).collect();
        run();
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
