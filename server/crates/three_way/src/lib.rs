use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

/// Two versions of a value and the common base they were edited from.
///
/// Use the base to distinguish a change on one side from conflicting
/// changes on both sides. Merge a single value with [`Self::merge_value`]
/// or merge lists by [group](Self::merge_groups_by_key),
/// [item](Self::merge_ordered) or [item key](Self::merge_ordered_by_key).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreeWay<T> {
    /// The version both sides started from.
    pub base: T,
    /// The version submitted for merging.
    pub proposed: T,
    /// The version to merge the proposal into.
    pub current: T,
}

impl<T> ThreeWay<T> {
    /// Pairs a proposal and the current version with their common base.
    pub const fn new(base: T, proposed: T, current: T) -> Self {
        Self {
            base,
            proposed,
            current,
        }
    }

    /// Borrows all three versions so the originals remain available after a merge.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let titles = ThreeWay {
    ///     base: String::from("Moon"),
    ///     proposed: String::from("Moonlight"),
    ///     current: String::from("Moon"),
    /// };
    /// assert_eq!(titles.as_ref().merge_value(), Some(&titles.proposed));
    /// ```
    pub const fn as_ref(&self) -> ThreeWay<&T> {
        ThreeWay {
            base: &self.base,
            proposed: &self.proposed,
            current: &self.current,
        }
    }

    /// Applies `f` to each version and keeps the three results in their original roles.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let titles = ThreeWay {
    ///     base: "Moon",
    ///     proposed: "Moonlight",
    ///     current: " Moon ",
    /// };
    /// assert_eq!(titles.map(str::trim).merge_value(), Some("Moonlight"));
    /// ```
    pub fn map<U>(self, f: impl Fn(T) -> U) -> ThreeWay<U> {
        ThreeWay {
            base: f(self.base),
            proposed: f(self.proposed),
            current: f(self.current),
        }
    }

    /// Like [`Self::map`], but stops and returns `None` if any conversion fails.
    ///
    /// Calls `f` on `base`, `proposed`, then `current`. If all three calls return
    /// `Some`, the result contains the three converted values.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let tracks = ThreeWay {
    ///     base: "1",
    ///     proposed: "?",
    ///     current: "2",
    /// };
    /// assert_eq!(tracks.try_map(|s| s.parse::<u8>().ok()), None);
    /// ```
    pub fn try_map<U>(self, f: impl Fn(T) -> Option<U>) -> Option<ThreeWay<U>> {
        Some(ThreeWay {
            base: f(self.base)?,
            proposed: f(self.proposed)?,
            current: f(self.current)?,
        })
    }
}

impl<T: PartialEq> ThreeWay<T> {
    /// Returns the value both sides agree on or the only change from `base`.
    /// Returns `None` if both sides changed the value differently.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let versions = ThreeWay {
    ///     base: 1,
    ///     proposed: 2,
    ///     current: 1,
    /// };
    /// assert_eq!(versions.merge_value(), Some(2));
    ///
    /// let conflict = ThreeWay {
    ///     current: 3,
    ///     ..versions
    /// };
    /// assert_eq!(conflict.merge_value(), None);
    /// ```
    pub fn merge_value(self) -> Option<T> {
        if self.proposed == self.current || self.proposed == self.base {
            Some(self.current)
        } else {
            (self.current == self.base).then_some(self.proposed)
        }
    }
}

impl<T: Clone + Ord> ThreeWay<&[T]> {
    /// Merges ordered lists using each item as its own key.
    ///
    /// Changing an item counts as deleting it and inserting a new item.
    /// Use [`Self::merge_ordered_by_key`] to track edits by a stable key.
    ///
    /// Here both sides delete `A`, but only `proposed` adds `C`. The merge
    /// returns `None` because `C` could be a replacement for `A`.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let names: ThreeWay<&[_]> = ThreeWay {
    ///     base: &["A", "B"],
    ///     proposed: &["B", "C"],
    ///     current: &["B"],
    /// };
    /// assert_eq!(names.merge_ordered(), None);
    /// ```
    pub fn merge_ordered(self) -> Option<Vec<T>> {
        self.merge_ordered_by_key(std::convert::identity)
    }
}

