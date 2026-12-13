use catalog_model::diagnostics::warn_invalid_ident;
use domain::date::DateWithPrecision;
use domain::location::Location;
use entity::event;
use entity::sea_orm_active_enums::DatePrecision;
use infra_db::error::{DatabaseError, DatabaseResultExt};
use sea_orm::{ConnectionTrait, DerivePartialModel, Select};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct EventListItem {
    pub id: i32,
    pub name: String,
    pub start_date: Option<DateWithPrecision>,
    pub end_date: Option<DateWithPrecision>,
    pub location: Location,
    pub short_description: String,
}

#[derive(DerivePartialModel)]
#[sea_orm(entity = "event::Entity", from_query_result)]
pub struct EventRow {
    id: i32,
    name: String,
    short_description: String,
    start_date: Option<chrono::NaiveDate>,
    start_date_precision: DatePrecision,
    end_date: Option<chrono::NaiveDate>,
    end_date_precision: DatePrecision,
    location_country: Option<String>,
    location_province: Option<String>,
    location_city: Option<String>,
}

impl From<EventRow> for EventListItem {
    fn from(event: EventRow) -> Self {
        warn_invalid_ident("event", event.id, "name", &event.name);
        Self {
            id: event.id,
            name: event.name,
            start_date: DateWithPrecision::from_option(
                event.start_date,
                event.start_date_precision,
            ),
            end_date: DateWithPrecision::from_option(
                event.end_date,
                event.end_date_precision,
            ),
            location: Location::new_unchecked(
                event.location_country,
                event.location_province,
                event.location_city,
            ),
            short_description: event.short_description,
        }
    }
}

#[infra_db::observe("event.find_list_items")]
pub async fn load_list(
    select: Select<event::Entity>,
    db: &impl ConnectionTrait,
) -> Result<Vec<EventListItem>, DatabaseError> {
    let events = select
        .into_partial_model::<EventRow>()
        .all(db)
        .await
        .db_context("load event list items")?;
    Ok(events.into_iter().map(Into::into).collect())
}
