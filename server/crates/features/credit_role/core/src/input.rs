use catalog_model::input::EntityIdent;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewCreditRole {
    pub name: EntityIdent,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub super_roles: Option<Vec<i32>>,
}
