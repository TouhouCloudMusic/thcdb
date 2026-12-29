use artist_core::NewMembership;
use artist_core::membership::{
    MembershipAddition, MembershipChanges, MembershipEndpoint, MembershipKey,
    MembershipUpdate, Tenure,
};
use entity::{
    artist_membership, artist_membership_role, artist_membership_tenure,
};
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use itertools::Itertools;
use list_diff::ListDiff;
use sea_orm::ActiveValue::{NotSet, Set};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, IdenStatic, QueryFilter,
    QueryTrait, Statement, TryGetableMany,
};
use sea_query::{
    Alias, BinOper, CommonTableExpression, Condition, Expr, SimpleExpr,
};
use sorted_vec::Change;

use super::{MembershipColumns, membership_key};

pub(crate) async fn create(
    tx: &DatabaseTransaction,
    endpoint: MembershipEndpoint,
    memberships: &[NewMembership],
) -> Result<(), DatabaseFailure> {
    let rows = memberships
        .iter()
        .enumerate()
        .map(|(index, member)| MembershipAddition {
            index,
            artist_id: member.artist_id,
            roles: &member.roles,
            tenures: &member.tenure,
        })
        .collect();
    infra_db::trace("artist.create_memberships", async {
        let metadata = insert(tx, endpoint, rows).await?;
        Ok(metadata.persist(tx).await?)
    })
    .await
}

pub(crate) async fn apply(
    tx: &DatabaseTransaction,
    changes: MembershipChanges<'_>,
) -> Result<(), DatabaseFailure> {
    if !changes.removed.is_empty() {
        artist_membership::Entity::delete_many()
            .filter(keys_in(changes.removed))
            .exec(tx)
            .await?;
    }

    let mut metadata = MembershipMetadata::default();
    if let Some(list) = changes.list {
        // If a member removes the group from their profile, the remaining
        // members might occupy positions 0 and 2. Move the second member to 1
        // before appending a new member at 2.
        if list.target_order.len() > list.added.len() {
            reorder(tx, list.endpoint, list.target_order).await?;
        }
        if !list.added.is_empty() {
            metadata = insert(tx, list.endpoint, list.added).await?;
        }
    }

    if !changes.updated.is_empty() {
        let rows = artist_membership::Entity::find()
            .filter(keys_in(changes.updated.keys().copied()))
            .all(tx)
            .await?;
        for row in rows {
            let update = &changes.updated[&membership_key(&row)];
            metadata.apply_update(row.id, update)?;
        }
    }
    Ok(metadata.persist(tx).await?)
}

fn keys_in(keys: impl IntoIterator<Item = MembershipKey>) -> SimpleExpr {
    use artist_membership::Column;

    Expr::tuple([
        Expr::col(Column::MemberId).into(),
        Expr::col(Column::GroupId).into(),
    ])
    .in_tuples(keys.into_iter().map(|key| (key.member_id, key.group_id)))
}

async fn reorder(
    tx: &DatabaseTransaction,
    endpoint: MembershipEndpoint,
    peers: Vec<i32>,
) -> Result<(), DatabaseFailure> {
    let columns = MembershipColumns::from(endpoint.side);
    let sql = {
        // Both endpoints lock shared rows in ID order, regardless of display order.
        format!(
            "WITH moved AS (
                SELECT m.id, target.ordinality - 1 AS pos
                FROM artist_membership AS m
                JOIN unnest($2::int[]) WITH ORDINALITY AS target(peer, ordinality)
                    ON target.peer = m.{peer}
                WHERE m.{owner} = $1 AND m.{position} <> target.ordinality - 1
                ORDER BY m.id
                FOR NO KEY UPDATE OF m
            )
            UPDATE artist_membership AS m
            SET {position} = moved.pos
            FROM moved
            WHERE m.id = moved.id",
            owner = columns.owner.as_str(),
            peer = columns.peer.as_str(),
            position = columns.position.as_str(),
        )
    };
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        sql,
        [endpoint.artist_id.into(), peers.into()],
    ))
    .await?;
    Ok(())
}

async fn insert<'a>(
    db: &DatabaseTransaction,
    endpoint: MembershipEndpoint,
    members: Vec<MembershipAddition<'a>>,
) -> Result<MembershipMetadata<'a>, DatabaseFailure> {
    let (peers, positions) = members
        .iter()
        .map(|row| Ok((row.artist_id, i32::try_from(row.index)?)))
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;

    let columns = MembershipColumns::from(endpoint.side);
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
        [endpoint.artist_id.into(), peers.into(), positions.into()],
    );
    let ids =
        i32::find_by_statement::<artist_membership::PrimaryKey>(statement)
            .all(db)
            .await?;
    MembershipMetadata::from_inserted(ids, members)
}

#[derive(Default)]
struct MembershipMetadata<'a> {
    roles: Vec<artist_membership_role::Model>,
    removed_roles: Vec<(i32, i32)>,
    tenures: Vec<artist_membership_tenure::ActiveModel>,
    removed_tenures: Vec<(i32, &'a Tenure)>,
}

impl<'a> MembershipMetadata<'a> {
    fn from_inserted(
        ids: Vec<i32>,
        members: Vec<MembershipAddition<'a>>,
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

    fn apply_update(
        &mut self,
        id: i32,
        MembershipUpdate { before, after }: &MembershipUpdate<'a>,
    ) -> Result<(), DatabaseFailure> {
        let changes = ListDiff::by_value(&before.roles, &after.roles);
        for role in changes.changed() {
            self.roles.push(artist_membership_role::Model {
                membership_id: id,
                role_id: *role.value,
                position: i32::try_from(role.position)?,
            });
        }

        self.removed_roles
            .extend(changes.removed().map(|&role| (id, role)));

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

    async fn persist(self, tx: &DatabaseTransaction) -> Result<(), DbErr> {
        apply_role_changes(tx, self.removed_roles, self.roles).await?;
        apply_tenures(tx, self.removed_tenures, self.tenures).await
    }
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
