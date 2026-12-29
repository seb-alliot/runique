//! Brute-force protection and the `login_required` middleware.
use std::{
    borrow::Cow,
    time::{Duration, Instant},
};

use crate::security::abuse::expiring_counters::ExpiringCounters;

// ═══════════════════════════════════════════════════════════════
// LoginGuard
// ═══════════════════════════════════════════════════════════════

/// Brute-force protection by username.
///
/// Tracks failed login attempts per account, independent of IP.
/// No false positives related to NAT or shared proxies.
///
/// # Example
/// ```rust,ignore
/// use runique::prelude::*;
/// use std::sync::Arc;
///
/// let guard = Arc::new(LoginGuard::new().max_attempts(5).lockout_secs(300));
///
/// // In the login handler:
/// if guard.is_locked(&username) {
///     // return a blocking error
/// }
/// match authenticate(&username, &password, &db).await {
///     Some(user) => {
///         guard.record_success(&username);
///         login(&session, &user, None, false).await?;
///     }
///     None => {
///         guard.record_failure(&username);
///     }
/// }
/// ```
#[derive(Clone)]
pub struct LoginGuard {
    /// By username: the number of failures, and the start of the lockout.
    store: ExpiringCounters,
    /// Number of failures before lockout
    pub max_attempts: u32,
    /// Lockout duration in seconds
    pub lockout_secs: u64,
}

impl LoginGuard {
    /// Creates a `LoginGuard` with default values (5 attempts / 300 s).
    pub fn new() -> Self {
        Self {
            store: ExpiringCounters::default(),
            max_attempts: 5,
            lockout_secs: 300,
        }
    }

    /// Number of failures before account lockout
    #[must_use]
    pub fn max_attempts(mut self, max: u32) -> Self {
        self.max_attempts = max;
        self
    }

    /// Lockout duration in seconds
    #[must_use]
    pub fn lockout_secs(mut self, secs: u64) -> Self {
        self.lockout_secs = secs;
        self
    }

    fn lockout(&self) -> Duration {
        Duration::from_secs(self.lockout_secs)
    }

    /// Takes one attempt for `username`, under a single lock: `false` once
    /// `max_attempts` are taken. Call it before checking the password, so that
    /// attempts sent at the same time cannot all pass; call `record_success`
    /// after a successful sign-in, and nothing after a failed one.
    #[must_use]
    pub fn try_acquire(&self, username: &str) -> bool {
        let mut store = self.store.lock();
        let now = Instant::now();
        let (attempts, last) = store.entry(username.to_string()).or_insert((0, now));
        if last.elapsed() >= self.lockout() {
            *attempts = 0;
        }
        if *attempts >= self.max_attempts {
            return false;
        }
        *attempts = attempts.saturating_add(1);
        *last = now;
        true
    }

    /// Spawns a Tokio task that periodically purges expired entries.
    ///
    /// The admin builder starts this automatically. Standalone uses should
    /// call it once while a Tokio runtime is active.
    pub fn spawn_cleanup(&self, period: tokio::time::Duration) {
        self.store.spawn_cleanup(self.lockout(), period);
    }

    /// Records a connection failure for this username
    pub fn record_failure(&self, username: &str) {
        let mut store = self.store.lock();
        let now = Instant::now();
        match store.get_mut(username) {
            Some((failures, last)) => {
                let expired = last.elapsed() >= self.lockout();
                *failures = if expired {
                    1
                } else {
                    failures.saturating_add(1)
                };
                *last = now;
            }
            None => {
                store.insert(username.to_string(), (1, now));
            }
        }
    }

    /// Resets the counter after a successful connection
    pub fn record_success(&self, username: &str) {
        let mut store = self.store.lock();
        store.remove(username);
    }

    /// Returns `true` if the account is temporarily locked
    #[must_use]
    pub fn is_locked(&self, username: &str) -> bool {
        self.store
            .current(username, self.lockout())
            .is_some_and(|(attempts, _)| attempts >= self.max_attempts)
    }

    /// Current number of failures for this username
    #[must_use]
    pub fn attempts(&self, username: &str) -> u32 {
        self.store
            .current(username, self.lockout())
            .map_or(0, |(attempts, _)| attempts)
    }

    /// Returns the effective key to use with `LoginGuard`.
    ///
    /// - Non-empty username → key by username (targeted account protection),
    ///   trimmed and lowercased: a database comparing names without case or
    ///   trailing spaces (MySQL collations) opens the same account for
    ///   `admin`, `Admin` and `admin `, which must share one counter.
    /// - Empty or absent username → `"anonym:{ip}"` (anonymous protection by IP)
    #[must_use]
    pub fn effective_key<'a>(username: &'a str, ip: &str) -> Cow<'a, str> {
        let username = username.trim();
        if username.is_empty() {
            Cow::Owned(format!("anonym:{ip}"))
        } else {
            Cow::Owned(username.to_lowercase())
        }
    }

    /// Remaining seconds before unlocking, or `None` if not locked
    #[must_use]
    pub fn remaining_lockout_secs(&self, username: &str) -> Option<u64> {
        let (attempts, last) = self.store.current(username, self.lockout())?;
        if attempts < self.max_attempts {
            return None;
        }
        let elapsed = last.elapsed().as_secs();
        (elapsed < self.lockout_secs).then(|| self.lockout_secs.saturating_sub(elapsed))
    }

    /// Cleanup cadence, capped so expired entries aren't retained for a full
    /// long lockout period. Only the admin's login spawns that cleanup.
    #[cfg(feature = "admin")]
    pub(crate) fn cleanup_interval(&self) -> tokio::time::Duration {
        tokio::time::Duration::from_secs(self.lockout_secs.clamp(1, 60))
    }
}

impl Default for LoginGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "tests/login_guard.rs"]
mod expiration_tests;
