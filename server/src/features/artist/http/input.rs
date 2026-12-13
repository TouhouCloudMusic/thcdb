use artist_repo::mutation::{NewArtist, NewMembership};
use domain::date::DateWithPrecision;
use domain::validation::ValidationError;
use entity::enums::ArtistType;

use crate::features::correction::input::{
    LocalizedNameInput, LocationInput, convert_list, links,
};

#[derive(serde::Deserialize)]
pub(super) struct ArtistInput {
    name: String,
    artist_type: ArtistType,
    aliases: Option<Vec<i32>>,
    text_aliases: Option<Vec<String>>,
    start_date: Option<DateWithPrecision>,
    end_date: Option<DateWithPrecision>,
    links: Option<Vec<String>>,
    localized_names: Option<Vec<LocalizedNameInput>>,
    start_location: Option<LocationInput>,
    current_location: Option<LocationInput>,
    memberships: Option<Vec<NewMembership>>,
}

impl TryFrom<ArtistInput> for NewArtist {
    type Error = ValidationError;

    fn try_from(input: ArtistInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            artist_type: input.artist_type,
            aliases: input.aliases,
            text_aliases: input.text_aliases.map(convert_list).transpose()?,
            start_date: input.start_date,
            end_date: input.end_date,
            links: input.links.map(links).transpose()?,
            localized_names: input
                .localized_names
                .map(convert_list)
                .transpose()?,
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
