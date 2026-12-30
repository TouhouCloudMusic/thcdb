use anyhow::Result;
use catalog_model::input::Edit;
use correction_core::catalog::Snapshot;
use entity::enums::EntityType;
use serde_json::{Value, from_value as decode, json, to_value as encode};

use super::SubmissionError;
use super::proposal::validate_baseline_round_trip;
use crate::features::release::ReleaseInput;
use crate::features::tag::TagInput;

fn edit_data(
    entity_type: EntityType,
    id: i32,
    snapshot: Value,
) -> Result<Value> {
    let snapshot = Snapshot::decode(entity_type, snapshot)?;
    Ok(encode(snapshot.into_edit_data(id)?)?)
}

#[test]
fn event_baselines_preserve_alternative_name_order_and_blank_values()
-> Result<()> {
    let mut basis = {
        let input: event_repo::mutation::NewEvent = decode(json!({
            "name": "Event", "alternative_names": ["Beta", "Alpha", "Beta"]
        }))?;
        encode(event_core::Snapshot::from(input))?
    };
    assert_eq!(basis["alternative_names"], json!(["Beta", "Alpha", "Beta"]));
    basis["alternative_names"][0] = json!("  ");
    validate_baseline_round_trip::<event_core::Snapshot>(&basis)?;
    assert_eq!(edit_data(EntityType::Event, 1, basis.clone())?, basis);
    Ok(())
}

#[test]
fn search_terms_are_normalized_on_input_but_must_round_trip_in_baselines()
-> Result<()> {
    let input: label_repo::mutation::NewLabel = decode(json!({
        "name": "Label", "search_terms": [" Beta ", "Alpha", "Beta", "beta"]
    }))?;
    let mut basis = encode(label_core::Snapshot::try_from(input)?)?;
    assert_eq!(basis["search_terms"], json!(["Beta", "Alpha", "beta"]));
    validate_baseline_round_trip::<label_core::Snapshot>(&basis)?;

    for terms in [json!([" Beta "]), json!(["Beta", "Beta"])] {
        basis["search_terms"] = terms;
        assert!(matches!(
            validate_baseline_round_trip::<label_core::Snapshot>(&basis),
            Err(SubmissionError::Validation(_))
        ));
    }
    Ok(())
}

#[test]
fn blank_or_nul_containing_search_terms_invalidate_the_input() {
    for term in ["  ", "A\0B"] {
        let input = decode::<label_repo::mutation::NewLabel>(json!({
            "name": "Label", "search_terms": ["Beta", term]
        }));
        assert!(matches!(input, Err(error) if error.is_data()));
    }
}

#[test]
fn only_new_label_input_normalizes_links() -> Result<()> {
    let mut basis = {
        let input: label_repo::mutation::NewLabel = decode(json!({
            "name": "Label", "links": ["HTTPS://EXAMPLE.COM:443"]
        }))?;
        encode(label_core::Snapshot::try_from(input)?)?
    };
    assert_eq!(basis["links"], json!(["https://example.com/"]));
    basis["links"][0] = json!("HTTPS://EXAMPLE.COM:443");
    validate_baseline_round_trip::<label_core::Snapshot>(&basis)?;
    assert_eq!(edit_data(EntityType::Label, 1, basis.clone())?, basis);
    Ok(())
}

#[test]
fn label_baselines_require_null_for_an_empty_date_range() -> Result<()> {
    let canonical = json!({
        "name": "Label", "dates": null, "founders": [],
        "localized_names": [], "search_terms": [], "links": []
    });
    validate_baseline_round_trip::<label_core::Snapshot>(&canonical)?;

    let mut basis = canonical.clone();
    basis["dates"] = json!({"start": null, "end": null});
    assert!(matches!(
        validate_baseline_round_trip::<label_core::Snapshot>(&basis),
        Err(SubmissionError::Validation(_))
    ));
    assert_eq!(edit_data(EntityType::Label, 1, basis)?, canonical);
    Ok(())
}

