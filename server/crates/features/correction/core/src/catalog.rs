use artist_repo::correction as artist;
use credit_role_repo::correction as credit_role;
use domain::correction::{ApplyOutcome, SubmittedChanges};
use entity::enums::EntityType;
use event_repo::correction as event;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseError;
use infra_error::{ContextError, ResultExt};
use label_repo::correction as label;
use release_repo::correction as release;
use serde::{Deserialize, Deserializer, Serialize};
use song_lyrics_repo::correction as song_lyrics;
use song_repo::correction as song;
use tag_repo::correction as tag;

use crate::ModerationError;

pub mod merge;
mod references;

pub use references::{
    CorrectionEditReferences, InvalidReference, ReferenceType,
};

#[derive(Serialize)]
#[serde(untagged)]
pub enum EditData {
    Artist(artist_core::EditData),
    Label(label_core::Snapshot),
    Release(release_core::Snapshot),
    Song(song_core::EditData),
    Tag(tag_core::Snapshot),
    Event(event_core::Snapshot),
    SongLyrics(song_lyrics_core::EditData),
    CreditRole(credit_role_core::Snapshot),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Snapshot {
    Artist(artist_core::Snapshot),
    Label(label_core::Snapshot),
    Release(release_core::Snapshot),
    Song(song_core::Snapshot),
    Tag(tag_core::Snapshot),
    Event(event_core::Snapshot),
    SongLyrics(song_lyrics_core::Snapshot),
    CreditRole(credit_role_core::Snapshot),
}

impl Snapshot {
    pub async fn load(
        db: &DatabaseTransaction,
        entity_type: EntityType,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        Ok(match entity_type {
            EntityType::Artist => artist::load(db, id).await?.map(Self::Artist),
            EntityType::Label => label::load(db, id).await?.map(Self::Label),
            EntityType::Release => {
                release::load(db, id).await?.map(Self::Release)
            }
            EntityType::Song => song::load(db, id).await?.map(Self::Song),
            EntityType::Tag => tag::load(db, id).await?.map(Self::Tag),
            EntityType::Event => event::load(db, id).await?.map(Self::Event),
            EntityType::SongLyrics => {
                song_lyrics::load(db, id).await?.map(Self::SongLyrics)
            }
            EntityType::CreditRole => {
                credit_role::load(db, id).await?.map(Self::CreditRole)
            }
        })
    }

    pub fn decode<'de>(
        entity_type: EntityType,
        value: impl Deserializer<'de, Error = serde_json::Error>,
    ) -> Result<Self, ContextError> {
        match entity_type {
            EntityType::Artist => {
                Deserialize::deserialize(value).map(Self::Artist)
            }
            EntityType::Label => {
                Deserialize::deserialize(value).map(Self::Label)
            }
            EntityType::Release => {
                Deserialize::deserialize(value).map(Self::Release)
            }
            EntityType::Song => Deserialize::deserialize(value).map(Self::Song),
            EntityType::Tag => Deserialize::deserialize(value).map(Self::Tag),
            EntityType::Event => {
                Deserialize::deserialize(value).map(Self::Event)
            }
            EntityType::SongLyrics => {
                Deserialize::deserialize(value).map(Self::SongLyrics)
            }
            EntityType::CreditRole => {
                Deserialize::deserialize(value).map(Self::CreditRole)
            }
        }
        .context("decode proposed correction snapshot")
    }

    pub fn into_edit_data(self, id: i32) -> Result<EditData, ContextError> {
        Ok(match self {
            Self::Artist(snapshot) => EditData::Artist(
                snapshot
                    .into_edit_data(id)
                    .context("resolve artist memberships")?,
            ),
            Self::Song(snapshot) => EditData::Song(
                snapshot
                    .into_edit_data(id)
                    .context("resolve song relations")?,
            ),
            Self::Release(snapshot) => EditData::Release(snapshot),
            Self::Tag(snapshot) => EditData::Tag(snapshot),
            Self::CreditRole(snapshot) => EditData::CreditRole(snapshot),
            Self::SongLyrics(snapshot) => {
                EditData::SongLyrics(snapshot.into_edit_data(id))
            }
            Self::Label(snapshot) => EditData::Label(snapshot),
            Self::Event(snapshot) => EditData::Event(snapshot),
        })
    }
}

pub(super) async fn apply(
    tx: &DatabaseTransaction,
    entity_type: EntityType,
    changes: SubmittedChanges,
) -> Result<ApplyOutcome, ModerationError> {
    Ok(match entity_type {
        EntityType::Artist => artist::apply(tx, changes).await?,
        EntityType::Song => song::apply(tx, changes).await?,
        EntityType::Label => label::apply(tx, changes).await?,
        EntityType::Release => release::apply(tx, changes).await?,
        EntityType::Tag => tag::apply(tx, changes).await?,
        EntityType::Event => event::apply(tx, changes).await?,
        EntityType::SongLyrics => song_lyrics::apply(tx, changes).await?,
        EntityType::CreditRole => credit_role::apply(tx, changes).await?,
    })
}
