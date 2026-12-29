use domain::date::{DateRange, DateWithPrecision};
use domain::location::Location;
use domain::validation::ValidationError;
pub use input::NewEvent;
use serde::{Deserialize, Serialize};
use serde_ext::EmptyAsNull;
use utoipa::ToSchema;

mod input;
#[cfg(test)]
mod tests;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ToSchema,
    macros::Getters,
)]
#[serde(try_from = "DateRange")]
pub struct EventDates {
    #[getter(copy)]
    start: DateWithPrecision,
    #[getter(copy)]
    end: Option<DateWithPrecision>,
}

impl EventDates {
    pub fn try_new(
        start: DateWithPrecision,
        end: Option<DateWithPrecision>,
    ) -> Result<Self, ValidationError> {
        if end.is_some_and(|end| end.value <= start.value) {
            return Err(ValidationError::new(
                "dates.end must be later than dates.start",
            ));
        }
        Ok(Self { start, end })
    }
}

impl TryFrom<DateRange> for EventDates {
    type Error = ValidationError;

    fn try_from(range: DateRange) -> Result<Self, Self::Error> {
        let start = range
            .start
            .ok_or_else(|| ValidationError::new("dates.start is required"))?;
        Self::try_new(start, range.end)
    }
}

#[derive(
    Serialize,
    Deserialize,
    macros::MergedFields,
    macros::MergeSnapshot,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = Event)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    name: String,
    #[getter(deref)]
    description: String,
    #[getter(deref)]
    short_description: String,
    #[getter(copy)]
    dates: Option<EventDates>,
    #[schema(value_type = Option<Location>)]
    #[serde(default)]
    #[builder(with = |location: Location| EmptyAsNull(location))]
    location: EmptyAsNull<Location>,
    #[getter(deref)]
    alternative_names: Vec<String>,
    #[merge(ordered)]
    #[getter(deref)]
    links: Vec<String>,
}

impl Snapshot {
    pub const fn location(&self) -> &Location {
        &self.location.0
    }
}

impl From<NewEvent> for Snapshot {
    fn from(input: NewEvent) -> Self {
        Self::builder()
            .name(input.name.into())
            .description(input.description.unwrap_or_default())
            .short_description(input.short_description.unwrap_or_default())
            .dates(input.dates)
            .location(input.location.unwrap_or_default())
            .alternative_names(
                input
                    .alternative_names
                    .unwrap_or_default()
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
            .links(input.links.unwrap_or_default().into())
            .build()
    }
}
