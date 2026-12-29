use std::collections::HashMap;

use domain::validation::ValidationError;
use entity::enums::ArtistType;
use itertools::Itertools;
use list_diff::ListDiff;
use serde::{Deserialize, Serialize};
use sorted_vec::SortedSet;
use utoipa::ToSchema;

#[cfg(test)]
mod tests;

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

#[derive(Deserialize, Serialize, ToSchema)]
pub struct NewMembership {
    pub artist_id: i32,
    pub roles: Vec<i32>,
    pub tenure: Vec<Tenure>,
}

impl NewMembership {
    fn validate_tenures(
        &self,
        membership_index: usize,
    ) -> Result<(), ValidationError> {
        let invalid = |index: usize, reason: &str| {
            Err(ValidationError::new(format!(
                "Membership {}, tenure {} {reason}",
                membership_index + 1,
                index + 1
            )))
        };

        for (index, tenure) in self.tenure.iter().enumerate() {
            if let (Some(join), Some(leave)) =
                (tenure.join_year, tenure.leave_year)
                && join >= leave
            {
                return invalid(index, "must end after its start year");
            }
        }

        for (index, [previous, next]) in self.tenure.array_windows().enumerate()
        {
            let Some(leave) = previous.leave_year else {
                return invalid(
                    index,
                    "needs an end year before another tenure can start",
                );
            };
            let Some(join) = next.join_year else {
                return invalid(
                    index + 1,
                    "needs a start year after the first tenure",
                );
            };

            if join <= leave {
                return invalid(
                    index + 1,
                    "must start after the previous tenure's end year",
                );
            }
        }

        Ok(())
    }
}

pub(crate) enum ArtistMemberships {
    Unknown,
    Solo { groups: Vec<NewMembership> },
    Multiple { members: Vec<NewMembership> },
}

impl ArtistMemberships {
    pub(crate) fn try_new(
        artist_id: Option<i32>,
        artist_type: ArtistType,
        memberships: Vec<NewMembership>,
    ) -> Result<Self, ValidationError> {
        let list = match artist_type {
            ArtistType::Unknown => {
                if !memberships.is_empty() {
                    return Err(unknown_artist_type());
                }
                return Ok(Self::Unknown);
            }
            ArtistType::Solo => Self::Solo {
                groups: memberships,
            },
            ArtistType::Multiple => Self::Multiple {
                members: memberships,
            },
        };

        let rows = list.as_slice();
        if !rows.iter().map(|row| row.artist_id).all_unique() {
            return Err(duplicate_artist());
        }

        for (index, membership) in rows.iter().enumerate() {
            if artist_id == Some(membership.artist_id) {
                return Err(ValidationError::new(
                    "An artist cannot be its own member",
                ));
            }
            membership.validate_tenures(index)?;
        }

        Ok(list)
    }

    pub(crate) const fn artist_type(&self) -> ArtistType {
        match self {
            Self::Unknown => ArtistType::Unknown,
            Self::Solo { .. } => ArtistType::Solo,
            Self::Multiple { .. } => ArtistType::Multiple,
        }
    }

    pub(crate) fn as_slice(&self) -> &[NewMembership] {
        match self {
            Self::Unknown => &[],
            Self::Solo { groups } => groups,
            Self::Multiple { members } => members,
        }
    }

    pub(crate) const fn side(&self) -> Option<MembershipSide> {
        match self {
            Self::Solo { groups } if !groups.is_empty() => {
                Some(MembershipSide::Member)
            }
            Self::Multiple { members } if !members.is_empty() => {
                Some(MembershipSide::Group)
            }
            _ => None,
        }
    }

    pub(crate) fn into_snapshot(self, id: i32) -> Vec<Membership> {
        let (side, memberships) = match self {
            Self::Unknown => return Vec::new(),
            Self::Solo { groups } => (MembershipSide::Member, groups),
            Self::Multiple { members } => (MembershipSide::Group, members),
        };
        let endpoint = side.endpoint(id);
        memberships
            .into_iter()
            .map(|membership| Membership {
                key: MembershipKey::new(endpoint, membership.artist_id),
                roles: membership.roles,
                tenures: SortedSet::from_unsorted(membership.tenure),
            })
            .collect()
    }
}

