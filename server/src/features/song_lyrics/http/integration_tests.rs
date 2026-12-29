use std::sync::Arc;

use anyhow::{Context, Result};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use entity::enums::{CorrectionStatus, CorrectionType, EntityType};
use entity::{
    correction, correction_submission, correction_subscription, song_lyrics,
};
use infra_testing::MockUser;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::{Value, json};
use tower::ServiceExt;

use super::{ArcAppState, CurrentUser, router};
use crate::features::correction::test_support::{self, open_editor};
use crate::features::correction::{
    ModerationError, router as correction_router,
};
use crate::features::user::User;
use crate::infra::integration_test::fixture::MockSong;
use crate::infra::integration_test::test_state;

const ENGLISH: i32 = 3;
const JAPANESE: i32 = 8;

async fn request(
    app: &Router,
    request: Request<Body>,
    expected_status: StatusCode,
) -> Result<Value> {
    let uri = request.uri().clone();
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let body = to_bytes(response.into_body(), 4096).await?;
    assert_eq!(
        status,
        expected_status,
        "{uri} {}",
        String::from_utf8_lossy(&body)
    );
    let body: Value = serde_json::from_slice(&body)?;
    if status == StatusCode::BAD_REQUEST {
        assert_eq!(body["status"], "Err");
        assert!(body["message"].is_string());
    }
    Ok(body)
}

async fn post(
    app: &Router,
    author: &User,
    path: &str,
    body: Value,
    expected_status: StatusCode,
) -> Result<Value> {
    request(
        app,
        Request::post(path)
            .extension(CurrentUser(author.clone()))
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))?,
        expected_status,
    )
    .await
}

async fn post_edit(
    app: &Router,
    author: &User,
    path: &str,
    editor: &Value,
    data: Value,
    expected_status: StatusCode,
) -> Result<Value> {
    let mut body = json!({
        "data": data,
        "description": "",
        "baseline_snapshot": editor["baseline_snapshot"],
    });
    if let Some(submission) = editor.get("submission") {
        body["submission_id"] = submission["submission_id"].clone();
    }
    post(app, author, path, body, expected_status).await
}

fn assert_submission_response(response: &Value, lyrics_id: i32) -> Result<i32> {
    let data = &response["data"];
    let correction_id: i32 =
        serde_json::from_value(data["correction_id"].clone())?;
    assert_eq!(
        data,
        &json!({"correction_id": correction_id, "entity_id": lyrics_id}),
    );
    Ok(correction_id)
}

async fn create_lyrics(
    app: &Router,
    author: &User,
    song_id: i32,
    language_id: i32,
    content: &str,
    is_main: bool,
) -> Result<i32> {
    test_support::create(
        app,
        author,
        "song-lyrics",
        json!({
            "song_id": song_id, "language_id": language_id,
            "content": content, "is_main": is_main,
        }),
    )
    .await
}

async fn create_original_lyrics(
    app: &Router,
    author: &User,
    song_id: i32,
) -> Result<(i32, i32)> {
    let original_id = create_lyrics(
        app,
        author,
        song_id,
        JAPANESE,
        "Original main lyric",
        true,
    )
    .await?;
    let lyrics_id = create_lyrics(
        app,
        author,
        song_id,
        ENGLISH,
        "Original translation",
        false,
    )
    .await?;
    Ok((original_id, lyrics_id))
}

fn lyrics_correction_router(state: ArcAppState) -> Router {
    router().merge(correction_router()).with_state(state).into()
}

#[tokio::test]
async fn invalid_song_lyrics_json_returns_invalid_input() -> Result<()> {
    let (state, _images) = test_state().await?;
    let author: User = MockUser::with_label("json_type_error_author")
        .insert(&state.sea_orm_repo.conn)
        .await?
        .into();
    let app = lyrics_correction_router(ArcAppState::new(Arc::new(state)));

    let wrong_type = json!({
        "data": {
            "song_id": "not an integer",
            "language_id": ENGLISH,
            "content": "Lyrics",
            "is_main": false
        },
        "description": ""
    });
    for body in [wrong_type.to_string(), "{".to_owned()] {
        let error = request(
            &app,
            Request::post("/song-lyrics")
                .extension(CurrentUser(author.clone()))
                .header("content-type", "application/json")
                .body(Body::from(body))?,
            StatusCode::BAD_REQUEST,
        )
        .await?;
        assert_eq!(error["kind"], "InvalidInput");
    }

    Ok(())
}

