use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use user_core::UserSummary;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub(super) struct CorrectionSubmissionSummary {
    pub(super) submission_id: i64,
    pub(super) submitted_at: DateTime<FixedOffset>,
    pub(super) author: UserSummary,
    pub(super) description: String,
}
