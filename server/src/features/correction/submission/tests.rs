use anyhow::Result;
use correction_core::catalog::Snapshot;
use entity::enums::EntityType;
use serde_json::{Value, from_value as decode, json, to_value as encode};

use super::SubmissionError;
use super::proposal::validate_baseline;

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
        encode(event_repo::correction::Snapshot::from(input))?
    };
    assert_eq!(basis["alternative_names"], json!(["Beta", "Alpha", "Beta"]));
    basis["alternative_names"][0] = json!("  ");
    validate_baseline::<event_repo::correction::Snapshot>(&basis)?;
    assert_eq!(edit_data(EntityType::Event, 1, basis.clone())?, basis);
    Ok(())
}

#[test]
fn only_new_label_input_normalizes_links() -> Result<()> {
    let mut basis = {
        let input: label_repo::mutation::NewLabel = decode(json!({
            "name": "Label", "links": ["HTTPS://EXAMPLE.COM:443"]
        }))?;
        encode(label_repo::correction::Snapshot::from(input))?
    };
    assert_eq!(basis["links"], json!(["https://example.com/"]));
    basis["links"][0] = json!("HTTPS://EXAMPLE.COM:443");
    validate_baseline::<label_repo::correction::Snapshot>(&basis)?;
    assert_eq!(edit_data(EntityType::Label, 1, basis.clone())?, basis);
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
    let input = decode::<song_repo::mutation::NewSong>(edit_data(
        EntityType::Song,
        1,
        snapshot.clone(),
    )?)?;
    input.validate(Some(1))?;
    assert_eq!(
        encode(song_repo::correction::Snapshot::new(1, input))?,
        snapshot
    );
    Ok(())
}

#[test]
fn song_baseline_relations_must_include_the_target_exactly_once() -> Result<()>
{
    let mut basis = json!({
        "title": "Song", "artists": [], "credits": [], "languages": [],
        "localized_titles": [], "links": [],
        "relations": [
            {"source_id": 2, "derived_id": 1, "relation_type": "Cover", "description": ""},
            {"source_id": 1, "derived_id": 3, "relation_type": "Remix", "description": ""}
        ]
    });
    let snapshot = decode::<song_repo::correction::Snapshot>(basis.clone())?;
    assert!(snapshot.relations_match_song(1));

    for (source, derived) in [(2, 3), (1, 1)] {
        basis["relations"][1]["source_id"] = json!(source);
        basis["relations"][1]["derived_id"] = json!(derived);
        let snapshot =
            decode::<song_repo::correction::Snapshot>(basis.clone())?;
        assert!(!snapshot.relations_match_song(1));
    }
    Ok(())
}

#[test]
fn resubmitting_a_release_keeps_catalog_numbers_events_and_track_credits()
-> Result<()> {
    let snapshot = {
        let input: release_repo::mutation::NewRelease = decode(json!({
            "title": "Release", "release_type": "Album", "artists": [{"artist_id": 4}],
            "catalog_nums": [{"catalog_number": "A01", "label_id": 5}],
            "events": [6, 3], "localized_titles": [{"language_id": 7, "title": "Title"}],
            "links": ["https://EXAMPLE.COM:8443", "https://a.example.com/", "https://example.com:8443/"],
            "discs": [{"id": 4}], "tracks": [
                {"id": 12, "song_id": 8, "disc_index": 0, "artists": [
                    {"artist_id": 7, "credit_name": "Guest", "join_phrase": " & "},
                    {"artist_id": 4}
                ]},
                {"id": 10, "song_id": 9, "disc_index": 0, "artists": []},
                {"id": 11, "song_id": 10, "disc_index": 0, "artists": []}
            ],
            "credits": [{"artist_id": 4, "role_id": 9, "on": [2, 0, 2]}]
        }))?;
        release_repo::correction::Snapshot::from(input)
    };
    let mut basis = encode(&snapshot)?;
    assert_eq!(
        basis["links"],
        json!(["https://example.com:8443/", "https://a.example.com/"])
    );
    assert_eq!(
        basis["tracks"][0]["artists"],
        json!([
            {"artist_id": 7, "credit_name": "Guest", "join_phrase": " & "},
            {"artist_id": 4, "credit_name": null, "join_phrase": null}
        ])
    );
    validate_baseline::<release_repo::correction::Snapshot>(&basis)?;
    assert_eq!(basis["credits"][0]["on"], json!([0, 2]));
    assert_eq!(basis["release_events"], json!([6, 3]));
    let data: release_repo::mutation::NewRelease =
        decode(edit_data(EntityType::Release, 1, basis.clone())?)?;
    assert_eq!(release_repo::correction::Snapshot::from(data), snapshot);

    basis["tracks"][0]["artists"][1] = json!({"artist_id": 4});
    assert!(matches!(
        validate_baseline::<release_repo::correction::Snapshot>(&basis),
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
    validate_baseline::<tag_repo::correction::Snapshot>(&basis)?;
    basis["relations"][1]["related_tag_id"] = json!(2);
    assert!(matches!(
        validate_baseline::<tag_repo::correction::Snapshot>(&basis),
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
    let data: tag_repo::mutation::NewTag =
        decode(edit_data(EntityType::Tag, 1, snapshot.clone())?)?;
    assert_eq!(
        encode(tag_repo::correction::Snapshot::from(data))?,
        snapshot
    );
    Ok(())
}
