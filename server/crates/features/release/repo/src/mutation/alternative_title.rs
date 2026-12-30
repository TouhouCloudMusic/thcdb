use catalog_model::value::LocalizedTitle;
use entity::release_alternative_title::{ActiveModel, Entity};
use infra_db::error::DatabaseFailure;
use infra_db::{DatabaseTransaction, search_key};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{DbErr, EntityTrait};

pub(crate) fn localized_title_rows<'a>(
    release_id: i32,
    titles: impl IntoIterator<Item = &'a LocalizedTitle>,
) -> Result<Vec<ActiveModel>, DbErr> {
    titles
        .into_iter()
        .map(|LocalizedTitle { language_id, title }| {
            Ok(ActiveModel {
                id: NotSet,
                release_id: Set(release_id),
                language_id: Set(Some(*language_id)),
                title: Set(title.clone()),
                position: Set(None),
                search_key: Set(search_key(title)?),
            })
        })
        .collect()
}

pub(super) async fn create_localized_titles<'a>(
    release_id: i32,
    titles: impl IntoIterator<Item = &'a LocalizedTitle>,
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let rows = localized_title_rows(release_id, titles)?;
    Entity::insert_many(rows)
        .on_empty_do_nothing()
        .exec(db)
        .await?;

    Ok(())
}
