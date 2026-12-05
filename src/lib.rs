#![no_std]

use core::alloc::Allocator;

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

    pub fn get(&self, key: &K) -> Option<&V> {
        let index = self.keys.binary_search(key);

        match index {
            Ok(index) => self.values.get(index),
            Err(_) => None,
        }
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = self.keys.binary_search(key);

        match index {
            Ok(index) => self.values.get_mut(index),
            Err(_) => None,
        }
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
    pub fn or_insert_with<F>(self, func: F) -> &'a mut V
    where
        F: FnOnce() -> V,
    {
        #[cold]
        fn insert<K: Ord, V, A: Allocator + Clone, F: FnOnce() -> V>(
            map: &mut RailMap<K, V, A>,
            index: usize,
            key: K,
            func: F,
        ) -> &mut V {
            map.keys.insert(index, key);

            map.values.insert_mut(index, func())
        }

        match self.exists {
            true => &mut self.map.values[self.index],
            false => insert(self.map, self.index, self.key, func),
        }
    }
}
