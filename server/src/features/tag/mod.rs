mod http;
pub(crate) mod service;

pub mod find;

pub(crate) use http::TagInput;
pub use http::router;

impl crate::features::correction::CorrectionEntity
    for tag_repo::mutation::NewTag
{
    fn entity_type() -> entity::enums::EntityType {
        entity::enums::EntityType::Tag
    }
}
