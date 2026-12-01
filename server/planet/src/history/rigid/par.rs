//! Work shared between threads (`std::thread::scope` only): the items
//! cut into contiguous runs, one run a thread, the results put back in
//! the items' order whatever thread made them, so that a planet is the
//! same on one thread or on many.

use std::ops::Range;

/// Fewer items than this a thread are done on one.
const LEAST: usize = 512;

/// The threads to use: `PLANET_THREADS`, else every core.
pub(crate) fn threads() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("PLANET_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
            .max(1)
    })
}

/// `work` over `0..n` cut into contiguous runs, one a thread; the runs'
/// results in order.
pub(crate) fn runs<R: Send>(n: usize, work: impl Fn(Range<usize>) -> R + Sync) -> Vec<R> {
    runs_least(n, LEAST, work)
}

/// [`runs`], a thread taking at least `least` items.
pub(crate) fn runs_least<R: Send>(
    n: usize,
    least: usize,
    work: impl Fn(Range<usize>) -> R + Sync,
) -> Vec<R> {
    let t = threads().min(n / least.max(1)).max(1);
    if t == 1 {
        return vec![work(0..n)];
    }
    let cut = |i: usize| n * i / t;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..t)
            .map(|i| {
                let work = &work;
                scope.spawn(move || work(cut(i)..cut(i + 1)))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a worker thread"))
            .collect()
    })
}

/// `work` on every item of `0..n`, the results in order.
pub(crate) fn map<R: Send>(n: usize, work: impl Fn(usize) -> R + Sync) -> Vec<R> {
    runs(n, |r| r.map(&work).collect::<Vec<R>>())
        .into_iter()
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_results_come_back_in_the_items_order() {
        let n = 10 * LEAST + 7;
        let got = map(n, |i| i * 3);
        assert_eq!(got, (0..n).map(|i| i * 3).collect::<Vec<_>>());
    }
}
