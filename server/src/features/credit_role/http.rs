mod input;

use axum::extract::{Path, State};
use credit_role_repo::mutation::NewCreditRole;
pub(crate) use input::CreditRoleInput;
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

const TAG: &str = "Credit Role";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_credit_role))
                .routes(routes!(upsert_credit_role_correction))
                .routes(routes!(update_credit_role_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/credit-role",
    request_body = NewCorrectionRequest<NewCreditRole>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn create_credit_role(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    SubmissionJson(input): SubmissionJson<
        NewCorrectionRequest<input::CreditRoleInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(input.into_correction(user)?).await?;
    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/credit-role/{id}",
    request_body = CreateCorrectionRequest<NewCreditRole>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn upsert_credit_role_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    SubmissionJson(dto): SubmissionJson<
        CreateCorrectionRequest<input::CreditRoleInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewCreditRole>(id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/credit-role/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Credit role id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewCreditRole>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
        (status = 409, body = SubmissionConflict),
    ),
)]
async fn update_credit_role_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    SubmissionJson(dto): SubmissionJson<
        UpdateCorrectionRequest<input::CreditRoleInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission =
        dto.try_into_submission::<NewCreditRole>(id, correction_id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