impl<'a, T: Clone + PartialEq> ThreeWay<&'a [T]> {
    /// Merges ordered lists by a stable key. An edit on one side follows
    /// the item when the other side moves it.
    ///
    /// Returns `None` if both sides edit the same item differently or reorder
    /// the surviving items differently. Deleting an item also conflicts
    /// with editing or moving it on the other side.
    ///
    /// If both sides insert the same key, they must agree on its value
    /// and position. Different insertions must have an unambiguous order.
    /// Merging `[A, X, B]` and `[A, Y, B]` against `[A, B]` returns `None`
    /// because neither side specifies whether `X` or `Y` comes first.
    ///
    /// If both sides delete the same item, they must agree on the set of
    /// new keys because an insertion could be a replacement.
    ///
    /// Duplicate keys in any list cause the merge to return `None` unless
    /// both sides agree on the entire list or only one side changed.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let tracks: ThreeWay<&[_]> = ThreeWay {
    ///     base: &[(1, "A"), (2, "B")],
    ///     proposed: &[(1, "A"), (2, "B2")],
    ///     current: &[(2, "B"), (1, "A")],
    /// };
    /// assert_eq!(
    ///     tracks.merge_ordered_by_key(|track| track.0),
    ///     Some(vec![(2, "B2"), (1, "A")]),
    /// );
    /// ```
    pub fn merge_ordered_by_key<K: Ord>(
        self,
        key: impl Fn(&'a T) -> K,
    ) -> Option<Vec<T>> {
        if let Some(rows) = self.merge_value() {
            return Some(rows.to_vec());
        }

        // Sort the keys together so each run gives all positions for one item.
        let mut keys = Vec::with_capacity(
            self.base.len() + self.proposed.len() + self.current.len(),
        );
        for (version, rows) in [self.base, self.proposed, self.current]
            .into_iter()
            .enumerate()
        {
            keys.extend(
                rows.iter()
                    .enumerate()
                    .map(|(i, row)| (key(row), version, i)),
            );
        }
        keys.sort_unstable_by(|a, b| a.0.cmp(&b.0));

        let empty = Row {
            base: None,
            other: None,
            value: None,
        };
        let mut proposed = vec![empty.clone(); self.proposed.len()];
        let mut current = vec![empty; self.current.len()];
        let mut merged_len = 0;
        let mut deleted_by_both = false;
        let mut added_by_one = false;

        for group in keys.chunk_by(|a, b| a.0 == b.0) {
            let mut positions = [None; 3];
            for &(_, version, i) in group {
                if positions[version].replace(i).is_some() {
                    return None;
                }
            }

            let [base, left, right] = positions;
            let value = ThreeWay {
                base: base.map(|i| &self.base[i]),
                proposed: left.map(|i| &self.proposed[i]),
                current: right.map(|i| &self.current[i]),
            }
            .merge_value()?;

            deleted_by_both |= left.is_none() && right.is_none();
            added_by_one |= base.is_none() && group.len() == 1;
            merged_len += usize::from(value.is_some());

            if let Some(i) = left {
                proposed[i] = Row {
                    base,
                    other: right,
                    value,
                };
            }
            if let Some(i) = right {
                current[i] = Row {
                    base,
                    other: left,
                    value,
                };
            }
        }
        drop(keys);

        // A one-sided addition could be a replacement for the deleted item.
        if deleted_by_both && added_by_one {
            return None;
        }

        let proposed_reordered = reordered(&proposed)?;
        let current_reordered = reordered(&current)?;
        if proposed_reordered
            && current_reordered
            && !proposed.iter().filter_map(Row::anchor).is_sorted()
        {
            return None;
        }

        if proposed_reordered {
            merge_order(&proposed, &current, merged_len)
        } else {
            merge_order(&current, &proposed, merged_len)
        }
    }

    /// Merges each key's entire sequence of items as one value.
    ///
    /// Changes to different keys merge independently. If both sides change
    /// the same group differently, even at different positions, the merge
    /// returns `None`. The result lists groups in key order and preserves
    /// the order of items within each group.
    ///
    /// ```
    /// use three_way::ThreeWay;
    ///
    /// let titles: ThreeWay<&[_]> = ThreeWay {
    ///     base: &[("en", "A"), ("en", "B"), ("fr", "C")],
    ///     proposed: &[("en", "X"), ("en", "B"), ("fr", "C")],
    ///     current: &[("en", "A"), ("en", "B"), ("fr", "Y")],
    /// };
    /// assert_eq!(
    ///     titles.merge_groups_by_key(|title| &title.0),
    ///     Some(vec![("en", "X"), ("en", "B"), ("fr", "Y")]),
    /// );
    ///
    /// let competing = ThreeWay {
    ///     current: &[("en", "A"), ("en", "Y"), ("fr", "C")][..],
    ///     ..titles
    /// };
    /// assert_eq!(competing.merge_groups_by_key(|title| &title.0), None);
    /// ```
    pub fn merge_groups_by_key<K: Ord>(
        self,
        key: impl Fn(&'a T) -> K,
    ) -> Option<Vec<T>> {
        let sorted = |rows: &'a [T]| rows.iter().map(&key).is_sorted();
        if sorted(self.base) && sorted(self.proposed) && sorted(self.current) {
            return self.merge_sorted_groups(key);
        }

        // Unsorted input may split a group across nonadjacent runs.
        let mut groups: BTreeMap<K, ThreeWay<Vec<&T>>> = BTreeMap::new();
        for row in self.base {
            groups.entry(key(row)).or_default().base.push(row);
        }
        for row in self.proposed {
            groups.entry(key(row)).or_default().proposed.push(row);
        }
        for row in self.current {
            groups.entry(key(row)).or_default().current.push(row);
        }

        let mut merged = Vec::new();
        for group in groups.into_values() {
            merged.extend(group.merge_value()?.into_iter().cloned());
        }
        Some(merged)
    }

    fn merge_sorted_groups<K: Ord>(
        self,
        key: impl Fn(&'a T) -> K,
    ) -> Option<Vec<T>> {
        let mut merged =
            Vec::with_capacity(self.proposed.len().max(self.current.len()));
        let mut rows = [self.base, self.proposed, self.current];
        let mut keys = rows.map(|items| items.iter().map(&key).peekable());

        loop {
            let heads = keys.each_mut().map(|items| items.peek());
            let Some(&next) = heads.iter().flatten().min() else {
                return Some(merged);
            };
            let selected = heads.map(|head| head == Some(next));

            // Consume the cached head and its equal successors. The first
            // different key stays in the iterator for the next group.
            let [base, proposed, current] = [0, 1, 2].map(|i| {
                if selected[i]
                    && let Some(head) = keys[i].next()
                {
                    while keys[i].next_if_eq(&head).is_some() {}
                }
                let (group, rest) =
                    rows[i].split_at(rows[i].len() - keys[i].len());
                rows[i] = rest;
                group
            });
            let group = ThreeWay::new(base, proposed, current);
            merged.extend_from_slice(group.merge_value()?);
        }
    }
}

// Keep deleted rows in place so cross-references use the original indices.
#[derive(Clone)]
struct Row<'a, T> {
    base: Option<usize>,
    other: Option<usize>,
    value: Option<&'a T>,
}

impl<T> Row<'_, T> {
    const fn is_insertion(&self) -> bool {
        self.base.is_none()
    }

    // Only surviving base items count when comparing the two reorders.
    fn anchor(&self) -> Option<usize> {
        self.base.and(self.other)
    }
}

fn reordered<T>(rows: &[Row<'_, T>]) -> Option<bool> {
    let mut max_seen = None;
    let mut last_deleted = None;
    let mut reordered = false;

    for row in rows {
        let Some(base) = row.base else {
            continue;
        };

        // A reversal involving a deleted item conflicts whichever item came first.
        let reversed = max_seen > Some(base);
        if last_deleted > Some(base) || (row.other.is_none() && reversed) {
            return None;
        }

        if row.other.is_none() {
            last_deleted = Some(base);
        }
        reordered |= reversed;
        max_seen = max_seen.max(Some(base));
    }
    Some(reordered)
}

fn merge_order<T: Clone>(
    target: &[Row<'_, T>],
    other: &[Row<'_, T>],
    merged_len: usize,
) -> Option<Vec<T>> {
    // Shared items divide the list into gaps. In APXB and AXQB, the shared
    // insertion X puts P and Q in separate gaps, so the result is APXQB.
    let shared = target
        .iter()
        .enumerate()
        .filter_map(|(i, row)| row.other.map(|j| (i, j)));
    let end = (target.len(), other.len());
    let mut merged = Vec::with_capacity(merged_len);
    let mut target_start = 0;
    let mut previous_in_other = None;

    for (target_end, other_end) in shared.chain([end]) {
        // An insertion must keep its neighbors in the same order. At the
        // start or end of the list, it must keep its only neighbor.
        let other_left = other[..other_end]
            .iter()
            .rposition(|row| row.other.is_some());
        if other_left != previous_in_other {
            // Check both endpoints too. Reordering AXBC to AXCB changes
            // the right neighbor of a shared insertion X.
            let mut span = other[other_left.unwrap_or(0)..other_end]
                .iter()
                .chain(other.get(other_end));
            if span.any(Row::is_insertion) {
                return None;
            }
        }

        let other_start = other_left.map_or(0, |index| index + 1);
        let target_gap = &target[target_start..target_end];
        let other_gap = &other[other_start..other_end];
        if target_gap.iter().any(Row::is_insertion)
            && other_gap.iter().any(Row::is_insertion)
        {
            return None;
        }

        // Skipping deleted rows leaves insertions from at most one side.
        let gap = target_gap.iter().chain(other_gap);
        merged.extend(gap.filter_map(|row| row.value).cloned());
        if let Some(row) = target.get(target_end) {
            merged.push(row.value?.clone());
        }
        target_start = target_end + 1;
        previous_in_other = Some(other_end);
    }
    Some(merged)
}
