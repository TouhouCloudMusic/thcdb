use anyhow::Result;
use catalog_model::input::Edit;
use serde_json::{from_value, json, to_value};

use super::{SubmissionError, artist_baseline, song_baseline};

#[test]
fn artist_baseline_rejects_duplicate_membership_keys_even_when_roles_differ()
-> Result<()> {
    let input: artist_core::ArtistForm = from_value(json!({
        "name": "Group", "artist_type": "Multiple",
        "memberships": [
            {"artist_id": 2, "roles": [], "tenure": []},
            {"artist_id": 3, "roles": [4], "tenure": []}
        ]
    }))?;
    let draft: artist_core::ArtistDraft = Edit { id: 1, input }.try_into()?;
    let mut basis = to_value(artist_core::Snapshot::from(draft))?;
    artist_baseline(&basis, 1)?;

    basis["memberships"][1]["member_id"] = json!(2);
    assert!(matches!(
        artist_baseline(&basis, 1),
        Err(SubmissionError::Validation(_))
    ));
    Ok(())
}

#[test]
fn song_baseline_relations_must_include_the_target_exactly_once() -> Result<()>
{
    let mut basis = json!({
        "title": "Song", "artists": [], "credits": [], "languages": [],
        "localized_titles": [], "search_terms": [], "links": [],
        "relations": [
            {"source_id": 2, "derived_id": 1, "relation_type": "Cover", "description": ""},
            {"source_id": 1, "derived_id": 3, "relation_type": "Remix", "description": ""}
        ]
    });
    song_baseline(&basis, 1)?;

    for (source, derived) in [(2, 3), (1, 1)] {
        basis["relations"][1]["source_id"] = json!(source);
        basis["relations"][1]["derived_id"] = json!(derived);
        assert!(matches!(
            song_baseline(&basis, 1),
            Err(SubmissionError::Validation(_))
        ));
    }
    Ok(())
}
