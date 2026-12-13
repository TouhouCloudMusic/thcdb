use std::sync::Arc;

use anyhow::Result;
use infra_testing::MockUser;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::test_support;
use crate::features::{artist, correction, event};
use crate::infra::integration_test::test_state;

fn check_snapshot<T: DeserializeOwned + Serialize>(
    mut snapshot: Value,
    field: &str,
) -> Result<()> {
    snapshot[field]["city"] = json!("  Kyoto  ");
    let decoded = T::deserialize(&snapshot)?;
    assert_eq!(serde_json::to_value(decoded)?[field], snapshot[field]);

    snapshot[field]["city"] = json!("\u{3000}");
    assert!(T::deserialize(&snapshot).is_err());
    Ok(())
}

#[tokio::test]
async fn artist_and_event_submissions_trim_location_fields_and_reject_blanks()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = artist::router()
        .merge(event::router())
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("location_author")
        .insert(conn)
        .await?
        .into();

    for (entity, field, mut data) in [
        (
            "artist",
            "start_location",
            json!({"name": "First artist", "artist_type": "Solo", "current_location": null}),
        ),
        (
            "artist",
            "current_location",
            json!({"name": "Second artist", "artist_type": "Solo"}),
        ),
        ("event", "location", json!({"name": "Event"})),
    ] {
        data[field] = json!({"country": ""});
        test_support::assert_bad_request(
            &app,
            &author,
            &format!("/{entity}"),
            json!({"description": "", "data": data}),
        )
        .await?;

        data[field] = json!({
            "country": null,
            "province": "  California  ",
            "city": "\u{0085}San Francisco\u{3000}",
        });
        let id =
            test_support::create(&app, &author, entity, data.clone()).await?;
        let editor =
            test_support::open_editor(&app, &author, entity, id, None).await?;
        let baseline = &editor["baseline_snapshot"];
        assert_eq!(
            baseline[field],
            json!({"province": "California", "city": "San Francisco"})
        );

        data[field] = json!({"province": " \t ", "city": "Kyoto"});
        test_support::assert_bad_request(
            &app,
            &author,
            &format!("/{entity}/{id}"),
            json!({"description": "", "data": data, "baseline_snapshot": baseline}),
        ).await?;

        data[field] = json!({});
        let correction_id = test_support::submit_edit(
            &app,
            &author,
            entity,
            id,
            None,
            data.clone(),
        )
        .await?;
        let submission =
            correction_core::latest_submission(conn, correction_id).await?;
        assert_eq!(submission.proposed_snapshot[field], Value::Null);
        if entity == "artist" {
            check_snapshot::<artist_repo::correction::Snapshot>(
                submission.baseline_snapshot,
                field,
            )?;
        } else {
            check_snapshot::<event_repo::correction::Snapshot>(
                submission.baseline_snapshot,
                field,
            )?;
        }

        data["name"] = json!("Revised name");
        data[field] = json!({"city": "\u{3000}"});
        test_support::assert_bad_request(
            &app,
            &author,
            &format!("/{entity}/{id}/correction/{correction_id}"),
            json!({
                "description": "", "data": data,
                "baseline_snapshot": baseline, "submission_id": submission.id,
            }),
        )
        .await?;
    }
    Ok(())
}
