use std::collections::HashSet;

use catalog_model::value::{ArtistCredit, LocalizedName, LocalizedTitle};
use domain::text::SearchTerms;
use entity::enums::SongRelationType;
pub use input::{
    NewSong, NewSongCredit, NewSongRelation, SongDraft, SongForm,
    SongRelationDirection,
};
pub use relation_changes::{RelationAddition, RelationChanges, RelationUpdate};
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;

mod input;
mod relation_changes;
#[cfg(test)]
mod tests;

#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
pub struct RelationKey {
    pub source_id: i32,
    pub derived_id: i32,
    pub relation_type: SongRelationType,
}

impl RelationKey {
    const fn new(id: i32, relation: &NewSongRelation) -> Self {
        let (source_id, derived_id) = match relation.direction {
            SongRelationDirection::Source => (id, relation.related_song_id),
            SongRelationDirection::Derived => (relation.related_song_id, id),
        };

        Self {
            source_id,
            derived_id,
            relation_type: relation.relation_type,
        }
    }

    pub const fn direction(self, id: i32) -> SongRelationDirection {
        if self.source_id == id {
            SongRelationDirection::Source
        } else {
            SongRelationDirection::Derived
        }
    }

    const fn related_song_id(self, direction: SongRelationDirection) -> i32 {
        match direction {
            SongRelationDirection::Source => self.derived_id,
            SongRelationDirection::Derived => self.source_id,
        }
    }

    const fn relative_to(
        self,
        id: i32,
    ) -> Result<(SongRelationDirection, i32), InvalidRelationEndpoint> {
        let direction = match (self.source_id == id, self.derived_id == id) {
            (true, false) => SongRelationDirection::Source,
            (false, true) => SongRelationDirection::Derived,
            _ => {
                return Err(InvalidRelationEndpoint {
                    song_id: id,
                    key: self,
                });
            }
        };
        Ok((direction, self.related_song_id(direction)))
    }

    pub const fn endpoints(&self) -> [i32; 2] {
        [self.source_id, self.derived_id]
    }
}

#[derive(Debug)]
pub struct InvalidRelationEndpoint {
    song_id: i32,
    key: RelationKey,
}

impl std::fmt::Display for InvalidRelationEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Song #{} must be exactly one endpoint of relation #{} -> #{}",
            self.song_id, self.key.source_id, self.key.derived_id
        )
    }
}

impl std::error::Error for InvalidRelationEndpoint {}

#[derive(
    Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
pub struct Relation {
    #[serde(flatten)]
    pub key: RelationKey,
    pub description: String,
}

impl Relation {
    pub fn relative_to(
        self,
        id: i32,
    ) -> Result<NewSongRelation, InvalidRelationEndpoint> {
        let (direction, related_song_id) = self.key.relative_to(id)?;

        Ok(NewSongRelation {
            related_song_id,
            direction,
            relation_type: self.key.relation_type,
            description: self.description,
        })
    }
}

#[derive(Serialize, macros::MergedFields)]
#[merge(base_name = Song)]
pub struct EditData {
    pub title: String,
    pub artists: Vec<ArtistCredit>,
    pub credits: Vec<NewSongCredit>,
    #[schema(value_type = Vec<i32>)]
    pub languages: SortedSet<i32>,
    pub localized_titles: Vec<LocalizedName>,
    pub search_terms: Vec<String>,
    pub links: Vec<String>,
    pub relations: Vec<NewSongRelation>,
}

#[derive(
    Debug,
    Deserialize,
    Eq,
    PartialEq,
    Serialize,
    macros::MergeSnapshot,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = Song)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    title: String,
    #[merge(ordered_by = |artist| artist.artist_id)]
    #[getter(deref)]
    artists: Vec<ArtistCredit>,
    #[merge(ordered_by = |credit| (credit.artist_id, credit.role_id))]
    #[getter(deref)]
    credits: Vec<NewSongCredit>,
    #[merge(groups_by = |id| *id)]
    #[getter(borrow)]
    languages: SortedSet<i32>,
    #[merge(groups_by = |title| title.language_id)]
    #[getter(borrow)]
    localized_titles: SortedSet<LocalizedTitle>,
    #[serde(default)]
    #[merge(with = catalog_model::merge::merge_search_terms)]
    #[getter(borrow)]
    search_terms: SearchTerms,
    #[merge(ordered)]
    #[getter(deref)]
    links: Vec<String>,
    #[merge(ordered_by = |relation| relation.key)]
    #[getter(deref)]
    relations: Vec<Relation>,
}

impl Snapshot {
    pub fn artist_ids(&self) -> HashSet<i32> {
        self.artists
            .iter()
            .map(|artist| artist.artist_id)
            .chain(self.credits.iter().map(|credit| credit.artist_id))
            .collect()
    }

    pub fn role_ids(&self) -> HashSet<i32> {
        self.credits
            .iter()
            .filter_map(|credit| credit.role_id)
            .collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.languages
            .iter()
            .copied()
            .chain(self.localized_titles.iter().map(|title| title.language_id))
            .collect()
    }

    pub fn related_song_ids(
        &self,
        id: i32,
    ) -> Result<HashSet<i32>, InvalidRelationEndpoint> {
        self.relations
            .iter()
            .map(|relation| relation.key.relative_to(id).map(|(_, peer)| peer))
            .collect()
    }

    pub fn relations_match_song(&self, id: i32) -> bool {
        self.relations
            .iter()
            .all(|relation| relation.key.relative_to(id).is_ok())
    }

    pub fn into_edit_data(
        self,
        id: i32,
    ) -> Result<EditData, InvalidRelationEndpoint> {
        let relations = self
            .relations
            .into_iter()
            .map(|relation| relation.relative_to(id))
            .collect::<Result<_, _>>()?;

        let localized_titles = self
            .localized_titles
            .into_iter()
            .map(|title| LocalizedName {
                language_id: title.language_id,
                name: title.title,
            })
            .collect();

        Ok(EditData {
            title: self.title,
            artists: self.artists,
            credits: self.credits,
            languages: self.languages,
            localized_titles,
            search_terms: self.search_terms.into(),
            links: self.links,
            relations,
        })
    }
}
