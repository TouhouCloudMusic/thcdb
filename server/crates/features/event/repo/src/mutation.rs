use entity::sea_orm_active_enums::AlternativeNameType;
use entity::{event, event_alternative_name};
pub use event_core::NewEvent;
use event_core::Snapshot;
use infra_db::error::{DatabaseError, DatabaseFailure};
use infra_db::{DatabaseTransaction, PositionColumns, search_key};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, IntoActiveValue, Statement,
};

async fn create_alt_names(
    event_id: i32,
    alt_names: &[String],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    if alt_names.is_empty() {
        return Ok(());
    }

    let models = alt_names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            Ok(event_alternative_name::ActiveModel {
                id: NotSet,
                event_id: Set(event_id),
                position: Set(i32::try_from(index)?),
                name: Set(name.clone()),
                r#type: Set(AlternativeNameType::Alias),
                language_id: Set(None),
                search_key: Set(search_key(name)?),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    event_alternative_name::Entity::insert_many(models)
        .exec(tx)
        .await?;

    Ok(())
}

pub(crate) async fn apply_links(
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
            DELETE FROM event_link
            WHERE event_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO event_link (event_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (event_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("event.insert_with_relations")]
async fn create_event_and_relations(
    data: &Snapshot,
    tx: &DatabaseTransaction,
) -> Result<event::Model, DatabaseError> {
    let location = data.location().clone();
    let start = data.dates().map(|dates| dates.start());
    let end = data.dates().and_then(|dates| dates.end());
    let event = event::ActiveModel {
        id: NotSet,
        name: Set(data.name().to_owned()),
        short_description: Set(data.short_description().to_owned()),
        description: Set(data.description().to_owned()),
        start_date: Set(start.map(|date| date.value)),
        start_date_precision: start
            .map(|date| date.precision)
            .into_active_value(),
        end_date: Set(end.map(|date| date.value)),
        end_date_precision: end.map(|date| date.precision).into_active_value(),
        location_country: Set(location.country.map(Into::into)),
        location_province: Set(location.province.map(Into::into)),
        location_city: Set(location.city.map(Into::into)),
        search_key: Set(search_key(data.name())?),
    }
    .insert(tx)
    .await?;

    create_alt_names(event.id, data.alternative_names(), tx).await?;
    apply_links(tx, event.id, &[], data.links()).await?;

    Ok(event)
}

/// Inserts the current event in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: NewEvent,
) -> Result<i32, DatabaseError> {
    infra_db::trace("event.create", async {
        let snapshot = Snapshot::from(data);
        Ok(create_event_and_relations(&snapshot, tx).await?.id)
    })
    .await
}
