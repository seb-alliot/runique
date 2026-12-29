//! Database configuration and connection: `DatabaseConfig` and SeaORM connection helper.
pub mod adb;
pub mod builder;
pub mod config;
pub mod engine;
pub(crate) mod error;
pub mod sql_dialect;
#[cfg(feature = "test-utils")]
pub mod test_db;
pub(crate) mod url;
pub mod write;

pub use adb::ADb;
pub use builder::DatabaseConfigBuilder;
pub use config::DatabaseConfig;
pub use engine::DatabaseEngine;
#[cfg(feature = "test-utils")]
pub use test_db::RuniqueDb;
pub use write::DbWrite;
