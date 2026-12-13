use std::collections::{HashMap, HashSet};

use entity::artist_alias::{Column, Entity};
use infra_db::DatabaseTransaction;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, Statement,
};
use sea_query::any;

pub(super) async fn load_ids_by_artist(
    db: &impl ConnectionTrait,
    ids: &[i32],
) -> Result<HashMap<i32, Vec<i32>>, DbErr> {
    let rows = Entity::find()
        .filter(any![
            Column::FirstId.is_in(ids.iter().copied()),
            Column::SecondId.is_in(ids.iter().copied()),
        ])
        .all(db)
        .await?;

    let mut by_artist = ids
        .iter()
        .map(|&id| (id, Vec::new()))
        .collect::<HashMap<_, _>>();

    for row in rows {
        if let Some(entries) = by_artist.get_mut(&row.first_id) {
            entries.push((row.first_position, row.second_id));
        }
        if let Some(entries) = by_artist.get_mut(&row.second_id) {
            entries.push((row.second_position, row.first_id));
        }
    }

    Ok(by_artist
        .into_iter()
        .map(|(id, mut entries)| {
            entries.sort_unstable_by_key(|(position, _)| *position);
            let aliases = entries.into_iter().map(|(_, alias)| alias).collect();
            (id, aliases)
        })
        .collect())
}

pub(super) struct AliasChanges<'a> {
    target_order: &'a [i32],
    added: Vec<i32>,
    removed: Vec<i32>,
}

impl<'a> AliasChanges<'a> {
    pub(super) fn between(before: &[i32], after: &'a [i32]) -> Option<Self> {
        if before == after {
            return None;
        }

        let mut removed = before.iter().copied().collect::<HashSet<_>>();
        let added = after
            .iter()
            .copied()
            .filter(|alias| !removed.remove(alias))
            .collect();

        Some(Self {
            target_order: after,
            added,
            removed: removed.into_iter().collect(),
        })
    }

    pub(super) fn affected_artists(&self) -> impl Iterator<Item = i32> {
        self.added.iter().chain(&self.removed).copied()
    }

    async fn reorder(
        &self,
        tx: &DatabaseTransaction,
        id: i32,
    ) -> Result<(), DbErr> {
        tx.execute(Statement::from_sql_and_values(
            tx.get_database_backend(),
            "WITH moved AS (
                SELECT a.first_id, a.second_id, target.idx - 1 AS position
                FROM generate_subscripts($2::int[], 1) AS target(idx)
                JOIN artist_alias a ON a.first_id = LEAST($1, $2[target.idx])
                                   AND a.second_id = GREATEST($1, $2[target.idx])
                WHERE CASE WHEN a.first_id = $1 THEN a.first_position
                           ELSE a.second_position END <> target.idx - 1
                -- Both endpoints can reorder shared rows. Lock them in primary key order.
                ORDER BY a.first_id, a.second_id
                FOR NO KEY UPDATE OF a
            )
            UPDATE artist_alias a
            SET first_position = CASE WHEN a.first_id = $1 THEN moved.position ELSE a.first_position END,
                second_position = CASE WHEN a.second_id = $1 THEN moved.position ELSE a.second_position END
            FROM moved
            WHERE a.first_id = moved.first_id AND a.second_id = moved.second_id",
            [id.into(), self.target_order.to_vec().into()],
        ))
        .await?;
        Ok(())
    }

    async fn apply_links(
        self,
        tx: &DatabaseTransaction,
        id: i32,
    ) -> Result<(), DbErr> {
        tx.execute(Statement::from_sql_and_values(
            tx.get_database_backend(),
            "WITH removed AS (
                DELETE FROM artist_alias
                WHERE (first_id = $1 AND second_id = ANY($2::int[]))
                   OR (second_id = $1 AND first_id = ANY($2::int[]))
            ), peer_positions AS (
                SELECT first_id AS alias_id, first_position AS position
                FROM artist_alias WHERE first_id = ANY($3::int[])
                UNION ALL
                SELECT second_id, second_position
                FROM artist_alias WHERE second_id = ANY($3::int[])
            ), added AS (
                SELECT alias_id, ordinality - 1 AS position,
                       -- Deletions can leave gaps, so append after the peer's last position.
                       COALESCE(MAX(peer.position) + 1, 0) AS peer_position
                FROM unnest($4::int[]) WITH ORDINALITY AS target(alias_id, ordinality)
                LEFT JOIN peer_positions peer USING (alias_id)
                WHERE alias_id = ANY($3::int[])
                GROUP BY alias_id, ordinality
            )
            INSERT INTO artist_alias (first_id, second_id, first_position, second_position)
            SELECT LEAST($1, alias_id), GREATEST($1, alias_id),
                   CASE WHEN $1 < alias_id THEN position ELSE peer_position END,
                   CASE WHEN $1 < alias_id THEN peer_position ELSE position END
            FROM added",
            [id.into(), self.removed.into(), self.added.into(), self.target_order.to_vec().into()],
        ))
        .await?;
        Ok(())
    }

    pub(super) async fn apply(
        self,
        tx: &DatabaseTransaction,
        id: i32,
    ) -> Result<(), DbErr> {
        if self.target_order.len() > self.added.len() {
            self.reorder(tx, id).await?;
        }
        if self.added.is_empty() && self.removed.is_empty() {
            return Ok(());
        }
        self.apply_links(tx, id).await
    }
}
