use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateRange, DateWithPrecision};
use domain::location::Location;
use entity::{event, event_alternative_name, event_link};
use event_core::EventDates;
pub use event_core::Snapshot;
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use infra_db::{
    AlternativeNameRow, DatabaseTransaction, OrderedRowChanges, search_key,
};
use infra_error::BoxedError;
use libfp::EmptyExt;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Statement,
};
use sea_query::LockType;

use crate::mutation::{NewEvent, apply_links};

#[infra_db::observe("event.correction.snapshot")]
pub async fn load(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
    let Some(event) = event::Entity::find_by_id(id).one(db).await? else {
        return Ok(None);
    };

    let alternative_names = load_alternative_names(db, id).await?;

    let links = event_link::Entity::find()
        .filter(event_link::Column::EventId.eq(id))
        .order_by_asc(event_link::Column::Position)
        .all(db)
        .await?;

    warn_invalid_ident("event", id, "name", &event.name);
    let alternative_names = alternative_names
        .into_iter()
        .map(|AlternativeNameRow { name, .. }| {
            warn_invalid_ident("event", id, "alternative_names", &name);
            name
        })
        .collect();

    let location = Location::new_unchecked(
        event.location_country,
        event.location_province,
        event.location_city,
    );

    let links = links
        .into_iter()
        .enumerate()
        .map(|(index, link)| {
            warn_invalid_link("event", id, index, &link.url);
            link.url
        })
        .collect();

    let dates = DateRange {
        start: DateWithPrecision::from_option(
            event.start_date,
            event.start_date_precision,
        ),
        end: DateWithPrecision::from_option(
            event.end_date,
            event.end_date_precision,
        ),
    }
    .into_option()
    .map(EventDates::try_from)
    .transpose()
    .map_err(|error| {
        DatabaseFailure::internal(format!(
            "invalid dates for event #{id}: {error}"
        ))
    })?;

    Ok(Some(
        Snapshot::builder()
            .name(event.name)
            .description(event.description)
            .short_description(event.short_description)
            .dates(dates)
            .location(location)
            .alternative_names(alternative_names)
            .links(links)
            .build(),
    ))
}

async fn load_alternative_names(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<Vec<AlternativeNameRow>, DbErr> {
    event_alternative_name::Entity::find()
        .filter(event_alternative_name::Column::EventId.eq(id))
        .select_only()
        .column(event_alternative_name::Column::Id)
        .column(event_alternative_name::Column::Name)
        .order_by_asc(event_alternative_name::Column::Position)
        .into_model::<AlternativeNameRow>()
        .all(db)
        .await
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewEvent,
) -> Result<Option<Snapshot>, DatabaseError> {
    if !event::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check event correction target")?
    {
        return Ok(None);
    }

    Ok(Some(Snapshot::from(input)))
}

#[infra_db::observe("event.correction.lock")]
async fn lock(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<bool, DatabaseError> {
    let locked = event::Entity::find_by_id(id)
        .lock(LockType::NoKeyUpdate)
        .one(tx)
        .await?;
    Ok(locked.is_some())
}

async fn apply_alternative_names(
    tx: &DatabaseTransaction,
    id: i32,
    after: &[String],
) -> Result<(), DatabaseFailure> {
    let OrderedRowChanges {
        removed,
        moved,
        added,
    } = OrderedRowChanges::between(
        load_alternative_names(tx, id).await?,
        after,
    )?;
    let (moved_ids, positions): (Vec<_>, Vec<_>) =
        moved.into_iter().map(|row| (row.id, row.position)).unzip();
    let (new_positions, names): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|row| (row.position, row.name.to_owned()))
        .unzip();
    let search_keys = names
        .iter()
        .map(|name| search_key(name))
        .collect::<Result<Vec<_>, _>>()?;
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM event_alternative_name
            WHERE event_id = $1 AND id = ANY($2::int[])
        ), moved AS (
            UPDATE event_alternative_name AS n SET position = target.pos
            FROM unnest($3::int[], $4::int[]) AS target(id, pos)
            WHERE n.event_id = $1 AND n.id = target.id
        )
        INSERT INTO event_alternative_name (event_id, position, name, search_key, type)
        SELECT $1, pos, name, search_key, 'Alias'
        FROM unnest($5::int[], $6::text[], $7::text[]) AS added(pos, name, search_key)",
        [
            id.into(),
            removed.into(),
            moved_ids.into(),
            positions.into(),
            new_positions.into(),
            names.into(),
            search_keys.into(),
        ],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("event.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let mut event = event::ActiveModel {
        id: Unchanged(id),
        ..Default::default()
    };
    if baseline.name() != proposed.name() {
        event.name = Set(proposed.name().to_owned());
        event.search_key = Set(search_key(proposed.name())?);
    }
    if baseline.short_description() != proposed.short_description() {
        event.short_description = Set(proposed.short_description().to_owned());
    }
    if baseline.description() != proposed.description() {
        event.description = Set(proposed.description().to_owned());
    }
    if baseline.dates() != proposed.dates() {
        let start = proposed.dates().map(|dates| dates.start());
        let end = proposed.dates().and_then(|dates| dates.end());
        event.start_date = Set(start.map(|date| date.value));
        event.start_date_precision =
            Set(start.map_or(DatePrecision::Day, |date| date.precision));
        event.end_date = Set(end.map(|date| date.value));
        event.end_date_precision =
            Set(end.map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.location() != proposed.location() {
        let location = proposed.location().clone();
        event.location_country = Set(location.country.map(Into::into));
        event.location_province = Set(location.province.map(Into::into));
        event.location_city = Set(location.city.map(Into::into));
    }
    if event.is_changed() {
        event.update(tx).await?;
    }

    if baseline.alternative_names() != proposed.alternative_names() {
        apply_alternative_names(tx, id, proposed.alternative_names()).await?;
    }

    apply_links(tx, id, baseline.links(), proposed.links()).await?;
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
    infra_db::trace("event.correction.apply", async {
        let (baseline, proposed) = decode_snapshots::<Snapshot>(
            &baseline_snapshot,
            proposed_snapshot,
        )?;

        if !lock(tx, id).await? {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = load(tx, id).await? else {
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
