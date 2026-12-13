mod apply;
mod load;
mod memberships;
mod snapshot;

pub use apply::{ApplyError, apply};
use entity::artist;
use infra_db::error::{DatabaseResultExt, MutationError};
pub use load::invalid_membership_references;
pub use memberships::InvalidMembershipReference;
use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
pub use snapshot::{EditData, Snapshot};

use crate::mutation::{self, NewArtist};

pub async fn proposal(
    db: &impl ConnectionTrait,
    id: i32,
    input: NewArtist,
) -> Result<Option<Snapshot>, MutationError> {
    if !artist::Entity::find_by_id(id)
        .exists(db)
        .await
        .db_context("check artist correction target")?
    {
        return Ok(None);
    }

    input.validate(Some(id))?;
    mutation::validate_references(db, &input).await?;
    Ok(Some(Snapshot::try_new(id, input)?))
}
