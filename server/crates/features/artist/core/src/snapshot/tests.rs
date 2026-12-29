use catalog_model::input::Edit;
use serde_json::json;

use super::{ArtistEditField, Snapshot};

fn snapshot(
    artist_type: &str,
    memberships: &serde_json::Value,
) -> anyhow::Result<Snapshot> {
    let input: crate::ArtistForm = serde_json::from_value(json!({
        "name": "Artist", "artist_type": artist_type, "memberships": memberships
    }))?;
    let draft: crate::ArtistDraft = Edit { id: 1, input }.try_into()?;
    Ok(draft.into())
}

#[test]
fn membership_changes_rejects_duplicate_keys_even_when_unchanged()
-> anyhow::Result<()> {
    let mut base = snapshot(
        "Multiple",
        &json!([
            {"artist_id": 2, "roles": [3], "tenure": []},
            {"artist_id": 4, "roles": [5], "tenure": []}
        ]),
    )?;
    base.memberships[1].key = base.memberships[0].key;

    assert!(base.diff_membership_changes(1, &base).is_err());
    Ok(())
}

#[test]
fn changing_a_group_to_a_solo_artist_conflicts_with_adding_a_member()
-> anyhow::Result<()> {
    let base = snapshot("Multiple", &json!([]))?;
    let proposed = snapshot("Solo", &json!([]))?;
    let members = json!([{"artist_id": 2, "roles": [], "tenure": []}]);
    let current = snapshot("Multiple", &members)?;

    let merge = base.merge(proposed, current);
    assert_eq!(merge.conflicts.len(), 1);
    assert_eq!(
        merge.conflicts[0].fields,
        [ArtistEditField::ArtistType, ArtistEditField::Memberships]
    );
    assert_eq!(merge.applied, snapshot("Multiple", &members)?);
    Ok(())
}

#[test]
fn merged_fields_omit_disputed_locations_and_serialize_empty_ones_as_null()
-> anyhow::Result<()> {
    let mut baseline = json!(snapshot("Solo", &json!([]))?);
    baseline["start_location"] = json!({"country": "JP"});
    baseline["current_location"] = json!({});

    let artist: Snapshot = serde_json::from_value(baseline)?;
    let fields = artist
        .into_edit_data(1)?
        .into_merged(|field| *field == ArtistEditField::StartLocation);
    let fields = serde_json::to_value(fields)?;
    assert_eq!(fields.get("start_location"), None);
    assert_eq!(
        fields.get("current_location"),
        Some(&serde_json::Value::Null)
    );
    Ok(())
}

#[test]
fn adding_birth_and_death_dates_separately_conflicts_on_dates()
-> anyhow::Result<()> {
    let solo = |dates| -> anyhow::Result<Snapshot> {
        let input: crate::ArtistForm = serde_json::from_value(json!({
            "name": "Artist", "artist_type": "Solo", "dates": dates,
        }))?;
        let draft: crate::ArtistDraft = Edit { id: 1, input }.try_into()?;
        Ok(draft.into())
    };
    let base = solo(json!({}))?;
    assert_eq!(json!(&base).get("dates"), Some(&serde_json::Value::Null));
    let proposed = solo(json!({
        "start": {"value": "1930-01-01", "precision": "Year"}
    }))?;
    let death = json!({"value": "2010-06-03", "precision": "Day"});
    let current = solo(json!({"end": death}))?;

    let merged = base.merge(proposed, current);
    assert_eq!(merged.conflicts.len(), 1);
    assert_eq!(merged.conflicts[0].fields, [ArtistEditField::Dates]);
    let applied = merged.applied.into_edit_data(1)?;
    assert_eq!(
        json!(applied)["dates"],
        json!({"start": null, "end": death})
    );
    Ok(())
}
