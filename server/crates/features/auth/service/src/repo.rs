use auth_core::user_role::UserRoleEnum;
use entity::{user, user_role};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, IntoActiveModel,
};

#[derive(Clone, Debug)]
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub password: String,
}

impl From<NewUser> for entity::user::ActiveModel {
    fn from(val: NewUser) -> Self {
        Self {
            id: NotSet,
            name: Set(val.name),
            email: Set(val.email),
            email_verified: Set(val.email_verified),
            password: Set(val.password),
            avatar_id: NotSet,
            last_login: NotSet,
            created_at: NotSet,
            profile_banner_id: NotSet,
            bio: NotSet,
            settings: NotSet,
        }
    }
}

impl IntoActiveModel<entity::user::ActiveModel> for NewUser {
    fn into_active_model(self) -> entity::user::ActiveModel {
        self.into()
    }
}

/// Creates a user with the default User role in the caller's transaction.
#[infra_db::observe("auth.create_user")]
pub async fn create_user(
    tx: &DatabaseTransaction,
    new_user: NewUser,
) -> Result<user::Model, DatabaseError> {
    let model = user::Entity::insert(new_user.into_active_model())
        .exec_with_returning(tx)
        .await?;

    user_role::Entity::insert(user_role::ActiveModel {
        user_id: Set(model.id),
        role_id: Set(UserRoleEnum::User.into()),
    })
    .exec(tx)
    .await?;

    Ok(model)
}

#[infra_db::observe("auth.set_password")]
pub async fn set_password(
    conn: &impl ConnectionTrait,
    user_id: i32,
    password_hash: String,
) -> Result<(), DatabaseError> {
    user::ActiveModel {
        id: Set(user_id),
        password: Set(password_hash),
        ..Default::default()
    }
    .update(conn)
    .await
    .db_context("set auth user password")?;

    Ok(())
}
