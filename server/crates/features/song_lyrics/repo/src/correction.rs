#[cfg(test)]
mod tests;

use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use domain::validation::ValidationError;
use entity::{song, song_lyrics};
use infra_db::DatabaseTransaction;
use infra_db::error::{BrokenEntityReference, DatabaseError, MutationError};
use infra_error::BoxedError;
use sea_orm::sea_query::{Alias, Expr, LockType, Query, SimpleExpr};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, FromQueryResult,
    QueryFilter, QuerySelect, QueryTrait,
};
use serde::{Deserialize, Serialize};

use super::mutation::{NewSongLyricsEdit, unset_song_main_lyrics};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, FromQueryResult)]
pub struct Snapshot {
    pub song_id: i32,
    pub language_id: i32,
    pub content: String,
    pub main_lyrics_id: Option<i32>,
}

impl Snapshot {
    #[infra_db::observe("song_lyrics.correction.snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        lyrics_id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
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
            .into_model::<Self>()
            .one(db)
            .await?)
    }

    pub fn into_edit_data(self, lyrics_id: i32) -> NewSongLyricsEdit {
        NewSongLyricsEdit {
            content: self.content,
            is_main: self.main_lyrics_id == Some(lyrics_id),
        }
    }
}

#[derive(FromQueryResult)]
struct LyricsTarget {
    song_id: i32,
    language_id: i32,
}

impl LyricsTarget {
    #[infra_db::observe("song_lyrics.correction.load_target")]
    async fn load(
        db: &impl ConnectionTrait,
        lyrics_id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        Ok(song_lyrics::Entity::find_by_id(lyrics_id)
            .select_only()
            .column(song_lyrics::Column::SongId)
            .column(song_lyrics::Column::LanguageId)
            .into_model::<Self>()
            .one(db)
            .await?)
    }

    const fn matches(&self, baseline: &Snapshot) -> bool {
        self.song_id == baseline.song_id
            && self.language_id == baseline.language_id
    }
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

fn apply_edit(
    baseline: &Snapshot,
    lyrics_id: i32,
    input: NewSongLyricsEdit,
) -> Result<Snapshot, ValidationError> {
    input.validate()?;
    let NewSongLyricsEdit { content, is_main } = input;
    let main_lyrics_id = if is_main {
        Some(lyrics_id)
    } else {
        baseline.main_lyrics_id.filter(|id| *id != lyrics_id)
    };

    Ok(Snapshot {
        song_id: baseline.song_id,
        language_id: baseline.language_id,
        content,
        main_lyrics_id,
    })
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    lyrics_id: i32,
    baseline: &Snapshot,
    input: NewSongLyricsEdit,
) -> Result<Option<Snapshot>, MutationError> {
    let Some(target) = LyricsTarget::load(db, lyrics_id).await? else {
        return Ok(None);
    };
    if !target.matches(baseline) {
        return Err(ValidationError::new("Invalid correction baseline").into());
    }

    Ok(Some(apply_edit(baseline, lyrics_id, input)?))
}

#[infra_db::observe("song_lyrics.correction.lock")]
async fn lock_song_for_lyrics(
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
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let song_id = baseline.song_id;
    let was_main = baseline.main_lyrics_id == Some(lyrics_id);
    let is_main = proposed.main_lyrics_id == Some(lyrics_id);
    let content_changed = baseline.content != proposed.content;

    if !content_changed && was_main == is_main {
        return Ok(());
    }

    if !was_main && is_main {
        unset_song_main_lyrics(song_id, tx).await?;
    }

    let mut update = song_lyrics::Entity::update_many()
        .filter(song_lyrics::Column::Id.eq(lyrics_id))
        .filter(song_lyrics::Column::SongId.eq(song_id));
    if content_changed {
        update = update.col_expr(
            song_lyrics::Column::Content,
            proposed.content.as_str().into(),
        );
    }
    if was_main != is_main {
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

        let Some(current) = Snapshot::load(tx, lyrics_id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        write_changes(tx, lyrics_id, baseline, proposed).await?;
        Ok(ApplyOutcome::Applied)
    })
    .await
}
