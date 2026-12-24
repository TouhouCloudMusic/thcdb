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
use serde::Serialize;
use serde_json::Value;
use song_lyrics_repo::correction as song_lyrics;
use song_repo::correction as song;
use tag_repo::correction as tag;

use crate::ModerationError;

mod references;

pub use references::CorrectionEditReferences;

#[derive(Serialize)]
#[serde(untagged)]
pub enum EditData {
    Artist(artist::EditData),
    Label(label::Snapshot),
    Release(release::EditData),
    Song(song::EditData),
    Tag(tag::EditData),
    Event(event::Snapshot),
    SongLyrics(song_lyrics_repo::mutation::NewSongLyricsEdit),
    CreditRole(credit_role::EditData),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Snapshot {
    Artist(artist::Snapshot),
    Label(label::Snapshot),
    Release(release::Snapshot),
    Song(song::Snapshot),
    Tag(tag::Snapshot),
    Event(event::Snapshot),
    SongLyrics(song_lyrics::Snapshot),
    CreditRole(credit_role::Snapshot),
}

impl Snapshot {
    pub async fn load(
        db: &DatabaseTransaction,
        entity_type: EntityType,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        Ok(match entity_type {
            EntityType::Artist => {
                artist::Snapshot::load(db, id).await?.map(Self::Artist)
            }
            EntityType::Label => {
                label::Snapshot::load(db, id).await?.map(Self::Label)
            }
            EntityType::Release => {
                release::Snapshot::load(db, id).await?.map(Self::Release)
            }
            EntityType::Song => {
                song::Snapshot::load(db, id).await?.map(Self::Song)
            }
            EntityType::Tag => {
                tag::Snapshot::load(db, id).await?.map(Self::Tag)
            }
            EntityType::Event => {
                event::Snapshot::load(db, id).await?.map(Self::Event)
            }
            EntityType::SongLyrics => song_lyrics::Snapshot::load(db, id)
                .await?
                .map(Self::SongLyrics),
            EntityType::CreditRole => credit_role::Snapshot::load(db, id)
                .await?
                .map(Self::CreditRole),
        })
    }

    pub fn decode(
        entity_type: EntityType,
        value: Value,
    ) -> Result<Self, ContextError> {
        match entity_type {
            EntityType::Artist => {
                serde_json::from_value(value).map(Self::Artist)
            }
            EntityType::Label => serde_json::from_value(value).map(Self::Label),
            EntityType::Release => {
                serde_json::from_value(value).map(Self::Release)
            }
            EntityType::Song => serde_json::from_value(value).map(Self::Song),
            EntityType::Tag => serde_json::from_value(value).map(Self::Tag),
            EntityType::Event => serde_json::from_value(value).map(Self::Event),
            EntityType::SongLyrics => {
                serde_json::from_value(value).map(Self::SongLyrics)
            }
            EntityType::CreditRole => {
                serde_json::from_value(value).map(Self::CreditRole)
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
            Self::Release(snapshot) => {
                EditData::Release(snapshot.into_edit_data())
            }
            Self::Tag(snapshot) => EditData::Tag(snapshot.into_edit_data()),
            Self::CreditRole(snapshot) => {
                EditData::CreditRole(snapshot.into_edit_data())
            }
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
