use domain::validation::ValidationError;
use entity::sea_orm_active_enums::TagType;
use serde::Deserialize;
use tag_repo::mutation::{NewTag, NewTagRelation};

use crate::features::correction::input::convert_list;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TagInput {
    name: String,
    r#type: TagType,
    short_description: Option<String>,
    description: Option<String>,
    alternative_names: Option<Vec<String>>,
    relations: Option<Vec<NewTagRelation>>,
}

impl TryFrom<TagInput> for NewTag {
    type Error = ValidationError;

    fn try_from(input: TagInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name.try_into()?,
            r#type: input.r#type,
            short_description: input.short_description,
            description: input.description,
            alternative_names: input
                .alternative_names
                .map(convert_list)
                .transpose()?,
            relations: input.relations.map(TryInto::try_into).transpose()?,
        })
    }
}
