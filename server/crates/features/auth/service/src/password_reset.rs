use std::panic::Location;

use auth_core::password_reset::{PasswordResetState, password_reset_state_key};
use fred::prelude::{KeysInterface, LuaInterface, Pool};
use infra_error::BoxedError;

#[derive(Clone, Debug)]
pub struct StoredPasswordResetState {
    pub payload: String,
    pub state: PasswordResetState,
}

impl StoredPasswordResetState {
    pub fn from_state(state: PasswordResetState) -> Result<Self, BoxedError> {
        Ok(Self {
            payload: state.to_payload()?,
            state,
        })
    }
}

pub async fn load_stored_password_reset_state(
    redis_pool: &Pool,
    user_id: i32,
) -> Result<Option<StoredPasswordResetState>, BoxedError> {
    let payload = redis_pool
        .get::<Option<String>, _>(password_reset_state_key(user_id))
        .await?;

    payload
        .map(|payload| {
            PasswordResetState::from_payload(&payload)
                .map(|state| StoredPasswordResetState { payload, state })
                .map_err(|err| {
                    log::error!(
                        target: "features.auth.password_reset.service",
                        location:% = Location::caller(),
                        user_id = user_id,
                        error:% = err;
                        "failed to deserialize password reset state"
                    );
                    BoxedError::from(err)
                })
        })
        .transpose()
}

pub async fn clear_password_reset_state_if_unmodified(
    redis_pool: &Pool,
    user_id: i32,
    expected_state: &StoredPasswordResetState,
) -> Result<bool, BoxedError> {
    let index_key = expected_state.state.index_key().unwrap_or_default();
    let cleared: i64 = redis_pool
        .eval(
            include_str!("clear_password_reset_state_if_matches.lua"),
            vec![password_reset_state_key(user_id)],
            vec![expected_state.payload.clone(), index_key],
        )
        .await
        .map_err(|err| {
            log::error!(
                target: "features.auth.password_reset.service",
                user_id = user_id,
                error:% = err;
                "failed to compare-and-clear password reset state"
            );
            BoxedError::from(err)
        })?;

    Ok(cleared == 1)
}

pub(crate) async fn revoke_password_reset(
    redis_pool: &Pool,
    user_id: i32,
) -> Result<bool, BoxedError> {
    let Some(state) =
        load_stored_password_reset_state(redis_pool, user_id).await?
    else {
        return Ok(true);
    };

    clear_password_reset_state_if_unmodified(redis_pool, user_id, &state).await
}
