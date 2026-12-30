use std::collections::HashSet;

use entity::enums::EntityType;
use infra_error::ContextError;
use serde_json::json;

use super::{MembershipArtists, Snapshot};
use crate::catalog::merge::CorrectionMerge;

#[test]
fn approval_lock_ids_exclude_members_even_when_they_are_also_aliases()
-> Result<(), ContextError> {
    let snapshot = Snapshot::decode(
        EntityType::Artist,
        json!({
            "name": "Group", "artist_type": "Multiple", "text_alias": [],
            "aliases": [2, 3], "links": [],
            "localized_names": [{"language_id": 5, "name": "Band"}],
            "memberships": [
                {"member_id": 3, "group_id": 1, "roles": [6], "tenures": []},
                {"member_id": 4, "group_id": 1, "roles": [7], "tenures": []}
            ]
        }),
    )?;

    let all = snapshot.reference_ids(1)?;
    assert_eq!(all.artists, HashSet::from([2, 3, 4]));
    let locked =
        snapshot.collect_reference_ids(1, MembershipArtists::CheckedByApply)?;
    assert_eq!(locked.artists, HashSet::from([2]));
    assert_eq!(locked.roles, HashSet::from([6, 7]));
    assert_eq!(locked.languages, HashSet::from([5]));
    Ok(())
}

#[test]
fn rebase_references_include_the_applied_alias_and_conflicting_current_member()
-> Result<(), ContextError> {
    let artist = |value| Snapshot::decode(EntityType::Artist, value);
    let base = json!({
        "name": "Artist", "artist_type": "Multiple", "text_alias": [],
        "aliases": [], "links": [], "localized_names": [], "memberships": []
    });
    let mut proposed = base.clone();
    proposed["artist_type"] = json!("Solo");
    proposed["aliases"] = json!([2]);
    let mut current = base.clone();
    current["memberships"] = json!([
        {"member_id": 3, "group_id": 1, "roles": [], "tenures": []}
    ]);

    let rebased =
        artist(base)?.merge(1, artist(proposed)?, artist(current)?)?;
    let CorrectionMerge::Artist { conflicts, .. } = rebased.merge else {
        panic!("the correction targets an artist");
    };
    assert_eq!(conflicts.len(), 1);
    assert!(
        conflicts[0]
            .fields
            .contains(&artist_core::ArtistEditField::Memberships)
    );
    assert_eq!(rebased.references.artists, HashSet::from([2, 3]));
    Ok(())
}

#[test]
fn song_references_include_both_relation_directions_credits_and_translations()
-> Result<(), ContextError> {
    let snapshot = Snapshot::decode(
        EntityType::Song,
        json!({
            "title": "Song", "artists": [{"artist_id": 4}],
            "credits": [{"artist_id": 5, "role_id": 6}, {"artist_id": 7}],
            "languages": [8], "localized_titles": [{"language_id": 9, "title": "Title"}],
            "search_terms": [], "links": [],
            "relations": [
                {"source_id": 2, "derived_id": 1, "relation_type": "Cover", "description": ""},
                {"source_id": 1, "derived_id": 3, "relation_type": "Remix", "description": ""}
            ]
        }),
    )?;

    let ids = snapshot.reference_ids(1)?;
    assert_eq!(ids.songs, HashSet::from([2, 3]));
    assert_eq!(ids.artists, HashSet::from([4, 5, 7]));
    assert_eq!(ids.roles, HashSet::from([6]));
    assert_eq!(ids.languages, HashSet::from([8, 9]));
    Ok(())
}