fn unknown_artist_type() -> ValidationError {
    ValidationError::new("Artists of unknown type cannot have memberships")
}

pub(crate) fn duplicate_artist() -> ValidationError {
    ValidationError::new(
        "An artist can appear only once in the membership list",
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum MembershipSide {
    Member,
    Group,
}

impl MembershipSide {
    const fn for_artist(artist_type: ArtistType) -> Option<Self> {
        match artist_type {
            ArtistType::Solo => Some(Self::Member),
            ArtistType::Multiple => Some(Self::Group),
            ArtistType::Unknown => None,
        }
    }

    pub const fn expected_peer_type(self) -> ArtistType {
        match self {
            Self::Member => ArtistType::Multiple,
            Self::Group => ArtistType::Solo,
        }
    }

    pub const fn endpoint(self, artist_id: i32) -> MembershipEndpoint {
        MembershipEndpoint {
            artist_id,
            side: self,
        }
    }
}

pub(crate) fn validate_unique_roles(
    memberships: &[NewMembership],
) -> Result<(), ValidationError> {
    if memberships
        .iter()
        .any(|membership| !membership.roles.iter().all_unique())
    {
        return Err(ValidationError::new(
            "Roles cannot be duplicated within an artist membership",
        ));
    }

    Ok(())
}

pub fn validate_references(
    side: MembershipSide,
    expected: usize,
    matched: u64,
) -> Result<(), ValidationError> {
    if usize::try_from(matched) == Ok(expected) {
        return Ok(());
    }

    Err(ValidationError::new(match side {
        MembershipSide::Member => {
            "Each group must reference an existing group artist"
        }
        MembershipSide::Group => {
            "Each member must reference an existing individual artist"
        }
    }))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MembershipEndpoint {
    pub artist_id: i32,
    pub side: MembershipSide,
}

impl MembershipEndpoint {
    pub fn for_artist(id: i32, artist_type: ArtistType) -> Option<Self> {
        MembershipSide::for_artist(artist_type).map(|side| side.endpoint(id))
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
)]
pub struct MembershipKey {
    pub member_id: i32,
    pub group_id: i32,
}

impl MembershipKey {
    const fn new(endpoint: MembershipEndpoint, other_artist_id: i32) -> Self {
        match endpoint.side {
            MembershipSide::Member => Self {
                member_id: endpoint.artist_id,
                group_id: other_artist_id,
            },
            MembershipSide::Group => Self {
                member_id: other_artist_id,
                group_id: endpoint.artist_id,
            },
        }
    }

    pub const fn artist_ids(self) -> [i32; 2] {
        [self.member_id, self.group_id]
    }

    pub(crate) fn other_artist_id(
        self,
        id: i32,
        artist_type: ArtistType,
    ) -> Result<i32, ValidationError> {
        let side = MembershipSide::for_artist(artist_type)
            .ok_or_else(unknown_artist_type)?;
        match side {
            MembershipSide::Member
                if id == self.member_id && id != self.group_id =>
            {
                Ok(self.group_id)
            }
            MembershipSide::Group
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
pub struct Membership {
    #[serde(flatten)]
    pub key: MembershipKey,
    pub roles: Vec<i32>,
    pub tenures: SortedSet<Tenure>,
}

pub(crate) fn into_edit_data(
    id: i32,
    artist_type: ArtistType,
    memberships: Vec<Membership>,
) -> Result<Vec<NewMembership>, ValidationError> {
    memberships
        .into_iter()
        .map(|membership| {
            Ok(NewMembership {
                artist_id: membership.key.other_artist_id(id, artist_type)?,
                roles: membership.roles,
                tenure: membership.tenures.into_vec(),
            })
        })
        .collect()
}

#[derive(
    Debug, derive_more::Display, derive_more::Error, Serialize, ToSchema,
)]
#[serde(tag = "reason")]
pub enum InvalidMembershipReference {
    #[display("Invalid reference · Artist #{artist_id}")]
    Missing { artist_id: i32 },
    #[display("Artist #{artist_id} has type {actual:?}, expected {expected:?}")]
    TypeMismatch {
        artist_id: i32,
        expected: ArtistType,
        actual: ArtistType,
    },
}

pub struct MembershipAddition<'a> {
    pub index: usize,
    pub artist_id: i32,
    pub roles: &'a [i32],
    pub tenures: &'a [Tenure],
}

pub struct MembershipUpdate<'a> {
    pub before: &'a Membership,
    pub after: &'a Membership,
}

pub struct MembershipListEdit<'a> {
    pub endpoint: MembershipEndpoint,
    pub target_order: Vec<i32>,
    pub added: Vec<MembershipAddition<'a>>,
}

impl MembershipListEdit<'_> {
    fn added_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.added.iter().map(|row| row.artist_id)
    }
}

