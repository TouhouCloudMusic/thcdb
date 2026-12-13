use entity::language::Model as DbLanguage;
use macros::AutoMapper;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(AutoMapper, Clone, Debug, Eq, PartialEq, Serialize, ToSchema)]
#[mapper(from(DbLanguage))]
pub struct Language {
    pub id: i32,
    pub code: String,
    pub name: String,
}
