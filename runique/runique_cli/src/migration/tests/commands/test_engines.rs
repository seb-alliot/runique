//! The engines the commands are tested on, each with a database of its own.
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

use sea_orm::ConnectionTrait;

use super::{super::*, database_first::metadata_with};
use crate::{
    atomic::tests::TempDir,
    master::{BuilderMaster, Command, Paths},
    migration::builder_data::read::collect_data::snapshots::*,
};

/// An engine a test of the command runs on, and the database it connects
/// to: one of its own, so that the migrations a test records there
/// (`seaql_migrations`) are never found by another.
pub(super) struct TestEngine {
    pub(super) engine: DatabaseEngine,
    pub(super) url: String,
    pub(super) features: &'static [&'static str],
    /// What holds the database, taken away with it once the test is over.
    _own: OwnDatabase,
}

/// The database of one test, removed when the test ends, failed or not.
enum OwnDatabase {
    /// The folder of the SQLite file, removed when it is dropped.
    File(#[allow(dead_code)] TempDir),
    /// The database `name`, created on the server `admin` connects to.
    Server { admin: String, name: String },
}

impl Drop for OwnDatabase {
    fn drop(&mut self) {
        if let Self::Server { admin, name } = self {
            block_on(drop_database(admin, name));
        }
    }
}

impl TestEngine {
    pub(super) fn sqlite() -> Self {
        let dir = TempDir::new();
        Self {
            engine: DatabaseEngine::SQLite,
            url: sqlite_url(&dir.join("test.sqlite")),
            features: &["orm", "sqlite"],
            _own: OwnDatabase::File(dir),
        }
    }

    /// PostgreSQL, in a database of its own for the test `test`; `None`
    /// without the address of the server.
    pub(super) fn postgres(test: &str) -> Option<Self> {
        Self::on_server(
            DatabaseEngine::PostgreSQL,
            "DATABASE_URL_PG",
            &["orm", "postgres"],
            test,
        )
    }

    /// MySQL, in a database of its own for the test `test`; `None` without
    /// the address of the server.
    pub(super) fn mysql(test: &str) -> Option<Self> {
        Self::on_server(
            DatabaseEngine::MySQL,
            "DATABASE_URL_MYSQL",
            &["orm", "mysql"],
            test,
        )
    }

    /// `engine`, in a database of its own for the test `test` on the server
    /// whose address `variable` holds; `None` without it.
    fn on_server(
        engine: DatabaseEngine,
        variable: &str,
        features: &'static [&'static str],
        test: &str,
    ) -> Option<Self> {
        let (url, own) = own_database(variable, test)?;
        Some(Self {
            engine,
            url,
            features,
            _own: own,
        })
    }
}

/// The address of the SQLite base `file`, as the connection rule writes it:
/// a Windows path is encoded there, and SeaORM reads no other form of it.
pub(super) fn sqlite_url(file: &Path) -> String {
    crate::db::DatabaseConfig::from_url(format!("sqlite://{}?mode=rwc", file.display()))
        .unwrap()
        .build()
        .url
}

/// `name` in `folder`, as the command shows a file it found there: the folder
/// as it was given, then the separator of the system (`\` on Windows).
pub(super) fn shown_in(folder: &str, name: &str) -> String {
    Path::new(folder).join(name).display().to_string()
}

/// The snapshot `name` (its path under `snapshots/`, a table's alone, in
/// `snapshots/tables/`), as the command shows it.
pub(super) fn shown_snapshot(path: &str, name: &str) -> String {
    match name.rsplit_once('/') {
        Some((folder, file)) => shown_in(&format!("{path}/snapshots/{folder}"), file),
        None => shown_in(&snapshot_dir(path), name),
    }
}

pub(super) fn block_on<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work)
}

