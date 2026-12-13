use domain::date::DateWithPrecision;
use domain::validation::ValidationError;
use label_repo::mutation::NewLabel;

use crate::features::correction::input::{
    LocalizedNameInput, convert_list, links,
};

#[derive(serde::Deserialize)]
pub(super) struct LabelInput {
    name: String,
    founded_date: Option<DateWithPrecision>,
    dissolved_date: Option<DateWithPrecision>,
    founders: Option<Vec<i32>>,
    localized_names: Option<Vec<LocalizedNameInput>>,
    links: Option<Vec<String>>,
}

impl TryFrom<LabelInput> for NewLabel {
    type Error = ValidationError;

    fn try_from(input: LabelInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            founded_date: input.founded_date,
            dissolved_date: input.dissolved_date,
            founders: input.founders,
            localized_names: input
                .localized_names
                .map(convert_list)
                .transpose()?,
            links: input.links.map(links).transpose()?,
        })
    }
}
