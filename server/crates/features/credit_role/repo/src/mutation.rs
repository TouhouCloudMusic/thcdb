use std::collections::HashSet;

use catalog_model::input::EntityIdent;
use domain::validation::ValidationError;
use entity::{credit_role, credit_role_inheritance};
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, MutationError};
use infra_db::query::references_exist;
use sea_orm::ActiveValue::NotSet;
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, IntoActiveValue, Set,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewCreditRole {
    pub name: EntityIdent,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub super_roles: Option<Vec<i32>>,
}

impl NewCreditRole {
    pub fn validate(&self) -> Result<(), ValidationError> {
        let roles = self.super_roles.as_deref().unwrap_or_default();
        if roles.iter().collect::<HashSet<_>>().len() != roles.len() {
            return Err(ValidationError::new(
                "super_roles contains duplicate IDs",
            ));
        }
        Ok(())
    }
}

#[infra_db::observe("credit_role.insert_with_inheritance")]
async fn create_credit_role(
    data: &NewCreditRole,
    tx: &DatabaseTransaction,
) -> Result<credit_role::Model, DatabaseError> {
    let credit_role_model = credit_role::ActiveModel {
        id: NotSet,
        name: data.name.to_string().into_active_value(),
        short_description: data
            .short_description
            .clone()
            .unwrap_or_default()
            .into_active_value(),
        description: data
            .description
            .clone()
            .unwrap_or_default()
            .into_active_value(),
    };

    let credit_role = credit_role_model.insert(tx).await?;

    if let Some(super_roles) = &data.super_roles
        && !super_roles.is_empty()
    {
        let inheritance_models = super_roles.iter().map(|&super_id| {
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

pub(crate) async fn validate_references(
    db: &impl ConnectionTrait,
    input: &NewCreditRole,
) -> Result<(), MutationError> {
    infra_db::trace("credit_role.correction.validate_references", async {
        let roles = input.super_roles.iter().flatten().copied();
        if !references_exist(db, credit_role::Column::Id, roles).await? {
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
    data: &NewCreditRole,
) -> Result<i32, MutationError> {
    infra_db::trace("credit_role.create", async {
        data.validate()?;
        validate_references(tx, data).await?;
        Ok(create_credit_role(data, tx).await?.id)
    })
    .await
}
