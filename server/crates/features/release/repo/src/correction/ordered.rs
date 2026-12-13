use std::collections::BTreeMap;

use catalog_model::snapshot::ArtistCredit;
use entity::{
    release_artist, release_catalog_number, release_credit, release_disc,
    release_track, release_track_artist,
};
use infra_db::error::DatabaseFailure;
use infra_db::{DatabaseTransaction, ListDiff};
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter,
    QueryOrder, QueryTrait,
};
use sea_query::{Alias, CommonTableExpression, OnConflict, Query};

use super::Snapshot;
use crate::associations::{RELEASE_ARTIST_COLUMNS, TRACK_ARTIST_COLUMNS};
use crate::mutation::{
    CatalogNumberInput, CreditInput, create_release_catalog_number,
    create_release_credit, create_release_track, insert_missing_discs,
};

pub(super) async fn update_artists(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[ArtistCredit],
    after: &[ArtistCredit],
) -> Result<(), DatabaseFailure> {
    use release_artist::{Column, Entity};

    let diff = ListDiff::by_key(before, after, |credit| credit.artist_id);
    let delete = if diff.removed.is_empty() {
        None
    } else {
        Some(
            Entity::delete_many()
                .filter(Column::ReleaseId.eq(id))
                .filter(Column::ArtistId.is_in(
                    diff.removed.into_iter().map(|credit| credit.artist_id),
                ))
                .into_query(),
        )
    };
    let backend = tx.get_database_backend();
    let statement = if diff.changed.is_empty() {
        let Some(delete) = delete else {
            return Ok(());
        };
        backend.build(&delete)
    } else {
        let mut insert = Query::insert();
        insert
            .into_table(Entity)
            .columns(
                [Column::ReleaseId]
                    .into_iter()
                    .chain(RELEASE_ARTIST_COLUMNS),
            )
            .on_conflict(
                OnConflict::columns([Column::ReleaseId, Column::ArtistId])
                    .update_columns([
                        Column::Position,
                        Column::CreditName,
                        Column::JoinPhrase,
                    ])
                    .to_owned(),
            );
        for edit in diff.changed {
            let credit = &after[edit.new_index];
            insert.values_panic([
                id.into(),
                credit.artist_id.into(),
                i32::try_from(edit.new_index)?.into(),
                credit.credit_name.as_deref().into(),
                credit.join_phrase.as_deref().into(),
            ]);
        }
        if let Some(delete) = delete {
            let mut removed = CommonTableExpression::new();
            removed.table_name(Alias::new("removed")).query(delete);
            insert.with_cte(removed);
        }
        backend.build(&insert)
    };
    tx.execute(statement).await?;
    Ok(())
}

fn row_to_reuse<T: PartialEq>(rows: &[(i32, T)], proposed: &[T]) -> usize {
    for (index, (_, old)) in rows.iter().enumerate() {
        // Keep a later row in place if it already has the proposed value at that position.
        if index > 0 && proposed.get(index) == Some(old) {
            break;
        }
        if old == &proposed[0] {
            return index;
        }
    }
    0
}

struct RowUpdate<'a, T> {
    id: i32,
    old: T,
    new: &'a T,
}

struct RowChanges<'a, T> {
    updated: Vec<RowUpdate<'a, T>>,
    removed: Vec<i32>,
    added: &'a [T],
}

impl<'a, T: PartialEq> RowChanges<'a, T> {
    /// Computes the row changes required to transform the current sequence
    /// of values in `rows` into the target sequence `proposed`.
    ///
    /// The IDs in `rows` must be strictly increasing.
    fn between(rows: Vec<(i32, T)>, mut proposed: &'a [T]) -> Self {
        let mut rows = rows.into_iter();
        let mut updated = Vec::new();
        let mut removed = Vec::new();

        while !rows.as_slice().is_empty() && !proposed.is_empty() {
            let index = row_to_reuse(rows.as_slice(), proposed);
            removed.extend(rows.by_ref().take(index).map(|(id, _)| id));

            let (id, old) = rows
                .next()
                .expect("the selected row must be in the remaining rows");
            let new = &proposed[0];
            if &old != new {
                updated.push(RowUpdate { id, old, new });
            }
            proposed = &proposed[1..];
        }

        removed.extend(rows.map(|(id, _)| id));
        Self {
            updated,
            removed,
            added: proposed,
        }
    }
}

