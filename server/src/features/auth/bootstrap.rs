use infra_db::DatabaseConnection;
use infra_db::lookup_table::ValidateLookupTable;

use crate::features::auth::UserRoleEnum;
use crate::infra::authz::sync_permissions;
use crate::infra::database::error::{DatabaseError, DatabaseResultExt};

pub(crate) async fn sync_startup_data(
    db: &DatabaseConnection,
) -> Result<(), DatabaseError> {
    UserRoleEnum::check_and_sync(db)
        .await
        .db_context("sync user role lookup table")?;
    sync_permissions(db).await?;

    Ok(())
}
