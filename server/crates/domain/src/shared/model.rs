use chrono::NaiveDate;
use derive_more::{Display, Into};
use entity::language::Model as DbLanguage;
use macros::AutoMapper;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

mod pub_use_below {}
pub use entity::sea_orm_active_enums::DatePrecision;
use libfp::Len;

use crate::constant::{ENTITY_IDENT_MAX_LEN, ENTITY_IDENT_MIN_LEN};
use crate::validation::{InvalidLen, LenCheck};

#[derive(Clone, Debug, Display, Deserialize, Eq, PartialEq, ToSchema)]
#[serde(try_from = "Url")]
#[schema(
    value_type = String,
    format = Uri,
    description = "An HTTP or HTTPS URL."
)]
pub struct HttpUrl(Url);

impl TryFrom<Url> for HttpUrl {
    type Error = &'static str;

    fn try_from(value: Url) -> Result<Self, Self::Error> {
        match value.scheme() {
            "http" | "https" => Ok(Self(value)),
            _ => Err("URL scheme must be http or https"),
        }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema,
)]
pub struct DateWithPrecision {
    pub value: NaiveDate,
    pub precision: DatePrecision,
}

impl DateWithPrecision {
    pub const fn destruct(self) -> (NaiveDate, DatePrecision) {
        (self.value, self.precision)
    }

    pub const fn from_option(
        value: Option<NaiveDate>,
        precision: DatePrecision,
    ) -> Option<Self> {
        match value {
            Some(value) => Some(Self { value, precision }),
            None => None,
        }
    }
}

impl From<(NaiveDate, DatePrecision)> for DateWithPrecision {
    fn from((value, precision): (NaiveDate, DatePrecision)) -> Self {
        Self { value, precision }
    }
}

#[derive(Debug, Clone, Display, Into, Deserialize, ToSchema)]
#[serde(try_from = "String")]
pub struct EntityIdent(String);

impl EntityIdent {
    pub fn try_new(val: impl Into<String>) -> Result<Self, InvalidLen<Self>> {
        Self::try_from(val.into())
    }
}

impl TryFrom<String> for EntityIdent {
    type Error = InvalidLen<Self>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self(value).len_check()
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

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, ToSchema)]
#[serde(try_from = "String")]
#[schema(value_type = String, pattern = "^.+$")]
pub struct NonEmptyString(String);

impl TryFrom<String> for NonEmptyString {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("must not be empty");
        }

        Ok(Self(value))
    }
}

impl NonEmptyString {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for NonEmptyString {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl AsRef<str> for NonEmptyString {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<NonEmptyString> for String {
    fn from(s: NonEmptyString) -> Self {
        s.0
    }
}

#[derive(AutoMapper, Clone, Debug, Eq, PartialEq, Serialize, ToSchema)]
#[mapper(from(DbLanguage))]
pub struct Language {
    pub id: i32,
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct LocalizedName {
    pub language: Language,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, ToSchema)]
pub struct NewLocalizedName {
    pub language_id: i32,
    pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, ToSchema)]
pub struct LocalizedTitle {
    pub language: Language,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, ToSchema, AutoMapper)]
#[mapper(from(entity::artist::Model))]
pub struct SimpleArtist {
    pub id: i32,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
pub struct SimpleLabel {
    pub id: i32,
    pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, ToSchema)]
pub struct SimpleEvent {
    pub id: i32,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, ToSchema)]
pub struct NewLocalizedTitle {
    pub language_id: i32,
    pub title: String,
}

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Location {
    pub country: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
}

impl Location {
    pub const fn is_empty(&self) -> bool {
        matches!(
            self,
            Self {
                country: None,
                province: None,
                city: None,
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::value::{Error, StrDeserializer};

    use super::EntityIdent;

    #[test]
    fn entity_names_and_titles_must_contain_1_to_128_utf16_code_units() {
        for (value, valid) in [
            (String::new(), false),
            ("曲".to_owned(), true),
            ("🎵".repeat(64), true),
            (format!("{}曲", "🎵".repeat(64)), false),
        ] {
            let input = StrDeserializer::<Error>::new(&value);
            assert_eq!(EntityIdent::deserialize(input).is_ok(), valid);
        }
    }
}
