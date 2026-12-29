use catalog_model::merge::{ConflictGroup, Merge};
use infra_error::{ContextError, ResultExt};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

use super::references::ReferenceIds;
use super::{EditData, Snapshot};

#[cfg(test)]
mod tests;

#[derive(Serialize, ToSchema)]
#[serde(tag = "entity_type")]
pub enum CorrectionMerge {
    Artist {
        merged: artist_core::MergedArtist,
        conflicts: Vec<ConflictGroup<artist_core::ArtistEditField>>,
    },
    Label {
        merged: label_core::MergedLabel,
        conflicts: Vec<ConflictGroup<label_core::LabelEditField>>,
    },
    Release {
        merged: release_core::MergedRelease,
        conflicts: Vec<ConflictGroup<release_core::ReleaseEditField>>,
    },
    Song {
        merged: song_core::MergedSong,
        conflicts: Vec<ConflictGroup<song_core::SongEditField>>,
    },
    Tag {
        merged: tag_core::MergedTag,
        conflicts: Vec<ConflictGroup<tag_core::TagEditField>>,
    },
    Event {
        merged: event_core::MergedEvent,
        conflicts: Vec<ConflictGroup<event_core::EventEditField>>,
    },
    SongLyrics {
        merged: song_lyrics_core::MergedSongLyrics,
        conflicts: Vec<ConflictGroup<song_lyrics_core::SongLyricsEditField>>,
    },
    CreditRole {
        merged: credit_role_core::MergedCreditRole,
        conflicts: Vec<ConflictGroup<credit_role_core::CreditRoleEditField>>,
    },
}

pub struct RebasedEdit {
    pub applied: Value,
    pub references: ReferenceIds,
    pub merge: CorrectionMerge,
}

impl Snapshot {
    /// All three snapshots refer to the same correction target.
    pub fn merge(
        &self,
        entity_id: i32,
        proposed: Self,
        current: Self,
    ) -> Result<RebasedEdit, ContextError> {
        macro_rules! dispatch {
            ($($entity:ident),+ $(,)?) => {
                match (self, proposed, current) {
                    $(
                        (Self::$entity(base), Self::$entity(proposed), Self::$entity(current)) => {
                            let Merge { applied, conflicts } = base.merge(proposed, current);
                            let snapshot = Self::$entity(applied);
                            let applied = serde_json::to_value(&snapshot)
                                .context("encode merged correction snapshot")?;
                            let references = snapshot.reference_ids(entity_id)?;
                            let EditData::$entity(edit) = snapshot.into_edit_data(entity_id)? else {
                                unreachable!("the editor belongs to the snapshot's entity type")
                            };
                            let merged = edit.into_merged(|field| {
                                conflicts.iter().any(|group| group.fields.contains(field))
                            });
                            RebasedEdit {
                                applied,
                                references,
                                merge: CorrectionMerge::$entity { merged, conflicts },
                            }
                        }
                    )+
                    _ => unreachable!("a correction targets a single entity type"),
                }
            };
        }

        Ok(dispatch!(
            Artist, Label, Release, Song, Tag, Event, SongLyrics, CreditRole
        ))
    }
}
