use std::collections::HashSet;

use domain::language::Language;
use entity::{artist, credit_role, event, label, language, song, tag};
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseError;
use release_repo::SongRef;
use sea_orm::{
    ColumnTrait, DbErr, EntityTrait, FromQueryResult, QueryFilter, QueryOrder,
    QuerySelect,
};
use serde::Serialize;
use utoipa::ToSchema;

use super::EditData;

#[derive(FromQueryResult, Serialize, ToSchema)]
struct NamedReference {
    id: i32,
    name: String,
}

async fn load_artists(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<NamedReference>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    artist::Entity::find()
        .select_only()
        .column(artist::Column::Id)
        .column(artist::Column::Name)
        .filter(artist::Column::Id.is_in(ids))
        .order_by_asc(artist::Column::Id)
        .into_model::<NamedReference>()
        .all(tx)
        .await
}

async fn load_roles(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<NamedReference>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    credit_role::Entity::find()
        .select_only()
        .column(credit_role::Column::Id)
        .column(credit_role::Column::Name)
        .filter(credit_role::Column::Id.is_in(ids))
        .order_by_asc(credit_role::Column::Id)
        .into_model::<NamedReference>()
        .all(tx)
        .await
}

async fn load_labels(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<NamedReference>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    label::Entity::find()
        .select_only()
        .column(label::Column::Id)
        .column(label::Column::Name)
        .filter(label::Column::Id.is_in(ids))
        .order_by_asc(label::Column::Id)
        .into_model::<NamedReference>()
        .all(tx)
        .await
}

async fn load_events(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<NamedReference>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    event::Entity::find()
        .select_only()
        .column(event::Column::Id)
        .column(event::Column::Name)
        .filter(event::Column::Id.is_in(ids))
        .order_by_asc(event::Column::Id)
        .into_model::<NamedReference>()
        .all(tx)
        .await
}

async fn load_tags(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<NamedReference>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    tag::Entity::find()
        .select_only()
        .column(tag::Column::Id)
        .column(tag::Column::Name)
        .filter(tag::Column::Id.is_in(ids))
        .order_by_asc(tag::Column::Id)
        .into_model::<NamedReference>()
        .all(tx)
        .await
}

async fn load_songs(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<SongRef>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let songs = song::Entity::find()
        .select_only()
        .column(song::Column::Id)
        .column(song::Column::Title)
        .filter(song::Column::Id.is_in(ids))
        .order_by_asc(song::Column::Id)
        .into_tuple()
        .all(tx)
        .await?;
    Ok(songs
        .into_iter()
        .map(|(id, title)| SongRef { id, title })
        .collect())
}

async fn load_languages(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<Language>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let languages = language::Entity::find()
        .filter(language::Column::Id.is_in(ids))
        .order_by_asc(language::Column::Id)
        .all(tx)
        .await?;
    Ok(languages.into_iter().map(Language::from).collect())
}

#[derive(Default, Serialize, ToSchema)]
pub struct CorrectionEditReferences {
    artists: Vec<NamedReference>,
    roles: Vec<NamedReference>,
    labels: Vec<NamedReference>,
    events: Vec<NamedReference>,
    songs: Vec<SongRef>,
    tags: Vec<NamedReference>,
    languages: Vec<Language>,
}

impl CorrectionEditReferences {
    #[infra_db::observe("correction.edit.references")]
    pub async fn load(
        tx: &DatabaseTransaction,
        initial: &EditData,
    ) -> Result<Self, DatabaseError> {
        Ok(match initial {
            EditData::Artist(data) => Self {
                artists: load_artists(tx, data.artist_ids()).await?,
                roles: load_roles(tx, data.role_ids()).await?,
                languages: load_languages(tx, data.language_ids()).await?,
                ..Self::default()
            },
            EditData::Label(data) => Self {
                artists: load_artists(tx, data.founder_ids()).await?,
                languages: load_languages(tx, data.language_ids()).await?,
                ..Self::default()
            },
            EditData::Release(data) => Self {
                artists: load_artists(tx, data.artist_ids()).await?,
                roles: load_roles(tx, data.role_ids()).await?,
                labels: load_labels(tx, data.label_ids()).await?,
                events: load_events(tx, data.event_ids()).await?,
                songs: load_songs(tx, data.song_ids()).await?,
                languages: load_languages(tx, data.language_ids()).await?,
                ..Self::default()
            },
            EditData::Song(data) => Self {
                artists: load_artists(tx, data.artist_ids()).await?,
                roles: load_roles(tx, data.role_ids()).await?,
                songs: load_songs(tx, data.related_song_ids()).await?,
                languages: load_languages(tx, data.language_ids()).await?,
                ..Self::default()
            },
            EditData::Tag(data) => Self {
                tags: load_tags(tx, data.related_tag_ids()).await?,
                ..Self::default()
            },
            EditData::CreditRole(data) => Self {
                roles: load_roles(tx, data.super_role_ids()).await?,
                ..Self::default()
            },
            EditData::Event(_) | EditData::SongLyrics(_) => Self::default(),
        })
    }
}