#[test]
fn resubmitting_a_song_preserves_localized_titles_and_relation_directions()
-> Result<()> {
    let snapshot = json!({
        "title": "Song", "artists": [
            {"artist_id": 7, "credit_name": "Guest", "join_phrase": " & "},
            {"artist_id": 4, "credit_name": null, "join_phrase": null}
        ], "credits": [], "languages": [5],
        "localized_titles": [{"language_id": 5, "title": "歌"}],
        "search_terms": ["Song alias"],
        "links": [
            "https://example.com/?a=1&b=2#Part",
            "https://example.com/?b=2&a=1#Part",
            "https://example.com/?b=2&a=1#part"
        ],
        "relations": [
            {"source_id": 7, "derived_id": 1, "relation_type": "Cover", "description": "first source"},
            {"source_id": 3, "derived_id": 1, "relation_type": "Remix", "description": "incoming"},
            {"source_id": 1, "derived_id": 6, "relation_type": "Remix", "description": "first version"},
            {"source_id": 1, "derived_id": 2, "relation_type": "Cover", "description": "outgoing"}
        ]
    });
    let input = decode::<song_core::SongForm>(edit_data(
        EntityType::Song,
        1,
        snapshot.clone(),
    )?)?;
    let draft: song_core::SongDraft = Edit { id: 1, input }.try_into()?;
    assert_eq!(encode(song_core::Snapshot::from(draft))?, snapshot);
    Ok(())
}

#[test]
fn resubmitting_a_release_keeps_catalog_numbers_events_and_track_credits()
-> Result<()> {
    let mut basis = json!({
        "title": "Release", "release_type": "Album", "release_date": null,
        "recording_period": {
            "start": null, "end": {"value": "2026-01-01", "precision": "Year"}
        },
        "artists": [{"artist_id": 4, "credit_name": null, "join_phrase": null}],
        "catalog_numbers": [{"catalog_number": "A01", "label_id": 5}],
        "release_events": [6, 3], "localized_titles": [{"language_id": 7, "title": "Title"}],
        "search_terms": ["Release alias"],
        "links": ["https://example.com:8443/", "https://a.example.com/"],
        "discs": [{"id": 4, "name": null}],
        "tracks": [
            {"id": 12, "song_id": 8, "disc_index": 0, "track_number": null,
             "duration": null, "display_title": null, "artists": [
                {"artist_id": 7, "credit_name": "Guest", "join_phrase": " & "},
                {"artist_id": 4, "credit_name": null, "join_phrase": null}
            ]},
            {"id": 10, "song_id": 9, "disc_index": 0, "track_number": null,
             "duration": null, "display_title": null, "artists": []},
            {"id": 11, "song_id": 10, "disc_index": 0, "track_number": null,
             "duration": null, "display_title": null, "artists": []}
        ],
        "credits": [{"artist_id": 4, "role_id": 9, "on": [0, 2]}]
    });
    let snapshot =
        validate_baseline_round_trip::<release_core::Snapshot>(&basis)?;
    let mut data = edit_data(EntityType::Release, 1, basis.clone())?;
    assert_eq!(data, basis);
    data["links"] = json!([
        "https://EXAMPLE.COM:8443",
        "https://a.example.com/",
        "https://example.com:8443/"
    ]);
    data["credits"][0]["on"] = json!([2, 0, 2]);
    let input = decode::<ReleaseInput>(data)?;
    let proposed = snapshot.from_draft(input.try_into()?)?;
    assert_eq!(encode(proposed)?, basis);

    basis["tracks"][0]["artists"][1] = json!({"artist_id": 4});
    assert!(matches!(
        validate_baseline_round_trip::<release_core::Snapshot>(&basis),
        Err(SubmissionError::Validation(_))
    ));
    Ok(())
}

#[test]
fn tag_baselines_reject_duplicate_targets_even_if_the_relation_types_differ()
-> Result<()> {
    let mut basis = json!({
        "name": "Tag", "type": "Genre", "short_description": "",
        "description": "", "alternative_names": [],
        "relations": [
            {"related_tag_id": 2, "type": "Inherit"},
            {"related_tag_id": 11, "type": "Derive"}
        ]
    });
    validate_baseline_round_trip::<tag_core::Snapshot>(&basis)?;
    basis["relations"][1]["related_tag_id"] = json!(2);
    assert!(matches!(
        validate_baseline_round_trip::<tag_core::Snapshot>(&basis),
        Err(SubmissionError::Validation(_))
    ));
    Ok(())
}

#[test]
fn resubmitting_a_tag_keeps_alternative_names_and_relations() -> Result<()> {
    let snapshot = json!({
        "name": "Tag", "type": "Genre", "short_description": "", "description": "",
        "alternative_names": ["Beta", "Alpha", "Alpha"],
        "relations": [
            {"related_tag_id": 11, "type": "Inherit"},
            {"related_tag_id": 2, "type": "Derive"}
        ]
    });
    let initial = edit_data(EntityType::Tag, 1, snapshot.clone())?;
    assert_eq!(initial, snapshot);
    let input: tag_repo::mutation::NewTag =
        decode::<TagInput>(initial)?.try_into()?;
    let proposed: tag_core::Snapshot = Edit { id: 1, input }.try_into()?;
    assert_eq!(encode(proposed)?, snapshot);
    Ok(())
}
