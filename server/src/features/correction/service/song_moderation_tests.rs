use std::sync::Arc;

use anyhow::{Context, Result};
use entity::song_relation;
use infra_testing::MockUser;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{self, test_support};
use crate::features::song;
use crate::infra::integration_test::test_state;

#[tokio::test]
async fn a_source_and_its_derived_song_can_reorder_the_same_relation_independently()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let db = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("song_order_author")
        .insert(db)
        .await?
        .into();
    let approver = test_support::moderator(db, "song_order_moderator").await?;
    let source =
        test_support::create(&app, &author, "song", json!({"title": "Source"}))
            .await?;
    let other = test_support::create(
        &app,
        &author,
        "song",
        json!({"title": "Other source"}),
    )
    .await?;
    let based_on = |id: i32| {
        json!({
            "related_song_id": id, "direction": "Derived",
            "relation_type": "Arrangement", "description": ""
        })
    };
    let first = test_support::create(&app, &author, "song", json!({
        "title": "First version", "relations": [based_on(source), based_on(other)]
    })).await?;
    let second = test_support::create(
        &app,
        &author,
        "song",
        json!({
            "title": "Second version", "relations": [based_on(source)]
        }),
    )
    .await?;
    let shared = || async {
        song_relation::Entity::find()
            .filter(song_relation::Column::SourceId.eq(source))
            .filter(song_relation::Column::DerivedId.eq(first))
            .one(db)
            .await?
            .context("the first version should reference the source")
    };
    let before = shared().await?;
    let editor = async |id| {
        Ok::<_, anyhow::Error>(test_support::open_editor(&app, &author, "song", id, None)
            .await?["initial"].take())
    };
    let mut versions = editor(source).await?;
    let mut sources = editor(first).await?;
    versions["relations"]
        .as_array_mut()
        .context("source has two versions")?
        .reverse();
    sources["relations"]
        .as_array_mut()
        .context("version has two sources")?
        .reverse();
    assert_eq!(versions["relations"][0]["related_song_id"], second);
    assert_eq!(sources["relations"][0]["related_song_id"], other);
    let edit_versions = test_support::submit_edit(
        &app,
        &author,
        "song",
        source,
        None,
        versions.clone(),
    )
    .await?;
    let edit_sources = test_support::submit_edit(
        &app,
        &author,
        "song",
        first,
        None,
        sources.clone(),
    )
    .await?;
    test_support::approve_latest(&state, edit_versions, approver.clone())
        .await?;
    test_support::approve_latest(&state, edit_sources, approver).await?;
    assert_eq!(editor(source).await?, versions);
    assert_eq!(editor(first).await?, sources);
    let after = shared().await?;
    assert_eq!(
        (after.id, after.source_position, after.derived_position),
        (before.id, 1, 1)
    );
    Ok(())
}

#[tokio::test]
async fn omitted_song_search_terms_follow_the_rebase_and_conflicts_require_an_explicit_list()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into();
    let db = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("song_terms_author")
        .insert(db)
        .await?
        .into();
    let song_id = test_support::create(
        &app,
        &author,
        "song",
        json!({"title": "Original", "search_terms": ["Alias"]}),
    )
    .await?;
    let submit = |id, data| {
        test_support::submit_edit(&app, &author, "song", song_id, id, data)
    };
    let open =
        |id| test_support::open_editor(&app, &author, "song", song_id, id);
    let rename = submit(None, json!({"title": "Renamed"})).await?;
    let draft = open(Some(rename)).await?;
    assert_eq!(draft["initial"]["search_terms"], json!(["Alias"]));

    let edit = submit(
        None,
        json!({"title": "Original", "search_terms": ["Alias", "Proposed"]}),
    )
    .await?;
    let upstream = submit(
        None,
        json!({"title": "Original", "search_terms": ["Alias", "Published"]}),
    )
    .await?;
    let approver = test_support::moderator(db, "song_terms_moderator").await?;
    test_support::approve_latest(&state, upstream, approver.clone()).await?;

    submit(Some(rename), json!({"title": "Renamed"})).await?;
    let rebased = open(Some(rename)).await?;
    assert_eq!(
        rebased["initial"]["search_terms"],
        json!(["Alias", "Published"])
    );

    let conflict = open(Some(edit)).await?;
    let error = test_support::assert_bad_request(
        &app,
        &author,
        &format!("/song/{song_id}/correction/{edit}"),
        json!({
            "data": {"title": "Revised", "search_terms": null},
            "description": "",
            "submission_id": conflict["submission"]["submission_id"],
            "baseline_snapshot": conflict["baseline_snapshot"],
        }),
    )
    .await?;
    assert_eq!(error["kind"], "InvalidInput");

    submit(Some(edit), json!({"title": "Revised", "search_terms": []})).await?;
    test_support::approve_latest(&state, edit, approver).await?;
    let published = open(None).await?;
    assert_eq!(published["initial"]["search_terms"], json!([]));
    Ok(())
}
