use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use axum::Router;
use axum::body::Body;
use axum::http::Request;
use entity::enums::SongRelationType;
use entity::{credit_role, song_credit, song_relation};
use infra_db::SeaOrmRepository;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QuerySelect};
use serde_json::{Value, json};
use song_core::SongRelationDirection;
use tokio::time::timeout;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::test_support;
use crate::features::user::User;
use crate::features::{correction, song};
use crate::infra::integration_test::fixture::{MockArtist, MockSong, MockUser};
use crate::infra::integration_test::test_state;

fn song_correction_router(state: &ArcAppState) -> Router {
    song::router()
        .merge(correction::router())
        .with_state(state.clone())
        .into()
}

fn song_correction(
    title: &str,
    related_song_id: i32,
    direction: SongRelationDirection,
    relation_type: SongRelationType,
    description: &str,
) -> Value {
    json!({
        "title": title,
        "relations": [{
            "related_song_id": related_song_id,
            "direction": direction,
            "relation_type": relation_type,
            "description": description,
        }],
    })
}

async fn submit_and_approve_song_edit(
    app: &Router,
    state: &ArcAppState,
    author: &User,
    approver: &User,
    edited_song_id: i32,
    data: Value,
) -> Result<i32> {
    let correction_id = test_support::submit_edit(
        app,
        author,
        "song",
        edited_song_id,
        None,
        data,
    )
    .await?;
    test_support::approve_latest(state, correction_id, approver.clone())
        .await?;
    Ok(correction_id)
}

#[tokio::test]
async fn approving_a_song_edit_applies_the_submitted_artists_languages_titles_and_links()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("song_edit_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "song_edit_approver").await?;
    let first = MockArtist::named("First").insert(conn).await?.id;
    let second = MockArtist::named("Second").insert(conn).await?.id;
    let third = MockArtist::named("Third").insert(conn).await?.id;
    let id = test_support::create(&app, &author, "song", json!({
        "title": "Song",
        "artists": [{"artist_id": first}, {"artist_id": second, "credit_name": "Old name"}],
        "languages": [1],
        "search_terms": ["Previous spelling"],
        "localized_titles": [
            {"language_id": 1, "name": "Kept title"},
            {"language_id": 1, "name": "Old title"}
        ],
        "links": ["https://example.com/old", "https://example.com/keep"]
    })).await?;
    let proposed = json!({
        "title": "Song",
        "artists": [
            {"artist_id": second, "credit_name": null, "join_phrase": " & "},
            {"artist_id": third, "credit_name": "New name", "join_phrase": null}
        ],
        "languages": [2],
        "search_terms": ["Other spelling"],
        "localized_titles": [
            {"language_id": 1, "name": "Kept title"},
            {"language_id": 2, "name": "New title"}
        ],
        "links": ["https://example.com/keep", "https://example.com/new"],
        "credits": [],
        "relations": []
    });
    submit_and_approve_song_edit(
        &app,
        &state,
        &author,
        &approver,
        id,
        proposed.clone(),
    )
    .await?;
    let editor =
        test_support::open_editor(&app, &author, "song", id, None).await?;
    assert_eq!(editor["initial"], proposed);
    Ok(())
}

