use entity::enums::EntityType;
use infra_error::ContextError;
use serde_json::{Value, json};

use super::Snapshot;

#[test]
fn a_catalog_number_conflict_preserves_other_merged_release_fields()
-> Result<(), ContextError> {
    let release = |value| Snapshot::decode(EntityType::Release, value);
    let base = json!({
        "title": "Release", "release_type": "Album", "release_date": null,
        "recording_period": {
            "start": {"value": "2020-01-01", "precision": "Year"}, "end": null
        },
        "catalog_numbers": [], "release_events": [], "artists": [],
        "credits": [], "discs": [{"id": 1, "name": null}], "tracks": [],
        "localized_titles": [], "search_terms": ["Alias"], "links": []
    });
    let mut proposed = base.clone();
    proposed["catalog_numbers"] = json!([{"catalog_number": "A"}]);
    proposed["release_events"] = json!([4]);
    proposed["recording_period"] = Value::Null;
    proposed["search_terms"] = json!(["Proposed", "Alias"]);
    let mut current = base.clone();
    current["catalog_numbers"] = json!([{"catalog_number": "B"}]);
    current["search_terms"] = json!(["Alias", "Published"]);

    let rebased =
        release(base)?.merge(1, release(proposed)?, release(current)?)?;
    let result = json!(rebased.merge);
    assert_eq!(
        result["conflicts"],
        json!([{"fields": ["catalog_numbers"]}])
    );
    let merged = &result["merged"];
    assert!(merged.get("catalog_numbers").is_none());
    assert_eq!(merged.get("recording_period"), Some(&Value::Null));
    assert_eq!(merged["release_events"], json!([4]));
    assert_eq!(
        merged["search_terms"],
        json!(["Proposed", "Alias", "Published"])
    );
    Ok(())
}
