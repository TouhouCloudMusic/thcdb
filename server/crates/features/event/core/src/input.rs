use catalog_model::input::{EntityIdent, Links};
use domain::location::Location;
use serde::Deserialize;
use utoipa::ToSchema;

use super::EventDates;

#[derive(Deserialize, ToSchema)]
pub struct NewEvent {
    pub name: EntityIdent,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub location: Option<Location>,
    pub dates: Option<EventDates>,
    pub alternative_names: Option<Vec<EntityIdent>>,
    pub links: Option<Links>,
}
