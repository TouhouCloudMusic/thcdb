use std::collections::HashSet;

use catalog_model::diagnostics::{warn_invalid_ident, warn_invalid_link};
use catalog_model::snapshot::LocalizedName;
use domain::date::DateWithPrecision;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use entity::{artist, artist_link, artist_localized_name};
use libfp::EmptyExt;
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;

use crate::model::membership::{Membership, MembershipEndpoint, MembershipKey};
use crate::mutation::{NewArtist, NewMembership};

#[derive(Serialize)]
pub struct EditData {
    name: String,
    artist_type: ArtistType,
    aliases: Vec<i32>,
    text_aliases: Vec<String>,
    start_date: Option<DateWithPrecision>,
    end_date: Option<DateWithPrecision>,
    links: Vec<String>,
    localized_names: SortedSet<LocalizedName>,
    start_location: Option<Location>,
    current_location: Option<Location>,
    memberships: Vec<NewMembership>,
}

impl EditData {
    pub fn artist_ids(&self) -> HashSet<i32> {
        self.aliases
            .iter()
            .copied()
            .chain(
                self.memberships
                    .iter()
                    .map(|membership| membership.artist_id),
            )
            .collect()
    }

    pub fn role_ids(&self) -> HashSet<i32> {
        self.memberships
            .iter()
            .flat_map(|membership| membership.roles.iter().copied())
            .collect()
    }

    pub fn language_ids(&self) -> HashSet<i32> {
        self.localized_names
            .iter()
            .map(|name| name.language_id)
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub(super) name: String,
    pub(super) artist_type: ArtistType,
    pub(super) text_alias: Vec<String>,
    pub(super) start_date: Option<DateWithPrecision>,
    pub(super) end_date: Option<DateWithPrecision>,
    pub(super) start_location: Option<Location>,
    pub(super) current_location: Option<Location>,
    pub(super) aliases: Vec<i32>,
    pub(super) links: Vec<String>,
    pub(super) localized_names: SortedSet<LocalizedName>,
    pub(super) memberships: Vec<Membership>,
}

impl Snapshot {
    pub(super) fn from_storage(
        row: artist::Model,
        aliases: Vec<i32>,
        links: Vec<artist_link::Model>,
        localized_names: Vec<artist_localized_name::Model>,
        memberships: Vec<Membership>,
    ) -> Self {
        let id = row.id;
        warn_invalid_ident("artist", id, "name", &row.name);
        for alias in row.text_alias.iter().flatten() {
            warn_invalid_ident("artist", id, "text_alias", alias);
        }

        let links = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                warn_invalid_link("artist", id, index, &link.url);
                link.url
            })
            .collect();

        let localized_names = localized_names
            .into_iter()
            .map(|row| {
                warn_invalid_ident("artist", id, "localized_names", &row.name);
                LocalizedName {
                    language_id: row.language_id,
                    name: row.name,
                }
            })
            .collect();

        Self {
            name: row.name,
            artist_type: row.artist_type,
            text_alias: row.text_alias.unwrap_or_default(),
            start_date: row
                .start_date
                .zip(row.start_date_precision)
                .map(Into::into),
            end_date: row.end_date.zip(row.end_date_precision).map(Into::into),
            start_location: Location::new_unchecked(
                row.start_location_country,
                row.start_location_province,
                row.start_location_city,
            )
            .into_option(),
            current_location: Location::new_unchecked(
                row.current_location_country,
                row.current_location_province,
                row.current_location_city,
            )
            .into_option(),
            aliases,
            links,
            localized_names,
            memberships,
        }
    }

    pub fn validate_baseline(&self, id: i32) -> Result<(), ValidationError> {
        if self.memberships.is_empty() {
            return Ok(());
        }
        let endpoint = MembershipEndpoint::try_new(id, self.artist_type)?;
        for membership in &self.memberships {
            membership.key.other_artist_id(endpoint)?;
        }
        Ok(())
    }

    pub(super) fn try_new(
        id: i32,
        NewArtist {
            name,
            artist_type,
            start_date,
            end_date,
            start_location,
            current_location,
            aliases,
            links,
            localized_names,
            memberships,
            text_aliases,
        }: NewArtist,
    ) -> Result<Self, ValidationError> {
        let memberships = memberships.unwrap_or_default();
        let memberships = if memberships.is_empty() {
            Vec::new()
        } else {
            let endpoint = MembershipEndpoint::try_new(id, artist_type)?;
            memberships
                .into_iter()
                .map(|membership| Membership {
                    key: MembershipKey::new(endpoint, membership.artist_id),
                    roles: membership.roles,
                    tenures: SortedSet::from_unsorted(membership.tenure),
                })
                .collect()
        };
        Ok(Self {
            name: name.into(),
            artist_type,
            text_alias: text_aliases
                .unwrap_or_default()
                .into_iter()
                .map(String::from)
                .collect(),
            start_date,
            end_date,
            start_location: start_location.and_then(Location::into_option),
            current_location: current_location.and_then(Location::into_option),
            aliases: aliases.unwrap_or_default(),
            links: links.unwrap_or_default().into(),
            localized_names: localized_names
                .unwrap_or_default()
                .into_iter()
                .map(LocalizedName::from)
                .collect(),
            memberships,
        })
    }

    pub fn into_edit_data(self, id: i32) -> Result<EditData, ValidationError> {
        let memberships = if self.memberships.is_empty() {
            Vec::new()
        } else {
            let endpoint = MembershipEndpoint::try_new(id, self.artist_type)?;
            self.memberships
                .into_iter()
                .map(|membership| {
                    let artist_id = membership.key.other_artist_id(endpoint)?;

                    Ok(NewMembership {
                        artist_id,
                        roles: membership.roles,
                        tenure: membership.tenures.into_vec(),
                    })
                })
                .collect::<Result<_, ValidationError>>()?
        };

        Ok(EditData {
            name: self.name,
            artist_type: self.artist_type,
            aliases: self.aliases,
            text_aliases: self.text_alias,
            start_date: self.start_date,
            end_date: self.end_date,
            links: self.links,
            localized_names: self.localized_names,
            start_location: self.start_location,
            current_location: self.current_location,
            memberships,
        })
    }
}
