use std::collections::HashSet;

use domain::language::Language;
use entity::{artist, credit_role, event, label, language, song, tag};
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseError;
use infra_error::{ContextError, ResultExt};
use release_repo::SongRef;
use sea_orm::sea_query::LockType;
use sea_orm::{
    ColumnTrait, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect,
};
use serde::Serialize;
use utoipa::ToSchema;

use super::Snapshot;

#[cfg(test)]
mod tests;

#[derive(Serialize, ToSchema)]
struct NamedReference {
    id: i32,
    name: String,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind")]
enum EditReference<T> {
    Resolved(T),
    Unresolved { id: i32 },
}

async fn load_references<C, T>(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
    id: C,
    text: C,
    found: impl Fn(i32, String) -> T,
) -> Result<Vec<EditReference<T>>, DbErr>
where
    C: ColumnTrait,
    C::EntityName: EntityTrait<Column = C>,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let rows = C::EntityName::find()
        .select_only()
        .column(id)
        .column(text)
        .filter(id.is_in(ids.iter().copied()))
        .into_tuple::<(i32, String)>()
        .all(tx)
        .await?;
    Ok(resolve(ids, rows, |(id, text)| (id, found(id, text))))
}

fn resolve<T, R>(
    mut ids: HashSet<i32>,
    rows: Vec<R>,
    reference: impl Fn(R) -> (i32, T),
) -> Vec<EditReference<T>> {
    let mut references = Vec::with_capacity(ids.len());
    for row in rows {
        let (id, value) = reference(row);
        ids.remove(&id);
        references.push((id, EditReference::Resolved(value)));
    }
    references.extend(
        ids.into_iter()
            .map(|id| (id, EditReference::Unresolved { id })),
    );
    references.sort_unstable_by_key(|(id, _)| *id);
    references
        .into_iter()
        .map(|(_, reference)| reference)
        .collect()
}

async fn load_languages(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<Vec<EditReference<Language>>, DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let languages = language::Entity::find()
        .filter(language::Column::Id.is_in(ids.iter().copied()))
        .all(tx)
        .await?;
    Ok(resolve(ids, languages, |row| (row.id, row.into())))
}

#[derive(Default, Serialize, ToSchema)]
pub struct CorrectionEditReferences {
    artists: Vec<EditReference<NamedReference>>,
    roles: Vec<EditReference<NamedReference>>,
    labels: Vec<EditReference<NamedReference>>,
    events: Vec<EditReference<NamedReference>>,
    songs: Vec<EditReference<SongRef>>,
    tags: Vec<EditReference<NamedReference>>,
    languages: Vec<EditReference<Language>>,
}

#[derive(Default)]
pub struct ReferenceIds {
    artists: HashSet<i32>,
    roles: HashSet<i32>,
    labels: HashSet<i32>,
    events: HashSet<i32>,
    songs: HashSet<i32>,
    tags: HashSet<i32>,
    languages: HashSet<i32>,
}

impl CorrectionEditReferences {
    #[infra_db::observe("correction.edit.references")]
    pub async fn load(
        tx: &DatabaseTransaction,
        ids: ReferenceIds,
    ) -> Result<Self, DatabaseError> {
        let named = |id, name| NamedReference { id, name };
        Ok(Self {
            artists: load_references(
                tx,
                ids.artists,
                artist::Column::Id,
                artist::Column::Name,
                named,
            )
            .await?,
            roles: load_references(
                tx,
                ids.roles,
                credit_role::Column::Id,
                credit_role::Column::Name,
                named,
            )
            .await?,
            labels: load_references(
                tx,
                ids.labels,
                label::Column::Id,
                label::Column::Name,
                named,
            )
            .await?,
            events: load_references(
                tx,
                ids.events,
                event::Column::Id,
                event::Column::Name,
                named,
            )
            .await?,
            songs: load_references(
                tx,
                ids.songs,
                song::Column::Id,
                song::Column::Title,
                |id, title| SongRef { id, title },
            )
            .await?,
            tags: load_references(
                tx,
                ids.tags,
                tag::Column::Id,
                tag::Column::Name,
                named,
            )
            .await?,
            languages: load_languages(tx, ids.languages).await?,
        })
    }
}

impl From<Vec<InvalidReference>> for CorrectionEditReferences {
    fn from(invalid: Vec<InvalidReference>) -> Self {
        use EditReference::Unresolved;

        let mut references = Self::default();
        for InvalidReference { entity_type, id } in invalid {
            match entity_type {
                ReferenceType::Artist => {
                    references.artists.push(Unresolved { id });
                }
                ReferenceType::CreditRole => {
                    references.roles.push(Unresolved { id });
                }
                ReferenceType::Label => {
                    references.labels.push(Unresolved { id });
                }
                ReferenceType::Event => {
                    references.events.push(Unresolved { id });
                }
                ReferenceType::Song => references.songs.push(Unresolved { id }),
                ReferenceType::Tag => references.tags.push(Unresolved { id }),
                ReferenceType::Language => {
                    references.languages.push(Unresolved { id });
                }
            }
        }
        references
    }
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
pub enum ReferenceType {
    Artist,
    CreditRole,
    Label,
    Event,
    Song,
    Tag,
    Language,
}

#[derive(
    Debug, Serialize, ToSchema, derive_more::Display, derive_more::Error,
)]
#[display("Invalid reference · {entity_type:?} #{id}")]
pub struct InvalidReference {
    pub entity_type: ReferenceType,
    pub id: i32,
}

