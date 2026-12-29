use runique_i18n::tf;
use sea_orm::{ConnectionTrait, DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{PostgresQueryBuilder, extension::postgres::Extension};

use crate::migration::runtime::engine::{backend, unsupported};

/// Creates the extension `name` of PostgreSQL, unless the database has it.
/// Most of them ask for a right the account of a site may not have: the
/// error then says how to go on.
pub async fn execute(manager: &SchemaManager<'_>, name: &str) -> Result<(), DbErr> {
    let engine = backend(manager);
    if engine != DbBackend::Postgres {
        return Err(unsupported(engine));
    }
    // sea-query writes the name as it is given, and `uuid-ossp` needs quotes.
    let create = Extension::create()
        .name(format!("\"{}\"", name.replace('"', "\"\"")))
        .if_not_exists()
        .to_string(PostgresQueryBuilder);
    manager
        .get_connection()
        .execute_unprepared(&create)
        .await
        .map(|_| ())
        .map_err(|error| {
            DbErr::Custom(tf(
                runique_i18n::keys::cli::migrate::error::EXTENSION_NOT_CREATED,
                &[name.to_string(), error.to_string()],
            ))
        })
}
