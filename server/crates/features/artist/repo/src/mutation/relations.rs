use catalog_model::snapshot::LocalizedName;
use entity::enums::ArtistType;
use entity::{
    artist_membership, artist_membership_role, artist_membership_tenure,
};
use infra_db::error::DatabaseFailure;
use infra_db::{DatabaseTransaction, ListDiff};
use itertools::Itertools;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, IdenStatic, QueryFilter,
    QueryTrait, Statement, TryGetableMany,
};
use sea_query::{Alias, BinOper, CommonTableExpression, Condition, Expr};
use sorted_vec::Change;

use super::NewMembership;
use crate::model::membership::{Membership, MembershipEndpoint, Tenure};

pub(crate) async fn apply_link_changes(
    db: &impl ConnectionTrait,
    artist_id: i32,
    before: &[String],
    after: &[String],
) -> Result<(), DatabaseFailure> {
    let diff = ListDiff::by_key(before, after, String::as_str);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed = diff.removed.into_iter().cloned().collect_vec();

    let (urls, positions) = diff
        .changed
        .into_iter()
        .map(|edit| {
            Ok((
                after[edit.new_index].clone(),
                i32::try_from(edit.new_index)?,
            ))
        })
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;

    db.execute(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH removed AS (
            DELETE FROM artist_link WHERE artist_id = $1 AND url = ANY($2::text[])
        )
        INSERT INTO artist_link (artist_id, url, position)
        SELECT $1, url, position FROM unnest($3::text[], $4::int[]) AS links(url, position)
        ON CONFLICT (artist_id, url) DO UPDATE SET position = EXCLUDED.position",
        [artist_id.into(), removed.into(), urls.into(), positions.into()],
    )).await?;
    Ok(())
}

pub(crate) async fn apply_localized_name_changes<'a>(
    db: &impl ConnectionTrait,
    artist_id: i32,
    removed: Vec<&LocalizedName>,
    added: impl IntoIterator<Item = (i32, &'a str)> + Send,
) -> Result<(), DbErr> {
    let (removed_languages, removed_names): (Vec<_>, Vec<_>) = removed
        .into_iter()
        .map(|row| (row.language_id, row.name.clone()))
        .unzip();
    let (languages, names): (Vec<_>, Vec<_>) = added
        .into_iter()
        .map(|(language_id, name)| (language_id, name.to_owned()))
        .unzip();

    if removed_names.is_empty() && names.is_empty() {
        return Ok(());
    }

    db.execute(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH removed AS (
            DELETE FROM artist_localized_name AS n
            USING unnest($2::int[], $3::text[]) AS old(language_id, name)
            WHERE n.artist_id = $1 AND n.language_id = old.language_id AND n.name = old.name
        )
        INSERT INTO artist_localized_name (artist_id, language_id, name)
        SELECT $1, language_id, name FROM unnest($4::int[], $5::text[]) AS names(language_id, name)",
        [artist_id.into(), removed_languages.into(), removed_names.into(), languages.into(), names.into()],
    )).await?;
    Ok(())
}

pub(crate) struct MembershipColumns {
    pub owner: artist_membership::Column,
    pub peer: artist_membership::Column,
    pub position: artist_membership::Column,
    pub peer_position: artist_membership::Column,
}

impl MembershipEndpoint {
    pub(crate) const fn columns(self) -> MembershipColumns {
        use artist_membership::Column;

        match self {
            Self::Member(_) => MembershipColumns {
                owner: Column::MemberId,
                peer: Column::GroupId,
                position: Column::GroupPosition,
                peer_position: Column::MemberPosition,
            },
            Self::Group(_) => MembershipColumns {
                owner: Column::GroupId,
                peer: Column::MemberId,
                position: Column::MemberPosition,
                peer_position: Column::GroupPosition,
            },
        }
    }
}

pub(crate) struct MembershipRow<'a> {
    pub index: usize,
    pub artist_id: i32,
    pub roles: &'a [i32],
    pub tenures: &'a [Tenure],
}

