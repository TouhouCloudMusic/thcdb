use three_way::ThreeWay;

use super::{ConflictGroup, Merge};

#[test]
fn merges_a_location_removal_between_conflicts_and_reports_them_in_order() {
    struct Event {
        name: &'static str,
        location: Option<&'static str>,
        dates: (u8, u8),
    }

    let base = Event {
        name: "Original",
        location: Some("Hall"),
        dates: (1, 5),
    };
    let proposed = Event {
        name: "Proposed",
        location: None,
        dates: (4, 5),
    };
    let current = Event {
        name: "Published",
        dates: (1, 3),
        ..base
    };

    let merged = Merge::run(|ctx| {
        let events = ThreeWay::new(&base, &proposed, &current);
        let apply_name =
            ctx.should_use_proposed_value(["name"], events.map(|e| e.name));
        let location =
            ctx.group(["location"], events.map(|e| e.location).merge_value());
        assert_eq!(events.current.location, Some("Hall"));
        let dates =
            ctx.resolve(events.map(|e| e.dates).merge_value().ok_or_else(
                || ConflictGroup::from(["start_date", "end_date"]),
            ));

        let mut applied = current;
        if apply_name {
            applied.name = proposed.name;
        }
        if let Some(location) = location {
            applied.location = location;
        }
        if let Some(dates) = dates {
            applied.dates = dates;
        }
        applied
    });

    assert_eq!(merged.applied.name, "Published");
    assert_eq!(merged.applied.location, None);
    assert_eq!(merged.applied.dates, (1, 3));
    assert_eq!(
        merged.conflicts,
        [
            ConflictGroup::from(["name"]),
            ConflictGroup::from(["start_date", "end_date"]),
        ]
    );
}
