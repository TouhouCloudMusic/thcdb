use anyhow::Context;
use auth_core::password_reset::{PasswordResetState, password_reset_state_key};
use auth_service::admin::{create, find_admin, reset_password};
use auth_service::secret;
use chrono::{Duration, Utc};
use domain::email::Email;
use entity::user;
use fred::prelude::{ClientLike, Config, KeysInterface, Pool};
use infra_testing::{test_connection, test_redis_url};
use sea_orm::{EntityTrait, QuerySelect};

#[tokio::test]
async fn resetting_an_admin_password_revokes_the_pending_reset_and_its_key()
-> anyhow::Result<()> {
    let db = test_connection().await;
    let name = format!("admin_{}", rand::random::<u64>());
    let email = Email::parse(&format!("{name}@example.com"))?;
    let id = create(&db, name, email, "H7y!gZ8xUx4NpqT").await?;

    let redis =
        Pool::new(Config::from_url(&test_redis_url())?, None, None, None, 1)?;
    redis.init().await?;
    let state = PasswordResetState::AwaitingPassword {
        reset_key_hash: format!("test_key_{id}"),
        reset_key_expires_at: (Utc::now() + Duration::minutes(5)).into(),
    };
    let state_key = password_reset_state_key(id);
    let index_key = state.index_key().context("pending reset key")?;
    redis
        .mset([
            (&state_key, state.to_payload()?),
            (&index_key, id.to_string()),
        ])
        .await?;

    let new_password = "W5k8#gCa2tTyv!D";
    let admin = find_admin(&db, id).await?;
    reset_password(&db, &redis, &admin, new_password).await?;

    assert_eq!(redis.exists::<i64, _>(vec![state_key, index_key]).await?, 0);
    let hash = user::Entity::find_by_id(id)
        .select_only()
        .column(user::Column::Password)
        .into_tuple::<String>()
        .one(&db)
        .await?
        .context("administrator after password reset")?;
    assert!(
        secret::verify(hash, new_password.as_bytes().to_vec())
            .await
            .map_err(anyhow::Error::from_boxed)?
    );
    Ok(())
}
