//! Shared data types between migration utilities: parsed schemas, columns, FKs, indexes, diffs.

/// The type of a column in the database: the closed list of what a
/// migration can hold.
pub use runique_dsl::ColumnType;
/// What a foreign key does when the row it points to is deleted or updated.
pub use runique_dsl::ast::FkAction;

/// The common form of each type a migration acts on: what a model declares
/// and what a snapshot holds are both read into it. Each lives at the root
/// of its type's folder in `data`.
pub use crate::migration::data::{
    column::ParsedColumn,
    enum_column::EnumPlace,
    enum_type::ParsedEnum,
    index::ParsedIndex,
    key::{ParsedFk, RenamedKey},
    table::ParsedSchema,
};

/// How the database of a project keeps an enum: PostgreSQL as an object of
/// its own, a type to create, to rename, to give a value to and to drop;
/// MySQL and SQLite as text in the column, with nothing beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnumStorage {
    Text,
    Database,
}

impl EnumStorage {
    /// The one place an engine is turned into the way it keeps an enum: the
    /// master asks once, and what it hands on is never worked out again.
    pub fn of(engine: &crate::db::DatabaseEngine) -> Self {
        use crate::db::DatabaseEngine;
        match engine {
            DatabaseEngine::PostgreSQL => Self::Database,
            DatabaseEngine::MySQL | DatabaseEngine::SQLite => Self::Text,
        }
    }

    /// The same for a migration that runs, which only has its connection to
    /// ask; `None` for an engine Runique doesn't run on.
    pub(crate) fn of_backend(backend: sea_orm::DbBackend) -> Option<Self> {
        use sea_orm::DbBackend;
        match backend {
            DbBackend::Postgres => Some(Self::Database),
            DbBackend::MySql | DbBackend::Sqlite => Some(Self::Text),
            _ => None,
        }
    }
}

/// How a database lets the keys of an existing table change: PostgreSQL and
/// MySQL add and remove a key in place; SQLite refuses, the table would have
/// to be rebuilt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeySupport {
    InPlace,
    Refused,
}

impl KeySupport {
    /// For a migration that runs, by its connection; `None` for an engine
    /// Runique doesn't run on.
    pub(crate) fn of_backend(backend: sea_orm::DbBackend) -> Option<Self> {
        use sea_orm::DbBackend;
        match backend {
            DbBackend::Postgres | DbBackend::MySql => Some(Self::InPlace),
            DbBackend::Sqlite => Some(Self::Refused),
            _ => None,
        }
    }

    /// For `makemigrations`, by the engine of `.env`: the file is refused
    /// before it is written.
    pub(crate) fn of_engine(engine: &crate::db::DatabaseEngine) -> Self {
        use crate::db::DatabaseEngine;
        match engine {
            DatabaseEngine::PostgreSQL | DatabaseEngine::MySQL => Self::InPlace,
            DatabaseEngine::SQLite => Self::Refused,
        }
    }
}

#[cfg(test)]
mod enum_storage_tests {
    use sea_orm::DbBackend;

    use super::{EnumStorage, KeySupport};
    use crate::db::DatabaseEngine;

    #[test]
    fn only_sqlite_refuses_to_change_the_keys_of_an_existing_table() {
        assert_eq!(
            KeySupport::of_backend(DbBackend::Postgres),
            Some(KeySupport::InPlace)
        );
        assert_eq!(
            KeySupport::of_backend(DbBackend::MySql),
            Some(KeySupport::InPlace)
        );
        assert_eq!(
            KeySupport::of_backend(DbBackend::Sqlite),
            Some(KeySupport::Refused)
        );
    }

    // The command asks by the engine of the project, a migration that runs
    // by its connection: both say the same of each engine.
    #[test]
    fn only_postgresql_keeps_an_enum_as_an_object_of_the_database() {
        for (engine, backend, storage) in [
            (
                DatabaseEngine::PostgreSQL,
                DbBackend::Postgres,
                EnumStorage::Database,
            ),
            (DatabaseEngine::MySQL, DbBackend::MySql, EnumStorage::Text),
            (DatabaseEngine::SQLite, DbBackend::Sqlite, EnumStorage::Text),
        ] {
            assert_eq!(EnumStorage::of(&engine), storage, "{engine:?}");
            assert_eq!(
                EnumStorage::of_backend(backend),
                Some(storage),
                "{backend:?}"
            );
        }
    }
}
