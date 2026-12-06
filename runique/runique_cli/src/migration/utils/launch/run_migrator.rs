use sea_orm::{ConnectionTrait, DbBackend, DbErr, TransactionTrait};
use sea_orm_migration::{IntoSchemaManagerConnection, MigratorTrait};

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
        DbBackend::MySql => run::<M, _>(db, direction, steps).await,
        other => Err(unsupported(other)),
    }
}

async fn run<'c, M, C>(db: C, direction: Direction, steps: Option<u32>) -> Result<(), DbErr>
where
    M: MigratorTrait,
    C: IntoSchemaManagerConnection<'c>,
{
    match direction {
        Direction::Up => M::up(db, steps).await,
        Direction::Down => M::down(db, steps).await,
    }
}
