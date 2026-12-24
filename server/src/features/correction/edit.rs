use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use correction_core::SubmissionRef;
use correction_core::catalog::{CorrectionEditReferences, EditData, Snapshot};
use entity::correction_submission;
use entity::enums::EntityType;
use infra_db::DatabaseTransaction;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::repo::find_pending;
use super::shared::{EntityTypePath, repo};
use super::{CorrectionDiffEntry, SubmissionError, submission};
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::adapter::inbound::rest::{AppRouter, CurrentUser};
use crate::shared::error::InternalError;
use crate::shared::http::api_response::Data;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
struct EditPath {
    #[param(inline)]
    entity_type: EntityTypePath,
    entity_id: i32,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct EditQuery {
    correction_id: Option<i32>,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
enum CorrectionEditMode {
    New,
    Edit {
        submission: SubmissionRef,
        description: String,
    },
    Outdated {
        submission: SubmissionRef,
        description: String,
        proposed_changes: Vec<CorrectionDiffEntry>,
        upstream_changes: Vec<CorrectionDiffEntry>,
    },
}

impl CorrectionEditMode {
    fn initial_snapshot(
        published: Snapshot,
        baseline: &Value,
        entity_type: EntityType,
        latest: Option<correction_submission::Model>,
    ) -> Result<(Snapshot, Self), InternalError> {
        let Some(latest) = latest else {
            return Ok((published, Self::New));
        };

        let submission = SubmissionRef {
            correction_id: latest.correction_id,
            submission_id: latest.id,
        };

        if latest.baseline_snapshot != *baseline {
            let mode = Self::Outdated {
                submission,
                description: latest.description,
                proposed_changes: repo::diff_snapshots(
                    &latest.baseline_snapshot,
                    &latest.proposed_snapshot,
                ),
                upstream_changes: repo::diff_snapshots(
                    &latest.baseline_snapshot,
                    baseline,
                ),
            };
            return Ok((published, mode));
        }

        let proposed = Snapshot::decode(entity_type, latest.proposed_snapshot)
            .map_err(InternalError::new)?;
        let mode = Self::Edit {
            submission,
            description: latest.description,
        };
        Ok((proposed, mode))
    }
}

#[derive(Serialize, ToSchema)]
struct CorrectionEditData {
    #[schema(value_type = Value)]
    initial: EditData,
    references: CorrectionEditReferences,
    #[schema(value_type = std::collections::HashMap<String, Value>)]
    baseline_snapshot: Value,
    #[serde(flatten)]
    mode: CorrectionEditMode,
}

impl CorrectionEditData {
    async fn load(
        tx: &DatabaseTransaction,
        current: Snapshot,
        entity_type: EntityType,
        entity_id: i32,
        latest: Option<correction_submission::Model>,
    ) -> Result<Self, SubmissionError> {
        let baseline_snapshot =
            serde_json::to_value(&current).map_err(InternalError::new)?;

        let (initial, mode) = CorrectionEditMode::initial_snapshot(
            current,
            &baseline_snapshot,
            entity_type,
            latest,
        )?;
        let initial = initial
            .into_edit_data(entity_id)
            .map_err(InternalError::new)?;
        let references = CorrectionEditReferences::load(tx, &initial).await?;
        Ok(Self {
            initial,
            references,
            baseline_snapshot,
            mode,
        })
    }
}

#[utoipa::path(
    get,
    tag = "Correction",
    path = "/correction/edit/{entity_type}/{entity_id}",
    params(EditPath, EditQuery),
    responses(
        (status = 200, body = Data<CorrectionEditData>),
    ),
)]
async fn get_correction_edit_data(
    CurrentUser(user): CurrentUser,
    State(repo): State<state::SeaOrmRepository>,
    Path(EditPath {
        entity_type,
        entity_id,
    }): Path<EditPath>,
    Query(EditQuery { correction_id }): Query<EditQuery>,
) -> Result<impl IntoResponse, SubmissionError> {
    let entity_type = EntityType::from(entity_type);
    let data = repo
        .conn
        .with_read_transaction(async |tx| -> Result<_, SubmissionError> {
            let current = Snapshot::load(tx, entity_type, entity_id)
                .await?
                .ok_or(SubmissionError::NotFound)?;
            let latest = if let Some(id) = correction_id {
                let correction = find_pending(tx, entity_type, entity_id, id)
                    .await?
                    .ok_or(SubmissionError::NotFound)?;
                submission::ensure_can_edit(
                    tx,
                    &user,
                    &correction,
                    entity_type,
                    entity_id,
                )
                .await?;
                Some(submission::latest(tx, id).await?)
            } else {
                None
            };

            CorrectionEditData::load(
                tx,
                current,
                entity_type,
                entity_id,
                latest,
            )
            .await
        })
        .await?;

    let headers = [(CACHE_CONTROL, "no-store")];
    Ok((headers, Data::from(data)))
}

pub(super) fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_private(|router| router.routes(routes!(get_correction_edit_data)))
        .finish()
}
