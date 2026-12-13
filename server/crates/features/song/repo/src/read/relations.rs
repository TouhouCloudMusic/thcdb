use std::collections::HashMap;

use artist_repo::model::CreditedArtist;
use catalog_model::diagnostics::warn_invalid_ident;
use domain::date::{DatePrecision, DateWithPrecision};
use entity::enums::SongRelationType;
use entity::{release, release_track, song};
use infra_db::DatabaseTransaction;
use infra_db::error::{
    BrokenEntityReference, DatabaseError, DatabaseFailure, DatabaseResultExt,
};
use itertools::Itertools;
use sea_orm::{
    ColumnTrait, EntityTrait, FromQueryResult, JoinType, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};
use sea_query::NullOrdering;
use serde::Serialize;
use utoipa::ToSchema;

use super::load_artists;
use super::releases::{
    SongRelease, load_release_cover_art_urls, load_release_track_positions,
};
use crate::correction::{Relation, load_relations};
use crate::mutation::{NewSongRelation, SongRelationDirection};

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct SongRelationSummary {
    pub id: i32,
    pub title: String,
    pub artists: Vec<CreditedArtist>,
    pub release: Option<SongRelease>,
}

impl SongRelationSummary {
    fn from_storage(
        id: i32,
        title: String,
        artists: Vec<CreditedArtist>,
        release: Option<SongRelease>,
    ) -> Self {
        warn_invalid_ident("song", id, "title", &title);
        Self {
            id,
            title,
            artists,
            release,
        }
    }
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct SongRelation {
    pub song: SongRelationSummary,
    pub direction: SongRelationDirection,
    #[serde(rename = "type")]
    pub r#type: SongRelationType,
    pub description: String,
}

impl SongRelation {
    fn resolve(
        NewSongRelation {
            related_song_id,
            direction,
            relation_type,
            description,
        }: NewSongRelation,
        songs: &HashMap<i32, SongRelationSummary>,
    ) -> Result<Self, BrokenEntityReference> {
        let song = songs.get(&related_song_id).cloned().ok_or(
            BrokenEntityReference {
                entity: "song",
                id: related_song_id,
            },
        )?;
        Ok(Self {
            song,
            direction,
            r#type: relation_type,
            description,
        })
    }
}

#[derive(FromQueryResult)]
struct RelationReleaseRow {
    song_id: i32,
    id: i32,
    title: String,
    release_date: Option<chrono::NaiveDate>,
    release_date_precision: DatePrecision,
}

#[infra_db::observe("song.load_relation_releases")]
async fn load_relation_releases(
    song_ids: &[i32],
    db: &DatabaseTransaction,
) -> Result<HashMap<i32, SongRelease>, DatabaseError> {
    let releases = release_track::Entity::find()
        .select_only()
        .column(release_track::Column::SongId)
        .column(release::Column::Id)
        .column(release::Column::Title)
        .column(release::Column::ReleaseDate)
        .column(release::Column::ReleaseDatePrecision)
        .join(JoinType::InnerJoin, release_track::Relation::Release.def())
        .filter(release_track::Column::SongId.is_in(song_ids.iter().copied()))
        .distinct_on([(release_track::Entity, release_track::Column::SongId)])
        .order_by_asc(release_track::Column::SongId)
        .order_by_with_nulls(
            release::Column::ReleaseDate,
            sea_orm::Order::Asc,
            NullOrdering::Last,
        )
        .order_by_asc(release::Column::Id)
        .into_model::<RelationReleaseRow>()
        .all(db)
        .await
        .db_context("load first related song releases")?;
    let release_ids = releases
        .iter()
        .map(|release| release.id)
        .unique()
        .collect::<Vec<_>>();
    let cover_art_urls = load_release_cover_art_urls(&release_ids, db).await?;
    let mut track_positions =
        load_release_track_positions(song_ids, &release_ids, db).await?;

    Ok(releases
        .into_iter()
        .map(|release| {
            (
                release.song_id,
                SongRelease {
                    id: release.id,
                    title: release.title,
                    release_date: DateWithPrecision::from_option(
                        release.release_date,
                        release.release_date_precision,
                    ),
                    track_positions: track_positions
                        .remove(&(release.song_id, release.id))
                        .expect("each release loaded through a song track should have a track position"),
                    cover_art_url: cover_art_urls.get(&release.id).cloned(),
                },
            )
        })
        .collect())
}

#[infra_db::observe("song.load_relation_summaries")]
async fn load_relation_summaries(
    song_ids: impl Iterator<Item = i32>,
    db: &DatabaseTransaction,
) -> Result<HashMap<i32, SongRelationSummary>, DatabaseError> {
    let song_ids = song_ids.unique().collect_vec();
    if song_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let songs = song::Entity::find()
        .select_only()
        .column(song::Column::Id)
        .column(song::Column::Title)
        .filter(song::Column::Id.is_in(song_ids.iter().copied()))
        .into_tuple::<(i32, String)>()
        .all(db)
        .await
        .db_context("load related songs")?;

    let mut artists = load_artists(&song_ids, db)
        .await
        .db_context("load related song artists")?;
    let mut releases = load_relation_releases(&song_ids, db).await?;

    Ok(songs
        .into_iter()
        .map(|(id, title)| {
            let artists = artists.remove(&id).unwrap_or_default();
            let release = releases.remove(&id);
            let summary =
                SongRelationSummary::from_storage(id, title, artists, release);
            (id, summary)
        })
        .collect())
}

#[infra_db::observe("song.load_song_relations")]
pub async fn load_song_relations(
    song_id: i32,
    db: &DatabaseTransaction,
) -> Result<Vec<SongRelation>, DatabaseError> {
    let relations = load_relations(db, song_id)
        .await
        .db_context("load song relation rows")?;
    let relations = relations
        .into_iter()
        .map(|relation| {
            relation.relative_to(song_id)
                .expect("each stored relation selected by song ID should match exactly one endpoint")
        })
        .collect::<Vec<_>>();
    let song_ids = relations.iter().map(|relation| relation.related_song_id);
    let songs = load_relation_summaries(song_ids, db).await?;
    Ok(relations
        .into_iter()
        .map(|relation| {
            SongRelation::resolve(relation, &songs)
                .expect("each stored relation should reference a loaded song")
        })
        .collect())
}

#[infra_db::observe("song.load_snapshot_relations")]
pub async fn load_snapshot_relations(
    song_id: i32,
    relations: Vec<Relation>,
    db: &DatabaseTransaction,
) -> Result<Vec<SongRelation>, DatabaseError> {
    let relations = relations
        .into_iter()
        .map(|relation| relation.relative_to(song_id))
        .collect::<Result<Vec<_>, _>>()
        .map_err(DatabaseFailure::broken_reference)?;
    let song_ids = relations.iter().map(|relation| relation.related_song_id);
    let songs = load_relation_summaries(song_ids, db).await?;

    Ok(relations
        .into_iter()
        .map(|relation| SongRelation::resolve(relation, &songs))
        .collect::<Result<_, _>>()?)
}
