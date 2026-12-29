use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use entity::{song, song_lyrics};
use infra_db::DatabaseTransaction;
use infra_db::error::{BrokenEntityReference, DatabaseError, MutationError};
use infra_error::BoxedError;
use sea_orm::sea_query::{Alias, Expr, LockType, Query, SimpleExpr};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect,
    QueryTrait,
};
use song_lyrics_core::Changes;
pub use song_lyrics_core::Snapshot;

use super::mutation::{NewSongLyricsEdit, unset_song_main_lyrics};

#[infra_db::observe("song_lyrics.correction.snapshot")]
pub async fn load(
    db: &impl ConnectionTrait,
    lyrics_id: i32,
) -> Result<Option<Snapshot>, DatabaseError> {
    let main_lyrics = Alias::new("main_lyrics");
    let main_lyrics_id = Query::select()
        .column((main_lyrics.clone(), song_lyrics::Column::Id))
        .from_as(song_lyrics::Entity, main_lyrics.clone())
        .and_where(
            Expr::col((main_lyrics.clone(), song_lyrics::Column::SongId))
                .equals((song_lyrics::Entity, song_lyrics::Column::SongId)),
        )
        .and_where(
            Expr::col((main_lyrics, song_lyrics::Column::IsMain)).eq(true),
        )
        .to_owned();

    Ok(song_lyrics::Entity::find_by_id(lyrics_id)
        .select_only()
        .column(song_lyrics::Column::SongId)
        .column(song_lyrics::Column::LanguageId)
        .column(song_lyrics::Column::Content)
        .expr_as(
            SimpleExpr::SubQuery(
                None,
                Box::new(main_lyrics_id.into_sub_query_statement()),
            ),
            "main_lyrics_id",
        )
        .into_tuple::<(i32, i32, String, Option<i32>)>()
        .one(db)
        .await?
        .map(|(song_id, language_id, content, main_lyrics_id)| {
            Snapshot::builder()
                .song_id(song_id)
                .language_id(language_id)
                .content(content)
                .main_lyrics_id(main_lyrics_id)
                .build()
        }))
}

#[infra_db::observe("song_lyrics.correction.load_target")]
async fn load_target(
    db: &impl ConnectionTrait,
    lyrics_id: i32,
) -> Result<Option<(i32, i32)>, DatabaseError> {
    Ok(song_lyrics::Entity::find_by_id(lyrics_id)
        .select_only()
        .column(song_lyrics::Column::SongId)
        .column(song_lyrics::Column::LanguageId)
        .into_tuple::<(i32, i32)>()
        .one(db)
        .await?)
}

pub(super) async fn main_lyrics_id(
    db: &impl ConnectionTrait,
    song_id: i32,
) -> Result<Option<i32>, DbErr> {
    song_lyrics::Entity::find()
        .select_only()
        .column(song_lyrics::Column::Id)
        .filter(song_lyrics::Column::SongId.eq(song_id))
        .filter(song_lyrics::Column::IsMain.eq(true))
        .into_tuple::<i32>()
        .one(db)
        .await
}

pub async fn validate_target(
    db: &impl ConnectionTrait,
    lyrics_id: i32,
    baseline: &Snapshot,
) -> Result<bool, MutationError> {
    let Some((song_id, language_id)) = load_target(db, lyrics_id).await? else {
        return Ok(false);
    };

    baseline.validate_target(song_id, language_id)?;
    Ok(true)
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    lyrics_id: i32,
    baseline: &Snapshot,
    input: NewSongLyricsEdit,
) -> Result<Option<Snapshot>, MutationError> {
    if !validate_target(db, lyrics_id, baseline).await? {
        return Ok(None);
    }
    Ok(Some(baseline.from_draft(lyrics_id, input)?))
}

#[infra_db::observe("song_lyrics.correction.lock")]
pub async fn lock_song_for_lyrics(
    tx: &DatabaseTransaction,
    lyrics_id: i32,
) -> Result<Option<i32>, DatabaseError> {
    let song_id = song_lyrics::Entity::find_by_id(lyrics_id)
        .select_only()
        .column(song_lyrics::Column::SongId)
        .into_query();
    Ok(song::Entity::find()
        .select_only()
        .column(song::Column::Id)
        .filter(song::Column::Id.in_subquery(song_id))
        .lock(LockType::NoKeyUpdate)
        .into_tuple::<i32>()
        .one(tx)
        .await?)
}

#[infra_db::observe("song_lyrics.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    lyrics_id: i32,
    song_id: i32,
    changes: Changes,
) -> Result<(), DatabaseError> {
    if changes.is_main == Some(true) {
        unset_song_main_lyrics(song_id, tx).await?;
    }

    let mut update = song_lyrics::Entity::update_many()
        .filter(song_lyrics::Column::Id.eq(lyrics_id))
        .filter(song_lyrics::Column::SongId.eq(song_id));
    if let Some(content) = changes.content {
        update = update.col_expr(song_lyrics::Column::Content, content.into());
    }
    if let Some(is_main) = changes.is_main {
        update = update.col_expr(song_lyrics::Column::IsMain, is_main.into());
    }
    if update.exec(tx).await?.rows_affected == 0 {
        return Err(BrokenEntityReference {
            entity: "song lyrics",
            id: lyrics_id,
        }
        .into());
    }
    Ok(())
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: lyrics_id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, BoxedError> {
    infra_db::trace("song_lyrics.correction.apply", async {
        let (baseline, proposed) = decode_snapshots::<Snapshot>(
            &baseline_snapshot,
            proposed_snapshot,
        )?;

        if lock_song_for_lyrics(tx, lyrics_id).await?.is_none() {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = load(tx, lyrics_id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        let song_id = baseline.song_id();
        if let Some(changes) = baseline.changes(lyrics_id, proposed) {
            write_changes(tx, lyrics_id, song_id, changes).await?;
        }
        Ok(ApplyOutcome::Applied)
    })
    .await
}
