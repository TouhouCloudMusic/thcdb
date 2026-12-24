use std::collections::HashSet;

use catalog_model::diagnostics::warn_invalid_ident;
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use entity::{credit_role, credit_role_inheritance};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt, MutationError};
use infra_error::BoxedError;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait,
    PaginatorTrait, QueryFilter, QuerySelect, Statement,
};
use sea_query::LockType;
use serde::{Deserialize, Serialize};
use sorted_vec::{Change, SortedVec};

use crate::mutation::{self, NewCreditRole};

#[derive(Serialize)]
pub struct EditData {
    name: String,
    short_description: String,
    description: String,
    super_roles: SortedVec<i32>,
}

impl EditData {
    pub fn super_role_ids(&self) -> HashSet<i32> {
        self.super_roles.iter().copied().collect()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    name: String,
    short_description: String,
    description: String,
    inherits: SortedVec<i32>,
}

impl Snapshot {
    #[infra_db::observe("credit_role.correction.snapshot")]
    pub async fn load(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<Self>, DatabaseError> {
        let Some(role) = credit_role::Entity::find_by_id(id).one(db).await?
        else {
            return Ok(None);
        };

        let inherits = credit_role_inheritance::Entity::find()
            .filter(credit_role_inheritance::Column::RoleId.eq(id))
            .all(db)
            .await?
            .into_iter()
            .map(|row| row.super_id)
            .collect();

        Ok(Some(Self::from_storage(role, inherits)))
    }

    fn from_storage(
        role: credit_role::Model,
        inherits: SortedVec<i32>,
    ) -> Self {
        warn_invalid_ident("credit_role", role.id, "name", &role.name);
        Self {
            name: role.name,
            short_description: role.short_description,
            description: role.description,
            inherits,
        }
    }

    pub fn into_edit_data(self) -> EditData {
        EditData {
            name: self.name,
            short_description: self.short_description,
            description: self.description,
            super_roles: self.inherits,
        }
    }
}

impl From<NewCreditRole> for Snapshot {
    fn from(
        NewCreditRole {
            name,
            short_description,
            description,
            super_roles,
        }: NewCreditRole,
    ) -> Self {
        Self {
            name: name.into(),
            short_description: short_description.unwrap_or_default(),
            description: description.unwrap_or_default(),
            inherits: SortedVec::from_unsorted(super_roles.unwrap_or_default()),
        }
    }
}

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewCreditRole,
) -> Result<Option<Snapshot>, MutationError> {
    if !credit_role::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check credit role correction target")?
    {
        return Ok(None);
    }

    input.validate()?;
    mutation::validate_references(db, &input).await?;
    Ok(Some(input.into()))
}

#[infra_db::observe("credit_role.correction.lock")]
async fn lock(
    tx: &DatabaseTransaction,
    id: i32,
) -> Result<bool, DatabaseError> {
    let locked = credit_role::Entity::find_by_id(id)
        .lock(LockType::NoKeyUpdate)
        .one(tx)
        .await?;
    Ok(locked.is_some())
}

#[infra_db::observe("credit_role.correction.write")]
async fn write_changes(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: Snapshot,
    proposed: Snapshot,
) -> Result<(), DatabaseError> {
    let mut role = credit_role::ActiveModel {
        id: Unchanged(id),
        ..Default::default()
    };
    if baseline.name != proposed.name {
        role.name = Set(proposed.name);
    }
    if baseline.short_description != proposed.short_description {
        role.short_description = Set(proposed.short_description);
    }
    if baseline.description != proposed.description {
        role.description = Set(proposed.description);
    }
    if role.is_changed() {
        role.update(tx).await?;
    }

    let mut removed = Vec::new();
    let mut added = Vec::new();
    for change in baseline.inherits.diff(&proposed.inherits) {
        match change {
            Change::Removed(&role) => removed.push(role),
            Change::Added(&role) => added.push(role),
        }
    }
    if !removed.is_empty() || !added.is_empty() {
        tx.execute(Statement::from_sql_and_values(
            tx.get_database_backend(),
            "WITH removed AS (
                DELETE FROM credit_role_inheritance
                WHERE role_id = $1 AND super_id = ANY($2::int[])
            )
            INSERT INTO credit_role_inheritance (role_id, super_id)
            SELECT $1, unnest($3::int[])",
            [id.into(), removed.into(), added.into()],
        ))
        .await?;
    }
    Ok(())
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, BoxedError> {
    infra_db::trace("credit_role.correction.apply", async {
        let (baseline, proposed) = decode_snapshots::<Snapshot>(
            &baseline_snapshot,
            proposed_snapshot,
        )?;

        if !lock(tx, id).await? {
            return Ok(ApplyOutcome::NotFound);
        }

        let Some(current) = Snapshot::load(tx, id).await? else {
            return Ok(ApplyOutcome::NotFound);
        };
        if !matches_baseline(current, &baseline_snapshot)? {
            return Ok(ApplyOutcome::Outdated);
        }

        write_changes(tx, id, baseline, proposed).await?;
        Ok(ApplyOutcome::Applied)
    })
    .await
}
