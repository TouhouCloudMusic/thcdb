use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::date::{DatePrecision, DateWithPrecision};
use domain::location::Location;
use entity::{event, event_alternative_name, event_link};
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::{AlternativeNameRow, DatabaseTransaction, OrderedRowChanges};
use infra_error::BoxedError;
use libfp::EmptyExt;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Statement,
};
use sea_query::LockType;
use serde::{Deserialize, Serialize};

use crate::mutation::{NewEvent, apply_links};

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    name: String,
    description: String,
    short_description: String,
    start_date: Option<DateWithPrecision>,
    end_date: Option<DateWithPrecision>,
    location: Option<Location>,
    alternative_names: Vec<String>,
    links: Vec<String>,
}

impl Snapshot {
    #[infra_db::observe("event.correction.snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(event) = event::Entity::find_by_id(id).one(db).await? else {
            return Ok(None);
        };

        let alternative_names = load_alternative_names(db, id).await?;

        let links = event_link::Entity::find()
            .filter(event_link::Column::EventId.eq(id))
            .order_by_asc(event_link::Column::Position)
            .all(db)
            .await?;

        Ok(Some(Self::from_storage(event, alternative_names, links)))
    }

    fn from_storage(
        event: event::Model,
        alternative_names: Vec<AlternativeNameRow>,
        links: Vec<event_link::Model>,
    ) -> Self {
        let id = event.id;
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
        )
        .into_option();

        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("event", id, index, &link.url);
                link.url
            })
            .collect();

        Self {
            name: event.name,
            description: event.description,
            short_description: event.short_description,
            start_date: DateWithPrecision::from_option(
                event.start_date,
                event.start_date_precision,
            ),
            end_date: DateWithPrecision::from_option(
                event.end_date,
                event.end_date_precision,
            ),
            location,
            alternative_names,
            links,
        }
    }
}

impl From<NewEvent> for Snapshot {
    fn from(
        NewEvent {
            name,
            short_description,
            description,
            location,
            start_date,
            end_date,
            alternative_names,
            links,
        }: NewEvent,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.unwrap_or_default(),
            short_description: short_description.unwrap_or_default(),
            start_date,
            end_date,
            location: location.and_then(Location::into_option),
            alternative_names: alternative_names
                .unwrap_or_default()
                .into_iter()
                .map(String::from)
                .collect(),
            links: links.unwrap_or_default().into(),
        }
    }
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
) -> Result<Option<Snapshot>, MutationError> {
    if !event::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check event correction target")?
    {
        return Ok(None);
    }

    input.validate()?;
    Ok(Some(input.into()))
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
        INSERT INTO event_alternative_name (event_id, position, name, type)
        SELECT $1, pos, name, 'Alias'
        FROM unnest($5::int[], $6::text[]) AS added(pos, name)",
        [
            id.into(),
            removed.into(),
            moved_ids.into(),
            positions.into(),
            new_positions.into(),
            names.into(),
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
    if baseline.name != proposed.name {
        event.name = Set(proposed.name);
    }
    if baseline.short_description != proposed.short_description {
        event.short_description = Set(proposed.short_description);
    }
    if baseline.description != proposed.description {
        event.description = Set(proposed.description);
    }
    if baseline.start_date != proposed.start_date {
        event.start_date = Set(proposed.start_date.map(|date| date.value));
        event.start_date_precision = Set(proposed
            .start_date
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.end_date != proposed.end_date {
        event.end_date = Set(proposed.end_date.map(|date| date.value));
        event.end_date_precision = Set(proposed
            .end_date
            .map_or(DatePrecision::Day, |date| date.precision));
    }
    if baseline.location != proposed.location {
        let location = proposed.location.unwrap_or_default();
        event.location_country = Set(location.country.map(Into::into));
        event.location_province = Set(location.province.map(Into::into));
        event.location_city = Set(location.city.map(Into::into));
    }
    if event.is_changed() {
        event.update(tx).await?;
    }

    if baseline.alternative_names != proposed.alternative_names {
        apply_alternative_names(tx, id, &proposed.alternative_names).await?;
    }

    apply_links(tx, id, &baseline.links, &proposed.links).await?;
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
