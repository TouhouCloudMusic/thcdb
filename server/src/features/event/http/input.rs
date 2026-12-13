use domain::date::DateWithPrecision;
use domain::validation::ValidationError;
use event_repo::mutation::NewEvent;

use crate::features::correction::input::{LocationInput, convert_list, links};

#[derive(serde::Deserialize)]
pub(super) struct EventInput {
    name: String,
    short_description: Option<String>,
    description: Option<String>,
    location: Option<LocationInput>,
    start_date: Option<DateWithPrecision>,
    end_date: Option<DateWithPrecision>,
    alternative_names: Option<Vec<String>>,
    links: Option<Vec<String>>,
}

impl TryFrom<EventInput> for NewEvent {
    type Error = ValidationError;

    fn try_from(input: EventInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            short_description: input.short_description,
            description: input.description,
            location: input.location.map(TryInto::try_into).transpose()?,
            start_date: input.start_date,
            end_date: input.end_date,
            alternative_names: input
                .alternative_names
                .map(convert_list)
                .transpose()?,
            links: input.links.map(links).transpose()?,
        })
    }
}