const fn tenure_active_model(
    membership_id: i32,
    &Tenure {
        join_year,
        leave_year,
    }: &Tenure,
) -> artist_membership_tenure::ActiveModel {
    artist_membership_tenure::ActiveModel {
        id: NotSet,
        membership_id: Set(membership_id),
        join_year: Set(join_year),
        leave_year: Set(leave_year),
    }
}

async fn apply_role_changes(
    db: &DatabaseTransaction,
    removed: Vec<(i32, i32)>,
    roles: Vec<artist_membership_role::Model>,
) -> Result<(), DbErr> {
    if removed.is_empty() && roles.is_empty() {
        return Ok(());
    }

    let (removed_memberships, removed_roles): (Vec<_>, Vec<_>) =
        removed.into_iter().unzip();

    let (memberships, roles, positions): (Vec<_>, Vec<_>, Vec<_>) = roles
        .into_iter()
        .map(|row| (row.membership_id, row.role_id, row.position))
        .multiunzip();

    db.execute(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH removed AS (
            DELETE FROM artist_membership_role
            WHERE (membership_id, role_id) IN (SELECT * FROM unnest($1::int[], $2::int[]))
        )
        INSERT INTO artist_membership_role (membership_id, role_id, position)
        SELECT * FROM unnest($3::int[], $4::int[], $5::int[])
        ON CONFLICT (membership_id, role_id) DO UPDATE SET position = EXCLUDED.position",
        [removed_memberships.into(), removed_roles.into(), memberships.into(), roles.into(), positions.into()],
    )).await?;

    Ok(())
}

async fn apply_tenures(
    tx: &DatabaseTransaction,
    removed: Vec<(i32, &Tenure)>,
    added: Vec<artist_membership_tenure::ActiveModel>,
) -> Result<(), DbErr> {
    use artist_membership_tenure::{Column, Entity};

    let delete = if removed.is_empty() {
        None
    } else {
        let mut filter = Condition::any();
        for (id, tenure) in removed {
            let years = Expr::tuple([
                Expr::col(Column::JoinYear).into(),
                Expr::col(Column::LeaveYear).into(),
            ]);
            let values = Expr::tuple([
                Expr::value(tenure.join_year),
                Expr::value(tenure.leave_year),
            ]);
            filter = filter.add(Column::MembershipId.eq(id).and(
                years.binary(BinOper::Custom("IS NOT DISTINCT FROM"), values),
            ));
        }
        Some(Entity::delete_many().filter(filter).into_query())
    };

    let backend = tx.get_database_backend();
    let statement = if added.is_empty() {
        let Some(delete) = delete else {
            return Ok(());
        };
        backend.build(&delete)
    } else {
        let mut insert = Entity::insert_many(added).into_query();
        if let Some(delete) = delete {
            let mut removed = CommonTableExpression::new();
            removed.table_name(Alias::new("removed")).query(delete);
            insert.with_cte(removed);
        }
        backend.build(&insert)
    };
    tx.execute(statement).await?;
    Ok(())
}

pub(crate) struct MembershipUpdate<'a> {
    pub before: &'a Membership,
    pub after: &'a Membership,
}

#[derive(Default)]
pub(crate) struct MembershipMetadata<'a> {
    roles: Vec<artist_membership_role::Model>,
    removed_roles: Vec<(i32, i32)>,
    tenures: Vec<artist_membership_tenure::ActiveModel>,
    removed_tenures: Vec<(i32, &'a Tenure)>,
}

impl<'a> MembershipMetadata<'a> {
    fn from_inserted(
        ids: Vec<i32>,
        members: Vec<MembershipRow<'a>>,
    ) -> Result<Self, DatabaseFailure> {
        let mut metadata = Self::default();
        for (membership_id, member) in ids.into_iter().zip(members) {
            for (index, &role_id) in member.roles.iter().enumerate() {
                metadata.roles.push(artist_membership_role::Model {
                    membership_id,
                    role_id,
                    position: i32::try_from(index)?,
                });
            }
            metadata.tenures.extend(
                member
                    .tenures
                    .iter()
                    .map(|tenure| tenure_active_model(membership_id, tenure)),
            );
        }
        Ok(metadata)
    }

