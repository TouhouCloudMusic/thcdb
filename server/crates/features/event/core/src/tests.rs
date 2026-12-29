use anyhow::Result;
use catalog_model::merge::ConflictGroup;
use domain::date::{DatePrecision, DateWithPrecision};
use serde_ext::EmptyAsNull;
use serde_json::{from_value, json, to_value};

use super::{EventDates, EventEditField, Snapshot};

#[test]
fn event_dates_require_a_start_and_a_strictly_later_end_if_present()
-> Result<()> {
    let start = json!({"value": "2026-01-02", "precision": "Day"});
    let earlier = json!({"value": "2026-01-01", "precision": "Day"});
    for invalid in [
        json!({"end": start}),
        json!({"start": start, "end": start}),
        json!({"start": start, "end": earlier}),
    ] {
        assert!(from_value::<EventDates>(invalid).is_err());
    }
    let dates: EventDates = from_value(json!({"start": start}))?;
    assert_eq!(to_value(dates)?, json!({"start": start, "end": null}));
    let interval = json!({"start": earlier, "end": start});
    let dates: EventDates = from_value(interval.clone())?;
    assert_eq!(to_value(dates)?, interval);
    Ok(())
}

#[test]
fn concurrent_start_and_end_edits_keep_the_current_interval() -> Result<()> {
    let date = |value: &str| -> Result<_> {
        Ok(DateWithPrecision {
            value: value.parse()?,
            precision: DatePrecision::Day,
        })
    };
    let start = date("2026-01-01")?;
    let end = date("2026-01-05")?;
    let current = EventDates::try_new(start, Some(date("2026-01-03")?))?;
    let event = |dates, alias: &str| Snapshot {
        name: "Festival".to_owned(),
        description: String::new(),
        short_description: String::new(),
        dates: Some(dates),
        location: EmptyAsNull::default(),
        alternative_names: vec![alias.to_owned()],
        links: vec![],
    };

    let merged = event(EventDates::try_new(start, Some(end))?, "Old").merge(
        event(
            EventDates::try_new(date("2026-01-04")?, Some(end))?,
            "Proposed",
        ),
        event(current, "Current"),
    );

    assert_eq!(
        merged.conflicts,
        [
            ConflictGroup::from([EventEditField::Dates]),
            ConflictGroup::from([EventEditField::AlternativeNames]),
        ]
    );
    assert_eq!(merged.applied.dates(), Some(current));
    Ok(())
}
