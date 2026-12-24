use axum::extract::FromRef;
use infra_db::SeaOrmRepository;
use release_repo::mutation::{self, NewRelease};

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    CorrectionSubmitResult, NewCorrection, SubmissionError,
    service as correction_service,
};

#[cfg(all(test, feature = "integration-test"))]
mod tests;

#[derive(Clone)]
pub struct Service {
    repo: SeaOrmRepository,
}

impl FromRef<ArcAppState> for Service {
    fn from_ref(input: &ArcAppState) -> Self {
        Self {
            repo: input.sea_orm_repo.clone(),
        }
    }
}

impl Service {
    pub async fn create(
        &self,
        NewCorrection {
            data,
            author,
            description,
        }: NewCorrection<NewRelease>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = self
            .repo
            .begin_tx()
            .await
            .map_err(crate::infra::database::error::DatabaseError::from)?;

        let entity_id = mutation::create(tx_repo.conn(), data).await?;
        let correction_id = correction_service::create::<NewRelease>(
            &tx_repo,
            entity_id,
            author,
            description,
        )
        .await?;

        tx_repo
            .commit()
            .await
            .map_err(crate::infra::database::error::DatabaseError::from)?;

        Ok(CorrectionSubmitResult {
            correction_id,
            entity_id,
        })
    }
}
