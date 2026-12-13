use axum::extract::{Path, Query, State};
use correction_core::{ModerationError, SubmissionRef};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::adapter::inbound::rest::{AppRouter, CurrentUser};
use crate::features::correction::model::CorrectionDecision;
use crate::features::correction::service;
use crate::shared::error::{InternalError, PermissionDenied};
use crate::shared::http::api_response::{AppError, Message};

impl From<ModerationError> for AppError {
    fn from(source: ModerationError) -> Self {
        match source {
            ModerationError::NotFound => Self::not_found(source.to_string()),
            ModerationError::PermissionDenied => PermissionDenied.into(),
            ModerationError::Conflict(conflict) => {
                Self::conflict(conflict.to_string())
            }
            ModerationError::Internal(cause) => InternalError(cause).into(),
        }
    }
}

#[derive(IntoParams, Deserialize)]
struct CorrectionModerationQuery {
    decision: CorrectionDecision,
    submission_id: i64,
}

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_private(|r| r.routes(routes!(moderate_correction)))
        .finish()
}

#[utoipa::path(
    post,
    tag = "Correction",
    path = "/correction/{id}",
    params(
        CorrectionModerationQuery
    ),
    responses(
        (status = 200, body = Message),
        (status = 403),
        (status = 409),
    ),
)]
async fn moderate_correction(
    CurrentUser(user): CurrentUser,
    Path(id): Path<i32>,
    Query(query): Query<CorrectionModerationQuery>,
    State(app_state): State<ArcAppState>,
) -> Result<Message, AppError> {
    let target = SubmissionRef {
        correction_id: id,
        submission_id: query.submission_id,
    };
    match query.decision {
        CorrectionDecision::Approve => {
            service::approve_submission(
                &app_state.sea_orm_repo,
                app_state.user_events.clone(),
                target,
                user,
            )
            .await?;
        }
        CorrectionDecision::Close => {
            service::close_submission(
                &app_state.sea_orm_repo,
                app_state.user_events.clone(),
                target,
                user,
            )
            .await?;
        }
    }

    Ok(Message::ok())
}
