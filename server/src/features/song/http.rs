mod input;

use axum::Json;
use axum::extract::{Path, State};
use axum_extra::extract::WithRejection;
use correction_core::SubmissionRef;
use song_repo::mutation::NewSong;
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

const TAG: &str = "Song";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_song))
                .routes(routes!(update_song))
                .routes(routes!(update_song_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song",
    request_body = NewCorrectionRequest<NewSong>,
    responses(
		(status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn create_song(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    WithRejection(Json(dto), _): WithRejection<
        Json<NewCorrectionRequest<input::SongInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song/{id}",
    request_body = CreateCorrectionRequest<NewSong>,
    responses(
		(status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn update_song(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    WithRejection(Json(dto), _): WithRejection<
        Json<CreateCorrectionRequest<input::SongInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: None,
        data: NewSong::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Song id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewSong>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn update_song_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    WithRejection(Json(dto), _): WithRejection<
        Json<UpdateCorrectionRequest<input::SongInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: Some(SubmissionRef {
            correction_id,
            submission_id: dto.submission_id,
        }),
        data: NewSong::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
