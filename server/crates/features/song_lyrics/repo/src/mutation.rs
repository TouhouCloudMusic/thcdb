use entity::{language, song, song_lyrics};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_db::query::{lock_rows, references_exist};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, QueryFilter};
pub use song_lyrics_core::{NewSongLyrics, NewSongLyricsEdit};

use super::correction;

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
    let songs = lock_rows(tx, song::Column::Id, input.valid_song_id())
        .await
        .db_context("lock song for lyrics creation")?;
    let language_exists =
        references_exist(tx, language::Column::Id, input.valid_language_id())
            .await?;

    input.validate(!songs.is_empty(), language_exists)?;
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
