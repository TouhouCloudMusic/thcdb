use std::collections::HashSet;
use std::ops::Deref;

use derive_more::{Display, Into};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::validation::ValidationError;

#[derive(
    Clone,
    Debug,
    Deserialize,
    Display,
    Eq,
    Hash,
    Into,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    ToSchema,
)]
#[serde(try_from = "String")]
#[schema(value_type = String, description = "Text containing at least one non-whitespace character.")]
pub struct NonBlankString(String);

impl NonBlankString {
    pub(crate) fn new_unchecked(value: String) -> Self {
        Self(value)
    }
}

impl TryFrom<String> for NonBlankString {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.trim().is_empty() {
            return Err(ValidationError::new(
                "must contain a non-whitespace character",
            ));
        }
        Ok(Self(value))
    }
}

impl Deref for NonBlankString {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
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

#[derive(
    Clone, Debug, Default, Deserialize, Eq, Into, PartialEq, Serialize,
)]
#[serde(try_from = "Vec<String>")]
pub struct SearchTerms(Vec<String>);

impl TryFrom<Vec<String>> for SearchTerms {
    type Error = &'static str;

    fn try_from(terms: Vec<String>) -> Result<Self, Self::Error> {
        let mut seen = HashSet::new();
        let mut search_terms = Vec::new();
        for term in &terms {
            let term = term.trim();
            if term.is_empty() || term.contains('\0') {
                return Err(
                    "search terms must be non-blank and contain no NUL characters",
                );
            }
            if seen.insert(term) {
                search_terms.push(term.to_owned());
            }
        }

        Ok(Self(search_terms))
    }
}

impl Deref for SearchTerms {
    type Target = [String];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
