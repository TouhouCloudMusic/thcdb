use std::collections::{BTreeMap, HashSet};
use std::hash::Hash;

#[cfg(test)]
mod tests;

/// A value and its zero-based position in a list.
#[derive(Debug, PartialEq, Eq)]
pub struct PositionedValue<'a, T> {
    pub position: usize,
    pub value: &'a T,
}

/// An item inserted, moved, or modified in the new list.
#[derive(Debug, PartialEq, Eq)]
pub struct ItemChange<'a, T> {
    /// The item with the same key in `before`, or `None` for an insertion.
    pub previous: Option<PositionedValue<'a, T>>,
    /// The zero-based position in `after`.
    pub position: usize,
    /// The value in `after`.
    pub value: &'a T,
}

struct ChangeIndices {
    old_index: Option<usize>,
    new_index: usize,
}

/// The removals and item changes that turn one list into another.
pub struct ListDiff<'a, T> {
    before: &'a [T],
    after: &'a [T],
    removed: Vec<usize>,
    changed: Vec<ChangeIndices>,
}

impl<'a, T> ListDiff<'a, T> {
    /// Constructs a diff between `before` and `after` using the keys extracted by `key`.
    ///
    /// Keys must be unique within each list. Equal items must have equal
    /// keys because the comparison skips key extraction when the lists are equal.
    /// Items with the same key appear in [`Self::changed`] if their
    /// positions or values differ.
    ///
    /// ```
    /// use list_diff::{ItemChange, ListDiff, PositionedValue};
    ///
    /// let before = [(1, "A"), (2, "B"), (3, "C")];
    /// let after = [(2, "B2"), (4, "D"), (3, "C2")];
    /// let diff = ListDiff::by_key(&before, &after, |item| item.0);
    ///
    /// assert!(diff.removed().eq([&(1, "A")]));
    /// assert!(diff.changed().eq([
    ///     ItemChange {
    ///         previous: Some(PositionedValue {
    ///             position: 1,
    ///             value: &(2, "B")
    ///         }),
    ///         position: 0,
    ///         value: &(2, "B2"),
    ///     },
    ///     ItemChange {
    ///         previous: None,
    ///         position: 1,
    ///         value: &(4, "D")
    ///     },
    ///     ItemChange {
    ///         previous: Some(PositionedValue {
    ///             position: 2,
    ///             value: &(3, "C")
    ///         }),
    ///         position: 2,
    ///         value: &(3, "C2"),
    ///     },
    /// ]));
    /// ```
    pub fn by_key<K: Ord>(
        before: &'a [T],
        after: &'a [T],
        key: impl Fn(&'a T) -> K,
    ) -> Self
    where
        T: PartialEq,
    {
        if before == after {
            return Self {
                before,
                after,
                removed: Vec::new(),
                changed: Vec::new(),
            };
        }

        let mut previous: BTreeMap<_, _> =
            before.iter().map(&key).zip(0..).collect();

        let mut changed = Vec::new();
        for (new_index, item) in after.iter().enumerate() {
            let old_index = previous.remove(&key(item));
            if old_index == Some(new_index) && &before[new_index] == item {
                continue;
            }
            changed.push(ChangeIndices {
                old_index,
                new_index,
            });
        }

        Self {
            before,
            after,
            removed: previous.into_values().collect(),
            changed,
        }
    }

    /// Constructs a diff between `before` and `after` using each value as its own key.
    ///
    /// Each value must occur at most once in each list.
    pub fn by_value(before: &'a [T], after: &'a [T]) -> Self
    where
        T: Ord,
    {
        Self::by_key(before, after, |value| value)
    }

    pub const fn is_empty(&self) -> bool {
        self.removed.is_empty() && self.changed.is_empty()
    }

    /// Items in `before` whose keys are absent from `after`, in unspecified order.
    pub fn removed(&self) -> impl ExactSizeIterator<Item = &'a T> {
        self.removed.iter().map(|&index| &self.before[index])
    }

    /// Inserted, moved, or modified items in the order they appear in `after`.
    pub fn changed(&self) -> impl ExactSizeIterator<Item = ItemChange<'a, T>> {
        self.changed.iter().map(|change| ItemChange {
            previous: change.old_index.map(|position| PositionedValue {
                position,
                value: &self.before[position],
            }),
            position: change.new_index,
            value: &self.after[change.new_index],
        })
    }
}

/// Membership changes and the final order of a sequence of distinct values.
pub struct OrderedSetChanges<'a, T> {
    pub target_order: &'a [T],
    /// New values in target order.
    pub added: Vec<T>,
    /// Values absent from the target, in unspecified order.
    pub removed: Vec<T>,
}

impl<'a, T: Eq + Hash + Clone> OrderedSetChanges<'a, T> {
    /// Each input must contain unique values. Returns `None` only when both
    /// membership and order are unchanged.
    pub fn between(before: &[T], after: &'a [T]) -> Option<Self> {
        if before == after {
            return None;
        }

        let mut removed = before.iter().collect::<HashSet<_>>();
        let added = after
            .iter()
            .filter(|value| !removed.remove(*value))
            .cloned()
            .collect();

        Some(Self {
            target_order: after,
            added,
            removed: removed.into_iter().cloned().collect(),
        })
    }

    /// Iterates over values that joined or left the set, excluding moves.
    pub fn symmetric_difference(&self) -> impl Iterator<Item = &T> {
        self.added.iter().chain(&self.removed)
    }
}
