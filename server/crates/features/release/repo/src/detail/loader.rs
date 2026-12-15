use std::collections::HashMap;
use std::future::Future;

use domain::shared::{Language, SimpleEvent};
use entity::enums::ReleaseImageType;
use entity::release;
use itertools::Itertools;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, LoaderTrait, QueryFilter,
    QueryOrder, QuerySelect,
};

use super::{ReleaseArtist, SongRef};

pub(super) struct RelatedEntities<'a> {
    pub(super) artists: Vec<Vec<entity::release_artist::Model>>,
    pub(super) catalog_numbers: Vec<Vec<entity::release_catalog_number::Model>>,
    pub(super) localized_titles:
        Vec<Vec<entity::release_localized_title::Model>>,
    pub(super) links: Vec<Vec<entity::release_link::Model>>,
    pub(super) languages: &'a HashMap<i32, Language>,
    pub(super) discs: Vec<Vec<entity::release_disc::Model>>,
    pub(super) tracks: Vec<Vec<entity::release_track::Model>>,
    pub(super) track_songs: HashMap<i32, SongRef>,
    pub(super) track_artists: HashMap<i32, Vec<i32>>,
    pub(super) credits: Vec<Vec<entity::release_credit::Model>>,
    pub(super) artists_by_id: HashMap<i32, ReleaseArtist>,
    pub(super) credit_roles: Vec<entity::credit_role::Model>,
    pub(super) cover_arts: Vec<Option<entity::image::Model>>,
    pub(super) events: Vec<Vec<entity::release_event::Model>>,
    pub(super) events_by_id: HashMap<i32, SimpleEvent>,
    pub(super) labels: Vec<entity::label::Model>,
}

struct TrackDetails {
    songs: HashMap<i32, SongRef>,
    artists: HashMap<i32, Vec<i32>>,
}

impl<'a> RelatedEntities<'a> {
    pub(super) async fn load<F>(
        releases: &[release::Model],
        db: &impl ConnectionTrait,
        load_languages: impl FnOnce() -> F,
    ) -> Result<Self, DbErr>
    where
        F: Future<Output = Result<&'a HashMap<i32, Language>, DbErr>>,
    {
        infra_db::trace("release.load_relations", async {
            let (
                artists,
                catalog_numbers,
                localized_titles,
                links,
                discs,
                tracks,
                credits,
                events,
            ) = tokio::try_join!(
                releases.load_many(entity::release_artist::Entity, db),
                releases.load_many(entity::release_catalog_number::Entity, db),
                releases.load_many(entity::release_localized_title::Entity, db),
                releases.load_many(entity::release_link::Entity, db),
                releases.load_many(
                    entity::release_disc::Entity::find()
                        .order_by_asc(entity::release_disc::Column::Id),
                    db
                ),
                releases.load_many(
                    entity::release_track::Entity::find()
                        .order_by_asc(entity::release_track::Column::Id),
                    db
                ),
                releases.load_many(entity::release_credit::Entity, db),
                releases.load_many(entity::release_event::Entity, db),
            )?;
            let (credit_roles, track_details, events_by_id, cover_arts) = tokio::try_join!(
                Self::load_credit_details(&credits, db),
                Self::load_track_details(&tracks, db),
                Self::load_events(&events, db),
                Self::load_cover_arts(releases, db),
            )?;
            let TrackDetails {
                songs: track_songs,
                artists: track_artists,
            } = track_details;
            let artist_ids = artists
                .iter().flatten().map(|a| a.artist_id)
                .chain(credits.iter().flatten().map(|c| c.artist_id))
                .chain(track_artists.values().flatten().copied())
                .unique()
                .collect_vec();
            let artists_by_id = if artist_ids.is_empty() {
                HashMap::new()
            } else {
                entity::artist::Entity::find()
                    .select_only()
                    .column(entity::artist::Column::Id)
                    .column(entity::artist::Column::Name)
                    .filter(entity::artist::Column::Id.is_in(artist_ids))
                    .into_tuple::<(i32, String)>()
                    .all(db)
                    .await?
                    .into_iter()
                    .map(|(id, name)| (id, ReleaseArtist { id, name }))
                    .collect()
            };
            // Keep lazy language loading between cover art and label queries.
            let languages = load_languages().await?;

            let labels = {
                let ids = catalog_numbers
                    .iter()
                    .flatten()
                    .filter_map(|cn| cn.label_id)
                    .unique()
                    .collect_vec();
                if ids.is_empty() {
                    Vec::new()
                } else {
                    entity::label::Entity::find()
                        .filter(entity::label::Column::Id.is_in(ids))
                        .all(db).await?
                }
            };

            Ok(Self {
                artists,
                catalog_numbers,
                localized_titles,
                links,
                languages,
                discs,
                tracks,
                track_songs,
                track_artists,
                credits,
                artists_by_id,
                credit_roles,
                cover_arts,
                events,
                events_by_id,
                labels,
            })
        })
        .await
    }