async fn approve(
    app: &Router,
    approver: &User,
    correction_id: i32,
    editor: &Value,
    expected_status: StatusCode,
) -> Result<Value> {
    let submission_id = editor["submission"]["submission_id"]
        .as_i64()
        .context("a pending correction should have a submission ID")?;
    request(
        app,
        Request::post(format!(
            "/correction/{correction_id}?decision=Approve&submission_id={submission_id}"
        ))
        .extension(CurrentUser(approver.clone()))
        .body(Body::empty())?,
        expected_status,
    )
    .await
}

#[tokio::test]
async fn creating_lyrics_requires_an_existing_song_and_language() -> Result<()>
{
    let (state, _images) = test_state().await?;
    let song = MockSong::titled("Lyrics references")
        .insert(&state.database)
        .await?;
    let author = MockUser::with_label("lyrics_author")
        .insert(&state.database)
        .await?
        .into();
    let app = lyrics_correction_router(ArcAppState::new(Arc::new(state)));

    for (song_id, language_id) in [(i32::MAX, JAPANESE), (song.id, i32::MAX)] {
        let error = post(
            &app,
            &author,
            "/song-lyrics",
            json!({"description": "", "data": {
                "song_id": song_id, "language_id": language_id,
                "content": "Lyrics", "is_main": true,
            }}),
            StatusCode::BAD_REQUEST,
        )
        .await?;
        assert_eq!(error["kind"], "InvalidInput");
    }
    Ok(())
}

#[tokio::test]
async fn unchanged_lyrics_cannot_be_submitted_but_a_pending_edit_can_be_explained()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Describe a correction")
        .insert(conn)
        .await?
        .id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let app = lyrics_correction_router(state.clone());
    let id = create_lyrics(&app, &author, song_id, JAPANESE, "Original", true)
        .await?;
    let path = format!("/song-lyrics/{id}");
    let editor = open_editor(&app, &author, "song-lyrics", id, None).await?;
    assert_eq!(editor["kind"], "New");
    assert!(editor.get("submission").is_none());
    let error = post_edit(
        &app,
        &author,
        &path,
        &editor,
        editor["initial"].clone(),
        StatusCode::BAD_REQUEST,
    )
    .await?;
    assert_eq!(error["kind"], "EmptyProposal");

    let mut candidate = editor["initial"].clone();
    candidate["content"] = json!("Corrected");
    let result = post_edit(
        &app,
        &author,
        &path,
        &editor,
        candidate.clone(),
        StatusCode::OK,
    )
    .await?;
    let correction_id = assert_submission_response(&result, id)?;
    let path = format!("{path}/correction/{correction_id}");
    let draft =
        open_editor(&app, &author, "song-lyrics", id, Some(correction_id))
            .await?;
    assert_eq!(draft["kind"], "Edit");
    assert_eq!(draft["submission"]["correction_id"], correction_id);
    assert_eq!(draft["baseline_snapshot"], editor["baseline_snapshot"]);
    for (data, kind) in [
        (&draft["initial"], "DuplicateSubmission"),
        (&editor["initial"], "EmptyProposal"),
    ] {
        let error = post_edit(
            &app,
            &author,
            &path,
            &draft,
            data.clone(),
            StatusCode::BAD_REQUEST,
        )
        .await?;
        assert_eq!(error["kind"], kind);
    }
    post(
        &app,
        &author,
        &path,
        json!({
            "data": draft["initial"],
            "description": "Typo in the first verse",
            "baseline_snapshot": draft["baseline_snapshot"],
            "submission_id": draft["submission"]["submission_id"],
        }),
        StatusCode::OK,
    )
    .await?;

    let revised =
        open_editor(&app, &author, "song-lyrics", id, Some(correction_id))
            .await?;
    assert_eq!(revised["initial"], candidate);
    assert_eq!(revised["description"], "Typo in the first verse");
    assert_ne!(
        revised["submission"]["submission_id"],
        draft["submission"]["submission_id"]
    );

    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    approve(&app, &approver, correction_id, &revised, StatusCode::OK).await?;
    let history = request(
        &app,
        Request::get(format!("/song-lyrics/{id}/corrections"))
            .body(Body::empty())?,
        StatusCode::OK,
    )
    .await?;
    assert_eq!(history["data"][0]["id"], correction_id);
    assert_eq!(history["data"][0]["description"], "Typo in the first verse");
    assert_eq!(history["data"][1]["type"], "Create");
    Ok(())
}

