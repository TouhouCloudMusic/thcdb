mod input;

use axum::Json;
use axum::extract::{Path, State};
use axum_extra::extract::WithRejection;
use correction_core::SubmissionRef;
use event_repo::mutation::NewEvent;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::{find, service};
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::adapter::inbound::rest::{
    AppRouter, BadRequestOnJsonDataError, CurrentUser,
};
use crate::features::correction::{
    CorrectionSubmitResult, CreateCorrectionRequest, NewCorrectionRequest,
    Submission, SubmissionError, UpdateCorrectionRequest,
};
use crate::shared::http::api_response::Data;

const TAG: &str = "Event";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_event))
                .routes(routes!(upsert_event_correction))
                .routes(routes!(update_event_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/event",
    request_body = NewCorrectionRequest<NewEvent>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn create_event(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    WithRejection(Json(dto), _): WithRejection<
        Json<NewCorrectionRequest<input::EventInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/event/{id}",
    request_body = CreateCorrectionRequest<NewEvent>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn upsert_event_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    WithRejection(Json(dto), _): WithRejection<
        Json<CreateCorrectionRequest<input::EventInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: None,
        data: NewEvent::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/event/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Event id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewEvent>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn update_event_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    WithRejection(Json(dto), _): WithRejection<
        Json<UpdateCorrectionRequest<input::EventInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: Some(SubmissionRef {
            correction_id,
            submission_id: dto.submission_id,
        }),
        data: NewEvent::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