    async fn load_credit_details(
        credits: &[Vec<entity::release_credit::Model>],
        db: &impl ConnectionTrait,
    ) -> Result<Vec<entity::credit_role::Model>, DbErr> {
        let role_ids = credits
            .iter()
            .flatten()
            .map(|c| c.role_id)
            .unique()
            .collect_vec();
        if role_ids.is_empty() {
            return Ok(Vec::new());
        }

        infra_db::trace(
            "release.load_credit_details",
            entity::credit_role::Entity::find()
                .filter(entity::credit_role::Column::Id.is_in(role_ids))
                .all(db),
        )
        .await
    }

    async fn load_track_details(
        tracks: &[Vec<entity::release_track::Model>],
        db: &impl ConnectionTrait,
    ) -> Result<TrackDetails, DbErr> {
        infra_db::trace("release.load_track_details", async {
            let tracks = tracks.iter().flatten();
            let track_ids = tracks.clone().map(|t| t.id).collect_vec();
            if track_ids.is_empty() {
                return Ok(TrackDetails {
                    songs: HashMap::new(),
                    artists: HashMap::new(),
                });
            }
            let song_ids = tracks.map(|t| t.song_id).unique();
            let songs = entity::song::Entity::find()
                .select_only()
                .column(entity::song::Column::Id)
                .column(entity::song::Column::Title)
                .filter(entity::song::Column::Id.is_in(song_ids))
                .into_tuple::<(i32, String)>()
                .all(db);
            let artists = entity::release_track_artist::Entity::find()
                .filter(
                    entity::release_track_artist::Column::TrackId
                        .is_in(track_ids),
                )
                .all(db);
            let (songs, artists) = tokio::try_join!(songs, artists)?;

            Ok(TrackDetails {
                songs: songs
                    .into_iter()
                    .map(|(id, title)| (id, SongRef { id, title }))
                    .collect(),
                artists: artists
                    .into_iter()
                    .map(|a| (a.track_id, a.artist_id))
                    .into_group_map(),
            })
        })
        .await
    }

    async fn load_events(
        events: &[Vec<entity::release_event::Model>],
        db: &impl ConnectionTrait,
    ) -> Result<HashMap<i32, SimpleEvent>, DbErr> {
        let ids = events
            .iter()
            .flatten()
            .map(|e| e.event_id)
            .unique()
            .collect_vec();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = entity::event::Entity::find()
            .select_only()
            .column(entity::event::Column::Id)
            .column(entity::event::Column::Name)
            .filter(entity::event::Column::Id.is_in(ids))
            .into_tuple::<(i32, String)>()
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .map(|(id, name)| (id, SimpleEvent { id, name }))
            .collect())
    }

    async fn load_cover_arts(
        releases: &[release::Model],
        db: &impl ConnectionTrait,
    ) -> Result<Vec<Option<entity::image::Model>>, DbErr> {
        if releases.is_empty() {
            return Ok(Vec::new());
        }
        infra_db::trace("release.load_cover_arts", async {
            let release_ids =
                releases.iter().map(|release| release.id).collect_vec();

            let mut cover_art_by_release =
                entity::release_image::Entity::find()
                    .filter(
                        entity::release_image::Column::ReleaseId
                            .is_in(release_ids.iter().copied()),
                    )
                    .filter(
                        entity::release_image::Column::Type
                            .eq(ReleaseImageType::Cover),
                    )
                    .find_also_related(entity::image::Entity)
                    .order_by_desc(entity::image::Column::UploadedAt)
                    .order_by_desc(entity::image::Column::Id)
                    .all(db)
                    .await?
                    .into_iter()
                    .fold(HashMap::new(), |mut acc, (release_image, image)| {
                        let Some(image) = image else {
                            return acc;
                        };

                        acc.entry(release_image.release_id).or_insert(image);
                        acc
                    });

            Ok(releases
                .iter()
                .map(|release| cover_art_by_release.remove(&release.id))
                .collect())
        })
        .await
    }
}
