#![no_std]

use core::{
    alloc::Allocator,
    borrow::Borrow,
    ops::{
        Bound::{self},
        Index, IndexMut, Range, RangeBounds,
    },
};

use alloc::{alloc::Global, vec::Vec};

extern crate alloc;

pub struct RailMap<K: Ord, V, A: Allocator + Clone = Global> {
    keys: Vec<K, A>,
    values: Vec<V, A>,
}

impl<K: Ord, V, A: Allocator + Clone + Default> Default for RailMap<K, V, A> {
    fn default() -> Self {
        Self::new_in(A::default())
    }
}

impl<K: Ord, V> RailMap<K, V> {
    pub const fn new() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
        }
    }
}

impl<K: Ord, V, A: Allocator + Clone> RailMap<K, V, A> {
    pub fn new_in(alloc: A) -> Self {
        Self {
            keys: Vec::new_in(alloc.clone()),
            values: Vec::new_in(alloc),
        }
    }

    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let index = self.keys.binary_search_by(|a| a.borrow().cmp(key));

        match index {
            Ok(index) => self.values.get(index),
            Err(_) => None,
        }
    }

    pub fn get_mut<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let index = self.keys.binary_search_by(|a| a.borrow().cmp(key));

        match index {
            Ok(index) => self.values.get_mut(index),
            Err(_) => None,
        }
    }

    fn map_range(&self, range: &impl RangeBounds<K>) -> Range<usize> {
        let start = match range.start_bound() {
            Bound::Included(key) => self.keys.binary_search(key),
            Bound::Excluded(key) => self.keys.binary_search(key).map(|index| index + 1),
            Bound::Unbounded => Ok(0),
        }
        .unwrap_or_else(|index| index);

        let end = match range.start_bound() {
            Bound::Included(key) => self.keys[start..].binary_search(key).map(|index| index + 1),
            Bound::Excluded(key) => self.keys[start..].binary_search(key),
            Bound::Unbounded => Ok(self.keys.len() - start),
        }
        .unwrap_or_else(|index| index)
            + start;

        start..end
    }

    pub fn slice(&self, range: &impl RangeBounds<K>) -> &[V] {
        let range = self.map_range(range);

        &self.values[range]
    }

    pub fn slice_mut(&mut self, range: &impl RangeBounds<K>) -> &mut [V] {
        let range = self.map_range(range);

        &mut self.values[range]
    }

    pub fn entry<'a>(&'a mut self, key: K) -> Entry<'a, K, V, A> {
        let (index, exists) = match self.keys.binary_search(&key) {
            Ok(index) => (index, true),
            Err(index) => (index, false),
        };

        Entry {
            map: self,
            index,
            key,
            exists,
        }
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.values.clear();
    }
}

pub struct Entry<'a, K: Ord, V, A: Allocator + Clone = Global> {
    map: &'a mut RailMap<K, V, A>,
    index: usize,
    key: K,
    exists: bool,
}

impl<'a, K: Ord, V, A: Allocator + Clone> Entry<'a, K, V, A> {
    fn insert(self, value: V) -> &'a mut V {
        self.map.keys.insert(self.index, self.key);

        self.map.values.insert_mut(self.index, value)
    }

    pub fn exists(&self) -> bool {
        self.exists
    }

    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn get(&self) -> Option<&V> {
        match self.exists {
            true => Some(&self.map.values[self.index]),
            false => None,
        }
    }

    pub fn get_mut(&mut self) -> Option<&mut V> {
        match self.exists {
            true => Some(&mut self.map.values[self.index]),
            false => None,
        }
    }

    pub fn set(self, value: V) -> &'a mut V {
        match self.exists {
            true => {
                let slot = &mut self.map.values[self.index];

                *slot = value;

                slot
            }
            false => self.insert(value),
        }
    }

    pub fn or_insert_with<F>(self, func: F) -> &'a mut V
    where
        F: FnOnce(&K) -> V,
    {
        match self.exists {
            true => &mut self.map.values[self.index],
            false => {
                let value = func(&self.key);

                self.insert(value)
            }
        }
    }

    pub fn or_insert(self, value: V) -> &'a mut V {
        self.or_insert_with(|_| value)
    }

    pub fn or_insert_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(|_| V::default())
    }
}

impl<K: Ord + Borrow<Q>, V, A: Allocator + Clone, Q: Ord + ?Sized> Index<&Q> for RailMap<K, V, A> {
    type Output = V;

    fn index(&self, index: &Q) -> &V {
        self.get(index).expect("key not found")
    }
}

impl<K: Ord + Borrow<Q>, V, A: Allocator + Clone, Q: Ord + ?Sized> IndexMut<&Q>
    for RailMap<K, V, A>
{
    fn index_mut(&mut self, index: &Q) -> &mut V {
        self.get_mut(index).expect("key not found")
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for RailMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut vec = iter.into_iter().collect::<Vec<_>>();

        vec.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));

        let (keys, values) = vec.into_iter().collect();

        Self { keys, values }
    }
}
