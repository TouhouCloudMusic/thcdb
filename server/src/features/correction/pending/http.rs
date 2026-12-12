use axum::extract::{Path, State};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::AppRouter;
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::features::correction::repo;
use crate::features::correction::shared::EntityTypePath;
use crate::infra::database::error::DatabaseError;
use crate::shared::http::api_response::Data;

pub fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_public(|r| r.routes(routes!(pending_correction)))
        .finish()
}

#[derive(Deserialize, IntoParams, ToSchema)]
struct PendingCorrectionPath {
    // https://github.com/scalar/scalar/issues/4309
    // External Bug: Not shown in docs if not inline
    // TODO: remove inline after bug fix
    #[param(inline)]
    entity_type: EntityTypePath,
    id: i32,
}

#[utoipa::path(
    get,
    tag = "Correction",
    path = "/{entity_type}/{id}/pending-correction",
    params(PendingCorrectionPath),
    responses(
        (status = 200, body = Data<Option<i32>>),
    ),
)]
async fn pending_correction(
    Path(PendingCorrectionPath { entity_type, id }): Path<
        PendingCorrectionPath,
    >,
    State(repo): State<state::SeaOrmRepository>,
) -> Result<Data<Option<i32>>, DatabaseError> {
    let correction_id =
        repo::find_pending_id(&repo, id, entity_type.into()).await?;
    Ok(Data::from(correction_id))
}
