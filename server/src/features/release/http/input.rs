use domain::date::DateWithPrecision;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::ReleaseType;
use release_repo::mutation::{self, CatalogNumberInput, DiscInput};

use crate::features::correction::input::{
    ArtistCreditInput, convert_list, links,
};

#[derive(serde::Deserialize)]
struct LocalizedTitleInput {
    language_id: i32,
    title: String,
}

impl TryFrom<LocalizedTitleInput> for mutation::NewLocalizedTitle {
    type Error = ValidationError;

    fn try_from(input: LocalizedTitleInput) -> Result<Self, Self::Error> {
        Ok(Self {
            language_id: input.language_id,
            title: input.title.try_into()?,
        })
    }
}

#[derive(serde::Deserialize)]
struct CreditInput {
    artist_id: i32,
    role_id: i32,
    on: Option<Vec<i16>>,
}

impl From<CreditInput> for mutation::CreditInput {
    fn from(input: CreditInput) -> Self {
        Self {
            artist_id: input.artist_id,
            role_id: input.role_id,
            on: input.on.into(),
        }
    }
}

#[derive(serde::Deserialize)]
struct TrackInput {
    id: Option<i32>,
    song_id: i32,
    track_number: Option<String>,
    display_title: Option<String>,
    duration: Option<i32>,
    disc_index: usize,
    artists: Vec<ArtistCreditInput>,
}

impl TryFrom<TrackInput> for mutation::TrackInput {
    type Error = ValidationError;

    fn try_from(input: TrackInput) -> Result<Self, Self::Error> {
        Ok(Self {
            id: input.id,
            song_id: input.song_id,
            track_number: input.track_number,
            display_title: input.display_title,
            duration: input.duration,
            disc_index: input.disc_index,
            artists: convert_list(input.artists)?,
        })
    }
}

#[derive(serde::Deserialize)]
pub(super) struct ReleaseInput {
    title: String,
    release_type: ReleaseType,
    release_date: Option<DateWithPrecision>,
    recording_date_start: Option<DateWithPrecision>,
    recording_date_end: Option<DateWithPrecision>,
    artists: Vec<ArtistCreditInput>,
    catalog_nums: Vec<CatalogNumberInput>,
    credits: Vec<CreditInput>,
    discs: Vec<DiscInput>,
    events: Vec<i32>,
    localized_titles: Vec<LocalizedTitleInput>,
    links: Vec<String>,
    tracks: Vec<TrackInput>,
}

impl TryFrom<ReleaseInput> for mutation::NewRelease {
    type Error = ValidationError;

    fn try_from(input: ReleaseInput) -> Result<Self, Self::Error> {
        Ok(Self {
            title: input.title.try_into()?,
            release_type: input.release_type,
            release_date: input.release_date,
            recording_date_start: input.recording_date_start,
            recording_date_end: input.recording_date_end,
            artists: convert_list(input.artists)?,
            catalog_nums: input.catalog_nums,
            credits: input.credits.into_iter().map(Into::into).collect(),
            discs: input.discs,
            events: input.events,
            localized_titles: convert_list(input.localized_titles)?,
            links: links(input.links)?,
            tracks: convert_list(input.tracks)?,
        })
    }
}
