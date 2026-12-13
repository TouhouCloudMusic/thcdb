use std::ops::Deref;

use serde::{Deserialize, Serialize};

mod diff;

pub use diff::{Change, Changes};

/// A vector stored in ascending order.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(from = "Vec<T>")]
pub struct SortedVec<T: Ord>(Vec<T>);

impl<T: Ord> SortedVec<T> {
    pub fn from_unsorted(mut values: Vec<T>) -> Self {
        values.sort_unstable();
        Self(values)
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

impl<T: Ord> From<Vec<T>> for SortedVec<T> {
    fn from(values: Vec<T>) -> Self {
        Self::from_unsorted(values)
    }
}

impl<T: Ord> FromIterator<T> for SortedVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_unsorted(iter.into_iter().collect())
    }
}

impl<T: Ord> Deref for SortedVec<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Ord> IntoIterator for SortedVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T: Ord> IntoIterator for &'a SortedVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// A set stored in ascending order without duplicates.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(from = "Vec<T>")]
pub struct SortedSet<T: Ord>(SortedVec<T>);

impl<T: Ord> SortedSet<T> {
    pub fn from_unsorted(values: Vec<T>) -> Self {
        let mut values = SortedVec::from_unsorted(values);
        values.0.dedup();
        Self(values)
    }

    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0.into_vec()
    }
}

impl<T: Ord> Default for SortedSet<T> {
    fn default() -> Self {
        Self(SortedVec(Vec::new()))
    }
}

impl<T: Ord> From<Vec<T>> for SortedSet<T> {
    fn from(values: Vec<T>) -> Self {
        Self::from_unsorted(values)
    }
}

impl<T: Ord> FromIterator<T> for SortedSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_unsorted(iter.into_iter().collect())
    }
}

impl<T: Ord> Deref for SortedSet<T> {
    type Target = SortedVec<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Ord> IntoIterator for SortedSet<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use hegel::{TestCase, generators as gs};

    use super::{SortedSet, SortedVec};

    #[hegel::test]
    fn sorted_vec_sorts_and_keeps_duplicates_on_deserialization(tc: TestCase) {
        let mut values = tc.draw(gs::vecs(gs::integers::<u8>().max_value(7)));
        let decoded: SortedVec<u8> =
            serde_json::from_value(serde_json::json!(values))
                .expect("any array of bytes should be valid");

        values.sort_unstable();
        assert_eq!(decoded.into_vec(), values);
    }

    #[hegel::test]
    fn sorted_set_round_trips_as_a_sorted_array_without_duplicates(
        tc: TestCase,
    ) {
        let values = tc.draw(gs::vecs(gs::integers::<u8>().max_value(7)));
        let decoded: SortedSet<u8> =
            serde_json::from_value(serde_json::json!(values))
                .expect("any array of bytes should be valid");

        let expected = BTreeSet::from_iter(values);
        assert_eq!(serde_json::json!(decoded), serde_json::json!(expected));
    }
}
