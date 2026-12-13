use entity::correction as correction_entity;
use entity::correction::{Column, Entity};
use entity::enums::{CorrectionStatus, EntityType};
use fastrace::prelude::LocalSpan;
use infra_db::SeaOrmRepository;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, QueryTrait, Select,
};
use sea_query::{Expr, all};

use crate::infra::database::error::{DatabaseError, DatabaseResultExt};
use crate::shared::http::CorrectionSortField;

pub(crate) fn order_by_latest_correction<E: EntityTrait>(
    mut select: Select<E>,
    id: E::Column,
    entity_type: EntityType,
    sort_field: CorrectionSortField,
    sort_direction: sea_orm::Order,
) -> Select<E> {
    QueryTrait::query(&mut select).inner_join(
        Entity,
        id.into_expr().equals(Column::EntityId.as_column_ref()),
    );
    let latest = match sort_field {
        CorrectionSortField::CreatedAt => Column::CreatedAt.max(),
        // PostgreSQL treats NULL as greater than any timestamp, but MAX ignores it.
        // Keep the sort key NULL if any correction is still unhandled.
        CorrectionSortField::UpdatedAt => Expr::case(
            Column::HandledAt.count().eq(Column::Id.count()),
            Column::HandledAt.max(),
        )
        .into(),
    };
    select
        .filter(Column::EntityType.eq(entity_type))
        .group_by(id)
        .order_by(latest, sort_direction)
}

#[infra_db::observe("correction.find_sorted_entity_ids")]
pub(crate) async fn correction_sorted_entity_ids(
    db: &impl ConnectionTrait,
    entity_type: EntityType,
    sort_field: CorrectionSortField,
    sort_direction: sea_orm::Order,
) -> Result<Vec<i32>, DatabaseError> {
    let sort_field = match sort_field {
        CorrectionSortField::CreatedAt => {
            correction_core::CorrectionSortField::CreatedAt
        }
        CorrectionSortField::UpdatedAt => {
            correction_core::CorrectionSortField::HandledAt
        }
    };

    correction_core::correction_sorted_entity_ids(
        db,
        entity_type,
        sort_field,
        sort_direction,
    )
    .await
}

#[infra_db::observe("correction.find_pending_id")]
pub async fn find_pending_id(
    repo: &SeaOrmRepository,
    entity_id: i32,
    entity_type: EntityType,
) -> Result<Option<i32>, DatabaseError> {
    LocalSpan::add_properties(|| {
        [
            ("entity_id", entity_id.to_string()),
            ("entity_type", format!("{entity_type:?}")),
        ]
    });

    let model = correction_entity::Entity::find()
        .filter(all![
            correction_entity::Column::EntityId.eq(entity_id),
            correction_entity::Column::EntityType.eq(entity_type),
            correction_entity::Column::Status.eq(CorrectionStatus::Pending),
        ])
        .order_by_desc(correction_entity::Column::CreatedAt)
        .one(&repo.conn)
        .await
        .inspect_err(|err| {
            log::error!(
                target: "features.correction.repo",
                operation = "correction.find_pending_id",
                error:% = err;
                "correction repository operation failed"
            );
        })
        .db_context("find pending correction")?;

    Ok(model.map(|model| model.id))
}

#[cfg(all(test, feature = "integration-test"))]
mod tests {
    use std::time::Duration;

    use anyhow::{Context, Result, bail};
    use correction_core::{CreateResult, NewSubmission};
    use entity::correction;
    use entity::enums::{CorrectionStatus, CorrectionType, EntityType};
    use futures_util::TryFutureExt;
    use infra_testing::MockUser;
    use sea_orm::ActiveValue::{NotSet, Set};
    use sea_orm::{
        ActiveModelTrait, ConnectionTrait, DbErr, EntityTrait, IntoActiveModel,
        QuerySelect, RuntimeErr, SqlxError,
    };
    use sea_query::{LockBehavior, LockType};
    use tokio::time::timeout;

    use crate::features::correction::test_support::wait_for_waiter;
    use crate::infra::integration_test::fixture::MockSong;
    use crate::infra::integration_test::test_connection;

