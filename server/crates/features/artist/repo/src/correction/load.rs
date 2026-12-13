use std::collections::HashMap;

use entity::enums::ArtistType;
use entity::{
    artist, artist_link, artist_localized_name, artist_membership,
    artist_membership_role, artist_membership_tenure,
};
use infra_db::error::DatabaseError;
use infra_error::{ContextError, ResultExt};
use itertools::izip;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, LoaderTrait, QueryFilter,
    QueryOrder, QuerySelect,
};

use super::Snapshot;
use super::memberships::{InvalidMembershipReference, MembershipChanges};
use crate::aliases;
use crate::model::membership::{Membership, MembershipEndpoint, Tenure};

pub async fn invalid_membership_references(
    db: &impl ConnectionTrait,
    id: i32,
    baseline: &Snapshot,
    proposed: &Snapshot,
) -> Result<Vec<InvalidMembershipReference>, ContextError> {
    let changes = MembershipChanges::between(id, baseline, proposed)
        .context("compare artist memberships")?;
    let ids = changes.added_artist_ids().collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let artist_types = artist::Entity::find()
        .select_only()
        .column(artist::Column::Id)
        .column(artist::Column::ArtistType)
        .filter(artist::Column::Id.is_in(ids))
        .into_tuple::<(i32, ArtistType)>()
        .all(db)
        .await
        .context("load artist membership types")?
        .into_iter()
        .collect::<HashMap<_, _>>();
    Ok(changes.invalid_references(&artist_types).collect())
}

async fn load_memberships(
    db: &impl ConnectionTrait,
    endpoint: MembershipEndpoint,
) -> Result<Vec<Membership>, DbErr> {
    use artist_membership::Column;

    let (owner, position) = match endpoint {
        MembershipEndpoint::Member(id) => {
            (Column::MemberId.eq(id), Column::GroupPosition)
        }
        MembershipEndpoint::Group(id) => {
            (Column::GroupId.eq(id), Column::MemberPosition)
        }
    };
    let memberships = artist_membership::Entity::find()
        .filter(owner)
        .order_by_asc(position)
        .all(db)
        .await?;
    let roles = memberships
        .load_many(
            artist_membership_role::Entity::find()
                .order_by_asc(artist_membership_role::Column::Position),
            db,
        )
        .await?;
    let tenures = memberships
        .load_many(artist_membership_tenure::Entity, db)
        .await?;

    Ok(izip!(&memberships, &roles, &tenures)
        .map(|(membership, roles, tenures)| {
            let roles = roles.iter().map(|role| role.role_id).collect();
            let tenures = tenures.iter().map(Tenure::from).collect();

            Membership {
                key: membership.into(),
                roles,
                tenures,
            }
        })
        .collect())
}

impl Snapshot {
    #[infra_db::observe("artist.load_correction_snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(row) = artist::Entity::find_by_id(id).one(db).await? else {
            return Ok(None);
        };

        let aliases = aliases::load_ids_by_artist(db, &[id])
            .await?
            .remove(&id)
            .unwrap_or_default();
        let links = artist_link::Entity::find()
            .filter(artist_link::Column::ArtistId.eq(id))
            .order_by_asc(artist_link::Column::Position)
            .all(db)
            .await?;
        let localized_names = artist_localized_name::Entity::find()
            .filter(artist_localized_name::Column::ArtistId.eq(id))
            .all(db)
            .await?;
        let memberships =
            match MembershipEndpoint::for_artist(id, row.artist_type) {
                Some(endpoint) => load_memberships(db, endpoint).await?,
                None => Vec::new(),
            };

        Ok(Some(Self::from_storage(
            row,
            aliases,
            links,
            localized_names,
            memberships,
        )))
    }
}
