//! Tables by number: values found by their id's number, never by a walk
//! down a tree (the tables by number, 8 December 2026: the `BTreeMap`
//! lookups were 12 % of a run's instructions).
//!
//! Ids are handed in order and die (an item eaten, a body dead): a page of
//! 1,024 ids says where each of its ids' value sits in a list, 4 bytes an
//! id. A page goes when its last id dies, so the memory follows the ids
//! alive, never every id ever handed. An id with no number (an item of the
//! ground, named by its place) is kept in a small tree beside; such ids
//! sort after every numbered one.
//!
//! Two lists: [`ById`] packs its values in any order (a value taken out is
//! replaced by the last), for many values often taken out (the world's
//! items); [`InOrder`] keeps them in id order (a value taken out closes
//! the gap), for few values seldom taken out and walked in order to change
//! them (the minds). Both read in id order, as the tree they replace did:
//! a value's place in the list is never read by a rule.
//!
//! Chunks have no id handed in order: [`ByChunk`] numbers each by its
//! place on a curve through the grid (lot 2, 8 December 2026), so that a
//! page holds a square of 32 by 32 chunks and the pages follow the land
//! the memo holds, never the whole map. That order is not the chunks'
//! own: a walk over a [`ByChunk`] sorts its chunks first.

use std::collections::BTreeMap;

use crate::map::ChunkPos;

/// An id a table finds by its number.
pub trait Numbered: Copy + Ord {
    /// The id's number, dense and handed in order; `None` for an id kept
    /// beside, which must sort after every id with a number.
    fn number(self) -> Option<usize>;
}

/// Ids in a page.
const PAGE: usize = 1024;

/// Where each id of a page has its value: its place in the list, plus one
/// (0 for none), and how many it holds.
#[derive(Debug, Clone)]
struct Page {
    slots: [u32; PAGE],
    held: u32,
}

/// Where each id's value sits in a table's list.
#[derive(Clone)]
struct Slots<K> {
    pages: Vec<Option<Box<Page>>>,
    /// The ids without a number, each with its value's place.
    beside: BTreeMap<K, u32>,
}

impl<K> Default for Slots<K> {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            beside: BTreeMap::new(),
        }
    }
}

impl<K: Numbered> Slots<K> {
    /// The place of `key`'s value.
    fn get(&self, key: K) -> Option<usize> {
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
    fn set(&mut self, key: K, slot: Option<usize>) {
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
}

/// Values by id, packed in any order: see the module.
#[derive(Clone)]
pub struct ById<K, V> {
    slots: Slots<K>,
    /// The values, packed, each with its id.
    values: Vec<(K, V)>,
}

impl<K, V> Default for ById<K, V> {
    fn default() -> Self {
        Self {
            slots: Slots::default(),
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

    /// The bytes it takes on the heap, its values' own heap aside: the
    /// pages of slots, the ids kept beside (their content, not the tree's
    /// room) and the packed values' room (a measure, the well's lot 1, 9
    /// December 2026).
    #[must_use]
    pub fn table_bytes(&self) -> usize {
        let pages = self.slots.pages.capacity() * size_of::<Option<Box<Page>>>()
            + self.slots.pages.iter().flatten().count() * size_of::<Page>();
        let beside = self.slots.beside.len() * (size_of::<K>() + size_of::<u32>());
        pages + beside + self.values.capacity() * size_of::<(K, V)>()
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

    /// Whether it holds a value for `key`.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.slots.get(*key).is_some()
    }

    /// The value of `key`.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.slots.get(*key).map(|s| &self.values[s].1)
    }

    /// The value of `key`, to change.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.slots.get(*key).map(|s| &mut self.values[s].1)
    }

    /// Sets `key`'s value; the one it held, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(s) = self.slots.get(key) {
            return Some(std::mem::replace(&mut self.values[s].1, value));
        }
        self.values.push((key, value));
        self.slots.set(key, Some(self.values.len() - 1));
        None
    }

