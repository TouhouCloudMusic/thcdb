mod input;

use axum::Json;
use axum::extract::{Path, State};
use axum_extra::extract::WithRejection;
use correction_core::SubmissionRef;
use credit_role_repo::mutation::NewCreditRole;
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
    ),
)]
async fn create_credit_role(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    WithRejection(Json(input), _): WithRejection<
        Json<NewCorrectionRequest<input::CreditRoleInput>>,
        BadRequestOnJsonDataError,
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
    ),
)]
async fn upsert_credit_role_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    WithRejection(Json(dto), _): WithRejection<
        Json<CreateCorrectionRequest<input::CreditRoleInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: None,
        data: NewCreditRole::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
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
    ),
)]
async fn update_credit_role_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    WithRejection(Json(dto), _): WithRejection<
        Json<UpdateCorrectionRequest<input::CreditRoleInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: Some(SubmissionRef {
            correction_id,
            submission_id: dto.submission_id,
        }),
        data: NewCreditRole::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
