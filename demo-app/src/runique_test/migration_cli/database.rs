//! The throwaway database of a project, on the engine demo-app is compiled for.
use std::{path::Path, process::Command, sync::OnceLock};

use sea_orm::{ConnectionTrait, Database as SeaOrm, DatabaseConnection};

use super::console::root;

/// The reader the tests of the command compare their databases with.
#[path = "../../../../runique/runique_cli/src/migration/tests/cases/structure.rs"]
mod structure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Postgres,
    Mysql,
    Sqlite,
}

/// Same order of preference as `runique_test::ENV`.
#[cfg(feature = "postgres")]
pub const ENGINE: Engine = Engine::Postgres;
#[cfg(all(feature = "mysql", not(feature = "postgres")))]
pub const ENGINE: Engine = Engine::Mysql;
#[cfg(all(feature = "sqlite", not(any(feature = "postgres", feature = "mysql"))))]
pub const ENGINE: Engine = Engine::Sqlite;

impl Engine {
    /// Its name in `DB_ENGINE`, in the features of `runique` and in
    /// `docker-compose.yml`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::Mysql => "mysql",
            Self::Sqlite => "sqlite",
        }
    }

    /// The server's address, `None` for SQLite.
    fn server(self) -> Option<&'static str> {
        match self {
            Self::Postgres => Some("postgres://runique:runique_test@localhost:5433"),
            Self::Mysql => Some("mysql://runique:runique_test@localhost:3307"),
            Self::Sqlite => None,
        }
    }
}

pub struct Database {
    name: String,
    pub url: String,
}

impl Database {
    /// An empty database. `folder` holds the file of a SQLite one.
    pub async fn create(name: &str, folder: &Path) -> Self {
        let name = format!("migration_cli_{name}");
        let Some(server) = ENGINE.server() else {
            let url = format!("sqlite://{}?mode=rwc", folder.join("data.db").display());
            return Self { name, url };
        };
        start_server();
        let database = Self {
            url: format!("{server}/{name}"),
            name,
        };
        database.remove().await;
        let created = format!("CREATE DATABASE {}", database.name);
        on_server(server, &created).await;
        database
    }

    /// Nothing for SQLite, whose file goes with the folder.
    pub async fn remove(&self) {
        if let Some(server) = ENGINE.server() {
            let force = match ENGINE {
                Engine::Postgres => " WITH (FORCE)",
                _ => "",
            };
            let dropped = format!("DROP DATABASE IF EXISTS {}{force}", self.name);
            on_server(server, &dropped).await;
        }
    }

    pub async fn connect(&self) -> DatabaseConnection {
        connect(&self.url).await
    }

    /// Every column, index, key and enum type, one per line.
    pub async fn structure(&self) -> Vec<String> {
        let db = self.connect().await;
        let mut lines: Vec<String> = structure::structure(&db)
            .await
            .into_iter()
            // PostgreSQL keeps `NULL::type` where a default was removed.
            .map(|line| match line.split_once(" default=NULL::") {
                Some((column, _)) => format!("{column} default=-"),
                None => line,
            })
            .collect();
        lines.sort();
        lines
    }

    /// The first column of the rows `request` gives.
    pub async fn read(&self, request: &str) -> Vec<String> {
        let db = self.connect().await;
        structure::read::<1>(&db, request)
            .await
            .into_iter()
            .map(|[value]| value)
            .collect()
    }
}

async fn connect(url: &str) -> DatabaseConnection {
    SeaOrm::connect(url)
        .await
        .unwrap_or_else(|error| panic!("the test database doesn't answer: {error}"))
}

/// Runs `request` from the database the container is created with.
async fn on_server(server: &str, request: &str) {
    connect(&format!("{server}/runique_test"))
        .await
        .execute_unprepared(request)
        .await
        .unwrap_or_else(|error| panic!("{request}: {error}"));
}

/// Starts the engine's container once, and waits until it answers.
fn start_server() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        let done = Command::new("docker")
            .args(["compose", "up", "-d", "--wait", ENGINE.name()])
            .current_dir(root())
            .status()
            .expect("docker is installed");
        assert!(done.success(), "the {} container starts", ENGINE.name());
    });
}
