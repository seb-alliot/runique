use sea_orm::{ConnectionTrait, DbBackend, DbErr, Statement};
use sea_orm_migration::SchemaManagerConnection;

use super::{bare::is_one_statement, refused::not_carried};

/// Runs `sql`, a text SQLite keeps or one made from it, when it is one
/// statement that starts with one of `starts` and nothing else. `what` names
/// it in the refusal. The only place of a rebuild that runs SQL as text:
/// sea has no way to read back a `CHECK`.
pub(super) async fn run_kept(
    db: &SchemaManagerConnection<'_>,
    table: &str,
    what: &str,
    sql: &str,
    starts: &[&str],
) -> Result<(), DbErr> {
    if !starts.iter().any(|start| is_one_statement(sql, start)) {
        return Err(not_carried(table, what));
    }
    db.execute_raw(Statement::from_string(DbBackend::Sqlite, sql))
        .await
        .map(|_| ())
}
