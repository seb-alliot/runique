//! Shared data types between migration utilities: parsed schemas, columns, FKs, indexes, diffs.

/// What a foreign key does when the row it points to is deleted or updated.
pub use runique_dsl::ast::FkAction;

/// The type of a column in the database: the closed list of what a
/// migration can hold.
pub use runique_dsl::ColumnType;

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

/// What a run does to an enum as a whole: it creates it, gives it another
/// name, or leaves it in place and changes its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EnumChange {
    Created,
    /// The enum the database has under [`EnumChanges::renamed_from`] takes
    /// the name the models give it now. Its values are another change.
    Renamed,
    #[default]
    Altered,
}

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
}

/// What brings an enum from its snapshot to what the models declare: the
/// output of the diff for an enum, as [`Changes`] is for a table.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnumChanges {
    pub name: String,
    /// What happens to the enum itself.
    pub change: EnumChange,
    /// The name the database has it under, when the run renames it.
    pub renamed_from: Option<String>,
    /// Its values as the models declare them.
    pub values: Vec<String>,
    /// (old value, new value).
    pub renamed_values: Vec<(String, String)>,
    pub added_values: Vec<String>,
    pub dropped_values: Vec<String>,
    /// Every column that uses the enum, as the models name them.
    pub places: Vec<EnumPlace>,
}

impl EnumChanges {
    /// True when there is nothing to migrate: an enum that exists already
    /// and whose values are the ones of its snapshot.
    pub fn is_empty(&self) -> bool {
        self.change == EnumChange::Altered
            && self.renamed_values.is_empty()
            && self.added_values.is_empty()
            && self.dropped_values.is_empty()
    }
}

/// What a table rename (`renamed_from` after `table:`, or on a list field)
/// brings to a table: its own rename, and the keys and indexes whose name
/// follows it. A table that only points to a renamed one has `keys` alone.
#[derive(Debug, Clone, Default)]
pub struct TableRenames {
    /// The table's former name.
    pub from: Option<String>,
    pub keys: Vec<RenamedKey>,
    /// (as it is in the database, as it is named now)
    pub indexes: Vec<(ParsedIndex, ParsedIndex)>,
}

impl TableRenames {
    pub fn is_empty(&self) -> bool {
        self.from.is_none() && self.keys.is_empty() && self.indexes.is_empty()
    }
}

/// What a run does to a table as a whole: it creates it, drops it, or
/// leaves it in place and changes what it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableChange {
    Created,
    #[default]
    Altered,
    Deleted,
}

/// The set of DDL operations needed to bring a table from one [`ParsedSchema`]
/// version to the next — the output of the diff step, consumed by the
/// migration file generators to render `up`/`down` bodies.
#[derive(Debug, Clone, Default)]
pub struct Changes {
    pub table_name: String,
    pub added_columns: Vec<ParsedColumn>,
    pub dropped_columns: Vec<ParsedColumn>, // <- CHANGED
    pub modified_columns: Vec<(ParsedColumn, ParsedColumn)>,
    /// Column renames via `[renamed_from: "old"]`: (old_name, new_name). Emitted as
    /// `ALTER TABLE … RENAME COLUMN` (PG/MySQL/SQLite all support it).
    pub renamed_columns: Vec<(String, String)>,
    /// The table rename this change carries or follows.
    pub renames: TableRenames,
    pub added_fks: Vec<ParsedFk>,
    pub dropped_fks: Vec<ParsedFk>,
    pub added_indexes: Vec<ParsedIndex>,
    pub dropped_indexes: Vec<ParsedIndex>,
    /// What happens to the table itself.
    pub table: TableChange,
}

impl Changes {
    /// True if this change set has no effect — a fresh migration would have
    /// nothing to write.
    pub fn is_empty(&self) -> bool {
        self.table == TableChange::Altered
            && self.added_columns.is_empty()
            && self.dropped_columns.is_empty()
            && self.modified_columns.is_empty()
            && self.renamed_columns.is_empty()
            && self.renames.is_empty()
            && self.added_fks.is_empty()
            && self.dropped_fks.is_empty()
            && self.added_indexes.is_empty()
            && self.dropped_indexes.is_empty()
    }
}

#[cfg(test)]
mod enum_storage_tests {
    use super::{EnumStorage, KeySupport};
    use crate::db::DatabaseEngine;
    use sea_orm::DbBackend;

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
