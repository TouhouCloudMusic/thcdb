use axum::extract::FromRef;
use entity::enums::EntityType;
use event_repo::mutation::{self, NewEvent};
use infra_db::SeaOrmRepository;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    CorrectionEntity, CorrectionSubmitResult, NewCorrection, SubmissionError,
    service as correction_service,
};

impl CorrectionEntity for NewEvent {
    fn entity_type() -> EntityType {
        EntityType::Event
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
        correction: NewCorrection<NewEvent>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo = self
            .repo
            .begin_tx()
            .await
            .map_err(crate::infra::database::error::DatabaseError::from)?;

        let entity_id =
            mutation::create(tx_repo.conn(), &correction.data).await?;
        let correction_id = correction_service::create::<NewEvent>(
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
