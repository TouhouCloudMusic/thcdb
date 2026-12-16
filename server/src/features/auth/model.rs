use std::borrow::Cow;

use auth_service::credentials::{
    ValidateCredsError, validate_password, validate_username,
};
use auth_service::secret;
use derive_more::{Display, Error as DeriveError};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::error::InternalError;

pub const VERIFICATION_CODE_EXPIRES_MINUTES: i64 = 10;
pub const VERIFICATION_CODE_RESEND_COOLDOWN_SECONDS: i64 = 60;
pub const SIGNUP_EXPIRES_HOURS: i64 = 24;

#[derive(Debug, Display, DeriveError)]
pub enum AuthnError {
    #[display("Incorrect username or password")]
    AuthenticationFailed,
    #[display("{_0}")]
    Internal(#[error(source)] InternalError),
}

impl AuthnError {
    pub const fn authentication_failed() -> Self {
        Self::AuthenticationFailed
    }
}

impl From<InternalError> for AuthnError {
    fn from(source: InternalError) -> Self {
        Self::Internal(source)
    }
}

#[derive(Clone, Deserialize, ToSchema)]
pub struct SignUpRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Serialize, ToSchema)]
pub struct SignUpResponse {
    pub verification_code_expires_minutes: i64,
    pub resend_cooldown_seconds: i64,
    pub signup_expires_hours: i64,
}

impl Default for SignUpResponse {
    fn default() -> Self {
        Self {
            verification_code_expires_minutes:
                VERIFICATION_CODE_EXPIRES_MINUTES,
            resend_cooldown_seconds: VERIFICATION_CODE_RESEND_COOLDOWN_SECONDS,
            signup_expires_hours: SIGNUP_EXPIRES_HOURS,
        }
    }
}

#[derive(Clone, Deserialize, ToSchema)]
pub struct VerifyEmailRequest {
    pub email: String,
    pub code: String,
}

#[derive(Clone, Deserialize, ToSchema)]
pub struct ResendVerificationEmailRequest {
    pub email: String,
}

#[derive(Clone, Serialize, ToSchema)]
pub struct ResendVerificationEmailResponse {
    pub verification_code_expires_minutes: i64,
    pub resend_cooldown_seconds: i64,
}

impl Default for ResendVerificationEmailResponse {
    fn default() -> Self {
        Self {
            verification_code_expires_minutes:
                VERIFICATION_CODE_EXPIRES_MINUTES,
            resend_cooldown_seconds: VERIFICATION_CODE_RESEND_COOLDOWN_SECONDS,
        }
    }
}

#[derive(Clone, Deserialize, ToSchema)]
pub struct AuthCredential {
    pub username: String,
    pub password: String,
    #[serde(skip)]
    hash: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Display)]
#[display("{_0}")]
pub struct HashedPassword<'a>(Cow<'a, str>);

impl HashedPassword<'_> {
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl<'a> From<HashedPassword<'a>> for String {
    fn from(value: HashedPassword<'a>) -> Self {
        value.0.into_owned()
    }
}

impl AuthCredential {
    pub fn try_new(
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<Self, ValidateCredsError> {
        let username = username.into();
        let password = password.into();
        validate_username(&username)?;
        validate_password(&password)?;
        Ok(Self {
            username,
            password,
            hash: None,
        })
    }

    pub fn from_sign_in(
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
            hash: None,
        }
    }

    pub fn validate(&self) -> Result<(), ValidateCredsError> {
        validate_username(&self.username)?;
        validate_password(&self.password)?;

        Ok(())
    }

    pub async fn password_hash(
        &mut self,
    ) -> Result<HashedPassword<'_>, InternalError> {
        if self.hash.is_none() {
            self.hash = Some(
                secret::hash(&self.password).await.map_err(InternalError)?,
            );
        }

        let hash = self.hash.as_deref().expect("hash set above; qed");

        Ok(HashedPassword(Cow::Borrowed(hash)))
    }

    pub async fn verify_credentials(
        &self,
        hash: Option<&str>,
    ) -> Result<(), AuthnError> {
        let password_hash = match hash {
            Some(hash) => hash.to_owned(),
            None => secret::hash("dummy_password")
                .await
                .map_err(InternalError)?,
        };

        verify_password(password_hash, &self.password).await
    }
}

/// Return `[Err(AuthnError::AuthenticationFailed)]` if password is incorrect
/// otherwise return `Ok(())`
async fn verify_password(
    password_hash: String,
    input: &str,
) -> Result<(), AuthnError> {
    let bytes = input.as_bytes().to_owned();
    if secret::verify(password_hash, bytes)
        .await
        .map_err(InternalError)?
    {
        Ok(())
    } else {
        Err(AuthnError::authentication_failed())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn verify_password() {
        let password = "Password123123!";
        let hash = secret::hash(password).await.unwrap();

        let res = super::verify_password(hash, password).await.is_ok();

        assert!(res);
    }

    #[tokio::test]
    async fn verify_credentials() {
        let pwd = "Password123123!".to_string();
        let res = AuthCredential {
            username: "Alice".to_string(),
            password: pwd.clone(),
            hash: None,
        }
        .verify_credentials(Some(&secret::hash(&pwd).await.unwrap()))
        .await
        .is_ok();

        assert!(res);
    }

    #[tokio::test]
    async fn verify_credentials_fail() {
        let pwd = "Password123123!".to_string();
        let res = AuthCredential {
            username: "Alice".to_string(),
            password: pwd.clone(),
            hash: None,
        }
        .verify_credentials(None)
        .await
        .is_err();

        assert!(res);
    }

    #[tokio::test]
    async fn sign_in_allows_weak_password() {
        let password = "Password123!";
        let hash = secret::hash(password).await.unwrap();

        let creds = AuthCredential::from_sign_in("Alice", password);
        let res = creds.verify_credentials(Some(&hash)).await.is_ok();

        assert!(res);
    }
}
