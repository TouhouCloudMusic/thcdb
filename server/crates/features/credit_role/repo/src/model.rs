use catalog_model::diagnostics::warn_invalid_ident;
use entity::credit_role::Model as DbCreditRole;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CreditRoleSummary {
    pub id: i32,
    pub name: String,
    pub short_description: String,
}

impl From<DbCreditRole> for CreditRoleSummary {
    fn from(role: DbCreditRole) -> Self {
        warn_invalid_ident("credit_role", role.id, "name", &role.name);
        Self {
            id: role.id,
            name: role.name,
            short_description: role.short_description,
        }
    }
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CreditRole {
    pub id: i32,
    pub name: String,
    pub short_description: String,
    pub description: String,
}

impl From<DbCreditRole> for CreditRole {
    fn from(role: DbCreditRole) -> Self {
        warn_invalid_ident("credit_role", role.id, "name", &role.name);
        Self {
            id: role.id,
            name: role.name,
            short_description: role.short_description,
            description: role.description,
        }
    }
}
