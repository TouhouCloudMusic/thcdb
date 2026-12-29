use catalog_model::input::Edit;
use domain::validation::ValidationError;
use entity::sea_orm_active_enums::TagType;
pub use input::{NewTag, NewTagRelation, NewTagRelations};
use serde::{Deserialize, Serialize};
use three_way::ThreeWay;

mod input;
#[cfg(test)]
mod tests;

#[derive(
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    macros::MergedFields,
    macros::MergeSnapshot,
    macros::Getters,
    bon::Builder,
)]
#[merge(base_name = Tag)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    name: String,
    #[getter(copy)]
    r#type: TagType,
    #[getter(deref)]
    short_description: String,
    #[getter(deref)]
    description: String,
    #[getter(deref)]
    alternative_names: Vec<String>,
    #[schema(value_type = Vec<NewTagRelation>)]
    #[merge(with = merge_relations)]
    #[getter(deref)]
    relations: NewTagRelations,
}

impl TryFrom<Edit<NewTag>> for Snapshot {
    type Error = ValidationError;

    fn try_from(Edit { id, input }: Edit<NewTag>) -> Result<Self, Self::Error> {
        if input.related_tag_ids().any(|related_id| related_id == id) {
            return Err(ValidationError::new(
                "Tag relation cannot target the same tag",
            ));
        }

        Ok(Self::builder()
            .name(input.name.into())
            .r#type(input.r#type)
            .short_description(input.short_description.unwrap_or_default())
            .description(input.description.unwrap_or_default())
            .alternative_names(
                input
                    .alternative_names
                    .unwrap_or_default()
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
            .relations(input.relations.unwrap_or_default())
            .build())
    }
}

impl Snapshot {
    pub fn related_tag_ids(&self) -> impl Iterator<Item = i32> {
        self.relations
            .iter()
            .map(|relation| relation.related_tag_id)
    }
}

fn merge_relations(
    versions: ThreeWay<&NewTagRelations>,
) -> Option<NewTagRelations> {
    versions
        .map(|relations| &relations[..])
        .merge_ordered_by_key(|relation| relation.related_tag_id)
        .map(|relations| {
            relations
                .try_into()
                .expect("merging by related tag preserves unique IDs")
        })
}