#[tokio::test]
async fn resubmitted_lyrics_edit_switches_the_main_lyric_only_on_approval()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Lyrics edit").insert(conn).await?.id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    let app = lyrics_correction_router(state.clone());
    let (original_id, lyrics_id) =
        create_original_lyrics(&app, &author, song_id).await?;
    let open = |id| open_editor(&app, &author, "song-lyrics", lyrics_id, id);
    let live = || async {
        let load = |id| song_lyrics::Entity::find_by_id(id).one(conn);
        let original = load(original_id)
            .await?
            .context("original main lyric should exist")?;
        let translation =
            load(lyrics_id).await?.context("translation should exist")?;
        Ok::<_, anyhow::Error>((original, translation))
    };
    let before = live().await?;

    let edit_path = format!("/song-lyrics/{lyrics_id}");
    let editor = open(None).await?;
    let submit = |data, status| {
        post_edit(&app, &author, &edit_path, &editor, data, status)
    };
    submit(
        json!({"song_id": song_id, "content": "Draft", "is_main": false}),
        StatusCode::BAD_REQUEST,
    )
    .await?;
    let pending = submit(
        json!({"content": "Draft", "is_main": false}),
        StatusCode::OK,
    )
    .await?;
    let correction_id = assert_submission_response(&pending, lyrics_id)?;
    assert_eq!(live().await?, before);

    let resubmit_path = format!("{edit_path}/correction/{correction_id}");
    let first = open(Some(correction_id)).await?;
    assert_eq!(first["initial"]["content"], "Draft");
    for (path, draft) in [(&edit_path, &first), (&resubmit_path, &editor)] {
        post_edit(
            &app,
            &author,
            path,
            draft,
            json!({"content": "New draft", "is_main": true}),
            StatusCode::BAD_REQUEST,
        )
        .await?;
    }

    let resubmit = |data, status| {
        post_edit(&app, &author, &resubmit_path, &first, data, status)
    };
    resubmit(
        json!({"language_id": ENGLISH, "content": "Draft", "is_main": true}),
        StatusCode::BAD_REQUEST,
    )
    .await?;
    let content = "\n  Final translation  \n";
    let latest = json!({"content": content, "is_main": true});
    let updated = resubmit(latest.clone(), StatusCode::OK).await?;
    assert_eq!(updated, pending);

    for data in [&first["initial"], &editor["initial"], &latest] {
        let conflict = resubmit(data.clone(), StatusCode::CONFLICT).await?;
        assert_eq!(conflict["status"], "Err");
        assert_eq!(conflict["kind"], "SubmissionChanged");
        assert_eq!(conflict["correction_id"], correction_id);
        assert!(conflict["message"].is_string());
    }
    approve(&app, &approver, correction_id, &first, StatusCode::CONFLICT)
        .await?;
    assert_eq!(live().await?, before);
    let editor = open(Some(correction_id)).await?;
    assert_ne!(
        editor["submission"]["submission_id"],
        first["submission"]["submission_id"]
    );
    assert_eq!(editor["initial"], latest);

    approve(&app, &approver, correction_id, &editor, StatusCode::OK).await?;
    let (original, translation) = live().await?;
    assert!(!original.is_main);
    assert_eq!(original.content, before.0.content);
    assert!(translation.is_main);
    assert_eq!(translation.content, content);
    assert_eq!(
        (translation.song_id, translation.language_id),
        (song_id, ENGLISH)
    );
    Ok(())
}

