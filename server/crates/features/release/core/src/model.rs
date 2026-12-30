use std::collections::HashSet;

use catalog_model::input::{ArtistCredit, EntityIdent, Links};
use catalog_model::value::LocalizedTitle;
use domain::date::{DateRange, DateWithPrecision};
use domain::text::SearchTerms;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::ReleaseType;
use garde::Validate;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;
use utoipa::ToSchema;

use crate::Snapshot;

#[cfg(test)]
mod tests;

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Deserialize,
    Serialize,
    ToSchema,
)]
pub struct NewLocalizedTitle {
    pub language_id: i32,
    pub title: EntityIdent,
}

impl From<NewLocalizedTitle> for LocalizedTitle {
    fn from(value: NewLocalizedTitle) -> Self {
        Self {
            language_id: value.language_id,
            title: value.title.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ToSchema, Serialize, Deserialize)]
pub struct CatalogNumberInput {
    pub catalog_number: String,
    pub label_id: Option<i32>,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct TrackInput {
    /// The ID of an existing track on this release, or `None` for a new track.
    pub id: Option<i32>,
    pub song_id: i32,
    pub track_number: Option<String>,
    pub display_title: Option<String>,
    pub duration: Option<i32>,
    pub disc_index: usize,
    pub artists: Vec<ArtistCredit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Track {
    pub id: Option<i32>,
    pub song_id: i32,
    pub track_number: Option<String>,
    pub display_title: Option<String>,
    pub duration: Option<i32>,
    pub disc_index: usize,
    pub artists: Vec<catalog_model::value::ArtistCredit>,
}

impl From<TrackInput> for Track {
    fn from(
        TrackInput {
            id,
            song_id,
            track_number,
            display_title,
            duration,
            disc_index,
            artists,
        }: TrackInput,
    ) -> Self {
        Self {
            id,
            song_id,
            track_number,
            display_title,
            duration,
            disc_index,
            artists: artists.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ToSchema, Serialize, Deserialize)]
pub struct DiscInput {
    /// The ID of an existing disc on this release, or `None` for a new disc.
    pub id: Option<i32>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Option<Vec<i16>>")]
pub struct CreditScope(Option<SortedSet<i16>>);

impl CreditScope {
    pub fn track_indices(&self) -> Option<&[i16]> {
        self.0.as_ref().map(SortedSet::as_slice)
    }
}

impl From<Option<Vec<i16>>> for CreditScope {
    fn from(indices: Option<Vec<i16>>) -> Self {
        Self(
            indices
                .filter(|indices| !indices.is_empty())
                .map(SortedSet::from_unsorted),
        )
    }
}

impl From<CreditScope> for Option<Vec<i16>> {
    fn from(scope: CreditScope) -> Self {
        scope.0.map(SortedSet::into_vec)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ToSchema, Serialize, Deserialize)]
pub struct CreditInput {
    pub artist_id: i32,
    pub role_id: i32,
    #[serde(default)]
    #[schema(value_type = Option<Vec<i16>>, minimum = 0, maximum = 32_767)]
    pub on: CreditScope,
}

fn is_valid_track_list(
    discs: &[DiscInput],
) -> impl FnOnce(&[TrackInput], &()) -> garde::Result + '_ {
    move |tracks, ()| {
        for (idx, track) in tracks.iter().enumerate() {
            if track.disc_index >= discs.len() {
                let disc_idx = track.disc_index;

                return Err(garde::Error::new(format!(
                    "Disc index {disc_idx} of track {idx} is out of bounds",
                )));
            }
        }

        Ok(())
    }
}

fn is_valid_credit_scope(
    tracks: &[TrackInput],
) -> impl FnOnce(&[CreditInput], &()) -> garde::Result + '_ {
    move |credits, ()| {
        for credit in credits {
            for &index in credit.on.track_indices().unwrap_or_default() {
                if usize::try_from(index)
                    .ok()
                    .is_none_or(|index| index >= tracks.len())
                {
                    return Err(garde::Error::new(format!(
                        "Credit track index {index} is out of bounds",
                    )));
                }
            }
        }

        Ok(())
    }
}

#[derive(Clone, Validate, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewRelease {
    #[garde(skip)]
    pub title: EntityIdent,
    #[garde(skip)]
    pub release_type: ReleaseType,
    #[garde(skip)]
    pub release_date: Option<DateWithPrecision>,
    #[garde(skip)]
    pub recording_period: Option<DateRange>,
    #[garde(skip)]
    pub artists: Vec<ArtistCredit>,
    #[garde(skip)]
    pub catalog_numbers: Vec<CatalogNumberInput>,
    #[garde(custom(is_valid_credit_scope(&self.tracks)))]
    pub credits: Vec<CreditInput>,
    #[garde(length(min = 1))]
    pub discs: Vec<DiscInput>,
    #[garde(skip)]
    pub release_events: Vec<i32>,
    #[garde(skip)]
    pub localized_titles: Vec<NewLocalizedTitle>,
    #[garde(skip)]
    #[schema(value_type = Option<Vec<String>>)]
    pub search_terms: Option<SearchTerms>,
    #[garde(skip)]
    pub links: Links,
    #[garde(custom(is_valid_track_list(&self.discs)))]
    pub tracks: Vec<TrackInput>,
}

impl NewRelease {
    pub(crate) fn into_snapshot(
        self,
        baseline: Option<&Snapshot>,
    ) -> Result<Snapshot, ValidationError> {
        self.validate(baseline)?;

        Ok(Snapshot::builder()
            .title(self.title.into())
            .release_type(self.release_type)
            .release_date(self.release_date)
            .recording_period(self.recording_period.unwrap_or_default())
            .artists(self.artists.into_iter().map(Into::into).collect())
            .catalog_numbers(self.catalog_numbers)
            .credits(self.credits)
            .discs(self.discs)
            .release_events(self.release_events)
            .localized_titles(
                self.localized_titles.into_iter().map(Into::into).collect(),
            )
            .search_terms(self.search_terms.unwrap_or_default())
            .links(self.links.into())
            .tracks(self.tracks.into_iter().map(Into::into).collect())
            .build())
    }

