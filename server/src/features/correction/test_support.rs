use std::fmt::Write as _;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use correction_core::SubmissionRef;
use entity::enums::CorrectionStatus;
use entity::{correction, user_role};
use infra_db::{DatabaseConnection, DatabaseTransaction};
use infra_testing::MockUser;
use sea_orm::ActiveValue::Set;
use sea_orm::{ConnectionTrait, EntityTrait, Statement};
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};
use tower::ServiceExt;

use crate::adapter::inbound::rest::CurrentUser;
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::auth::UserRoleEnum;
use crate::features::correction::{ModerationError, service};
use crate::features::user::User;

pub(crate) async fn request(
    app: &Router,
    request: Request<Body>,
) -> Result<Value> {
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let body = to_bytes(response.into_body(), 64 * 1024).await?;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    Ok(serde_json::from_slice::<Value>(&body)?["data"].take())
}

pub(crate) async fn create(
    app: &Router,
    user: &User,
    entity: &str,
    data: Value,
) -> Result<i32> {
    let data = post(
        app,
        user,
        &format!("/{entity}"),
        json!({"description": "", "data": data}),
    )
    .await?;
    Ok(serde_json::from_value(data["entity_id"].clone())?)
}

pub(crate) async fn open_editor(
    app: &Router,
    user: &User,
    entity: &str,
    entity_id: i32,
    correction_id: Option<i32>,
) -> Result<Value> {
    let mut editor_path = format!("/correction/edit/{entity}/{entity_id}");
    if let Some(id) = correction_id {
        write!(editor_path, "?correction_id={id}")?;
    }

    request(
        app,
        Request::get(editor_path)
            .extension(CurrentUser(user.clone()))
            .body(Body::empty())?,
    )
    .await
}

pub(crate) async fn submit_edit(
    app: &Router,
    user: &User,
    entity: &str,
    entity_id: i32,
    correction_id: Option<i32>,
    data: Value,
) -> Result<i32> {
    let editor =
        open_editor(app, user, entity, entity_id, correction_id).await?;
    let mut submit_path = format!("/{entity}/{entity_id}");
    let mut body = json!({
        "data": data,
        "description": "",
        "baseline_snapshot": editor["baseline_snapshot"],
    });
    if let Some(id) = correction_id {
        write!(submit_path, "/correction/{id}")?;
        body["submission_id"] = editor["submission"]["submission_id"].clone();
    }
    let response = post(app, user, &submit_path, body).await?;
    assert_eq!(response["entity_id"], entity_id);
    Ok(serde_json::from_value(response["correction_id"].clone())?)
}

pub(crate) async fn post(
    app: &Router,
    user: &User,
    path: &str,
    data: Value,
) -> Result<Value> {
    request(
        app,
        Request::post(path)
            .extension(CurrentUser(user.clone()))
            .header("content-type", "application/json")
            .body(Body::from(data.to_string()))?,
    )
    .await
}

pub(crate) async fn assert_bad_request(
    app: &Router,
    author: &User,
    path: &str,
    body: Value,
) -> Result<Value> {
    let request = Request::post(path)
        .extension(CurrentUser(author.clone()))
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))?;
    let response = app.clone().oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path} {body}");
    let body = to_bytes(response.into_body(), 64 * 1024).await?;
    Ok(serde_json::from_slice(&body)?)
}

pub(super) async fn grant_moderation(
    conn: &impl ConnectionTrait,
    user: &User,
) -> Result<()> {
    user_role::Entity::insert(user_role::ActiveModel {
        user_id: Set(user.id),
        role_id: Set(UserRoleEnum::Moderator.into()),
    })
    .exec(conn)
    .await?;
    Ok(())
}

pub(crate) async fn moderator(
    conn: &impl ConnectionTrait,
    label: &str,
) -> Result<User> {
    let user = MockUser::with_label(label).insert(conn).await?.into();
    grant_moderation(conn, &user).await?;
    Ok(user)
}

pub(crate) async fn latest_submission_ref(
    db: &impl ConnectionTrait,
    correction_id: i32,
) -> Result<SubmissionRef> {
    let latest = correction_core::latest_submission(db, correction_id).await?;
    Ok(SubmissionRef {
        correction_id,
        submission_id: latest.id,
    })
}

pub(crate) async fn approve_latest(
    state: &ArcAppState,
    correction_id: i32,
    approver: User,
) -> Result<()> {
    let repo = &state.sea_orm_repo;
    let target = latest_submission_ref(&repo.conn, correction_id).await?;
    service::approve_submission(
        repo,
        state.user_events.clone(),
        target,
        approver,
    )
    .await?;
    Ok(())
}

pub(super) async fn wait_for_waiter(
    conn: &DatabaseConnection,
    tx: &DatabaseTransaction,
) -> Result<()> {
    let blocking_pid: i32 = tx
        .query_one(Statement::from_string(
            tx.get_database_backend(),
            "SELECT pg_backend_pid()",
        ))
        .await?
        .context("the blocking transaction should have a backend PID")?
        .try_get_by_index(0)?;
    let statement = Statement::from_sql_and_values(
        conn.get_database_backend(),
        "SELECT 1 FROM pg_stat_activity WHERE $1 = ANY(pg_blocking_pids(pid)) LIMIT 1",
        [blocking_pid.into()],
    );
    while conn.query_one(statement.clone()).await?.is_none() {
        sleep(Duration::from_millis(10)).await;
    }
    Ok(())
}

pub(crate) async fn approve_after_waiting(
    state: &ArcAppState,
    approver: User,
    first_id: i32,
    waiting_id: i32,
) -> Result<Result<(), ModerationError>> {
    let repo = &state.sea_orm_repo;
    let conn = &repo.conn;
    let first = repo.begin_tx().await?;
    correction_core::approve(
        first.conn(),
        latest_submission_ref(conn, first_id).await?,
        approver.id,
    )
    .await?;

    let approval = Box::pin(service::approve_submission(
        repo,
        state.user_events.clone(),
        latest_submission_ref(conn, waiting_id).await?,
        approver,
    ));
    let commit = async {
        wait_for_waiter(conn, first.conn()).await?;
        first.commit().await?;
        Ok::<_, anyhow::Error>(())
    };
    let (result, committed) = timeout(Duration::from_secs(10), async {
        tokio::join!(approval, commit)
    })
    .await
    .context("approval should wait for the competing edit")?;
    committed?;
    Ok(result)
}

pub(crate) async fn approval_conflict_after_waiting(
    state: &ArcAppState,
    approver: User,
    first_id: i32,
    waiting_id: i32,
) -> Result<ModerationError> {
    let result =
        approve_after_waiting(state, approver, first_id, waiting_id).await?;
    let conn = &state.sea_orm_repo.conn;
    let error = result.err().context("the waiting approval should fail")?;
    let waiting = correction::Entity::find_by_id(waiting_id)
        .one(conn)
        .await?
        .context("the conflicting correction should still exist")?;
    assert_eq!(waiting.status, CorrectionStatus::Pending);
    Ok(error)
}
