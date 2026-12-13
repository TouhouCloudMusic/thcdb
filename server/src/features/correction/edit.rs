use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use correction_core::SubmissionRef;
use correction_core::catalog::{EditData, Snapshot};
use entity::correction_submission;
use entity::enums::{CorrectionStatus, EntityType};
use infra_db::DatabaseTransaction;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::shared::{EntityTypePath, repo};
use super::{CorrectionDiffEntry, SubmissionError, submission};
use crate::adapter::inbound::rest::state::ArcAppState;
use crate::adapter::inbound::rest::{AppRouter, CurrentUser};
use crate::features::user::User;
use crate::infra::database::error::DatabaseResultExt;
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
        #[schema(value_type = Value)]
        candidate: Box<EditData>,
    },
    Outdated {
        submission: SubmissionRef,
        description: String,
        proposed_changes: Vec<CorrectionDiffEntry>,
        upstream_changes: Vec<CorrectionDiffEntry>,
    },
}

impl CorrectionEditMode {
    fn from_submission(
        latest: correction_submission::Model,
        entity_type: EntityType,
        entity_id: i32,
        current: &Value,
    ) -> Result<Self, InternalError> {
        let submission = SubmissionRef {
            correction_id: latest.correction_id,
            submission_id: latest.id,
        };

        if latest.baseline_snapshot != *current {
            return Ok(Self::Outdated {
                submission,
                description: latest.description,
                proposed_changes: repo::diff_snapshots(
                    &latest.baseline_snapshot,
                    &latest.proposed_snapshot,
                ),
                upstream_changes: repo::diff_snapshots(
                    &latest.baseline_snapshot,
                    current,
                ),
            });
        }

        let proposed = Snapshot::decode(entity_type, latest.proposed_snapshot)
            .map_err(InternalError::new)?;
        let candidate = proposed
            .into_edit_data(entity_id)
            .map_err(InternalError::new)?;

        Ok(Self::Edit {
            submission,
            description: latest.description,
            candidate: Box::new(candidate),
        })
    }
}

#[derive(Serialize, ToSchema)]
struct CorrectionEditData {
    #[schema(value_type = Value)]
    basis: EditData,
    #[schema(value_type = std::collections::HashMap<String, Value>, additional_properties)]
    baseline_snapshot: Value,
    #[serde(flatten)]
    mode: CorrectionEditMode,
}

async fn load_pending_submission(
    tx: &DatabaseTransaction,
    user: &User,
    correction_id: Option<i32>,
    entity_type: EntityType,
    entity_id: i32,
) -> Result<Option<correction_submission::Model>, SubmissionError> {
    let Some(correction_id) = correction_id else {
        return Ok(None);
    };

    let correction = correction_core::find_by_id(tx, correction_id)
        .await
        .db_context("load correction for editing")?
        .ok_or(SubmissionError::NotFound)?;

    submission::ensure_can_edit(tx, user, &correction, entity_type, entity_id)
        .await?;
    if correction.status != CorrectionStatus::Pending {
        return Err(SubmissionError::NotFound);
    }

    Ok(Some(submission::latest(tx, correction_id).await?))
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
    State(state): State<ArcAppState>,
    Path(EditPath {
        entity_type,
        entity_id,
    }): Path<EditPath>,
    Query(EditQuery { correction_id }): Query<EditQuery>,
) -> Result<impl IntoResponse, SubmissionError> {
    let entity_type = EntityType::from(entity_type);
    let (current, latest) = state
        .sea_orm_repo
        .conn
        .with_read_transaction(async |tx| -> Result<_, SubmissionError> {
            let latest = load_pending_submission(
                tx,
                &user,
                correction_id,
                entity_type,
                entity_id,
            )
            .await?;
            let current = Snapshot::load(tx, entity_type, entity_id)
                .await?
                .ok_or(SubmissionError::NotFound)?;

            Ok((current, latest))
        })
        .await?;

    let baseline_snapshot =
        serde_json::to_value(&current).map_err(InternalError::new)?;
    let basis = current
        .into_edit_data(entity_id)
        .map_err(InternalError::new)?;

    let mode = match latest {
        Some(latest) => CorrectionEditMode::from_submission(
            latest,
            entity_type,
            entity_id,
            &baseline_snapshot,
        )?,
        None => CorrectionEditMode::New,
    };

    let data = CorrectionEditData {
        basis,
        baseline_snapshot,
        mode,
    };
    let headers = [(CACHE_CONTROL, "no-store")];
    Ok((headers, Data::from(data)))
}

pub(super) fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_private(|router| router.routes(routes!(get_correction_edit_data)))
        .finish()
}
