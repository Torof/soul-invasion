//! A bounded cache that forgets the least recently used entry first.
//!
//! Made for what can always be computed again from the seed (the trees
//! and the flora of a chunk, later the chunks themselves, D39): a cache only
//! memoises, so forgetting an entry at any time changes nothing but the
//! time the next request takes. Its memory follows its capacity, never
//! the map's size nor the land visited.
//!
//! The keys are a `BTreeMap` to the entries, kept packed in a list and
//! chained by use, oldest to latest (the tables by number, 8 December
//! 2026: a tree of stamps cost a run 0.7 % of its instructions); a use
//! moves an entry to the chain's end, the oldest goes from its start.
//! Nothing depends on a hasher's order.

use std::collections::BTreeMap;

/// No entry, at either end of the chain.
const NONE: u32 = u32::MAX;

/// An entry, with its neighbours in the chain by use.
#[derive(Debug, Clone)]
struct Entry<K, V> {
    key: K,
    value: V,
    /// The entry used just before (`NONE` for the oldest).
    older: u32,
    /// The entry used just after (`NONE` for the latest).
    newer: u32,
}

/// A cache of at most `capacity` entries; inserting into a full cache
/// first drops the entry read or written longest ago.
#[derive(Debug, Clone)]
pub struct Lru<K, V> {
    /// Entries held, at most.
    capacity: usize,
    /// Where each key's entry is in `entries`.
    index: BTreeMap<K, u32>,
    /// The entries, packed.
    entries: Vec<Entry<K, V>>,
    /// The entry used longest ago, and the latest (`NONE` when empty).
    oldest: u32,
    newest: u32,
}

impl<K: Ord + Copy, V> Lru<K, V> {
    /// An empty cache holding at most `capacity` entries.
    ///
    /// # Panics
    ///
    /// If `capacity` is 0: such a cache would hold nothing.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "a cache holds at least one entry");
        Self {
            capacity,
            index: BTreeMap::new(),
            entries: Vec::new(),
            oldest: NONE,
            newest: NONE,
        }
    }

    /// Entries held, at most.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Holds up to `capacity` entries from now on, if that is more than
    /// it does: a cache sized for a view, widened to a whole world. Never
    /// narrowed; nothing is dropped.
    pub fn widen(&mut self, capacity: usize) {
        self.capacity = self.capacity.max(capacity);
    }

    /// Entries held now.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Is the cache empty?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Is `key` held? Does not count as a use.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// The value held for `key`, which becomes the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let at = *self.index.get(key)?;
        self.make_newest(at);
        Some(&self.entries[at as usize].value)
    }

    /// The value held for `key`, to change in place (a memo kept with
    /// it), not counted as a use: what goes first stays the same.
    pub fn peek_mut(&mut self, key: &K) -> Option<&mut V> {
        let at = *self.index.get(key)?;
        Some(&mut self.entries[at as usize].value)
    }

    /// [`Lru::get`], the value to change in place (a memo kept with it):
    /// the same use.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let at = *self.index.get(key)?;
        self.make_newest(at);
        Some(&mut self.entries[at as usize].value)
    }

    /// Holds `value` for `key`, the most recently used; replaces what was
    /// held for `key`, or else, in a full cache, drops the least recently
    /// used entry.
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(&at) = self.index.get(&key) {
            self.entries[at as usize].value = value;
            self.make_newest(at);
            return;
        }
        if self.entries.len() >= self.capacity && self.oldest != NONE {
            // The oldest's place takes the new entry.
            let at = self.oldest;
            self.unlink(at);
            let old = &mut self.entries[at as usize];
            self.index.remove(&old.key);
            old.key = key;
            old.value = value;
            self.index.insert(key, at);
            self.link_newest(at);
            return;
        }
        let at = u32::try_from(self.entries.len()).expect("fewer than 2^32 entries");
        self.entries.push(Entry {
            key,
            value,
            older: NONE,
            newer: NONE,
        });
        self.index.insert(key, at);
        self.link_newest(at);
    }

    /// The keys held, in their order (not by use).
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.index.keys()
    }

    /// The entries held, in their keys' order (not by use); reading them
    /// does not count as a use.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.index
            .iter()
            .map(|(k, &at)| (k, &self.entries[at as usize].value))
    }

    /// Takes `key`'s entry out, if any.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let at = self.index.remove(key)?;
        self.unlink(at);
        let gone = self.entries.swap_remove(at as usize);
        // The last entry, moved into the hole, is told where it is.
        if let Some(moved) = self.entries.get(at as usize) {
            let (older, newer, key) = (moved.older, moved.newer, moved.key);
            if older == NONE {
                self.oldest = at;
            } else {
                self.entries[older as usize].newer = at;
            }
            if newer == NONE {
                self.newest = at;
            } else {
                self.entries[newer as usize].older = at;
            }
            *self.index.get_mut(&key).expect("held") = at;
        }
        Some(gone.value)
    }

    /// The entries from the oldest used to the latest.
    fn by_use(&self) -> impl Iterator<Item = &Entry<K, V>> {
        std::iter::successors(
            (self.oldest != NONE).then(|| &self.entries[self.oldest as usize]),
            |e| (e.newer != NONE).then(|| &self.entries[e.newer as usize]),
        )
    }

    /// Takes entry `at` out of the chain.
    fn unlink(&mut self, at: u32) {
        let (older, newer) = {
            let e = &self.entries[at as usize];
            (e.older, e.newer)
        };
        if older == NONE {
            self.oldest = newer;
        } else {
            self.entries[older as usize].newer = newer;
        }
        if newer == NONE {
            self.newest = older;
        } else {
            self.entries[newer as usize].older = older;
        }
    }

    /// Puts entry `at`, out of the chain, at its end: the latest used.
    fn link_newest(&mut self, at: u32) {
        let last = self.newest;
        let e = &mut self.entries[at as usize];
        e.older = last;
        e.newer = NONE;
        if last == NONE {
            self.oldest = at;
        } else {
            self.entries[last as usize].newer = at;
        }
        self.newest = at;
    }

    /// Entry `at` becomes the latest used.
    fn make_newest(&mut self, at: u32) {
        if self.newest != at {
            self.unlink(at);
            self.link_newest(at);
        }
    }
}

