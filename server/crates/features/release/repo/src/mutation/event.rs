use infra_db::error::DatabaseFailure;
use infra_db::{DatabaseTransaction, PositionColumns};
use sea_orm::{ConnectionTrait, Statement};

pub(crate) async fn update_release_events(
    tx: &DatabaseTransaction,
    id: i32,
    before: &[i32],
    after: &[i32],
) -> Result<(), DatabaseFailure> {
    let Some(columns) = PositionColumns::between(before, after)? else {
        return Ok(());
    };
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
        [id.into(), columns.removed.into(), columns.values.into(), columns.positions.into()],
    ))
    .await?;
    Ok(())
}
