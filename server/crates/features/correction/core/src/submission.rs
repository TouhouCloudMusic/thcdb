use entity::correction::{Column, Entity};
use entity::enums::{CorrectionStatus, EntityType};
use entity::{correction, correction_submission};
use fastrace::prelude::LocalSpan;
use infra_db::DatabaseTransaction;
use infra_db::error::{
    BrokenEntityReference, DatabaseError, DatabaseResultExt,
};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::sea_query::{Expr, OnConflict, Query};
use sea_orm::{
    ActiveEnum, ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect,
};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

#[derive(Clone, Copy, Serialize, ToSchema)]
pub struct SubmissionRef {
    pub correction_id: i32,
    pub submission_id: i64,
}

pub async fn latest_submission(
    db: &impl ConnectionTrait,
    correction_id: i32,
) -> Result<correction_submission::Model, DatabaseError> {
    correction_submission::Entity::find()
        .filter(correction_submission::Column::CorrectionId.eq(correction_id))
        .order_by_desc(correction_submission::Column::Id)
        .one(db)
        .await
        .db_context("load latest correction submission")?
        .ok_or(BrokenEntityReference {
            entity: "correction submission",
            id: correction_id,
        })
        .db_context("resolve latest correction submission")
}

pub enum CreateResult {
    Created { correction_id: i32 },
    Conflict { correction_id: i32 },
}

pub struct NewSubmission {
    pub author_id: i32,
    pub description: String,
    pub baseline_snapshot: Value,
    pub proposed_snapshot: Value,
}

impl NewSubmission {
    fn content_eq(
        &self,
        correction_submission::Model {
            baseline_snapshot,
            proposed_snapshot,
            description,
            ..
        }: &correction_submission::Model,
    ) -> bool {
        &self.baseline_snapshot == baseline_snapshot
            && &self.proposed_snapshot == proposed_snapshot
            && &self.description == description
    }

    async fn insert(
        self,
        tx: &DatabaseTransaction,
        correction_id: i32,
    ) -> Result<i64, DatabaseError> {
        let submission = correction_submission::ActiveModel {
            id: NotSet,
            correction_id: Set(correction_id),
            author_id: Set(self.author_id),
            submitted_at: NotSet,
            description: Set(self.description),
            baseline_snapshot: Set(self.baseline_snapshot),
            proposed_snapshot: Set(self.proposed_snapshot),
        }
        .insert(tx)
        .await
        .db_context("insert correction submission")?;
        Ok(submission.id)
    }

    /// Adds the new entity to correction history without requiring review.
    pub async fn record_auto_approved_creation(
        self,
        tx: &DatabaseTransaction,
        entity_type: EntityType,
        entity_id: i32,
    ) -> Result<i32, DatabaseError> {
        let correction = entity::correction::ActiveModel {
            id: NotSet,
            status: Set(CorrectionStatus::Approved),
            r#type: Set(entity::enums::CorrectionType::Create),
            entity_type: Set(entity_type),
            entity_id: Set(entity_id),
            author_id: Set(self.author_id),
            moderator_id: Set(None),
            created_at: NotSet,
            handled_at: NotSet,
        }
        .insert(tx)
        .await
        .db_context("insert approved creation correction")?;

        self.insert(tx, correction.id).await?;
        Ok(correction.id)
    }

