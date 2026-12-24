use axum::extract::FromRef;
use entity::enums::EntityType;
use infra_db::SeaOrmRepository;
use serde_json::Value;
use song_lyrics_repo::mutation::NewSongLyrics;

use crate::adapter::inbound::rest::state::ArcAppState;
use crate::features::correction::{
    CorrectionSubmitResult, NewCorrection, SubmissionError,
    record_auto_approved_creation,
};
use crate::infra::database::error::DatabaseError;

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
            data: lyrics,
            author,
            description,
        }: NewCorrection<NewSongLyrics>,
    ) -> Result<CorrectionSubmitResult, SubmissionError> {
        let tx_repo =
            self.repo.begin_tx().await.map_err(DatabaseError::from)?;

        let (entity_id, main_before) =
            song_lyrics_repo::mutation::create(tx_repo.conn(), lyrics).await?;
        let basis = serde_json::Map::from_iter([(
            String::from("main_lyrics_id"),
            main_before.map_or(Value::Null, Value::from),
        )]);
        let correction_id = record_auto_approved_creation(
            &tx_repo,
            EntityType::SongLyrics,
            entity_id,
            author.id,
            description,
            basis,
        )
        .await?;

        tx_repo.commit().await.map_err(DatabaseError::from)?;

        Ok(CorrectionSubmitResult {
            correction_id,
            entity_id,
        })
    }
}
