use catalog_model::value::{ArtistCredit, LocalizedTitle};
use domain::date::{DateRange, DateWithPrecision};
use domain::text::SearchTerms;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::ReleaseType;
use serde::{Deserialize, Serialize};
use serde_ext::EmptyAsNull;
use sorted_vec::SortedSet;

use super::{CatalogNumberInput, CreditInput, DiscInput, NewRelease, Track};

#[derive(
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    macros::MergedFields,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = Release)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    pub(crate) title: String,
    #[getter(copy)]
    pub(crate) release_type: ReleaseType,
    #[getter(copy)]
    pub(crate) release_date: Option<DateWithPrecision>,
    #[schema(value_type = Option<DateRange>)]
    #[serde(default)]
    #[builder(with = |period: DateRange| EmptyAsNull(period))]
    pub(crate) recording_period: EmptyAsNull<DateRange>,
    #[getter(deref)]
    pub(crate) artists: Vec<ArtistCredit>,
    #[getter(deref)]
    pub(crate) catalog_numbers: Vec<CatalogNumberInput>,
    #[getter(deref)]
    pub(crate) credits: Vec<CreditInput>,
    #[getter(deref)]
    pub(crate) discs: Vec<DiscInput>,
    #[getter(deref)]
    pub(crate) release_events: Vec<i32>,
    #[schema(value_type = Vec<LocalizedTitle>)]
    #[getter(borrow)]
    pub(crate) localized_titles: SortedSet<LocalizedTitle>,
    #[schema(value_type = Vec<String>)]
    #[getter(borrow)]
    pub(crate) search_terms: SearchTerms,
    #[getter(deref)]
    pub(crate) links: Vec<String>,
    #[getter(deref)]
    pub(crate) tracks: Vec<Track>,
}

impl Snapshot {
    pub const fn recording_period(&self) -> DateRange {
        self.recording_period.0
    }

    pub fn artist_ids(&self) -> impl Iterator<Item = i32> {
        let artists = self.artists.iter().map(|artist| artist.artist_id);
        let contributors = self.credits.iter().map(|credit| credit.artist_id);
        let track_artists = self
            .tracks
            .iter()
            .flat_map(|track| &track.artists)
            .map(|artist| artist.artist_id);

        artists.chain(contributors).chain(track_artists)
    }

    pub fn role_ids(&self) -> impl Iterator<Item = i32> {
        self.credits.iter().map(|credit| credit.role_id)
    }

    pub fn label_ids(&self) -> impl Iterator<Item = i32> {
        self.catalog_numbers
            .iter()
            .filter_map(|number| number.label_id)
    }

    pub fn event_ids(&self) -> impl Iterator<Item = i32> {
        self.release_events.iter().copied()
    }

    pub fn language_ids(&self) -> impl Iterator<Item = i32> {
        self.localized_titles.iter().map(|title| title.language_id)
    }

    pub fn song_ids(&self) -> impl Iterator<Item = i32> {
        self.tracks.iter().map(|track| track.song_id)
    }

    pub fn validate_track_discs(&self) -> Result<(), &'static str> {
        if self
            .tracks
            .iter()
            .any(|track| track.disc_index >= self.discs.len())
        {
            return Err(
                "Track disc index out of bounds in proposed release snapshot",
            );
        }

        Ok(())
    }

    pub fn from_draft(
        &self,
        input: NewRelease,
    ) -> Result<Self, ValidationError> {
        input.into_snapshot(Some(self))
    }
}

impl TryFrom<NewRelease> for Snapshot {
    type Error = ValidationError;

    fn try_from(input: NewRelease) -> Result<Self, Self::Error> {
        input.into_snapshot(None)
    }
}
