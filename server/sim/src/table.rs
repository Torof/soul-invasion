//! A table by number: values found by their id's number, never by a walk
//! down a tree (the tables by number, 8 December 2026: the `BTreeMap`
//! lookups were 12 % of a run's instructions).
//!
//! Ids are handed in order and die (an item eaten, a body dead): the
//! values sit packed in one list, and a page of 1,024 ids says where each
//! of its ids' value sits, 4 bytes an id. A page goes when its last id
//! dies, so the memory follows the ids alive, never every id ever handed.
//! An id with no number (an item of the ground, named by its place) is
//! kept in a small tree beside; such ids sort after every numbered one.
//!
//! Read in id order ([`ById::iter`]), as the tree it replaces was: a
//! value's place in the packed list is never read by a rule.

use std::collections::BTreeMap;

/// An id a [`ById`] finds by its number.
pub trait Numbered: Copy + Ord {
    /// The id's number, dense and handed in order; `None` for an id kept
    /// beside, which must sort after every id with a number.
    fn number(self) -> Option<usize>;
}

/// Ids in a page.
const PAGE: usize = 1024;

/// Where each id of a page has its value: its place in the packed list,
/// plus one (0 for none), and how many it holds.
#[derive(Debug, Clone)]
struct Page {
    slots: [u32; PAGE],
    held: u32,
}

/// Values by id: see the module.
#[derive(Clone)]
pub struct ById<K, V> {
    pages: Vec<Option<Box<Page>>>,
    /// The ids without a number, each with its value's place.
    beside: BTreeMap<K, u32>,
    /// The values, packed, each with its id.
    values: Vec<(K, V)>,
}

impl<K, V> Default for ById<K, V> {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            beside: BTreeMap::new(),
            values: Vec::new(),
        }
    }
}

impl<K: Numbered, V> ById<K, V> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many values it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether it holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The place of `key`'s value in the packed list.
    fn slot(&self, key: K) -> Option<usize> {
        match key.number() {
            Some(n) => {
                let page = self.pages.get(n / PAGE)?.as_ref()?;
                let s = page.slots[n % PAGE];
                (s != 0).then(|| s as usize - 1)
            }
            None => self.beside.get(&key).map(|&s| s as usize),
        }
    }

    /// Sets the place of `key`'s value (`None` to forget it).
    fn set_slot(&mut self, key: K, slot: Option<usize>) {
        let packed = slot.map_or(0, |s| u32::try_from(s + 1).expect("fewer than 2^32 values"));
        match key.number() {
            Some(n) => {
                let (p, i) = (n / PAGE, n % PAGE);
                if self.pages.len() <= p {
                    self.pages.resize_with(p + 1, || None);
                }
                let page = self.pages[p].get_or_insert_with(|| {
                    Box::new(Page {
                        slots: [0; PAGE],
                        held: 0,
                    })
                });
                match (page.slots[i] != 0, packed != 0) {
                    (false, true) => page.held += 1,
                    (true, false) => page.held -= 1,
                    _ => {}
                }
                page.slots[i] = packed;
                if page.held == 0 {
                    self.pages[p] = None;
                    while self.pages.last().is_some_and(Option::is_none) {
                        self.pages.pop();
                    }
                }
            }
            None => match slot {
                Some(s) => {
                    self.beside
                        .insert(key, u32::try_from(s).expect("fewer than 2^32 values"));
                }
                None => {
                    self.beside.remove(&key);
                }
            },
        }
    }

    /// Whether it holds a value for `key`.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.slot(*key).is_some()
    }

    /// The value of `key`.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.slot(*key).map(|s| &self.values[s].1)
    }

    /// The value of `key`, to change.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.slot(*key).map(|s| &mut self.values[s].1)
    }

    /// Sets `key`'s value; the one it held, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(s) = self.slot(key) {
            return Some(std::mem::replace(&mut self.values[s].1, value));
        }
        self.values.push((key, value));
        self.set_slot(key, Some(self.values.len() - 1));
        None
    }

    /// Takes `key`'s value out; the last value packed takes its place.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let s = self.slot(*key)?;
        self.set_slot(*key, None);
        let (_, value) = self.values.swap_remove(s);
        if let Some(&(moved, _)) = self.values.get(s) {
            self.set_slot(moved, Some(s));
        }
        Some(value)
    }

    /// The value of `key`, inserted by `make` when it holds none.
    pub fn get_or_insert_with(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        let s = if let Some(s) = self.slot(key) {
            s
        } else {
            self.values.push((key, make()));
            let s = self.values.len() - 1;
            self.set_slot(key, Some(s));
            s
        };
        &mut self.values[s].1
    }

    /// The places of the values, in id order.
    fn order(&self) -> impl Iterator<Item = usize> + '_ {
        self.pages
            .iter()
            .flatten()
            .flat_map(|page| {
                page.slots
                    .iter()
                    .filter(|&&s| s != 0)
                    .map(|&s| s as usize - 1)
            })
            .chain(self.beside.values().map(|&s| s as usize))
    }

    /// The ids and their values, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.order().map(|s| {
            let (k, v) = &self.values[s];
            (k, v)
        })
    }

    /// The ids, in id order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.order().map(|s| &self.values[s].0)
    }

    /// The values, in id order.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.order().map(|s| &self.values[s].1)
    }

    /// The values, in no order: where the order is not read (a count).
    pub fn values_unordered(&self) -> impl Iterator<Item = &V> {
        self.values.iter().map(|(_, v)| v)
    }

    /// The values to change, in no order: where each is changed alone.
    pub fn values_mut_unordered(&mut self) -> impl Iterator<Item = &mut V> {
        self.values.iter_mut().map(|(_, v)| v)
    }

    /// Keeps only the values `keep` says yes to, asked in id order.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        let gone: Vec<K> = self
            .order()
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|s| {
                let (k, v) = &mut self.values[s];
                (!keep(k, v)).then_some(*k)
            })
            .collect();
        for k in gone {
            self.remove(&k);
        }
    }
}

