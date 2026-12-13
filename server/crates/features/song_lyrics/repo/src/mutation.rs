use domain::validation::ValidationError;
use entity::{language, song, song_lyrics};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_db::query::{lock_rows, references_exist};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::correction;

fn content_errors(content: &str) -> Vec<String> {
    if content.trim().is_empty() {
        vec!["Content is empty".to_owned()]
    } else {
        Vec::new()
    }
}

#[derive(Clone, Debug, Deserialize, ToSchema)]
pub struct NewSongLyrics {
    pub song_id: i32,
    pub language_id: i32,
    pub content: String,
    pub is_main: bool,
}

impl NewSongLyrics {
    fn validation_reasons(&self) -> Vec<String> {
        let mut reasons = content_errors(&self.content);
        if self.song_id <= 0 {
            reasons.push(format!("Invalid Song Id: {}", self.song_id));
        }
        if self.language_id <= 0 {
            reasons.push(format!("Invalid Language Id: {}", self.language_id));
        }
        reasons
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewSongLyricsEdit {
    pub content: String,
    pub is_main: bool,
}

impl NewSongLyricsEdit {
    pub(crate) fn validate(&self) -> Result<(), ValidationError> {
        ValidationError::from_reasons(content_errors(&self.content))
    }
}

pub(super) async fn unset_song_main_lyrics(
    song_id: i32,
    tx: &DatabaseTransaction,
) -> Result<(), DbErr> {
    let query = song_lyrics::Entity::update_many()
        .col_expr(song_lyrics::Column::IsMain, false.into())
        .filter(song_lyrics::Column::SongId.eq(song_id))
        .filter(song_lyrics::Column::IsMain.eq(true));

    query.exec(tx).await?;

    Ok(())
}

async fn validate(
    tx: &DatabaseTransaction,
    input: &NewSongLyrics,
) -> Result<(), MutationError> {
    let mut reasons = input.validation_reasons();
    if input.song_id > 0 {
        let songs = lock_rows(tx, song::Column::Id, [input.song_id])
            .await
            .db_context("lock song for lyrics creation")?;
        if songs.is_empty() {
            reasons.push("Lyrics refer to an unknown song".to_owned());
        }
    }

    if input.language_id > 0
        && !references_exist(tx, language::Column::Id, [input.language_id])
            .await?
    {
        reasons.push("Lyrics refer to an unknown language".to_owned());
    }

    ValidationError::from_reasons(reasons)?;
    Ok(())
}

pub async fn create(
    tx: &DatabaseTransaction,
    input: NewSongLyrics,
) -> Result<(i32, Option<i32>), MutationError> {
    infra_db::trace("song_lyrics.create", async {
        validate(tx, &input).await?;
        Ok(insert(tx, input).await?)
    })
    .await
}

#[infra_db::observe("song_lyrics.insert")]
async fn insert(
    tx: &DatabaseTransaction,
    NewSongLyrics {
        song_id,
        language_id,
        content,
        is_main,
    }: NewSongLyrics,
) -> Result<(i32, Option<i32>), DatabaseError> {
    let main_before = correction::main_lyrics_id(tx, song_id)
        .await
        .db_context("load main lyrics before creating lyrics")?;

    if is_main {
        unset_song_main_lyrics(song_id, tx).await?;
    }

    let model = song_lyrics::ActiveModel {
        id: NotSet,
        song_id: Set(song_id),
        language_id: Set(language_id),
        content: Set(content),
        is_main: Set(is_main),
    };

    let id = model.insert(tx).await?.id;
    Ok((id, main_before))
}
