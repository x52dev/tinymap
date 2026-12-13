use core::slice;

use tinyvec::{ArrayVecDrain, ArrayVecIterator};

use super::Node;

/// A non-consuming iterator for instances of `ArrayMap`.
#[repr(transparent)]
pub struct Iter<'a, K, V> {
    inner: slice::Iter<'a, Option<Node<K, V>>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: slice::Iter<'a, Option<Node<K, V>>>) -> Self {
        Self { inner }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    #[inline]
    fn next(&mut self) -> Option<(&'a K, &'a V)> {
        self.inner.find_map(|node| match node.as_ref() {
            None => None,
            Some(Node {
                kv: (ref k, ref v), ..
            }) => Some((k, v)),
        })
    }
}

/// A non-consuming iterator for instances of `ArrayMap` that returns mutable references.
#[repr(transparent)]
pub struct IterMut<'a, K, V> {
    inner: slice::IterMut<'a, Option<Node<K, V>>>,
}

impl<'a, K, V> IterMut<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: slice::IterMut<'a, Option<Node<K, V>>>) -> Self {
        Self { inner }
    }
}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    #[inline]
    fn next(&mut self) -> Option<(&'a K, &'a mut V)> {
        self.inner.find_map(|node| match node.as_mut() {
            None => None,
            Some(Node {
                kv: (ref k, ref mut v),
                ..
            }) => Some((k, v)),
        })
    }
}

/// A consuming iterator for instances of `ArrayMap`.
#[repr(transparent)]
pub struct IntoIter<K, V, const N: usize> {
    inner: ArrayVecIterator<[Option<Node<K, V>>; N]>,
}

impl<K, V, const N: usize> IntoIter<K, V, N> {
    #[inline]
    pub(crate) fn new(inner: ArrayVecIterator<[Option<Node<K, V>>; N]>) -> Self {
        Self { inner }
    }
}

impl<K, V, const N: usize> Iterator for IntoIter<K, V, N> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.find_map(|node| match node {
            None => None,
            Some(node) => Some(node.kv),
        })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.inner.size_hint().1)
    }
}

/// A drain from an `ArrayMap`.
pub struct Drain<'a, K: PartialOrd, V> {
    inner: ArrayVecDrain<'a, Option<Node<K, V>>>,
}

impl<'a, K: PartialOrd, V> Drain<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: ArrayVecDrain<'a, Option<Node<K, V>>>) -> Self {
        Self { inner }
    }
}

impl<K: PartialOrd, V> Drop for Drain<'_, K, V> {
    fn drop(&mut self) {
        // ArrayVecDrain leaves unconsumed entries in the backing array.
        self.inner.by_ref().for_each(drop);
    }
}

impl<'a, K: PartialOrd, V> Iterator for Drain<'a, K, V> {
    type Item = (K, V);

    #[inline]
    fn next(&mut self) -> Option<(K, V)> {
        self.inner.find_map(|node| node.map(|node| node.kv))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.inner.size_hint().1)
    }
}

impl<'a, K: PartialOrd, V> DoubleEndedIterator for Drain<'a, K, V> {
    #[inline]
    fn next_back(&mut self) -> Option<(K, V)> {
        self.inner
            .by_ref()
            .rev()
            .find_map(|node| node.map(|node| node.kv))
    }
}

/// An iterator over the keys of an `ArrayMap`.
#[repr(transparent)]
pub struct Keys<'a, K, V> {
    inner: Iter<'a, K, V>,
}

impl<'a, K, V> Keys<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: Iter<'a, K, V>) -> Self {
        Self { inner }
    }
}

impl<'a, K, V> Iterator for Keys<'a, K, V> {
    type Item = &'a K;

    #[inline]
    fn next(&mut self) -> Option<&'a K> {
        match self.inner.next() {
            Some((k, _v)) => Some(k),
            None => None,
        }
    }
}

/// An iterator over the values of an `ArrayMap`.
#[repr(transparent)]
pub struct Values<'a, K, V> {
    inner: Iter<'a, K, V>,
}

impl<'a, K, V> Values<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: Iter<'a, K, V>) -> Self {
        Self { inner }
    }
}

impl<'a, K, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;

    #[inline]
    fn next(&mut self) -> Option<&'a V> {
        match self.inner.next() {
            Some((_k, v)) => Some(v),
            None => None,
        }
    }
}

/// A mutable iterator over the values of an `ArrayMap`.
#[repr(transparent)]
pub struct ValuesMut<'a, K, V> {
    inner: IterMut<'a, K, V>,
}

impl<'a, K, V> ValuesMut<'a, K, V> {
    #[inline]
    pub(crate) fn new(inner: IterMut<'a, K, V>) -> Self {
        Self { inner }
    }
}

impl<'a, K, V> Iterator for ValuesMut<'a, K, V> {
    type Item = &'a mut V;

    #[inline]
    fn next(&mut self) -> Option<&'a mut V> {
        match self.inner.next() {
            Some((_k, v)) => Some(v),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{rc::Rc, vec::Vec};

    use crate::ArrayMap;

    #[test]
    fn drain_skips_vacant_slots_and_allows_reuse() {
        let mut map = [(2, 20), (1, 10), (3, 30)]
            .iter()
            .copied()
            .collect::<ArrayMap<_, _, 3>>();
        map.remove(&1);

        let mut entries = map.drain().collect::<Vec<_>>();
        entries.sort_unstable();

        assert_eq!(entries, [(2, 20), (3, 30)]);
        assert_eq!(map.len(), 0);
        assert!(map.is_empty());
        assert_eq!(map.get(&2), None);

        map.insert(4, 40);
        assert_eq!(map.get(&4), Some(&40));
    }

    #[test]
    fn dropping_a_partial_drain_releases_remaining_entries() {
        let value = Rc::new(());
        let mut map = ArrayMap::<_, _, 3>::new();
        for key in 0..3 {
            map.insert(key, Rc::clone(&value));
        }

        {
            let mut drain = map.drain();
            assert!(drain.next_back().is_some());
            assert!(drain.next().is_some());
        }

        assert_eq!(Rc::strong_count(&value), 1);
        assert!(map.is_empty());

        map.insert(1, Rc::clone(&value));
        assert!(map.contains_key(&1));
    }

    #[test]
    fn iterate_over_borrowed_array_map_with_a_vacant_slot() {
        let mut map = ArrayMap::<_, _, 3>::new();
        map.extend([(1, 10), (2, 20), (3, 30)]);
        map.remove(&2);

        for (key, value) in &mut map {
            *value += key;
        }

        let mut entries = Vec::new();
        for (&key, &value) in &map {
            entries.push((key, value));
        }

        entries.sort_unstable();
        assert_eq!(entries, [(1, 11), (3, 33)]);
        assert_eq!(map.len(), 2);
    }
}
