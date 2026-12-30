use domain::text::SearchTerms;
use domain::validation::ValidationError;
use serde_with::DefaultOnNull;
use song_core::{NewSongCredit, NewSongRelation, SongForm};

use crate::features::correction::input::{
    ArtistCreditInput, LocalizedNameInput, convert_list, links,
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
pub(crate) struct SongInput {
    title: String,
    artists: Vec<ArtistCreditInput>,
    credits: Vec<NewSongCredit>,
    languages: Vec<i32>,
    localized_titles: Vec<LocalizedNameInput>,
    search_terms: Option<SearchTerms>,
    links: Vec<String>,
    relations: Vec<NewSongRelation>,
}

impl TryFrom<SongInput> for SongForm {
    type Error = ValidationError;

    fn try_from(input: SongInput) -> Result<Self, Self::Error> {
        Ok(Self {
            title: input.title.try_into()?,
            artists: convert_list(input.artists)?,
            credits: input.credits,
            languages: input.languages,
            localized_titles: convert_list(input.localized_titles)?,
            search_terms: input.search_terms,
            links: links(input.links)?,
            relations: input.relations,
        })
    }
}
