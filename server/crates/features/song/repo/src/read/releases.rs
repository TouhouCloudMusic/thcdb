use std::collections::HashMap;

use domain::date::DateWithPrecision;
use entity::sea_orm_active_enums::ReleaseImageType;
use entity::{
    image, release, release_disc, release_image, release_track, song,
};
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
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
    #[schema(minimum = 1)]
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
    disc_position: i32,
    track_position: i32,
    track_number: Option<String>,
}

fn select_release_tracks(
    song_ids: impl IntoIterator<Item = i32>,
) -> Select<release_track::Entity> {
    release_track::Entity::find()
        .select_only()
        .column(release_track::Column::Id)
        .column(release_track::Column::SongId)
        .column(release_track::Column::ReleaseId)
        .column_as(release_disc::Column::Position, "disc_position")
        .column_as(release_track::Column::Position, "track_position")
        .column(release_track::Column::TrackNumber)
        .filter(release_track::Column::SongId.is_in(song_ids))
        .join(
            JoinType::InnerJoin,
            release_track::Relation::ReleaseDisc.def(),
        )
}

fn group_track_positions(
    mut tracks: Vec<ReleaseTrackRow>,
) -> Result<HashMap<(i32, i32), Vec<ReleaseTrackPosition>>, DatabaseFailure> {
    tracks.sort_unstable_by_key(|track| {
        (track.disc_position, track.track_position, track.id)
    });
    let tracks = tracks
        .into_iter()
        .map(|track| {
            let disc_number =
                i32::try_from(i64::from(track.disc_position) + 1)?;
            Ok((
                (track.song_id, track.release_id),
                ReleaseTrackPosition {
                    disc_number,
                    track_number: track.track_number,
                },
            ))
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;
    Ok(tracks.into_iter().into_group_map())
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
    let releases = release::Entity::find()
        .filter(release::Column::Id.is_in(release_ids.iter().copied()))
        .all(db)
        .await
        .db_context("load song releases")?;
    let cover_art_urls = load_release_cover_art_urls(&release_ids, db).await?;
    let releases = releases
        .into_iter()
        .map(|release| (release.id, release))
        .collect::<HashMap<_, _>>();
    let song_releases = tracks
        .iter()
        .map(|track| (track.song_id, track.release_id))
        .unique()
        .collect_vec();
    let mut positions = group_track_positions(tracks)
        .db_context("group song release track positions")?;

    Ok(song_releases
        .into_iter()
        .map(|(song_id, id)| {
            let release = releases
                .get(&id)
                .expect("each selected song track should reference a loaded release");
            (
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
                        .expect(
                            "each selected song release should have loaded track positions",
                        ),
                    cover_art_url: cover_art_urls.get(&id).cloned(),
                },
            )
        })
        .into_group_map())
}

#[infra_db::observe("song.load_release_track_positions")]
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
        .await?;
    group_track_positions(tracks)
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
