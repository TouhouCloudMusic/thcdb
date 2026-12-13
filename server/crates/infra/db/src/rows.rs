use std::collections::{BTreeMap, VecDeque};

use crate::error::DatabaseFailure;

#[cfg(test)]
mod tests;

pub struct ListEdit {
    /// `None` for a new item.
    pub old_index: Option<usize>,
    pub new_index: usize,
}

pub struct ListDiff<'a, T> {
    pub removed: Vec<&'a T>,
    pub changed: Vec<ListEdit>,
}

impl<'a, T> ListDiff<'a, T> {
    /// Constructs a diff between `before` and `after` using the keys
    /// extracted by the given closure.
    ///
    /// Equal keys identify the same item across lists. Keys must be unique
    /// within each list. The diff lists new, moved, and edited items in
    /// the order they appear in `after`.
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
                removed: Vec::new(),
                changed: Vec::new(),
            };
        }

        let mut previous: BTreeMap<_, _> = before
            .iter()
            .enumerate()
            .map(|(index, item)| (key(item), index))
            .collect();

        let mut changed = Vec::new();

        for (new_index, item) in after.iter().enumerate() {
            let old_index = previous.remove(&key(item));
            if old_index == Some(new_index) && &before[new_index] == item {
                continue;
            }
            changed.push(ListEdit {
                old_index,
                new_index,
            });
        }

        Self {
            removed: previous
                .into_values()
                .map(|index| &before[index])
                .collect(),
            changed,
        }
    }
}

#[derive(Clone, sea_orm::FromQueryResult)]
pub struct AlternativeNameRow {
    pub id: i32,
    pub name: String,
}

pub struct MovedRow {
    pub id: i32,
    pub position: i32,
}

pub struct AddedRow<'a> {
    pub position: i32,
    pub name: &'a str,
}

pub struct OrderedRowChanges<'a> {
    pub removed: Vec<i32>,
    pub moved: Vec<MovedRow>,
    pub added: Vec<AddedRow<'a>>,
}

impl<'a> OrderedRowChanges<'a> {
    /// Computes the changes from the stored names to the proposed sequence.
    /// Rows must be in position order. Repeated names match in occurrence order.
    pub fn between(
        rows: Vec<AlternativeNameRow>,
        proposed: &'a [String],
    ) -> Result<Self, DatabaseFailure> {
        let mut previous = rows.into_iter().enumerate().fold(
            BTreeMap::<_, VecDeque<_>>::new(),
            |mut previous, (index, row)| {
                previous
                    .entry(row.name)
                    .or_default()
                    .push_back((row.id, index));
                previous
            },
        );

        let mut moved = Vec::new();
        let mut added = Vec::new();
        for (index, name) in proposed.iter().enumerate() {
            let Some((id, old_index)) =
                previous.get_mut(name).and_then(VecDeque::pop_front)
            else {
                added.push(AddedRow {
                    position: i32::try_from(index)?,
                    name,
                });
                continue;
            };

            if old_index != index {
                moved.push(MovedRow {
                    id,
                    position: i32::try_from(index)?,
                });
            }
        }
        let removed =
            previous.into_values().flatten().map(|(id, _)| id).collect();

        Ok(Self {
            removed,
            moved,
            added,
        })
    }
}
