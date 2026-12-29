use catalog_model::merge::Merge;
use catalog_model::value::LocalizedName;
use domain::date::DateRange;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use serde_ext::EmptyAsNull;
use sorted_vec::SortedSet;
use three_way::ThreeWay;

use crate::membership::{self, Membership, MembershipChanges, NewMembership};

#[cfg(test)]
mod tests;

#[derive(Serialize, macros::MergedFields)]
#[merge(base_name = Artist)]
pub struct EditData {
    name: String,
    artist_type: ArtistType,
    aliases: Vec<i32>,
    text_aliases: Vec<String>,
    #[schema(value_type = Option<DateRange>)]
    dates: EmptyAsNull<DateRange>,
    links: Vec<String>,
    #[schema(value_type = Vec<LocalizedName>)]
    localized_names: SortedSet<LocalizedName>,
    #[schema(value_type = Option<Location>)]
    start_location: EmptyAsNull<Location>,
    #[schema(value_type = Option<Location>)]
    current_location: EmptyAsNull<Location>,
    memberships: Vec<NewMembership>,
}

#[derive(
    Debug, PartialEq, Eq, Serialize, Deserialize, macros::Getters, bon::Builder,
)]
#[builder(on(_, required))]
pub struct Snapshot {
    #[getter(deref)]
    name: String,
    #[getter(copy)]
    artist_type: ArtistType,
    #[getter(deref)]
    text_alias: Vec<String>,
    #[serde(default)]
    #[builder(with = |dates: DateRange| EmptyAsNull(dates))]
    dates: EmptyAsNull<DateRange>,
    #[serde(default)]
    #[builder(with = |location: Location| EmptyAsNull(location))]
    start_location: EmptyAsNull<Location>,
    #[serde(default)]
    #[builder(with = |location: Location| EmptyAsNull(location))]
    current_location: EmptyAsNull<Location>,
    #[getter(deref)]
    aliases: Vec<i32>,
    #[getter(deref)]
    links: Vec<String>,
    #[getter(borrow)]
    localized_names: SortedSet<LocalizedName>,
    #[getter(deref)]
    memberships: Vec<Membership>,
}

impl Snapshot {
    pub fn membership_artist_ids(
        &self,
        id: i32,
    ) -> impl Iterator<Item = Result<i32, ValidationError>> {
        self.memberships
            .iter()
            .map(move |row| row.key.other_artist_id(id, self.artist_type))
    }

    pub fn role_ids(&self) -> impl Iterator<Item = i32> {
        self.memberships
            .iter()
            .flat_map(|membership| membership.roles.iter().copied())
    }

    pub fn language_ids(&self) -> impl Iterator<Item = i32> {
        self.localized_names.iter().map(|name| name.language_id)
    }

    pub fn validate_membership_keys(
        &self,
        id: i32,
    ) -> Result<(), ValidationError> {
        for peer in self.membership_artist_ids(id) {
            peer?;
        }

        if !self.memberships.iter().map(|row| row.key).all_unique() {
            return Err(membership::duplicate_artist());
        }

        Ok(())
    }

    pub fn diff_membership_changes<'a>(
        &'a self,
        id: i32,
        proposed: &'a Self,
    ) -> Result<MembershipChanges<'a>, ValidationError> {
        self.validate_membership_keys(id)?;
        MembershipChanges::between(
            id,
            self.artist_type,
            &self.memberships,
            proposed.artist_type,
            &proposed.memberships,
        )
    }

    pub fn into_edit_data(self, id: i32) -> Result<EditData, ValidationError> {
        let memberships =
            membership::into_edit_data(id, self.artist_type, self.memberships)?;
        Ok(EditData {
            name: self.name,
            artist_type: self.artist_type,
            aliases: self.aliases,
            text_aliases: self.text_alias,
            dates: self.dates,
            links: self.links,
            localized_names: self.localized_names,
            start_location: self.start_location,
            current_location: self.current_location,
            memberships,
        })
    }

    pub fn merge(
        &self,
        proposed: Self,
        current: Self,
    ) -> Merge<Self, ArtistEditField> {
        use ArtistEditField as Field;

        enum MembershipMerge {
            Merged(Vec<Membership>),
            ProposedTypeAndMemberships,
        }

        Merge::run(|ctx| {
            let versions = ThreeWay::new(self, &proposed, &current);
            let apply_name = ctx.should_use_proposed_value(
                [Field::Name],
                versions.map(|s| &s.name),
            );
            let apply_text_alias = ctx.should_use_proposed_value(
                [Field::TextAliases],
                versions.map(|s| &s.text_alias),
            );
            let apply_start_location = ctx.should_use_proposed_value(
                [Field::StartLocation],
                versions.map(|s| &s.start_location),
            );
            let apply_current_location = ctx.should_use_proposed_value(
                [Field::CurrentLocation],
                versions.map(|s| &s.current_location),
            );
            let aliases = ctx.group(
                [Field::Aliases],
                versions.map(Self::aliases).merge_ordered(),
            );
            let links = ctx.group(
                [Field::Links],
                versions.map(Self::links).merge_ordered(),
            );
            let localized_names = ctx.group(
                [Field::LocalizedNames],
                versions
                    .map(|s| s.localized_names.as_slice())
                    .merge_groups_by_key(|row| row.language_id)
                    .map(Into::into),
            );
            let apply_dates = ctx.should_use_proposed_value(
                [Field::Dates],
                versions.map(|s| &s.dates),
            );

            let memberships = if self.artist_type == proposed.artist_type
                && self.artist_type == current.artist_type
            {
                ctx.group(
                    [Field::Memberships],
                    versions
                        .map(Self::memberships)
                        .merge_ordered_by_key(|m| m.key),
                )
                .map(MembershipMerge::Merged)
            } else {
                ctx.should_use_proposed_value(
                    [Field::ArtistType, Field::Memberships],
                    versions.map(|s| (&s.artist_type, &s.memberships)),
                )
                .then_some(MembershipMerge::ProposedTypeAndMemberships)
            };

            let mut applied = current;
            if apply_name {
                applied.name = proposed.name;
            }
            if apply_text_alias {
                applied.text_alias = proposed.text_alias;
            }
            if apply_start_location {
                applied.start_location = proposed.start_location;
            }
            if apply_current_location {
                applied.current_location = proposed.current_location;
            }
            applied.aliases = aliases.unwrap_or(applied.aliases);
            applied.links = links.unwrap_or(applied.links);
            applied.localized_names =
                localized_names.unwrap_or(applied.localized_names);
            if apply_dates {
                applied.dates = proposed.dates;
            }
            match memberships {
                Some(MembershipMerge::Merged(rows)) => {
                    applied.memberships = rows;
                }
                Some(MembershipMerge::ProposedTypeAndMemberships) => {
                    applied.artist_type = proposed.artist_type;
                    applied.memberships = proposed.memberships;
                }
                None => {}
            }
            applied
        })
    }

    pub const fn dates(&self) -> DateRange {
        self.dates.0
    }

    pub const fn start_location(&self) -> &Location {
        &self.start_location.0
    }

    pub const fn current_location(&self) -> &Location {
        &self.current_location.0
    }
}
