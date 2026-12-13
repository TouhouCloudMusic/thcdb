use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use domain::date::DateWithPrecision;
use domain::location::Location;
use entity::{event, event_alternative_name, event_link};
use libfp::Empty;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct AlternativeName {
    pub id: i32,
    pub name: String,
}

#[serde_with::apply(
    Vec      => #[serde(skip_serializing_if = "Vec::is_empty")],
    Option   => #[serde(skip_serializing_if = "Option::is_none")],
    Location => #[serde(skip_serializing_if = "Location::is_empty")]
)]
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Event {
    pub id: i32,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub short_description: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub location: Location,
    pub start_date: Option<DateWithPrecision>,
    pub end_date: Option<DateWithPrecision>,
    pub alternative_names: Vec<AlternativeName>,
    pub links: Vec<String>,
}

impl Event {
    pub(super) fn from_storage(
        event: event::Model,
        alt_names: Vec<event_alternative_name::Model>,
        links: Vec<event_link::Model>,
    ) -> Self {
        let id = event.id;
        warn_invalid_ident("event", id, "name", &event.name);
        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("event", id, index, &link.url);
                link.url
            })
            .collect();
        let alternative_names = alt_names
            .into_iter()
            .map(|row| {
                warn_invalid_ident("event", id, "alternative_names", &row.name);
                AlternativeName {
                    id: row.id,
                    name: row.name,
                }
            })
            .collect();

        Self {
            id,
            name: event.name,
            short_description: event.short_description,
            description: event.description,
            location: Location::new_unchecked(
                event.location_country,
                event.location_province,
                event.location_city,
            ),
            start_date: DateWithPrecision::from_option(
                event.start_date,
                event.start_date_precision,
            ),
            end_date: DateWithPrecision::from_option(
                event.end_date,
                event.end_date_precision,
            ),
            alternative_names,
            links,
        }
    }
}
