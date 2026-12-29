mod read;
mod write;

use artist_core::membership::{MembershipKey, MembershipSide};
use entity::artist_membership;
pub use read::{MembershipReview, review_memberships};
pub(super) use read::{
    load_by_artist, load_snapshot, validate_artists, validate_roles,
};
pub(super) use write::{apply, create};

struct MembershipColumns {
    owner: artist_membership::Column,
    peer: artist_membership::Column,
    position: artist_membership::Column,
    peer_position: artist_membership::Column,
}

impl From<MembershipSide> for MembershipColumns {
    fn from(side: MembershipSide) -> Self {
        use artist_membership::Column;

        match side {
            MembershipSide::Member => Self {
                owner: Column::MemberId,
                peer: Column::GroupId,
                position: Column::GroupPosition,
                peer_position: Column::MemberPosition,
            },
            MembershipSide::Group => Self {
                owner: Column::GroupId,
                peer: Column::MemberId,
                position: Column::MemberPosition,
                peer_position: Column::GroupPosition,
            },
        }
    }
}

const fn membership_key(row: &artist_membership::Model) -> MembershipKey {
    MembershipKey {
        member_id: row.member_id,
        group_id: row.group_id,
    }
}
