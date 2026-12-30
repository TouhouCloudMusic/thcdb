use std::collections::HashMap;

use artist_repo::model::{CreditedArtist, SimpleArtist};
use catalog_model::read::LocalizedTitle;
use domain::language::Language;
use entity::enums::EntityType;
use entity::{song, song_lyrics};
use infra_db::{DatabaseTransaction, SeaOrmRepository};
use infra_error::{BoxedError, ResultExt};
use rating_core::{RatingTarget, RatingTargetKind};
use sea_orm::{EntityTrait, Select};
use song_lyrics_repo::SongLyrics;
use song_repo::correction::{EditData, Snapshot};
use song_repo::read::{
    load_artist_credit_references, load_detail_rows, load_languages,
    load_snapshot_relations, load_song_relations, select_by_keyword,
};

use super::references::LanguageReferences;
use crate::features::correction;
use crate::features::song::model::{Song, SongDetail};
use crate::infra::database::error::{
    BrokenEntityReference, DatabaseError, DatabaseFailure, DatabaseResultExt,
};

#[cfg(all(test, feature = "integration-test"))]
mod integration_tests;

fn build_song_lyrics(
    lyrics: Vec<song_lyrics::Model>,
    languages: &HashMap<i32, Language>,
) -> Vec<SongLyrics> {
    lyrics
        .into_iter()
        .map(|lyric| SongLyrics {
            id: lyric.id,
            song_id: lyric.song_id,
            content: lyric.content,
            is_main: lyric.is_main,
            language: languages[&lyric.language_id].clone(),
        })
        .collect()
}

