pub use credit_role_core::NewCreditRole;
use credit_role_core::Snapshot;
use domain::validation::ValidationError;
use entity::{credit_role, credit_role_inheritance};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, MutationError};
use infra_db::query::references_exist;
use sea_orm::ActiveValue::NotSet;
use sea_orm::{ActiveModelTrait, ConnectionTrait, EntityTrait, Set};

#[infra_db::observe("credit_role.insert_with_inheritance")]
async fn create_credit_role(
    snapshot: &Snapshot,
    tx: &DatabaseTransaction,
) -> Result<credit_role::Model, DatabaseError> {
    let credit_role = credit_role::ActiveModel {
        id: NotSet,
        name: Set(snapshot.name().to_owned()),
        short_description: Set(snapshot.short_description().to_owned()),
        description: Set(snapshot.description().to_owned()),
    }
    .insert(tx)
    .await?;

    if !snapshot.inherits().is_empty() {
        let inheritance_models = snapshot.super_role_ids().map(|super_id| {
            credit_role_inheritance::ActiveModel {
                role_id: Set(credit_role.id),
                super_id: Set(super_id),
            }
        });

        credit_role_inheritance::Entity::insert_many(inheritance_models)
            .exec(tx)
            .await?;
    }

    Ok(credit_role)
}

pub async fn validate_references(
    db: &impl ConnectionTrait,
    snapshot: &Snapshot,
) -> Result<(), MutationError> {
    infra_db::trace("credit_role.correction.validate_references", async {
        if !references_exist(
            db,
            credit_role::Column::Id,
            snapshot.super_role_ids(),
        )
        .await?
        {
            return Err(ValidationError::new(
                "super_roles references a credit role that does not exist",
            )
            .into());
        }
        Ok(())
    })
    .await
}

/// Inserts the current credit role in the caller's transaction.
pub async fn create(
    tx: &DatabaseTransaction,
    data: NewCreditRole,
) -> Result<i32, MutationError> {
    infra_db::trace("credit_role.create", async {
        let snapshot = data.try_into()?;
        validate_references(tx, &snapshot).await?;
        Ok(create_credit_role(&snapshot, tx).await?.id)
    })
    .await
}