    fn validate(
        &self,
        baseline: Option<&Snapshot>,
    ) -> Result<(), ValidationError> {
        Validate::validate(self)
            .map_err(|source| ValidationError::new(source.to_string()))?;

        let mut discs = HashSet::new();
        let mut tracks = HashSet::new();
        if let Some(baseline) = baseline {
            discs.extend(baseline.discs.iter().filter_map(|disc| disc.id));
            tracks.extend(baseline.tracks.iter().filter_map(|track| track.id));
        }
        if !self
            .discs
            .iter()
            .filter_map(|disc| disc.id)
            .all(|id| discs.remove(&id))
        {
            return Err(ValidationError::new(
                "Disc IDs must be unique and belong to the edit baseline",
            ));
        }
        if !self
            .tracks
            .iter()
            .filter_map(|track| track.id)
            .all(|id| tracks.remove(&id))
        {
            return Err(ValidationError::new(
                "Track IDs must be unique and belong to the edit baseline",
            ));
        }
        if !self
            .artists
            .iter()
            .map(|artist| artist.artist_id)
            .all_unique()
        {
            return Err(ValidationError::new("Release artists must be unique"));
        }
        if !self.release_events.iter().all_unique() {
            return Err(ValidationError::new("Release events must be unique"));
        }
        if !self.localized_titles.iter().all_unique() {
            return Err(ValidationError::new(
                "Localized release titles must be unique within each language",
            ));
        }
        if self.tracks.iter().any(|track| {
            !track
                .artists
                .iter()
                .map(|artist| artist.artist_id)
                .all_unique()
        }) {
            return Err(ValidationError::new(
                "Artists must be unique within each release track",
            ));
        }
        Ok(())
    }
}
