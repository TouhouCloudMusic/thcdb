use catalog_model::input::{EntityIdent, Links};
use domain::date::DateWithPrecision;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::AlternativeNameType;
use entity::{event, event_alternative_name};
use garde::Validate;
use infra_db::error::{DatabaseError, DatabaseFailure, MutationError};
use infra_db::{DatabaseTransaction, ListDiff};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, IntoActiveValue, Statement,
};
use serde::Deserialize;
use utoipa::ToSchema;

fn validate_end_date(
    start: Option<&DateWithPrecision>,
) -> impl FnOnce(&Option<DateWithPrecision>, &()) -> garde::Result + '_ {
    move |end, ()| match (start, end.as_ref()) {
        (_, None) => Ok(()),
        (Some(start), Some(end)) => {
            if end.value > start.value {
                Ok(())
            } else {
                Err(garde::Error::new("end_date must be later than start_date"))
            }
        }
        (None, Some(_)) => Err(garde::Error::new(
            "end_date requires start_date when provided",
        )),
    }
}

#[derive(Validate, Deserialize, ToSchema)]
pub struct NewEvent {
    #[garde(skip)]
    pub name: EntityIdent,
    #[garde(skip)]
    pub short_description: Option<String>,
    #[garde(skip)]
    pub description: Option<String>,
    #[garde(skip)]
    pub location: Option<Location>,
    #[garde(skip)]
    pub start_date: Option<DateWithPrecision>,
    #[garde(custom(validate_end_date(self.start_date.as_ref())))]
    pub end_date: Option<DateWithPrecision>,
    #[garde(skip)]
    pub alternative_names: Option<Vec<EntityIdent>>,
    #[garde(skip)]
    pub links: Option<Links>,
}

impl NewEvent {
    pub(crate) fn validate(&self) -> Result<(), ValidationError> {
        Validate::validate(self)
            .map_err(|error| ValidationError::new(error.to_string()))
    }
}

impl From<&NewEvent> for event::ActiveModel {
    fn from(data: &NewEvent) -> Self {
        let location = data.location.clone().unwrap_or_default();
        Self {
            id: NotSet,
            name: Set(data.name.to_string()),
            short_description: Set(data
                .short_description
                .clone()
                .unwrap_or_default()),
            description: Set(data.description.clone().unwrap_or_default()),
            start_date: Set(data.start_date.map(|d| d.value)),
            start_date_precision: data
                .start_date
                .map(|d| d.precision)
                .into_active_value(),
            end_date: Set(data.end_date.map(|d| d.value)),
            end_date_precision: data
                .end_date
                .map(|d| d.precision)
                .into_active_value(),
            location_country: Set(location.country.map(Into::into)),
            location_province: Set(location.province.map(Into::into)),
            location_city: Set(location.city.map(Into::into)),
        }
    }
}

async fn create_alt_names(
    event_id: i32,
    alt_names: &[EntityIdent],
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
                name: Set(name.to_string()),
                r#type: Set(AlternativeNameType::Alias),
                language_id: Set(None),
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
    let diff = ListDiff::by_key(before, after, String::as_str);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed: Vec<_> = diff.removed.into_iter().cloned().collect();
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
            DELETE FROM event_link
            WHERE event_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO event_link (event_id, url, position)
        SELECT $1, url, pos FROM unnest($3::text[], $4::int[]) AS changed(url, pos)
        ON CONFLICT (event_id, url) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), urls.into(), positions.into()],
    ))
    .await?;
    Ok(())
}

#[infra_db::observe("event.insert_with_relations")]
async fn create_event_and_relations(
    data: &NewEvent,
    tx: &DatabaseTransaction,
) -> Result<event::Model, DatabaseError> {
    let event = event::ActiveModel::from(data).insert(tx).await?;

    if let Some(alt_names) = &data.alternative_names {
        create_alt_names(event.id, alt_names, tx).await?;
    }
    apply_links(tx, event.id, &[], data.links.as_deref().unwrap_or_default())
        .await?;

    Ok(event)
}

/// Inserts the current event in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: &NewEvent,
) -> Result<i32, MutationError> {
    infra_db::trace("event.create", async {
        data.validate()?;
        Ok(create_event_and_relations(data, tx).await?.id)
    })
    .await
}
