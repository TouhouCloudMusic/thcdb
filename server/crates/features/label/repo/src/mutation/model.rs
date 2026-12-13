use catalog_model::input::{EntityIdent, Links, NewLocalizedName};
use domain::date::DateWithPrecision;
use domain::validation::ValidationError;
use itertools::Itertools;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct NewLabel {
    pub name: EntityIdent,
    pub founded_date: Option<DateWithPrecision>,
    pub dissolved_date: Option<DateWithPrecision>,
    pub founders: Option<Vec<i32>>,
    pub localized_names: Option<Vec<NewLocalizedName>>,
    pub links: Option<Links>,
}

impl NewLabel {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if !self.founders.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "founders contains duplicate IDs",
            ));
        }
        if !self.localized_names.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "localized_names contains duplicate names for the same language",
            ));
        }
        Ok(())
    }
}
