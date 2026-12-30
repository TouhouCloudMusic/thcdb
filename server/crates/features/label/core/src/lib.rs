use std::collections::HashSet;

use catalog_model::value::LocalizedName;
use domain::date::DateRange;
use domain::text::SearchTerms;
use domain::validation::ValidationError;
pub use input::NewLabel;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use serde_ext::EmptyAsNull;
use sorted_vec::SortedSet;

mod input;
#[cfg(test)]
mod tests;

#[derive(
    Serialize,
    Deserialize,
    macros::MergedFields,
    macros::MergeSnapshot,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = Label)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    name: String,
    #[schema(value_type = Option<DateRange>)]
    #[serde(default)]
    #[builder(with = |dates: DateRange| EmptyAsNull(dates))]
    dates: EmptyAsNull<DateRange>,
    #[merge(ordered)]
    #[getter(deref)]
    founders: Vec<i32>,
    #[schema(value_type = Vec<LocalizedName>)]
    #[merge(groups_by = |name| name.language_id)]
    #[getter(borrow)]
    localized_names: SortedSet<LocalizedName>,
    #[schema(value_type = Vec<String>)]
    #[serde(default)]
    #[merge(with = catalog_model::merge::merge_search_terms)]
    #[getter(borrow)]
    search_terms: SearchTerms,
    #[merge(ordered)]
    #[getter(deref)]
    links: Vec<String>,
}

impl Snapshot {
    pub const fn dates(&self) -> DateRange {
        self.dates.0
    }

    pub fn founder_ids(&self) -> HashSet<i32> {
        self.founders.iter().copied().collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.localized_names
            .iter()
            .map(|name| name.language_id)
            .collect()
    }
}

impl TryFrom<NewLabel> for Snapshot {
    type Error = ValidationError;

    fn try_from(input: NewLabel) -> Result<Self, Self::Error> {
        let founders = input.founders.unwrap_or_default();
        if !founders.iter().all_unique() {
            return Err(ValidationError::new(
                "founders contains duplicate IDs",
            ));
        }

        let localized_names = input.localized_names.unwrap_or_default();
        if !localized_names.iter().all_unique() {
            return Err(ValidationError::new(
                "localized_names contains duplicate names for the same language",
            ));
        }

        Ok(Self::builder()
            .name(input.name.into())
            .dates(input.dates.unwrap_or_default())
            .founders(founders)
            .localized_names(
                localized_names
                    .into_iter()
                    .map(LocalizedName::from)
                    .collect(),
            )
            .search_terms(input.search_terms.unwrap_or_default())
            .links(input.links.unwrap_or_default().into())
            .build())
    }
}