#[infra_db::observe("song.load_with_relations")]
async fn find_many_impl(
    select: Select<song::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<Song>, DatabaseError> {
    let songs = load_detail_rows(select, db).await?;
    if songs.is_empty() {
        return Ok(vec![]);
    }

    let known_artists = songs
        .iter()
        .flat_map(|song| &song.artists)
        .map(|artist| {
            (
                artist.id,
                SimpleArtist {
                    id: artist.id,
                    name: artist.name.clone(),
                },
            )
        })
        .collect::<HashMap<_, _>>();
    let artist_ids = songs
        .iter()
        .flat_map(|song| song.credits.iter().map(|credit| credit.artist_id))
        .collect();
    let role_ids = songs
        .iter()
        .flat_map(|song| &song.credits)
        .filter_map(|credit| credit.role_id)
        .collect();
    let credit_references =
        load_artist_credit_references(artist_ids, role_ids, known_artists, db)
            .await?;

    let language_ids = songs
        .iter()
        .flat_map(|rows| {
            rows.languages
                .iter()
                .map(|lang| lang.language_id)
                .chain(
                    rows.localized_titles.iter().map(|title| title.language_id),
                )
                .chain(rows.lyrics.iter().map(|lyric| lyric.language_id))
        })
        .collect();
    let language_references = load_languages(language_ids, db).await?;

    Ok(songs
        .into_iter()
        .map(|rows| {
            let credits = rows
                .credits
                .into_iter()
                .map(|credit| {
                    credit_references.credit(credit.artist_id, credit.role_id)
                        .expect("each stored song credit should reference a loaded artist and any assigned role")
                })
                .collect();

            let languages = rows
                .languages
                .into_iter()
                .map(|lang| language_references[&lang.language_id].clone())
                .collect();

            let localized_titles = rows
                .localized_titles
                .into_iter()
                .map(|title| LocalizedTitle {
                    language: language_references[&title.language_id].clone(),
                    title: title.title,
                })
                .collect();

            let lyrics = build_song_lyrics(rows.lyrics, &language_references);

            Song {
                id: rows.song.id,
                title: rows.song.title,
                artists: rows.artists,
                credits,
                languages,
                localized_titles,
                search_terms: rows.search_terms,
                links: rows.links,
                releases: rows.releases,
                relations: vec![],
                lyrics,
            }
        })
        .collect())
}

#[infra_db::observe("song.load_pending_song_snapshot")]
async fn load_pending_song_snapshot(
    song: &mut Song,
    snapshot: Snapshot,
    db: &DatabaseTransaction,
) -> Result<(), DatabaseError> {
    let artist_ids = snapshot.artist_ids();
    let role_ids = snapshot.role_ids();
    let language_ids = snapshot.language_ids();
    let edit = snapshot
        .into_edit_data(song.id)
        .map_err(DatabaseFailure::broken_reference)
        .db_context("resolve pending song relations")?;
    let credit_references =
        load_artist_credit_references(artist_ids, role_ids, HashMap::new(), db)
            .await?;

    let language_references =
        LanguageReferences(load_languages(language_ids, db).await?);

    let EditData {
        title,
        artists,
        credits,
        languages,
        localized_titles,
        search_terms,
        relations,
        links,
    } = edit;
    let snapshot_artists = artists
        .into_iter()
        .map(|credit| {
            let artist = credit_references.artist(credit.artist_id)?;
            Ok(CreditedArtist {
                id: artist.id,
                name: artist.name,
                credit_name: credit.credit_name,
                join_phrase: credit.join_phrase,
            })
        })
        .collect::<Result<_, BrokenEntityReference>>()
        .db_context("resolve pending song artists")?;
    let snapshot_credits = credits
        .into_iter()
        .map(|credit| {
            credit_references.credit(credit.artist_id, credit.role_id)
        })
        .collect::<Result<_, BrokenEntityReference>>()
        .db_context("resolve pending song credits")?;
    let snapshot_languages = languages
        .into_iter()
        .map(|language_id| language_references.language(language_id))
        .collect::<Result<_, BrokenEntityReference>>()
        .db_context("resolve pending song languages")?;
    let snapshot_localized_titles = localized_titles
        .into_iter()
        .map(|title| {
            language_references.localized_title(title.language_id, title.name)
        })
        .collect::<Result<_, BrokenEntityReference>>()
        .db_context("resolve pending song localized titles")?;
    let snapshot_relations = load_snapshot_relations(relations, db).await?;

    song.title = title;
    song.artists = snapshot_artists;
    song.credits = snapshot_credits;
    song.languages = snapshot_languages;
    song.localized_titles = snapshot_localized_titles;
    song.search_terms = search_terms;
    song.links = links;
    song.relations = snapshot_relations;

    Ok(())
}

#[infra_db::observe("song.find_by_id")]
async fn find_by_id(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<Option<Song>, DatabaseError> {
    let select = song::Entity::find_by_id(id);
    let Some(mut song) = find_many_impl(select, tx).await?.pop() else {
        return Ok(None);
    };
    song.relations = load_song_relations(song.id, tx)
        .await
        .db_context("load song relations")?;
    Ok(Some(song))
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub(super) enum DetailError {
    #[display("{_0}")]
    #[from(DatabaseError, infra_db::error::DatabaseError)]
    Database(#[error(source)] DatabaseError),
    #[display("{_0}")]
    #[from]
    Rating(#[error(source)] rating_core::Error),
}

pub(super) async fn find_detail(
    repo: &SeaOrmRepository,
    id: i32,
    viewer_id: Option<i32>,
) -> Result<Option<SongDetail>, DetailError> {
    repo.conn
        .with_read_transaction(async |tx| {
            let Some(song) = find_by_id(tx, id).await? else {
                return Ok(None);
            };
            let rating = rating_core::get(
                tx,
                RatingTarget {
                    kind: RatingTargetKind::Song,
                    id,
                },
                viewer_id,
            )
            .await?;
            Ok(Some(SongDetail { song, rating }))
        })
        .await
}

#[fastrace::trace(name = "song.find_pending_correction")]
pub(super) async fn find_pending_correction(
    repo: &SeaOrmRepository,
    id: i32,
    correction_id: i32,
) -> Result<Option<Song>, BoxedError> {
    repo.conn
        .with_read_transaction(async |tx| {
            let Some(candidate) = correction::pending_candidate(
                tx,
                EntityType::Song,
                id,
                correction_id,
            )
            .await?
            else {
                return Ok(None);
            };

            let snapshot = serde_json::from_value(candidate)
                .context("decode pending song correction candidate")?;
            let select = song::Entity::find_by_id(id);
            let Some(mut song) = find_many_impl(select, tx).await?.pop() else {
                return Ok(None);
            };
            load_pending_song_snapshot(&mut song, snapshot, tx).await?;
            Ok(Some(song))
        })
        .await
}

#[infra_db::observe("song.find_by_keyword")]
pub(super) async fn find_by_keyword(
    repo: &SeaOrmRepository,
    keyword: &str,
) -> Result<Vec<Song>, DatabaseError> {
    let items = repo
        .conn
        .with_read_transaction(async |tx| {
            find_many_impl(select_by_keyword(keyword)?, tx).await
        })
        .await
        .db_context("find songs by keyword")?;
    Ok(items)
}
