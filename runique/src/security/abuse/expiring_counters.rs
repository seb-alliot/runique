//! Counters by key, each with the time it was last set, shared by `LoginGuard`
//! and `RateLimiter`. When a counter starts or restarts is theirs to decide.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use tokio::time::interval;

/// By key: the count, and the time its lifetime runs from.
type Counters = HashMap<String, (u32, Instant)>;

#[derive(Clone, Default)]
pub(crate) struct ExpiringCounters(Arc<Mutex<Counters>>);

impl ExpiringCounters {
    /// The counters, also after a thread panicked while holding them: each
    /// entry is written in one go, none is left half done.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Counters> {
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    /// The counter of `key`, removed when it is older than `lifetime`.
    pub(crate) fn current(&self, key: &str, lifetime: Duration) -> Option<(u32, Instant)> {
        let mut counters = self.lock();
        let (count, since) = *counters.get(key)?;
        if since.elapsed() >= lifetime {
            counters.remove(key);
            return None;
        }
        Some((count, since))
    }

    /// Spawns a Tokio task that removes, every `period` (one second at least),
    /// the counters older than `lifetime`.
    pub(crate) fn spawn_cleanup(&self, lifetime: Duration, period: Duration) {
        let counters = self.clone();
        let period = period.max(Duration::from_secs(1));
        tokio::spawn(async move {
            let mut ticker = interval(period);
            loop {
                ticker.tick().await;
                counters
                    .lock()
                    .retain(|_, (_, since)| since.elapsed() < lifetime);
            }
        });
    }
}