impl<K: Ord + Copy, V: PartialEq> PartialEq for Lru<K, V> {
    /// The same capacity, and the same entries in the same order of use.
    fn eq(&self, other: &Self) -> bool {
        self.capacity == other.capacity
            && self.len() == other.len()
            && self
                .by_use()
                .zip(other.by_use())
                .all(|(a, b)| a.key == b.key && a.value == b.value)
    }
}

impl<K: Ord + Copy, V: Eq> Eq for Lru<K, V> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_lets_go_as_stamps_of_use_would() {
        // The rule written plainly: each key with the stamp of its last
        // use, the smallest stamp going first.
        let mut cache = Lru::new(50);
        let mut stamps: BTreeMap<u32, (u32, u64)> = BTreeMap::new();
        let mut state = 11_u64;
        for clock in 0..30_000_u64 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let key = u32::try_from((state >> 33) % 90).expect("small");
            match (state >> 20) % 4 {
                0 => assert_eq!(cache.remove(&key), stamps.remove(&key).map(|(v, _)| v)),
                1 => {
                    let held = stamps.get_mut(&key).map(|(v, used)| {
                        *used = clock;
                        *v
                    });
                    assert_eq!(cache.get(&key).copied(), held);
                }
                _ => {
                    let value = u32::try_from(clock % 1000).expect("small");
                    if !stamps.contains_key(&key) && stamps.len() >= 50 {
                        let oldest = *stamps
                            .iter()
                            .min_by_key(|(_, (_, used))| *used)
                            .expect("full")
                            .0;
                        stamps.remove(&oldest);
                    }
                    stamps.insert(key, (value, clock));
                    cache.insert(key, value);
                }
            }
            assert!(
                cache
                    .iter()
                    .map(|(k, v)| (*k, *v))
                    .eq(stamps.iter().map(|(k, (v, _))| (*k, *v)))
            );
        }
    }

    #[test]
    fn a_peek_is_no_use() {
        let mut cache = Lru::new(2);
        cache.insert(1, 10);
        cache.insert(2, 20);
        *cache.peek_mut(&1).expect("held") += 1;
        cache.insert(3, 30);
        assert!(!cache.contains(&1), "1, peeked at, still went first");
        assert_eq!(cache.peek_mut(&2), Some(&mut 20));
    }

    #[test]
    fn the_least_recently_used_goes_first() {
        let mut cache = Lru::new(3);
        for key in 1..=3 {
            cache.insert(key, key * 10);
        }
        assert_eq!(cache.get(&1), Some(&10), "1 is now the latest used");
        cache.insert(4, 40);
        assert!(!cache.contains(&2), "2, used longest ago, went");
        assert!(cache.contains(&1) && cache.contains(&3) && cache.contains(&4));
        cache.insert(5, 50);
        assert!(!cache.contains(&3));
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn it_never_holds_more_than_its_capacity() {
        let mut cache = Lru::new(7);
        for key in 0..1000 {
            cache.insert(key, ());
            if key % 3 == 0 {
                let _ = cache.get(&(key / 2));
            }
            assert!(cache.len() <= cache.capacity());
            assert_eq!(cache.entries.len(), cache.index.len(), "indexes agree");
            assert_eq!(
                cache.by_use().count(),
                cache.len(),
                "the chain holds them all"
            );
        }
        assert_eq!(cache.len(), 7);
        assert!((993..1000).all(|key| cache.contains(&key)));
    }

    #[test]
    fn inserting_a_held_key_replaces_it_and_drops_nothing() {
        let mut cache = Lru::new(2);
        cache.insert('a', 1);
        cache.insert('b', 2);
        cache.insert('a', 3);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.index.len(), 2);
        cache.insert('c', 4);
        assert!(!cache.contains(&'b'), "'a' was written after 'b'");
        assert_eq!(cache.get(&'a'), Some(&3));
    }

    #[test]
    fn a_miss_changes_nothing() {
        let mut cache: Lru<u8, u8> = Lru::new(1);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
        assert!(cache.is_empty() && cache.index.is_empty());
    }

    #[test]
    #[should_panic(expected = "at least one entry")]
    fn a_cache_holds_something() {
        let _ = Lru::<u8, u8>::new(0);
    }
}