#[tokio::test]
async fn replacing_a_credit_without_a_role_preserves_other_credits_on_both_songs()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("song_credit_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "song_credit_approver").await?;
    let first = MockArtist::named("First contributor").insert(conn).await?;
    let second = MockArtist::named("Second contributor").insert(conn).await?;
    let role_id = credit_role::Entity::insert(credit_role::ActiveModel {
        name: Set("Song credit revision".to_owned()),
        short_description: Set(String::new()),
        description: Set(String::new()),
        ..Default::default()
    })
    .exec(conn)
    .await?
    .last_insert_id;
    let song_id = test_support::create(
        &app,
        &author,
        "song",
        json!({
            "title": "Edited song",
            "credits": [
                {"artist_id": first.id, "role_id": role_id},
                {"artist_id": first.id, "role_id": null},
                {"artist_id": second.id, "role_id": null}
            ]
        }),
    )
    .await?;
    let retained = song_credit::Entity::find()
        .filter(song_credit::Column::SongId.eq(song_id))
        .filter(song_credit::Column::ArtistId.eq(second.id))
        .filter(song_credit::Column::RoleId.is_null())
        .one(conn)
        .await?
        .context("the second artist has a credit without a role")?;
    let other_id = test_support::create(
        &app,
        &author,
        "song",
        json!({
            "title": "Other song",
            "credits": [{"artist_id": first.id, "role_id": null}]
        }),
    )
    .await?;

    submit_and_approve_song_edit(
        &app,
        &state,
        &author,
        &approver,
        song_id,
        json!({
            "title": "Edited song",
            "credits": [
                {"artist_id": second.id, "role_id": null},
                {"artist_id": second.id, "role_id": role_id},
                {"artist_id": first.id, "role_id": role_id}
            ]
        }),
    )
    .await?;

    let mut credits = song_credit::Entity::find()
        .filter(song_credit::Column::SongId.is_in([song_id, other_id]))
        .all(conn)
        .await?;
    credits.sort_unstable_by_key(|row| (row.song_id == other_id, row.position));
    assert_eq!(
        credits
            .iter()
            .map(|row| (row.song_id, row.position, row.artist_id, row.role_id))
            .collect::<Vec<_>>(),
        [
            (song_id, 0, second.id, None),
            (song_id, 1, second.id, Some(role_id)),
            (song_id, 2, first.id, Some(role_id)),
            (other_id, 0, first.id, None),
        ]
    );
    assert_eq!(credits[0].id, retained.id);
    Ok(())
}

