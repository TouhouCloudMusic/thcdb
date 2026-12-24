use axum::extract::FromRef;
use infra_db::SeaOrmRepository;
use tag_repo::mutation::{self, NewTag};

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    CorrectionSubmitResult, NewCorrection, SubmissionError,
    service as correction_service,
};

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
        correction: NewCorrection<NewTag>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = self
            .repo
            .begin_tx()
            .await
            .map_err(crate::infra::database::error::DatabaseError::from)?;

        let entity_id =
            mutation::create(tx_repo.conn(), &correction.data).await?;
        let correction_id = correction_service::create::<NewTag>(
            &tx_repo,
            entity_id,
            correction.author,
            correction.description,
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
