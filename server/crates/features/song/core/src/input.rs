use std::collections::BTreeSet;

use catalog_model::input::{
    ArtistCredit, Edit, EntityIdent, Links, NewLocalizedName,
};
use catalog_model::value::LocalizedTitle;
use domain::text::SearchTerms;
use domain::validation::ValidationError;
use entity::enums::SongRelationType;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use serde_with::DefaultOnNull;
use sorted_vec::SortedSet;
use utoipa::ToSchema;

use crate::{Relation, RelationAddition, RelationKey, Snapshot};

#[cfg(test)]
mod tests;

#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    ToSchema,
)]
pub enum SongRelationDirection {
    Source,
    Derived,
}

impl SongRelationDirection {
    pub const ALL: [Self; 2] = [Self::Derived, Self::Source];

    pub const fn group_order(self) -> usize {
        match self {
            Self::Derived => 0,
            Self::Source => 1,
        }
    }
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewSongRelation {
    pub related_song_id: i32,
    pub direction: SongRelationDirection,
    pub relation_type: SongRelationType,
    pub description: String,
}

#[derive(
    Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize, ToSchema,
)]
pub struct NewSongCredit {
    pub artist_id: i32,
    #[serde(default)]
    pub role_id: Option<i32>,
}

#[serde_with::apply(
    Vec =>
        #[serde(default)]
        #[serde_as(deserialize_as = "DefaultOnNull")]
        #[schema(nullable)],
    Links =>
        #[serde(default)]
        #[serde_as(deserialize_as = "DefaultOnNull")]
        #[schema(nullable)],
)]
#[serde_with::serde_as]
#[derive(Deserialize, Serialize, ToSchema)]
#[schema(as = NewSong)]
pub struct SongForm {
    pub title: EntityIdent,
    pub artists: Vec<ArtistCredit>,
    pub credits: Vec<NewSongCredit>,
    pub languages: Vec<i32>,
    pub localized_titles: Vec<NewLocalizedName>,
    #[schema(value_type = Option<Vec<String>>)]
    pub search_terms: Option<SearchTerms>,
    pub links: Links,
    pub relations: Vec<NewSongRelation>,
}

pub struct NewSong(SongForm);

impl TryFrom<SongForm> for NewSong {
    type Error = ValidationError;

    fn try_from(form: SongForm) -> Result<Self, Self::Error> {
        Self::try_new(form, None)
    }
}

impl NewSong {
    fn try_new(
        form: SongForm,
        song_id: Option<i32>,
    ) -> Result<Self, ValidationError> {
        if !form
            .artists
            .iter()
            .map(|artist| artist.artist_id)
            .all_unique()
        {
            return Err(ValidationError::new("Song artist IDs must be unique"));
        }

        let mut relations_seen = BTreeSet::new();
        for relation in &form.relations {
            if song_id == Some(relation.related_song_id) {
                return Err(ValidationError::new(
                    "Song relation cannot target the same song",
                ));
            }

            if !relations_seen.insert((
                relation.related_song_id,
                relation.direction,
                relation.relation_type,
            )) {
                return Err(ValidationError::new(
                    "Song relation cannot be duplicated",
                ));
            }
        }

        if !form.languages.iter().all_unique() {
            return Err(ValidationError::new(
                "Song languages cannot be duplicated",
            ));
        }

        if !form.localized_titles.iter().all_unique() {
            return Err(ValidationError::new(
                "localized_titles contains duplicate titles for the same language",
            ));
        }

        if !form.credits.iter().all_unique() {
            return Err(ValidationError::new(
                "Song credits cannot be duplicated",
            ));
        }

        Ok(Self(form))
    }

    pub fn title(&self) -> &str {
        self.0.title.as_str()
    }

    pub fn artists(&self) -> &[ArtistCredit] {
        &self.0.artists
    }

    pub fn credits(&self) -> &[NewSongCredit] {
        &self.0.credits
    }

    pub fn languages(&self) -> &[i32] {
        &self.0.languages
    }

    pub fn localized_titles(&self) -> &[NewLocalizedName] {
        &self.0.localized_titles
    }

    pub fn search_terms(&self) -> &[String] {
        self.0.search_terms.as_deref().unwrap_or_default()
    }

    pub fn links(&self) -> &[String] {
        &self.0.links
    }

    pub fn artist_ids(&self) -> impl Iterator<Item = i32> {
        self.artists()
            .iter()
            .map(|artist| artist.artist_id)
            .chain(self.credits().iter().map(|credit| credit.artist_id))
    }

    pub fn role_ids(&self) -> impl Iterator<Item = i32> {
        self.credits().iter().filter_map(|credit| credit.role_id)
    }

    pub fn language_ids(&self) -> impl Iterator<Item = i32> {
        let title_languages = self
            .localized_titles()
            .iter()
            .map(|title| title.language_id);
        self.languages().iter().copied().chain(title_languages)
    }

    pub fn related_song_ids(&self) -> impl Iterator<Item = i32> {
        self.0
            .relations
            .iter()
            .map(|relation| relation.related_song_id)
    }

    pub fn relations_in_direction(
        &self,
        direction: SongRelationDirection,
    ) -> Vec<RelationAddition<'_>> {
        self.0
            .relations
            .iter()
            .filter(|relation| relation.direction == direction)
            .enumerate()
            .map(|(index, relation)| RelationAddition {
                index,
                related_song_id: relation.related_song_id,
                relation_type: relation.relation_type,
                description: &relation.description,
            })
            .collect()
    }
}

#[derive(macros::Getters)]
pub struct SongDraft {
    id: i32,
    #[getter(borrow)]
    song: NewSong,
}

impl TryFrom<Edit<SongForm>> for SongDraft {
    type Error = ValidationError;

    fn try_from(
        Edit { id, input }: Edit<SongForm>,
    ) -> Result<Self, Self::Error> {
        Ok(Self {
            id,
            song: NewSong::try_new(input, Some(id))?,
        })
    }
}

impl From<SongDraft> for Snapshot {
    fn from(SongDraft { id, song }: SongDraft) -> Self {
        let NewSong(song) = song;
        let relations = song
            .relations
            .into_iter()
            .sorted_by_key(|relation| relation.direction.group_order())
            .map(|relation| Relation {
                key: RelationKey::new(id, &relation),
                description: relation.description,
            })
            .collect();

        let localized_titles = song
            .localized_titles
            .into_iter()
            .map(|row| LocalizedTitle {
                language_id: row.language_id,
                title: row.name.into(),
            })
            .collect();

        Self::builder()
            .title(song.title.into())
            .artists(song.artists.into_iter().map(Into::into).collect())
            .credits(song.credits)
            .languages(SortedSet::from_unsorted(song.languages))
            .localized_titles(localized_titles)
            .search_terms(song.search_terms.unwrap_or_default())
            .links(song.links.into())
            .relations(relations)
            .build()
    }
}