impl<K: Numbered, V> FromIterator<(K, V)> for ById<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut table = Self::new();
        for (k, v) in iter {
            table.insert(k, v);
        }
        table
    }
}

impl<'a, K: Numbered, V> IntoIterator for &'a ById<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Box<dyn Iterator<Item = (&'a K, &'a V)> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

impl<K: Numbered, V: PartialEq> PartialEq for ById<K, V> {
    /// The same ids with the same values, wherever they are packed.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<K: Numbered, V: Eq> Eq for ById<K, V> {}

impl<K: Numbered + std::fmt::Debug, V: std::fmt::Debug> std::fmt::Debug for ById<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An id numbered below 1,000,000, kept beside above.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    struct Id(u64);

    impl Numbered for Id {
        fn number(self) -> Option<usize> {
            (self.0 < 1_000_000).then(|| usize::try_from(self.0).expect("small"))
        }
    }

    #[test]
    fn it_reads_as_the_tree_it_replaces() {
        let mut table = ById::new();
        let mut tree = BTreeMap::new();
        let mut state = 7_u64;
        for step in 0..20_000_u64 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let id = if state >> 60 == 0 {
                Id(2_000_000 + (state >> 40) % 300)
            } else {
                Id((state >> 33) % 5_000)
            };
            if (state >> 20).is_multiple_of(3) {
                assert_eq!(table.remove(&id), tree.remove(&id));
            } else {
                assert_eq!(table.insert(id, step), tree.insert(id, step));
            }
            if step.is_multiple_of(997) {
                table.retain(|k, v| (k.0 + *v) % 5 != 0);
                tree.retain(|k, v| (k.0 + *v) % 5 != 0);
            }
            assert_eq!(table.get(&id), tree.get(&id));
        }
        assert_eq!(table.len(), tree.len());
        assert!(table.iter().eq(tree.iter()), "the same, in id order");
    }

    #[test]
    fn a_page_goes_with_its_last_id() {
        let mut table = ById::new();
        table.insert(Id(5), ());
        table.insert(Id(5_000), ());
        assert_eq!(table.pages.len(), 5);
        table.remove(&Id(5_000));
        assert_eq!(table.pages.len(), 1, "the empty pages at the end went");
        table.insert(Id(3_000), ());
        table.remove(&Id(5));
        assert!(table.pages[0].is_none(), "page 0 emptied");
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn equal_whatever_the_packing() {
        let a: ById<Id, u8> = [(Id(1), 1), (Id(2), 2), (Id(3), 3)].into_iter().collect();
        let mut b: ById<Id, u8> = [(Id(3), 3), (Id(2), 2), (Id(9), 9), (Id(1), 1)]
            .into_iter()
            .collect();
        assert_ne!(a, b);
        b.remove(&Id(9));
        assert_eq!(a, b);
    }
}
