use std::collections::HashMap;
use std::future::Future;

use domain::language::Language;
use entity::sea_orm_active_enums::ReleaseType;
use entity::{release, release_alternative_title};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseFailure};
use infra_db::name_search::{NameSearch, NameSearchMode};
use sea_orm::{
    ColumnTrait, DbErr, EntityTrait, QueryFilter, QuerySelect, Select,
};
use sea_query::SimpleExpr;

use self::loader::RelatedEntities;

mod conv;
mod loader;
mod model;

pub use model::{
    CatalogNumber, Release, ReleaseArtist, ReleaseCredit, ReleaseDisc,
    ReleaseTrack, SimpleEvent, SimpleLabel, SongRef,
};

#[derive(Clone, Debug)]
pub enum FindReleaseFilter {
    Id(i32),
    Keyword(String),
    ReleaseTypes(Vec<ReleaseType>),
}

pub fn select_by_name(
    search: &NameSearch,
) -> (Select<release::Entity>, SimpleExpr) {
    search.ranked_select(
        (
            release::Column::Id,
            release::Column::Title,
            release::Column::SearchKey,
        ),
        (
            release_alternative_title::Column::ReleaseId,
            release_alternative_title::Column::Title,
            release_alternative_title::Column::SearchKey,
        ),
    )
}

fn filter_into_select(
    filter: FindReleaseFilter,
) -> Result<Select<release::Entity>, DatabaseError> {
    let select = match filter {
        FindReleaseFilter::Id(id) => {
            release::Entity::find().filter(release::Column::Id.eq(id))
        }
        FindReleaseFilter::Keyword(keyword) => {
            let search = NameSearch::new(&keyword, NameSearchMode::Trigram)?;
            let (select, _) = select_by_name(&search);
            select
        }
        FindReleaseFilter::ReleaseTypes(release_types) => {
            release::Entity::find()
                .filter(release::Column::ReleaseType.is_in(release_types))
        }
    };
    Ok(select)
}

async fn find_many_impl<'a, F>(
    select: Select<release::Entity>,
    db: &DatabaseTransaction,
    load_languages: impl FnOnce() -> F,
) -> Result<Vec<Release>, DatabaseFailure>
where
    F: Future<Output = Result<&'a HashMap<i32, Language>, DbErr>>,
{
    infra_db::trace("release.load_with_relations", async {
        let releases = select.all(db).await?;
        let related =
            RelatedEntities::load(&releases, db, load_languages).await?;

        releases
            .into_iter()
            .enumerate()
            .map(|(i, release)| Release::from_storage(&release, &related, i))
            .collect()
    })
    .await
}

/// Loads one release, resolving the caller's language data when loading relations.
#[infra_db::observe("release.find_one")]
pub async fn find_one<'a, F>(
    db: &DatabaseTransaction,
    filter: FindReleaseFilter,
    load_languages: impl FnOnce() -> F,
) -> Result<Option<Release>, DatabaseError>
where
    F: Future<Output = Result<&'a HashMap<i32, Language>, DbErr>>,
{
    let mut releases = find_many_impl(
        filter_into_select(filter)?.limit(1),
        db,
        load_languages,
    )
    .await?;
    Ok(releases.pop())
}

/// Loads releases, resolving the caller's language data when loading relations.
#[infra_db::observe("release.find_many")]
pub async fn find_many<'a, F>(
    db: &DatabaseTransaction,
    filter: FindReleaseFilter,
    load_languages: impl FnOnce() -> F,
) -> Result<Vec<Release>, DatabaseError>
where
    F: Future<Output = Result<&'a HashMap<i32, Language>, DbErr>>,
{
    find_many_impl(filter_into_select(filter)?, db, load_languages).await
}
