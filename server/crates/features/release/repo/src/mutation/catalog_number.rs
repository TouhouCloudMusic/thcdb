use entity::release_catalog_number;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use itertools::Itertools;
use libfp::EmptyExt;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

use super::CatalogNumberInput;

pub(crate) async fn create_release_catalog_number(
    release_id: i32,
    catalog_nums: &[CatalogNumberInput],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if let Some(catalog_nums) = catalog_nums.into_option() {
        let models = catalog_nums
            .iter()
            .map(|data| release_catalog_number::ActiveModel {
                id: NotSet,
                release_id: Set(release_id),
                label_id: Set(data.label_id),
                catalog_number: Set(data.catalog_number.clone()),
            })
            .collect_vec();

        release_catalog_number::Entity::insert_many(models)
            .exec(db)
            .await?;
    }

    Ok(())
}
