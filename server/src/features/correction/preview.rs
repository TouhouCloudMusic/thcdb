use axum::extract::{Path, State};
use correction_core::SubmissionRef;
use domain::validation::ValidationError;
use entity::enums::EntityType;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::edit::EditPath;
use super::shared::repo::diff_snapshots;
use super::submission::Input;
use super::{
    CorrectionDiffEntry, Submission, SubmissionConflict, SubmissionError,
    SubmissionJson, SubmissionValidationError,
};
use crate::adapter::inbound::rest::state::{self, ArcAppState};
use crate::adapter::inbound::rest::{AppRouter, CurrentUser};
use crate::features::{artist, credit_role, event, label, release, song, tag};
use crate::shared::http::api_response::Data;

#[derive(Deserialize, ToSchema)]
struct PreviewCorrectionRequest {
    correction_id: i32,
    submission_id: i64,
    description: String,
    #[schema(value_type = std::collections::HashMap<String, Value>)]
    data: Value,
    #[schema(value_type = std::collections::HashMap<String, Value>)]
    baseline_snapshot: Value,
}

fn decode<T: DeserializeOwned>(data: Value) -> Result<T, ValidationError> {
    serde_json::from_value(data)
        .map_err(|error| ValidationError::new(error.to_string()))
}

impl PreviewCorrectionRequest {
    fn into_submission(
        self,
        entity_type: EntityType,
        entity_id: i32,
    ) -> Result<Submission<Input>, SubmissionError> {
        let data = match entity_type {
            EntityType::Artist => Input::Artist(
                decode::<artist::ArtistInput>(self.data)?.try_into()?,
            ),
            EntityType::Label => Input::Label(
                decode::<label::LabelInput>(self.data)?.try_into()?,
            ),
            EntityType::Release => Input::Release(
                decode::<release::ReleaseInput>(self.data)?.try_into()?,
            ),
            EntityType::Song => {
                Input::Song(decode::<song::SongInput>(self.data)?.try_into()?)
            }
            EntityType::Tag => {
                Input::Tag(decode::<tag::TagInput>(self.data)?.try_into()?)
            }
            EntityType::Event => Input::Event(
                decode::<event::EventInput>(self.data)?.try_into()?,
            ),
            EntityType::SongLyrics => Input::SongLyrics(decode(self.data)?),
            EntityType::CreditRole => Input::CreditRole(
                decode::<credit_role::CreditRoleInput>(self.data)?
                    .try_into()?,
            ),
        };
        Ok(Submission {
            entity_id,
            target: Some(SubmissionRef {
                correction_id: self.correction_id,
                submission_id: self.submission_id,
            }),
            data,
            description: self.description,
            baseline_snapshot: self.baseline_snapshot,
        })
    }
}

#[utoipa::path(
    post,
    tag = "Correction",
    path = "/correction/edit/{entity_type}/{entity_id}/preview",
    params(EditPath),
    request_body = PreviewCorrectionRequest,
    responses(
        (status = 200, body = Data<Vec<CorrectionDiffEntry>>),
        (status = 400, body = SubmissionValidationError),
        (status = 409, body = SubmissionConflict),
    ),
)]
async fn preview_correction(
    CurrentUser(user): CurrentUser,
    State(repo): State<state::SeaOrmRepository>,
    Path(EditPath {
        entity_type,
        entity_id,
    }): Path<EditPath>,
    SubmissionJson(request): SubmissionJson<PreviewCorrectionRequest>,
) -> Result<Data<Vec<CorrectionDiffEntry>>, SubmissionError> {
    let entity_type = EntityType::from(entity_type);
    let submission = request.into_submission(entity_type, entity_id)?;
    let tx = repo.begin_tx().await?;
    let draft = submission
        .prepare(tx.conn(), &user, entity_type)
        .await?
        .draft;
    tx.rollback().await?;
    Ok(Data::from(diff_snapshots(
        &draft.baseline_snapshot,
        &draft.proposed_snapshot,
    )))
}

pub(super) fn router() -> OpenApiRouter<ArcAppState> {
    AppRouter::new()
        .with_private(|router| router.routes(routes!(preview_correction)))
        .finish()
}
