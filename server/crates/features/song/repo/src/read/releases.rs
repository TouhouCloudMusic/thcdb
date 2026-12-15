use std::collections::HashMap;

use domain::shared::DateWithPrecision;
use entity::sea_orm_active_enums::ReleaseImageType;
use entity::{
    image, release, release_disc, release_image, release_track, song,
};
use futures_util::FutureExt;
use infra_db::error::{DatabaseError, DatabaseResultExt};
use itertools::Itertools;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, FromQueryResult, JoinType,
    QueryFilter, QueryOrder, QuerySelect, RelationTrait, Select,
};
use serde::Serialize;
use utoipa::ToSchema;

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct ReleaseTrackPosition {
    pub disc_number: i32,
    pub track_number: Option<String>,
}

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct SongRelease {
    pub id: i32,
    pub title: String,
    pub track_positions: Vec<ReleaseTrackPosition>,
    pub release_date: Option<DateWithPrecision>,
    pub cover_art_url: Option<String>,
}

#[derive(FromQueryResult)]
struct ReleaseTrackRow {
    id: i32,
    song_id: i32,
    release_id: i32,
    disc_number: i64,
    track_number: Option<String>,
}

fn select_release_tracks(
    song_ids: impl IntoIterator<Item = i32>,
) -> Select<release_track::Entity> {
    let mut tracks = release_track::Entity::find()
        .select_only()
        .column(release_track::Column::Id)
        .column(release_track::Column::SongId)
        .column(release_track::Column::ReleaseId)
        .column(release_track::Column::TrackNumber)
        .expr_as(release_disc::Column::Id.count(), "disc_number")
        .filter(release_track::Column::SongId.is_in(song_ids))
        .group_by(release_track::Column::Id);

    // Count every disc up to this track's disc, even those without this song.
    QuerySelect::query(&mut tracks).inner_join(
        release_disc::Entity,
        release_disc::Column::ReleaseId
            .into_expr()
            .eq(release_track::Column::ReleaseId.into_expr())
            .and(
                release_disc::Column::Id
                    .into_expr()
                    .lte(release_track::Column::DiscId.into_expr()),
            ),
    );
    tracks
}

fn group_track_positions(
    mut tracks: Vec<ReleaseTrackRow>,
) -> HashMap<(i32, i32), Vec<ReleaseTrackPosition>> {
    tracks.sort_unstable_by_key(|track| (track.disc_number, track.id));
    tracks
        .into_iter()
        .map(|track| {
            (
                (track.song_id, track.release_id),
                ReleaseTrackPosition {
                    disc_number: i32::try_from(track.disc_number)
                        .expect("release disc count fits in i32"),
                    track_number: track.track_number,
                },
            )
        })
        .into_group_map()
}

pub(super) async fn load_song_releases(
    songs: &[song::Model],
    db: &impl ConnectionTrait,
) -> Result<HashMap<i32, Vec<SongRelease>>, DatabaseError> {
    let tracks = select_release_tracks(songs.iter().map(|song| song.id))
        .order_by_asc(release_track::Column::Id)
        .into_model::<ReleaseTrackRow>()
        .all(db)
        .await
        .db_context("load song tracks")?;
    if tracks.is_empty() {
        return Ok(HashMap::new());
    }

    let release_ids = tracks
        .iter()
        .map(|track| track.release_id)
        .unique()
        .collect_vec();
    let (releases, cover_art_urls) = tokio::try_join!(
        release::Entity::find()
            .filter(release::Column::Id.is_in(release_ids.iter().copied()))
            .all(db)
            .map(|result| result.db_context("load song releases")),
        load_release_cover_art_urls(&release_ids, db),
    )?;
    let releases = releases
        .into_iter()
        .map(|release| (release.id, release))
        .collect::<HashMap<_, _>>();
    let song_releases = tracks
        .iter()
        .map(|track| (track.song_id, track.release_id))
        .unique()
        .collect_vec();
    let mut positions = group_track_positions(tracks);

    Ok(song_releases
        .into_iter()
        .filter_map(|(song_id, id)| {
            let release = releases.get(&id)?;
            Some((
                song_id,
                SongRelease {
                    id,
                    title: release.title.clone(),
                    release_date: DateWithPrecision::from_option(
                        release.release_date,
                        release.release_date_precision,
                    ),
                    track_positions: positions
                        .remove(&(song_id, id))
                        .unwrap_or_default(),
                    cover_art_url: cover_art_urls.get(&id).cloned(),
                },
            ))
        })
        .into_group_map())
}

pub(super) async fn load_release_track_positions(
    song_ids: &[i32],
    release_ids: &[i32],
    db: &impl ConnectionTrait,
) -> Result<HashMap<(i32, i32), Vec<ReleaseTrackPosition>>, DatabaseError> {
    if song_ids.is_empty() || release_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let tracks = select_release_tracks(song_ids.iter().copied())
        .filter(
            release_track::Column::ReleaseId.is_in(release_ids.iter().copied()),
        )
        .into_model::<ReleaseTrackRow>()
        .all(db)
        .await
        .db_context("load release track positions")?;
    Ok(group_track_positions(tracks))
}

// Details keep the existing cover lookup; list items select the latest cover.
#[infra_db::observe("song.load_release_cover_art_urls")]
pub(super) async fn load_release_cover_art_urls(
    release_ids: &[i32],
    db: &impl ConnectionTrait,
) -> Result<HashMap<i32, String>, DatabaseError> {
    if release_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let cover_art_urls_map = release_image::Entity::find()
        .select_only()
        .column(release_image::Column::ReleaseId)
        .column(image::Column::ObjectKey)
        .join(JoinType::InnerJoin, release_image::Relation::Image.def())
        .filter(
            release_image::Column::ReleaseId.is_in(release_ids.iter().copied()),
        )
        .filter(release_image::Column::Type.eq(ReleaseImageType::Cover))
        .into_tuple::<(i32, String)>()
        .all(db)
        .await
        .db_context("load release cover art image rows")?
        .into_iter()
        .collect::<HashMap<i32, String>>();

    Ok(cover_art_urls_map)
}