pub(super) async fn update_catalog_numbers(
    tx: &DatabaseTransaction,
    id: i32,
    proposed: &[CatalogNumberInput],
) -> Result<(), DatabaseFailure> {
    let rows = release_catalog_number::Entity::find()
        .filter(release_catalog_number::Column::ReleaseId.eq(id))
        .order_by_asc(release_catalog_number::Column::Id)
        .all(tx)
        .await?
        .into_iter()
        .map(|row| (row.id, CatalogNumberInput::from(row)))
        .collect();
    let changes = RowChanges::between(rows, proposed);
    for RowUpdate {
        id: row_id,
        old,
        new,
    } in changes.updated
    {
        let mut model = release_catalog_number::ActiveModel {
            id: Set(row_id),
            ..Default::default()
        };
        if old.catalog_number != new.catalog_number {
            model.catalog_number = Set(new.catalog_number.clone());
        }
        if old.label_id != new.label_id {
            model.label_id = Set(new.label_id);
        }
        model.update(tx).await?;
    }
    if !changes.removed.is_empty() {
        release_catalog_number::Entity::delete_many()
            .filter(release_catalog_number::Column::Id.is_in(changes.removed))
            .exec(tx)
            .await?;
    }
    create_release_catalog_number(id, changes.added, tx).await
}

pub(super) async fn update_credits(
    tx: &DatabaseTransaction,
    id: i32,
    proposed: &[CreditInput],
) -> Result<(), DatabaseFailure> {
    let rows = release_credit::Entity::find()
        .filter(release_credit::Column::ReleaseId.eq(id))
        .order_by_asc(release_credit::Column::Id)
        .all(tx)
        .await?
        .into_iter()
        .map(|row| (row.id, CreditInput::from(row)))
        .collect();
    let changes = RowChanges::between(rows, proposed);
    for RowUpdate {
        id: row_id,
        old,
        new,
    } in changes.updated
    {
        let mut model = release_credit::ActiveModel {
            id: Set(row_id),
            ..Default::default()
        };
        if old.artist_id != new.artist_id {
            model.artist_id = Set(new.artist_id);
        }
        if old.role_id != new.role_id {
            model.role_id = Set(new.role_id);
        }
        if old.on != new.on {
            model.on = Set(new.on.clone().into());
        }
        model.update(tx).await?;
    }
    if !changes.removed.is_empty() {
        release_credit::Entity::delete_many()
            .filter(release_credit::Column::Id.is_in(changes.removed))
            .exec(tx)
            .await?;
    }
    create_release_credit(id, changes.added, tx).await
}

pub(super) async fn update_discs_and_tracks(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &Snapshot,
    proposed: &Snapshot,
) -> Result<(), DatabaseFailure> {
    let mut previous = baseline
        .discs
        .iter()
        .enumerate()
        .map(|(index, disc)| {
            let id = disc.id.expect(
                "each disc in the verified release baseline should have an ID",
            );
            (id, (index, disc))
        })
        .collect::<BTreeMap<_, _>>();
    for (index, disc) in proposed.discs.iter().enumerate() {
        let Some(disc_id) = disc.id else {
            continue;
        };
        let (old_index, old) = previous.remove(&disc_id).ok_or_else(|| {
            DatabaseFailure::internal(format!(
                "Unknown release disc #{disc_id}"
            ))
        })?;
        let mut model = <release_disc::ActiveModel as Default>::default();
        if old_index != index {
            model.position = Set(i32::try_from(index)?);
        }
        if old.name != disc.name {
            model.name = Set(disc.name.clone());
        }
        if model.is_changed() {
            model.id = Set(disc_id);
            model.update(tx).await?;
        }
    }
    let disc_ids = insert_missing_discs(id, &proposed.discs, tx).await?;
    update_tracks(tx, id, baseline, proposed, &disc_ids).await?;

    // A retained track may have moved off a disc that is being removed.
    if !previous.is_empty() {
        release_disc::Entity::delete_many()
            .filter(release_disc::Column::Id.is_in(previous.into_keys()))
            .exec(tx)
            .await?;
    }
    Ok(())
}

