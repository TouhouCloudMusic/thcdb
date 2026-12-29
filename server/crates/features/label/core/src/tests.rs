use anyhow::Result;
use serde_json::{from_value, json, to_value};

use super::{NewLabel, Snapshot};

#[test]
fn an_empty_range_clears_the_dissolution_date_without_a_founding_date()
-> Result<()> {
    let end = json!({"value": "2026-01-01", "precision": "Year"});
    let label = |dates| -> Result<Snapshot> {
        let input =
            from_value::<NewLabel>(json!({"name": "Label", "dates": dates}))?;
        Ok(Snapshot::try_from(input)?)
    };
    let original = label(json!({"end": end}))?;
    assert_eq!(
        to_value(original.dates())?,
        json!({"start": null, "end": end})
    );

    let cleared = label(json!({"start": null, "end": null}))?;
    let merged = original.merge(cleared, label(json!({"end": end}))?);
    assert!(merged.conflicts.is_empty());
    let fields = to_value(merged.applied.into_merged(|_| false))?;
    assert_eq!(fields.get("dates"), Some(&serde_json::Value::Null));
    Ok(())
}
