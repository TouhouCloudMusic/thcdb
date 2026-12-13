use entity::release_credit;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

use super::CreditInput;

pub(crate) async fn create_release_credit(
    release_id: i32,
    credits: &[CreditInput],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if credits.is_empty() {
        return Ok(());
    }

    let models = credits
        .iter()
        .map(|credit| release_credit::ActiveModel {
            id: NotSet,
            release_id: Set(release_id),
            artist_id: Set(credit.artist_id),
            role_id: Set(credit.role_id),
            on: Set(credit.on.clone().into()),
        })
        .collect::<Vec<_>>();

    release_credit::Entity::insert_many(models).exec(db).await?;

    Ok(())
}
