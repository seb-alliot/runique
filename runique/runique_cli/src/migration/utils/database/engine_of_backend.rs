use crate::db::DatabaseEngine;
use sea_orm::DbBackend;

/// The engine a migration that runs is connected to, by its connection;
/// `None` for an engine Runique doesn't run on. What the command decides by
/// the engine of the project, a migration decides through this, by the same
/// rule.
pub(crate) fn engine_of_backend(backend: DbBackend) -> Option<DatabaseEngine> {
    match backend {
        DbBackend::Postgres => Some(DatabaseEngine::PostgreSQL),
        DbBackend::MySql => Some(DatabaseEngine::MySQL),
        DbBackend::Sqlite => Some(DatabaseEngine::SQLite),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_connection_names_its_engine() {
        assert_eq!(
            engine_of_backend(DbBackend::Postgres),
            Some(DatabaseEngine::PostgreSQL)
        );
        assert_eq!(
            engine_of_backend(DbBackend::MySql),
            Some(DatabaseEngine::MySQL)
        );
        assert_eq!(
            engine_of_backend(DbBackend::Sqlite),
            Some(DatabaseEngine::SQLite)
        );
    }
}
