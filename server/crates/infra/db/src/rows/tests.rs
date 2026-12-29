use itertools::Itertools;

use super::{AlternativeNameRow, OrderedRowChanges, PositionColumns};
use crate::error::DatabaseFailure;

#[test]
fn unchanged_values_need_no_position_writes() -> Result<(), DatabaseFailure> {
    assert!(PositionColumns::between(&[10, 20], &[10, 20])?.is_none());
    Ok(())
}

#[test]
fn only_inserted_and_moved_values_get_new_positions()
-> Result<(), DatabaseFailure> {
    let columns =
        PositionColumns::between(&[10, 20, 30, 40], &[30, 20, 50, 10])?.expect(
            "a change in membership and order should produce position columns",
        );

    assert_eq!(columns.removed, [40]);
    assert_eq!(columns.values, [30, 50, 10]);
    assert_eq!(columns.positions, [0, 2, 3]);
    Ok(())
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
