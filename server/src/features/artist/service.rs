use artist_core::{ArtistForm, NewArtist};
use artist_repo::mutation;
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

impl CorrectionEntity for ArtistForm {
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
        }: NewCorrection<ArtistForm>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = self.repo.begin_tx().await?;

        let artist = NewArtist::try_from(data)?;
        let entity_id = mutation::create(tx_repo.conn(), &artist).await?;

        let correction_id = correction_service::create::<ArtistForm>(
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