    /// Takes `key`'s value out; the last value packed takes its place.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let s = self.slots.get(*key)?;
        self.slots.set(*key, None);
        let (_, value) = self.values.swap_remove(s);
        if let Some(&(moved, _)) = self.values.get(s) {
            self.slots.set(moved, Some(s));
        }
        Some(value)
    }

    /// The value of `key`, inserted by `make` when it holds none.
    pub fn get_or_insert_with(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        let s = if let Some(s) = self.slots.get(key) {
            s
        } else {
            self.values.push((key, make()));
            let s = self.values.len() - 1;
            self.slots.set(key, Some(s));
            s
        };
        &mut self.values[s].1
    }

    /// The ids and their values, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.order().map(|s| {
            let (k, v) = &self.values[s];
            (k, v)
        })
    }

    /// The ids, in id order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.slots.order().map(|s| &self.values[s].0)
    }

    /// The values, in id order.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.slots.order().map(|s| &self.values[s].1)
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
            .slots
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

/// Values by id, kept in id order: see the module.
#[derive(Clone)]
pub struct InOrder<K, V> {
    slots: Slots<K>,
    /// The values, in id order, each with its id.
    values: Vec<(K, V)>,
}

impl<K, V> Default for InOrder<K, V> {
    fn default() -> Self {
        Self {
            slots: Slots::default(),
            values: Vec::new(),
        }
    }
}

impl<K: Numbered, V> InOrder<K, V> {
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

    /// Whether it holds a value for `key`.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.slots.get(*key).is_some()
    }

    /// The value of `key`.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.slots.get(*key).map(|s| &self.values[s].1)
    }

    /// The value of `key`, to change.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.slots.get(*key).map(|s| &mut self.values[s].1)
    }

    /// Tells each value from `from` on where it sits.
    fn place_from(&mut self, from: usize) {
        for i in from..self.values.len() {
            let k = self.values[i].0;
            self.slots.set(k, Some(i));
        }
    }

    /// Sets `key`'s value; the one it held, if any. A key after every
    /// other goes at the end, at once; one before is slid into its place.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(s) = self.slots.get(key) {
            return Some(std::mem::replace(&mut self.values[s].1, value));
        }
        let at = if self.values.last().is_none_or(|(k, _)| *k < key) {
            self.values.len()
        } else {
            self.values.partition_point(|(k, _)| *k < key)
        };
        self.values.insert(at, (key, value));
        self.place_from(at);
        None
    }

    /// The value of `key`, inserted by `make` when it holds none.
    pub fn get_or_insert_with(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        if self.slots.get(key).is_none() {
            self.insert(key, make());
        }
        self.get_mut(&key).expect("just inserted")
    }

    /// Takes `key`'s value out; those after it close the gap.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let s = self.slots.get(*key)?;
        self.slots.set(*key, None);
        let (_, value) = self.values.remove(s);
        self.place_from(s);
        Some(value)
    }

    /// The ids and their values, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.values.iter().map(|(k, v)| (k, v))
    }

    /// The ids and their values to change, in id order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.values.iter_mut().map(|(k, v)| (&*k, v))
    }

    /// The ids, in id order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.values.iter().map(|(k, _)| k)
    }

    /// The values, in id order.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.values.iter().map(|(_, v)| v)
    }

    /// The values to change, in id order.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.values.iter_mut().map(|(_, v)| v)
    }

    /// Keeps only the values `keep` says yes to, asked in id order.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        let mut gone = Vec::new();
        self.values.retain_mut(|(k, v)| {
            let kept = keep(k, v);
            if !kept {
                gone.push(*k);
            }
            kept
        });
        if !gone.is_empty() {
            for k in gone {
                self.slots.set(k, None);
            }
            self.place_from(0);
        }
    }
}

impl<K: Numbered, V> FromIterator<(K, V)> for InOrder<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut table = Self::new();
        for (k, v) in iter {
            table.insert(k, v);
        }
        table
    }
}