    async fn insert_pending_correction(
        conn: &impl ConnectionTrait,
        entity_id: i32,
    ) -> Result<correction::Model> {
        let author = MockUser::with_label("correction_author")
            .insert(conn)
            .await?;
        Ok(correction::Entity::insert(correction::ActiveModel {
            id: NotSet,
            status: Set(CorrectionStatus::Pending),
            r#type: Set(CorrectionType::Update),
            entity_type: Set(EntityType::Song),
            entity_id: Set(entity_id),
            author_id: Set(author.id),
            moderator_id: Set(None),
            created_at: NotSet,
            handled_at: NotSet,
        })
        .exec_with_returning(conn)
        .await?)
    }

    #[tokio::test]
    async fn inserting_a_pending_correction_holds_the_conflicting_row_lock_until_the_transaction_ends()
    -> Result<()> {
        let conn = test_connection().await?;
        let song = MockSong::titled("correction race song")
            .insert(&conn)
            .await?;
        let existing = insert_pending_correction(&conn, song.id).await?;
        let existing_id = existing.id;

        let submission = conn.begin().await?;
        let result = NewSubmission {
            author_id: existing.author_id,
            description: String::new(),
            baseline_snapshot: serde_json::json!({"title": "Song"}),
            proposed_snapshot: serde_json::json!({"title": "Edited song"}),
        }
        .create_pending(&submission, EntityType::Song, song.id)
        .await?;
        assert!(
            matches!(result, CreateResult::Conflict { correction_id } if correction_id == existing_id)
        );

        let lock_attempt = conn.begin().await?;
        let Err(error) = correction::Entity::find_by_id(existing_id)
            .lock_with_behavior(LockType::Update, LockBehavior::Nowait)
            .one(&lock_attempt)
            .await
        else {
            bail!("conflicting correction was not locked");
        };
        assert!(matches!(
            error,
            DbErr::Query(RuntimeErr::SqlxError(SqlxError::Database(error)))
                if error.code().as_deref() == Some("55P03")
        ));
        lock_attempt.rollback().await?;

        submission.rollback().await?;
        let lock_after_submission = conn.begin().await?;
        let correction = correction::Entity::find_by_id(existing_id)
            .lock_with_behavior(LockType::Update, LockBehavior::Nowait)
            .one(&lock_after_submission)
            .await?;
        lock_after_submission.rollback().await?;

        assert!(correction.is_some());

        Ok(())
    }

    #[tokio::test]
    async fn inserting_a_pending_correction_creates_a_new_row_after_moderation_commits()
    -> Result<()> {
        let conn = test_connection().await?;
        let song = MockSong::titled("correction reverse race song")
            .insert(&conn)
            .await?;
        let existing = insert_pending_correction(&conn, song.id).await?;
        let moderator = MockUser::with_label("moderator").insert(&conn).await?;

        let moderation = conn.begin().await?;
        let mut moderated = existing.clone().into_active_model();
        moderated.status = Set(CorrectionStatus::Closed);
        moderated.moderator_id = Set(Some(moderator.id));
        moderated.handled_at = Set(Some(chrono::Utc::now().into()));
        moderated.update(&moderation).await?;

        let submission = conn.begin().await?;
        let next = NewSubmission {
            author_id: moderator.id,
            description: String::new(),
            baseline_snapshot: serde_json::json!({"title": "Song"}),
            proposed_snapshot: serde_json::json!({"title": "Edited song"}),
        };
        let commit = async {
            wait_for_waiter(&conn, &moderation).await?;
            moderation.commit().await?;
            Ok::<_, anyhow::Error>(())
        };
        let create =
            next.create_pending(&submission, EntityType::Song, song.id);
        let (created, ()) = timeout(Duration::from_secs(10), async {
            tokio::try_join!(create.err_into::<anyhow::Error>(), commit)
        })
        .await
        .context(
            "creating a correction should wait for moderation to commit",
        )??;
        let created_id = match created {
            CreateResult::Created { correction_id } => correction_id,
            CreateResult::Conflict { correction_id } => {
                bail!("submission returned stale conflict {correction_id}")
            }
        };

        assert_ne!(created_id, existing.id);
        let created = correction::Entity::find_by_id(created_id)
            .one(&submission)
            .await?
            .context("created correction should exist")?;
        submission.rollback().await?;
        assert_eq!(created.status, CorrectionStatus::Pending);
        assert_eq!(created.author_id, moderator.id);
        assert_eq!(created.moderator_id, None);

        Ok(())
    }
}