#[tokio::test]
async fn approving_one_lyrics_edit_makes_other_edits_from_the_same_baseline_outdated()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Lyrics conflict").insert(conn).await?.id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let other_author = MockUser::with_label("conflicting_lyrics_author")
        .insert(conn)
        .await?
        .into();
    let app = lyrics_correction_router(state.clone());
    let lyrics_id =
        create_lyrics(&app, &author, song_id, JAPANESE, "Original lyric", true)
            .await?;
    let edit_path = format!("/song-lyrics/{lyrics_id}");
    let other_editor =
        open_editor(&app, &other_author, "song-lyrics", lyrics_id, None)
            .await?;
    assert_eq!(other_editor["kind"], "New");
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "song-lyrics",
        lyrics_id,
        None,
        json!({"content": "Pending edit", "is_main": true}),
    )
    .await?;

    for user in [&author, &other_author] {
        assert_eq!(
            open_editor(&app, user, "song-lyrics", lyrics_id, None).await?,
            other_editor,
        );
    }

    let submit_other = async |content: &str| -> Result<i32> {
        let result = post_edit(
            &app,
            &other_author,
            &edit_path,
            &other_editor,
            json!({"content": content, "is_main": true}),
            StatusCode::OK,
        )
        .await?;
        assert_submission_response(&result, lyrics_id)
    };
    let other_id = submit_other("Other edit").await?;
    assert_ne!(other_id, correction_id);

    let first = open_editor(
        &app,
        &author,
        "song-lyrics",
        lyrics_id,
        Some(correction_id),
    )
    .await?;
    let open_other = |id| {
        open_editor(&app, &other_author, "song-lyrics", lyrics_id, Some(id))
    };
    let second = open_other(other_id).await?;
    for (editor, id, content) in [
        (&first, correction_id, "Pending edit"),
        (&second, other_id, "Other edit"),
    ] {
        assert_eq!(editor["kind"], "Edit");
        assert_eq!(editor["submission"]["correction_id"], id);
        assert_eq!(
            editor["baseline_snapshot"],
            other_editor["baseline_snapshot"]
        );
        assert_eq!(editor["initial"]["content"], content);
    }

    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    let error = test_support::approval_conflict_after_waiting(
        &state,
        approver,
        correction_id,
        other_id,
    )
    .await?;
    assert!(matches!(error, ModerationError::Conflict(_)));
    assert_lyric_state(conn, lyrics_id, "Pending edit", true).await?;

    let late_id = submit_other("Late edit").await?;
    assert_ne!(late_id, other_id);
    for (id, content) in [(other_id, "Other edit"), (late_id, "Late edit")] {
        let outdated = open_other(id).await?;
        assert_eq!(outdated["kind"], "Outdated");
        assert_eq!(outdated["submission"]["correction_id"], id);
        assert_eq!(outdated["changes"], json!([]));
        assert_eq!(
            outdated["merge"],
            json!({
                "entity_type": "SongLyrics",
                "merged": {"is_main": true},
                "conflicts": [{"fields": ["content"]}],
            }),
        );
        assert_eq!(
            outdated["upstream_changes"],
            json!([{"path": "content", "before": "Original lyric", "after": "Pending edit"}]),
        );
        assert_eq!(
            outdated["proposed_changes"],
            json!([{"path": "content", "before": "Original lyric", "after": content}]),
        );
    }
    Ok(())
}

