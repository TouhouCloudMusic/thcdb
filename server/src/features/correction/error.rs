use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use correction_core::PendingCorrectionError;
use domain::validation::ValidationError;
use infra_db::error::MutationError;
use serde::Serialize;
use utoipa::ToSchema;

use crate::infra::database::error::DatabaseError;
use crate::shared::error::{InternalError, PermissionDenied};
use crate::shared::http::api_response::{AppError, Error};

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
pub(crate) enum SubmissionValidationError {
    EmptyProposal(Error),
    DuplicateSubmission(Error),
    InvalidInput(Error),
}

impl IntoResponse for SubmissionValidationError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(self)).into_response()
    }
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
pub(crate) enum SubmissionConflict {
    SubmissionChanged {
        #[serde(flatten)]
        error: Error,
        correction_id: i32,
    },
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub enum SubmissionError {
    #[display("{_0}")]
    #[from]
    Validation(ValidationError),
    #[display("The proposal must change the baseline")]
    EmptyProposal,
    #[display("The proposal and description match the latest submission")]
    DuplicateSubmission,
    #[display("Permission denied")]
    PermissionDenied,
    #[display("Correction not found")]
    NotFound,
    #[display("The correction has a newer submission")]
    SubmissionChanged { correction_id: i32 },
    #[display("{_0}")]
    #[from(InternalError, DatabaseError, infra_db::error::DatabaseError)]
    Internal(InternalError),
}

impl SubmissionError {
    pub(super) fn invalid_baseline() -> Self {
        ValidationError::new("Invalid correction baseline").into()
    }
}

impl From<std::convert::Infallible> for SubmissionError {
    fn from(error: std::convert::Infallible) -> Self {
        match error {}
    }
}

impl From<MutationError> for SubmissionError {
    fn from(source: MutationError) -> Self {
        match source {
            MutationError::Validation(error) => error.into(),
            MutationError::Database(error) => error.into(),
        }
    }
}

impl From<PendingCorrectionError> for SubmissionError {
    fn from(source: PendingCorrectionError) -> Self {
        match source {
            PendingCorrectionError::AlreadyHandled => Self::NotFound,
            PendingCorrectionError::SubmissionChanged { correction_id } => {
                Self::SubmissionChanged { correction_id }
            }
            PendingCorrectionError::Database(source) => source.into(),
        }
    }
}

impl IntoResponse for SubmissionError {
    fn into_response(self) -> Response {
        let bad_request =
            || Error::from_err_and_code(&self, StatusCode::BAD_REQUEST);
        match self {
            SubmissionError::Validation(_) => {
                SubmissionValidationError::InvalidInput(bad_request())
                    .into_response()
            }
            SubmissionError::EmptyProposal => {
                SubmissionValidationError::EmptyProposal(bad_request())
                    .into_response()
            }
            SubmissionError::DuplicateSubmission => {
                SubmissionValidationError::DuplicateSubmission(bad_request())
                    .into_response()
            }
            SubmissionError::PermissionDenied => {
                PermissionDenied.into_response()
            }
            SubmissionError::NotFound => {
                AppError::not_found(self.to_string()).into_response()
            }
            SubmissionError::SubmissionChanged { correction_id } => {
                let status = StatusCode::CONFLICT;
                let body = SubmissionConflict::SubmissionChanged {
                    error: Error::from_err_and_code(&self, status),
                    correction_id,
                };
                (status, Json(body)).into_response()
            }
            SubmissionError::Internal(source) => source.into_response(),
        }
    }
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub(crate) enum ReadError {
    #[display("{_0}")]
    NotFound(#[error(ignore)] &'static str),
    #[display("{_0}")]
    InvalidRequest(#[error(ignore)] &'static str),
    #[display("{_0}")]
    #[from]
    Comment(comment_service::Error),
    #[display("{_0}")]
    #[from(InternalError, DatabaseError, infra_db::error::DatabaseError)]
    Internal(InternalError),
}

impl IntoResponse for ReadError {
    fn into_response(self) -> axum::response::Response {
        match self {
            ReadError::NotFound(message) => {
                AppError::not_found(message).into_response()
            }
            ReadError::InvalidRequest(message) => {
                AppError::bad_request(message).into_response()
            }
            ReadError::Internal(source) => source.into_response(),
            ReadError::Comment(source) => {
                AppError::from(source).into_response()
            }
        }
    }
}

#[cfg(all(test, feature = "integration-test"))]
mod tests {
    use std::sync::Arc;

    use anyhow::Result;
    use axum::Router;
    use infra_testing::MockUser;
    use serde_json::{Value, json};

    use crate::adapter::inbound::rest::state::ArcAppState;
    use crate::features::correction::test_support;
    use crate::features::user::User;
    use crate::features::{artist, correction, label, release, song, tag};
    use crate::infra::integration_test::fixture::{MockArtist, MockSong};
    use crate::infra::integration_test::test_state;

    #[tokio::test]
    async fn blank_fields_invalid_tenures_and_duplicate_artists_return_400()
    -> Result<()> {
        let (state, _images) = test_state().await?;
        let conn = &state.sea_orm_repo.conn;
        let author: User = MockUser::with_label("validation_author")
            .insert(conn)
            .await?
            .into();
        let member = MockArtist::named("Existing member").insert(conn).await?;
        let app: Router = artist::router()
            .merge(song::router())
            .with_state(ArcAppState::new(Arc::new(state)))
            .into();

        for (path, data) in [
            ("/song", json!({"title": " \u{3000}"})),
            (
                "/song",
                json!({"title": "Song", "artists": [
                    {"artist_id": member.id, "credit_name": "\u{0085}"}
                ]}),
            ),
            (
                "/artist",
                json!({
                    "name": "Group",
                    "artist_type": "Multiple",
                    "memberships": [{
                        "artist_id": member.id,
                        "roles": [],
                        "tenure": [{"join_year": 2001, "leave_year": 2000}]
                    }]
                }),
            ),
            (
                "/song",
                json!({"title": "Song", "artists": [
                    {"artist_id": member.id},
                    {"artist_id": member.id, "credit_name": "Another name"}
                ]}),
            ),
        ] {
            test_support::assert_bad_request(
                &app,
                &author,
                path,
                json!({"data": data, "description": ""}),
            )
            .await?;
        }
        Ok(())
    }

    async fn assert_invalid_references(
        app: &Router,
        author: &User,
        entity: &str,
        valid: Value,
        invalid: Vec<Value>,
    ) -> Result<()> {
        let id = test_support::create(app, author, entity, valid).await?;
        let editor =
            test_support::open_editor(app, author, entity, id, None).await?;
        for data in invalid {
            test_support::assert_bad_request(
                app,
                author,
                &format!("/{entity}"),
                json!({"data": data, "description": ""}),
            )
            .await?;
            test_support::assert_bad_request(
                app,
                author,
                &format!("/{entity}/{id}"),
                json!({
                    "data": data, "description": "",
                    "baseline_snapshot": editor["baseline_snapshot"]
                }),
            )
            .await?;
        }
        Ok(())
    }

    #[tokio::test]
    async fn creating_or_editing_rejects_missing_and_duplicate_references()
    -> Result<()> {
        let (state, _images) = test_state().await?;
        let conn = &state.sea_orm_repo.conn;
        let author = MockUser::with_label("reference_author")
            .insert(conn)
            .await?
            .into();
        let artist = MockArtist::named("Contributor").insert(conn).await?;
        let track = MockSong::titled("Track").insert(conn).await?;
        let app = label::router()
            .merge(artist::router())
            .merge(song::router())
            .merge(release::router())
            .merge(tag::router())
            .merge(correction::router())
            .with_state(ArcAppState::new(Arc::new(state)))
            .into();

        let release = |artists: &[i32]| {
            let artists = artists
                .iter()
                .map(|id| json!({"artist_id": id}))
                .collect::<Vec<_>>();
            json!({
                "release_type": "Album", "title": "Album", "artists": [],
                "catalog_nums": [], "credits": [], "discs": [{}],
                "events": [], "localized_titles": [], "links": [],
                "tracks": [{"song_id": track.id, "disc_index": 0, "artists": artists}]
            })
        };
        let target = test_support::create(
            &app,
            &author,
            "tag",
            json!({"name": "Target", "type": "Genre"}),
        )
        .await?;
        let tag = |second_type: &str| {
            json!({
                "name": "Duplicate target", "type": "Genre",
                "relations": [
                    {"related_tag_id": target, "type": "Inherit"},
                    {"related_tag_id": target, "type": second_type}
                ]
            })
        };
        let missing = i32::MAX;
        let duplicate = json!({"language_id": 1, "name": "Translation"});
        for (entity, valid, invalid) in [
            (
                "artist",
                json!({"name": "Artist", "artist_type": "Solo"}),
                vec![json!({
                    "name": "Artist", "artist_type": "Solo",
                    "localized_names": [duplicate, duplicate]
                })],
            ),
            (
                "label",
                json!({"name": "Label"}),
                vec![
                    json!({"name": "Label", "founders": [artist.id, missing]}),
                    json!({"name": "Label", "founders": [artist.id, artist.id]}),
                ],
            ),
            (
                "song",
                json!({"title": "Song"}),
                vec![
                    json!({"title": "Song", "localized_titles": [duplicate, duplicate]}),
                    json!({"title": "Song", "credits": [
                        {"artist_id": artist.id, "role_id": missing}
                    ]}),
                    json!({"title": "Song", "credits": [
                        {"artist_id": artist.id}, {"artist_id": artist.id}
                    ]}),
                ],
            ),
            (
                "tag",
                json!({"name": "Source", "type": "Genre"}),
                vec![tag("Derive"), tag("Inherit")],
            ),
            (
                "release",
                release(&[]),
                vec![
                    release(&[artist.id, missing]),
                    release(&[artist.id, artist.id]),
                ],
            ),
        ] {
            assert_invalid_references(&app, &author, entity, valid, invalid)
                .await?;
        }
        Ok(())
    }
}
