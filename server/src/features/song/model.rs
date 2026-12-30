use artist_repo::model::CreditedArtist;
use catalog_model::read::LocalizedTitle;
use domain::language::Language;
use entity::enums::EntityType;
use rating_core::RatingSummary;
use serde::Serialize;
use song_core::SongForm;
use song_lyrics_repo::SongLyrics;
use song_repo::read::{SongCredit, SongRelation, SongRelease};
use utoipa::ToSchema;

use crate::features::correction::CorrectionEntity;

impl CorrectionEntity for SongForm {
    fn entity_type() -> EntityType {
        EntityType::Song
    }
}

#[serde_with::apply(
    Vec => #[serde(skip_serializing_if = "Vec::is_empty")],
)]
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Song {
    pub id: i32,
    pub title: String,
    pub artists: Vec<CreditedArtist>,
    pub releases: Vec<SongRelease>,
    pub credits: Vec<SongCredit>,
    pub languages: Vec<Language>,
    pub localized_titles: Vec<LocalizedTitle>,
    #[serde_with(skip_apply)]
    pub search_terms: Vec<String>,
    pub links: Vec<String>,
    pub relations: Vec<SongRelation>,
    pub lyrics: Vec<SongLyrics>,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct SongDetail {
    #[serde(flatten)]
    pub song: Song,
    pub rating: RatingSummary,
}