#[tokio::test]
async fn preview_and_resubmission_recheck_the_published_lyrics_against_the_edited_draft()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Resolving lyrics").insert(conn).await?.id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    let app = lyrics_correction_router(state);
    let lyrics_id =
        create_lyrics(&app, &author, song_id, JAPANESE, "Original lyric", true)
            .await?;
    let submit = async |content: &str| {
        test_support::submit_edit(
            &app,
            &author,
            "song-lyrics",
            lyrics_id,
            None,
            json!({"content": content, "is_main": true}),
        )
        .await
    };
    let open =
        |id| open_editor(&app, &author, "song-lyrics", lyrics_id, Some(id));
    let publish = async |content: &str| -> Result<()> {
        let id = submit(content).await?;
        let editor = open(id).await?;
        approve(&app, &approver, id, &editor, StatusCode::OK).await?;
        Ok(())
    };

    let correction_id = submit("Pending edit").await?;
    publish("First revision").await?;
    let editor = open(correction_id).await?;
    let preview_path =
        format!("/correction/edit/song-lyrics/{lyrics_id}/preview");
    let resubmit_path =
        format!("/song-lyrics/{lyrics_id}/correction/{correction_id}");
    let mut draft = json!({
        "description": "Manual resolution",
        "data": {"content": "Resolved edit", "is_main": true},
        "baseline_snapshot": editor["baseline_snapshot"],
        "submission_id": editor["submission"]["submission_id"],
    });
    let mut preview = draft.clone();
    preview["correction_id"] = json!(correction_id);
    let changes =
        test_support::post(&app, &author, &preview_path, preview.clone())
            .await?;
    assert_eq!(
        changes,
        json!([{"path": "content", "before": "First revision", "after": "Resolved edit"}]),
    );
    assert_eq!(open(correction_id).await?, editor);

    publish("Second revision").await?;
    let latest = open(correction_id).await?;
    for (path, body) in [
        (&preview_path, preview.clone()),
        (&resubmit_path, draft.clone()),
    ] {
        let conflict =
            post(&app, &author, path, body, StatusCode::CONFLICT).await?;
        assert_eq!(conflict["kind"], "PublishedChanged");
        assert_eq!(conflict["correction_id"], correction_id);
        let edit = &conflict["edit"];
        assert_eq!(edit["kind"], "Outdated");
        assert_eq!(edit["submission"], editor["submission"]);
        assert_eq!(edit["description"], draft["description"]);
        assert_eq!(edit["baseline_snapshot"], latest["baseline_snapshot"]);
        assert_eq!(
            edit["merge"],
            json!({
                "entity_type": "SongLyrics",
                "merged": {"is_main": true},
                "conflicts": [{"fields": ["content"]}],
            }),
        );
        assert_eq!(edit["proposed_changes"], changes);
        assert_eq!(
            edit["upstream_changes"],
            json!([{"path": "content", "before": "First revision", "after": "Second revision"}]),
        );
    }
    assert_eq!(open(correction_id).await?, latest);

    draft["baseline_snapshot"] = latest["baseline_snapshot"].clone();
    test_support::post(&app, &author, &resubmit_path, draft.clone()).await?;
    let updated = open(correction_id).await?;
    assert_eq!(updated["kind"], "Edit");
    assert_eq!(updated["initial"], draft["data"]);

    let stale =
        post(&app, &author, &preview_path, preview, StatusCode::CONFLICT)
            .await?;
    assert_eq!(stale["kind"], "SubmissionChanged");
    Ok(())
}

#[tokio::test]
async fn only_authorized_users_can_edit_pending_corrections_for_the_requested_lyrics()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Correction edit access")
        .insert(conn)
        .await?
        .id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let other_author: User = MockUser::with_label("other_lyrics_author")
        .insert(conn)
        .await?
        .into();
    let app = lyrics_correction_router(state.clone());
    let (original_id, lyrics_id) =
        create_original_lyrics(&app, &author, song_id).await?;
    let correction_id = test_support::submit_edit(
        &app,
        &author,
        "song-lyrics",
        lyrics_id,
        None,
        json!({"content": "Pending edit", "is_main": false}),
    )
    .await?;
    let open = || {
        open_editor(
            &app,
            &author,
            "song-lyrics",
            lyrics_id,
            Some(correction_id),
        )
    };
    let editor = open().await?;
    let resubmit_path =
        format!("/song-lyrics/{lyrics_id}/correction/{correction_id}");
    let mut stale_editor = editor.clone();
    stale_editor["submission"]["submission_id"] = json!(0);
    for editor in [&editor, &stale_editor] {
        post_edit(
            &app,
            &other_author,
            &resubmit_path,
            editor,
            json!({"content": "Conflicting resubmission", "is_main": true}),
            StatusCode::FORBIDDEN,
        )
        .await?;
    }
    post_edit(
        &app,
        &author,
        &format!("/song-lyrics/{original_id}/correction/{correction_id}"),
        &stale_editor,
        json!({"content": "Wrong target", "is_main": true}),
        StatusCode::NOT_FOUND,
    )
    .await?;

    assert_eq!(open().await?, editor);
    assert!(
        correction_subscription::Entity::find_by_id((
            other_author.id,
            correction_id,
        ))
        .one(conn)
        .await?
        .is_none()
    );

    let check_status = async |lyrics_id, expected_status| {
        request(
            &app,
            Request::get(format!(
                "/correction/edit/song-lyrics/{lyrics_id}?correction_id={correction_id}"
            ))
            .extension(CurrentUser(other_author.clone()))
            .body(Body::empty())?,
            expected_status,
        )
        .await
    };
    check_status(lyrics_id, StatusCode::FORBIDDEN).await?;
    check_status(original_id, StatusCode::NOT_FOUND).await?;

    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    approve(&app, &approver, correction_id, &editor, StatusCode::OK).await?;
    check_status(lyrics_id, StatusCode::NOT_FOUND).await?;
    post_edit(
        &app,
        &author,
        &resubmit_path,
        &editor,
        json!({"content": "Already approved", "is_main": false}),
        StatusCode::NOT_FOUND,
    )
    .await?;
    Ok(())
}

