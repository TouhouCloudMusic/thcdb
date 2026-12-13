use std::collections::{HashMap, HashSet};

use artist_repo::model::SimpleArtist;
use domain::credit_role::CreditRoleRef;
use entity::{artist, credit_role};
use infra_db::DatabaseTransaction;
use infra_db::error::{
    BrokenEntityReference, DatabaseError, DatabaseResultExt,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct SongCredit {
    pub artist: SimpleArtist,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<CreditRoleRef>,
}

pub struct ArtistCreditReferences {
    artists: HashMap<i32, SimpleArtist>,
    roles: HashMap<i32, CreditRoleRef>,
}

impl ArtistCreditReferences {
    pub fn artist(
        &self,
        artist_id: i32,
    ) -> Result<SimpleArtist, BrokenEntityReference> {
        self.artists
            .get(&artist_id)
            .cloned()
            .ok_or(BrokenEntityReference {
                entity: "artist",
                id: artist_id,
            })
    }

    pub fn credit(
        &self,
        artist_id: i32,
        role_id: Option<i32>,
    ) -> Result<SongCredit, BrokenEntityReference> {
        let artist = self.artist(artist_id)?;
        let role = role_id
            .map(|id| {
                self.roles.get(&id).cloned().ok_or(BrokenEntityReference {
                    entity: "credit role",
                    id,
                })
            })
            .transpose()?;

        Ok(SongCredit { artist, role })
    }
}

pub async fn load_artist_credit_references(
    artist_ids: HashSet<i32>,
    role_ids: HashSet<i32>,
    mut artists: HashMap<i32, SimpleArtist>,
    db: &DatabaseTransaction,
) -> Result<ArtistCreditReferences, DatabaseError> {
    let missing_artist_ids = artist_ids
        .into_iter()
        .filter(|artist_id| !artists.contains_key(artist_id))
        .collect::<HashSet<_>>();
    if !missing_artist_ids.is_empty() {
        let missing_artists = artist::Entity::find()
            .filter(artist::Column::Id.is_in(missing_artist_ids))
            .all(db)
            .await
            .db_context("load credit artists")?
            .into_iter()
            .map(|artist| (artist.id, artist.into()))
            .collect::<HashMap<_, _>>();
        artists.extend(missing_artists);
    }
    let roles = if role_ids.is_empty() {
        HashMap::new()
    } else {
        credit_role::Entity::find()
            .filter(credit_role::Column::Id.is_in(role_ids))
            .all(db)
            .await
            .db_context("load credit roles")?
            .into_iter()
            .map(|role| (role.id, role.into()))
            .collect()
    };

    Ok(ArtistCreditReferences { artists, roles })
}
