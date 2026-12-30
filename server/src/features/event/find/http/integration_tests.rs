use anyhow::Context;
use axum::extract::{Query, State};
use chrono::NaiveDate;
use entity::enums::{CorrectionStatus, CorrectionType, EntityType};
use entity::{correction, event};
use infra_db::{SeaOrmRepository, search_key};
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;

use super::{EventFilter, explore_event};
use crate::infra::integration_test::fixture::MockUser;
use crate::infra::integration_test::test_connection;

#[tokio::test]
async fn exploring_events_includes_both_start_date_bounds_in_the_page_and_count()
-> anyhow::Result<()> {
    let conn = test_connection().await?;
    let author = MockUser::with_label("event-find-correction-author")
        .insert(&conn)
        .await?;
    let first = NaiveDate::from_ymd_opt(2125, 1, 1).context("first date")?;
    let last = NaiveDate::from_ymd_opt(2125, 1, 31).context("last date")?;
    let dates = [
        first.pred_opt(),
        Some(first),
        Some(last),
        last.succ_opt(),
        None,
    ];
    let name = "Event list fixture";
    let key = search_key(name)?;
    let ids =
        event::Entity::insert_many(dates.map(|date| event::ActiveModel {
            name: Set(name.into()),
            search_key: Set(key.clone()),
            short_description: Set(String::new()),
            description: Set(String::new()),
            start_date: Set(date),
            ..Default::default()
        }))
        .exec_with_returning_keys(&conn)
        .await?;
    let corrections = correction::Entity::insert_many(ids.iter().map(|&id| {
        correction::ActiveModel {
            status: Set(CorrectionStatus::Pending),
            r#type: Set(CorrectionType::Update),
            entity_type: Set(EntityType::Event),
            entity_id: Set(id),
            author_id: Set(author.id),
            ..Default::default()
        }
    }))
    .exec_with_returning_keys(&conn)
    .await?;

    let result = explore_event(
        State(SeaOrmRepository::new(conn.clone())),
        Query(EventFilter {
            start_date_from: Some(first),
            start_date_to: Some(last),
            ..Default::default()
        }),
        Query(serde_json::from_value(json!({ "limit": 2 }))?),
    )
    .await;

    correction::Entity::delete_many()
        .filter(correction::Column::Id.is_in(corrections))
        .exec(&conn)
        .await?;
    event::Entity::delete_many()
        .filter(event::Column::Id.is_in(ids))
        .exec(&conn)
        .await?;

    let response = serde_json::to_value(result?)?;
    let page = &response["data"];
    assert_eq!(page["total_items"], 2);
    assert_eq!(page["items"][0]["start_date"]["value"], json!(first));
    assert_eq!(page["items"][1]["start_date"]["value"], json!(last));
    Ok(())
}
