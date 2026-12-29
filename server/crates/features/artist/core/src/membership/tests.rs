use std::collections::HashSet;

use anyhow::Context;
use catalog_model::input::Edit;
use serde_json::{Value, from_value, json, to_value};

use crate::Snapshot;

fn group(memberships: &[Value]) -> anyhow::Result<Snapshot> {
    let input: crate::ArtistForm = from_value(json!({
        "name": "Group", "artist_type": "Multiple", "memberships": memberships
    }))?;
    let draft: crate::ArtistDraft = Edit { id: 1, input }.try_into()?;
    Ok(draft.into())
}

#[test]
fn reordering_members_changes_only_the_group_order() -> anyhow::Result<()> {
    let member = |id| json!({"artist_id": id, "roles": [], "tenure": []});
    let before = group(&[member(2), member(3)])?;
    let after = group(&[member(3), member(2)])?;

    let changes = before.diff_membership_changes(1, &after)?;
    assert!(changes.affected_artists().next().is_none());
    let list = changes.list.context("group order change")?;
    assert_eq!(list.target_order, [3, 2]);
    Ok(())
}

#[test]
fn changing_a_tenure_affects_both_artists_without_reordering()
-> anyhow::Result<()> {
    let before = group(&[json!({"artist_id": 2, "roles": [], "tenure": []})])?;
    let after = group(&[
        json!({"artist_id": 2, "roles": [], "tenure": [{"join_year": 2018}]}),
    ])?;

    let changes = before.diff_membership_changes(1, &after)?;
    assert!(changes.list.is_none());
    assert_eq!(changes.removed, []);
    assert_eq!(
        changes.affected_artists().collect::<HashSet<_>>(),
        HashSet::from([1, 2])
    );
    let update = changes
        .updated
        .get(&before.memberships()[0].key)
        .context("tenure change")?;
    assert_eq!(update.before, &before.memberships()[0]);
    assert_eq!(update.after, &after.memberships()[0]);
    Ok(())
}

#[test]
fn changing_the_artist_type_cannot_keep_the_old_membership_direction()
-> anyhow::Result<()> {
    let before = group(&[json!({"artist_id": 2, "roles": [], "tenure": []})])?;
    let mut proposed = to_value(&before)?;
    proposed["artist_type"] = json!("Solo");
    let after = from_value(proposed)?;

    assert!(before.diff_membership_changes(1, &after).is_err());
    Ok(())
}
