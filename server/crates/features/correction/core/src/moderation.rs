use artist_repo::correction::{ApplyError, InvalidMembershipReference};
use auth_core::permission::{Permission, user_has_permission};
use chrono::Utc;
use domain::correction::{ApplyOutcome, SubmittedChanges};
use entity::correction;
use entity::enums::{CorrectionStatus, EntityType};
use fastrace::prelude::LocalSpan;
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt};
use infra_error::{BoxedError, ContextError};
use sea_orm::ActiveValue::Set;
use sea_orm::{ActiveModelTrait, IntoActiveModel};

use crate::{
    PendingCorrection, PendingCorrectionError, SubmissionRef, catalog,
    lock_correction,
};

#[derive(Debug, derive_more::Display, derive_more::Error)]
enum ConflictReason {
    #[display("Correction already handled")]
    AlreadyHandled,
    #[display("The correction has a newer submission")]
    SubmissionChanged,
    #[display("The formal data has changed since this correction was edited")]
    Outdated,
    #[display("{_0}")]
    InvalidMembershipReference(InvalidMembershipReference),
    #[display("{_0}")]
    InvalidReference(catalog::InvalidReference),
}

#[derive(Debug, derive_more::Display)]
#[display("{_0}")]
pub struct ModerationConflict(ConflictReason);

impl std::error::Error for ModerationConflict {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub enum ModerationError {
    #[display("Permission denied")]
    PermissionDenied,
    #[display("Correction not found")]
    NotFound,
    #[display("Correction conflict")]
    Conflict(ModerationConflict),
    #[display("Failed to moderate the correction")]
    #[from(DatabaseError, BoxedError, ContextError)]
    Internal(#[error(source)] BoxedError),
}

impl From<PendingCorrectionError> for ModerationError {
    fn from(source: PendingCorrectionError) -> Self {
        let reason = match source {
            PendingCorrectionError::AlreadyHandled => {
                ConflictReason::AlreadyHandled
            }
            PendingCorrectionError::SubmissionChanged { .. } => {
                ConflictReason::SubmissionChanged
            }
            PendingCorrectionError::Database(error) => return error.into(),
        };
        Self::Conflict(ModerationConflict(reason))
    }
}

impl From<ApplyError> for ModerationError {
    fn from(source: ApplyError) -> Self {
        match source {
            ApplyError::Internal(error) => Self::Internal(error),
            ApplyError::InvalidReference(reference) => {
                Self::Conflict(ModerationConflict(
                    ConflictReason::InvalidMembershipReference(reference),
                ))
            }
        }
    }
}

#[infra_db::observe("correction.update_status")]
async fn update_correction_status(
    tx: &DatabaseTransaction,
    correction: correction::ActiveModel,
) -> Result<(), DatabaseError> {
    correction
        .update(tx)
        .await
        .inspect_err(|err| {
            log::error!(
                target: "features.correction.repo",
                operation = "correction.update_status",
                error:% = err;
                "correction repository operation failed"
            );
        })
        .db_context("update correction status")?;

    Ok(())
}

enum Decision {
    Approved { moderator_id: i32 },
    ClosedByAuthor,
    ClosedByModerator { moderator_id: i32 },
}

impl Decision {
    async fn finish(
        self,
        pending: PendingCorrection<'_>,
    ) -> Result<i32, ModerationError> {
        let (tx, correction, submission) = pending.into_parts();
        let correction::Model {
            id,
            author_id,
            entity_id,
            entity_type,
            ..
        } = correction;
        let mut correction = correction.into_active_model();
        let operation = match self {
            Self::Approved { moderator_id } => {
                if !matches!(
                    entity_type,
                    EntityType::Event | EntityType::SongLyrics
                ) {
                    let proposed = catalog::Snapshot::decode(
                        entity_type,
                        &submission.proposed_snapshot,
                    )?;
                    let invalid =
                        proposed.lock_references(tx, entity_id).await?;
                    if let Some(reference) = invalid.into_iter().next() {
                        return Err(ModerationError::Conflict(
                            ModerationConflict(
                                ConflictReason::InvalidReference(reference),
                            ),
                        ));
                    }
                }
                let changes = SubmittedChanges {
                    entity_id,
                    baseline_snapshot: submission.baseline_snapshot,
                    proposed_snapshot: submission.proposed_snapshot,
                };
                match catalog::apply(tx, entity_type, changes).await? {
                    ApplyOutcome::Applied => {}
                    ApplyOutcome::NotFound => {
                        return Err(ModerationError::NotFound);
                    }
                    ApplyOutcome::Outdated => {
                        return Err(ModerationError::Conflict(
                            ModerationConflict(ConflictReason::Outdated),
                        ));
                    }
                }

                correction.status = Set(CorrectionStatus::Approved);
                correction.moderator_id = Set(Some(moderator_id));
                "correction.approve"
            }
            Self::ClosedByAuthor => {
                correction.status = Set(CorrectionStatus::Closed);
                correction.moderator_id = Set(None);
                "correction.close"
            }
            Self::ClosedByModerator { moderator_id } => {
                correction.status = Set(CorrectionStatus::Closed);
                correction.moderator_id = Set(Some(moderator_id));
                "correction.close"
            }
        };
        correction.handled_at = Set(Some(Utc::now().into()));

        infra_db::observe::<_, DatabaseError, _>(operation, async {
            LocalSpan::add_properties(|| {
                [
                    ("correction_id", id.to_string()),
                    ("entity_id", entity_id.to_string()),
                    ("entity_type", format!("{entity_type:?}")),
                ]
            });
            if let Set(Some(id)) = correction.moderator_id {
                LocalSpan::add_property(|| ("moderator_id", id.to_string()));
            }
            update_correction_status(tx, correction).await?;
            Ok(())
        })
        .await?;
        Ok(author_id)
    }
}

/// Applies the reviewed submission and returns the correction author's ID for notification.
pub async fn approve(
    tx: &DatabaseTransaction,
    target: SubmissionRef,
    moderator_id: i32,
) -> Result<i32, ModerationError> {
    let locked = lock_correction(tx, target)
        .await?
        .ok_or(ModerationError::NotFound)?;
    if !user_has_permission(tx, moderator_id, Permission::CorrectionManage)
        .await?
    {
        return Err(ModerationError::PermissionDenied);
    }

    let pending = locked.verify_pending_submission().await?;
    Decision::Approved { moderator_id }.finish(pending).await
}

/// Closes a pending correction without applying it and returns its author's ID.
pub async fn close(
    tx: &DatabaseTransaction,
    target: SubmissionRef,
    actor_id: i32,
) -> Result<i32, ModerationError> {
    let locked = lock_correction(tx, target)
        .await?
        .ok_or(ModerationError::NotFound)?;
    let decision = if actor_id == locked.correction().author_id {
        Decision::ClosedByAuthor
    } else if user_has_permission(tx, actor_id, Permission::CorrectionManage)
        .await?
    {
        Decision::ClosedByModerator {
            moderator_id: actor_id,
        }
    } else {
        return Err(ModerationError::PermissionDenied);
    };

    let pending = locked.verify_pending_submission().await?;
    decision.finish(pending).await
}
