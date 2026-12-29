use std::collections::{HashMap, HashSet};
use std::iter;

use artist_core::membership::{InvalidMembershipReference, MembershipChanges};
use domain::correction::{
    ApplyOutcome, SubmittedChanges, decode_snapshots, matches_baseline,
};
use entity::artist;
use entity::enums::ArtistType;
use infra_db::DatabaseTransaction;
use infra_db::error::{DatabaseError, DatabaseResultExt};
use infra_error::{BoxedError, ContextError, ResultExt};
use list_diff::OrderedSetChanges;
use sea_orm::ActiveValue::{Set, Unchanged};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use sea_query::LockType;
use sorted_vec::Changes;

use super::Snapshot;
use crate::mutation::{ArtistActiveModelExt, relations};
use crate::{aliases, memberships};

#[derive(
    Debug, derive_more::Display, derive_more::Error, derive_more::From,
)]
pub enum ApplyError {
    #[display("A new member or group no longer exists or has changed type")]
    InvalidReference(InvalidMembershipReference),
    #[display("Failed to apply artist changes")]
    #[from(DatabaseError, ContextError)]
    Internal(#[error(source)] BoxedError),
}

struct LockedChanges<'a> {
    tx: &'a DatabaseTransaction,
    id: i32,
    baseline: &'a Snapshot,
    proposed: &'a Snapshot,
    aliases: Option<OrderedSetChanges<'a, i32>>,
    memberships: MembershipChanges<'a>,
}

async fn lock_artists(
    tx: &DatabaseTransaction,
    ids: HashSet<i32>,
) -> Result<HashMap<i32, ArtistType>, DatabaseError> {
    Ok(artist::Entity::find()
        .select_only()
        .column(artist::Column::Id)
        .column(artist::Column::ArtistType)
        .filter(artist::Column::Id.is_in(ids))
        .order_by_asc(artist::Column::Id)
        .lock(LockType::NoKeyUpdate)
        .into_tuple::<(i32, ArtistType)>()
        .all(tx)
        .await
        .db_context("lock artists for correction")?
        .into_iter()
        .collect())
}

async fn prepare<'a>(
    tx: &'a DatabaseTransaction,
    id: i32,
    baseline: &'a Snapshot,
    proposed: &'a Snapshot,
) -> Result<Option<LockedChanges<'a>>, ApplyError> {
    let aliases =
        OrderedSetChanges::between(baseline.aliases(), proposed.aliases());
    let memberships = baseline
        .diff_membership_changes(id, proposed)
        .context("compare artist memberships")?;
    let ids = iter::once(id)
        .chain(
            aliases
                .iter()
                .flat_map(OrderedSetChanges::symmetric_difference)
                .copied(),
        )
        .chain(memberships.affected_artists())
        .collect::<HashSet<_>>();

    let artist_types = lock_artists(tx, ids).await?;
    if !artist_types.contains_key(&id) {
        return Ok(None);
    }

    if let Some(reference) =
        memberships.invalid_references(&artist_types).next()
    {
        return Err(ApplyError::InvalidReference(reference));
    }

    Ok(Some(LockedChanges {
        tx,
        id,
        baseline,
        proposed,
        aliases,
        memberships,
    }))
}

impl LockedChanges<'_> {
    #[infra_db::observe("artist.apply_correction")]
    async fn apply(self) -> Result<(), DatabaseError> {
        let LockedChanges {
            tx,
            id,
            baseline,
            proposed,
            aliases,
            memberships,
        } = self;
        let mut changes = artist::ActiveModel {
            id: Unchanged(id),
            ..Default::default()
        };
        if baseline.name() != proposed.name() {
            changes.name = Set(proposed.name().to_owned());
        }
        if baseline.artist_type() != proposed.artist_type() {
            changes.artist_type = Set(proposed.artist_type());
        }
        if baseline.text_alias() != proposed.text_alias() {
            changes.text_alias = Set(if proposed.text_alias().is_empty() {
                None
            } else {
                Some(proposed.text_alias().to_vec())
            });
        }
        if baseline.dates() != proposed.dates() {
            changes.set_dates(proposed.dates());
        }
        if baseline.start_location() != proposed.start_location() {
            changes.set_start_location(proposed.start_location().clone());
        }
        if baseline.current_location() != proposed.current_location() {
            changes.set_current_location(proposed.current_location().clone());
        }
        if changes.is_changed() {
            changes.update(tx).await?;
        }

        if let Some(aliases) = aliases {
            aliases::apply(tx, id, aliases).await?;
        }

        relations::apply_link_changes(
            tx,
            id,
            baseline.links(),
            proposed.links(),
        )
        .await?;

        let Changes { removed, added } = baseline
            .localized_names()
            .diff(proposed.localized_names())
            .collect();
        relations::apply_localized_name_changes(
            tx,
            id,
            removed,
            added
                .into_iter()
                .map(|row| (row.language_id, row.name.as_str())),
        )
        .await?;
        memberships::apply(tx, memberships).await?;

        Ok(())
    }
}

pub async fn apply(
    tx: &DatabaseTransaction,
    SubmittedChanges {
        entity_id: id,
        baseline_snapshot,
        proposed_snapshot,
    }: SubmittedChanges,
) -> Result<ApplyOutcome, ApplyError> {
    let (baseline, proposed) =
        decode_snapshots::<Snapshot>(&baseline_snapshot, proposed_snapshot)?;

    let Some(locked) = prepare(tx, id, &baseline, &proposed).await? else {
        return Ok(ApplyOutcome::NotFound);
    };

    let Some(current) = super::load(tx, id).await? else {
        return Ok(ApplyOutcome::NotFound);
    };
    if !matches_baseline(current, &baseline_snapshot)? {
        return Ok(ApplyOutcome::Outdated);
    }

    locked.apply().await?;
    Ok(ApplyOutcome::Applied)
}
