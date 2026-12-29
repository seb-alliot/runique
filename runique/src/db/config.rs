//! Database configuration and connection management.
//!
//! This module provides flexible configuration for connecting to different
//! databases (PostgreSQL, MySQL, SQLite) via SeaORM.
#![doc = include_str!("../../doc-tests/db/db_config_module.md")]
use std::{env, time::Duration};

use dotenvy::dotenv;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use serde::{Deserialize, Serialize};
use tracing::log::LevelFilter;

use super::{
    builder::DatabaseConfigBuilder,
    engine::{DatabaseEngine, verify_database_driver},
    url::{
        DEFAULT_SQLITE_FILE, KeysState, UrlState, database_name, keys_state, mask_password,
        redact_url, sqlite_address, url_state,
    },
};
use crate::{
    config::env::flag_from,
    translation::{t, tf},
};

/// Advanced database configuration.
///
/// Contains all parameters needed to establish and manage a database
/// connection, including connection pools and timeouts.
#[doc = include_str!("../../doc-tests/db/db_config_advanced.md")]
#[derive(Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database connection URL
    // Holds the password in plain text, so it's never serialized and the hand-written `Debug` masks it.
    #[serde(skip_serializing)]
    pub url: String,
    /// Database type (PostgreSQL, MySQL, SQLite)
    pub engine: DatabaseEngine,
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Minimum number of connections in the pool
    pub min_connections: u32,
    /// Timeout for establishing a connection
    pub connect_timeout: Duration,
    /// Timeout for acquiring a connection from the pool
    pub acquire_timeout: Duration,
    /// Idle duration before closing a connection
    pub idle_timeout: Duration,
    /// Maximum lifetime of a connection
    pub max_lifetime: Duration,
    /// Enable or disable SQL logging
    pub sqlx_logging: bool,
    /// What [`connect`](Self::connect) falls back on when this address doesn't
    /// answer: the configuration the `DB_*` keys give, or why they give none.
    /// Only set when the address comes from `DATABASE_URL`.
    #[serde(skip)]
    pub(crate) fallback: Option<Result<Box<DatabaseConfig>, String>>,
    /// What [`connect`](Self::connect) tells the developer about the way this
    /// configuration was chosen.
    #[serde(skip)]
    pub(crate) notice: Option<Notice>,
}

/// Why a configuration is not the one `DATABASE_URL` asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Notice {
    /// `DATABASE_URL` is incomplete (the reason, as a translation key): the
    /// `DB_*` keys are used instead.
    UrlIncomplete(&'static str),
    /// `DATABASE_URL` asks for SQLite without naming a file: the default one.
    SqliteDefaultFile,
}

impl DatabaseConfig {
    /// Creates a configuration from a connection URL.
    ///
    /// The database type is automatically detected from the URL.
    /// Default values are used for other parameters.
    ///
    /// # Arguments
    ///
    /// * `url` - Connection URL (e.g., "sqlite://db.sqlite", "postgres://user:pass@host/db")
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use runique::prelude::DatabaseConfig;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// // SQLite
    /// let config = DatabaseConfig::from_url("sqlite://app.db")?.build();
    ///
    /// // PostgreSQL
    /// let config = DatabaseConfig::from_url("postgres://user:pass@localhost/mydb")?
    ///     .max_connections(100)
    ///     .build();
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if the URL is invalid or unsupported.
    pub fn from_url(url: impl Into<String>) -> Result<DatabaseConfigBuilder, String> {
        let url = url.into();
        let engine = DatabaseEngine::detect_from_url(&url)?;
        let url = if engine == DatabaseEngine::SQLite {
            sqlite_address(&url)
        } else {
            url
        };

        Ok(DatabaseConfigBuilder {
            config: DatabaseConfig {
                url,
                engine,
                // Small on purpose: a first connection to a server can take
                // longer than half a second in a debug build, and one site
                // must not hold the whole server (100 connections by default
                // on PostgreSQL). A busy site raises them in its `.env`.
                max_connections: 10,
                min_connections: 2,
                connect_timeout: Duration::from_secs(2),
                acquire_timeout: Duration::from_secs(5),
                idle_timeout: Duration::from_secs(300),
                max_lifetime: Duration::from_secs(3600),
                sqlx_logging: false,
                fallback: None,
                notice: None,
            },
        })
    }

