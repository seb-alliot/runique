//! Which engine a migration runs on, read on its open connection.
pub(crate) mod postgres;
pub(crate) mod server;
pub(crate) mod sqlite;
pub(crate) mod text;

use runique_i18n::tf;
use sea_orm::{ConnectionTrait, DbBackend, DbErr};
use sea_orm_migration::SchemaManager;

pub(crate) fn backend(manager: &SchemaManager<'_>) -> DbBackend {
    manager.get_connection().get_database_backend()
}

pub(crate) fn unsupported(backend: DbBackend) -> DbErr {
    DbErr::Custom(tf(
        runique_i18n::keys::cli::migrate::error::ENGINE_UNSUPPORTED,
        &[format!("{backend:?}")],
    ))
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use super::*;
    use sea_orm::Database;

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
