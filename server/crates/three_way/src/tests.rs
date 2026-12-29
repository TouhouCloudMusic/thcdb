use std::cell::RefCell;

use hegel::{TestCase, generators as gs};
use itertools::Itertools;

use super::ThreeWay;

#[hegel::test]
fn composed_projections_preserve_the_first_item_of_each_version(tc: TestCase) {
    let rows = gs::vecs(gs::integers::<u8>()).max_size(10);
    let versions = ThreeWay {
        base: tc.draw(&rows),
        proposed: tc.draw(&rows),
        current: tc.draw(&rows),
    };
    let expected = ThreeWay {
        base: versions.base.first(),
        proposed: versions.proposed.first(),
        current: versions.current.first(),
    };

    let slices = versions.as_ref().map(Vec::as_slice);
    assert_eq!(slices.map(<[_]>::first), expected);
    assert_eq!(versions.as_ref().map(|rows| rows.first()), expected);
}

#[hegel::test]
fn try_map_visits_versions_in_order_until_the_first_failure(tc: TestCase) {
    let values = gs::integers::<u8>().max_value(3);
    let versions = ThreeWay {
        base: tc.draw(&values),
        proposed: tc.draw(&values),
        current: tc.draw(&values),
    };
    let visited = RefCell::new(Vec::new());
    let result = versions.try_map(|value| {
        visited.borrow_mut().push(value);
        value.checked_sub(1)
    });

    let inputs = [versions.base, versions.proposed, versions.current];
    if let Some(i) = inputs.iter().position(|&value| value == 0) {
        assert_eq!(result, None);
        assert_eq!(visited.into_inner(), &inputs[..=i]);
    } else {
        assert_eq!(result, Some(versions.map(|value| value - 1)));
        assert_eq!(visited.into_inner(), inputs);
    }
}

#[hegel::test]
fn one_sided_or_identical_changes_preserve_even_repeated_keys(tc: TestCase) {
    let rows = gs::vecs(gs::integers::<u8>().max_value(5)).max_size(20);
    let base = tc.draw(&rows);
    let changed = tc.draw(&rows);
    for (proposed, current) in
        [(&base, &changed), (&changed, &base), (&changed, &changed)]
    {
        let versions: ThreeWay<&[_]> = ThreeWay {
            base: &base,
            proposed,
            current,
        };
        assert_eq!(versions.merge_value(), Some(changed.as_slice()));
        assert_eq!(versions.merge_ordered().as_ref(), Some(&changed));
    }
}

#[hegel::test]
fn groups_merge_independently_but_edits_within_one_group_conflict(
    tc: TestCase,
) {
    let names = gs::vecs(gs::integers::<u8>()).min_size(2).max_size(10);
    let base = tc
        .draw(names)
        .into_iter()
        .map(|name| (0, name))
        .collect_vec();
    let mut proposal = base.clone();
    proposal[0].1 ^= 1;
    let mut current = base.clone();
    current.push((1, 0));
    let mut expected = proposal.clone();
    expected.push((1, 0));
    assert_eq!(
        ThreeWay::<&[_]> {
            base: &base,
            proposed: &proposal,
            current: &current
        }
        .merge_groups_by_key(|row| row.0),
        Some(expected)
    );

    current[1].1 ^= 1;
    assert_eq!(
        ThreeWay::<&[_]> {
            base: &base,
            proposed: &proposal,
            current: &current
        }
        .merge_groups_by_key(|row| row.0),
        None
    );
}

#[hegel::test]
fn edits_follow_reordered_items_but_conflict_with_their_deletion(tc: TestCase) {
    let len = tc.draw(gs::integers::<usize>().min_value(2).max_value(20));
    let i = tc.draw(gs::integers::<usize>().max_value(len - 1));
    let offset =
        tc.draw(gs::integers::<usize>().min_value(1).max_value(len - 1));
    let base = (0..len).map(|id| (id, false)).collect_vec();
    let merge = |proposed: &[_], current: &[_]| {
        ThreeWay::<&[_]> {
            base: &base,
            proposed,
            current,
        }
        .merge_ordered_by_key(|row| &row.0)
    };
    let mut edited = base.clone();
    edited[i].1 = true;
    let mut reordered = base.clone();
    reordered.rotate_left(offset);
    let mut expected = edited.clone();
    expected.rotate_left(offset);
    assert_eq!(merge(&edited, &reordered), Some(expected));

    let mut deleted = base.clone();
    deleted.remove(i);
    assert_eq!(merge(&deleted, &edited), None);
    assert_eq!(merge(&deleted, &reordered), None);

    let mut shifted = base.clone();
    shifted.insert(0, (len, false));
    let mut expected = deleted.clone();
    expected.insert(0, (len, false));
    assert_eq!(merge(&deleted, &shifted), Some(expected));
}

