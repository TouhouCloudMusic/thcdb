use infra_db::error::DatabaseFailure;
use infra_db::{DatabaseTransaction, ListDiff};
use sea_orm::{ConnectionTrait, Statement};

pub(crate) async fn update_release_events(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[i32],
    after: &[i32],
) -> Result<(), DatabaseFailure> {
    let diff = ListDiff::by_key(before, after, |&id| id);
    if diff.removed.is_empty() && diff.changed.is_empty() {
        return Ok(());
    }

    let removed = diff.removed.into_iter().copied().collect::<Vec<_>>();
    let (events, positions) = diff
        .changed
        .into_iter()
        .map(|edit| Ok((after[edit.new_index], i32::try_from(edit.new_index)?)))
        .collect::<Result<(Vec<_>, Vec<_>), DatabaseFailure>>()?;
    tx.execute(Statement::from_sql_and_values(
        tx.get_database_backend(),
        "WITH removed AS (
            DELETE FROM release_event
            WHERE release_id = $1 AND event_id = ANY($2::int[])
        )
        INSERT INTO release_event (release_id, event_id, position)
        SELECT $1, event_id, position
        FROM unnest($3::int[], $4::int[]) AS changed(event_id, position)
        ON CONFLICT (release_id, event_id) DO UPDATE SET position = EXCLUDED.position",
        [id.into(), removed.into(), events.into(), positions.into()],
    ))
    .await?;
    Ok(())
}
