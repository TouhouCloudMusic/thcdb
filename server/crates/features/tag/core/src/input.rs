use std::ops::Deref;

use catalog_model::input::EntityIdent;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::{TagRelationType, TagType};
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct NewTagRelation {
    pub related_tag_id: i32,
    pub r#type: TagRelationType,
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "Vec<NewTagRelation>")]
pub struct NewTagRelations(Vec<NewTagRelation>);

impl TryFrom<Vec<NewTagRelation>> for NewTagRelations {
    type Error = ValidationError;

    fn try_from(relations: Vec<NewTagRelation>) -> Result<Self, Self::Error> {
        if !relations.iter().map(|row| row.related_tag_id).all_unique() {
            return Err(ValidationError::new(
                "Each related tag can appear only once",
            ));
        }
        Ok(Self(relations))
    }
}

impl Deref for NewTagRelations {
    type Target = [NewTagRelation];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewTag {
    pub name: EntityIdent,
    pub r#type: TagType,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub alternative_names: Option<Vec<EntityIdent>>,
    #[schema(value_type = Option<Vec<NewTagRelation>>)]
    pub relations: Option<NewTagRelations>,
}

impl NewTag {
    pub fn related_tag_ids(&self) -> impl Iterator<Item = i32> {
        self.relations
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|relation| relation.related_tag_id)
    }
}
