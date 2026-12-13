mod model;

use std::collections::HashMap;

use catalog_model::input::{ArtistCredit, NewLocalizedName};
use domain::validation::ValidationError;
use entity::enums::SongRelationType;
use entity::{
    artist, credit_role, language, song, song_artist, song_credit,
    song_language, song_link, song_localized_title, song_relation,
};
use futures_util::try_join;
use infra_db::DatabaseTransaction;
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::query::{lock_rows, references_exist};
pub use model::{
    NewSong, NewSongCredit, NewSongRelation, SongRelationDirection,
};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    IntoActiveValue, QueryFilter, QuerySelect,
};

#[infra_db::observe("song.insert_with_relations")]
async fn create_song_and_relations(
    data: &NewSong,
    tx: &DatabaseTransaction,
) -> Result<song::Model, DatabaseError> {
    let song_model = song::ActiveModel {
        id: NotSet,
        title: data.title.to_string().into_active_value(),
    };

    let song = song_model.insert(tx).await?;

    try_join!(
        create_artists(
            song.id,
            data.artists.as_deref().unwrap_or_default(),
            tx
        ),
        create_credits(
            song.id,
            data.credits.as_deref().unwrap_or_default(),
            tx
        ),
        create_languages(
            song.id,
            data.languages.as_deref().unwrap_or_default(),
            tx
        ),
        create_localized_titles(
            song.id,
            data.localized_titles.as_deref().unwrap_or_default(),
            tx
        ),
        create_links(song.id, data.links.as_deref().unwrap_or_default(), tx),
        create_relations(
            song.id,
            data.relations.as_deref().unwrap_or_default(),
            tx
        ),
    )?;

    Ok(song)
}

