use std::collections::HashMap;
use std::future::Future;

use artist_repo::credits::load_artist_credits;
use artist_repo::model::CreditedArtist;
use domain::language::Language;
use entity::{event, release, release_alternative_title, release_event};
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use itertools::Itertools;
use sea_orm::{
    ColumnTrait, DbErr, EntityTrait, JoinType, LoaderTrait, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};

use crate::associations::{RELEASE_ARTIST_COLUMNS, TRACK_ARTIST_COLUMNS};
use crate::detail::{SimpleEvent, SongRef};

struct BaseEntities {
    artists: HashMap<i32, Vec<CreditedArtist>>,
    catalog_numbers: Vec<Vec<entity::release_catalog_number::Model>>,
    alternative_titles: Vec<Vec<release_alternative_title::Model>>,
    links: Vec<Vec<entity::release_link::Model>>,
    discs: Vec<Vec<entity::release_disc::Model>>,
    tracks: Vec<Vec<entity::release_track::Model>>,
    credits: Vec<Vec<entity::release_credit::Model>>,
    events: HashMap<i32, Vec<SimpleEvent>>,
}

struct TrackDetails {
    songs: HashMap<i32, SongRef>,
    artists: HashMap<i32, Vec<CreditedArtist>>,
}

pub(super) struct RelatedEntities<'a> {
    pub(super) artists: HashMap<i32, Vec<CreditedArtist>>,
    pub(super) catalog_numbers: Vec<Vec<entity::release_catalog_number::Model>>,
    pub(super) alternative_titles: Vec<Vec<release_alternative_title::Model>>,
    pub(super) links: Vec<Vec<entity::release_link::Model>>,
    pub(super) languages: &'a HashMap<i32, Language>,
    pub(super) discs: Vec<Vec<entity::release_disc::Model>>,
    pub(super) tracks: Vec<Vec<entity::release_track::Model>>,
    pub(super) track_songs: HashMap<i32, SongRef>,
    pub(super) track_artists: HashMap<i32, Vec<CreditedArtist>>,
    pub(super) credits: Vec<Vec<entity::release_credit::Model>>,
    pub(super) credit_artists: HashMap<i32, crate::detail::ReleaseArtist>,
    pub(super) credit_roles: HashMap<i32, entity::credit_role::Model>,
    pub(super) cover_art_urls: HashMap<i32, String>,
    pub(super) events: HashMap<i32, Vec<SimpleEvent>>,
    pub(super) labels: HashMap<i32, entity::label::Model>,
}

impl<'a> RelatedEntities<'a> {
    pub(super) async fn load<F>(
        releases: &[release::Model],
        db: &DatabaseTransaction,
        load_languages: impl FnOnce() -> F,
    ) -> Result<Self, DatabaseFailure>
    where
        F: Future<Output = Result<&'a HashMap<i32, Language>, DbErr>>,
    {
        infra_db::trace("release.load_relations", async {
            let release_ids =
                releases.iter().map(|release| release.id).collect_vec();
            let BaseEntities {
                artists,
                catalog_numbers,
                alternative_titles,
                links,
                discs,
                tracks,
                credits,
                events,
            } = Self::load_base_entities(releases, &release_ids, db).await?;
            let TrackDetails {
                songs: track_songs,
                artists: track_artists,
            } = Self::load_track_details(&tracks, db).await?;
            let (credit_artists, credit_roles) = Self::load_credit_details(
                &credits,
                &artists,
                &track_artists,
                db,
            )
            .await?;
            let cover_art_urls = infra_db::trace(
                "release.load_cover_arts",
                crate::load_cover_art_urls(&release_ids, db),
            )
            .await?;
            // Keep lazy language loading between cover art and label queries.
            let languages = load_languages().await?;

            let label_ids = catalog_numbers
                .iter()
                .flatten()
                .filter_map(|cn| cn.label_id)
                .unique()
                .collect_vec();
            let labels = if label_ids.is_empty() {
                HashMap::new()
            } else {
                entity::label::Entity::find()
                    .filter(entity::label::Column::Id.is_in(label_ids))
                    .all(db)
                    .await?
                    .into_iter()
                    .map(|label| (label.id, label))
                    .collect()
            };

            Ok(Self {
                artists,
                catalog_numbers,
                alternative_titles,
                links,
                languages,
                discs,
                tracks,
                track_songs,
                track_artists,
                credits,
                credit_artists,
                credit_roles,
                cover_art_urls,
                events,
                labels,
            })
        })
        .await
    }

