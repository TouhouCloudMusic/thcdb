use std::collections::BTreeMap;

use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::value::{ArtistCredit, LocalizedTitle};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateRange, DateWithPrecision};
use domain::text::SearchTerms;
use entity::{
    release, release_alternative_title, release_artist, release_catalog_number,
    release_credit, release_disc, release_event, release_link, release_track,
    release_track_artist,
};
use infra_db::error::{DatabaseError, DatabaseFailure};
use infra_db::{DatabaseTransaction, PositionColumns, search_key};
use infra_error::BoxedError;
use sea_orm::ActiveValue::Set;
use sea_orm::sea_query::LockType;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    LoaderTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait, Statement,
};
use sea_query::{Alias, CommonTableExpression, Expr};
use sorted_vec::Changes;

pub use crate::mutation::Snapshot;
use crate::mutation::{
    self, DiscInput, SEARCH_TERMS, Track, localized_title_rows,
    update_release_events,
};

mod ordered;

#[infra_db::observe("release.correction_snapshot")]
pub async fn load(
    db: &DatabaseTransaction,
    id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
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
        .map(mutation::mapper::catalog_number)
        .collect();
    let credits = release_credit::Entity::find()
        .filter(release_credit::Column::ReleaseId.eq(id))
        .order_by_asc(release_credit::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(mutation::mapper::credit)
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
    let alternative_titles = release_alternative_title::Entity::find()
        .filter(release_alternative_title::Column::ReleaseId.eq(id))
        .order_by_asc(release_alternative_title::Column::Position)
        .order_by_asc(release_alternative_title::Column::Id)
        .all(db)
        .await?;
    let links = release_link::Entity::find()
        .filter(release_link::Column::ReleaseId.eq(id))
        .order_by_asc(release_link::Column::Position)
        .all(db)
        .await?;

    let mut localized_titles = Vec::new();
    let mut search_terms = Vec::new();
    for row in alternative_titles {
        if let Some(language_id) = row.language_id {
            warn_invalid_ident("release", id, "localized_title", &row.title);
            localized_titles.push(LocalizedTitle {
                language_id,
                title: row.title,
            });
        } else {
            search_terms.push(row.title);
        }
    }
    let search_terms = SearchTerms::try_from(search_terms)
        .map_err(DatabaseFailure::internal)?;

    warn_invalid_ident("release", id, "title", &model.title);
    let links = links
        .into_iter()
        .enumerate()
        .map(|(index, link)| {
            warn_invalid_link("release", id, index, &link.url);
            link.url
        })
        .collect();

    let recording_period = DateRange {
        start: DateWithPrecision::from_option(
            model.recording_date_start,
            model.recording_date_start_precision,
        ),
        end: DateWithPrecision::from_option(
            model.recording_date_end,
            model.recording_date_end_precision,
        ),
    };

    Ok(Some(
        Snapshot::builder()
            .title(model.title)
            .release_type(model.release_type)
            .release_date(DateWithPrecision::from_option(
                model.release_date,
                model.release_date_precision,
            ))
            .recording_period(recording_period)
            .artists(artists)
            .catalog_numbers(catalog_numbers)
            .credits(credits)
            .discs(discs)
            .release_events(release_events)
            .localized_titles(localized_titles.into())
            .search_terms(search_terms)
            .links(links)
            .tracks(tracks)
            .build(),
    ))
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
    use release_alternative_title::{Column, Entity};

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
            Entity::insert_many(localized_title_rows(id, added)?).into_query();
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
    let Some(columns) = PositionColumns::between(before, after)? else {
        return Ok(());
    };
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
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("release.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &Snapshot,
    proposed: &Snapshot,
) -> Result<(), DatabaseError> {
    let mut model = <release::ActiveModel as Default>::default();
    if baseline.title() != proposed.title() {
        model.title = Set(proposed.title().to_owned());
        model.search_key = Set(search_key(proposed.title())?);
    }
    if baseline.release_type() != proposed.release_type() {
        model.release_type = Set(proposed.release_type());
    }
    if baseline.release_date() != proposed.release_date() {
        model.release_date =
            Set(proposed.release_date().map(|date| date.value));
        model.release_date_precision = Set(proposed
            .release_date()
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.recording_period() != proposed.recording_period() {
        mutation::mapper::set_recording_period(
            &mut model,
            proposed.recording_period(),
        );
    }
    if model.is_changed() {
        model.id = Set(id);
        model.update(tx).await?;
    }

    ordered::update_artists(tx, id, baseline.artists(), proposed.artists())
        .await?;

    if baseline.catalog_numbers() != proposed.catalog_numbers() {
        ordered::update_catalog_numbers(tx, id, proposed.catalog_numbers())
            .await?;
    }
    if baseline.credits() != proposed.credits() {
        ordered::update_credits(tx, id, proposed.credits()).await?;
    }

    update_release_events(
        tx,
        id,
        baseline.release_events(),
        proposed.release_events(),
    )
    .await?;
    update_localized_titles(
        tx,
        id,
        baseline
            .localized_titles()
            .diff(proposed.localized_titles())
            .collect(),
    )
    .await?;
    SEARCH_TERMS
        .apply(tx, id, baseline.search_terms(), proposed.search_terms())
        .await?;
    update_links(tx, id, baseline.links(), proposed.links()).await?;

    if baseline.discs() != proposed.discs()
        || baseline.tracks() != proposed.tracks()
    {
        ordered::update_discs_and_tracks(tx, id, baseline, proposed).await?;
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
        proposed.validate_track_discs()?;

        if !lock(tx, id).await? {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = load(tx, id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        write_changes(tx, id, &baseline, &proposed).await?;
        Ok(ApplyOutcome::Applied)
    })
    .await
}
