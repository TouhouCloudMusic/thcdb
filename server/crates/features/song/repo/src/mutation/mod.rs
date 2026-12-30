use std::collections::HashMap;

use catalog_model::input::{ArtistCredit, NewLocalizedName};
use domain::validation::ValidationError;
use entity::{
    artist, credit_role, language, song, song_alternative_title, song_artist,
    song_credit, song_language, song_link, song_relation,
};
use futures_util::try_join;
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::query::{lock_rows, references_exist};
use infra_db::{AliasTable, DatabaseTransaction, search_key};
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    IntoActiveValue, QueryFilter, QuerySelect,
};
use song_core::{
    NewSong, NewSongCredit, RelationAddition, SongRelationDirection,
};

pub(crate) const SEARCH_TERMS: AliasTable<song_alternative_title::Column> =
    AliasTable {
        owner: song_alternative_title::Column::SongId,
        position: song_alternative_title::Column::Position,
        text: song_alternative_title::Column::Title,
        search_key: song_alternative_title::Column::SearchKey,
    };

#[infra_db::observe("song.insert_with_relations")]
async fn create_song_and_relations(
    data: &NewSong,
    tx: &DatabaseTransaction,
) -> Result<song::Model, DatabaseError> {
    let song_model = song::ActiveModel {
        id: NotSet,
        title: data.title().to_owned().into_active_value(),
        search_key: Set(search_key(data.title())?),
    };

    let song = song_model.insert(tx).await?;

    try_join!(
        create_artists(song.id, data.artists(), tx),
        create_credits(song.id, data.credits(), tx),
        create_languages(song.id, data.languages(), tx),
        insert_localized_titles(song.id, data.localized_titles(), tx),
        SEARCH_TERMS.apply(tx, song.id, &[], data.search_terms()),
        create_links(song.id, data.links(), tx),
        create_relations(song.id, data, tx),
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

async fn insert_localized_titles(
    song_id: i32,
    localizations: &[NewLocalizedName],
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    let rows = localizations
        .iter()
        .map(|row| {
            Ok(song_alternative_title::ActiveModel {
                id: NotSet,
                song_id: Set(song_id),
                language_id: Set(Some(row.language_id)),
                title: Set(row.name.to_string()),
                position: Set(None),
                search_key: Set(search_key(&row.name)?),
            })
        })
        .collect::<Result<Vec<_>, DatabaseFailure>>()?;

    song_alternative_title::Entity::insert_many(rows)
        .on_empty_do_nothing()
        .exec_without_returning(tx)
        .await?;

    Ok(())
}

async fn create_relations(
    song_id: i32,
    data: &NewSong,
    tx: &DatabaseTransaction,
) -> Result<(), DatabaseFailure> {
    for direction in SongRelationDirection::ALL {
        let rows = data.relations_in_direction(direction);
        insert_relations(tx, song_id, direction, rows).await?;
    }
    Ok(())
}

pub(super) async fn insert_relations(
    tx: &DatabaseTransaction,
    song_id: i32,
    direction: SongRelationDirection,
    rows: Vec<RelationAddition<'_>>,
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

pub async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewSong,
) -> Result<(), MutationError> {
    let (artists_exist, roles_exist, languages_exist, related_songs_exist) = tokio::try_join!(
        references_exist(db, artist::Column::Id, input.artist_ids()),
        references_exist(db, credit_role::Column::Id, input.role_ids()),
        references_exist(db, language::Column::Id, input.language_ids()),
        references_exist(db, song::Column::Id, input.related_song_ids()),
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
        validate_references(tx, data).await?;
        lock_rows(tx, song::Column::Id, data.related_song_ids())
            .await
            .db_context("lock related songs for creation")?;
        Ok(create_song_and_relations(data, tx).await?.id)
    })
    .await
}