    pub(crate) fn apply_update(
        &mut self,
        id: i32,
        MembershipUpdate { before, after }: &MembershipUpdate<'a>,
    ) -> Result<(), DatabaseFailure> {
        let diff = ListDiff::by_key(&before.roles, &after.roles, |&role| role);
        for edit in diff.changed {
            self.roles.push(artist_membership_role::Model {
                membership_id: id,
                role_id: after.roles[edit.new_index],
                position: i32::try_from(edit.new_index)?,
            });
        }
        self.removed_roles
            .extend(diff.removed.into_iter().map(|&role| (id, role)));

        for change in before.tenures.diff(&after.tenures) {
            match change {
                Change::Removed(value) => {
                    self.removed_tenures.push((id, value));
                }
                Change::Added(value) => {
                    self.tenures.push(tenure_active_model(id, value));
                }
            }
        }
        Ok(())
    }

    pub(crate) async fn persist(
        self,
        tx: &DatabaseTransaction,
    ) -> Result<(), DbErr> {
        apply_role_changes(tx, self.removed_roles, self.roles).await?;
        apply_tenures(tx, self.removed_tenures, self.tenures).await
    }
}

pub(crate) async fn insert_memberships<'a>(
    db: &DatabaseTransaction,
    endpoint: MembershipEndpoint,
    members: Vec<MembershipRow<'a>>,
) -> Result<MembershipMetadata<'a>, DatabaseFailure> {
    if members.is_empty() {
        return Ok(MembershipMetadata::default());
    }

    let (peers, positions) = members
        .iter()
        .map(|row| Ok((row.artist_id, i32::try_from(row.index)?)))
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;

    let columns = endpoint.columns();
    // Deletions can leave gaps in the other artist's list.
    // Return IDs in input order to match them to roles and tenures.
    let sql = format!(
        "WITH inserted AS (
            INSERT INTO artist_membership ({owner}, {peer}, {position}, {peer_position})
            SELECT $1, target.artist_id, target.position, COALESCE(MAX(existing.{peer_position}) + 1, 0)
            FROM unnest($2::int[], $3::int[]) AS target(artist_id, position)
            LEFT JOIN artist_membership AS existing ON existing.{peer} = target.artist_id
            GROUP BY target.artist_id, target.position
            RETURNING id, {position}
        )
        SELECT id FROM inserted ORDER BY {position}",
        owner = columns.owner.as_str(),
        peer = columns.peer.as_str(),
        position = columns.position.as_str(),
        peer_position = columns.peer_position.as_str(),
    );
    let statement = Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        [endpoint.artist_id().into(), peers.into(), positions.into()],
    );
    let ids =
        i32::find_by_statement::<artist_membership::PrimaryKey>(statement)
            .all(db)
            .await?;
    MembershipMetadata::from_inserted(ids, members)
}

pub(super) async fn create_memberships(
    db: &DatabaseTransaction,
    id: i32,
    artist_type: ArtistType,
    members: &[NewMembership],
) -> Result<(), DatabaseFailure> {
    if members.is_empty() {
        return Ok(());
    }
    let endpoint = MembershipEndpoint::for_artist(id, artist_type)
        .expect("a validated artist with memberships should have a known type");
    let rows = members
        .iter()
        .enumerate()
        .map(
            |(
                index,
                NewMembership {
                    artist_id,
                    roles,
                    tenure,
                },
            )| MembershipRow {
                index,
                artist_id: *artist_id,
                roles,
                tenures: tenure,
            },
        )
        .collect();
    infra_db::trace("artist.create_memberships", async {
        let metadata = insert_memberships(db, endpoint, rows).await?;
        Ok(metadata.persist(db).await?)
    })
    .await
}