async fn assert_relation_state(
    repo: &SeaOrmRepository,
    source_id: i32,
    derived_id: i32,
    relation_type: SongRelationType,
    description: &str,
) -> Result<()> {
    let relations = song_relation::Entity::find()
        .filter(
            song_relation::Column::SourceId
                .is_in([source_id, derived_id])
                .or(song_relation::Column::DerivedId
                    .is_in([source_id, derived_id])),
        )
        .all(&repo.conn)
        .await?;
    let relations = relations
        .iter()
        .map(|relation| {
            (
                relation.source_id,
                relation.derived_id,
                relation.relation_type,
                relation.description.as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        relations,
        [(source_id, derived_id, relation_type, description)]
    );

    Ok(())
}

async fn assert_submitted_relation(
    app: &Router,
    correction_id: i32,
    source_id: i32,
    derived_id: i32,
    relation_type: SongRelationType,
    description: &str,
) -> Result<()> {
    let diff = test_support::request(
        app,
        Request::get(format!("/correction/{correction_id}/diff"))
            .body(Body::empty())?,
    )
    .await?;
    let relations = diff["changes"]
        .as_array()
        .context("the correction diff returns changes")?
        .iter()
        .find(|change| change["path"] == "relations")
        .context("the correction records the relation change")?;
    assert_eq!(
        relations["after"],
        json!([{
            "source_id": source_id,
            "derived_id": derived_id,
            "relation_type": relation_type,
            "description": description,
        }]),
    );
    Ok(())
}

#[tokio::test]
async fn song_corrections_preserve_relation_direction_from_either_side()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song_correction_router(&state);
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let derived = MockSong::titled("correction direction derived")
        .insert(conn)
        .await?;
    let source = MockSong::titled("correction direction source")
        .insert(conn)
        .await?;
    ensure!(source.id > derived.id);
    let author = MockUser::with_label("correction_direction_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "correction_direction_approver").await?;

    let source_submission = song_correction(
        &source.title,
        derived.id,
        SongRelationDirection::Source,
        SongRelationType::Arrangement,
        "source submission",
    );
    let first_correction_id = submit_and_approve_song_edit(
        &app,
        &state,
        &author,
        &approver,
        source.id,
        source_submission,
    )
    .await?;
    assert_submitted_relation(
        &app,
        first_correction_id,
        source.id,
        derived.id,
        SongRelationType::Arrangement,
        "source submission",
    )
    .await?;
    assert_relation_state(
        repo,
        source.id,
        derived.id,
        SongRelationType::Arrangement,
        "source submission",
    )
    .await?;

    let derived_submission = song_correction(
        &derived.title,
        source.id,
        SongRelationDirection::Derived,
        SongRelationType::Remix,
        "derived submission",
    );
    let second_correction_id = submit_and_approve_song_edit(
        &app,
        &state,
        &author,
        &approver,
        derived.id,
        derived_submission,
    )
    .await?;
    assert_submitted_relation(
        &app,
        second_correction_id,
        source.id,
        derived.id,
        SongRelationType::Remix,
        "derived submission",
    )
    .await?;
    assert_relation_state(
        repo,
        source.id,
        derived.id,
        SongRelationType::Remix,
        "derived submission",
    )
    .await?;
    assert_submitted_relation(
        &app,
        first_correction_id,
        source.id,
        derived.id,
        SongRelationType::Arrangement,
        "source submission",
    )
    .await?;

    Ok(())
}

#[tokio::test]
async fn adding_a_relation_succeeds_while_an_unchanged_relation_and_its_other_song_are_locked()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song_correction_router(&state);
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let author = MockUser::with_label("song_parallel_author")
        .insert(conn)
        .await?
        .into();
    let approver =
        test_support::moderator(conn, "song_parallel_approver").await?;
    let retained = MockSong::titled("Existing arrangement")
        .insert(conn)
        .await?;
    let added = MockSong::titled("New arrangement").insert(conn).await?;
    let mut data = song_correction(
        "Original song",
        retained.id,
        SongRelationDirection::Source,
        SongRelationType::Arrangement,
        "existing",
    );
    let source_id =
        test_support::create(&app, &author, "song", data.clone()).await?;
    data["relations"]
        .as_array_mut()
        .context("song has relations")?
        .push(json!({
            "related_song_id": added.id,
            "direction": "Source",
            "relation_type": "Arrangement",
            "description": "added",
        }));

    let other = repo.begin_tx().await?;
    infra_db::query::lock_rows(
        other.conn(),
        entity::song::Column::Id,
        [retained.id],
    )
    .await?;
    song_relation::Entity::find()
        .filter(song_relation::Column::DerivedId.eq(retained.id))
        .lock_exclusive()
        .one(other.conn())
        .await?
        .context("the existing arrangement is linked to the source")?;
    timeout(
        Duration::from_secs(10),
        submit_and_approve_song_edit(
            &app, &state, &author, &approver, source_id, data,
        ),
    )
    .await
    .context("approval must not lock or rewrite the retained relation")??;
    other.rollback().await?;

    let source = song_repo::correction::load(conn, source_id)
        .await?
        .context("the source song still exists")?;
    assert_eq!(
        source
            .relations()
            .iter()
            .map(|row| row.key.derived_id)
            .collect::<Vec<_>>(),
        [retained.id, added.id]
    );
    Ok(())
}

#[tokio::test]
async fn changing_a_title_waits_for_a_relation_description_edit_then_fails_as_outdated()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let app = song_correction_router(&state);
    let conn = &state.sea_orm_repo.conn;
    let author = MockUser::with_label("song_wait_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "song_wait_approver").await?;
    let derived = MockSong::titled("Original title").insert(conn).await?;
    let source = |description: &str| {
        song_correction(
            "Source",
            derived.id,
            SongRelationDirection::Source,
            SongRelationType::Arrangement,
            description,
        )
    };
    let source_id =
        test_support::create(&app, &author, "song", source("old")).await?;
    let relation = song_relation::Entity::find()
        .filter(song_relation::Column::SourceId.eq(source_id))
        .one(conn)
        .await?
        .context("the source song has an arrangement")?;
    let edit = test_support::submit_edit(
        &app,
        &author,
        "song",
        source_id,
        None,
        source("new"),
    )
    .await?;
    let rename = test_support::submit_edit(
        &app,
        &author,
        "song",
        derived.id,
        None,
        song_correction(
            "New title",
            source_id,
            SongRelationDirection::Derived,
            SongRelationType::Arrangement,
            "old",
        ),
    )
    .await?;
    let error = test_support::approval_conflict_after_waiting(
        &state, approver, edit, rename,
    )
    .await?;
    assert!(matches!(error, correction::ModerationError::Conflict(_)));

    let updated = song_relation::Entity::find_by_id(relation.id)
        .one(conn)
        .await?
        .context("editing the description preserves the relation ID")?;
    assert_eq!(updated.description, "new");
    Ok(())
}
