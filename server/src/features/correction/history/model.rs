use serde::{Deserialize, Serialize};
use user_core::UserSummary;
use utoipa::{IntoParams, ToSchema};

use crate::features::correction::shared::EntityTypePath;

#[derive(Deserialize, IntoParams, ToSchema)]
pub(super) struct EntityCorrectionsPath {
    #[param(inline)]
    pub(super) entity_type: EntityTypePath,
    pub(super) id: i32,
}

#[derive(Serialize, ToSchema)]
pub(super) struct CorrectionHistoryItem {
    pub(super) id: i32,
    pub(super) r#type: entity::enums::CorrectionType,
    pub(super) created_at: chrono::DateTime<chrono::FixedOffset>,
    pub(super) handled_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub(super) author: UserSummary,
    pub(super) description: String,
}
