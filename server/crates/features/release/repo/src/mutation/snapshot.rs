use std::collections::HashSet;

use catalog_model::snapshot::{ArtistCredit, LocalizedTitle};
use domain::date::DateWithPrecision;
use entity::sea_orm_active_enums::ReleaseType;
use serde::{Deserialize, Serialize};
use sorted_vec::SortedVec;

use super::{CatalogNumberInput, CreditInput, DiscInput, NewRelease, Track};

#[derive(Serialize)]
pub struct EditData {
    title: String,
    release_type: ReleaseType,
    release_date: Option<DateWithPrecision>,
    recording_date_start: Option<DateWithPrecision>,
    recording_date_end: Option<DateWithPrecision>,
    artists: Vec<ArtistCredit>,
    catalog_nums: Vec<CatalogNumberInput>,
    credits: Vec<CreditInput>,
    discs: Vec<DiscInput>,
    events: Vec<i32>,
    localized_titles: SortedVec<LocalizedTitle>,
    links: Vec<String>,
    tracks: Vec<Track>,
}

impl EditData {
    pub fn artist_ids(&self) -> HashSet<i32> {
        let artists = self.artists.iter().map(|artist| artist.artist_id);
        let contributors = self.credits.iter().map(|credit| credit.artist_id);
        let track_artists = self
            .tracks
            .iter()
            .flat_map(|track| &track.artists)
            .map(|artist| artist.artist_id);

        artists.chain(contributors).chain(track_artists).collect()
    }

    pub fn role_ids(&self) -> HashSet<i32> {
        self.credits.iter().map(|credit| credit.role_id).collect()
    }

    pub fn label_ids(&self) -> HashSet<i32> {
        self.catalog_nums
            .iter()
            .filter_map(|number| number.label_id)
            .collect()
    }

    pub fn event_ids(&self) -> HashSet<i32> {
        self.events.iter().copied().collect()
    }

    pub fn song_ids(&self) -> HashSet<i32> {
        self.tracks.iter().map(|track| track.song_id).collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.localized_titles
            .iter()
            .map(|title| title.language_id)
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub title: String,
    pub release_type: ReleaseType,
    pub release_date: Option<DateWithPrecision>,
    pub recording_date_start: Option<DateWithPrecision>,
    pub recording_date_end: Option<DateWithPrecision>,
    pub artists: Vec<ArtistCredit>,
    pub catalog_numbers: Vec<CatalogNumberInput>,
    pub credits: Vec<CreditInput>,
    pub discs: Vec<DiscInput>,
    pub release_events: Vec<i32>,
    pub localized_titles: SortedVec<LocalizedTitle>,
    pub links: Vec<String>,
    pub tracks: Vec<Track>,
}

impl Snapshot {
    pub fn into_edit_data(self) -> EditData {
        EditData {
            title: self.title,
            release_type: self.release_type,
            release_date: self.release_date,
            recording_date_start: self.recording_date_start,
            recording_date_end: self.recording_date_end,
            artists: self.artists,
            catalog_nums: self.catalog_numbers,
            credits: self.credits,
            discs: self.discs,
            events: self.release_events,
            localized_titles: self.localized_titles,
            links: self.links,
            tracks: self.tracks,
        }
    }
}

impl From<NewRelease> for Snapshot {
    fn from(
        NewRelease {
            title,
            release_type,
            release_date,
            recording_date_start,
            recording_date_end,
            artists,
            catalog_nums,
            credits,
            discs,
            events,
            localized_titles,
            links,
            tracks,
        }: NewRelease,
    ) -> Self {
        Self {
            title: title.into(),
            release_type,
            release_date,
            recording_date_start,
            recording_date_end,
            artists: artists.into_iter().map(Into::into).collect(),
            catalog_numbers: catalog_nums,
            credits,
            discs,
            release_events: events,
            localized_titles: localized_titles
                .into_iter()
                .map(Into::into)
                .collect(),
            links: links.into(),
            tracks: tracks.into_iter().map(Into::into).collect(),
        }
    }
}