    async fn load_base_entities(
        releases: &[release::Model],
        release_ids: &[i32],
        db: &DatabaseTransaction,
    ) -> Result<BaseEntities, DatabaseFailure> {
        infra_db::trace("release.load_base_entities", async {
            let artists = load_artist_credits(
                db,
                (entity::release_artist::Column::ReleaseId, release_ids),
                RELEASE_ARTIST_COLUMNS,
            )
            .await?;

            let catalog_numbers = releases
                .load_many(
                    entity::release_catalog_number::Entity::find()
                        .order_by_asc(
                            entity::release_catalog_number::Column::Id,
                        ),
                    db,
                )
                .await?;

            let alternative_titles = releases
                .load_many(
                    release_alternative_title::Entity::find()
                        .order_by_asc(
                            release_alternative_title::Column::Position,
                        )
                        .order_by_asc(release_alternative_title::Column::Id),
                    db,
                )
                .await?;

            let links = releases
                .load_many(
                    entity::release_link::Entity::find()
                        .order_by_asc(entity::release_link::Column::Position),
                    db,
                )
                .await?;

            let discs = releases
                .load_many(
                    entity::release_disc::Entity::find()
                        .order_by_asc(entity::release_disc::Column::Position),
                    db,
                )
                .await?;

            let tracks = releases
                .load_many(
                    entity::release_track::Entity::find()
                        .order_by_asc(entity::release_track::Column::Position),
                    db,
                )
                .await?;

            let credits = releases
                .load_many(
                    entity::release_credit::Entity::find()
                        .order_by_asc(entity::release_credit::Column::Id),
                    db,
                )
                .await?;

            let event_rows = release_event::Entity::find()
                .select_only()
                .column(release_event::Column::ReleaseId)
                .column(release_event::Column::EventId)
                .column(event::Column::Name)
                .join(JoinType::InnerJoin, release_event::Relation::Event.def())
                .filter(
                    release_event::Column::ReleaseId
                        .is_in(release_ids.iter().copied()),
                )
                .order_by_asc(release_event::Column::Position)
                .into_tuple::<(i32, i32, String)>()
                .all(db)
                .await?;

            let mut events: HashMap<i32, Vec<SimpleEvent>> = HashMap::new();
            for (release_id, id, name) in event_rows {
                events
                    .entry(release_id)
                    .or_default()
                    .push(SimpleEvent { id, name });
            }

            Ok(BaseEntities {
                artists,
                catalog_numbers,
                alternative_titles,
                links,
                discs,
                tracks,
                credits,
                events,
            })
        })
        .await
    }

    async fn load_credit_details(
        credits: &[Vec<entity::release_credit::Model>],
        release_artists: &HashMap<i32, Vec<CreditedArtist>>,
        track_artists: &HashMap<i32, Vec<CreditedArtist>>,
        db: &DatabaseTransaction,
    ) -> Result<
        (
            HashMap<i32, crate::detail::ReleaseArtist>,
            HashMap<i32, entity::credit_role::Model>,
        ),
        DatabaseFailure,
    > {
        infra_db::trace("release.load_credit_details", async {
            let flatten_credits =
                credits.iter().flatten().cloned().collect_vec();
            if flatten_credits.is_empty() {
                return Ok((HashMap::new(), HashMap::new()));
            }

            let mut credit_artists = release_artists
                .values()
                .flatten()
                .chain(track_artists.values().flatten())
                .map(|artist| {
                    (
                        artist.id,
                        crate::detail::ReleaseArtist {
                            id: artist.id,
                            name: artist.name.clone(),
                        },
                    )
                })
                .collect::<HashMap<_, _>>();

            let missing_artist_ids = flatten_credits
                .iter()
                .map(|credit| credit.artist_id)
                .filter(|id| !credit_artists.contains_key(id))
                .unique()
                .collect_vec();
            if !missing_artist_ids.is_empty() {
                let artists = entity::artist::Entity::find()
                    .select_only()
                    .column(entity::artist::Column::Id)
                    .column(entity::artist::Column::Name)
                    .filter(
                        entity::artist::Column::Id.is_in(missing_artist_ids),
                    )
                    .into_tuple::<(i32, String)>()
                    .all(db)
                    .await?;
                credit_artists.extend(artists.into_iter().map(|(id, name)| {
                    (id, crate::detail::ReleaseArtist { id, name })
                }));
            }

            let role_ids = flatten_credits
                .iter()
                .map(|credit| credit.role_id)
                .unique()
                .collect_vec();
            let credit_roles = entity::credit_role::Entity::find()
                .filter(entity::credit_role::Column::Id.is_in(role_ids))
                .all(db)
                .await?
                .into_iter()
                .map(|role| (role.id, role))
                .collect();

            Ok((credit_artists, credit_roles))
        })
        .await
    }

    async fn load_track_details(
        tracks: &[Vec<entity::release_track::Model>],
        db: &DatabaseTransaction,
    ) -> Result<TrackDetails, DatabaseFailure> {
        infra_db::trace("release.load_track_details", async {
            let flatten_tracks = tracks.iter().flatten().collect_vec();
            if flatten_tracks.is_empty() {
                return Ok(TrackDetails {
                    songs: HashMap::new(),
                    artists: HashMap::new(),
                });
            }

            let track_ids =
                flatten_tracks.iter().map(|track| track.id).collect_vec();
            let song_ids =
                flatten_tracks.iter().map(|track| track.song_id).unique();
            let songs = entity::song::Entity::find()
                .select_only()
                .column(entity::song::Column::Id)
                .column(entity::song::Column::Title)
                .filter(entity::song::Column::Id.is_in(song_ids))
                .into_tuple::<(i32, String)>()
                .all(db)
                .await?;

            let artists = load_artist_credits(
                db,
                (entity::release_track_artist::Column::TrackId, &track_ids),
                TRACK_ARTIST_COLUMNS,
            )
            .await?;

            let songs = songs
                .into_iter()
                .map(|(id, title)| (id, SongRef { id, title }))
                .collect();

            Ok(TrackDetails { songs, artists })
        })
        .await
    }
}
