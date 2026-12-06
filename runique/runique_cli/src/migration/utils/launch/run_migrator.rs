use sea_orm::{ConnectionTrait, DatabaseExecutor, DbBackend, DbErr, TransactionTrait};
use sea_orm_migration::{IntoSchemaManagerConnection, MigratorTrait};

use super::migration_record::MigrationRecord;
use crate::migration::{runtime::engine::unsupported, utils::Direction};

/// The migrations of `M` run the way `direction` names: under PostgreSQL and
/// SQLite in one transaction, all of them or none; under MySQL, where every
/// change of schema is kept at once, as SeaORM runs them.
pub(crate) async fn run_migrator<'c, M, C>(
    db: C,
    direction: Direction,
    steps: Option<u32>,
) -> Result<(), DbErr>
where
    M: MigratorTrait,
    C: IntoSchemaManagerConnection<'c>,
{
    let db = db.into_database_executor();
    match db.get_database_backend() {
        DbBackend::Postgres | DbBackend::Sqlite => {
            let transaction = db.begin().await?;
            match run::<M, _>(&transaction, direction, steps).await {
                Ok(()) => transaction.commit().await,
                Err(failure) => {
                    let _ = transaction.rollback().await;
                    Err(failure)
                }
            }
        }
        DbBackend::MySql => match &db {
            DatabaseExecutor::Connection(connection) => {
                run::<M, _>(*connection, direction, steps).await
            }
            DatabaseExecutor::Transaction(transaction) => {
                run::<M, _>(*transaction, direction, steps).await
            }
            DatabaseExecutor::OwnedTransaction(transaction) => {
                run::<M, _>(transaction, direction, steps).await
            }
        },
        other => Err(unsupported(other)),
    }
}

/// The migrations run, and `eihwaz_migration` written with what they did.
async fn run<'c, M, C>(db: C, direction: Direction, steps: Option<u32>) -> Result<(), DbErr>
where
    M: MigratorTrait,
    C: IntoSchemaManagerConnection<'c> + Copy,
{
    let record = MigrationRecord::open::<M, _>(db).await?;
    let ran = match direction {
        Direction::Up => M::up(db, steps).await,
        Direction::Down => M::down(db, steps).await,
    };
    // Written even when the run failed: under MySQL, what it applied before
    // failing stays, and so must its record. Elsewhere the transaction drops
    // both, and the run's own error is the one given back.
    let recorded = record.close::<M, _>(db, direction).await;
    ran.and(recorded)
}
