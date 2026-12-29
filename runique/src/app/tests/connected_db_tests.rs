use sea_orm::DbBackend;

use super::connected_db_message;
use crate::{
    db::DatabaseConfig,
    translation::{keys::framework::server::info, tf},
};

/// The engine's name always leads, and the line follows what the
/// environment tells of the database: the two lines are not the same text.
#[test]
fn the_line_names_the_engine_and_the_database_the_environment_gives() {
    for (backend, name) in [
        (DbBackend::Sqlite, "Sqlite"),
        (DbBackend::Postgres, "Postgres"),
        (DbBackend::MySql, "MySql"),
    ] {
        let message = connected_db_message(backend);
        let expected = match DatabaseConfig::displayed_name() {
            Some(database) => tf(info::CONNECTED_DB, &[name.to_string(), database]),
            None => tf(info::CONNECTED_ENGINE, &[name.to_string()]),
        };
        assert_eq!(message, expected);
        assert!(message.contains(name), "{message}");
    }
    assert_ne!(
        connected_db_message(DbBackend::Sqlite),
        connected_db_message(DbBackend::Postgres)
    );
}
