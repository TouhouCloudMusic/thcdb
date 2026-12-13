use std::collections::HashMap;

use artist_repo::credits::load_artist_credits;
use artist_repo::model::CreditedArtist;
use entity::sea_orm_active_enums::ReleaseImageType;
use entity::{image, release_artist, release_image, release_track_artist};
use infra_db::error::{DatabaseError, DatabaseResultExt};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, JoinType, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};

pub(crate) const RELEASE_ARTIST_COLUMNS: [release_artist::Column; 4] = [
    release_artist::Column::ArtistId,
    release_artist::Column::Position,
    release_artist::Column::CreditName,
    release_artist::Column::JoinPhrase,
];

pub(crate) const TRACK_ARTIST_COLUMNS: [release_track_artist::Column; 4] = [
    release_track_artist::Column::ArtistId,
    release_track_artist::Column::Position,
    release_track_artist::Column::CreditName,
    release_track_artist::Column::JoinPhrase,
];

/// Loads each release's artists in credit order.
pub async fn load_artists(
    release_ids: &[i32],
    db: &impl ConnectionTrait,
) -> Result<HashMap<i32, Vec<CreditedArtist>>, DatabaseError> {
    load_artist_credits(
        db,
        (release_artist::Column::ReleaseId, release_ids),
        RELEASE_ARTIST_COLUMNS,
    )
    .await
    .db_context("load release list artists")
}

/// Loads the latest cover's object key for each release.
/// Releases without covers are omitted.
pub async fn load_cover_art_urls(
    release_ids: &[i32],
    db: &impl ConnectionTrait,
) -> Result<HashMap<i32, String>, DatabaseError> {
    if release_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let image_rows = release_image::Entity::find()
        .select_only()
        .column(release_image::Column::ReleaseId)
        .column(image::Column::ObjectKey)
        .join(JoinType::InnerJoin, release_image::Relation::Image.def())
        .filter(
            release_image::Column::ReleaseId.is_in(release_ids.iter().copied()),
        )
        .filter(release_image::Column::Type.eq(ReleaseImageType::Cover))
        .order_by_desc(image::Column::UploadedAt)
        .order_by_desc(image::Column::Id)
        .into_tuple::<(i32, String)>()
        .all(db)
        .await
        .db_context("load release list cover art")?;

    let mut cover_art_urls = HashMap::new();
    for (release_id, object_key) in image_rows {
        cover_art_urls.entry(release_id).or_insert(object_key);
    }

    Ok(cover_art_urls)
}
