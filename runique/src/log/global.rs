//! The configuration of the application, and the functions that read it.
use std::sync::{Arc, RwLock};

use tracing::Level;

use super::RuniqueLog;

static LOG_CONFIG: RwLock<Option<Arc<RuniqueLog>>> = RwLock::new(None);

/// Initializes the log configuration, called once during `build()`.
/// Silent no-op if already initialized.
pub fn log_init(config: RuniqueLog) {
    if let Ok(mut guard) = LOG_CONFIG.write()
        && guard.is_none()
    {
        *guard = Some(Arc::new(config));
    }
}

/// Returns the active log configuration.
/// Returns an empty config (all disabled) if `log_init` hasn't been called.
pub fn get_log() -> Arc<RuniqueLog> {
    LOG_CONFIG
        .read()
        .ok()
        .and_then(|g| g.as_ref().cloned())
        .unwrap_or_default()
}

/// Reads one level of the active configuration in place: asked several times
/// per request, it neither copies the configuration nor makes the other
/// requests wait. `None` if `log_init` hasn't been called.
pub(crate) fn configured_level(read: impl FnOnce(&RuniqueLog) -> Option<Level>) -> Option<Level> {
    LOG_CONFIG
        .read()
        .ok()
        .and_then(|config| config.as_deref().and_then(read))
}

/// The level of a query that lasted `elapsed` (`db.slow`), `None` when it is
/// off or the query isn't slow.
pub(crate) fn slow_query_level(elapsed: std::time::Duration) -> Option<Level> {
    configured_level(|log| log.db.as_ref().and_then(|db| db.level_of(elapsed)))
}

/// Whole milliseconds, for a duration written in a log line.
pub(crate) fn millis(duration: std::time::Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// The level a log channel is set to, `None` when it is off:
/// `log_level!(session.store)` reads the configuration's `session`, then its
/// `store`.
macro_rules! log_level {
    ($domain:ident . $channel:ident) => {
        $crate::log::configured_level(|log| log.$domain.as_ref().and_then(|domain| domain.$channel))
    };
}

/// Resets the log configuration. Only call from tests.
pub fn reset_log_for_test() {
    if let Ok(mut guard) = LOG_CONFIG.write() {
        *guard = None;
    }
}

pub(crate) use log_level;
