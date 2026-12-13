use entity::release_link;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

pub(crate) async fn create_release_link(
    release_id: i32,
    links: &[String],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models = links
        .iter()
        .enumerate()
        .map(|(index, url)| {
            Ok(release_link::ActiveModel {
                id: NotSet,
                release_id: Set(release_id),
                url: Set(url.clone()),
                position: Set(i32::try_from(index)?),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    release_link::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(db)
        .await?;

    Ok(())
}
