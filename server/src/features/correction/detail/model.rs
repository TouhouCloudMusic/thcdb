use artist_repo::correction::InvalidMembershipReference;
use correction_core::catalog::InvalidReference;
use serde::Serialize;
use utoipa::ToSchema;

use crate::features::comment::CommentPage;
use crate::features::correction::CorrectionDiffEntry;

#[derive(Serialize, ToSchema)]
pub enum CorrectionRole {
    Author,
    Moderator,
}

#[derive(Serialize, ToSchema)]
pub struct CorrectionParticipant {
    pub id: i32,
    pub name: String,
    pub role: CorrectionRole,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
pub enum ReviewIssue {
    InvalidReference {
        reference: InvalidReference,
    },
    InvalidMembershipReference {
        reference: InvalidMembershipReference,
    },
}

#[derive(Serialize, ToSchema)]
pub struct PendingReview {
    pub upstream_changes: Vec<CorrectionDiffEntry>,
    pub issues: Vec<ReviewIssue>,
}

#[derive(Serialize, ToSchema)]
pub struct CorrectionDetail {
    pub id: i32,
    pub status: entity::enums::CorrectionStatus,
    pub r#type: entity::enums::CorrectionType,
    pub entity_id: i32,
    pub entity_type: entity::enums::EntityType,
    pub entity_name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub handled_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub users: Vec<CorrectionParticipant>,
    pub latest_submission_id: i64,
    pub proposed_changes: Vec<CorrectionDiffEntry>,
    #[schema(required = true)]
    pub review: Option<PendingReview>,
    pub comments: CommentPage,
    /// Whether the querist subscribes to this correction. `None` if querist is not signed in.
    pub is_subscribed: Option<bool>,
}
