use hegel::{TestCase, generators as gs};
use itertools::Itertools;

use super::{AlternativeNameRow, ListDiff, OrderedRowChanges};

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

    let removed = before
        .iter()
        .filter(|(id, _)| !after.iter().any(|(other, _)| other == id))
        .counts();
    assert_eq!(diff.removed.into_iter().counts(), removed);

    let expected = after
        .iter()
        .enumerate()
        .filter(|&(index, item)| before.get(index) != Some(item))
        .map(|(index, (id, _))| {
            let old = before.iter().position(|(other, _)| other == id);
            (old, index)
        });
    itertools::assert_equal(
        diff.changed
            .iter()
            .map(|edit| (edit.old_index, edit.new_index)),
        expected,
    );
}

#[test]
fn reordering_names_keeps_row_ids_in_occurrence_order() {
    let rows = [(9, "A"), (1, "B"), (4, "A"), (2, "C"), (3, "D"), (8, "A")]
        .into_iter()
        .map(|(id, name)| AlternativeNameRow {
            id,
            name: name.to_owned(),
        })
        .collect();
    let proposed = ["A", "B", "D", "A", "D", "New"].map(String::from);
    let changes = OrderedRowChanges::between(rows, &proposed)
        .expect("six positions should fit in i32");

    assert_eq!(changes.removed.into_iter().sorted().collect_vec(), [2, 8]);
    let moves = changes.moved.into_iter().map(|row| (row.id, row.position));
    assert_eq!(moves.sorted().collect_vec(), [(3, 2), (4, 3)]);
    let additions = changes
        .added
        .into_iter()
        .map(|row| (row.position, row.name));
    assert_eq!(additions.sorted().collect_vec(), [(4, "D"), (5, "New")]);
}
