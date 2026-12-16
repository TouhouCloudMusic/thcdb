use anyhow::Context;
use auth_core::password_reset::{PasswordResetState, password_reset_state_key};
use chrono::{Duration, Utc};
use fred::prelude::KeysInterface;
use infra_testing::test_redis_url;

use super::{AuthCredential, Email, create, find_admin, reset_password};
use crate::infra::integration_test::test_connection;
use crate::infra::redis::Pool;

#[tokio::test]
async fn resetting_an_admin_password_revokes_the_pending_reset_and_its_key()
-> Result<(), Box<dyn std::error::Error>> {
    let db = test_connection().await?;
    let name = format!("admin_{}", rand::random::<u64>());
    let email = Email::parse(&format!("{name}@example.com"))?;
    let id = create(&db, name, email, "H7y!gZ8xUx4NpqT".into()).await?;

    let redis = Pool::connect(&test_redis_url(), 1).await?.inner;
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
    reset_password(&db, &redis, &admin, new_password.into()).await?;

    assert_eq!(redis.exists::<i64, _>(vec![state_key, index_key]).await?, 0);
    let admin = find_admin(&db, id).await?;
    AuthCredential::from_sign_in(admin.name, new_password)
        .verify_credentials(Some(&admin.password))
        .await?;
    Ok(())
}
