mod aliases;
pub mod correction;
pub mod credits;
pub mod find;
pub mod list;
mod memberships;
pub mod model;
pub mod mutation;
mod read_model;
mod reference;
pub mod releases;
#[cfg(all(test, feature = "integration-test"))]
mod tests;

use entity::artist;
use infra_db::error::DatabaseError;
pub use reference::ArtistReferenceRow;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter,
    QuerySelect,
};

#[infra_db::observe("artist.exists")]
pub async fn exists(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<bool, DatabaseError> {
    let count = artist::Entity::find()
        .select_only()
        .expr(1)
        .filter(artist::Column::Id.eq(id))
        .count(db)
        .await?;
    Ok(count > 0)
}
