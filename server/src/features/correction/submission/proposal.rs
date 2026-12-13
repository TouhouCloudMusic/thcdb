use correction_core::catalog::Snapshot;
use sea_orm::ConnectionTrait;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Input, SubmissionError};
use crate::shared::error::InternalError;

fn encode(snapshot: impl Serialize) -> Result<Value, InternalError> {
    serde_json::to_value(snapshot).map_err(InternalError::new)
}

pub(super) fn validate_baseline<T: DeserializeOwned + Serialize>(
    basis: &Value,
) -> Result<T, SubmissionError> {
    let snapshot = T::deserialize(basis)
        .map_err(|_| SubmissionError::invalid_baseline())?;
    // Approval compares the stored JSON, so the baseline must round-trip unchanged.
    if encode(&snapshot)? == *basis {
        Ok(snapshot)
    } else {
        Err(SubmissionError::invalid_baseline())
    }
}

impl Input {
    pub(super) async fn proposal(
        self,
        db: &impl ConnectionTrait,
        id: i32,
        basis: &Value,
    ) -> Result<Value, SubmissionError> {
        let proposed = match self {
            Input::Artist(input) => {
                validate_baseline::<artist_repo::correction::Snapshot>(basis)?
                    .validate_baseline(id)
                    .map_err(|_| SubmissionError::invalid_baseline())?;
                artist_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::Artist)
            }
            Input::Label(input) => {
                validate_baseline::<label_repo::correction::Snapshot>(basis)?;
                label_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::Label)
            }
            Input::Release(input) => {
                let snapshot = validate_baseline::<
                    release_repo::correction::Snapshot,
                >(basis)?;
                release_repo::correction::proposal(db, id, &snapshot, input)
                    .await?
                    .map(Snapshot::Release)
            }
            Input::Song(input) => {
                let snapshot = validate_baseline::<
                    song_repo::correction::Snapshot,
                >(basis)?;
                if !snapshot.relations_match_song(id) {
                    return Err(SubmissionError::invalid_baseline());
                }
                song_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::Song)
            }
            Input::Tag(input) => {
                validate_baseline::<tag_repo::correction::Snapshot>(basis)?;
                tag_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::Tag)
            }
            Input::Event(input) => {
                validate_baseline::<event_repo::correction::Snapshot>(basis)?;
                event_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::Event)
            }
            Input::SongLyrics(input) => {
                let baseline = validate_baseline(basis)?;
                song_lyrics_repo::correction::proposal(db, id, &baseline, input)
                    .await?
                    .map(Snapshot::SongLyrics)
            }
            Input::CreditRole(input) => {
                validate_baseline::<credit_role_repo::correction::Snapshot>(
                    basis,
                )?;
                credit_role_repo::correction::proposal(db, id, input)
                    .await?
                    .map(Snapshot::CreditRole)
            }
        }
        .ok_or(SubmissionError::NotFound)?;

        Ok(encode(proposed)?)
    }
}
