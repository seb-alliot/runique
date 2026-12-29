use runique_i18n::tf;
use sea_orm::{
    ConnectionTrait, DatabaseExecutor, DatabaseTransaction, DbBackend, DbErr, Statement,
    TransactionTrait,
};
use sea_orm_migration::{IntoSchemaManagerConnection, MigratorTrait, SchemaManager};

use super::migration_record::MigrationRecord;
use crate::migration::{
    runtime::engine::unsupported,
    utils::{Direction, database::mysql_indexes::take_back_lent_indexes},
};

/// The migrations of `M` run the way `direction` names: under PostgreSQL and
/// SQLite in one transaction, all of them or none; under MySQL, where every
/// change of schema is kept at once, as SeaORM runs them.
///
/// Under SQLite, the foreign keys are switched off for the run, the way
/// Django and SQLite's own guide rebuild a table: dropping the former table
/// would otherwise take with it, through `ON DELETE`, the rows of the tables
/// that point at it. SQLite ignores the switch inside a transaction, so it
/// is set before the transaction opens: the pool SeaORM opens for SQLite
/// holds one connection, the transaction's. Before the commit, every foreign
/// key is checked; the switch is set back whatever the run gave. Raw SQL,
/// as a last resort: sea has no statement for either `PRAGMA`, and
/// sea-orm-migration writes the same one itself.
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
        DbBackend::Postgres => in_transaction::<M>(&db, direction, steps).await,
        DbBackend::Sqlite => {
            db.execute_raw(Statement::from_string(
                DbBackend::Sqlite,
                "PRAGMA foreign_keys = OFF",
            ))
            .await?;
            let ran = in_transaction::<M>(&db, direction, steps).await;
            let switched_back = db
                .execute_raw(Statement::from_string(
                    DbBackend::Sqlite,
                    "PRAGMA foreign_keys = ON",
                ))
                .await;
            ran.and(switched_back.map(|_| ()))
        }
        DbBackend::MySql => match &db {
            DatabaseExecutor::Connection(connection) => {
                run_on_mysql::<M, _>(*connection, direction, steps).await
            }
            DatabaseExecutor::Transaction(transaction) => {
                run_on_mysql::<M, _>(*transaction, direction, steps).await
            }
            DatabaseExecutor::OwnedTransaction(transaction) => {
                run_on_mysql::<M, _>(transaction, direction, steps).await
            }
        },
        other => Err(unsupported(other)),
    }
}

/// The migrations of `M` under MySQL, then the indexes the run lent to the
/// foreign keys taken back, whether it failed or not.
async fn run_on_mysql<'c, M, C>(
    db: C,
    direction: Direction,
    steps: Option<u32>,
) -> Result<(), DbErr>
where
    M: MigratorTrait,
    C: IntoSchemaManagerConnection<'c> + Copy,
{
    let ran = run::<M, _>(db, direction, steps).await;
    ran.and(take_back_lent_indexes(&SchemaManager::new(db)).await)
}

/// The migrations of `M` in one transaction: committed if they all ran and,
/// under SQLite, no foreign key points to a missing row; rolled back
/// otherwise.
async fn in_transaction<M: MigratorTrait>(
    db: &DatabaseExecutor<'_>,
    direction: Direction,
    steps: Option<u32>,
) -> Result<(), DbErr> {
    let transaction = db.begin().await?;
    let checked = match run::<M, _>(&transaction, direction, steps).await {
        Ok(()) => foreign_keys_hold(&transaction).await,
        Err(failure) => Err(failure),
    };
    match checked {
        Ok(()) => transaction.commit().await,
        Err(failure) => {
            let _ = transaction.rollback().await;
            Err(failure)
        }
    }
}

/// Under SQLite, the run is refused when a row's foreign key points to no
/// row: each table is named with the one it points at. The other engines
/// checked every key as the run went.
async fn foreign_keys_hold(transaction: &DatabaseTransaction) -> Result<(), DbErr> {
    if transaction.get_database_backend() != DbBackend::Sqlite {
        return Ok(());
    }
    // `foreign_key_check` gives one row per broken key: the table, the
    // rowid, the table pointed at, the key's number.
    let rows = transaction
        .query_all_raw(Statement::from_string(
            DbBackend::Sqlite,
            "PRAGMA foreign_key_check",
        ))
        .await?;
    let mut broken: Vec<String> = Vec::new();
    for row in rows {
        let table: String = row.try_get_by_index(0)?;
        let parent: String = row.try_get_by_index(2)?;
        let pair = format!("{table} -> {parent}");
        if !broken.contains(&pair) {
            broken.push(pair);
        }
    }
    if broken.is_empty() {
        return Ok(());
    }
    Err(DbErr::Custom(tf(
        runique_i18n::keys::cli::migrate::error::FOREIGN_KEYS_BROKEN,
        &[broken.join(", ")],
    )))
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
