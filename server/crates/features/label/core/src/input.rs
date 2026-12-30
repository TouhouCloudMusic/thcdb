use catalog_model::input::{EntityIdent, Links, NewLocalizedName};
use domain::date::DateRange;
use domain::text::SearchTerms;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct NewLabel {
    pub name: EntityIdent,
    pub dates: Option<DateRange>,
    pub founders: Option<Vec<i32>>,
    pub localized_names: Option<Vec<NewLocalizedName>>,
    #[schema(value_type = Option<Vec<String>>)]
    pub search_terms: Option<SearchTerms>,
    pub links: Option<Links>,
}