async fn assert_main_lyric_replacement_was_recorded(
    conn: &infra_db::DatabaseConnection,
    lyrics_id: i32,
    main_id: i32,
) -> Result<()> {
    let creation = correction::Entity::find()
        .filter(correction::Column::EntityType.eq(EntityType::SongLyrics))
        .filter(correction::Column::EntityId.eq(main_id))
        .filter(correction::Column::Type.eq(CorrectionType::Create))
        .one(conn)
        .await?
        .context("main lyric creation must be recorded")?;
    let submission =
        correction_core::latest_submission(conn, creation.id).await?;
    assert_eq!(
        submission.baseline_snapshot,
        json!({"main_lyrics_id": lyrics_id})
    );
    assert_eq!(submission.proposed_snapshot["main_lyrics_id"], main_id);
    Ok(())
}

async fn assert_lyric_state(
    conn: &infra_db::DatabaseConnection,
    lyrics_id: i32,
    content: &str,
    is_main: bool,
) -> Result<()> {
    let lyrics = song_lyrics::Entity::find_by_id(lyrics_id)
        .one(conn)
        .await?
        .context("the formal lyric exists")?;
    assert_eq!(lyrics.content, content);
    assert_eq!(lyrics.is_main, is_main);
    Ok(())
}

fn japanese_lyric_snapshot(
    song_id: i32,
    content: &str,
    main_lyrics_id: i32,
) -> Value {
    json!({
        "song_id": song_id,
        "language_id": JAPANESE,
        "content": content,
        "main_lyrics_id": main_lyrics_id,
    })
}

fn assert_rebase_editor(
    rebase: &Value,
    correction_id: i32,
    song_id: i32,
    lyrics_id: i32,
    main_id: i32,
) {
    assert_eq!(
        rebase["baseline_snapshot"],
        japanese_lyric_snapshot(song_id, "Original lyric", main_id),
    );
    assert_eq!(rebase["kind"], "Outdated");
    assert_eq!(rebase["submission"]["correction_id"], correction_id);
    assert_eq!(
        rebase["merge"],
        json!({
            "entity_type": "SongLyrics",
            "merged": {"content": "Revised lyric", "is_main": false},
            "conflicts": [],
        }),
    );
    assert_eq!(rebase["changes"], rebase["proposed_changes"]);
    assert_eq!(
        rebase["proposed_changes"],
        json!([{
            "path": "content",
            "before": "Original lyric",
            "after": "Revised lyric",
        }]),
    );
    assert_eq!(
        rebase["upstream_changes"],
        json!([{
            "path": "main_lyrics_id",
            "before": lyrics_id,
            "after": main_id,
        }]),
    );
}

