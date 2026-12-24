use artist_repo::mutation::{self, NewArtist};
use axum::extract::FromRef;
use entity::enums::EntityType;
use infra_db::SeaOrmRepository;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    CorrectionEntity, CorrectionSubmitResult, NewCorrection, SubmissionError,
    service as correction_service,
};

#[cfg(all(test, feature = "integration-test"))]
mod tests;

impl CorrectionEntity for NewArtist {
    fn entity_type() -> EntityType {
        EntityType::Artist
    }
}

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
        }: NewCorrection<NewArtist>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = self.repo.begin_tx().await?;

        let entity_id = mutation::create(tx_repo.conn(), &data).await?;

        let correction_id = correction_service::create::<NewArtist>(
            &tx_repo,
            entity_id,
            author,
            description,
        )
        .await?;

        tx_repo.commit().await?;

        Ok(CorrectionSubmitResult {
            correction_id,
            entity_id,
        })
    }
}
