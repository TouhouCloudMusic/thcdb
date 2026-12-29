use serde::{Deserialize, Serialize};

use crate::{diagnostics, input};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema,
)]
#[schema(as = RawArtistCredit)]
pub struct ArtistCredit {
    pub artist_id: i32,
    pub credit_name: Option<String>,
    pub join_phrase: Option<String>,
}

impl ArtistCredit {
    pub fn from_storage(
        artist_id: i32,
        credit_name: Option<String>,
        join_phrase: Option<String>,
    ) -> Self {
        diagnostics::warn_invalid_credit(artist_id, credit_name.as_deref());
        Self {
            artist_id,
            credit_name,
            join_phrase,
        }
    }
}

impl From<input::ArtistCredit> for ArtistCredit {
    fn from(credit: input::ArtistCredit) -> Self {
        Self {
            artist_id: credit.artist_id,
            credit_name: credit.credit_name.map(String::from),
            join_phrase: credit.join_phrase,
        }
    }
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[schema(as = RawLocalizedName)]
pub struct LocalizedName {
    pub language_id: i32,
    pub name: String,
}

impl From<input::NewLocalizedName> for LocalizedName {
    fn from(value: input::NewLocalizedName) -> Self {
        Self {
            language_id: value.language_id,
            name: value.name.into(),
        }
    }
}

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[schema(as = RawLocalizedTitle)]
pub struct LocalizedTitle {
    pub language_id: i32,
    pub title: String,
}
