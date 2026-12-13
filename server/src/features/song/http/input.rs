use domain::validation::ValidationError;
use song_repo::mutation::{NewSong, NewSongCredit, NewSongRelation};

use crate::features::correction::input::{
    ArtistCreditInput, LocalizedNameInput, convert_list, links,
};

#[derive(serde::Deserialize)]
pub(super) struct SongInput {
    title: String,
    artists: Option<Vec<ArtistCreditInput>>,
    credits: Option<Vec<NewSongCredit>>,
    languages: Option<Vec<i32>>,
    localized_titles: Option<Vec<LocalizedNameInput>>,
    links: Option<Vec<String>>,
    relations: Option<Vec<NewSongRelation>>,
}

impl TryFrom<SongInput> for NewSong {
    type Error = ValidationError;

    fn try_from(input: SongInput) -> Result<Self, Self::Error> {
        Ok(Self {
            title: input.title.try_into()?,
            artists: input.artists.map(convert_list).transpose()?,
            credits: input.credits,
            languages: input.languages,
            localized_titles: input
                .localized_titles
                .map(convert_list)
                .transpose()?,
            links: input.links.map(links).transpose()?,
            relations: input.relations,
        })
    }
}
