mod associations;
pub mod correction;
mod detail;
mod list;
pub mod mutation;
mod query;

pub use associations::{load_artists, load_cover_art_urls};
pub use detail::{
    CatalogNumber, FindReleaseFilter, Release, ReleaseArtist, ReleaseCredit,
    ReleaseDisc, ReleaseTrack, SongRef, find_many, find_one, select_by_name,
};
use entity::release;
use infra_db::error::DatabaseError;
pub use list::{ReleaseListItem, load_list, load_list_with_match};
pub use query::{find_list_by_ids, find_list_page};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter,
    QuerySelect,
};

#[infra_db::observe("release.exists")]
pub async fn exists(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<bool, DatabaseError> {
    let count = release::Entity::find()
        .select_only()
        .expr(1)
        .filter(release::Column::Id.eq(id))
        .count(db)
        .await?;
    Ok(count > 0)
}
