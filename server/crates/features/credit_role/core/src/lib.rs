mod input;

use std::collections::HashSet;

use domain::validation::ValidationError;
pub use input::NewCreditRole;
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;

#[derive(
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    macros::MergedFields,
    macros::MergeSnapshot,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = CreditRole)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    name: String,
    #[getter(deref)]
    short_description: String,
    #[getter(deref)]
    description: String,
    #[schema(value_type = Vec<i32>)]
    #[merge(groups_by = |id| *id)]
    #[getter(borrow)]
    inherits: SortedSet<i32>,
}

impl Snapshot {
    pub fn super_role_ids(&self) -> impl Iterator<Item = i32> {
        self.inherits.iter().copied()
    }
}

impl TryFrom<NewCreditRole> for Snapshot {
    type Error = ValidationError;

    fn try_from(input: NewCreditRole) -> Result<Self, Self::Error> {
        let super_roles = input.super_roles.unwrap_or_default();
        if super_roles.iter().collect::<HashSet<_>>().len() != super_roles.len()
        {
            return Err(ValidationError::new(
                "super_roles contains duplicate IDs",
            ));
        }

        Ok(Self::builder()
            .name(input.name.into())
            .short_description(input.short_description.unwrap_or_default())
            .description(input.description.unwrap_or_default())
            .inherits(SortedSet::from_unsorted(super_roles))
            .build())
    }
}