impl<'a, K: Numbered, V> IntoIterator for &'a InOrder<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = std::iter::Map<std::slice::Iter<'a, (K, V)>, fn(&'a (K, V)) -> (&'a K, &'a V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter().map(|(k, v)| (k, v))
    }
}

impl<'a, K: Numbered, V> IntoIterator for &'a mut InOrder<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter =
        std::iter::Map<std::slice::IterMut<'a, (K, V)>, fn(&'a mut (K, V)) -> (&'a K, &'a mut V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter_mut().map(|(k, v)| (&*k, v))
    }
}

impl<K: Numbered, V> std::ops::Index<&K> for InOrder<K, V> {
    type Output = V;
    fn index(&self, key: &K) -> &V {
        self.get(key).expect("an id held")
    }
}

impl<K: Numbered, V: PartialEq> PartialEq for InOrder<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}

impl<K: Numbered, V: Eq> Eq for InOrder<K, V> {}

impl<K: Numbered + std::fmt::Debug, V: std::fmt::Debug> std::fmt::Debug for InOrder<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// A chunk as a [`ByChunk`] numbers it: on the Z curve through the grid,
/// its column's bits and its row's interleaved, so that the 1,024 numbers
/// of a page are a square of 32 by 32 chunks. A chunk west or north of
/// the first, or past the 65,536th column or row, has no number: it is
/// kept beside. The numbers' order is not the chunks': never walked in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Chunk(ChunkPos);

/// The bits of `v`, below 2^16, spread to the even bits.
fn spread(v: u32) -> u64 {
    let mut v = u64::from(v);
    v = (v | (v << 8)) & 0x00ff_00ff;
    v = (v | (v << 4)) & 0x0f0f_0f0f;
    v = (v | (v << 2)) & 0x3333_3333;
    (v | (v << 1)) & 0x5555_5555
}

impl Numbered for Chunk {
    fn number(self) -> Option<usize> {
        let side = |v: i32| u32::try_from(v).ok().filter(|&v| v < 1 << 16);
        let (x, y) = (side(self.0.x)?, side(self.0.y)?);
        usize::try_from(spread(x) | (spread(y) << 1)).ok()
    }
}

/// Values by chunk, packed in any order, for the memos of the land a body
/// saw: the chunk found by its number, never by a walk down a tree. A walk
/// over them ([`ByChunk::iter`]) sorts the chunks, as the tree did.
#[derive(Clone)]
pub struct ByChunk<V> {
    table: ById<Chunk, V>,
}

impl<V> Default for ByChunk<V> {
    fn default() -> Self {
        Self {
            table: ById::default(),
        }
    }
}

impl<V> ByChunk<V> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many chunks it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.table.len()
    }

    /// The bytes it takes on the heap, its values' own heap aside
    /// ([`ById::table_bytes`], a measure).
    #[must_use]
    pub fn table_bytes(&self) -> usize {
        self.table.table_bytes()
    }

    /// Whether it holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// Whether it holds a value for `chunk`.
    #[must_use]
    pub fn contains_key(&self, chunk: &ChunkPos) -> bool {
        self.table.contains_key(&Chunk(*chunk))
    }

    /// The value of `chunk`.
    #[must_use]
    pub fn get(&self, chunk: &ChunkPos) -> Option<&V> {
        self.table.get(&Chunk(*chunk))
    }

    /// The value of `chunk`, to change.
    pub fn get_mut(&mut self, chunk: &ChunkPos) -> Option<&mut V> {
        self.table.get_mut(&Chunk(*chunk))
    }

    /// Sets `chunk`'s value; the one it held, if any.
    pub fn insert(&mut self, chunk: ChunkPos, value: V) -> Option<V> {
        self.table.insert(Chunk(chunk), value)
    }

    /// Takes `chunk`'s value out.
    pub fn remove(&mut self, chunk: &ChunkPos) -> Option<V> {
        self.table.remove(&Chunk(*chunk))
    }

    /// The value of `chunk`, inserted by `make` when it holds none.
    pub fn get_or_insert_with(&mut self, chunk: ChunkPos, make: impl FnOnce() -> V) -> &mut V {
        self.table.get_or_insert_with(Chunk(chunk), make)
    }

    /// Forgets every chunk.
    pub fn clear(&mut self) {
        self.table = ById::default();
    }

    /// The values, in no order: where the order is not read (a count).
    pub fn values_unordered(&self) -> impl Iterator<Item = &V> {
        self.table.values.iter().map(|(_, v)| v)
    }

    /// The values to change, in no order: where each is changed alone.
    pub fn values_mut_unordered(&mut self) -> impl Iterator<Item = &mut V> {
        self.table.values_mut_unordered()
    }

    /// The chunks and their values, in the chunks' order: sorted first.
    pub fn iter(&self) -> impl Iterator<Item = (&ChunkPos, &V)> {
        let mut all: Vec<(&ChunkPos, &V)> =
            self.table.values.iter().map(|(k, v)| (&k.0, v)).collect();
        all.sort_unstable_by_key(|&(k, _)| *k);
        all.into_iter()
    }
}

