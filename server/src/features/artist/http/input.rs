use artist_core::{ArtistForm, NewMembership};
use domain::date::DateRange;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use serde_with::DefaultOnNull;

use crate::features::correction::input::{
    LocalizedNameInput, LocationInput, convert_list, links,
};

#[cfg(test)]
mod tests;

#[serde_with::apply(
    Vec =>
        #[serde(default)]
        #[serde_as(deserialize_as = "DefaultOnNull")],
)]
#[serde_with::serde_as]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArtistInput {
    name: String,
    artist_type: ArtistType,
    aliases: Vec<i32>,
    text_aliases: Option<Vec<String>>,
    dates: Option<DateRange>,
    links: Vec<String>,
    localized_names: Vec<LocalizedNameInput>,
    start_location: Option<LocationInput>,
    current_location: Option<LocationInput>,
    memberships: Vec<NewMembership>,
}

impl TryFrom<ArtistInput> for ArtistForm {
    type Error = ValidationError;

    fn try_from(input: ArtistInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            artist_type: input.artist_type,
            aliases: input.aliases,
            text_aliases: input.text_aliases.map(convert_list).transpose()?,
            dates: input.dates,
            links: links(input.links)?,
            localized_names: convert_list(input.localized_names)?,
            start_location: input
                .start_location
                .map(TryInto::try_into)
                .transpose()?,
            current_location: input
                .current_location
                .map(TryInto::try_into)
                .transpose()?,
            memberships: input.memberships,
        })
    }
}
