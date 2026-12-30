//! An empty database with the framework's tables, as the migrations create
//! them, and the notes the scenarios act on.
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Schema};

use super::subject::note;
use crate::{aliases::ADb, table_runique as tables};

async fn with_tables(conn: DatabaseConnection) -> ADb {
    for table in [
        tables::create_eihwaz_users_table(),
        tables::create_eihwaz_groups_table(),
        tables::create_eihwaz_users_groups_table(),
        tables::create_eihwaz_rights_table(),
        tables::create_eihwaz_history_table(),
        Schema::new(conn.get_database_backend()).create_table_from_entity(note::Entity),
    ] {
        conn.execute(&table).await.unwrap();
    }
    for index in [
        tables::create_rights_unique_per_group(),
        tables::create_rights_unique_per_account(),
    ] {
        conn.execute(&index).await.unwrap();
    }
    ADb::from_connection(conn)
}

pub(super) async fn sqlite() -> ADb {
    with_tables(Database::connect("sqlite::memory:").await.unwrap()).await
}

/// The database of `scenario`, whose name goes into the database's: 40
/// letters or so, MySQL stops at 64 in all. `None` when `key` isn't set: that
/// engine wasn't asked for.
#[cfg(any(feature = "postgres", feature = "mysql"))]
pub(super) async fn docker(key: &str, scenario: &str) -> Option<ADb> {
    use crate::auth::gate::account::rank::db_isolation::isolated_url;

    let Some(shared) = isolated_url(key).await else {
        eprintln!("SKIPPED: {key} is not set");
        return None;
    };
    let (server, rest) = shared.rsplit_once('/').expect("a database in the URL");
    let name = format!("{}_{scenario}", rest.split('?').next().unwrap_or(rest));
    let conn = Database::connect(&shared).await.expect("reachable");
    for sql in [
        format!("DROP DATABASE IF EXISTS {name}"),
        format!("CREATE DATABASE {name}"),
    ] {
        conn.execute_unprepared(&sql).await.unwrap();
    }
    conn.close().await.unwrap();
    let conn = Database::connect(format!("{server}/{name}")).await.unwrap();
    Some(with_tables(conn).await)
}
