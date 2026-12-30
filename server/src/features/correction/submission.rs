use artist_core::ArtistForm;
use auth_core::permission::{Permission, user_has_permission};
use correction_core::catalog::Snapshot;
pub(super) use correction_core::latest_submission as latest;
use correction_core::{NewSubmission, PendingCorrection, SubmissionRef};
use credit_role_repo::mutation::NewCreditRole;
use entity::correction;
use entity::enums::{CorrectionType, EntityType};
use event_repo::mutation::NewEvent;
use infra_db::query::lock_rows;
use infra_db::{DatabaseTransaction, SeaOrmTxRepo};
use label_repo::mutation::NewLabel;
use release_repo::mutation::NewRelease;
use sea_orm::ConnectionTrait;
use serde_json::Value;
use song_core::SongForm;
use song_lyrics_repo::mutation::NewSongLyricsEdit;
use tag_repo::mutation::NewTag;

use super::SubmissionError;
use super::edit::CorrectionEditData;
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{CorrectionEntity, CorrectionSubmitResult};
use crate::features::user::User;
use crate::features::user_event::UserEvent;
use crate::infra::database::error::{DatabaseError, DatabaseResultExt};
use crate::shared::error::InternalError;

mod proposal;
#[cfg(test)]
mod tests;

#[derive(derive_more::From)]
pub(crate) enum Input {
    Artist(ArtistForm),
    Label(NewLabel),
    Release(NewRelease),
    Song(SongForm),
    Tag(NewTag),
    Event(NewEvent),
    SongLyrics(NewSongLyricsEdit),
    CreditRole(NewCreditRole),
}

pub(crate) async fn record_auto_approved_creation(
    tx_repo: &SeaOrmTxRepo,
    entity_type: EntityType,
    entity_id: i32,
    author_id: i32,
    description: String,
    basis: serde_json::Map<String, Value>,
) -> Result<i32, SubmissionError> {
    let tx = tx_repo.conn();
    let correction_id = {
        let created = Snapshot::load(tx, entity_type, entity_id)
            .await?
            .ok_or(SubmissionError::NotFound)?;
        NewSubmission {
            author_id,
            description,
            baseline_snapshot: Value::Object(basis),
            proposed_snapshot: serde_json::to_value(created)
                .map_err(InternalError::new)?,
        }
        .record_auto_approved_creation(tx, entity_type, entity_id)
        .await?
    };
    correction_subscription::subscribe(tx, author_id, correction_id)
        .await
        .db_context("subscribe correction author")?;
    Ok(correction_id)
}

pub(super) async fn ensure_can_edit(
    db: &impl ConnectionTrait,
    &User { id: user_id, .. }: &User,
    &correction::Model {
        entity_type: target_type,
        entity_id: target_id,
        r#type,
        author_id,
        ..
    }: &correction::Model,
    entity_type: EntityType,
    entity_id: i32,
) -> Result<(), SubmissionError> {
    let matches_target = target_type == entity_type
        && target_id == entity_id
        && r#type == CorrectionType::Update;
    if !matches_target {
        return Err(SubmissionError::NotFound);
    }
    let can_edit = author_id == user_id
        || user_has_permission(db, user_id, Permission::CorrectionManage)
            .await
            .db_context("check correction manage permission")?;
    if can_edit {
        Ok(())
    } else {
        Err(SubmissionError::PermissionDenied)
    }
}

pub(super) struct PreparedSubmission<'tx> {
    pending: Option<PendingCorrection<'tx>>,
    pub(super) draft: NewSubmission,
}

pub(crate) struct Submission<T> {
    pub(crate) entity_id: i32,
    pub(crate) target: Option<SubmissionRef>,
    pub(crate) data: T,
    pub(crate) description: String,
    pub(crate) baseline_snapshot: Value,
}

impl<T: Into<Input>> Submission<T> {
    pub(super) async fn prepare<'tx>(
        self,
        tx: &'tx DatabaseTransaction,
        user: &User,
        entity_type: EntityType,
    ) -> Result<PreparedSubmission<'tx>, SubmissionError> {
        let Self {
            entity_id,
            target,
            data,
            description,
            baseline_snapshot,
        } = self;

        let pending =
            lock_pending_for_edit(tx, user, target, entity_type, entity_id)
                .await?;
        let mut data = data.into();
        let prior = pending.as_ref().map(PendingCorrection::latest_submission);
        data.inherit_search_terms(&baseline_snapshot, prior)?;

        if let Some(submission) = target {
            let current = Snapshot::load(tx, entity_type, entity_id)
                .await?
                .ok_or(SubmissionError::NotFound)?;
            let published =
                serde_json::to_value(&current).map_err(InternalError::new)?;
            if published != baseline_snapshot {
                // Upstream may have removed references that the draft still carries.
                let draft =
                    data.draft(tx, entity_id, &baseline_snapshot).await?;
                let edit = CorrectionEditData::rebase(
                    tx,
                    entity_id,
                    submission,
                    description,
                    draft.base,
                    draft.proposed,
                    current,
                )
                .await?;
                return Err(SubmissionError::PublishedChanged {
                    correction_id: submission.correction_id,
                    edit: Box::new(edit),
                });
            }
        }

        let proposed_snapshot =
            data.proposal(tx, entity_id, &baseline_snapshot).await?;
        let draft = NewSubmission {
            author_id: user.id,
            description,
            baseline_snapshot,
            proposed_snapshot,
        };
        Ok(PreparedSubmission { pending, draft })
    }
}