#[tokio::test]
async fn approval_requires_rebase_when_the_main_lyric_changes_after_opening_the_editor()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let song_id = MockSong::titled("Lyrics rebase").insert(conn).await?.id;
    let author = MockUser::with_label("lyrics_author")
        .insert(conn)
        .await?
        .into();
    let approver = test_support::moderator(conn, "lyrics_approver").await?;
    let app = lyrics_correction_router(state.clone());
    let lyrics_id =
        create_lyrics(&app, &author, song_id, JAPANESE, "Original lyric", true)
            .await?;
    let open = |id| open_editor(&app, &author, "song-lyrics", lyrics_id, id);
    let editor = open(None).await?;
    assert_eq!(editor["initial"]["is_main"], true);
    assert_eq!(
        editor["baseline_snapshot"],
        japanese_lyric_snapshot(song_id, "Original lyric", lyrics_id),
    );

    let main_id =
        create_lyrics(&app, &author, song_id, ENGLISH, "New main lyric", true)
            .await?;
    assert_main_lyric_replacement_was_recorded(conn, lyrics_id, main_id)
        .await?;

    let edit_path = format!("/song-lyrics/{lyrics_id}");
    let pending = post_edit(
        &app,
        &author,
        &edit_path,
        &editor,
        json!({"content": "Revised lyric", "is_main": true}),
        StatusCode::OK,
    )
    .await?;
    let correction_id = assert_submission_response(&pending, lyrics_id)?;
    let rebase = open(Some(correction_id)).await?;
    let first_submission =
        correction_core::latest_submission(conn, correction_id).await?;
    assert_eq!(rebase["submission"]["submission_id"], first_submission.id);
    assert_eq!(
        first_submission.baseline_snapshot,
        editor["baseline_snapshot"]
    );
    assert_eq!(
        first_submission.proposed_snapshot,
        japanese_lyric_snapshot(song_id, "Revised lyric", lyrics_id),
    );
    approve(
        &app,
        &approver,
        correction_id,
        &rebase,
        StatusCode::CONFLICT,
    )
    .await?;
    let correction = correction::Entity::find_by_id(correction_id)
        .one(conn)
        .await?
        .context("the outdated correction still exists")?;
    assert_eq!(correction.status, CorrectionStatus::Pending);
    assert!(correction.handled_at.is_none());
    assert_lyric_state(conn, lyrics_id, "Original lyric", false).await?;

    assert_rebase_editor(&rebase, correction_id, song_id, lyrics_id, main_id);
    let resubmit_path = format!("{edit_path}/correction/{correction_id}");
    post_edit(
        &app,
        &author,
        &resubmit_path,
        &rebase,
        rebase["merge"]["merged"].clone(),
        StatusCode::OK,
    )
    .await?;
    let updated = open(Some(correction_id)).await?;
    assert_eq!(updated["kind"], "Edit");
    assert_eq!(updated["baseline_snapshot"], rebase["baseline_snapshot"]);
    assert_eq!(
        updated["initial"],
        json!({"content": "Revised lyric", "is_main": false}),
    );
    approve(&app, &approver, correction_id, &updated, StatusCode::OK).await?;
    let saved = correction_submission::Entity::find_by_id(first_submission.id)
        .one(conn)
        .await?
        .context("the first submission must still exist after rebase")?;
    assert_eq!(saved, first_submission);
    assert_lyric_state(conn, lyrics_id, "Revised lyric", false).await?;
    assert_lyric_state(conn, main_id, "New main lyric", true).await?;
    Ok(())
}

#[tokio::test]
async fn malformed_or_misaddressed_lyric_baselines_do_not_create_corrections()
-> Result<()> {
    let (state, _images) = test_state().await?;
    let state = ArcAppState::new(Arc::new(state));
    let conn = &state.database;
    let author = MockUser::with_label("lyrics_target_author")
        .insert(conn)
        .await?
        .into();
    let app = lyrics_correction_router(state.clone());
    let song = MockSong::titled("Song with a lyric edit")
        .insert(conn)
        .await?;
    let other_song = MockSong::titled("Song with a different translation")
        .insert(conn)
        .await?;
    let (original_id, translation_id) =
        create_original_lyrics(&app, &author, song.id).await?;
    let other_translation_id = create_lyrics(
        &app,
        &author,
        other_song.id,
        ENGLISH,
        "Other translation",
        false,
    )
    .await?;
    let editor =
        open_editor(&app, &author, "song-lyrics", translation_id, None).await?;

    for other_id in [original_id, other_translation_id] {
        post_edit(
            &app,
            &author,
            &format!("/song-lyrics/{other_id}"),
            &editor,
            json!({"content": "Misaddressed edit", "is_main": true}),
            StatusCode::BAD_REQUEST,
        )
        .await?;
    }
    for (field, value) in [("is_main", json!(false)), ("content", Value::Null)]
    {
        let mut malformed = editor.clone();
        malformed["baseline_snapshot"][field] = value;
        post_edit(
            &app,
            &author,
            &format!("/song-lyrics/{translation_id}"),
            &malformed,
            json!({"content": "Revised translation", "is_main": false}),
            StatusCode::BAD_REQUEST,
        )
        .await?;
    }

    let unexpected = correction::Entity::find()
        .filter(correction::Column::EntityType.eq(EntityType::SongLyrics))
        .filter(correction::Column::EntityId.is_in([
            original_id,
            translation_id,
            other_translation_id,
        ]))
        .filter(correction::Column::Type.eq(CorrectionType::Update))
        .one(conn)
        .await?;
    assert!(unexpected.is_none());
    Ok(())
}
