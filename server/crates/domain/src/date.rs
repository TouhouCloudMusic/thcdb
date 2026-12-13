use chrono::NaiveDate;
pub use entity::sea_orm_active_enums::DatePrecision;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema,
)]
pub struct DateWithPrecision {
    pub value: NaiveDate,
    pub precision: DatePrecision,
}

impl DateWithPrecision {
    pub const fn destruct(self) -> (NaiveDate, DatePrecision) {
        (self.value, self.precision)
    }

    pub const fn from_option(
        value: Option<NaiveDate>,
        precision: DatePrecision,
    ) -> Option<Self> {
        match value {
            Some(value) => Some(Self { value, precision }),
            None => None,
        }
    }
}

impl From<(NaiveDate, DatePrecision)> for DateWithPrecision {
    fn from((value, precision): (NaiveDate, DatePrecision)) -> Self {
        Self { value, precision }
    }
}
