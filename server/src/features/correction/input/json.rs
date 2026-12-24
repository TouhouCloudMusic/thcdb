use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;

use crate::features::correction::SubmissionValidationError;
use crate::shared::http::api_response::Error;

pub(crate) struct SubmissionJson<T>(pub T);

impl<T, S> FromRequest<S> for SubmissionJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(
        req: Request,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(
                error @ (JsonRejection::JsonDataError(_)
                | JsonRejection::JsonSyntaxError(_)),
            ) => {
                let body = Error::from_err_and_code(
                    &error.body_text(),
                    StatusCode::BAD_REQUEST,
                );
                Err(SubmissionValidationError::InvalidInput(body)
                    .into_response())
            }
            Err(error) => Err(error.into_response()),
        }
    }
}
