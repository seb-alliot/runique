//! Database tracing: connection, query and slow query events.
use std::time::Duration;

use runique_i18n::keys;
use tracing::Level;

use crate::{
    log::{
        messages::{messages, write_line},
        millis, slow_query_level,
        themes::channels::channels,
    },
    translation::t,
};

const TARGET: &str = "runique::log::db";

channels! {
    /// Database tracing.
    DbTracing {
        /// Connection info (connecting / connected successfully / failure).
        connect: Useful,
        /// Query-level events (errors surfaced by the framework).
        query: Useful,
        /// Queries that last longer than `slow_after`: their SQL, never their values.
        /// Only on the connections Runique opens itself: one given to
        /// `with_database` keeps its own settings.
        slow: Useful,
    }
    settings {
        /// How long a query lasts before `slow` says it. One second when unset.
        slow_after: Duration,
    }
}

/// How long a query lasts before it is slow, unless `slow_after` says otherwise.
const SLOW_AFTER: Duration = Duration::from_secs(1);

impl DbTracing {
    /// The level of a query that lasted `elapsed`, `None` when it isn't slow.
    pub(in crate::log) fn level_of(&self, elapsed: Duration) -> Option<Level> {
        self.slow
            .filter(|_| elapsed >= self.slow_after.unwrap_or(SLOW_AFTER))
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
