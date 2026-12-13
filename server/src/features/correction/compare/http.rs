use axum::extract::{Path, State};
use sea_orm::{AccessMode, IsolationLevel};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::AppRouter;
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::features::correction::{CorrectionDiff, ReadError, submission};
use crate::infra::database::error::DatabaseResultExt;
use crate::shared::http::api_response::Data;

#[derive(Deserialize, IntoParams)]
struct CompareCorrectionPath {
    id1: i32,
    id2: i32,
}

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_public(|r| r.routes(routes!(compare_corrections)))
        .finish()
}

#[utoipa::path(
    get,
    tag = "Correction",
    path = "/correction/{id1}/compare/{id2}",
    params(CompareCorrectionPath),
    responses(
        (status = 200, body = Data<CorrectionDiff>),
    ),
)]
async fn compare_corrections(
    Path(CompareCorrectionPath { id1, id2 }): Path<CompareCorrectionPath>,
    State(repo): State<state::SeaOrmRepository>,
) -> Result<Data<CorrectionDiff>, ReadError> {
    let tx = repo
        .conn
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await
        .db_context("begin correction comparison transaction")?;
    let Some(left) = correction_core::find_by_id(&tx, id1)
        .await
        .db_context("find left correction for comparison")?
    else {
        return Err(ReadError::NotFound("Correction not found"));
    };

    let Some(right) = correction_core::find_by_id(&tx, id2)
        .await
        .db_context("find right correction for comparison")?
    else {
        return Err(ReadError::NotFound("Correction not found"));
    };

    if left.entity_id != right.entity_id
        || left.entity_type != right.entity_type
    {
        return Err(ReadError::InvalidRequest(
            "Corrections must target the same entity",
        ));
    }

    let left_submission = submission::latest(&tx, left.id).await?;
    let right_submission = submission::latest(&tx, right.id).await?;
    tx.commit()
        .await
        .db_context("end correction comparison transaction")?;

    Ok(Data::from(CorrectionDiff::new(
        &right,
        Some(&left_submission),
        &right_submission,
    )))
}