    pub async fn create_pending(
        self,
        tx: &DatabaseTransaction,
        entity_type: EntityType,
        entity_id: i32,
    ) -> Result<CreateResult, DatabaseError> {
        let statement = {
            let query = Query::insert()
                .into_table(Entity)
                .columns([
                    Column::Status,
                    Column::Type,
                    Column::EntityType,
                    Column::EntityId,
                    Column::AuthorId,
                ])
                .values_panic([
                    CorrectionStatus::Pending.as_enum(),
                    entity::enums::CorrectionType::Update.as_enum(),
                    entity_type.as_enum(),
                    Expr::value(entity_id),
                    Expr::value(self.author_id),
                ])
                .on_conflict(
                    OnConflict::columns([Column::EntityType, Column::EntityId])
                        .target_and_where(Expr::cust(
                            r#""status" = 'Pending'::"CorrectionStatus""#,
                        ))
                        .value(
                            Column::EntityId,
                            Expr::column((Entity, Column::EntityId)),
                        )
                        .to_owned(),
                )
                .returning(
                    Query::returning().exprs([
                        Expr::column(Column::Id),
                        Expr::cust("old.id"),
                    ]),
                )
                .to_owned();
            tx.get_database_backend().build(&query)
        };
        let (correction_id, previous_correction_id): (i32, Option<i32>) = tx
            .query_one(statement)
            .await
            .db_context("insert correction")?
            .expect("the insert and conflict update should both return the correction ID")
            .try_get_many_by_index()
            .db_context("decode inserted correction")?;

        if let Some(correction_id) = previous_correction_id {
            return Ok(CreateResult::Conflict { correction_id });
        }

        self.insert(tx, correction_id).await?;
        Ok(CreateResult::Created { correction_id })
    }
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub enum PendingCorrectionError {
    #[display("Correction already handled")]
    AlreadyHandled,
    #[display("The correction has a newer submission")]
    SubmissionChanged { correction_id: i32 },
    #[display("{_0}")]
    #[from]
    Database(DatabaseError),
}

/// A locked correction awaiting review with the latest submission verified against the request.
pub struct PendingCorrection<'tx> {
    tx: &'tx DatabaseTransaction,
    correction: correction::Model,
    submission: correction_submission::Model,
}

impl<'tx> PendingCorrection<'tx> {
    pub const fn latest_submission(&self) -> &correction_submission::Model {
        &self.submission
    }

    /// Records a new submission without overwriting earlier drafts.
    /// Returns `None` if `next` has the same content as the latest submission.
    pub async fn update(
        self,
        next: NewSubmission,
    ) -> Result<Option<SubmissionRef>, DatabaseError> {
        if next.content_eq(&self.submission) {
            return Ok(None);
        }

        let correction_id = self.correction.id;
        let submission_id = next.insert(self.tx, correction_id).await?;
        Ok(Some(SubmissionRef {
            correction_id,
            submission_id,
        }))
    }

    pub(super) fn into_parts(
        self,
    ) -> (
        &'tx DatabaseTransaction,
        correction::Model,
        correction_submission::Model,
    ) {
        (self.tx, self.correction, self.submission)
    }
}

/// A locked correction whose latest submission has yet to be verified.
pub struct LockedCorrection<'tx> {
    tx: &'tx DatabaseTransaction,
    correction: correction::Model,
    expected_submission_id: i64,
}

impl<'tx> LockedCorrection<'tx> {
    pub const fn correction(&self) -> &correction::Model {
        &self.correction
    }

    /// Rejects a correction that was handled or revised since the caller last saw it.
    pub async fn verify_pending_submission(
        self,
    ) -> Result<PendingCorrection<'tx>, PendingCorrectionError> {
        if self.correction.status != CorrectionStatus::Pending {
            return Err(PendingCorrectionError::AlreadyHandled);
        }

        // A concurrent edit may have committed while we waited for the lock.
        let submission = latest_submission(self.tx, self.correction.id).await?;
        if submission.id != self.expected_submission_id {
            return Err(PendingCorrectionError::SubmissionChanged {
                correction_id: self.correction.id,
            });
        }

        Ok(PendingCorrection {
            tx: self.tx,
            correction: self.correction,
            submission,
        })
    }
}

#[infra_db::observe("correction.lock")]
pub async fn lock_correction(
    tx: &DatabaseTransaction,
    SubmissionRef {
        correction_id,
        submission_id,
    }: SubmissionRef,
) -> Result<Option<LockedCorrection<'_>>, DatabaseError> {
    LocalSpan::add_property(|| ("correction_id", correction_id.to_string()));

    let correction = correction::Entity::find_by_id(correction_id)
        .lock_exclusive()
        .one(tx)
        .await
        .inspect_err(|err| {
            log::error!(
                target: "features.correction.repo",
                operation = "correction.lock_by_id",
                error:% = err;
                "correction repository operation failed"
            );
        })
        .db_context("lock correction")?;

    Ok(correction.map(|correction| LockedCorrection {
        tx,
        correction,
        expected_submission_id: submission_id,
    }))
}
