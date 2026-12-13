mod input;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::WithRejection;
use axum_typed_multipart::{FieldData, TryFromMultipart, TypedMultipart};
use constants::REQUEST_BODY_MAX_SIZE;
use correction_core::SubmissionRef;
use release_repo::mutation::NewRelease;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::{find, service};
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::adapter::inbound::rest::{
    AppRouter, BadRequestOnJsonDataError, CurrentUser,
};
use crate::features::correction::{
    CorrectionSubmitResult, CreateCorrectionRequest, NewCorrectionRequest,
    Submission, SubmissionError, UpdateCorrectionRequest,
};
use crate::features::image_metadata::CurrentImageMetadata;
use crate::features::image_queue::description::SubmissionDescription;
use crate::features::release_image::{self, ReleaseCoverArtInput};
use crate::shared::http::api_response::{AppError, Data};

const TAG: &str = "Release";

pub fn router() -> OpenApiRouter<ArcAppState> {
    let upload_routes = OpenApiRouter::new()
        .routes(routes!(upload_release_cover_art))
        .route_layer(DefaultBodyLimit::max(REQUEST_BODY_MAX_SIZE));

    let private = AppRouter::new()
        .with_private(|r| {
            r.routes(routes!(create_release))
                .routes(routes!(update_release))
                .routes(routes!(update_release_pending_correction))
                .routes(routes!(get_release_cover_art_metadata))
                .merge(upload_routes)
        })
        .finish();

    OpenApiRouter::new().merge(find::router()).merge(private)
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/release",
    request_body = NewCorrectionRequest<NewRelease>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn create_release(
    CurrentUser(user): CurrentUser,
    State(service): State<service::Service>,
    WithRejection(Json(dto), _): WithRejection<
        Json<NewCorrectionRequest<input::ReleaseInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let result = service.create(dto.into_correction(user)?).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/release/{id}",
    request_body = CreateCorrectionRequest<NewRelease>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn update_release(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path(id): Path<i32>,
    WithRejection(Json(dto), _): WithRejection<
        Json<CreateCorrectionRequest<input::ReleaseInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: None,
        data: NewRelease::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/release/{id}/correction/{correction_id}",
    params(
        ("id" = i32, Path, description = "Release id"),
        ("correction_id" = i32, Path, description = "Pending correction id"),
    ),
    request_body = UpdateCorrectionRequest<NewRelease>,
    responses(
        (status = 200, body = Data<CorrectionSubmitResult>),
    ),
)]
async fn update_release_pending_correction(
    CurrentUser(user): CurrentUser,
    State(app): State<ArcAppState>,
    Path((id, correction_id)): Path<(i32, i32)>,
    WithRejection(Json(dto), _): WithRejection<
        Json<UpdateCorrectionRequest<input::ReleaseInput>>,
        BadRequestOnJsonDataError,
    >,
) -> Result<Data<CorrectionSubmitResult>, SubmissionError> {
    let submission = Submission {
        entity_id: id,
        target: Some(SubmissionRef {
            correction_id,
            submission_id: dto.submission_id,
        }),
        data: NewRelease::try_from(dto.data)?,
        description: dto.description,
        baseline_snapshot: dto.baseline_snapshot,
    };
    let result = submission.submit(&app, user).await?;

    Ok(Data::from(result))
}

#[utoipa::path(
    get,
    tag = TAG,
    path = "/release/{id}/cover-art",
    responses(
        (status = 200, body = Data<Option<CurrentImageMetadata>>),
    )
)]
async fn get_release_cover_art_metadata(
    CurrentUser(_user): CurrentUser,
    State(service): State<state::ReleaseImageService>,
    Path(id): Path<i32>,
) -> Result<Data<Option<CurrentImageMetadata>>, release_image::Error> {
    let metadata = service.get_cover_art_metadata(id).await?;
    Ok(Data::from(metadata))
}

#[derive(Debug, ToSchema, TryFromMultipart)]
pub struct ReleaseCoverArtFormData {
    #[form_data(field_name = "data", limit = "10MiB")]
    #[schema(
        rename = "data",
        value_type = String,
        format = Binary,
        maximum = 10485760, // 10 MiB
        minimum = 1024    // 1 KiB
    )]
    pub file: FieldData<Bytes>,
    pub description: String,
}

#[utoipa::path(
    post,
    tag = TAG,
    path = "/release/{id}/cover-art",
    request_body(
        content_type = "multipart/form-data",
        content = ReleaseCoverArtFormData,
    ),
    responses(
        (status = 200, body = Data<i32>),
    )
)]
async fn upload_release_cover_art(
    CurrentUser(user): CurrentUser,
    State(service): State<state::ReleaseImageService>,
    Path(id): Path<i32>,
    TypedMultipart(form): TypedMultipart<ReleaseCoverArtFormData>,
) -> Response {
    let description = match SubmissionDescription::try_from(form.description) {
        Ok(description) => description,
        Err(err) => {
            return AppError::bad_request(err.to_string()).into_response();
        }
    };

    let dto = ReleaseCoverArtInput {
        bytes: form.file.contents,
        user,
        release_id: id,
        description,
    };
    service
        .upload_cover_art(dto)
        .await
        .map(Data::from)
        .into_response()
}
