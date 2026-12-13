pub(crate) mod membership;

use catalog_model::diagnostics::{warn_invalid_credit, warn_invalid_ident};
use domain::credit_role::CreditRoleRef;
use domain::date::DateWithPrecision;
use domain::pagination::Cursor;
use entity::enums::ReleaseType;
use macros::AutoMapper;
pub use membership::Tenure;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub use crate::read_model::{Artist, Membership};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, ToSchema, AutoMapper)]
#[mapper(from(entity::artist::Model))]
pub struct SimpleArtist {
    pub id: i32,
    pub name: String,
}

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct CreditedArtist {
    pub id: i32,
    pub name: String,
    pub credit_name: Option<String>,
    pub join_phrase: Option<String>,
}

impl CreditedArtist {
    pub(super) fn from_storage(
        id: i32,
        name: String,
        credit_name: Option<String>,
        join_phrase: Option<String>,
    ) -> Self {
        warn_invalid_ident("artist", id, "name", &name);
        warn_invalid_credit(id, credit_name.as_deref());

        Self {
            id,
            name,
            credit_name,
            join_phrase,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = Discography)]
pub struct ReleaseSummary {
    pub release_id: i32,
    pub title: String,
    pub cover_url: Option<String>,
    pub artist: Vec<CreditedArtist>,
    pub release_date: Option<DateWithPrecision>,
    pub release_type: ReleaseType,
}

pub type Discography = ReleaseSummary;
pub type Appearance = ReleaseSummary;

#[derive(Serialize, ToSchema)]
pub struct Credit {
    #[serde(flatten)]
    pub release: ReleaseSummary,
    pub roles: Vec<CreditRoleRef>,
}

pub struct AppearanceQuery {
    pub artist_id: i32,
    pub pagination: Cursor,
}

pub struct DiscographyQuery {
    pub artist_id: i32,
    pub release_type: ReleaseType,
    pub pagination: Cursor,
}

pub struct CreditQuery {
    pub artist_id: i32,
    pub cursor: Option<crate::credits::CreditsCursor>,
    pub limit: u8,
    pub scope: ArtistCreditScope,
    pub sort: ArtistCreditSort,
    pub role_id: Option<i32>,
}

pub struct ArtistCredits {
    pub release: Vec<Credit>,
    pub song: Vec<ArtistSongCredit>,
    pub next_cursor: Option<crate::credits::CreditsCursor>,
}

#[derive(Serialize, ToSchema)]
pub struct ArtistSongCredit {
    pub song_id: i32,
    pub title: String,
    pub roles: Vec<CreditRoleRef>,
    pub primary_release_id: Option<i32>,
    pub releases: Vec<ArtistSongCreditRelease>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Disc {
    #[schema(minimum = 1)]
    pub index: i32,
    pub name: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ArtistSongCreditRelease {
    pub release_id: i32,
    pub title: String,
    pub release_date: Option<DateWithPrecision>,
    pub track_number: Option<String>,
    pub disc: Option<Disc>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtistCreditScope {
    #[default]
    All,
    Release,
    Song,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtistCreditSort {
    #[default]
    Newest,
    Oldest,
}
