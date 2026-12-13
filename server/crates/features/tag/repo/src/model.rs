use catalog_model::diagnostics::warn_invalid_ident;
use entity::sea_orm_active_enums::{TagRelationType, TagType};
use entity::{tag, tag_alternative_name};
use itertools::Itertools;
use serde::Serialize;
use utoipa::ToSchema;

#[serde_with::apply(
    Vec => #[serde(skip_serializing_if = "Vec::is_empty")]
)]
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Tag {
    pub id: i32,
    pub name: String,
    pub r#type: TagType,
    pub short_description: String,
    pub description: String,
    pub alt_names: Vec<AlternativeName>,
    pub relations: Vec<TagRelation>,
}

impl Tag {
    pub(super) fn from_storage(
        tag: tag::Model,
        alt_names: Vec<tag_alternative_name::Model>,
        relations: Vec<TagRelation>,
    ) -> Self {
        warn_invalid_ident("tag", tag.id, "name", &tag.name);
        let alt_names = alt_names
            .into_iter()
            .sorted_unstable_by_key(|row| row.position)
            .map(|row| {
                warn_invalid_ident(
                    "tag",
                    row.tag_id,
                    "alternative_names",
                    &row.name,
                );
                AlternativeName {
                    id: row.id,
                    name: row.name,
                }
            })
            .collect();

        Self {
            id: tag.id,
            name: tag.name,
            r#type: tag.r#type,
            short_description: tag.short_description,
            description: tag.description,
            alt_names,
            relations,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AlternativeName {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TagRef {
    pub id: i32,
    pub name: String,
    pub r#type: TagType,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TagRelation {
    pub tag: TagRef,
    pub r#type: TagRelationType,
}
