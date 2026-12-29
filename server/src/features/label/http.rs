mod input;

use axum::extract::{Path, State};
pub(crate) use input::LabelInput;
use label_repo::mutation::NewLabel;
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

const TAG: &str = "Label";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_label))
                .routes(routes!(upsert_label_correction))
                .routes(routes!(update_label_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/label",
    request_body = NewCorrectionRequest<NewLabel>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn create_label(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    SubmissionJson(dto): SubmissionJson<
        NewCorrectionRequest<input::LabelInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;
    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/label/{id}",
    request_body = CreateCorrectionRequest<NewLabel>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn upsert_label_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    SubmissionJson(dto): SubmissionJson<
        CreateCorrectionRequest<input::LabelInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewLabel>(id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/label/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Label id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewLabel>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
        (status = 409, body = SubmissionConflict),
    ),
)]
async fn update_label_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    SubmissionJson(dto): SubmissionJson<
        UpdateCorrectionRequest<input::LabelInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewLabel>(id, correction_id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
