use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use serde::de::DeserializeOwned;

use crate::shared::http::api_response::AppError;

#[derive(derive_more::From)]
pub(crate) struct BadRequestOnJsonDataError(JsonRejection);

impl IntoResponse for BadRequestOnJsonDataError {
    fn into_response(self) -> Response {
        match self.0 {
            JsonRejection::JsonDataError(error) => {
                AppError::bad_request(error.body_text()).into_response()
            }
            error => error.into_response(),
        }
    }
}

pub struct MaybeJson<T>(pub Option<T>);

impl<T, S> FromRequest<S> for MaybeJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = JsonRejection;

    async fn from_request(
        req: Request,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let bytes = Bytes::from_request(req, state).await?;

        if bytes.is_empty() {
            return Ok(Self(None));
        }

        Json::from_bytes(&bytes).map(|Json(v)| Self(Some(v)))
    }
}
