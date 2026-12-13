use std::collections::HashMap;

use domain::credit_role::CreditRoleRef;
use entity::sea_orm_active_enums::ArtistType;
use entity::{
    artist, artist_link, artist_localized_name, artist_membership,
    artist_membership_role, artist_membership_tenure, credit_role, language,
};
use enumset::EnumSet;
use infra_db::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};
use infra_db::{DatabaseConnection, DatabaseTransaction};
use itertools::{Itertools, izip};
use sea_orm::{
    ColumnTrait, EntityTrait, LoaderTrait, QueryFilter, QueryOrder,
    QuerySelect, Select,
};
use sea_query::extension::postgres::PgBinOper;
use sea_query::{Cond, ExprTrait, Func, SimpleExpr, any};

use crate::model::membership::{MembershipEndpoint, MembershipKey};
use crate::model::{Artist, Membership, SimpleArtist, Tenure};
use crate::{ArtistReferenceRow, aliases};

async fn load_membership_roles(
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

async fn load_memberships(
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

    let ids = by_artist.keys().copied().map(MembershipEndpoint::artist_id);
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
                    .map(MembershipKey::from)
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

    let roles = load_membership_roles(db, &artist_memberships).await?;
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
                tenure: tenures.iter().map_into::<Tenure>().collect(),
            }
        };

        if let Some(groups) =
            by_artist.get_mut(&MembershipEndpoint::Member(row.member_id))
        {
            groups.push((row.group_position, membership(row.group_id)));
        }
        if let Some(members) =
            by_artist.get_mut(&MembershipEndpoint::Group(row.group_id))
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
            (endpoint.artist_id(), memberships)
        })
        .collect())
}

async fn load_aliases(
    db: &DatabaseTransaction,
    ids: &[i32],
) -> Result<HashMap<i32, Vec<SimpleArtist>>, DatabaseFailure> {
    let by_artist = aliases::load_ids_by_artist(db, ids)
        .await
        .db_context("load artist aliases")?;
    if by_artist.values().all(Vec::is_empty) {
        return Ok(HashMap::new());
    }

    let alias_ids = by_artist.values().flatten().copied().unique();
    let alias_artists_by_id = artist::Entity::find()
        .filter(artist::Column::Id.is_in(alias_ids))
        .into_partial_model::<ArtistReferenceRow>()
        .all(db)
        .await
        .db_context("load artist alias names")?
        .into_iter()
        .map(|artist| (artist.id, SimpleArtist::from(artist)))
        .collect::<HashMap<_, _>>();

    Ok(by_artist
        .into_iter()
        .map(|(owner, ids)| {
            let mut aliases = Vec::with_capacity(ids.len());
            for id in ids {
                let artist = alias_artists_by_id.get(&id).expect(
                    "each artist referenced by an alias should be loaded",
                );
                aliases.push(artist.clone());
            }
            (owner, aliases)
        })
        .collect())
}

#[infra_db::observe("artist.load_with_relations")]
async fn find_many_impl(
    select: Select<artist::Entity>,
    db: &DatabaseTransaction,
) -> Result<Vec<Artist>, DatabaseError> {
    let artists = select.all(db).await.db_context("load artists")?;

    if artists.is_empty() {
        return Ok(Vec::new());
    }
    let ids = artists.iter().map(|artist| artist.id).collect_vec();

    let mut aliases = load_aliases(db, &ids).await?;
    let mut profile_images =
        crate::list::load_profile_images(db, ids.iter().copied()).await?;
    let links = artists
        .load_many(
            artist_link::Entity::find()
                .order_by_asc(artist_link::Column::Position),
            db,
        )
        .await
        .db_context("load artist links")?;
    let localized_names = artists
        .load_many(artist_localized_name::Entity, db)
        .await
        .db_context("load artist localized names")?;

    let mut memberships = load_memberships(db, &artists).await?;

    let languages = language::Entity::find()
        .filter(
            language::Column::Id.is_in(
                localized_names
                    .iter()
                    .flatten()
                    .map(|name| name.language_id),
            ),
        )
        .all(db)
        .await
        .db_context("load artist localized name languages")?
        .into_iter()
        .map(|language| (language.id, language))
        .collect::<HashMap<_, _>>();

    Ok(izip!(artists, links, localized_names)
        .map(|(artist, links, names)| {
            let id = artist.id;
            Artist::from_storage(
                artist,
                aliases.remove(&id).unwrap_or_default(),
                links,
                names,
                &languages,
                memberships.remove(&id).unwrap_or_default(),
                profile_images.remove(&id),
            )
        })
        .collect())
}

fn common_filter(
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> SimpleExpr {
    Cond::all()
        .add_option(artist_types.map(|x| artist::Column::ArtistType.is_in(x)))
        .add_option(exclusion.and_then(|x| {
            if x.is_empty() {
                None
            } else {
                Some(artist::Column::Id.is_not_in(x))
            }
        }))
        .into()
}

#[infra_db::observe("artist.find_by_id")]
pub async fn find_one(
    db: &DatabaseConnection,
    id: i32,
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> Result<Option<Artist>, DatabaseError> {
    let select = artist::Entity::find()
        .filter(artist::Column::Id.eq(id))
        .filter(common_filter(artist_types, exclusion));

    let artists = db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?;
    Ok(artists.into_iter().next())
}

#[infra_db::observe("artist.find_by_keyword")]
pub async fn find_many(
    db: &DatabaseConnection,
    keyword: &str,
    artist_types: Option<EnumSet<ArtistType>>,
    exclusion: Option<Vec<i32>>,
) -> Result<Vec<Artist>, DatabaseError> {
    let search_term = Func::lower(keyword);

    let select = artist::Entity::find()
        .filter(
            Func::lower(artist::Column::Name.into_expr())
                .binary(PgBinOper::Similarity, search_term.clone()),
        )
        .filter(common_filter(artist_types, exclusion))
        .order_by_asc(
            Func::lower(artist::Column::Name.into_expr())
                .binary(PgBinOper::SimilarityDistance, search_term),
        );

    Ok(db
        .with_read_transaction(async |tx| find_many_impl(select, tx).await)
        .await?)
}
