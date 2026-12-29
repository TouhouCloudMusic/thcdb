use hegel::{TestCase, generators as gs};

use super::RowChanges;

#[hegel::test]
fn removing_distinct_entries_preserves_the_remaining_row_ids_and_order(
    tc: TestCase,
) {
    let keep = tc.draw(gs::vecs(gs::booleans()));
    let rows: Vec<_> = (0_i32..).zip((0..keep.len()).rev()).collect();
    let mut proposed = Vec::new();
    let mut removed = Vec::new();
    for (&(id, value), keep) in rows.iter().zip(keep) {
        if keep {
            proposed.push(value);
        } else {
            removed.push(id);
        }
    }

    let changes = RowChanges::between(rows, &proposed);
    assert!(changes.updated.is_empty());
    assert_eq!(changes.added, &[] as &[usize]);
    assert_eq!(changes.removed, removed);
}
