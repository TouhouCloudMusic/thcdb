use std::sync::Arc;

use anyhow::{Context, Result};
use entity::label_link;
use infra_testing::MockUser;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::json;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{self, test_support};
use crate::features::label;
use crate::infra::integration_test::fixture::MockArtist;
use crate::infra::integration_test::test_state;

#[tokio::test]
async fn approving_a_reorder_moves_founders_and_preserves_link_ids()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = label::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("label_order_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "label_order_approver").await?;
    let first = MockArtist::named("First").insert(conn).await?.id;
    let last = MockArtist::named("Last").insert(conn).await?.id;
    let id = test_support::create(
        &app,
        &author,
        "label",
        json!({
            "name": "Test label",
            "founders": [first, last],
            "localized_names": [
                {"language_id": 1, "name": "Old"},
                {"language_id": 1, "name": "Keep"}
            ],
            "links": ["https://example.com/a", "https://example.com/b"],
        }),
    )
    .await?;
    let link_ids = || {
        label_link::Entity::find()
            .filter(label_link::Column::LabelId.eq(id))
            .order_by_asc(label_link::Column::Position)
            .select_only()
            .column(label_link::Column::Id)
            .into_tuple::<i32>()
    };
    let mut expected_ids = link_ids().all(conn).await?;
    expected_ids.reverse();

    let edit = test_support::submit_edit(&app, &author, "label", id, None, json!({
        "name": "Test label",
        "founders": [last, first],
        "localized_names": [
            {"language_id": 1, "name": "Keep"},
            {"language_id": 2, "name": "New"}
        ],
        "links": ["HTTPS://EXAMPLE.COM:443/b", "https://example.com/a", "https://example.com/b"],
    })).await?;
    test_support::approve_latest(&state, edit, approver).await?;

    let detail = label_repo::find_by_id(conn, id)
        .await?
        .context("label after approval")?;
    let labels = label_repo::load_list(
        label_repo::list_select(Some(&[id]), None, None, None),
        conn,
    )
    .await?;
    let listed = labels.first().context("label in the list")?;
    for founders in [&detail.founders, &listed.founders] {
        assert_eq!(
            founders.iter().map(|artist| artist.id).collect::<Vec<_>>(),
            [last, first]
        );
    }
    assert_eq!(
        serde_json::to_value(detail.links)?,
        json!(["https://example.com/b", "https://example.com/a"])
    );
    assert_eq!(link_ids().all(conn).await?, expected_ids);
    let mut names: Vec<_> = detail
        .localized_names
        .iter()
        .map(|row| (row.language.id, row.name.as_str()))
        .collect();
    names.sort_unstable();
    assert_eq!(names, [(1, "Keep"), (2, "New")]);
    Ok(())
}
