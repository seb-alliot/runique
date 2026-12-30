//! `SessionConfig`: the lifetime and the memory of the sessions.
use serde::{Deserialize, Serialize};
use tower_sessions::cookie::time::Duration;

const MIB: usize = 1024 * 1024;

/// The lifetime of sessions, and the room kept for them in memory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    /// How long a signed-in visitor may stay idle (default: 24 hours), set
    /// with `.with_session_duration()`.
    pub signed_in_duration: Duration,
    /// How long a visitor without an account may stay idle (default: 5
    /// minutes), set with `.with_anonymous_session_duration()`.
    pub visitor_duration: Duration,
    /// Memory, in bytes, from which expired sessions are cleaned without
    /// waiting for the next round (default: 128 MiB).
    pub cleanup_starts_at_bytes: usize,
    /// Memory, in bytes, past which a new session is refused with a 503
    /// (default: 256 MiB).
    pub new_sessions_refused_at_bytes: usize,
    /// Seconds between two cleaning rounds (default: 60), set with
    /// `.with_session_cleanup_interval()`.
    pub cleanup_every_seconds: u64,
    /// Signing in closes the account's sessions on other devices (default:
    /// `false`), set with `.with_exclusive_login()`.
    pub one_device_at_a_time: bool,
    /// A visitor coming from another site's link keeps their session (default:
    /// `false`), set with `.with_session_from_links()`.
    pub kept_from_links: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            signed_in_duration: Duration::hours(24),
            visitor_duration: Duration::minutes(5),
            cleanup_starts_at_bytes: 128 * MIB,
            new_sessions_refused_at_bytes: 256 * MIB,
            cleanup_every_seconds: 60,
            one_device_at_a_time: false,
            kept_from_links: false,
        }
    }
}
