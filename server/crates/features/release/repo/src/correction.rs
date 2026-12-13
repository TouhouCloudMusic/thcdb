use std::collections::BTreeMap;

use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::snapshot::{ArtistCredit, LocalizedTitle};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateWithPrecision};
use entity::{
    release, release_artist, release_catalog_number, release_credit,
    release_disc, release_event, release_link, release_localized_title,
    release_track, release_track_artist,
};
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::{DatabaseTransaction, ListDiff};
use infra_error::BoxedError;
use sea_orm::ActiveValue::Set;
use sea_orm::sea_query::LockType;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    LoaderTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
    QueryTrait, Statement,
};
use sea_query::{Alias, CommonTableExpression, Expr};
use sorted_vec::{Changes, SortedVec};

use crate::mutation::{
    self, CatalogNumberInput, CreditInput, DiscInput, NewRelease, Track,
    localized_title_rows, update_release_events,
};
pub use crate::mutation::{EditData, Snapshot};

mod ordered;

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    baseline: &Snapshot,
    input: NewRelease,
) -> Result<Option<Snapshot>, MutationError> {
    if !release::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check release correction target")?
    {
        return Ok(None);
    }

    input.validate(Some(baseline))?;
    mutation::validate_references(db, &input).await?;
    Ok(Some(input.into()))
}

struct ReleaseText {
    title: String,
    localized_titles: SortedVec<LocalizedTitle>,
    links: Vec<String>,
}

impl ReleaseText {
    fn from_storage(
        id: i32,
        title: String,
        localized_titles: Vec<release_localized_title::Model>,
        links: Vec<release_link::Model>,
    ) -> Self {
        let localized_titles = localized_titles
            .into_iter()
            .map(|row| {
                warn_invalid_ident(
                    "release",
                    id,
                    "localized_title",
                    &row.title,
                );
                LocalizedTitle {
                    language_id: row.language_id,
                    title: row.title,
                }
            })
            .collect();

        warn_invalid_ident("release", id, "title", &title);
        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("release", id, index, &link.url);
                link.url
            })
            .collect();

        Self {
            title,
            localized_titles,
            links,
        }
    }
}

impl Snapshot {
    #[infra_db::observe("release.correction_snapshot")]
    pub async fn load(
        db: &DatabaseTransaction,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(model) = release::Entity::find_by_id(id).one(db).await? else {
            return Ok(None);
        };

        let artists = release_artist::Entity::find()
            .filter(release_artist::Column::ReleaseId.eq(id))
            .order_by_asc(release_artist::Column::Position)
            .all(db)
            .await?
            .into_iter()
            .map(|row| {
                ArtistCredit::from_storage(
                    row.artist_id,
                    row.credit_name,
                    row.join_phrase,
                )
            })
            .collect();

        let catalog_numbers = release_catalog_number::Entity::find()
            .filter(release_catalog_number::Column::ReleaseId.eq(id))
            .order_by_asc(release_catalog_number::Column::Id)
            .all(db)
            .await?
            .into_iter()
            .map(CatalogNumberInput::from)
            .collect();
        let credits = release_credit::Entity::find()
            .filter(release_credit::Column::ReleaseId.eq(id))
            .order_by_asc(release_credit::Column::Id)
            .all(db)
            .await?
            .into_iter()
            .map(CreditInput::from)
            .collect();

        // A credit's track indices refer to the release-wide track order.
        let discs = release_disc::Entity::find()
            .filter(release_disc::Column::ReleaseId.eq(id))
            .order_by_asc(release_disc::Column::Position)
            .all(db)
            .await?;
        let tracks = {
            let track_rows = release_track::Entity::find()
                .filter(release_track::Column::ReleaseId.eq(id))
                .order_by_asc(release_track::Column::Position)
                .all(db)
                .await?;
            let track_artists = track_rows
                .load_many(
                    release_track_artist::Entity::find()
                        .order_by_asc(release_track_artist::Column::Position),
                    db,
                )
                .await?;
            let disc_indices = discs
                .iter()
                .enumerate()
                .map(|(index, disc)| (disc.id, index))
                .collect::<BTreeMap<_, _>>();
            track_rows
                .into_iter()
                .zip(track_artists)
                .map(|(row, artists)| {
                    let disc_index = *disc_indices
                        .get(&row.disc_id)
                        .expect("each track should have its disc loaded");
                    let artists = artists
                        .into_iter()
                        .map(|credit| {
                            ArtistCredit::from_storage(
                                credit.artist_id,
                                credit.credit_name,
                                credit.join_phrase,
                            )
                        })
                        .collect();

                    Track {
                        id: Some(row.id),
                        song_id: row.song_id,
                        track_number: row.track_number,
                        display_title: row.display_title,
                        duration: row.duration,
                        disc_index,
                        artists,
                    }
                })
                .collect()
        };
        let discs = discs
            .into_iter()
            .map(|release_disc::Model { id, name, .. }| DiscInput {
                id: Some(id),
                name,
            })
            .collect();

        let release_events = release_event::Entity::find()
            .filter(release_event::Column::ReleaseId.eq(id))
            .order_by_asc(release_event::Column::Position)
            .all(db)
            .await?
            .into_iter()
            .map(|row| row.event_id)
            .collect();
        let localized_titles = release_localized_title::Entity::find()
            .filter(release_localized_title::Column::ReleaseId.eq(id))
            .all(db)
            .await?;
        let links = release_link::Entity::find()
            .filter(release_link::Column::ReleaseId.eq(id))
            .order_by_asc(release_link::Column::Position)
            .all(db)
            .await?;

        let ReleaseText {
            title,
            localized_titles,
            links,
        } = ReleaseText::from_storage(id, model.title, localized_titles, links);

        Ok(Some(Self {
            title,
            release_type: model.release_type,
            release_date: DateWithPrecision::from_option(
                model.release_date,
                model.release_date_precision,
            ),
            recording_date_start: DateWithPrecision::from_option(
                model.recording_date_start,
                model.recording_date_start_precision,
            ),
            recording_date_end: DateWithPrecision::from_option(
                model.recording_date_end,
                model.recording_date_end_precision,
            ),
            artists,
            catalog_numbers,
            credits,
            discs,
            release_events,
            localized_titles,
            links,
            tracks,
        }))
    }
}

