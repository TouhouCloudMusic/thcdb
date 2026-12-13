use domain::validation::ValidationError;
use entity::enums::ArtistType;
use entity::{artist_membership, artist_membership_tenure};
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;
use utoipa::ToSchema;

#[serde_with::apply(
    Option => #[serde(skip_serializing_if = "Option::is_none")],
)]
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    ToSchema,
)]
pub struct Tenure {
    pub join_year: Option<i16>,
    pub leave_year: Option<i16>,
}

impl From<&artist_membership_tenure::Model> for Tenure {
    fn from(value: &artist_membership_tenure::Model) -> Self {
        Self {
            join_year: value.join_year,
            leave_year: value.leave_year,
        }
    }
}

pub(crate) fn memberships_require_known_artist_type() -> ValidationError {
    ValidationError::new("Artists of unknown type cannot have memberships")
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum MembershipEndpoint {
    Member(i32),
    Group(i32),
}

impl MembershipEndpoint {
    pub(crate) const fn artist_id(self) -> i32 {
        match self {
            Self::Member(id) | Self::Group(id) => id,
        }
    }

    pub(crate) const fn for_artist(
        id: i32,
        artist_type: ArtistType,
    ) -> Option<Self> {
        match artist_type {
            ArtistType::Solo => Some(Self::Member(id)),
            ArtistType::Multiple => Some(Self::Group(id)),
            ArtistType::Unknown => None,
        }
    }

    pub(crate) fn try_new(
        id: i32,
        artist_type: ArtistType,
    ) -> Result<Self, ValidationError> {
        Self::for_artist(id, artist_type)
            .ok_or_else(memberships_require_known_artist_type)
    }

    pub(crate) const fn expected_peer_type(self) -> ArtistType {
        match self {
            Self::Member(_) => ArtistType::Multiple,
            Self::Group(_) => ArtistType::Solo,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct MembershipKey {
    pub member_id: i32,
    pub group_id: i32,
}

impl From<&artist_membership::Model> for MembershipKey {
    fn from(row: &artist_membership::Model) -> Self {
        Self {
            member_id: row.member_id,
            group_id: row.group_id,
        }
    }
}

impl MembershipKey {
    pub(crate) const fn new(
        endpoint: MembershipEndpoint,
        other_artist_id: i32,
    ) -> Self {
        match endpoint {
            MembershipEndpoint::Member(member_id) => Self {
                member_id,
                group_id: other_artist_id,
            },
            MembershipEndpoint::Group(group_id) => Self {
                member_id: other_artist_id,
                group_id,
            },
        }
    }

    pub(crate) const fn artist_ids(self) -> [i32; 2] {
        [self.member_id, self.group_id]
    }

    pub(crate) fn other_artist_id(
        self,
        endpoint: MembershipEndpoint,
    ) -> Result<i32, ValidationError> {
        match endpoint {
            MembershipEndpoint::Member(id)
                if id == self.member_id && id != self.group_id =>
            {
                Ok(self.group_id)
            }
            MembershipEndpoint::Group(id)
                if id == self.group_id && id != self.member_id =>
            {
                Ok(self.member_id)
            }
            _ => Err(ValidationError::new(
                "Membership does not match the artist and its type",
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Membership {
    #[serde(flatten)]
    pub key: MembershipKey,
    pub roles: Vec<i32>,
    pub tenures: SortedSet<Tenure>,
}
