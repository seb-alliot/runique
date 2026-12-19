//! A database of its own for each run of a case, taken away once it is over.
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection};

/// A server the cases run on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Engine {
    Postgres,
    Mysql,
    Sqlite,
}

/// An empty database; `name` is the one it has on its server.
pub(super) struct Empty {
    pub(super) db: DatabaseConnection,
    server: Option<DatabaseConnection>,
    name: String,
}

async fn connect(address: &str) -> DatabaseConnection {
    // One connection: a database in memory is the one of its connection.
    let mut options = ConnectOptions::new(address);
    options.max_connections(1).sqlx_logging(false);
    Database::connect(options)
        .await
        .unwrap_or_else(|e| panic!("the database of the tests is unreachable: {e}"))
}

impl Empty {
    /// `None` when `.env.test` doesn't name the server.
    pub(super) async fn create(engine: Engine, name: &str) -> Option<Self> {
        let variable = match engine {
            Engine::Sqlite => {
                let db = connect("sqlite::memory:").await;
                db.execute_unprepared("PRAGMA foreign_keys = OFF")
                    .await
                    .unwrap();
                return Some(Self {
                    db,
                    server: None,
                    name: String::new(),
                });
            }
            Engine::Postgres => "DATABASE_URL_PG",
            Engine::Mysql => "DATABASE_URL_MYSQL",
        };
        let _ = dotenvy::from_filename("../.env.test");
        let Ok(address) = std::env::var(variable) else {
            eprintln!("skipped: {variable} is not set");
            return None;
        };
        let server = connect(&address).await;
        let name = format!("rq_case_{name}");
        server
            .execute_unprepared(&format!("DROP DATABASE IF EXISTS {name}"))
            .await
            .unwrap();
        // Two databases can't be copied from `template1` at once.
        let copied = if engine == Engine::Postgres {
            " TEMPLATE template0"
        } else {
            ""
        };
        server
            .execute_unprepared(&format!("CREATE DATABASE {name}{copied}"))
            .await
            .unwrap();
        let (start, _) = address.rsplit_once('/').unwrap();
        let db = connect(&format!("{start}/{name}")).await;
        Some(Self {
            db,
            server: Some(server),
            name,
        })
    }

    pub(super) async fn remove(self) {
        self.db.close().await.unwrap();
        if let Some(server) = self.server {
            server
                .execute_unprepared(&format!("DROP DATABASE {}", self.name))
                .await
                .unwrap();
        }
    }
}
