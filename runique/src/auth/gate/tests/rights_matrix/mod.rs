//! Every combination of rights, played through the real path: the rows of
//! `eihwaz_rights`, the loader a request uses, the gate, the write, its
//! history. What is expected is computed here from the rules alone
//! (`expected`), never with the code under test.
//!
//! Each scenario runs on SQLite and, when `.env.test` names their Docker
//! containers, on PostgreSQL and MySQL, in a database of its own that is
//! dropped and created again each time.
mod database;
mod expected;
mod subject;

mod columns;
mod delegation;
mod framework_tables;
mod groups;
mod ranks;
mod tables;

/// One test per engine for the scenario `$name`.
macro_rules! on_every_engine {
    ($($name:ident),+ $(,)?) => {$(
        mod $name {
            #[tokio::test]
            async fn on_sqlite() {
                super::$name(super::super::database::sqlite().await).await;
            }

            #[cfg(feature = "postgres")]
            #[tokio::test]
            async fn on_postgres() {
                if let Some(db) =
                    super::super::database::docker("DATABASE_URL_PG", stringify!($name)).await
                {
                    super::$name(db).await;
                }
            }

            #[cfg(feature = "mysql")]
            #[tokio::test]
            async fn on_mysql() {
                if let Some(db) =
                    super::super::database::docker("DATABASE_URL_MYSQL", stringify!($name)).await
                {
                    super::$name(db).await;
                }
            }
        }
    )+};
}
use on_every_engine;
