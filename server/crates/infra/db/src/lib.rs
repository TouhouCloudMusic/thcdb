#![expect(
    clippy::result_unit_err,
    reason = "crate split preserves the existing DB infrastructure API"
)]

mod alias_table;
mod connection;
pub mod error;
pub mod ext;
pub mod lookup_table;
pub mod name_search;
mod observation;
pub mod query;
mod rows;

use std::sync::Arc;

use ::sea_orm::{ConnectOptions, Database, DbErr};
pub use alias_table::AliasTable;
pub use connection::{DatabaseConnection, DatabaseTransaction};
use fastrace::local::LocalSpan;
pub use infra_observability::span::trace;
pub use observation::observe;
pub use proc_macros::observe;
pub use rows::{
    AddedRow, AlternativeNameRow, MovedRow, OrderedRowChanges, PositionColumns,
};

use crate::error::{DatabaseError, DatabaseFailure, DatabaseResultExt};

pub fn search_key(text: &str) -> Result<String, DbErr> {
    search_key::normalize(text)
        .map_err(|error| DbErr::Custom(error.to_string()))
}

pub async fn get_connection(url: &str) -> DatabaseConnection {
    try_get_connection(url).await.unwrap()
}

pub async fn try_get_connection(
    url: &str,
) -> Result<DatabaseConnection, sea_orm::DbErr> {
    let opt = ConnectOptions::new(url)
        .sqlx_logging(false)
        .min_connections(1)
        .to_owned();

    let mut conn = Database::connect(opt).await?;
    conn.set_metric_callback(|info| {
        LocalSpan::add_property(|| {
            (
                "db.driver.duration_us",
                info.elapsed.as_micros().to_string(),
            )
        });
    });
    Ok(conn.into())
}

#[cfg(feature = "migrations")]
pub async fn run_migrations(conn: &DatabaseConnection) {
    use sea_orm_migration::MigratorTrait;

    trace(
        "database.migrate",
        migration::Migrator::up(&conn.inner, None),
    )
    .await
    .inspect_err(|x| println!("Failed to run migration:\n{x}"))
    .unwrap();
}

/// `DatabaseConnection` is a wrapper of Arc<InnerPool>.
/// So don't wrap this type in Arc.
#[derive(Clone)]
pub struct SeaOrmRepository {
    pub conn: DatabaseConnection,
}

impl SeaOrmRepository {
    pub const fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn begin_tx(&self) -> Result<SeaOrmTxRepo, DatabaseError> {
        let tx = self.conn.begin().await.db_context("begin transaction")?;
        Ok(SeaOrmTxRepo::new(tx))
    }
}

#[derive(Clone)]
pub struct SeaOrmTxRepo {
    tx: Arc<DatabaseTransaction>,
}

impl SeaOrmTxRepo {
    fn new(tx: DatabaseTransaction) -> Self {
        Self { tx: Arc::new(tx) }
    }

    pub fn conn(&self) -> &DatabaseTransaction {
        &self.tx
    }

    pub async fn commit(self) -> Result<(), DatabaseError> {
        self.into_transaction("commit transaction")?
            .commit()
            .await
            .db_context("commit transaction")
    }

    pub async fn rollback(self) -> Result<(), DatabaseError> {
        self.into_transaction("rollback transaction")?
            .rollback()
            .await
            .db_context("rollback transaction")
    }

    fn into_transaction(
        self,
        operation: &'static str,
    ) -> Result<DatabaseTransaction, DatabaseError> {
        Arc::try_unwrap(self.tx).map_err(|tx| {
            let wc = Arc::weak_count(&tx);
            let sc = Arc::strong_count(&tx);
            let msg = format!(
                "Cannot {operation}: \
                    multiple references to the transaction exist, \
                    current weak count: {wc}, strong count: {sc}"
            );
            DatabaseFailure::internal(msg).context(operation)
        })
    }
}
