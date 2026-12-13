mod credits;
mod relations;
mod releases;

use std::collections::{HashMap, HashSet};

use artist_repo::credits::load_artist_credits;
use artist_repo::model::CreditedArtist;
use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
pub use credits::{SongCredit, load_artist_credit_references};
use domain::language::Language;
use entity::{
    language, song, song_artist, song_credit, song_language, song_link,
    song_localized_title, song_lyrics,
};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use itertools::izip;
pub use relations::{
    SongRelation, load_snapshot_relations, load_song_relations,
};
pub use releases::SongRelease;
use releases::load_song_releases;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, LoaderTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, QueryTrait, Select,
};
use sea_query::extension::postgres::PgBinOper::{
    Similarity, SimilarityDistance,
};
use sea_query::{Expr, ExprTrait, Func};

#[infra_db::observe("song.exists")]
pub async fn exists(
    db: &impl ConnectionTrait,
    id: i32,
) -> Result<bool, DatabaseError> {
    Ok(song::Entity::find_by_id(id).exists(db).await?)
}

pub fn select_by_language_ids(
    language_ids: Option<Vec<i32>>,
) -> Select<song::Entity> {
    let select = song::Entity::find();
    let Some(language_ids) = language_ids else {
        return select;
    };
    let subquery = song_language::Entity::find()
        .select_only()
        .expr(1)
        .filter(Expr::eq(
            Expr::col((song_language::Entity, song_language::Column::SongId)),
            Expr::col((song::Entity, song::Column::Id)),
        ))
        .filter(song_language::Column::LanguageId.is_in(language_ids));

    select.filter(Expr::exists(subquery.as_query().clone()))
}

pub fn select_by_keyword(keyword: &str) -> Select<song::Entity> {
    let search_term = Func::lower(keyword);

    song::Entity::find()
        .filter(
            Func::lower(song::Column::Title.into_expr())
                .binary(Similarity, search_term.clone()),
        )
        .order_by_asc(
            Func::lower(song::Column::Title.into_expr())
                .binary(SimilarityDistance, search_term),
        )
}

pub(crate) const SONG_ARTIST_COLUMNS: [song_artist::Column; 4] = [
    song_artist::Column::ArtistId,
    song_artist::Column::Position,
    song_artist::Column::CreditName,
    song_artist::Column::JoinPhrase,
];

/// Loads each song's own artists in credit order.
pub async fn load_artists(
    song_ids: &[i32],
    db: &impl ConnectionTrait,
) -> Result<HashMap<i32, Vec<CreditedArtist>>, DatabaseFailure> {
    load_artist_credits(
        db,
        (song_artist::Column::SongId, song_ids),
        SONG_ARTIST_COLUMNS,
    )
    .await
}

pub async fn load_languages(
    language_ids: HashSet<i32>,
    db: &DatabaseTransaction,
) -> Result<HashMap<i32, Language>, DatabaseError> {
    if language_ids.is_empty() {
        return Ok(HashMap::new());
    }

    Ok(language::Entity::find()
        .filter(language::Column::Id.is_in(language_ids))
        .all(db)
        .await
        .db_context("load song language references")?
        .into_iter()
        .map(|language| (language.id, language.into()))
        .collect())
}

pub struct SongDetailRows {
    pub song: song::Model,
    pub artists: Vec<CreditedArtist>,
    pub credits: Vec<song_credit::Model>,
    pub languages: Vec<song_language::Model>,
    pub localized_titles: Vec<song_localized_title::Model>,
    pub releases: Vec<SongRelease>,
    pub lyrics: Vec<song_lyrics::Model>,
    pub links: Vec<String>,
}

pub(super) struct SongText {
    pub(super) song: song::Model,
    pub(super) localized_titles: Vec<song_localized_title::Model>,
    pub(super) links: Vec<String>,
}

impl SongText {
    pub(super) fn from_storage(
        song: song::Model,
        localized_titles: Vec<song_localized_title::Model>,
        links: Vec<song_link::Model>,
    ) -> Self {
        warn_invalid_ident("song", song.id, "title", &song.title);
        for title in &localized_titles {
            warn_invalid_ident(
                "song",
                song.id,
                "localized_title",
                &title.title,
            );
        }
        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("song", song.id, index, &link.url);
                link.url
            })
            .collect();
        Self {
            song,
            localized_titles,
            links,
        }
    }
}

pub async fn load_detail_rows(
    select: Select<song::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<SongDetailRows>, DatabaseError> {
    let songs = select.all(db).await.db_context("load songs")?;
    if songs.is_empty() {
        return Ok(vec![]);
    }

    let song_ids = songs.iter().map(|song| song.id).collect::<Vec<_>>();
    let mut artists = load_artists(&song_ids, db)
        .await
        .db_context("load song artists")?;

    let credits = songs
        .load_many(
            song_credit::Entity::find()
                .order_by_asc(song_credit::Column::Position),
            db,
        )
        .await
        .db_context("load song credits")?;

    let languages = songs
        .load_many(song_language::Entity::find(), db)
        .await
        .db_context("load song languages")?;

    let localized_titles = songs
        .load_many(song_localized_title::Entity, db)
        .await
        .db_context("load localized song titles")?;

    let mut releases = load_song_releases(&songs, db).await?;

    let lyrics = songs
        .load_many(song_lyrics::Entity, db)
        .await
        .db_context("load song lyrics")?;

    let links = songs
        .load_many(
            song_link::Entity::find().order_by_asc(song_link::Column::Position),
            db,
        )
        .await
        .db_context("load song links")?;

    Ok(
        izip!(songs, credits, languages, localized_titles, lyrics, links,)
            .map(
                |(
                    song,
                    credits,
                    languages,
                    localized_titles,
                    lyrics,
                    links,
                )| {
                    let releases =
                        releases.remove(&song.id).unwrap_or_default();
                    let artists = artists.remove(&song.id).unwrap_or_default();
                    let SongText {
                        song,
                        localized_titles,
                        links,
                    } = SongText::from_storage(song, localized_titles, links);
                    SongDetailRows {
                        song,
                        artists,
                        credits,
                        languages,
                        localized_titles,
                        releases,
                        lyrics,
                        links,
                    }
                },
            )
            .collect(),
    )
}