async fn check_ids<C: ColumnTrait>(
    tx: &DatabaseTransaction,
    mut ids: HashSet<i32>,
    column: C,
    entity_type: ReferenceType,
    lock: Option<LockType>,
    invalid: &mut Vec<InvalidReference>,
) -> Result<(), DbErr>
where
    C::EntityName: EntityTrait<Column = C>,
{
    if ids.is_empty() {
        return Ok(());
    }
    let mut query = C::EntityName::find()
        .select_only()
        .column(column)
        .filter(column.is_in(ids.iter().copied()));
    if let Some(lock) = lock {
        query = query.order_by_asc(column).lock(lock);
    }
    for id in query.into_tuple::<i32>().all(tx).await? {
        ids.remove(&id);
    }
    let start = invalid.len();
    invalid.extend(
        ids.into_iter()
            .map(|id| InvalidReference { entity_type, id }),
    );
    invalid[start..].sort_unstable_by_key(|reference| reference.id);
    Ok(())
}

#[derive(Clone, Copy)]
enum MembershipArtists {
    Include,
    CheckedByApply,
}

impl Snapshot {
    pub fn reference_ids(
        &self,
        entity_id: i32,
    ) -> Result<ReferenceIds, ContextError> {
        self.collect_reference_ids(entity_id, MembershipArtists::Include)
    }

    fn collect_reference_ids(
        &self,
        entity_id: i32,
        membership_artists: MembershipArtists,
    ) -> Result<ReferenceIds, ContextError> {
        let mut ids = ReferenceIds::default();
        match self {
            Self::Artist(artist) => {
                ids.artists.extend(artist.aliases());
                for peer in artist.membership_artist_ids(entity_id) {
                    let peer = peer.context("resolve artist memberships")?;
                    match membership_artists {
                        MembershipArtists::Include => {
                            ids.artists.insert(peer);
                        }
                        MembershipArtists::CheckedByApply => {
                            // An alias may also be a member.
                            ids.artists.remove(&peer);
                        }
                    }
                }
                ids.roles.extend(artist.role_ids());
                ids.languages.extend(artist.language_ids());
            }
            Self::Label(label) => {
                ids.artists = label.founder_ids();
                ids.languages = label.language_ids();
            }
            Self::Release(release) => {
                ids.artists.extend(release.artist_ids());
                ids.roles.extend(release.role_ids());
                ids.labels.extend(release.label_ids());
                ids.events.extend(release.event_ids());
                ids.songs.extend(release.song_ids());
                ids.languages.extend(release.language_ids());
            }
            Self::Song(song) => {
                ids.songs = song
                    .related_song_ids(entity_id)
                    .context("resolve song relations")?;
                ids.artists = song.artist_ids();
                ids.roles = song.role_ids();
                ids.languages = song.language_ids();
            }
            Self::Tag(tag) => ids.tags.extend(tag.related_tag_ids()),
            Self::CreditRole(role) => ids.roles.extend(role.super_role_ids()),
            Self::Event(_) | Self::SongLyrics(_) => {}
        }
        Ok(ids)
    }

    pub async fn invalid_references(
        &self,
        tx: &DatabaseTransaction,
        entity_id: i32,
        checked_artists: impl IntoIterator<Item = i32>,
    ) -> Result<Vec<InvalidReference>, ContextError> {
        let mut ids = self.reference_ids(entity_id)?;
        for id in checked_artists {
            ids.artists.remove(&id);
        }
        ids.check(tx, None).await
    }

    pub(crate) async fn lock_references(
        &self,
        tx: &DatabaseTransaction,
        entity_id: i32,
    ) -> Result<Vec<InvalidReference>, ContextError> {
        // Memberships are checked under the artist locks acquired by apply.
        let ids = self.collect_reference_ids(
            entity_id,
            MembershipArtists::CheckedByApply,
        )?;
        ids.check(tx, Some(LockType::KeyShare)).await
    }
}

impl ReferenceIds {
    async fn check(
        self,
        tx: &DatabaseTransaction,
        lock: Option<LockType>,
    ) -> Result<Vec<InvalidReference>, ContextError> {
        let mut invalid = Vec::new();
        macro_rules! check {
            ($field:ident, $entity:ident, $kind:ident) => {
                check_ids(
                    tx,
                    self.$field,
                    $entity::Column::Id,
                    ReferenceType::$kind,
                    lock,
                    &mut invalid,
                )
                .await
                .context(concat!("check referenced ", stringify!($field)))?;
            };
        }
        check!(artists, artist, Artist);
        check!(roles, credit_role, CreditRole);
        check!(labels, label, Label);
        check!(events, event, Event);
        check!(songs, song, Song);
        check!(tags, tag, Tag);
        check!(languages, language, Language);
        Ok(invalid)
    }
}
