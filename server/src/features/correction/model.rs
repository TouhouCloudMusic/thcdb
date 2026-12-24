#![expect(clippy::option_if_let_else, reason = "macro")]

use entity::enums::EntityType;
use entity::{correction, correction_submission};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::features::user::User;

pub trait CorrectionEntity {
    fn entity_type() -> EntityType;
}

pub struct NewCorrection<T>
where
    T: CorrectionEntity,
{
    pub data: T,
    pub author: User,
    pub description: String,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CorrectionDiffEntry {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Value>,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CorrectionDiff {
    entity_id: i32,
    entity_type: EntityType,
    base_correction_id: Option<i32>,
    base_submission_id: Option<i64>,
    target_correction_id: i32,
    target_submission_id: i64,
    changes: Vec<CorrectionDiffEntry>,
}

impl CorrectionDiff {
    pub(super) fn new(
        correction: &correction::Model,
        base: Option<&correction_submission::Model>,
        target: &correction_submission::Model,
    ) -> Self {
        let before = base.map_or(&target.baseline_snapshot, |submission| {
            &submission.proposed_snapshot
        });
        Self {
            entity_id: correction.entity_id,
            entity_type: correction.entity_type,
            base_correction_id: base.map(|submission| submission.correction_id),
            base_submission_id: base.map(|submission| submission.id),
            target_correction_id: target.correction_id,
            target_submission_id: target.id,
            changes: super::shared::repo::diff_snapshots(
                before,
                &target.proposed_snapshot,
            ),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[schema(
    as = NewCorrection
)]
pub struct NewCorrectionRequest<T> {
    #[schema(inline = false)]
    pub data: T,
    pub description: String,
}

impl<T> NewCorrectionRequest<T> {
    pub(crate) fn into_correction<U>(
        self,
        author: User,
    ) -> Result<NewCorrection<U>, super::SubmissionError>
    where
        U: CorrectionEntity + TryFrom<T>,
        super::SubmissionError: From<U::Error>,
    {
        Ok(NewCorrection {
            data: U::try_from(self.data)?,
            author,
            description: self.description,
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateCorrectionRequest<T> {
    pub data: T,
    pub description: String,
    #[schema(value_type = std::collections::HashMap<String, Value>)]
    pub baseline_snapshot: Value,
}

impl<T> CreateCorrectionRequest<T> {
    pub(crate) fn try_into_submission<U>(
        self,
        entity_id: i32,
    ) -> Result<super::Submission<U>, super::SubmissionError>
    where
        U: TryFrom<T>,
        super::SubmissionError: From<U::Error>,
    {
        Ok(super::Submission {
            entity_id,
            target: None,
            data: U::try_from(self.data)?,
            description: self.description,
            baseline_snapshot: self.baseline_snapshot,
        })
    }
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateCorrectionRequest<T> {
    pub data: T,
    pub description: String,
    #[schema(value_type = std::collections::HashMap<String, Value>)]
    pub baseline_snapshot: Value,
    pub submission_id: i64,
}

impl<T> UpdateCorrectionRequest<T> {
    pub(crate) fn try_into_submission<U>(
        self,
        entity_id: i32,
        correction_id: i32,
    ) -> Result<super::Submission<U>, super::SubmissionError>
    where
        U: TryFrom<T>,
        super::SubmissionError: From<U::Error>,
    {
        Ok(super::Submission {
            entity_id,
            target: Some(correction_core::SubmissionRef {
                correction_id,
                submission_id: self.submission_id,
            }),
            data: U::try_from(self.data)?,
            description: self.description,
            baseline_snapshot: self.baseline_snapshot,
        })
    }
}

#[derive(Serialize, ToSchema)]
pub struct CorrectionSubmitResult {
    pub kind: CorrectionSubmitKind,
    correction_id: i32,
    pub entity_id: i32,
}

#[derive(Serialize, ToSchema)]
pub enum CorrectionSubmitKind {
    Submitted,
    Conflict,
}

impl CorrectionSubmitResult {
    pub const fn submitted(correction_id: i32, entity_id: i32) -> Self {
        Self {
            kind: CorrectionSubmitKind::Submitted,
            correction_id,
            entity_id,
        }
    }

    pub const fn conflict(correction_id: i32, entity_id: i32) -> Self {
        Self {
            kind: CorrectionSubmitKind::Conflict,
            correction_id,
            entity_id,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub enum CorrectionDecision {
    Approve,
    Close,
}
