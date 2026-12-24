pub(super) mod json;

use catalog_model::input::{ArtistCredit, Links, NewLocalizedName};
use domain::location::Location;
use domain::text::NonBlankString;
use domain::url::HttpUrl;
use domain::validation::ValidationError;
use serde::Deserialize;

pub(crate) fn convert_list<T, U>(
    values: Vec<T>,
) -> Result<Vec<U>, ValidationError>
where
    U: TryFrom<T, Error = ValidationError>,
{
    values.into_iter().map(U::try_from).collect()
}

pub(crate) fn links(values: Vec<String>) -> Result<Links, ValidationError> {
    values
        .into_iter()
        .map(|value| value.parse::<HttpUrl>())
        .collect::<Result<Links, _>>()
        .map_err(ValidationError::from)
}

#[derive(Deserialize)]
pub(crate) struct LocationInput {
    country: Option<String>,
    province: Option<String>,
    city: Option<String>,
}

impl TryFrom<LocationInput> for Location {
    type Error = ValidationError;

    fn try_from(input: LocationInput) -> Result<Self, Self::Error> {
        let trim =
            |value: String| NonBlankString::try_from(value.trim().to_owned());

        Ok(Self {
            country: input.country.map(trim).transpose()?,
            province: input.province.map(trim).transpose()?,
            city: input.city.map(trim).transpose()?,
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct LocalizedNameInput {
    language_id: i32,
    name: String,
}

impl TryFrom<LocalizedNameInput> for NewLocalizedName {
    type Error = ValidationError;

    fn try_from(input: LocalizedNameInput) -> Result<Self, Self::Error> {
        Ok(Self {
            language_id: input.language_id,
            name: input.name.try_into()?,
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct ArtistCreditInput {
    artist_id: i32,
    credit_name: Option<String>,
    join_phrase: Option<String>,
}

impl TryFrom<ArtistCreditInput> for ArtistCredit {
    type Error = ValidationError;

    fn try_from(input: ArtistCreditInput) -> Result<Self, Self::Error> {
        Ok(Self {
            artist_id: input.artist_id,
            credit_name: input
                .credit_name
                .map(TryInto::try_into)
                .transpose()?,
            join_phrase: input.join_phrase,
        })
    }
}