impl<V: PartialEq> PartialEq for ByChunk<V> {
    /// The same chunks with the same values, wherever they are packed.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .table
                .values
                .iter()
                .all(|(k, v)| other.table.get(k) == Some(v))
    }
}

impl<V: Eq> Eq for ByChunk<V> {}

impl<V: std::fmt::Debug> std::fmt::Debug for ByChunk<V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// Words of bits in a page of [`ChunkSet`]: a bit for each of a page's
/// 1,024 chunk numbers.
const WORDS: usize = PAGE / 64;

/// A set of chunks, a bit each, found by the chunk's number as
/// [`ByChunk`] numbers it (the well's lot 2, 9 December 2026): the chunks
/// the minds ever placed, kept when their memo is let go. A page of 128
/// bytes comes with the first chunk of its 32 by 32, so the set follows
/// the land touched, never the whole map; a chunk without a number is
/// kept beside.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkSet {
    pages: Vec<Option<Box<[u64; WORDS]>>>,
    beside: std::collections::BTreeSet<ChunkPos>,
}

impl ChunkSet {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether it holds `chunk`.
    #[must_use]
    pub fn contains(&self, chunk: ChunkPos) -> bool {
        match Chunk(chunk).number() {
            Some(n) => self
                .pages
                .get(n / PAGE)
                .and_then(Option::as_ref)
                .is_some_and(|page| page[n % PAGE / 64] & (1 << (n % 64)) != 0),
            None => self.beside.contains(&chunk),
        }
    }

    /// Adds `chunk`.
    pub fn insert(&mut self, chunk: ChunkPos) {
        match Chunk(chunk).number() {
            Some(n) => {
                if self.pages.len() <= n / PAGE {
                    self.pages.resize_with(n / PAGE + 1, || None);
                }
                let page = self.pages[n / PAGE].get_or_insert_with(|| Box::new([0; WORDS]));
                page[n % PAGE / 64] |= 1 << (n % 64);
            }
            None => {
                self.beside.insert(chunk);
            }
        }
    }

