use crate::Value;
use std::collections::HashSet;
use std::hash::Hash;

/// An eager, owned sequence backed by a Vec.
///
/// Transformations consume the input, allowing storage to be reused.
/// Clone explicitly when the original must survive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List<T>(Vec<T>);

impl<T> List<T> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> List<U> {
        self.0.into_iter().map(f).collect()
    }

    pub fn filter(mut self, mut predicate: impl FnMut(Value<'_, T>) -> bool) -> Self {
        self.0.retain(|item| predicate(Value::new(item)));
        self
    }

    pub fn reject(self, mut predicate: impl FnMut(Value<'_, T>) -> bool) -> Self {
        self.filter(|item| !predicate(item))
    }

    pub fn reverse(mut self) -> Self {
        self.0.reverse();
        self
    }

    pub fn take(mut self, n: usize) -> Self {
        self.0.truncate(n);
        self
    }

    pub fn drop(mut self, n: usize) -> Self {
        let n = n.min(self.count());
        drop(self.0.drain(..n));
        self
    }

    pub fn append(mut self, item: T) -> Self {
        self.0.push(item);
        self
    }
}

impl<T: Ord> List<T> {
    pub fn sort(mut self) -> Self {
        self.0.sort();
        self
    }
}

impl<T: Eq + Hash> List<T> {
    /// Keep the first occurrence of each value, preserving order.
    pub fn uniq(mut self) -> Self {
        let keep: Vec<bool> = {
            let mut seen = HashSet::new();
            self.0.iter().map(|item| seen.insert(item)).collect()
        };
        let mut keep = keep.into_iter();
        self.0.retain(|_| keep.next().unwrap_or(false));
        self
    }
}

impl<T> List<List<T>> {
    pub fn flatten(self) -> List<T> {
        self.into_iter().flatten().collect()
    }
}

impl<T> List<Option<T>> {
    pub fn compact(self) -> List<T> {
        self.into_iter().flatten().collect()
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> From<Vec<T>> for List<T> {
    fn from(items: Vec<T>) -> Self {
        Self(items)
    }
}

impl<T, const N: usize> From<[T; N]> for List<T> {
    fn from(items: [T; N]) -> Self {
        Self(Vec::from(items))
    }
}

impl<T> From<List<T>> for Vec<T> {
    fn from(items: List<T>) -> Self {
        items.into_vec()
    }
}

impl<T> FromIterator<T> for List<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<T> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a List<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
