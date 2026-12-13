use std::collections::BTreeSet;

use catalog_model::input::{
    ArtistCredit, EntityIdent, Links, NewLocalizedName,
};
use domain::validation::ValidationError;
use entity::enums::SongRelationType;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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
    pub(crate) const ALL: [Self; 2] = [Self::Derived, Self::Source];

    pub(crate) const fn group_order(self) -> usize {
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

#[derive(Deserialize, Eq, Hash, PartialEq, Serialize, ToSchema)]
pub struct NewSongCredit {
    pub artist_id: i32,
    #[serde(default)]
    pub role_id: Option<i32>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewSong {
    pub title: EntityIdent,
    pub artists: Option<Vec<ArtistCredit>>,
    pub credits: Option<Vec<NewSongCredit>>,
    pub languages: Option<Vec<i32>>,
    pub localized_titles: Option<Vec<NewLocalizedName>>,
    pub links: Option<Links>,
    pub relations: Option<Vec<NewSongRelation>>,
}

impl NewSong {
    pub fn validate(
        &self,
        song_id: Option<i32>,
    ) -> Result<(), ValidationError> {
        if !self
            .artists
            .iter()
            .flatten()
            .map(|artist| artist.artist_id)
            .all_unique()
        {
            return Err(ValidationError::new("Song artist IDs must be unique"));
        }

        let mut relations_seen = BTreeSet::new();
        for relation in self.relations.iter().flatten() {
            if song_id.is_some_and(|id| id == relation.related_song_id) {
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

        if !self.languages.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "Song languages cannot be duplicated",
            ));
        }

        if !self.localized_titles.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "localized_titles contains duplicate titles for the same language",
            ));
        }

        if !self.credits.iter().flatten().all_unique() {
            return Err(ValidationError::new(
                "Song credits cannot be duplicated",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use hegel::{TestCase, generators as gs};

    use super::SongRelationDirection::{Derived, Source};
    use super::{
        ArtistCredit, EntityIdent, NewSong, NewSongRelation, SongRelationType,
    };

    fn song() -> NewSong {
        NewSong {
            title: EntityIdent::try_new("Song")
                .expect("a short nonempty title is valid"),
            artists: None,
            credits: None,
            languages: None,
            localized_titles: None,
            relations: None,
            links: None,
        }
    }

    #[test]
    fn artist_ids_must_be_unique_even_without_relations() {
        let mut song = song();
        let artist = |artist_id| ArtistCredit {
            artist_id,
            credit_name: None,
            join_phrase: None,
        };
        song.artists = Some(vec![artist(1), artist(2)]);
        for id in [None, Some(1)] {
            assert!(song.validate(id).is_ok());
        }

        let alias = ArtistCredit {
            credit_name: Some(
                "Alias".to_owned().try_into().expect("Alias is nonblank"),
            ),
            ..artist(1)
        };
        song.artists = Some(vec![artist(1), artist(2), alias]);
        for id in [None, Some(1)] {
            assert!(song.validate(id).is_err());
        }
    }

    #[hegel::test]
    fn relations_must_have_distinct_directed_keys_and_cannot_target_the_edited_song(
        tc: TestCase,
    ) {
        let keys = tc.draw(gs::vecs(gs::tuples3(
            gs::integers::<i32>().min_value(1).max_value(4),
            gs::sampled_from(&[Source, Derived]),
            gs::sampled_from(&[
                SongRelationType::Cover,
                SongRelationType::Arrangement,
            ]),
        )));
        let mut song = song();
        song.relations = Some(
            keys.iter()
                .enumerate()
                .map(|(index, &(related_song_id, direction, relation_type))| {
                    NewSongRelation {
                        related_song_id,
                        direction,
                        relation_type,
                        description: index.to_string(),
                    }
                })
                .collect(),
        );

        let unique = keys
            .iter()
            .enumerate()
            .all(|(index, key)| !keys[..index].contains(key));
        assert_eq!(song.validate(None).is_ok(), unique);
        let targets_self = keys.iter().any(|&(id, _, _)| id == 1);
        assert_eq!(song.validate(Some(1)).is_ok(), unique && !targets_self);
    }
}
