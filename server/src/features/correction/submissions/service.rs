use infra_db::SeaOrmRepository;

use super::model::CorrectionSubmissionSummary;
use super::repo;
use crate::features::correction::ReadError;
use crate::infra::database::error::{BrokenEntityReference, DatabaseResultExt};

#[derive(Clone)]
pub(super) struct Service {
    repo: SeaOrmRepository,
}

impl Service {
    pub(super) const fn new(repo: SeaOrmRepository) -> Self {
        Self { repo }
    }

    pub(super) async fn list_submissions(
        &self,
        correction_id: i32,
    ) -> Result<Option<Vec<CorrectionSubmissionSummary>>, ReadError> {
        if !correction_core::correction_exists(&self.repo.conn, correction_id)
            .await
            .db_context("find correction for submissions")?
        {
            return Ok(None);
        }

        let submissions =
            repo::list_submissions(&self.repo.conn, correction_id)
                .await
                .db_context("find correction submissions")?;

        if submissions.is_empty() {
            return Err(BrokenEntityReference {
                entity: "correction submission",
                id: correction_id,
            })
            .db_context("resolve correction submissions")?;
        }

        Ok(Some(submissions))
    }
}