#[derive(Default)]
pub struct MembershipChanges<'a> {
    pub removed: Vec<MembershipKey>,
    pub updated: HashMap<MembershipKey, MembershipUpdate<'a>>,
    pub list: Option<MembershipListEdit<'a>>,
}

impl<'a> MembershipChanges<'a> {
    pub(crate) fn between(
        id: i32,
        baseline_type: ArtistType,
        before: &'a [Membership],
        proposed_type: ArtistType,
        after: &'a [Membership],
    ) -> Result<Self, ValidationError> {
        if baseline_type == proposed_type && before == after {
            return Ok(Self::default());
        }

        if after.is_empty() {
            return Ok(Self {
                removed: before.iter().map(|row| row.key).collect(),
                ..Self::default()
            });
        }

        let endpoint = MembershipEndpoint::for_artist(id, proposed_type)
            .ok_or_else(unknown_artist_type)?;
        let target_order = after
            .iter()
            .map(|row| row.key.other_artist_id(id, proposed_type))
            .collect::<Result<Vec<_>, _>>()?;

        let diff = ListDiff::by_key(before, after, |row| row.key);
        let mut added = Vec::new();
        let mut updated = HashMap::new();

        for edit in diff.changed() {
            let new = edit.value;
            let Some(previous) = edit.previous else {
                added.push(MembershipAddition {
                    index: edit.position,
                    artist_id: target_order[edit.position],
                    roles: &new.roles,
                    tenures: &new.tenures,
                });
                continue;
            };

            if previous.value != new {
                updated.insert(
                    new.key,
                    MembershipUpdate {
                        before: previous.value,
                        after: new,
                    },
                );
            }
        }

        let previous = before.iter().map(|row| row.key);
        let current = after.iter().map(|row| row.key);
        let list = previous.ne(current).then_some(MembershipListEdit {
            endpoint,
            target_order,
            added,
        });

        Ok(Self {
            removed: diff.removed().map(|row| row.key).collect(),
            updated,
            list,
        })
    }

    pub fn added_artist_ids(&self) -> impl Iterator<Item = i32> {
        self.list
            .iter()
            .flat_map(MembershipListEdit::added_artist_ids)
    }

    pub fn invalid_references(
        &self,
        artist_types: &HashMap<i32, ArtistType>,
    ) -> impl Iterator<Item = InvalidMembershipReference> {
        self.list.iter().flat_map(move |list| {
            let expected = list.endpoint.side.expected_peer_type();
            list.added_artist_ids().filter_map(move |artist_id| {
                match artist_types.get(&artist_id) {
                    None => {
                        Some(InvalidMembershipReference::Missing { artist_id })
                    }
                    Some(&actual) => (actual != expected).then_some(
                        InvalidMembershipReference::TypeMismatch {
                            artist_id,
                            expected,
                            actual,
                        },
                    ),
                }
            })
        })
    }

    pub fn affected_artists(&self) -> impl Iterator<Item = i32> {
        self.removed
            .iter()
            .chain(self.updated.keys())
            .copied()
            .flat_map(MembershipKey::artist_ids)
            .chain(self.added_artist_ids())
    }
}
