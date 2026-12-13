use std::collections::HashMap;

use domain::validation::ValidationError;
use entity::artist_membership;
use entity::enums::ArtistType;
use infra_db::DatabaseTransaction;
use infra_db::error::DatabaseFailure;
use sea_orm::{
    ConnectionTrait, EntityTrait, IdenStatic, QueryFilter, Statement,
};
use sea_query::{Expr, SimpleExpr};
use serde::Serialize;
use utoipa::ToSchema;

use super::Snapshot;
use crate::model::membership::{MembershipEndpoint, MembershipKey};
use crate::mutation::relations::{
    MembershipRow, MembershipUpdate, insert_memberships,
};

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
    let columns = endpoint.columns();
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
        [endpoint.artist_id().into(), peers.into()],
    ))
    .await?;
    Ok(())
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, Serialize, ToSchema,
)]
#[serde(tag = "reason")]
pub enum InvalidMembershipReference {
    #[display("Artist #{artist_id} no longer exists")]
    Missing { artist_id: i32 },
    #[display("Artist #{artist_id} has type {actual:?}, expected {expected:?}")]
    TypeMismatch {
        artist_id: i32,
        expected: ArtistType,
        actual: ArtistType,
    },
}

struct MembershipEdits<'a> {
    endpoint: MembershipEndpoint,
    target_order: Option<Vec<i32>>,
    updated: HashMap<MembershipKey, MembershipUpdate<'a>>,
    added: Vec<MembershipRow<'a>>,
}

impl MembershipEdits<'_> {
    fn added_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.added.iter().map(|row| row.artist_id)
    }
}

#[derive(Default)]
pub(super) struct MembershipChanges<'a> {
    removed: Vec<MembershipKey>,
    edits: Option<MembershipEdits<'a>>,
}

impl<'a> MembershipChanges<'a> {
    pub(super) fn between(
        id: i32,
        baseline: &'a Snapshot,
        proposed: &'a Snapshot,
    ) -> Result<Self, ValidationError> {
        let before = &baseline.memberships;
        let after = &proposed.memberships;

        baseline.validate_baseline(id)?;

        if before == after && baseline.artist_type == proposed.artist_type {
            return Ok(Self::default());
        }

        if after.is_empty() {
            return Ok(Self {
                removed: before.iter().map(|row| row.key).collect(),
                edits: None,
            });
        }

        let endpoint = MembershipEndpoint::try_new(id, proposed.artist_type)?;
        let artist_ids = after
            .iter()
            .map(|row| row.key.other_artist_id(endpoint))
            .collect::<Result<Vec<_>, _>>()?;

        let mut unmatched = before
            .iter()
            .map(|old| (old.key, old))
            .collect::<HashMap<_, _>>();
        let mut added = Vec::new();
        let mut updated = HashMap::new();

        for (index, (new, &artist_id)) in
            after.iter().zip(&artist_ids).enumerate()
        {
            let Some(old) = unmatched.remove(&new.key) else {
                added.push(MembershipRow {
                    index,
                    artist_id,
                    roles: &new.roles,
                    tenures: &new.tenures,
                });
                continue;
            };

            if old != new {
                updated.insert(
                    new.key,
                    MembershipUpdate {
                        before: old,
                        after: new,
                    },
                );
            }
        }

        let previous = before.iter().map(|old| old.key);
        let current = after.iter().map(|new| new.key);
        let target_order = previous.ne(current).then_some(artist_ids);

        Ok(Self {
            removed: unmatched.into_keys().collect(),
            edits: Some(MembershipEdits {
                endpoint,
                target_order,
                updated,
                added,
            }),
        })
    }

    pub(super) fn added_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.edits
            .iter()
            .flat_map(MembershipEdits::added_artist_ids)
    }

    pub(super) fn invalid_references(
        &self,
        artist_types: &HashMap<i32, ArtistType>,
    ) -> impl Iterator<Item = InvalidMembershipReference> {
        self.edits.iter().flat_map(move |edits| {
            let expected = edits.endpoint.expected_peer_type();
            edits.added_artist_ids().filter_map(move |artist_id| {
                match artist_types.get(&artist_id) {
                    None => {
                        Some(InvalidMembershipReference::Missing { artist_id })
                    }
                    Some(&actual) => (actual != expected).then_some(
                        InvalidMembershipReference::TypeMismatch {
                            artist_id,
                            expected,
                            actual,
                        },
                    ),
                }
            })
        })
    }

    pub(super) fn affected_artists(&self) -> impl Iterator<Item = i32> {
        let updated = self.edits.iter().flat_map(|edits| edits.updated.keys());
        self.removed
            .iter()
            .chain(updated)
            .copied()
            .flat_map(MembershipKey::artist_ids)
            .chain(self.added_artist_ids())
    }

    pub(super) async fn apply(
        self,
        tx: &DatabaseTransaction,
    ) -> Result<(), DatabaseFailure> {
        if !self.removed.is_empty() {
            artist_membership::Entity::delete_many()
                .filter(keys_in(self.removed))
                .exec(tx)
                .await?;
        }

        let Some(edits) = self.edits else {
            return Ok(());
        };
        if let Some(order) = edits.target_order {
            reorder(tx, edits.endpoint, order).await?;
        }

        let mut metadata =
            insert_memberships(tx, edits.endpoint, edits.added).await?;
        if !edits.updated.is_empty() {
            let rows = artist_membership::Entity::find()
                .filter(keys_in(edits.updated.keys().copied()))
                .all(tx)
                .await?;
            for row in rows {
                let update = &edits.updated[&MembershipKey::from(&row)];
                metadata.apply_update(row.id, update)?;
            }
        }
        Ok(metadata.persist(tx).await?)
    }
}
