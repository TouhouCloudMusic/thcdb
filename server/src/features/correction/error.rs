use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use correction_core::PendingCorrectionError;
use correction_core::catalog::CorrectionEditReferences;
use domain::validation::ValidationError;
use infra_db::error::MutationError;
use serde::Serialize;
use utoipa::ToSchema;

use super::edit::CorrectionEditData;
use crate::infra::database::error::DatabaseError;
use crate::shared::error::{InternalError, PermissionDenied};
use crate::shared::http::api_response::{AppError, Error};

#[cfg(all(test, feature = "integration-test"))]
mod tests;

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
pub(crate) enum SubmissionValidationError {
    EmptyProposal(Error),
    DuplicateSubmission(Error),
    InvalidInput(Error),
    InvalidReferences {
        references: Box<CorrectionEditReferences>,
    },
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
    PublishedChanged {
        #[serde(flatten)]
        error: Error,
        correction_id: i32,
        edit: Box<CorrectionEditData>,
    },
}

const PUBLISHED_CHANGED: &str = "The published entity has changed";

#[derive(
    derive_more::Debug,
    derive_more::Display,
    derive_more::Error,
    derive_more::From,
)]
pub enum SubmissionError {
    #[display("{_0}")]
    #[from]
    Validation(ValidationError),
    #[display("The proposal contains invalid references")]
    InvalidReferences {
        #[debug(ignore)]
        references: Box<CorrectionEditReferences>,
    },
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
    #[display("{PUBLISHED_CHANGED}")]
    PublishedChanged {
        correction_id: i32,
        #[debug(ignore)]
        edit: Box<CorrectionEditData>,
    },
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
            SubmissionError::InvalidReferences { references } => {
                SubmissionValidationError::InvalidReferences { references }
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
            SubmissionError::PublishedChanged {
                correction_id,
                edit,
            } => {
                let status = StatusCode::CONFLICT;
                let body = SubmissionConflict::PublishedChanged {
                    error: Error::from_err_and_code(PUBLISHED_CHANGED, status),
                    correction_id,
                    edit,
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