impl<T: CorrectionEntity + Into<Input>> Submission<T> {
    pub(crate) async fn submit(
        self,
        app: &ArcAppState,
        user: User,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = app
            .sea_orm_repo
            .begin_tx()
            .await
            .db_context("begin correction submission")?;
        let tx = tx_repo.conn();
        let entity_type = T::entity_type();
        let entity_id = self.entity_id;
        let PreparedSubmission { pending, draft } =
            self.prepare(tx, &user, entity_type).await?;
        if draft.proposed_snapshot == draft.baseline_snapshot {
            return Err(SubmissionError::EmptyProposal);
        }

        let (correction_id, new_submission_id) =
            if let Some(correction) = pending {
                let updated = correction
                    .update(draft)
                    .await?
                    .ok_or(SubmissionError::DuplicateSubmission)?;
                (updated.correction_id, Some(updated.submission_id))
            } else {
                let correction_id =
                    draft.create_pending(tx, entity_type, entity_id).await?;
                (correction_id, None)
            };

        correction_subscription::subscribe(tx, user.id, correction_id)
            .await
            .db_context("subscribe correction author")?;

        let notification_recipients = if let Some(id) = new_submission_id {
            correction_notification::create_submission_updated(
                tx,
                user.id,
                correction_id,
                id,
            )
            .await?
        } else {
            correction_notification::create_review_requested(
                tx,
                user.id,
                correction_id,
            )
            .await?
        };

        tx_repo
            .commit()
            .await
            .db_context("commit correction submission")?;
        app.user_events.publish(
            UserEvent::NotificationInboxUpdated,
            notification_recipients.user_ids,
        );

        Ok(CorrectionSubmitResult {
            correction_id,
            entity_id,
        })
    }
}

async fn lock_pending_for_edit<'tx>(
    tx: &'tx infra_db::DatabaseTransaction,
    user: &User,
    target: Option<SubmissionRef>,
    entity_type: EntityType,
    entity_id: i32,
) -> Result<Option<PendingCorrection<'tx>>, SubmissionError> {
    let Some(target) = target else {
        return Ok(None);
    };
    let locked = correction_core::lock_correction(tx, target)
        .await?
        .ok_or(SubmissionError::NotFound)?;
    ensure_can_edit(tx, user, locked.correction(), entity_type, entity_id)
        .await?;
    let pending = locked.verify_pending_submission().await?;

    // Keep the published snapshot stable until commit, just as approval does.
    let found = match entity_type {
        EntityType::Artist => {
            lock_rows(tx, entity::artist::Column::Id, [entity_id]).await
        }
        EntityType::Label => {
            lock_rows(tx, entity::label::Column::Id, [entity_id]).await
        }
        EntityType::Release => {
            lock_rows(tx, entity::release::Column::Id, [entity_id]).await
        }
        EntityType::Song => {
            lock_rows(tx, entity::song::Column::Id, [entity_id]).await
        }
        EntityType::Tag => {
            lock_rows(tx, entity::tag::Column::Id, [entity_id]).await
        }
        EntityType::Event => {
            lock_rows(tx, entity::event::Column::Id, [entity_id]).await
        }
        EntityType::CreditRole => {
            lock_rows(tx, entity::credit_role::Column::Id, [entity_id]).await
        }
        EntityType::SongLyrics => {
            song_lyrics_repo::correction::lock_song_for_lyrics(tx, entity_id)
                .await?
                .ok_or(SubmissionError::NotFound)?;
            return Ok(Some(pending));
        }
    }
    .db_context("lock correction target")?;
    if found.is_empty() {
        return Err(SubmissionError::NotFound);
    }
    Ok(Some(pending))
}

pub(crate) async fn pending_candidate(
    tx: &infra_db::DatabaseTransaction,
    entity_type: EntityType,
    entity_id: i32,
    correction_id: i32,
) -> Result<Option<Value>, DatabaseError> {
    let correction =
        super::repo::find_pending(tx, entity_type, entity_id, correction_id)
            .await?;
    if correction.is_none() {
        return Ok(None);
    }
    let submission = latest(tx, correction_id).await?;
    Ok(Some(submission.proposed_snapshot))
}
