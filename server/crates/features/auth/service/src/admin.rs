use auth_core::user_role::UserRoleEnum;
use derive_more::{Display, Error, From};
use domain::email::Email;
use entity::{user, user_role};
use fred::prelude::Pool;
use infra_db::DatabaseConnection;
use infra_db::error::DatabaseError;
use infra_error::BoxedError;
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ColumnTrait, Condition, DbErr, EntityTrait, JoinType, QuerySelect,
    RelationTrait,
};

use crate::credentials::{
    ValidateCredsError, validate_password, validate_username,
};
use crate::repo::NewUser;
use crate::{password_reset, repo, secret};

#[derive(Debug, Display, Error, From)]
pub enum AdminError {
    #[display("{_0}")]
    #[from]
    Validate(#[error(source)] ValidateCredsError),
    #[display("Failed to hash password")]
    Hash(#[error(source)] BoxedError),
    #[display("Failed to begin admin creation")]
    Begin(#[error(source)] DbErr),
    #[display("Username or email already in use")]
    AlreadyExists,
    #[display("Failed to create admin account")]
    Create(#[error(source)] DatabaseError),
    #[display("Failed to assign admin role")]
    AssignRole(#[error(source)] DbErr),
    #[display("Failed to commit admin creation")]
    Commit(#[error(source)] DbErr),
    #[display("Failed to load user")]
    Load(#[error(source)] DbErr),
    #[display("User not found")]
    NotFound,
    #[display("User is not an admin")]
    NotAdmin,
    #[display("Failed to revoke password reset credentials")]
    Revoke(#[error(source)] BoxedError),
    #[display("Password reset state changed. Retry the command.")]
    ResetStateChanged,
    #[display("Failed to set admin password")]
    SetPassword(#[error(source)] DatabaseError),
}

pub async fn create(
    db: &DatabaseConnection,
    username: String,
    email: Email,
    password: &str,
) -> Result<i32, AdminError> {
    validate_username(&username)?;
    validate_password(password)?;
    let password = secret::hash(password).await.map_err(AdminError::Hash)?;

    let tx = db.begin().await.map_err(AdminError::Begin)?;
    let user = repo::create_user(
        &tx,
        NewUser {
            name: username,
            email: email.as_str().to_owned(),
            email_verified: true,
            password,
        },
    )
    .await
    .map_err(|err| {
        if err.is_unique_violation() {
            AdminError::AlreadyExists
        } else {
            AdminError::Create(err)
        }
    })?;
    user_role::Entity::insert(user_role::ActiveModel {
        user_id: Set(user.id),
        role_id: Set(UserRoleEnum::Admin.into()),
    })
    .exec(&tx)
    .await
    .map_err(AdminError::AssignRole)?;
    tx.commit().await.map_err(AdminError::Commit)?;

    Ok(user.id)
}

pub struct Admin {
    id: i32,
    pub name: String,
    pub email: String,
}

pub async fn find_admin(
    db: &DatabaseConnection,
    user_id: i32,
) -> Result<Admin, AdminError> {
    let (name, email, role_id) = user::Entity::find_by_id(user_id)
        .select_only()
        .columns([user::Column::Name, user::Column::Email])
        .column(user_role::Column::RoleId)
        .join(
            JoinType::LeftJoin,
            user::Relation::UserRole.def().on_condition(|_, _| {
                Condition::all().add(
                    user_role::Column::RoleId
                        .eq(i32::from(UserRoleEnum::Admin)),
                )
            }),
        )
        .into_tuple::<(String, String, Option<i32>)>()
        .one(db)
        .await
        .map_err(AdminError::Load)?
        .ok_or(AdminError::NotFound)?;
    if role_id.is_none() {
        return Err(AdminError::NotAdmin);
    }
    Ok(Admin {
        id: user_id,
        name,
        email,
    })
}

/// Revokes pending reset credentials before updating the administrator's password.
/// A web request that already consumed its reset token can still change the password.
pub async fn reset_password(
    db: &DatabaseConnection,
    redis_pool: &Pool,
    admin: &Admin,
    password: &str,
) -> Result<(), AdminError> {
    validate_password(password)?;
    let password_hash =
        secret::hash(password).await.map_err(AdminError::Hash)?;

    let revoked = password_reset::revoke_password_reset(redis_pool, admin.id)
        .await
        .map_err(AdminError::Revoke)?;
    if !revoked {
        return Err(AdminError::ResetStateChanged);
    }

    repo::set_password(db, admin.id, password_hash)
        .await
        .map_err(AdminError::SetPassword)
}
