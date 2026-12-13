use axum::extract::{Path, State};
use sea_orm::{AccessMode, IsolationLevel};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::AppRouter;
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::features::correction::{CorrectionDiff, ReadError, submission};
use crate::infra::database::error::DatabaseResultExt;
use crate::shared::http::api_response::Data;

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_public(|r| r.routes(routes!(get_correction_diff)))
        .finish()
}

#[utoipa::path(
    get,
    tag = "Correction",
    path = "/correction/{id}/diff",
    responses(
        (status = 200, body = Data<CorrectionDiff>),
    ),
)]
async fn get_correction_diff(
    Path(id): Path<i32>,
    State(repo): State<state::SeaOrmRepository>,
) -> Result<Data<CorrectionDiff>, ReadError> {
    let tx = repo
        .conn
        .begin_with_config(
            Some(IsolationLevel::RepeatableRead),
            Some(AccessMode::ReadOnly),
        )
        .await
        .db_context("begin correction diff transaction")?;
    let Some(current) = correction_core::find_by_id(&tx, id)
        .await
        .db_context("find correction for diff")?
    else {
        return Err(ReadError::NotFound("Correction not found"));
    };

    let submitted = submission::latest(&tx, id).await?;
    tx.commit()
        .await
        .db_context("end correction diff transaction")?;

    Ok(Data::from(CorrectionDiff::new(&current, None, &submitted)))
}
