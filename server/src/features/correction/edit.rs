use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use correction_core::SubmissionRef;
use correction_core::catalog::merge::{CorrectionMerge, RebasedEdit};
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
pub(super) struct EditPath {
    #[param(inline)]
    pub(super) entity_type: EntityTypePath,
    pub(super) entity_id: i32,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct EditQuery {
    correction_id: Option<i32>,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
enum CorrectionEditMode {
    New {
        #[serde(skip_serializing_if = "Option::is_none")]
        #[schema(value_type = std::collections::HashMap<String, Value>)]
        initial: Option<EditData>,
    },
    Edit {
        #[schema(value_type = Value)]
        initial: EditData,
        submission: SubmissionRef,
        description: String,
    },
    Outdated {
        submission: SubmissionRef,
        description: String,
        proposed_changes: Vec<CorrectionDiffEntry>,
        upstream_changes: Vec<CorrectionDiffEntry>,
        changes: Vec<CorrectionDiffEntry>,
        merge: CorrectionMerge,
    },
}

#[derive(Serialize, ToSchema)]
pub(crate) struct CorrectionEditData {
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

        let Some(latest) = latest else {
            return Self::from_snapshot(
                tx,
                entity_id,
                baseline_snapshot,
                current,
                |initial| CorrectionEditMode::New {
                    initial: match initial {
                        EditData::Artist(_)
                        | EditData::Song(_)
                        | EditData::SongLyrics(_) => Some(initial),
                        EditData::Label(_)
                        | EditData::Release(_)
                        | EditData::Tag(_)
                        | EditData::Event(_)
                        | EditData::CreditRole(_) => None,
                    },
                },
            )
            .await;
        };

        let submission = SubmissionRef {
            correction_id: latest.correction_id,
            submission_id: latest.id,
        };
        let proposed = Snapshot::decode(entity_type, latest.proposed_snapshot)
            .map_err(InternalError::new)?;
        if latest.baseline_snapshot != baseline_snapshot {
            let base = Snapshot::decode(entity_type, latest.baseline_snapshot)
                .map_err(InternalError::new)?;
            return Self::rebase(
                tx,
                entity_id,
                submission,
                latest.description,
                base,
                proposed,
                current,
            )
            .await;
        }
        Self::from_snapshot(
            tx,
            entity_id,
            baseline_snapshot,
            proposed,
            |initial| CorrectionEditMode::Edit {
                initial,
                submission,
                description: latest.description,
            },
        )
        .await
    }

    async fn from_snapshot(
        tx: &DatabaseTransaction,
        entity_id: i32,
        baseline_snapshot: Value,
        snapshot: Snapshot,
        mode: impl FnOnce(EditData) -> CorrectionEditMode,
    ) -> Result<Self, SubmissionError> {
        let ids = snapshot
            .reference_ids(entity_id)
            .map_err(InternalError::new)?;
        let initial = snapshot
            .into_edit_data(entity_id)
            .map_err(InternalError::new)?;
        let references = CorrectionEditReferences::load(tx, ids).await?;
        Ok(Self {
            references,
            baseline_snapshot,
            mode: mode(initial),
        })
    }

    pub(super) async fn rebase(
        tx: &DatabaseTransaction,
        entity_id: i32,
        submission: SubmissionRef,
        description: String,
        base: Snapshot,
        proposed: Snapshot,
        current: Snapshot,
    ) -> Result<Self, SubmissionError> {
        let baseline_snapshot =
            serde_json::to_value(&current).map_err(InternalError::new)?;
        let original =
            serde_json::to_value(&base).map_err(InternalError::new)?;
        let proposed_changes = repo::diff_snapshots(
            &original,
            &serde_json::to_value(&proposed).map_err(InternalError::new)?,
        );
        let upstream_changes =
            repo::diff_snapshots(&original, &baseline_snapshot);
        let RebasedEdit {
            applied,
            references,
            merge,
        } = base
            .merge(entity_id, proposed, current)
            .map_err(InternalError::new)?;
        let changes = repo::diff_snapshots(&baseline_snapshot, &applied);
        let references = CorrectionEditReferences::load(tx, references).await?;
        Ok(Self {
            references,
            baseline_snapshot,
            mode: CorrectionEditMode::Outdated {
                submission,
                description,
                proposed_changes,
                upstream_changes,
                changes,
                merge,
            },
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