    /// Creates a configuration from environment variables.
    ///
    /// Reads configuration from a `.env` file or system environment variables.
    ///
    /// # Environment Variables
    ///
    /// **Connection (URL directe, prioritaire)**
    /// - `DATABASE_URL` - Full connection URL (e.g., `postgres://user:pass@host/db`). Takes priority over all component variables. Compatible with `sea-orm-cli`.
    ///
    /// **Connection (variables composantes)**
    /// - `DB_ENGINE` - Database type: `postgres`, `mysql`, `sqlite` (default: `sqlite`)
    /// - `DB_USER` - Username (required for non-SQLite)
    /// - `DB_PASSWORD` - Password (required for non-SQLite)
    /// - `DB_HOST` - Host (default: `localhost`)
    /// - `DB_PORT` - Port (default: `5432` for PostgreSQL, `3306` for MySQL)
    /// - `DB_NAME` - Database name (default: `local_base.sqlite` for SQLite)
    ///
    /// **Connection pool**
    /// - `DB_MAX_CONNECTIONS` - Maximum pool size (default: `10`)
    /// - `DB_MIN_CONNECTIONS` - Minimum pool size (default: `2`)
    ///
    /// **Timeouts (in seconds)**
    /// - `DB_CONNECT_TIMEOUT` - Connection timeout (default: `2`)
    /// - `DB_ACQUIRE_TIMEOUT` - Pool acquire timeout in milliseconds (default: `5000`)
    /// - `DB_IDLE_TIMEOUT` - Idle connection lifetime (default: `300`)
    /// - `DB_MAX_LIFETIME` - Maximum connection lifetime (default: `3600`)
    ///
    /// **Logging**
    /// - `DB_LOGGING` - Log every SQL query at `DEBUG`, without its values: `true` / `false` (default: `false`)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use runique::prelude::DatabaseConfig;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = DatabaseConfig::from_env()?.build();
    /// let db = config.connect().await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if required variables are missing.
    pub fn from_env() -> Result<DatabaseConfigBuilder, String> {
        dotenv().ok();
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Same as [`from_env`](Self::from_env), but reads each variable through
    /// `get` instead of the process environment. The test builder relies on it
    /// to read an env file without modifying the environment, which isn't safe
    /// while other test threads may be reading it.
    ///
    /// # Errors
    ///
    /// Returns an error if required variables are missing.
    pub fn from_lookup(
        get: impl Fn(&str) -> Option<String>,
    ) -> Result<DatabaseConfigBuilder, String> {
        // One rule for every caller. `DATABASE_URL` is read first; the
        // `DB_*` keys take over when it is absent or incomplete, and stand
        // by as a fallback when it is complete.
        let (url, fallback, notice) = match (url_state(&get), keys_state(&get)) {
            (UrlState::Complete(url), KeysState::Filled(keys)) => (url, Some(Ok(keys)), None),
            (UrlState::Complete(url), KeysState::Unusable(why)) => (url, Some(Err(why)), None),
            (UrlState::Complete(url), KeysState::Empty) => (url, None, None),
            (UrlState::Incomplete(reason), KeysState::Filled(keys)) => {
                (keys, None, Some(Notice::UrlIncomplete(reason)))
            }
            (UrlState::SqliteWithoutFile, KeysState::Filled(keys)) => (
                keys,
                None,
                Some(Notice::UrlIncomplete(
                    runique_i18n::keys::framework::database::error::REASON_SQLITE_NO_FILE,
                )),
            ),
            (UrlState::Incomplete(reason), KeysState::Unusable(why)) => {
                return Err(tf(
                    runique_i18n::keys::framework::database::error::URL_INCOMPLETE_KEYS_UNUSABLE,
                    &[t(reason).into_owned(), why],
                ));
            }
            (UrlState::SqliteWithoutFile, KeysState::Unusable(why)) => {
                return Err(tf(
                    runique_i18n::keys::framework::database::error::URL_INCOMPLETE_KEYS_UNUSABLE,
                    &[
                        t(runique_i18n::keys::framework::database::error::REASON_SQLITE_NO_FILE)
                            .into_owned(),
                        why,
                    ],
                ));
            }
            // No SQLite by default after an address that aimed at a server.
            (UrlState::Incomplete(reason), KeysState::Empty) => {
                return Err(tf(
                    runique_i18n::keys::framework::database::error::URL_INCOMPLETE_NO_KEYS,
                    &[t(reason)],
                ));
            }
            // The address itself asked for SQLite: only the file name misses.
            (UrlState::SqliteWithoutFile, KeysState::Empty) => (
                format!("sqlite://{DEFAULT_SQLITE_FILE}?mode=rwc"),
                None,
                Some(Notice::SqliteDefaultFile),
            ),
            (UrlState::Absent, KeysState::Filled(keys)) => (keys, None, None),
            (UrlState::Absent, KeysState::Unusable(why)) => return Err(why),
            // Nothing set at all: SQLite, as the documentation says.
            (UrlState::Absent, KeysState::Empty) => (
                format!("sqlite://{DEFAULT_SQLITE_FILE}?mode=rwc"),
                None,
                None,
            ),
        };

        let mut builder = Self::from_url(url)?;

        if let Some(v) = get("DB_MAX_CONNECTIONS")
            && let Ok(n) = v.parse::<u32>()
        {
            builder.config.max_connections = n;
        }
        if let Some(v) = get("DB_MIN_CONNECTIONS")
            && let Ok(n) = v.parse::<u32>()
        {
            builder.config.min_connections = n;
        }
        if let Some(v) = get("DB_CONNECT_TIMEOUT")
            && let Ok(n) = v.parse::<u64>()
        {
            builder.config.connect_timeout = Duration::from_secs(n);
        }
        if let Some(v) = get("DB_ACQUIRE_TIMEOUT")
            && let Ok(n) = v.parse::<u64>()
        {
            builder.config.acquire_timeout = Duration::from_millis(n);
        }
        if let Some(v) = get("DB_IDLE_TIMEOUT")
            && let Ok(n) = v.parse::<u64>()
        {
            builder.config.idle_timeout = Duration::from_secs(n);
        }
        if let Some(v) = get("DB_MAX_LIFETIME")
            && let Ok(n) = v.parse::<u64>()
        {
            builder.config.max_lifetime = Duration::from_secs(n);
        }
        if let Some(v) = get("DB_LOGGING") {
            builder.config.sqlx_logging = flag_from(&v).unwrap_or(false);
        }

        // The fallback connects with the same pool and timeouts.
        builder.config.fallback = fallback.map(|keys| {
            keys.and_then(|url| {
                let mut config = Self::from_url(url)?.build();
                config.max_connections = builder.config.max_connections;
                config.min_connections = builder.config.min_connections;
                config.connect_timeout = builder.config.connect_timeout;
                config.acquire_timeout = builder.config.acquire_timeout;
                config.idle_timeout = builder.config.idle_timeout;
                config.max_lifetime = builder.config.max_lifetime;
                config.sqlx_logging = builder.config.sqlx_logging;
                Ok(Box::new(config))
            })
        });
        builder.config.notice = notice;

        Ok(builder)
    }

    /// Establishes a connection to the database.
    ///
    /// Creates a connection pool configured according to this `DatabaseConfig`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use runique::prelude::DatabaseConfig;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = DatabaseConfig::from_env()?.build();
    /// let db = config.connect().await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// - Returns an error if the driver is not enabled (missing Cargo feature)
    /// - Returns an error if the connection fails
    pub async fn connect(&self) -> Result<DatabaseConnection, DbErr> {
        self.connect_resolved().await.map(|(conn, _)| conn)
    }

    /// The same pool size for this configuration and its fallback: a command
    /// or a test that only ever needs one connection.
    pub fn pool(&mut self, max: u32, min: u32) {
        self.max_connections = max;
        self.min_connections = min;
        if let Some(Ok(keys)) = &mut self.fallback {
            keys.max_connections = max;
            keys.min_connections = min;
        }
    }

    /// Connects, and says which configuration answered: this one, or the one
    /// of the `DB_*` keys when the address of `DATABASE_URL` didn't (the two
    /// may name the same database: the second try then tells whether the
    /// failure came from the address). The developer is told on the console.
    pub async fn connect_resolved(&self) -> Result<(DatabaseConnection, &DatabaseConfig), DbErr> {
        match &self.notice {
            Some(Notice::UrlIncomplete(reason)) => {
                eprintln!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::database::error::URL_INCOMPLETE_USING_KEYS,
                        &[t(reason)]
                    )
                );
            }
            Some(Notice::SqliteDefaultFile) => {
                eprintln!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::database::error::URL_SQLITE_DEFAULT_FILE,
                        &[DEFAULT_SQLITE_FILE]
                    )
                );
            }
            None => {}
        }
        let first = match self.connect_once().await {
            Ok(conn) => {
                if let Some(Notice::UrlIncomplete(reason)) = &self.notice {
                    eprintln!(
                        "{}",
                        tf(
                            runique_i18n::keys::framework::database::info::URL_INCOMPLETE_REMINDER,
                            &[t(reason)]
                        )
                    );
                }
                return Ok((conn, self));
            }
            Err(error) => error,
        };
        match &self.fallback {
            None => Err(first),
            Some(Err(why)) => Err(DbErr::Custom(tf(
                runique_i18n::keys::framework::database::error::URL_FAILED_KEYS_UNUSABLE,
                &[first.to_string(), why.clone()],
            ))),
            Some(Ok(keys)) => {
                eprintln!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::database::error::URL_FAILED_TRYING_KEYS,
                        &[&first]
                    )
                );
                let conn = keys.connect_once().await?;
                Ok((conn, keys.as_ref()))
            }
        }
    }

    async fn connect_once(&self) -> Result<DatabaseConnection, DbErr> {
        if let Some(level) = crate::log::log_level!(db.connect) {
            crate::runique_log!(
                level,
                "  {}",
                crate::translation::tf(
                    runique_i18n::keys::framework::database::log::CONNECTING_DATABASE,
                    &[self.engine.name()]
                )
            );
        }

        verify_database_driver(&self.engine).map_err(DbErr::Custom)?;

        let mut opt = ConnectOptions::new(&self.url);

        match self.engine {
            DatabaseEngine::SQLite => {
                opt.max_connections(1).min_connections(1);
            }
            _ => {
                opt.max_connections(self.max_connections)
                    .min_connections(self.min_connections);
            }
        }

        opt.connect_timeout(self.connect_timeout)
            .acquire_timeout(self.acquire_timeout)
            .idle_timeout(self.idle_timeout)
            .max_lifetime(self.max_lifetime)
            .sqlx_logging(self.sqlx_logging)
            .sqlx_logging_level(LevelFilter::Debug);

        match Database::connect(opt).await {
            Ok(mut conn) => {
                watch_slow_queries(&mut conn);
                if let Some(level) = crate::log::log_level!(db.connect) {
                    crate::runique_log!(
                        level,
                        "{}",
                        crate::translation::tf(
                            runique_i18n::keys::framework::database::log::DATABASE_CONNECTED_SUCCESSFULLY,
                            &[self.engine.name()]
                        )
                    );
                }
                Ok(conn)
            }
            Err(e) => {
                tracing::error!(
                    "└──> {}",
                    crate::translation::t(
                        runique_i18n::keys::framework::database::log::DATABASE_CONNECTION_FAILED
                    )
                );
                tracing::error!(
                    "   └──> {}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::database::log::ENGINE,
                        &[self.engine.name()]
                    )
                );
                tracing::error!(
                    "       └──> {}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::database::log::URL,
                        &[mask_password(&self.url)]
                    )
                );
                Err(redact_url(e, &self.url))
            }
        }
    }
}

