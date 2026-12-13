use credit_role_repo::mutation::NewCreditRole;
use domain::validation::ValidationError;

#[derive(serde::Deserialize)]
pub(super) struct CreditRoleInput {
    name: String,
    short_description: Option<String>,
    description: Option<String>,
    super_roles: Option<Vec<i32>>,
}

impl TryFrom<CreditRoleInput> for NewCreditRole {
    type Error = ValidationError;

    fn try_from(input: CreditRoleInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            short_description: input.short_description,
            description: input.description,
            super_roles: input.super_roles,
        })
    }
}
