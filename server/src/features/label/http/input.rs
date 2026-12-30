use domain::date::DateRange;
use domain::text::SearchTerms;
use domain::validation::ValidationError;
use label_repo::mutation::NewLabel;

use crate::features::correction::input::{
    LocalizedNameInput, convert_list, links,
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LabelInput {
    name: String,
    dates: Option<DateRange>,
    founders: Option<Vec<i32>>,
    localized_names: Option<Vec<LocalizedNameInput>>,
    search_terms: Option<SearchTerms>,
    links: Option<Vec<String>>,
}

impl TryFrom<LabelInput> for NewLabel {
    type Error = ValidationError;

    fn try_from(input: LabelInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            dates: input.dates,
            founders: input.founders,
            localized_names: input
                .localized_names
                .map(convert_list)
                .transpose()?,
            search_terms: input.search_terms,
            links: input.links.map(links).transpose()?,
        })
    }
}
