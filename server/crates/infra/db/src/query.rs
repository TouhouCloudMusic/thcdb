use std::collections::HashSet;

use ::sea_orm::sea_query::LockType;
use ::sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::DatabaseTransaction;
use crate::error::{DatabaseError, DatabaseResultExt};

/// Locks matching rows in ascending ID order and returns only the IDs found.
pub async fn lock_rows<C: ColumnTrait>(
    tx: &DatabaseTransaction,
    column: C,
    ids: impl IntoIterator<Item = i32>,
) -> Result<Vec<i32>, DbErr>
where
    C::EntityName: EntityTrait<Column = C>,
{
    let ids = ids.into_iter().collect::<HashSet<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    C::EntityName::find()
        .select_only()
        .column(column)
        .filter(column.is_in(ids))
        .order_by_asc(column)
        .lock(LockType::NoKeyUpdate)
        .into_tuple::<i32>()
        .all(tx)
        .await
}

/// Returns whether every ID exists. The column must be unique.
pub async fn references_exist<C: ColumnTrait>(
    db: &impl ConnectionTrait,
    column: C,
    ids: impl IntoIterator<Item = i32>,
) -> Result<bool, DatabaseError>
where
    C::EntityName: EntityTrait<Column = C>,
{
    let ids = ids.into_iter().collect::<HashSet<_>>();
    if ids.is_empty() {
        return Ok(true);
    }

    let expected = ids.len();
    let count = C::EntityName::find()
        .select_only()
        .column(column)
        .filter(column.is_in(ids))
        .into_tuple::<i32>()
        .count(db)
        .await
        .db_context("check referenced IDs")?;
    Ok(usize::try_from(count) == Ok(expected))
}
