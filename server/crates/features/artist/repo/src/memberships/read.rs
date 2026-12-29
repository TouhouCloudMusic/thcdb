use std::collections::HashMap;

use artist_core::Snapshot;
use artist_core::membership::{
    self, InvalidMembershipReference, MembershipEndpoint, MembershipKey,
    MembershipSide, Tenure,
};
use domain::credit_role::CreditRoleRef;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use entity::{
    artist, artist_membership, artist_membership_role,
    artist_membership_tenure, credit_role,
};
use infra_db::DatabaseTransaction;
use infra_db::error::{
    DatabaseError, DatabaseFailure, DatabaseResultExt, MutationError,
};
use infra_db::query::references_exist;
use infra_error::{ContextError, ResultExt};
use itertools::{Itertools, izip};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, LoaderTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};
use sea_query::any;

use super::{MembershipColumns, membership_key};
use crate::ArtistReferenceRow;
use crate::model::{Membership, SimpleArtist};

pub(crate) async fn validate_artists(
    db: &impl ConnectionTrait,
    side: MembershipSide,
    ids: impl ExactSizeIterator<Item = i32>,
) -> Result<(), MutationError> {
    let expected = ids.len();
    let matched = artist::Entity::find()
        .filter(artist::Column::Id.is_in(ids))
        .filter(artist::Column::ArtistType.eq(side.expected_peer_type()))
        .count(db)
        .await
        .db_context("check artist membership types")?;

    membership::validate_references(side, expected, matched).map_err(Into::into)
}

pub(crate) async fn validate_roles(
    db: &impl ConnectionTrait,
    ids: impl IntoIterator<Item = i32>,
) -> Result<(), MutationError> {
    if !references_exist(db, credit_role::Column::Id, ids).await? {
        return Err(ValidationError::new(
            "An artist membership references a missing role",
        )
        .into());
    }

    Ok(())
}

#[derive(Default)]
pub struct MembershipReview {
    pub checked_artists: Vec<i32>,
    pub invalid: Vec<InvalidMembershipReference>,
}

pub async fn review_memberships(
    db: &impl ConnectionTrait,
    id: i32,
    baseline: &Snapshot,
    proposed: &Snapshot,
) -> Result<MembershipReview, ContextError> {
    let changes = baseline
        .diff_membership_changes(id, proposed)
        .context("compare artist memberships")?;
    let ids = changes.added_artist_ids().collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(MembershipReview::default());
    }
    let artist_types = artist::Entity::find()
        .select_only()
        .column(artist::Column::Id)
        .column(artist::Column::ArtistType)
        .filter(artist::Column::Id.is_in(ids.iter().copied()))
        .into_tuple::<(i32, ArtistType)>()
        .all(db)
        .await
        .context("load artist membership types")?
        .into_iter()
        .collect::<HashMap<_, _>>();
    Ok(MembershipReview {
        checked_artists: ids,
        invalid: changes.invalid_references(&artist_types).collect(),
    })
}

const fn to_tenure(row: &artist_membership_tenure::Model) -> Tenure {
    Tenure {
        join_year: row.join_year,
        leave_year: row.leave_year,
    }
}

pub(crate) async fn load_snapshot(
    db: &impl ConnectionTrait,
    artist: &artist::Model,
) -> Result<Vec<membership::Membership>, DbErr> {
    let Some(endpoint) =
        MembershipEndpoint::for_artist(artist.id, artist.artist_type)
    else {
        return Ok(Vec::new());
    };
    let columns = MembershipColumns::from(endpoint.side);
    let memberships = artist_membership::Entity::find()
        .filter(columns.owner.eq(endpoint.artist_id))
        .order_by_asc(columns.position)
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
            let tenures = tenures.iter().map(to_tenure).collect();

            membership::Membership {
                key: membership_key(membership),
                roles,
                tenures,
            }
        })
        .collect())
}

async fn load_roles(
    db: &DatabaseTransaction,
    artist_memberships: &[artist_membership::Model],
) -> Result<HashMap<i32, Vec<CreditRoleRef>>, DatabaseError> {
    Ok(artist_membership_role::Entity::find()
        .select_only()
        .column(artist_membership_role::Column::MembershipId)
        .column(artist_membership_role::Column::RoleId)
        .column(credit_role::Column::Name)
        .inner_join(credit_role::Entity)
        .filter(
            artist_membership_role::Column::MembershipId
                .is_in(artist_memberships.iter().map(|row| row.id)),
        )
        .order_by_asc(artist_membership_role::Column::Position)
        .into_tuple::<(i32, i32, String)>()
        .all(db)
        .await
        .db_context("load artist membership roles")?
        .into_iter()
        .map(|(membership_id, id, name)| {
            (membership_id, CreditRoleRef { id, name })
        })
        .into_group_map())
}

pub(crate) async fn load_by_artist(
    db: &DatabaseTransaction,
    artists: &[artist::Model],
) -> Result<HashMap<i32, Vec<Membership>>, DatabaseFailure> {
    let mut by_artist = artists
        .iter()
        .filter_map(|artist| {
            MembershipEndpoint::for_artist(artist.id, artist.artist_type)
        })
        .map(|endpoint| (endpoint, Vec::new()))
        .collect::<HashMap<_, _>>();
    if by_artist.is_empty() {
        return Ok(HashMap::new());
    }

    let ids = by_artist.keys().copied().map(|endpoint| endpoint.artist_id);
    let artist_memberships = artist_membership::Entity::find()
        .filter(any![
            artist_membership::Column::MemberId.is_in(ids.clone()),
            artist_membership::Column::GroupId.is_in(ids),
        ])
        .all(db)
        .await
        .db_context("load artist memberships")?;

    if artist_memberships.is_empty() {
        return Ok(HashMap::new());
    }

    let membership_artists_by_id = artist::Entity::find()
        .filter(
            artist::Column::Id.is_in(
                artist_memberships
                    .iter()
                    .map(membership_key)
                    .flat_map(MembershipKey::artist_ids)
                    .unique(),
            ),
        )
        .into_partial_model::<ArtistReferenceRow>()
        .all(db)
        .await
        .db_context("load membership artists")?
        .into_iter()
        .map(|artist| (artist.id, SimpleArtist::from(artist)))
        .collect::<HashMap<_, _>>();

    let roles = load_roles(db, &artist_memberships).await?;
    let tenures = artist_memberships
        .load_many(artist_membership_tenure::Entity, db)
        .await
        .db_context("load artist membership tenures")?;

    for (row, tenures) in izip!(artist_memberships, tenures) {
        let membership = |artist_id| {
            let artist = membership_artists_by_id.get(&artist_id).expect(
                "both artists referenced by each membership should be loaded",
            );
            Membership {
                artist: artist.clone(),
                roles: roles.get(&row.id).cloned().unwrap_or_default(),
                tenure: tenures.iter().map(to_tenure).collect(),
            }
        };

        if let Some(groups) =
            by_artist.get_mut(&MembershipSide::Member.endpoint(row.member_id))
        {
            groups.push((row.group_position, membership(row.group_id)));
        }
        if let Some(members) =
            by_artist.get_mut(&MembershipSide::Group.endpoint(row.group_id))
        {
            members.push((row.member_position, membership(row.member_id)));
        }
    }

    Ok(by_artist
        .into_iter()
        .map(|(endpoint, mut rows)| {
            rows.sort_unstable_by_key(|(position, _)| *position);
            let memberships =
                rows.into_iter().map(|(_, membership)| membership).collect();
            (endpoint.artist_id, memberships)
        })
        .collect())
}
