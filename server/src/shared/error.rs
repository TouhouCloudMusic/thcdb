use crate::shared::types::BoxedError;

#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("Internal server error")]
pub struct InternalError(#[error(source)] pub BoxedError);

impl InternalError {
    pub fn new(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self(Box::new(source))
    }
}

#[derive(Debug, Clone, Copy, derive_more::Display, derive_more::Error)]
#[display("Permission denied")]
pub struct PermissionDenied;

#[derive(Debug, Clone, derive_more::Display, derive_more::Error)]
#[display("{message}")]
pub struct InvalidInput {
    message: String,
}

impl InvalidInput {
    pub fn new(message: &impl ToString) -> Self {
        let message = message.to_string();
        Self { message }
    }
}
