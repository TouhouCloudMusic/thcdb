use std::collections::HashMap;

use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::read::LocalizedName;
use domain::credit_role::CreditRoleRef;
use domain::date::DateWithPrecision;
use domain::location::Location;
use entity::sea_orm_active_enums::ArtistType;
use entity::{artist, artist_alternative_name, artist_link, language};
use libfp::Empty;
use serde::Serialize;
use sorted_vec::SortedVec;
use utoipa::ToSchema;

use crate::model::{SimpleArtist, Tenure};

#[serde_with::apply(
    Vec       => #[serde(skip_serializing_if = "Vec::is_empty")],
    SortedVec => #[serde(skip_serializing_if = "<[_]>::is_empty")],
)]
#[derive(Serialize, ToSchema)]
pub struct Membership {
    pub artist: SimpleArtist,
    pub roles: Vec<CreditRoleRef>,
    #[schema(value_type = Vec<Tenure>)]
    pub tenure: SortedVec<Tenure>,
}

#[serde_with::apply(
    Vec      => #[serde(skip_serializing_if = "Vec::is_empty")],
    Option   => #[serde(skip_serializing_if = "Option::is_none")],
    Location => #[serde(skip_serializing_if = "Location::is_empty")],
)]
#[derive(Serialize, ToSchema)]
pub struct Artist {
    pub id: i32,
    pub name: String,
    pub artist_type: ArtistType,
    /// Aliases without own page
    pub text_aliases: Vec<String>,
    /// Birthday for individuals, founding date for groups
    pub start_date: Option<DateWithPrecision>,
    /// Death date for individuals, disbandment date for groups
    pub end_date: Option<DateWithPrecision>,

    /// Profile image of artist
    pub profile_image_url: Option<String>,

    /// Artists with their own page that are aliases of this artist
    pub aliases: Vec<SimpleArtist>,
    pub links: Vec<String>,
    pub localized_names: Vec<LocalizedName>,

    pub start_location: Location,
    pub current_location: Location,

    /// The groups an individual belongs to or the members of a group.
    pub memberships: Vec<Membership>,
}

pub(crate) fn split_alternative_names(
    names: Vec<artist_alternative_name::Model>,
) -> (Vec<String>, Vec<catalog_model::value::LocalizedName>) {
    let mut aliases = Vec::new();
    let mut localized = Vec::new();
    for row in names {
        if let Some(language_id) = row.language_id {
            warn_invalid_ident(
                "artist",
                row.artist_id,
                "localized_names",
                &row.name,
            );
            localized.push(catalog_model::value::LocalizedName {
                language_id,
                name: row.name,
            });
        } else {
            warn_invalid_ident(
                "artist",
                row.artist_id,
                "text_alias",
                &row.name,
            );
            aliases.push(row.name);
        }
    }
    (aliases, localized)
}

impl Artist {
    pub(super) fn from_storage(
        artist: artist::Model,
        aliases: Vec<SimpleArtist>,
        links: Vec<artist_link::Model>,
        names: Vec<artist_alternative_name::Model>,
        languages: &HashMap<i32, language::Model>,
        memberships: Vec<Membership>,
        profile_image_url: Option<String>,
    ) -> Self {
        warn_invalid_ident("artist", artist.id, "name", &artist.name);
        let (text_aliases, localized_names) = split_alternative_names(names);

        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("artist", artist.id, index, &link.url);
                link.url
            })
            .collect();

        let localized_names = localized_names
            .into_iter()
            .map(|name| {
                let language = languages.get(&name.language_id)
                    .expect("each language referenced by a localized artist name should be loaded");
                LocalizedName {
                    name: name.name,
                    language: language.clone().into(),
                }
            })
            .collect();

        Self {
            id: artist.id,
            name: artist.name,
            artist_type: artist.artist_type,
            text_aliases,
            start_date: artist
                .start_date
                .zip(artist.start_date_precision)
                .map(Into::into),
            end_date: artist
                .end_date
                .zip(artist.end_date_precision)
                .map(Into::into),
            aliases,
            links,
            localized_names,
            start_location: Location::new_unchecked(
                artist.start_location_country,
                artist.start_location_province,
                artist.start_location_city,
            ),
            current_location: Location::new_unchecked(
                artist.current_location_country,
                artist.current_location_province,
                artist.current_location_city,
            ),
            memberships,
            profile_image_url,
        }
    }
}
