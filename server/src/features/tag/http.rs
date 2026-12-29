mod input;

use axum::extract::{Path, State};
pub(crate) use input::TagInput;
use tag_repo::mutation::NewTag;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::{find, service};
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::adapter::inbound::rest::{AppRouter, CurrentUser};
use crate::features::correction::{
    CorrectionSubmitResult, CreateCorrectionRequest, NewCorrectionRequest,
    SubmissionConflict, SubmissionError, SubmissionJson,
    SubmissionValidationError, UpdateCorrectionRequest,
};
use crate::shared::http::api_response::Data;

const TAG: &str = "Tag";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_tag))
                .routes(routes!(upsert_tag_correction))
                .routes(routes!(update_tag_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/tag",
    request_body = NewCorrectionRequest<NewTag>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn create_tag(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    SubmissionJson(dto): SubmissionJson<NewCorrectionRequest<input::TagInput>>,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;
    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/tag/{id}",
    request_body = CreateCorrectionRequest<NewTag>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn upsert_tag_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    SubmissionJson(dto): SubmissionJson<
        CreateCorrectionRequest<input::TagInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewTag>(id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/tag/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Tag id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewTag>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
        (status = 409, body = SubmissionConflict),
    ),
)]
async fn update_tag_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    SubmissionJson(dto): SubmissionJson<
        UpdateCorrectionRequest<input::TagInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewTag>(id, correction_id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
