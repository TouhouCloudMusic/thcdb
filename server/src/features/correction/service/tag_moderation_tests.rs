use std::sync::Arc;

use anyhow::{Context, Result};
use entity::sea_orm_active_enums::TagRelationType;
use infra_testing::MockUser;
use sea_orm::{ConnectionTrait, Statement};
use serde_json::json;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{self, test_support};
use crate::features::tag;
use crate::infra::integration_test::test_state;

#[tokio::test]
async fn approving_a_tag_edit_preserves_retained_alias_ids_in_the_submitted_order()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = tag::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("tag_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "tag_approver").await?;
    let mut data = json!({
        "name": "Tag", "type": "Genre",
        "alternative_names": ["Beta", "Alpha", "Beta", "Removed"]
    });
    let id = test_support::create(&app, &author, "tag", data.clone()).await?;
    let before = tag_repo::find_by_id(conn, id)
        .await?
        .context("the created tag should exist")?
        .alt_names;
    data["alternative_names"] = json!(["Beta", "Beta", "New", "Alpha"]);
    let correction_id =
        test_support::submit_edit(&app, &author, "tag", id, None, data).await?;
    let latest =
        correction_core::latest_submission(conn, correction_id).await?;
    assert_eq!(
        latest.baseline_snapshot["alternative_names"],
        json!(["Beta", "Alpha", "Beta", "Removed"])
    );
    test_support::approve_latest(&state, correction_id, approver).await?;

    let after = tag_repo::find_by_id(conn, id)
        .await?
        .context("the approved tag should exist")?
        .alt_names;
    assert_eq!(
        after
            .iter()
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>(),
        ["Beta", "Beta", "New", "Alpha"]
    );
    assert_eq!(after[0].id, before[0].id);
    assert_eq!(after[1].id, before[2].id);
    assert_eq!(after[3].id, before[1].id);
    let snapshot = tag_repo::correction::load(conn, id).await?;
    assert_eq!(serde_json::to_value(snapshot)?, latest.proposed_snapshot);
    Ok(())
}

#[tokio::test]
async fn reordering_parent_tags_preserves_their_order_in_the_editor_and_details()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = tag::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let db = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("tag_order_author")
        .insert(db)
        .await?
        .into();
    let approver = test_support::moderator(db, "tag_order_moderator").await?;
    let first = test_support::create(
        &app,
        &author,
        "tag",
        json!({"name": "First", "type": "Genre"}),
    )
    .await?;
    let second = test_support::create(
        &app,
        &author,
        "tag",
        json!({"name": "Second", "type": "Genre"}),
    )
    .await?;
    let mut data = json!({
        "name": "Child", "type": "Genre",
        "relations": [
            {"related_tag_id": first, "type": "Inherit"},
            {"related_tag_id": second, "type": "Inherit"}
        ]
    });
    let id = test_support::create(&app, &author, "tag", data.clone()).await?;
    data["relations"]
        .as_array_mut()
        .context("the child has two parents")?
        .reverse();
    let pending =
        test_support::submit_edit(&app, &author, "tag", id, None, data.clone())
            .await?;
    test_support::approve_latest(&state, pending, approver).await?;
    let editor =
        test_support::open_editor(&app, &author, "tag", id, None).await?;
    assert!(editor.get("initial").is_none());
    assert_eq!(editor["baseline_snapshot"]["relations"], data["relations"]);
    let detail = tag_repo::find_by_id(db, id)
        .await?
        .context("the approved tag should exist")?;
    assert_eq!(
        detail
            .relations
            .iter()
            .map(|row| row.tag.id)
            .collect::<Vec<_>>(),
        [second, first]
    );
    Ok(())
}

#[tokio::test]
async fn approving_a_tag_relation_type_change_updates_only_that_relation()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = tag::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let repo = &state.sea_orm_repo;
    let author = MockUser::with_label("tag_author")
        .insert(&repo.conn)
        .await?
        .into();
    let approver = test_support::moderator(&repo.conn, "tag_approver").await?;
    let first = test_support::create(
        &app,
        &author,
        "tag",
        json!({"name": "First", "type": "Genre"}),
    )
    .await?;
    let second = test_support::create(
        &app,
        &author,
        "tag",
        json!({"name": "Second", "type": "Genre"}),
    )
    .await?;
    let mut data = json!({
        "name": "Related tags", "type": "Genre",
        "relations": [
            {"related_tag_id": second, "type": "Inherit"},
            {"related_tag_id": first, "type": "Inherit"}
        ]
    });
    let id = test_support::create(&app, &author, "tag", data.clone()).await?;
    data["relations"][1]["type"] = json!("Derive");
    let correction_id =
        test_support::submit_edit(&app, &author, "tag", id, None, data).await?;

    let tx = repo.begin_tx().await?;
    let conn = tx.conn();
    correction_core::approve(
        conn,
        test_support::latest_submission_ref(conn, correction_id).await?,
        approver.id,
    )
    .await?;
    let writes = conn.query_one(Statement::from_string(
        conn.get_database_backend(),
        "SELECT n_tup_ins, n_tup_upd, n_tup_del FROM pg_stat_xact_user_tables
         WHERE relid = 'tag_relation'::regclass",
    )).await?.context("tag_relation should have transaction statistics")?;
    assert_eq!(writes.try_get::<i64>("", "n_tup_ins")?, 0);
    assert_eq!(writes.try_get::<i64>("", "n_tup_upd")?, 1);
    assert_eq!(writes.try_get::<i64>("", "n_tup_del")?, 0);
    tx.commit().await?;

    let tag = tag_repo::find_by_id(&repo.conn, id)
        .await?
        .context("the approved tag should exist")?;
    let relations = tag
        .relations
        .into_iter()
        .map(|row| (row.tag.id, row.r#type))
        .collect::<Vec<_>>();
    assert_eq!(
        relations,
        [
            (second, TagRelationType::Inherit),
            (first, TagRelationType::Derive),
        ]
    );
    Ok(())
}