/// Serializes correction approvals for the same release.
#[infra_db::observe("release.correction_lock")]
async fn lock(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<bool, DatabaseError> {
    let locked = release::Entity::find_by_id(id)
        .select_only()
        .column(release::Column::Id)
        .lock(LockType::NoKeyUpdate)
        .into_tuple::<i32>()
        .one(tx)
        .await?;
    Ok(locked.is_some())
}

async fn update_localized_titles(
    tx: &DatabaseTransaction,
    id: i32,
    Changes { removed, added }: Changes<'_, LocalizedTitle>,
) -> Result<(), DbErr> {
    use release_localized_title::{Column, Entity};

    let delete = if removed.is_empty() {
        None
    } else {
        let keys =
            removed
                .into_iter()
                .map(|LocalizedTitle { language_id, title }| {
                    (*language_id, title.clone())
                });
        Some(
            Entity::delete_many()
                .filter(Column::ReleaseId.eq(id))
                .filter(
                    Expr::tuple([
                        Expr::col(Column::LanguageId).into(),
                        Expr::col(Column::Title).into(),
                    ])
                    .in_tuples(keys),
                )
                .into_query(),
        )
    };
    let backend = tx.get_database_backend();
    let statement = if added.is_empty() {
        let Some(delete) = delete else {
            return Ok(());
        };
        backend.build(&delete)
    } else {
        let mut insert =
            Entity::insert_many(localized_title_rows(id, added)).into_query();
        if let Some(delete) = delete {
            let mut removed = CommonTableExpression::new();
            removed.table_name(Alias::new("removed")).query(delete);
            insert.with_cte(removed);
        }
        backend.build(&insert)
    };
    tx.execute(statement).await?;
    Ok(())
}

async fn update_links(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[String],
    after: &[String],
) -> Result<(), DatabaseFailure> {
    let diff = ListDiff::by_key(before, after, String::as_str);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed = diff.removed.into_iter().cloned().collect::<Vec<_>>();
    let (urls, positions) = diff
        .changed
        .into_iter()
        .map(|edit| {
            Ok((
                after[edit.new_index].clone(),
                i32::try_from(edit.new_index)?,
            ))
        })
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM release_link
            WHERE release_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO release_link (release_id, url, position)
        SELECT $1, url, position
        FROM unnest($3::text[], $4::int[]) AS changed(url, position)
        ON CONFLICT (release_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), urls.into(), positions.into()],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("release.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let mut model = <release::ActiveModel as Default>::default();
    if baseline.title != proposed.title {
        model.title = Set(proposed.title.clone());
    }
    if baseline.release_type != proposed.release_type {
        model.release_type = Set(proposed.release_type);
    }
    if baseline.release_date != proposed.release_date {
        model.release_date = Set(proposed.release_date.map(|date| date.value));
        model.release_date_precision = Set(proposed
            .release_date
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.recording_date_start != proposed.recording_date_start {
        model.recording_date_start =
            Set(proposed.recording_date_start.map(|date| date.value));
        model.recording_date_start_precision = Set(proposed
            .recording_date_start
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.recording_date_end != proposed.recording_date_end {
        model.recording_date_end =
            Set(proposed.recording_date_end.map(|date| date.value));
        model.recording_date_end_precision = Set(proposed
            .recording_date_end
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if model.is_changed() {
        model.id = Set(id);
        model.update(tx).await?;
    }

    ordered::update_artists(tx, id, &baseline.artists, &proposed.artists)
        .await?;

    if baseline.catalog_numbers != proposed.catalog_numbers {
        ordered::update_catalog_numbers(tx, id, &proposed.catalog_numbers)
            .await?;
    }
    if baseline.credits != proposed.credits {
        ordered::update_credits(tx, id, &proposed.credits).await?;
    }

    update_release_events(
        tx,
        id,
        &baseline.release_events,
        &proposed.release_events,
    )
    .await?;
    update_localized_titles(
        tx,
        id,
        baseline
            .localized_titles
            .diff(&proposed.localized_titles)
            .collect(),
    )
    .await?;
    update_links(tx, id, &baseline.links, &proposed.links).await?;

    if baseline.discs != proposed.discs || baseline.tracks != proposed.tracks {
        ordered::update_discs_and_tracks(tx, id, &baseline, &proposed).await?;
    }

    Ok(())
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, BoxedError> {
    infra_db::trace("release.correction_apply", async {
        let (baseline, proposed) = decode_snapshots::<Snapshot>(
            &baseline_snapshot,
            proposed_snapshot,
        )?;
        if proposed
            .tracks
            .iter()
            .any(|track| track.disc_index >= proposed.discs.len())
        {
            return Err(
                "Track disc index out of bounds in proposed release snapshot"
                    .into(),
            );
        }

        if !lock(tx, id).await? {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = Snapshot::load(tx, id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        write_changes(tx, id, baseline, proposed).await?;
        Ok(ApplyOutcome::Applied)
    })
    .await
}
