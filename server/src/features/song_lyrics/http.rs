mod input;

use axum::extract::{Path, State};
use song_lyrics_repo::mutation::{NewSongLyrics, NewSongLyricsEdit};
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

#[cfg(all(test, feature = "integration-test"))]
mod integration_tests;

const TAG: &str = "Song Lyrics";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_song_lyrics))
                .routes(routes!(update_song_lyrics))
                .routes(routes!(update_song_lyrics_pending_correction))
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song-lyrics",
    request_body = NewCorrectionRequest<NewSongLyrics>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn create_song_lyrics(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    SubmissionJson(dto): SubmissionJson<
        NewCorrectionRequest<input::SongLyricsInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song-lyrics/{id}",
    request_body = CreateCorrectionRequest<NewSongLyricsEdit>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
    ),
)]
async fn update_song_lyrics(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(lyrics_id): Path<i32>,
    SubmissionJson(dto): SubmissionJson<
        CreateCorrectionRequest<input::EditSongLyricsInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = dto.try_into_submission::<NewSongLyricsEdit>(lyrics_id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/song-lyrics/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Song lyrics id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewSongLyricsEdit>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
        (status = 400, body = SubmissionValidationError),
        (status = 409, body = SubmissionConflict),
    ),
)]
async fn update_song_lyrics_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((lyrics_id, correction_id)): Path<(i32, i32)>,
    SubmissionJson(dto): SubmissionJson<
        UpdateCorrectionRequest<input::EditSongLyricsInput>,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission =
        dto.try_into_submission::<NewSongLyricsEdit>(lyrics_id, correction_id)?;
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}
