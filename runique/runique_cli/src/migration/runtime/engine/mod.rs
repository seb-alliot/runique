//! Which engine a migration runs on, read on its open connection.
pub(crate) mod postgres;

use runique_i18n::tf;
use sea_orm::{ConnectionTrait, DbBackend, DbErr};
use sea_orm_migration::SchemaManager;

use crate::{
    db::DatabaseEngine,
    migration::{
        types::{EnumStorage, KeySupport},
        utils::engine_of_backend,
    },
};

pub(crate) fn backend(manager: &SchemaManager<'_>) -> DbBackend {
    manager.get_connection().get_database_backend()
}

/// The engine a migration runs on, by its connection: what the command
/// decides by the engine of the project, a migration decides by this one,
/// through the same rule.
fn engine(manager: &SchemaManager<'_>) -> Result<DatabaseEngine, DbErr> {
    let backend = backend(manager);
    engine_of_backend(backend).ok_or_else(|| unsupported(backend))
}

/// How the database a migration runs on keeps an enum.
pub(crate) fn enum_storage(manager: &SchemaManager<'_>) -> Result<EnumStorage, DbErr> {
    Ok(EnumStorage::of(&engine(manager)?))
}

/// How the database a migration runs on lets the keys of a table change.
pub(crate) fn key_support(manager: &SchemaManager<'_>) -> Result<KeySupport, DbErr> {
    Ok(KeySupport::of_engine(&engine(manager)?))
}

pub(crate) fn unsupported(backend: DbBackend) -> DbErr {
    DbErr::Custom(tf(
        runique_i18n::keys::cli::migrate::error::ENGINE_UNSUPPORTED,
        &[format!("{backend:?}")],
    ))
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use sea_orm::Database;

    use super::*;

    // The engine is the one of the open connection.
    #[tokio::test]
    async fn the_engine_is_read_on_the_connection() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        assert_eq!(backend(&SchemaManager::new(&db)), DbBackend::Sqlite);
    }

    // The refusal of an engine names it, and differs from one engine to the
    // next.
    #[test]
    fn an_unsupported_engine_is_named_in_the_error() {
        for engine in [DbBackend::Postgres, DbBackend::MySql, DbBackend::Sqlite] {
            let expected = DbErr::Custom(tf(
                runique_i18n::keys::cli::migrate::error::ENGINE_UNSUPPORTED,
                &[format!("{engine:?}")],
            ));
            assert_eq!(unsupported(engine).to_string(), expected.to_string());
            assert!(
                unsupported(engine)
                    .to_string()
                    .contains(&format!("{engine:?}"))
            );
        }
        assert_ne!(
            unsupported(DbBackend::Postgres).to_string(),
            unsupported(DbBackend::MySql).to_string()
        );
    }
}
