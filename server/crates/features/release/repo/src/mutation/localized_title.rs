use catalog_model::snapshot::LocalizedTitle;
use entity::release_localized_title;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::ActiveValue::Set;
use sea_orm::EntityTrait;

pub(crate) fn localized_title_rows<'a>(
    release_id: i32,
    titles: impl IntoIterator<Item = &'a LocalizedTitle>,
) -> impl Iterator<Item = release_localized_title::ActiveModel> {
    titles
        .into_iter()
        .map(move |LocalizedTitle { language_id, title }| {
            release_localized_title::ActiveModel {
                release_id: Set(release_id),
                language_id: Set(*language_id),
                title: Set(title.clone()),
            }
        })
}

pub(crate) async fn create_release_localized_title(
    release_id: i32,
    localized_titles: &[LocalizedTitle],
    db: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if localized_titles.is_empty() {
        return Ok(());
    }

    let rows = localized_title_rows(release_id, localized_titles);
    release_localized_title::Entity::insert_many(rows)
        .exec(db)
        .await?;

    Ok(())
}
