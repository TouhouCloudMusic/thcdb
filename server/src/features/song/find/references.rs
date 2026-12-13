use std::collections::HashMap;

use catalog_model::read::LocalizedTitle;
use domain::language::Language;

use crate::infra::database::error::BrokenEntityReference;

pub struct LanguageReferences(pub HashMap<i32, Language>);

impl LanguageReferences {
    pub fn language(
        &self,
        language_id: i32,
    ) -> Result<Language, BrokenEntityReference> {
        self.0
            .get(&language_id)
            .cloned()
            .ok_or(BrokenEntityReference {
                entity: "language",
                id: language_id,
            })
    }

    pub fn localized_title(
        &self,
        language_id: i32,
        title: String,
    ) -> Result<LocalizedTitle, BrokenEntityReference> {
        Ok(LocalizedTitle {
            language: self.language(language_id)?,
            title,
        })
    }
}
