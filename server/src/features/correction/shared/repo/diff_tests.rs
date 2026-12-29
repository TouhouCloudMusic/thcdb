use serde_json::json;

use super::diff_snapshots;

#[test]
fn endpoint_edits_report_whole_ranges_but_single_dates_diff_by_field()
-> anyhow::Result<()> {
    for path in ["dates", "recording_period"] {
        let before = json!({
            (path): {
                "start": {"value": "2026-01-01", "precision": "Month"},
                "end": {"value": "2026-02-01", "precision": "Day"}
            },
            "release_date": {"value": "2026-03-01", "precision": "Month"}
        });
        let mut after = before.clone();
        after[path]["end"]["value"] = json!("2026-02-15");
        after["release_date"]["precision"] = json!("Day");

        assert_eq!(
            serde_json::to_value(diff_snapshots(&before, &after))?,
            json!([
                {"path": path, "before": before[path], "after": after[path]},
                {"path": "release_date.precision", "before": "Month", "after": "Day"}
            ]),
        );
    }
    Ok(())
}

#[test]
fn serialized_changes_distinguish_missing_fields_from_null_and_the_string_null()
-> anyhow::Result<()> {
    let before = json!({"changed": null, "removed": null});
    let after = json!({"added": null, "changed": "null"});

    assert_eq!(
        serde_json::to_value(diff_snapshots(&before, &after))?,
        json!([
            {"path": "added", "after": null},
            {"path": "changed", "before": null, "after": "null"},
            {"path": "removed", "before": null},
        ]),
    );
    Ok(())
}
