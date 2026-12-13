use std::collections::HashMap;
use std::sync::OnceLock;

use domain::language::Language;
use entity::language;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait};

pub struct LanguageCache {
    inner: OnceLock<HashMap<i32, Language>>,
}

pub static LANGUAGE_CACHE: LanguageCache = LanguageCache::new();
pub type LanguageCacheMap = HashMap<i32, Language>;

impl LanguageCache {
    pub const fn new() -> Self {
        Self {
            inner: OnceLock::new(),
        }
    }

    pub async fn get_or_init(
        &self,
        conn: &impl ConnectionTrait,
    ) -> Result<&HashMap<i32, Language>, DbErr> {
        infra_db::trace("language.load_cache", async {
            if let Some(langs) = self.inner.get() {
                Ok(langs)
            } else {
                let langs = language::Entity::find().all(conn).await?;
                let langs = langs
                    .into_iter()
                    .map(|l| {
                        (
                            l.id,
                            Language {
                                id: l.id,
                                name: l.name,
                                code: l.code,
                            },
                        )
                    })
                    .collect();
                Ok(self.inner.get_or_init(|| langs))
            }
        })
        .await
    }
}
