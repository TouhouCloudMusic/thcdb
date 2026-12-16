use std::panic::Location;

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordVerifier, SaltString};
use argon2::{Argon2, PasswordHasher as _};
use infra_error::BoxedError;

#[track_caller]
pub fn hash(s: &str) -> impl Future<Output = Result<String, BoxedError>> {
    let location = Location::caller();
    async move {
        let s = s.to_owned();
        let salt = SaltString::generate(&mut OsRng);
        tokio::task::spawn_blocking(move || {
            Argon2::default()
                .hash_password(s.as_bytes(), &salt)
                .map(|res| res.to_string())
        })
        .await
        .inspect_err(|e| {
            log::error!(
                target: "shared.secret",
                location:% = location,
                error:% = e;
                "hash task failed"
            );
        })
        .map_err(|err| Box::new(err) as BoxedError)?
        .map_err(|e| {
            log::error!(
                target: "shared.secret",
                location:% = location,
                error:% = e;
                "hash failed"
            );
            Box::new(e) as BoxedError
        })
    }
}

#[track_caller]
pub fn verify(
    secret_hash: String,
    bytes: Vec<u8>,
) -> impl Future<Output = Result<bool, BoxedError>> {
    let location = Location::caller();
    async move {
        let verify_result = tokio::task::spawn_blocking(move || {
            let hash = PasswordHash::new(&secret_hash)?;
            Argon2::default().verify_password(&bytes, &hash)
        })
        .await
        .inspect_err(|e| {
            log::error!(
                target: "shared.secret",
                location:% = location,
                error:% = e;
                "verify task failed"
            );
        })
        .map_err(|err| Box::new(err) as BoxedError)?;

        match verify_result {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(other) => {
                log::error!(
                    target: "shared.secret",
                    location:% = location,
                    error:% = other;
                    "verify failed"
                );
                Err(Box::new(other) as BoxedError)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BoxedError, hash, verify};

    #[tokio::test]
    async fn verify_returns_true_if_matches() -> Result<(), BoxedError> {
        let plaintext = "Password123123!";
        let hashed = hash(plaintext).await?;

        let is_valid = verify(hashed, plaintext.as_bytes().to_vec()).await?;

        assert!(is_valid);
        Ok(())
    }

    #[tokio::test]
    async fn verify_returns_false_for_non_matching_secret()
    -> Result<(), BoxedError> {
        let hashed = hash("Password123123!").await?;

        let is_valid = verify(hashed, b"wrong-password".to_vec()).await?;

        assert!(!is_valid);
        Ok(())
    }

    #[tokio::test]
    async fn verify_returns_error_for_invalid_hash() {
        let result =
            verify("invalid-hash".to_string(), b"Password123123!".to_vec())
                .await;

        assert!(result.is_err());
    }
}
