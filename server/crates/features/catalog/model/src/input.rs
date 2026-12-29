use std::collections::HashSet;
use std::ops::Deref;

use constants::{ENTITY_IDENT_MAX_LEN, ENTITY_IDENT_MIN_LEN};
use derive_more::Display;
use domain::text::NonBlankString;
use domain::url::HttpUrl;
use domain::validation::{LenCheck, ValidationError};
use libfp::Len;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub struct Edit<T> {
    pub id: i32,
    pub input: T,
}

#[derive(
    Debug,
    Clone,
    Display,
    Deserialize,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    ToSchema,
)]
#[serde(try_from = "String")]
#[schema(value_type = String, description = "Nonblank name or title of at most 128 UTF-16 code units.")]
pub struct EntityIdent(NonBlankString);

impl From<EntityIdent> for String {
    fn from(value: EntityIdent) -> Self {
        value.0.into()
    }
}

impl EntityIdent {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn try_new(val: impl Into<String>) -> Result<Self, ValidationError> {
        Self::try_from(val.into())
    }
}

impl Deref for EntityIdent {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl TryFrom<String> for EntityIdent {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self(value.try_into()?)
            .len_check()
            .map_err(|err| ValidationError::new(err.to_string()))
    }
}

impl Len for EntityIdent {
    type Unit = usize;

    fn len(&self) -> Self::Unit {
        self.0.encode_utf16().count()
    }
}

impl LenCheck for EntityIdent {
    const MIN: Self::Unit = ENTITY_IDENT_MIN_LEN;
    const MAX: Self::Unit = ENTITY_IDENT_MAX_LEN;
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema,
)]
#[serde(from = "Vec<HttpUrl>")]
#[schema(value_type = Vec<HttpUrl>)]
pub struct Links(Vec<String>);

impl From<Vec<HttpUrl>> for Links {
    fn from(values: Vec<HttpUrl>) -> Self {
        values.into_iter().collect()
    }
}

impl From<Links> for Vec<String> {
    fn from(links: Links) -> Self {
        links.0
    }
}

impl FromIterator<HttpUrl> for Links {
    fn from_iter<I: IntoIterator<Item = HttpUrl>>(iter: I) -> Self {
        let mut seen = HashSet::new();
        Self(
            iter.into_iter()
                .map(String::from)
                .filter(|url| seen.insert(url.clone()))
                .collect(),
        )
    }
}

impl Deref for Links {
    type Target = [String];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ArtistCredit {
    pub artist_id: i32,
    pub credit_name: Option<NonBlankString>,
    pub join_phrase: Option<String>,
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Deserialize,
    Serialize,
    ToSchema,
)]
pub struct NewLocalizedName {
    pub language_id: i32,
    pub name: EntityIdent,
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::value::{Error, StrDeserializer};

    use super::EntityIdent;

    #[test]
    fn entity_names_and_titles_must_be_nonblank_and_fit_128_utf16_code_units() {
        for (value, valid) in [
            (String::new(), false),
            (" \u{0085}\u{3000}".to_owned(), false),
            ("曲".to_owned(), true),
            ("🎵".repeat(64), true),
            (format!("{}曲", "🎵".repeat(64)), false),
        ] {
            let input = StrDeserializer::<Error>::new(&value);
            assert_eq!(EntityIdent::deserialize(input).is_ok(), valid);
        }
    }
}
