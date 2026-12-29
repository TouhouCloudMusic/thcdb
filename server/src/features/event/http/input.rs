use domain::validation::ValidationError;
use event_core::EventDates;
use event_repo::mutation::NewEvent;

use crate::features::correction::input::{LocationInput, convert_list, links};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EventInput {
    name: String,
    short_description: Option<String>,
    description: Option<String>,
    location: Option<LocationInput>,
    dates: Option<EventDates>,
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
            dates: input.dates,
            alternative_names: input
                .alternative_names
                .map(convert_list)
                .transpose()?,
            links: input.links.map(links).transpose()?,
        })
    }
}
