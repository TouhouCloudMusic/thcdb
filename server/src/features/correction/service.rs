use correction_core::SubmissionRef;
use infra_db::{SeaOrmRepository, SeaOrmTxRepo};
use notification_core::CorrectionModerationAction;

use super::{ModerationError, SubmissionError, submission};
use crate::features::correction::CorrectionEntity;
use crate::features::user::User;
use crate::features::user_event::{UserEvent, UserEventSender};

#[cfg(all(test, feature = "integration-test"))]
mod event_moderation_tests;
#[cfg(all(test, feature = "integration-test"))]
mod location_tests;
#[cfg(all(test, feature = "integration-test"))]
mod observation_tests;
#[cfg(all(test, feature = "integration-test"))]
mod song_moderation_tests;
#[cfg(all(test, feature = "integration-test"))]
mod tag_moderation_tests;

#[fastrace::trace(name = "correction.service.approve")]
pub async fn approve_submission(
    repo: &SeaOrmRepository,
    user_events: UserEventSender,
    target: SubmissionRef,
    user: User,
) -> Result<(), ModerationError> {
    let actor_user_id = user.id;
    let tx_repo = repo.begin_tx().await?;

    let tx = tx_repo.conn();
    let author_id = correction_core::approve(tx, target, actor_user_id).await?;

    let notification_recipients = correction_notification::create_moderated(
        tx,
        actor_user_id,
        target.correction_id,
        author_id,
        CorrectionModerationAction::Approved,
    )
    .await?;

    tx_repo.commit().await?;
    user_events.publish(
        UserEvent::NotificationInboxUpdated,
        notification_recipients.user_ids,
    );

    Ok(())
}

#[fastrace::trace(name = "correction.service.close")]
pub async fn close_submission(
    repo: &SeaOrmRepository,
    user_events: UserEventSender,
    target: SubmissionRef,
    user: User,
) -> Result<(), ModerationError> {
    let actor_user_id = user.id;
    let tx_repo = repo.begin_tx().await?;

    let tx = tx_repo.conn();
    let author_id = correction_core::close(tx, target, actor_user_id).await?;
    if actor_user_id == author_id {
        tx_repo.commit().await?;
        return Ok(());
    }

    let notification_recipients = correction_notification::create_moderated(
        tx,
        actor_user_id,
        target.correction_id,
        author_id,
        CorrectionModerationAction::Closed,
    )
    .await?;

    tx_repo.commit().await?;
    user_events.publish(
        UserEvent::NotificationInboxUpdated,
        notification_recipients.user_ids,
    );

    Ok(())
}

pub async fn create<T: CorrectionEntity>(
    repo: &SeaOrmTxRepo,
    entity_id: i32,
    author: User,
    description: String,
) -> Result<i32, SubmissionError> {
    submission::record_auto_approved_creation(
        repo,
        T::entity_type(),
        entity_id,
        author.id,
        description,
        serde_json::Map::new(),
    )
    .await
}
