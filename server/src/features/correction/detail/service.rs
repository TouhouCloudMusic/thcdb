use correction_core::catalog::Snapshot;
use domain::pagination::{Cursor, DEFAULT_LIMIT};
use entity::correction_subscription;
use entity::enums::{CorrectionStatus, EntityType};
use infra_db::{DatabaseTransaction, SeaOrmRepository};
use sea_orm::{
    AccessMode, ColumnTrait, ConnectionTrait, EntityTrait, IsolationLevel,
    QueryFilter,
};
use sea_query::all;
use serde::Deserialize;

use super::model::{
    CorrectionDetail, CorrectionParticipant, CorrectionRole, PendingReview,
    ReviewIssue,
};
use crate::features::comment::{CommentTargetKind, Service as CommentService};
use crate::features::correction::shared::repo;
use crate::features::correction::{ReadError, submission};
use crate::infra::database::error::{BrokenEntityReference, DatabaseResultExt};
use crate::shared::error::InternalError;

async fn participants(
    conn: &impl ConnectionTrait,
    &entity::correction::Model {
        author_id,
        moderator_id,
        ..
    }: &entity::correction::Model,
) -> Result<Vec<CorrectionParticipant>, ReadError> {
    let summaries = user_core::load_users(
        conn,
        std::iter::once(author_id).chain(moderator_id),
    )
    .await?;

    let user = |id| {
        summaries
            .get(&id)
            .ok_or(BrokenEntityReference { entity: "user", id })
            .db_context("resolve correction participant")
    };

    let mut users = vec![CorrectionParticipant {
        id: author_id,
        name: user(author_id)?.name.clone(),
        role: CorrectionRole::Author,
    }];
    if let Some(id) = moderator_id {
        users.push(CorrectionParticipant {
            id,
            name: user(id)?.name.clone(),
            role: CorrectionRole::Moderator,
        });
    }

    Ok(users)
}

async fn review_issues(
    tx: &DatabaseTransaction,
    target: &entity::correction::Model,
    submission: &entity::correction_submission::Model,
) -> Result<Vec<ReviewIssue>, InternalError> {
    if matches!(
        target.entity_type,
        EntityType::Event | EntityType::SongLyrics
    ) {
        return Ok(Vec::new());
    }

    let proposed =
        Snapshot::decode(target.entity_type, &submission.proposed_snapshot)
            .map_err(InternalError::new)?;
    let memberships = if let Snapshot::Artist(artist) = &proposed {
        let baseline =
            artist_core::Snapshot::deserialize(&submission.baseline_snapshot)
                .map_err(InternalError::new)?;
        artist_repo::correction::review_memberships(
            tx,
            target.entity_id,
            &baseline,
            artist,
        )
        .await
        .map_err(InternalError::new)?
    } else {
        artist_repo::correction::MembershipReview::default()
    };
    let invalid = proposed
        .invalid_references(tx, target.entity_id, memberships.checked_artists)
        .await
        .map_err(InternalError::new)?;
    let issues = memberships
        .invalid
        .into_iter()
        .map(|reference| ReviewIssue::InvalidMembershipReference { reference })
        .chain(
            invalid
                .into_iter()
                .map(|reference| ReviewIssue::InvalidReference { reference }),
        )
        .collect();
    Ok(issues)
}

impl PendingReview {
    async fn load(
        tx: &DatabaseTransaction,
        correction: &entity::correction::Model,
        submission: &entity::correction_submission::Model,
    ) -> Result<Self, ReadError> {
        let current =
            Snapshot::load(tx, correction.entity_type, correction.entity_id)
                .await?
                .ok_or(ReadError::NotFound("Correction not found"))?;

        let current =
            serde_json::to_value(current).map_err(InternalError::new)?;
        let upstream_changes =
            repo::diff_snapshots(&submission.baseline_snapshot, &current);
        let issues = review_issues(tx, correction, submission).await?;

        Ok(Self {
            upstream_changes,
            issues,
        })
    }
}

#[derive(Clone)]
pub(super) struct Service {
    repo: SeaOrmRepository,
}

impl Service {
    pub(super) const fn new(repo: SeaOrmRepository) -> Self {
        Self { repo }
    }

    pub(super) async fn find_correction(
        &self,
        correction_id: i32,
        viewer_user_id: Option<i32>,
    ) -> Result<Option<CorrectionDetail>, ReadError> {
        let tx = self
            .repo
            .conn
            .begin_with_config(
                Some(IsolationLevel::RepeatableRead),
                Some(AccessMode::ReadOnly),
            )
            .await
            .db_context("begin correction detail transaction")?;

        let Some(model) = correction_core::find_correction(&tx, correction_id)
            .await
            .db_context("find correction detail")?
        else {
            return Ok(None);
        };

        let entity_name =
            repo::find_entity_name(&tx, model.entity_type, model.entity_id)
                .await
                .db_context("find correction entity name")?
                .ok_or(ReadError::NotFound("Correction not found"))?;

        let submitted = submission::latest(&tx, correction_id).await?;
        let users = participants(&tx, &model).await?;

        let proposed_changes = repo::diff_snapshots(
            &submitted.baseline_snapshot,
            &submitted.proposed_snapshot,
        );

        let review = if model.status == CorrectionStatus::Pending {
            Some(PendingReview::load(&tx, &model, &submitted).await?)
        } else {
            None
        };

        let is_subscribed = match viewer_user_id {
            Some(user_id) => Some(
                correction_subscription::Entity::find()
                    .filter(all![
                        correction_subscription::Column::UserId.eq(user_id),
                        correction_subscription::Column::CorrectionId
                            .eq(correction_id),
                    ])
                    .one(&tx)
                    .await
                    .db_context("check correction subscription")?
                    .is_some(),
            ),
            None => None,
        };

        tx.commit()
            .await
            .db_context("end correction detail transaction")?;

        let comments = CommentService::new(self.repo.clone())
            .list_comments(
                CommentTargetKind::Correction,
                correction_id,
                Cursor {
                    at: 0,
                    limit: DEFAULT_LIMIT,
                },
            )
            .await?;

        Ok(Some(CorrectionDetail {
            id: model.id,
            status: model.status,
            r#type: model.r#type,
            entity_id: model.entity_id,
            entity_type: model.entity_type,
            entity_name,
            created_at: model.created_at,
            handled_at: model.handled_at,
            users,
            latest_submission_id: submitted.id,
            proposed_changes,
            review,
            comments,
            is_subscribed,
        }))
    }
}
