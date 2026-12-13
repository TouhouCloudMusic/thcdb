use libfp::Empty;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::text::NonBlankString;

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema,
)]
pub struct Location {
    pub country: Option<NonBlankString>,
    pub province: Option<NonBlankString>,
    pub city: Option<NonBlankString>,
}

impl Location {
    pub fn new_unchecked(
        country: Option<String>,
        province: Option<String>,
        city: Option<String>,
    ) -> Self {
        Self {
            country: country.map(NonBlankString::new_unchecked),
            province: province.map(NonBlankString::new_unchecked),
            city: city.map(NonBlankString::new_unchecked),
        }
    }
}

impl Empty for Location {
    fn is_empty(&self) -> bool {
        matches!(
            self,
            Self {
                country: None,
                province: None,
                city: None,
            }
        )
    }
}
