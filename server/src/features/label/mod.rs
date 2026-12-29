mod http;
pub(crate) mod service;

pub mod find;

pub(crate) use http::LabelInput;
pub use http::router;

impl crate::features::correction::CorrectionEntity
    for label_repo::mutation::NewLabel
{
    fn entity_type() -> entity::enums::EntityType {
        entity::enums::EntityType::Label
    }
}
