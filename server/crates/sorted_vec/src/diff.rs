use itertools::{EitherOrBoth, Itertools};

use super::SortedVec;

pub enum Change<'a, T> {
    Removed(&'a T),
    Added(&'a T),
}

impl<'a, T> Change<'a, T> {
    pub const fn value(self) -> &'a T {
        match self {
            Self::Removed(value) | Self::Added(value) => value,
        }
    }
}

/// A difference between two collections that accounts for repeated values.
pub struct Changes<'a, T> {
    pub removed: Vec<&'a T>,
    pub added: Vec<&'a T>,
}

impl<'a, T> FromIterator<Change<'a, T>> for Changes<'a, T> {
    fn from_iter<I: IntoIterator<Item = Change<'a, T>>>(iter: I) -> Self {
        let mut removed = Vec::new();
        let mut added = Vec::new();
        for change in iter {
            match change {
                Change::Removed(value) => removed.push(value),
                Change::Added(value) => added.push(value),
            }
        }
        Self { removed, added }
    }
}

impl<T: Ord> SortedVec<T> {
    /// Yields the changes that transform `self` into `after`, in ascending order of values.
    pub fn diff<'a>(
        &'a self,
        after: &'a Self,
    ) -> impl Iterator<Item = Change<'a, T>> {
        self.iter()
            .merge_join_by(after, Ord::cmp)
            .filter_map(|entry| match entry {
                EitherOrBoth::Left(value) => Some(Change::Removed(value)),
                EitherOrBoth::Right(value) => Some(Change::Added(value)),
                EitherOrBoth::Both(_, _) => None,
            })
    }
}

#[cfg(test)]
mod tests {
    use hegel::{TestCase, generators as gs};
    use itertools::Itertools;

    use super::{Change, Changes, SortedVec};

    #[hegel::test]
    fn diff_yields_unmatched_occurrences_in_ascending_order(tc: TestCase) {
        let values = gs::vecs(gs::integers::<u8>().max_value(7));
        let old = tc.draw(&values);
        let new = tc.draw(&values);
        let before: SortedVec<_> = old.iter().copied().collect();
        let after: SortedVec<_> = new.iter().copied().collect();

        assert!(before.diff(&after).map(Change::value).is_sorted());

        let Changes { removed, added } = before.diff(&after).collect();
        assert!(removed.iter().all(|value| !added.contains(value)));
        assert_eq!(
            old.iter().chain(added).counts(),
            new.iter().chain(removed).counts()
        );
    }
}