/// A database of its own for the test `test`, on the server `key` names:
/// its address, and what removes it once the test is over. Created empty,
/// whatever an earlier run that was killed left under the same name. Named
/// after where this crate is built too: cargo-mutants tests several copies
/// of the workspace at once, which would write in each other's.
fn own_database(key: &str, test: &str) -> Option<(String, OwnDatabase)> {
    let _ = dotenvy::from_filename("../.env.test");
    let base = std::env::var(key).ok()?;
    let (server, rest) = base.rsplit_once('/')?;
    let (name, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut copy = DefaultHasher::new();
    (env!("CARGO_MANIFEST_DIR"), test).hash(&mut copy);
    let own = format!("{name}_cli_{:016x}", copy.finish());
    let url = if query.is_empty() {
        format!("{server}/{own}")
    } else {
        format!("{server}/{own}?{query}")
    };
    block_on(async {
        drop_database(&base, &own).await;
        let admin = sea_orm::Database::connect(&base)
            .await
            .unwrap_or_else(|e| panic!("{key} is set but its database is unreachable: {e}"));
        admin
            .execute_unprepared(&format!("CREATE DATABASE {own}"))
            .await
            .unwrap_or_else(|e| panic!("{key}: the database of `{test}` is not created: {e}"));
        let _ = admin.close().await;
    });
    Some((
        url,
        OwnDatabase::Server {
            admin: base,
            name: own,
        },
    ))
}

/// Removes the database `name` from the server `admin` connects to, with
/// whatever is still connected to it. Never fails: it also runs when a test
/// does.
async fn drop_database(admin: &str, name: &str) {
    let Ok(db) = sea_orm::Database::connect(admin).await else {
        return;
    };
    // PostgreSQL refuses to drop a database something is connected to.
    let statement = match admin.starts_with("postgres") {
        true => format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"),
        false => format!("DROP DATABASE IF EXISTS {name}"),
    };
    let _ = db.execute_unprepared(&statement).await;
    let _ = db.close().await;
}

/// The database of `engine` as a project that applied nothing finds it: a
/// test that goes through several projects gives each one this.
pub(super) fn nothing_applied(engine: &TestEngine) {
    block_on(async {
        let db = sea_orm::Database::connect(&engine.url).await.unwrap();
        sea_orm_migration::SchemaManager::new(&db)
            .drop_table(
                sea_orm_migration::prelude::Table::drop()
                    .table(sea_orm_migration::seaql_migrations::Entity)
                    .if_exists()
                    .to_owned(),
            )
            .await
            .unwrap();
        db.close().await.unwrap();
    });
}

/// Records every migration of the `lib.rs` of `path` in the database of
/// `engine`, as the migration crate does once it ran them.
pub(super) fn record_in_database(path: &str, engine: &TestEngine) {
    let modules = lib_modules(path).unwrap();
    block_on(async {
        let db = sea_orm::Database::connect(&engine.url).await.unwrap();
        let mut table = sea_orm::Schema::new(db.get_database_backend())
            .create_table_from_entity(sea_orm_migration::seaql_migrations::Entity);
        table.if_not_exists();
        db.execute(&table).await.unwrap();
        let known = crate::migration::utils::migration_status::collect_data::applied::read(&db)
            .await
            .unwrap();
        for module in modules.iter().filter(|module| !known.contains(module)) {
            sea_orm::ActiveModelTrait::insert(
                sea_orm_migration::seaql_migrations::ActiveModel {
                    version: sea_orm::Set(module.clone()),
                    applied_at: sea_orm::Set(0),
                },
                &db,
            )
            .await
            .unwrap();
        }
        db.close().await.unwrap();
    });
}

/// `makemigrations` as the command runs it: through the master, connected to
/// the database of `engine`.
pub(super) fn run_on(
    entities_path: &str,
    migrations_path: &str,
    force: bool,
    engine: &TestEngine,
) -> Result<()> {
    run_with(entities_path, migrations_path, force, engine, &[])
}

/// [`run_on`], in a project whose `runique` also has `features`.
pub(super) fn run_with(
    entities_path: &str,
    migrations_path: &str,
    force: bool,
    engine: &TestEngine,
    features: &[&str],
) -> Result<()> {
    let url = engine.url.clone();
    let features: Vec<&str> = engine.features.iter().chain(features).copied().collect();
    let metadata = metadata_with(&features);
    block_on(
        BuilderMaster::new()
            .env(move |key: &str| (key == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force },
                Some(paths(entities_path, migrations_path)),
            ),
    )
}

/// The two folders a command is given.
pub(super) fn paths(entities: &str, migrations: &str) -> Paths {
    Paths {
        entities: entities.to_string(),
        migrations: migrations.to_string(),
    }
}

/// Runs the test on the three engines. PostgreSQL and MySQL need the
/// databases of `docker compose`: without their address, the test says so.
macro_rules! on_every_engine {
    ($test:ident) => {
        mod $test {
            #[cfg(feature = "sqlite")]
            #[test]
            fn sqlite() {
                super::$test(&super::TestEngine::sqlite());
            }

            #[cfg(feature = "postgres")]
            #[test]
            fn postgres() {
                match super::TestEngine::postgres(module_path!()) {
                    Some(engine) => super::$test(&engine),
                    None => eprintln!("skipped: DATABASE_URL_PG is not set"),
                }
            }

            #[cfg(feature = "mysql")]
            #[test]
            fn mysql() {
                match super::TestEngine::mysql(module_path!()) {
                    Some(engine) => super::$test(&engine),
                    None => eprintln!("skipped: DATABASE_URL_MYSQL is not set"),
                }
            }
        }
    };
}
