use entity::user_role;
use fred::prelude::Pool;
use infra_db::DatabaseConnection;
use sea_orm::ActiveValue::Set;
use sea_orm::EntityTrait;
use snafu::{FromString, OptionExt, ResultExt, Whatever, ensure_whatever};

use super::{
    AuthCredential, Email, Service, UserRoleEnum, repo, validate_password,
};
use crate::features::user::{NewUser, User};
use crate::shared::error::InternalError;
use crate::shared::secret;

#[cfg(all(test, feature = "integration-test"))]
mod tests;

pub(crate) async fn create(
    db: &DatabaseConnection,
    username: String,
    email: Email,
    password: String,
) -> Result<i32, Whatever> {
    let mut credentials = AuthCredential::try_new(username, password)
        .map_err(|err| Whatever::without_source(err.to_string()))?;
    let password = credentials
        .password_hash()
        .await
        .whatever_context("Failed to hash password")?
        .into();

    let tx = db
        .begin()
        .await
        .whatever_context("Failed to begin admin creation")?;
    let user = repo::create_user(
        &tx,
        NewUser {
            name: credentials.username,
            email: email.as_str().to_owned(),
            email_verified: true,
            password,
        },
    )
    .await
    .map_err(|err| {
        if err.is_unique_violation() {
            Whatever::without_source("Username or email already in use".into())
        } else {
            Whatever::without_source("Failed to create admin account".into())
        }
    })?;
    user_role::Entity::insert(user_role::ActiveModel {
        user_id: Set(user.id),
        role_id: Set(UserRoleEnum::Admin.into()),
    })
    .exec(&tx)
    .await
    .whatever_context("Failed to assign admin role")?;
    tx.commit()
        .await
        .whatever_context("Failed to commit admin creation")?;

    Ok(user.id)
}

pub(crate) async fn find_admin(
    db: &DatabaseConnection,
    user_id: i32,
) -> Result<User, Whatever> {
    let user = repo::find_by_id(db, user_id)
        .await
        .whatever_context("Failed to load user")?
        .whatever_context("User not found")?;
    ensure_whatever!(
        user.roles
            .iter()
            .any(|role| UserRoleEnum::from(role) == UserRoleEnum::Admin),
        "User is not an admin"
    );
    Ok(user)
}

/// Revokes pending reset credentials before updating the administrator's password.
/// A web request that already consumed its reset token can still change the password.
pub(crate) async fn reset_password(
    db: &DatabaseConnection,
    redis_pool: &Pool,
    admin: &User,
    password: String,
) -> Result<(), Whatever> {
    validate_password(&password)
        .map_err(|err| Whatever::without_source(err.to_string()))?;
    let password_hash = secret::hash(&password)
        .await
        .map_err(InternalError)
        .whatever_context("Failed to hash password")?;

    let revoked = Service::revoke_password_reset(redis_pool, admin.id)
        .await
        .whatever_context("Failed to revoke password reset credentials")?;
    ensure_whatever!(
        revoked,
        "Password reset state changed. Retry the command."
    );

    repo::set_password(db, admin.id, password_hash)
        .await
        .map_err(|_| {
            Whatever::without_source("Failed to set admin password".into())
        })
}