/// Says the queries of `conn` that last too long (`db.slow`): their SQL, whose
/// values stay out of the logs. The channel is read at each query, since an
/// application often connects before its builder sets the logs.
fn watch_slow_queries(conn: &mut DatabaseConnection) {
    conn.set_metric_callback(|query| {
        if let Some(level) = crate::log::slow_query_level(query.elapsed) {
            crate::runique_log!(
                level,
                duration_ms = crate::log::millis(query.elapsed),
                failed = query.failed,
                sql = %query.statement.sql,
                "{}", t(runique_i18n::keys::framework::database::log::SLOW_QUERY)
            );
        }
    });
}

impl DatabaseConfig {
    /// The name of the database this configuration connects to, read from its
    /// URL: what follows the host for a server (or `?dbname=` on PostgreSQL),
    /// the file for SQLite. `None` when the URL names none, or when it can be
    /// read two ways (see [`database_name`]).
    pub(crate) fn database_name(&self) -> Option<String> {
        database_name(&self.url, &self.engine)
    }

    /// The name the startup message shows: the one of the configuration the
    /// environment gives, read the way [`from_env`](Self::from_env) connects
    /// (`DATABASE_URL` first, then the `DB_*` keys, then SQLite's default
    /// file). `None` when the environment gives no usable configuration.
    pub(crate) fn displayed_name() -> Option<String> {
        Self::from_env().ok()?.build().database_name()
    }
}

impl std::fmt::Debug for DatabaseConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatabaseConfig")
            .field("url", &mask_password(&self.url))
            .field("engine", &self.engine)
            .field("max_connections", &self.max_connections)
            .field("min_connections", &self.min_connections)
            .field("connect_timeout", &self.connect_timeout)
            .field("acquire_timeout", &self.acquire_timeout)
            .field("idle_timeout", &self.idle_timeout)
            .field("max_lifetime", &self.max_lifetime)
            .field("sqlx_logging", &self.sqlx_logging)
            .finish()
    }
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