    /// The bytes it takes on the heap (a measure): its pages, and the
    /// chunks kept beside (their content, not the tree's room).
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.pages.capacity() * size_of::<Option<Box<[u64; WORDS]>>>()
            + self.pages.iter().flatten().count() * size_of::<[u64; WORDS]>()
            + self.beside.len() * size_of::<ChunkPos>()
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
    fn in_order_reads_and_walks_as_the_tree_it_replaces() {
        let mut table = InOrder::new();
        let mut tree = BTreeMap::new();
        let mut state = 3_u64;
        for step in 0..20_000_u64 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let id = if state >> 60 == 0 {
                Id(2_000_000 + (state >> 40) % 300)
            } else {
                Id((state >> 33) % 3_000)
            };
            match (state >> 20) % 4 {
                0 => assert_eq!(table.remove(&id), tree.remove(&id)),
                1 => {
                    *table.get_or_insert_with(id, || 0) += step;
                    *tree.entry(id).or_insert(0) += step;
                }
                _ => assert_eq!(table.insert(id, step), tree.insert(id, step)),
            }
            if step.is_multiple_of(997) {
                table.retain(|k, v| (k.0 + *v) % 5 != 0);
                tree.retain(|k, v| (k.0 + *v) % 5 != 0);
                for (v, w) in table.values_mut().zip(tree.values_mut()) {
                    *v += 1;
                    *w += 1;
                }
            }
            assert_eq!(table.get(&id), tree.get(&id));
        }
        assert!(table.iter().eq(tree.iter()), "the same, in id order");
        assert!(tree.keys().all(|k| table.contains_key(k)));
    }

    #[test]
    fn a_page_goes_with_its_last_id() {
        let mut table = ById::new();
        table.insert(Id(5), ());
        table.insert(Id(5_000), ());
        assert_eq!(table.slots.pages.len(), 5);
        table.remove(&Id(5_000));
        assert_eq!(
            table.slots.pages.len(),
            1,
            "the empty pages at the end went"
        );
        table.insert(Id(3_000), ());
        table.remove(&Id(5));
        assert!(table.slots.pages[0].is_none(), "page 0 emptied");
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn by_chunk_reads_and_walks_as_the_tree_it_replaces() {
        let mut table = ByChunk::new();
        let mut tree = BTreeMap::new();
        let mut state = 5_u64;
        for step in 0..20_000_u64 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            // Mostly a world's chunks, some west, north or far beyond.
            let side = |bits: u64| {
                let v = i32::try_from((state >> bits) % 200).expect("small");
                match (state >> (bits + 8)) % 16 {
                    0 => -v,
                    1 => v + 70_000,
                    _ => v,
                }
            };
            let chunk = ChunkPos::new(side(20), side(36));
            match (state >> 52) % 4 {
                0 => assert_eq!(table.remove(&chunk), tree.remove(&chunk)),
                1 => {
                    *table.get_or_insert_with(chunk, || 0) += step;
                    *tree.entry(chunk).or_insert(0) += step;
                }
                _ => assert_eq!(table.insert(chunk, step), tree.insert(chunk, step)),
            }
            assert_eq!(table.get(&chunk), tree.get(&chunk));
            assert_eq!(table.contains_key(&chunk), tree.contains_key(&chunk));
        }
        assert_eq!(table.len(), tree.len());
        assert!(
            table.iter().eq(tree.iter()),
            "the same, in the chunks' order"
        );
    }

    #[test]
    fn a_chunk_page_is_a_square_of_32_by_32() {
        let page = |x, y| Chunk(ChunkPos::new(x, y)).number().map(|n| n / PAGE);
        assert_eq!(page(0, 0), Some(0));
        assert_eq!(page(31, 31), Some(0));
        assert_eq!(page(32, 0), Some(1));
        assert_eq!(page(0, 32), Some(2));
        assert_eq!(page(-1, 0), None);
        assert_eq!(page(0, 65_536), None);
    }

    #[test]
    fn a_chunk_set_holds_a_bit_a_chunk_and_the_chunks_without_a_number_beside() {
        // The well's lot 2 (9 December 2026).
        let mut set = ChunkSet::new();
        let chunks = [(0, 0), (31, 31), (32, 0), (1000, 7), (-1, 3), (5, 70_000)]
            .map(|(x, y)| ChunkPos::new(x, y));
        for (i, &chunk) in chunks.iter().enumerate() {
            assert!(!set.contains(chunk));
            set.insert(chunk);
            assert!(chunks[..=i].iter().all(|&c| set.contains(c)));
            assert!(chunks[i + 1..].iter().all(|&c| !set.contains(c)));
        }
        assert!(!set.contains(ChunkPos::new(1, 0)), "its neighbour");
        set.insert(ChunkPos::new(0, 0));
        assert_eq!(set.beside.len(), 2);
        // Pages only where a chunk is: the first, the second, and that of
        // the chunk at (1000, 7).
        assert_eq!(set.pages.iter().flatten().count(), 3);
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
