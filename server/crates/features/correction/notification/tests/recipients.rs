use anyhow::Result;
use entity::enums::{CorrectionStatus, CorrectionType, EntityType};
use entity::{correction, correction_subscription};
use infra_db::DatabaseTransaction;
use infra_testing::{MockUser, test_connection};
use notification_core::CorrectionModerationAction;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::EntityTrait;

async fn insert_subscribed_correction(
    tx: &DatabaseTransaction,
    author_id: i32,
    subscriber_id: i32,
) -> Result<i32> {
    let correction = correction::Entity::insert(correction::ActiveModel {
        id: NotSet,
        author_id: Set(author_id),
        moderator_id: Set(None),
        status: Set(CorrectionStatus::Pending),
        r#type: Set(CorrectionType::Update),
        entity_type: Set(EntityType::Song),
        entity_id: Set(1),
        created_at: NotSet,
        handled_at: NotSet,
    })
    .exec(tx)
    .await?;

    correction_subscription::Entity::insert(
        correction_subscription::ActiveModel {
            user_id: Set(subscriber_id),
            correction_id: Set(correction.last_insert_id),
        },
    )
    .exec(tx)
    .await?;
    Ok(correction.last_insert_id)
}

#[tokio::test]
async fn correction_moderation_notifies_authors_instead_of_subscribers()
-> Result<()> {
    let tx = test_connection().await.begin().await?;
    let actor = MockUser::with_label("moderation_recipient_actor")
        .insert(&tx)
        .await?;
    let author = MockUser::with_label("moderation_recipient_author")
        .insert(&tx)
        .await?;
    let subscriber = MockUser::with_label("moderation_recipient_subscriber")
        .insert(&tx)
        .await?;
    let correction_id =
        insert_subscribed_correction(&tx, author.id, subscriber.id).await?;

    let recipients = correction_notification::create_moderated(
        &tx,
        actor.id,
        correction_id,
        author.id,
        CorrectionModerationAction::Approved,
    )
    .await?;
    tx.rollback().await?;

    assert_eq!(recipients.user_ids.as_slice(), [author.id]);

    Ok(())
}

#[tokio::test]
async fn correction_update_notifications_deduplicate_by_submission_id()
-> Result<()> {
    let tx = test_connection().await.begin().await?;
    let actor = MockUser::with_label("correction_update_actor")
        .insert(&tx)
        .await?;
    let subscriber = MockUser::with_label("correction_update_subscriber")
        .insert(&tx)
        .await?;
    let correction_id =
        insert_subscribed_correction(&tx, actor.id, subscriber.id).await?;

    let first_id = 1_i64;
    let later_id = first_id + (1_i64 << 32);
    for submission_id in [first_id, later_id] {
        let delivered = correction_notification::create_submission_updated(
            &tx,
            actor.id,
            correction_id,
            submission_id,
        )
        .await?;
        assert_eq!(delivered.user_ids.as_slice(), [subscriber.id]);
    }

    let retry = correction_notification::create_submission_updated(
        &tx,
        actor.id,
        correction_id,
        later_id,
    )
    .await?;
    assert!(retry.user_ids.is_empty());

    tx.rollback().await?;
    Ok(())
}