async fn update_track_artists(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[ArtistCredit],
    after: &[ArtistCredit],
) -> Result<(), DatabaseFailure> {
    use release_track_artist::{Column, Entity};

    let diff = ListDiff::by_key(before, after, |credit| credit.artist_id);
    let delete = if diff.removed.is_empty() {
        None
    } else {
        Some(
            Entity::delete_many()
                .filter(Column::TrackId.eq(id))
                .filter(Column::ArtistId.is_in(
                    diff.removed.into_iter().map(|credit| credit.artist_id),
                ))
                .into_query(),
        )
    };
    let backend = tx.get_database_backend();
    let statement = if diff.changed.is_empty() {
        let Some(delete) = delete else {
            return Ok(());
        };
        backend.build(&delete)
    } else {
        let mut insert = Query::insert();
        insert
            .into_table(Entity)
            .columns([Column::TrackId].into_iter().chain(TRACK_ARTIST_COLUMNS))
            .on_conflict(
                OnConflict::columns([Column::TrackId, Column::ArtistId])
                    .update_columns([
                        Column::Position,
                        Column::CreditName,
                        Column::JoinPhrase,
                    ])
                    .to_owned(),
            );
        for edit in diff.changed {
            let credit = &after[edit.new_index];
            insert.values_panic([
                id.into(),
                credit.artist_id.into(),
                i32::try_from(edit.new_index)?.into(),
                credit.credit_name.as_deref().into(),
                credit.join_phrase.as_deref().into(),
            ]);
        }
        if let Some(delete) = delete {
            let mut removed = CommonTableExpression::new();
            removed.table_name(Alias::new("removed")).query(delete);
            insert.with_cte(removed);
        }
        backend.build(&insert)
    };
    tx.execute(statement).await?;
    Ok(())
}

async fn update_tracks(
    tx: &DatabaseTransaction,
    id: i32,
    baseline: &Snapshot,
    proposed: &Snapshot,
    disc_ids: &[i32],
) -> Result<(), DatabaseFailure> {
    let mut previous = baseline
        .tracks
        .iter()
        .enumerate()
        .map(|(index, track)| {
            let id = track.id.expect(
                "each track in the verified release baseline should have an ID",
            );
            (id, (index, track))
        })
        .collect::<BTreeMap<_, _>>();
    for (index, track) in proposed.tracks.iter().enumerate() {
        let Some(track_id) = track.id else {
            continue;
        };
        let (old_index, old) = previous.remove(&track_id).ok_or_else(|| {
            DatabaseFailure::internal(format!(
                "Unknown release track #{track_id}"
            ))
        })?;
        let mut model = <release_track::ActiveModel as Default>::default();
        if old_index != index {
            model.position = Set(i32::try_from(index)?);
        }
        // Reordering discs can change the index without changing the track's disc.
        let disc_id = disc_ids[track.disc_index];
        if baseline.discs[old.disc_index].id != Some(disc_id) {
            model.disc_id = Set(disc_id);
        }
        if old.song_id != track.song_id {
            model.song_id = Set(track.song_id);
        }
        if old.track_number != track.track_number {
            model.track_number = Set(track.track_number.clone());
        }
        if old.display_title != track.display_title {
            model.display_title = Set(track.display_title.clone());
        }
        if old.duration != track.duration {
            model.duration = Set(track.duration);
        }
        if model.is_changed() {
            model.id = Set(track_id);
            model.update(tx).await?;
        }

        update_track_artists(tx, track_id, &old.artists, &track.artists)
            .await?;
    }
    if !previous.is_empty() {
        release_track_artist::Entity::delete_many()
            .filter(
                release_track_artist::Column::TrackId
                    .is_in(previous.keys().copied()),
            )
            .exec(tx)
            .await?;
        release_track::Entity::delete_many()
            .filter(release_track::Column::Id.is_in(previous.into_keys()))
            .exec(tx)
            .await?;
    }
    create_release_track(id, &proposed.tracks, disc_ids, tx).await
}

#[cfg(test)]
mod tests {
    use hegel::{TestCase, generators as gs};

    use super::RowChanges;

    #[hegel::test]
    fn removing_distinct_entries_preserves_the_remaining_row_ids_and_order(
        tc: TestCase,
    ) {
        let keep = tc.draw(gs::vecs(gs::booleans()));
        let rows: Vec<_> = (0_i32..).zip((0..keep.len()).rev()).collect();
        let mut proposed = Vec::new();
        let mut removed = Vec::new();
        for (&(id, value), keep) in rows.iter().zip(keep) {
            if keep {
                proposed.push(value);
            } else {
                removed.push(id);
            }
        }

        let changes = RowChanges::between(rows, &proposed);
        assert!(changes.updated.is_empty());
        assert!(changes.added.is_empty());
        assert_eq!(changes.removed, removed);
    }
}
