use catalog_model::input::{EntityIdent, Links, NewLocalizedName};
use domain::date::DateRange;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct NewLabel {
    pub name: EntityIdent,
    pub dates: Option<DateRange>,
    pub founders: Option<Vec<i32>>,
    pub localized_names: Option<Vec<NewLocalizedName>>,
    pub links: Option<Links>,
}
