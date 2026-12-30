use artist_core::ArtistDraft;
use artist_repo::mutation as artist;
use catalog_model::input::Edit;
use catalog_model::merge::merge_search_terms;
use correction_core::catalog::Snapshot;
use credit_role_repo::mutation as credit_role;
use domain::text::SearchTerms;
use domain::validation::ValidationError;
use entity::correction_submission;
use event_repo::correction as event;
use infra_db::DatabaseTransaction;
use infra_db::error::MutationError;
use label_repo::mutation as label;
use release_repo::mutation as release;
use sea_orm::ConnectionTrait;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use song_core::SongDraft;
use song_lyrics_repo::correction as song_lyrics;
use song_repo::mutation as song;
use tag_repo::mutation as tag;
use three_way::ThreeWay;

use super::{Input, SubmissionError};
use crate::shared::error::InternalError;

#[cfg(test)]
mod tests;

fn encode(snapshot: impl Serialize) -> Result<Value, InternalError> {
    serde_json::to_value(snapshot).map_err(InternalError::new)
}

pub(super) fn validate_baseline_round_trip<T: DeserializeOwned + Serialize>(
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

fn artist_baseline(
    basis: &Value,
    id: i32,
) -> Result<artist_core::Snapshot, SubmissionError> {
    let snapshot =
        validate_baseline_round_trip::<artist_core::Snapshot>(basis)?;
    snapshot
        .validate_membership_keys(id)
        .map_err(|_| SubmissionError::invalid_baseline())?;
    Ok(snapshot)
}

fn song_baseline(
    basis: &Value,
    id: i32,
) -> Result<song_core::Snapshot, SubmissionError> {
    let snapshot = validate_baseline_round_trip::<song_core::Snapshot>(basis)?;
    if !snapshot.relations_match_song(id) {
        return Err(SubmissionError::invalid_baseline());
    }
    Ok(snapshot)
}

pub(super) struct Draft {
    pub(super) base: Snapshot,
    pub(super) proposed: Snapshot,
}

impl Input {
    pub(super) fn inherit_search_terms(
        &mut self,
        basis: &Value,
        prior: Option<&correction_submission::Model>,
    ) -> Result<(), SubmissionError> {
        let terms = match self {
            Self::Label(input) => &mut input.search_terms,
            Self::Release(input) => &mut input.search_terms,
            Self::Song(input) => &mut input.search_terms,
            _ => return Ok(()),
        };
        if terms.is_some() {
            return Ok(());
        }

        let read = |snapshot: &Value| {
            SearchTerms::deserialize(&snapshot["search_terms"])
        };
        let baseline =
            read(basis).map_err(|_| SubmissionError::invalid_baseline())?;
        let inherited = if let Some(prior) = prior {
            let base =
                read(&prior.baseline_snapshot).map_err(InternalError::new)?;
            let proposed =
                read(&prior.proposed_snapshot).map_err(InternalError::new)?;
            merge_search_terms(ThreeWay::new(&base, &proposed, &baseline))
                .ok_or_else(|| {
                    ValidationError::new(
                        "Provide search_terms to resolve conflicting changes",
                    )
                })?
        } else {
            baseline
        };
        *terms = Some(inherited);
        Ok(())
    }

    pub(super) async fn draft(
        self,
        db: &impl ConnectionTrait,
        id: i32,
        basis: &Value,
    ) -> Result<Draft, SubmissionError> {
        Ok(match self {
            Input::Artist(input) => Draft {
                base: Snapshot::Artist(artist_baseline(basis, id)?),
                proposed: Snapshot::Artist(
                    ArtistDraft::try_from(Edit { id, input })?.into(),
                ),
            },
            Input::Label(input) => Draft {
                base: Snapshot::Label(validate_baseline_round_trip(basis)?),
                proposed: Snapshot::Label(input.try_into()?),
            },
            Input::Release(input) => {
                let base = validate_baseline_round_trip::<
                    release_core::Snapshot,
                >(basis)?;
                let proposed = base.from_draft(input)?;
                Draft {
                    base: Snapshot::Release(base),
                    proposed: Snapshot::Release(proposed),
                }
            }
            Input::Song(input) => Draft {
                base: Snapshot::Song(song_baseline(basis, id)?),
                proposed: Snapshot::Song(
                    SongDraft::try_from(Edit { id, input })?.into(),
                ),
            },
            Input::Tag(input) => Draft {
                base: Snapshot::Tag(validate_baseline_round_trip(basis)?),
                proposed: Snapshot::Tag(Edit { id, input }.try_into()?),
            },
            Input::Event(input) => Draft {
                base: Snapshot::Event(validate_baseline_round_trip(basis)?),
                proposed: Snapshot::Event(input.into()),
            },
            Input::SongLyrics(input) => {
                let base = validate_baseline_round_trip(basis)?;
                if !song_lyrics::validate_target(db, id, &base).await? {
                    return Err(SubmissionError::NotFound);
                }
                let proposed = base.from_draft(id, input)?;
                Draft {
                    base: Snapshot::SongLyrics(base),
                    proposed: Snapshot::SongLyrics(proposed),
                }
            }
            Input::CreditRole(input) => Draft {
                base: Snapshot::CreditRole(validate_baseline_round_trip(
                    basis,
                )?),
                proposed: Snapshot::CreditRole(input.try_into()?),
            },
        })
    }

    pub(super) async fn proposal(
        self,
        db: &DatabaseTransaction,
        id: i32,
        basis: &Value,
    ) -> Result<Value, SubmissionError> {
        let references;
        let proposed = match self {
            Input::Artist(input) => {
                artist_baseline(basis, id)?;
                if !artist_repo::exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let draft: ArtistDraft = Edit { id, input }.try_into()?;
                references =
                    artist::validate_references(db, draft.artist()).await;
                Snapshot::Artist(draft.into())
            }
            Input::Label(input) => {
                validate_baseline_round_trip::<label_core::Snapshot>(basis)?;
                if !label_repo::correction::target_exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let snapshot = label_core::Snapshot::try_from(input)?;
                references = label::validate_references(db, &snapshot).await;
                Snapshot::Label(snapshot)
            }
            Input::Release(input) => {
                let base = validate_baseline_round_trip::<
                    release_core::Snapshot,
                >(basis)?;
                if !release_repo::exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let snapshot = base.from_draft(input)?;
                references = release::validate_references(db, &snapshot).await;
                Snapshot::Release(snapshot)
            }
            Input::Song(input) => {
                song_baseline(basis, id)?;
                if !song_repo::read::exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let draft: SongDraft = Edit { id, input }.try_into()?;
                references = song::validate_references(db, draft.song()).await;
                Snapshot::Song(draft.into())
            }
            Input::Tag(input) => {
                validate_baseline_round_trip::<tag_core::Snapshot>(basis)?;
                if !tag_repo::correction::target_exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let snapshot: tag_core::Snapshot =
                    Edit { id, input }.try_into()?;
                references =
                    tag::validate_references(db, snapshot.related_tag_ids())
                        .await;
                Snapshot::Tag(snapshot)
            }
            Input::CreditRole(input) => {
                validate_baseline_round_trip::<credit_role_core::Snapshot>(
                    basis,
                )?;
                if !credit_role_repo::correction::target_exists(db, id).await? {
                    return Err(SubmissionError::NotFound);
                }

                let snapshot = credit_role_core::Snapshot::try_from(input)?;
                references =
                    credit_role::validate_references(db, &snapshot).await;
                Snapshot::CreditRole(snapshot)
            }
            Input::Event(input) => {
                validate_baseline_round_trip::<event_core::Snapshot>(basis)?;
                let proposed = event::proposal(db, id, input)
                    .await?
                    .ok_or(SubmissionError::NotFound)?;
                return Ok(encode(proposed)?);
            }
            Input::SongLyrics(input) => {
                let baseline = validate_baseline_round_trip(basis)?;
                let proposed = song_lyrics::proposal(db, id, &baseline, input)
                    .await?
                    .ok_or(SubmissionError::NotFound)?;
                return Ok(encode(proposed)?);
            }
        };

        match references {
            Ok(()) => Ok(encode(proposed)?),
            Err(MutationError::Database(error)) => Err(error.into()),
            Err(MutationError::Validation(error)) => {
                let invalid = infra_db::trace(
                    "correction.edit.references",
                    proposed.invalid_references(db, id, []),
                )
                .await
                .map_err(InternalError::new)?;
                if invalid.is_empty() {
                    return Err(error.into());
                }
                Err(SubmissionError::InvalidReferences {
                    references: Box::new(invalid.into()),
                })
            }
        }
    }
}
