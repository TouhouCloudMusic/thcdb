use hegel::{TestCase, generators as gs};
use itertools::Itertools;

use super::{ItemChange, ListDiff, OrderedSetChanges, PositionedValue};

#[hegel::test]
fn list_diff_reports_only_insertions_removals_moves_and_content_changes(
    tc: TestCase,
) {
    let items = gs::vecs(gs::tuples2(
        gs::integers::<u8>().max_value(15),
        gs::booleans(),
    ))
    .max_size(16)
    .unique_by(|&(id, _)| id);
    let before = tc.draw(&items);
    let after = tc.draw(&items);
    let diff = ListDiff::by_key(&before, &after, |&(id, _)| id);

    assert_eq!(diff.is_empty(), before == after);
    let removed = before
        .iter()
        .filter(|(id, _)| !after.iter().any(|(other, _)| other == id))
        .counts();
    assert_eq!(diff.removed().counts(), removed);

    let expected = after
        .iter()
        .enumerate()
        .filter(|&(index, item)| before.get(index) != Some(item))
        .map(|(position, value)| {
            let previous = before
                .iter()
                .enumerate()
                .find(|(_, item)| item.0 == value.0)
                .map(|(position, value)| PositionedValue { position, value });
            ItemChange {
                previous,
                position,
                value,
            }
        });
    itertools::assert_equal(diff.changed(), expected);
}

#[hegel::test]
fn ordered_set_changes_preserve_target_order_and_report_membership_changes(
    tc: TestCase,
) {
    let items = gs::vecs(gs::integers::<u8>().max_value(15))
        .max_size(16)
        .unique_by(|&id| id);
    let before = tc.draw(&items);
    let after = tc.draw(&items);
    let Some(changes) = OrderedSetChanges::between(&before, &after) else {
        assert_eq!(before, after);
        return;
    };

    assert_ne!(before, after);
    assert_eq!(changes.target_order, after);
    let added = after.iter().filter(|id| !before.contains(id));
    let removed = before.iter().filter(|id| !after.contains(id));
    itertools::assert_equal(changes.added.iter(), added.clone());
    assert_eq!(changes.removed.iter().counts(), removed.clone().counts());
    assert_eq!(
        changes.symmetric_difference().counts(),
        added.chain(removed).counts(),
    );
}

#[test]
fn reordering_changes_the_target_without_changing_membership() {
    let changes = OrderedSetChanges::between(&[1, 2], &[2, 1])
        .expect("a different order should produce a change");
    assert_eq!(changes.target_order, [2, 1]);
    assert_eq!(changes.added, Vec::<i32>::new());
    assert_eq!(changes.removed, Vec::<i32>::new());
}
