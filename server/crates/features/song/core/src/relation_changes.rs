use std::collections::{BTreeMap, BTreeSet};

use entity::enums::SongRelationType;

use crate::{Relation, RelationKey, SongRelationDirection};

pub struct RelationAddition<'a> {
    pub index: usize,
    pub related_song_id: i32,
    pub relation_type: SongRelationType,
    pub description: &'a str,
}

pub struct RelationUpdate<'a> {
    pub description: Option<&'a str>,
    pub index: Option<usize>,
}

pub struct RelationChanges<'a> {
    pub removed: BTreeSet<RelationKey>,
    pub updated: BTreeMap<RelationKey, RelationUpdate<'a>>,
    pub additions: [(SongRelationDirection, Vec<RelationAddition<'a>>); 2],
}

impl<'a> RelationChanges<'a> {
    pub fn between(
        id: i32,
        baseline: &[Relation],
        proposed: &'a [Relation],
    ) -> Option<Self> {
        if baseline == proposed {
            return None;
        }

        let mut unmatched = baseline
            .iter()
            .map(|row| (row.key, row))
            .collect::<BTreeMap<_, _>>();

        let mut updated = BTreeMap::new();
        let additions = SongRelationDirection::ALL.map(|direction| {
            let in_group = |row: &&Relation| row.key.direction(id) == direction;
            let current = proposed.iter().filter(in_group);
            let reorder = {
                let previous =
                    baseline.iter().filter(in_group).map(|row| row.key);
                previous.ne(current.clone().map(|row| row.key))
            };

            let mut added = Vec::new();
            for (index, relation) in current.enumerate() {
                let key = relation.key;
                let Some(old) = unmatched.remove(&key) else {
                    added.push(RelationAddition {
                        index,
                        related_song_id: key.related_song_id(direction),
                        relation_type: key.relation_type,
                        description: &relation.description,
                    });
                    continue;
                };

                let description_changed =
                    old.description != relation.description;
                if description_changed || reorder {
                    updated.insert(
                        key,
                        RelationUpdate {
                            description: description_changed
                                .then_some(relation.description.as_str()),
                            index: reorder.then_some(index),
                        },
                    );
                }
            }

            (direction, added)
        });

        Some(Self {
            removed: unmatched.into_keys().collect(),
            updated,
            additions,
        })
    }

    pub fn affected_songs(&self) -> impl Iterator<Item = i32> {
        let changed = self
            .updated
            .iter()
            .filter(|(_, update)| update.description.is_some())
            .map(|(key, _)| key);

        let endpoints = self
            .removed
            .iter()
            .chain(changed)
            .flat_map(RelationKey::endpoints);

        let added = self
            .additions
            .iter()
            .flat_map(|(_, added)| added)
            .map(|row| row.related_song_id);

        endpoints.chain(added)
    }
}