async fn create_artists(
    song_id: i32,
    artists: &[ArtistCredit],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models = artists
        .iter()
        .enumerate()
        .map(|(index, artist)| {
            Ok(song_artist::ActiveModel {
                song_id: Set(song_id),
                artist_id: Set(artist.artist_id),
                position: Set(i32::try_from(index)?),
                credit_name: Set(artist.credit_name.clone().map(Into::into)),
                join_phrase: Set(artist.join_phrase.clone()),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    song_artist::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

pub(super) fn credit_row(
    song_id: i32,
    index: usize,
    &NewSongCredit { artist_id, role_id }: &NewSongCredit,
) -> Result<song_credit::ActiveModel, DatabaseFailure> {
    Ok(song_credit::ActiveModel {
        id: NotSet,
        artist_id: Set(artist_id),
        song_id: Set(song_id),
        role_id: Set(role_id),
        position: Set(i32::try_from(index)?),
    })
}

async fn create_credits(
    song_id: i32,
    credits: &[NewSongCredit],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models = credits
        .iter()
        .enumerate()
        .map(|(index, credit)| credit_row(song_id, index, credit))
        .collect::<Result<Vec<_>, _>>()?;
    song_credit::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

async fn create_languages(
    song_id: i32,
    languages: &[i32],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models =
        languages
            .iter()
            .map(|&language_id| song_language::ActiveModel {
                song_id: song_id.into_active_value(),
                language_id: language_id.into_active_value(),
            });

    song_language::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

async fn create_localized_titles(
    song_id: i32,
    localized_titles: &[NewLocalizedName],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models = localized_titles.iter().map(|localized_title| {
        song_localized_title::ActiveModel {
            id: NotSet,
            song_id: song_id.into_active_value(),
            language_id: localized_title.language_id.into_active_value(),
            title: localized_title.name.to_string().into_active_value(),
        }
    });

    song_localized_title::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

pub(super) struct RelationRow<'a> {
    pub index: usize,
    pub related_song_id: i32,
    pub relation_type: SongRelationType,
    pub description: &'a str,
}

async fn create_relations(
    song_id: i32,
    relations: &[NewSongRelation],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    for direction in SongRelationDirection::ALL {
        let rows = relations
            .iter()
            .filter(|relation| relation.direction == direction)
            .enumerate()
            .map(|(index, relation)| RelationRow {
                index,
                related_song_id: relation.related_song_id,
                relation_type: relation.relation_type,
                description: &relation.description,
            })
            .collect();
        insert_relations(tx, song_id, direction, rows).await?;
    }
    Ok(())
}

pub(super) async fn insert_relations(
    tx: &DatabaseTransaction,
    song_id: i32,
    direction: SongRelationDirection,
    rows: Vec<RelationRow<'_>>,
) -> Result<(), DatabaseFailure> {
    use song_relation::Column;

    if rows.is_empty() {
        return Ok(());
    }
    let models = {
        let mut last = {
            let (peer_id, reverse_position) = match direction {
                SongRelationDirection::Derived => {
                    (Column::SourceId, Column::DerivedPosition)
                }
                SongRelationDirection::Source => {
                    (Column::DerivedId, Column::SourcePosition)
                }
            };
            song_relation::Entity::find()
                .select_only()
                .column(peer_id)
                .column_as(reverse_position.max(), "last_position")
                .filter(
                    peer_id.is_in(rows.iter().map(|row| row.related_song_id)),
                )
                .group_by(peer_id)
                .into_tuple::<(i32, i32)>()
                .all(tx)
                .await?
                .into_iter()
                .collect::<HashMap<_, _>>()
        };
        let mut models = Vec::with_capacity(rows.len());
        for row in rows {
            let peer = row.related_song_id;
            let next = last.entry(peer).or_insert(-1);
            *next = next.checked_add(1).ok_or_else(|| {
                DatabaseFailure::internal(format!(
                    "No relation position left for song #{peer}"
                ))
            })?;
            let target = i32::try_from(row.index)?;
            let (source_id, derived_id, source_position, derived_position) =
                match direction {
                    SongRelationDirection::Derived => {
                        (peer, song_id, target, *next)
                    }
                    SongRelationDirection::Source => {
                        (song_id, peer, *next, target)
                    }
                };
            models.push(song_relation::ActiveModel {
                id: NotSet,
                source_id: Set(source_id),
                derived_id: Set(derived_id),
                source_position: Set(source_position),
                derived_position: Set(derived_position),
                relation_type: Set(row.relation_type),
                description: Set(row.description.to_owned()),
            });
        }
        models
    };
    song_relation::Entity::insert_many(models).exec(tx).await?;
    Ok(())
}

async fn create_links(
    song_id: i32,
    links: &[String],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let models = links
        .iter()
        .enumerate()
        .map(|(index, link)| {
            Ok(song_link::ActiveModel {
                id: NotSet,
                song_id: Set(song_id),
                url: Set(link.clone()),
                position: Set(i32::try_from(index)?),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    song_link::Entity::insert_many(models)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewSong,
) -> Result<(), MutationError> {
    let credits = input.credits.as_deref().unwrap_or_default();
    let artists = input
        .artists
        .iter()
        .flatten()
        .map(|artist| artist.artist_id)
        .chain(credits.iter().map(|credit| credit.artist_id));
    let roles = credits.iter().filter_map(|credit| credit.role_id);

    let title_languages = input
        .localized_titles
        .iter()
        .flatten()
        .map(|title| title.language_id);
    let languages = input
        .languages
        .iter()
        .flatten()
        .copied()
        .chain(title_languages);

    let related_songs = input
        .relations
        .iter()
        .flatten()
        .map(|relation| relation.related_song_id);

    let (artists_exist, roles_exist, languages_exist, related_songs_exist) = tokio::try_join!(
        references_exist(db, artist::Column::Id, artists),
        references_exist(db, credit_role::Column::Id, roles),
        references_exist(db, language::Column::Id, languages),
        references_exist(db, song::Column::Id, related_songs),
    )?;

    let mut missing = Vec::new();
    if !artists_exist {
        missing.push("artists");
    }
    if !roles_exist {
        missing.push("credit roles");
    }
    if !languages_exist {
        missing.push("languages");
    }
    if !related_songs_exist {
        missing.push("related songs");
    }

    if missing.is_empty() {
        return Ok(());
    }

    Err(ValidationError::new(format!(
        "Missing song references: {}",
        missing.join(", ")
    ))
    .into())
}

/// Creates a song and its relationships in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: &NewSong,
) -> Result<i32, MutationError> {
    infra_db::trace("song.create", async {
        data.validate(None)?;
        validate_references(tx, data).await?;
        let related_songs = data
            .relations
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|relation| relation.related_song_id);
        lock_rows(tx, song::Column::Id, related_songs)
            .await
            .db_context("lock related songs for creation")?;
        Ok(create_song_and_relations(data, tx).await?.id)
    })
    .await
}