#[hegel::test]
fn concurrent_insertions_require_distinct_gaps(tc: TestCase) {
    let len = tc.draw(gs::integers::<usize>().max_value(20));
    let gap = gs::integers::<usize>().max_value(len);
    let i = tc.draw(&gap);
    let j = tc.draw(&gap);
    let base = (0..len).collect_vec();
    let mut proposal = base.clone();
    proposal.insert(i, len);
    let mut current = base.clone();
    current.insert(j, len + 1);

    let expected = if i == j {
        None
    } else {
        let mut expected = proposal.clone();
        expected.insert(if j < i { j } else { j + 1 }, len + 1);
        Some(expected)
    };
    assert_eq!(
        ThreeWay::<&[_]> {
            base: &base,
            proposed: &proposal,
            current: &current
        }
        .merge_ordered(),
        expected
    );
}

#[test]
fn a_shared_insertion_splits_a_gap() {
    let merge = |current: &[u8]| {
        ThreeWay::<&[u8]>::new(b"AB", b"APXB", current).merge_ordered()
    };
    assert_eq!(merge(b"AXQB"), Some(b"APXQB".to_vec()));
    assert_eq!(merge(b"AQXB"), None);
}

#[test]
fn a_reorder_must_preserve_both_neighbors_of_a_shared_insertion() {
    for (proposed, current) in [(b"AXCB", b"AXBC"), (b"BAXC", b"ABXC")] {
        let versions = ThreeWay::<&[u8]>::new(b"ABC", proposed, current);
        assert_eq!(versions.merge_ordered(), None);
    }
}

#[hegel::test]
fn deletion_conflicts_with_replacing_the_same_item_on_either_side(
    tc: TestCase,
) {
    let len = tc.draw(gs::integers::<usize>().min_value(1).max_value(20));
    let i = tc.draw(gs::integers::<usize>().max_value(len - 1));
    let base = (0..len).collect_vec();
    let mut deleted = base.clone();
    deleted.remove(i);
    let mut replaced = base.clone();
    replaced[i] = len;

    for (proposed, current) in [(&deleted, &replaced), (&replaced, &deleted)] {
        assert_eq!(
            ThreeWay::<&[_]> {
                base: &base,
                proposed,
                current
            }
            .merge_ordered(),
            None
        );
    }
}

#[hegel::test]
fn ambiguous_keys_or_competing_replacements_leave_the_list_unresolved(
    tc: TestCase,
) {
    let len = tc.draw(gs::integers::<usize>().min_value(2).max_value(20));
    let i = tc.draw(gs::integers::<usize>().max_value(len - 1));
    let base = (0..len).collect_vec();
    let mut proposal = base.clone();
    proposal[i] = len;
    let mut current = base.clone();
    current.remove(i);
    current.push(len + 1);
    assert_eq!(
        ThreeWay::<&[_]> {
            base: &base,
            proposed: &proposal,
            current: &current
        }
        .merge_ordered(),
        None
    );

    let mut duplicate = base.clone();
    duplicate.push(base[(i + 1) % len]);
    assert_eq!(
        ThreeWay::<&[_]> {
            base: &base,
            proposed: &proposal,
            current: &duplicate
        }
        .merge_ordered(),
        None
    );
}

#[hegel::test]
fn insertions_survive_reorders_only_when_their_gap_is_preserved(tc: TestCase) {
    let len = tc.draw(gs::integers::<usize>().min_value(3).max_value(20));
    let first = tc.draw(gs::integers::<usize>().max_value(len - 2));
    let gap = tc.draw(gs::integers::<usize>().max_value(len));
    let base = (0..len).collect_vec();
    let mut reordered = base.clone();
    reordered.swap(first, first + 1);
    let mut added = base.clone();
    added.insert(gap, len);

    let expected = if (first..=first + 2).contains(&gap) {
        None
    } else {
        let mut merged = reordered.clone();
        merged.insert(gap, len);
        Some(merged)
    };
    for (proposed, current) in [(&added, &reordered), (&reordered, &added)] {
        assert_eq!(
            ThreeWay::<&[_]> {
                base: &base,
                proposed,
                current
            }
            .merge_ordered(),
            expected
        );
    }
}
