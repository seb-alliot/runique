//! Database tracing: connection, query and slow query events.
use std::time::Duration;

use runique_i18n::keys;
use tracing::Level;

use crate::{
    log::{
        messages::{messages, write_line},
        millis, slow_query_level,
    },
    translation::t,
};

const TARGET: &str = "runique::log::db";

/// Database tracing.
#[derive(Debug, Clone, Default)]
pub struct DbTracing {
    /// Connection info (connecting / connected successfully / failure).
    pub connect: Option<Level>,
    /// Query-level events (errors surfaced by the framework).
    pub query: Option<Level>,
    /// Queries that last longer than `slow_after`: their SQL, never their values.
    pub slow: Option<Level>,
    /// How long a query lasts before `slow` says it. One second when unset.
    pub slow_after: Option<Duration>,
}

/// How long a query lasts before it is slow, unless `slow_after` says otherwise.
const SLOW_AFTER: Duration = Duration::from_secs(1);

impl DbTracing {
    /// The level of a query that lasted `elapsed`, `None` when it isn't slow.
    pub(in crate::log) fn level_of(&self, elapsed: Duration) -> Option<Level> {
        self.slow
            .filter(|_| elapsed >= self.slow_after.unwrap_or(SLOW_AFTER))
    }
    /// Creates a config with all database channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for connection events (connecting / connected successfully / failure).
    #[must_use]
    pub fn connect(mut self, level: Level) -> Self {
        self.connect = Some(level);
        self
    }
    /// Sets the level for query-level events (errors surfaced by the framework).
    #[must_use]
    pub fn query(mut self, level: Level) -> Self {
        self.query = Some(level);
        self
    }
    /// Sets the level for slow queries, on the connections Runique opens
    /// itself. One given to `with_database` keeps its own settings.
    #[must_use]
    pub fn slow(mut self, level: Level) -> Self {
        self.slow = Some(level);
        self
    }
    /// Sets how long a query lasts before [`slow`](DbTracing::slow) says it
    /// (one second by default).
    #[must_use]
    pub fn slow_after(mut self, duration: Duration) -> Self {
        self.slow_after = Some(duration);
        self
    }
    /// Enables every database channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.connect(Level::DEBUG)
            .query(Level::DEBUG)
            .slow(Level::DEBUG)
    }
}

messages! {
    fn reset_token_not_read(?error) [db.query] => keys::framework::database::log::READ_RESET_TOKEN;
    fn user_not_read_by_id(?error) [db.query] => keys::framework::auth::log::FIND_USER_BY_ID;
    fn user_not_read_by_username(?error) [db.query] => keys::framework::auth::log::FIND_USER_BY_USERNAME;
    fn user_not_read_by_email(?error) [db.query] => keys::framework::auth::log::FIND_USER_BY_EMAIL;
    fn connecting({engine}) [db.connect] => keys::framework::database::log::CONNECTING_DATABASE, "  {}";
    fn connected({engine}) [db.connect] => keys::framework::database::log::DATABASE_CONNECTED_SUCCESSFULLY;
    fn connection_failed() [ERROR] => keys::framework::database::log::DATABASE_CONNECTION_FAILED, "└──> {}";
    fn connection_failed_engine({engine}) [ERROR] => keys::framework::database::log::ENGINE, "   └──> {}";
    fn connection_failed_url({url}) [ERROR] => keys::framework::database::log::URL, "       └──> {}";
}

/// A query longer than `slow_after`: its SQL, never its values.
#[track_caller]
pub(crate) fn slow_query(elapsed: Duration, failed: bool, sql: &str) {
    if let Some(level) = slow_query_level(elapsed) {
        write_line!(
            level,
            [duration_ms = millis(elapsed), failed = failed, sql = %sql,],
            "{}",
            t(keys::framework::database::log::SLOW_QUERY)
        );
    }
}
