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
    column::{Fill, ParsedColumn},
    enum_column::EnumPlace,
    enum_type::ParsedEnum,
    index::{ParsedCondition, ParsedIndex},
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
}

#[cfg(test)]
mod enum_storage_tests {
    use super::EnumStorage;
    use crate::db::DatabaseEngine;

    #[test]
    fn only_postgresql_keeps_an_enum_as_an_object_of_the_database() {
        for (engine, storage) in [
            (DatabaseEngine::PostgreSQL, EnumStorage::Database),
            (DatabaseEngine::MySQL, EnumStorage::Text),
            (DatabaseEngine::SQLite, EnumStorage::Text),
        ] {
            assert_eq!(EnumStorage::of(&engine), storage, "{engine:?}");
        }
    }
}
