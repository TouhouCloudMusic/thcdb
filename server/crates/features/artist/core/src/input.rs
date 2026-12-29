use catalog_model::input::{Edit, EntityIdent, Links, NewLocalizedName};
use catalog_model::value::LocalizedName;
use domain::date::DateRange;
use domain::location::Location;
use domain::validation::ValidationError;
use entity::enums::ArtistType;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use serde_with::DefaultOnNull;
use utoipa::ToSchema;

use crate::Snapshot;
use crate::membership::{
    self, ArtistMemberships, MembershipSide, NewMembership,
};

#[cfg(test)]
mod tests;

#[serde_with::apply(
    Vec =>
        #[serde(default)]
        #[serde_as(deserialize_as = "DefaultOnNull")]
        #[schema(nullable)],
    Links =>
        #[serde(default)]
        #[serde_as(deserialize_as = "DefaultOnNull")]
        #[schema(nullable)],
)]
#[serde_with::serde_as]
#[derive(Deserialize, Serialize, ToSchema)]
#[schema(as = NewArtist)]
pub struct ArtistForm {
    pub name: EntityIdent,
    pub artist_type: ArtistType,

    /// List of id of artist aliases
    pub aliases: Vec<i32>,
    /// Aliases without own page
    pub text_aliases: Option<Vec<EntityIdent>>,

    /// Birth and death dates for individuals, or founding and disbandment
    /// dates for groups.
    pub dates: Option<DateRange>,

    pub links: Links,
    pub localized_names: Vec<NewLocalizedName>,

    pub start_location: Option<Location>,
    pub current_location: Option<Location>,

    /// The groups an individual belongs to or the members of a group.
    pub memberships: Vec<NewMembership>,
}

#[derive(macros::Getters)]
pub struct NewArtist {
    #[getter(deref)]
    name: EntityIdent,
    aliases: Vec<i32>,
    text_aliases: Option<Vec<EntityIdent>>,
    #[getter(copy)]
    dates: DateRange,
    #[getter(deref)]
    links: Links,
    #[getter(deref)]
    localized_names: Vec<NewLocalizedName>,
    #[getter(borrow)]
    start_location: Location,
    #[getter(borrow)]
    current_location: Location,
    memberships: ArtistMemberships,
}

impl TryFrom<ArtistForm> for NewArtist {
    type Error = ValidationError;

    fn try_from(form: ArtistForm) -> Result<Self, Self::Error> {
        Self::try_new(form, None)
    }
}

impl NewArtist {
    fn try_new(
        form: ArtistForm,
        artist_id: Option<i32>,
    ) -> Result<Self, ValidationError> {
        if !form.localized_names.iter().all_unique() {
            return Err(ValidationError::new(
                "localized_names contains duplicate names for the same language",
            ));
        }

        let memberships = ArtistMemberships::try_new(
            artist_id,
            form.artist_type,
            form.memberships,
        )?;

        if artist_id.is_some_and(|id| form.aliases.contains(&id)) {
            return Err(ValidationError::new(
                "An artist cannot be its own alias",
            ));
        }
        if !form.aliases.iter().all_unique() {
            return Err(ValidationError::new(
                "Artist aliases cannot be duplicated",
            ));
        }
        membership::validate_unique_roles(memberships.as_slice())?;

        Ok(Self {
            name: form.name,
            aliases: form.aliases,
            text_aliases: form.text_aliases,
            dates: form.dates.unwrap_or_default(),
            links: form.links,
            localized_names: form.localized_names,
            start_location: form.start_location.unwrap_or_default(),
            current_location: form.current_location.unwrap_or_default(),
            memberships,
        })
    }

    pub const fn artist_type(&self) -> ArtistType {
        self.memberships.artist_type()
    }

    pub fn alias_ids(&self) -> &[i32] {
        &self.aliases
    }

    pub fn text_aliases(&self) -> Option<&[EntityIdent]> {
        self.text_aliases.as_deref()
    }

    pub fn memberships(&self) -> &[NewMembership] {
        self.memberships.as_slice()
    }

    pub const fn membership_side(&self) -> Option<MembershipSide> {
        self.memberships.side()
    }

    pub fn membership_artist_ids(&self) -> impl ExactSizeIterator<Item = i32> {
        self.memberships()
            .iter()
            .map(|membership| membership.artist_id)
    }

    pub fn related_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.aliases
            .iter()
            .copied()
            .chain(self.membership_artist_ids())
    }

    pub fn language_ids(&self) -> impl Iterator<Item = i32> {
        self.localized_names.iter().map(|name| name.language_id)
    }

    pub fn role_ids(&self) -> impl Iterator<Item = i32> {
        self.memberships()
            .iter()
            .flat_map(|membership| membership.roles.iter().copied())
    }
}

#[derive(macros::Getters)]
pub struct ArtistDraft {
    id: i32,
    #[getter(borrow)]
    artist: NewArtist,
}

impl TryFrom<Edit<ArtistForm>> for ArtistDraft {
    type Error = ValidationError;

    fn try_from(
        Edit { id, input }: Edit<ArtistForm>,
    ) -> Result<Self, Self::Error> {
        Ok(Self {
            id,
            artist: NewArtist::try_new(input, Some(id))?,
        })
    }
}

impl From<ArtistDraft> for Snapshot {
    fn from(ArtistDraft { id, artist }: ArtistDraft) -> Self {
        Self::builder()
            .artist_type(artist.artist_type())
            .name(artist.name.into())
            .text_alias(
                artist
                    .text_aliases
                    .unwrap_or_default()
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
            .dates(artist.dates)
            .start_location(artist.start_location)
            .current_location(artist.current_location)
            .aliases(artist.aliases)
            .links(artist.links.into())
            .localized_names(
                artist
                    .localized_names
                    .into_iter()
                    .map(LocalizedName::from)
                    .collect(),
            )
            .memberships(artist.memberships.into_snapshot(id))
            .build()
    }
}
