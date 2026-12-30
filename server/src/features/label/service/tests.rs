use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use entity::label_link;
use infra_testing::MockUser;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use serde_json::json;
use tower::ServiceExt;

use crate::adapter::inbound::rest::CurrentUser;
use crate::adapter::inbound::rest::middleware::append_global_middlewares;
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
            "search_terms": ["Old", "Alpha"],
            "localized_names": [
                {"language_id": 1, "name": "Old"},
                {"language_id": 1, "name": "Keep"}
            ],
            "links": ["https://example.com/a", "https://example.com/b"],
        }),
    )
    .await?;
    let editor =
        test_support::open_editor(&app, &author, "label", id, None).await?;
    assert!(editor.get("initial").is_none());
    assert_eq!(
        editor["baseline_snapshot"]["founders"],
        json!([first, last])
    );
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
    assert_eq!(detail.search_terms, ["Old", "Alpha"]);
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

#[tokio::test]
async fn a_deleted_founder_blocks_approval_and_is_identified_in_the_pending_review()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = label::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("founder_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "founder_approver").await?;
    let founder = MockArtist::named("Founder").insert(conn).await?.id;
    let id =
        test_support::create(&app, &author, "label", json!({"name": "Label"}))
            .await?;
    let correction = test_support::submit_edit(
        &app,
        &author,
        "label",
        id,
        None,
        json!({"name": "Proposed", "founders": [founder]}),
    )
    .await?;
    let submission =
        test_support::latest_submission_ref(conn, correction).await?;
    entity::artist::Entity::delete_by_id(founder)
        .exec(conn)
        .await?;

    let request = Request::post(format!(
        "/correction/{correction}?decision=Approve&submission_id={}",
        submission.submission_id,
    ))
    .extension(CurrentUser(approver))
    .body(Body::empty())?;
    assert_eq!(
        app.clone().oneshot(request).await?.status(),
        StatusCode::CONFLICT
    );

    let app = append_global_middlewares(app, &state);
    let detail = test_support::request(
        &app,
        Request::get(format!("/correction/{correction}"))
            .extension(ConnectInfo("127.0.0.1:49321".parse::<SocketAddr>()?))
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(detail["status"], "Pending");
    assert_eq!(detail["entity_name"], "Label");
    assert_eq!(
        detail["review"],
        json!({
            "upstream_changes": [],
            "issues": [{
                "kind": "InvalidReference",
                "reference": {"entity_type": "Artist", "id": founder}
            }]
        })
    );
    Ok(())
}
