//! Rate limiter by key (IP or other) with a fixed window and 429 response.
use std::{
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    extract::{ConnectInfo, State},
    http::{Method, Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    security::{abuse::expiring_counters::ExpiringCounters, hosts::trusted_proxies::ClientIp},
    translation::t,
};

/// Configurable rate limiter: fixed window per key (IP or other). The count
/// starts at a key's first request and is dropped once the window has passed.
#[derive(Clone)]
pub struct RateLimiter {
    /// By key: the requests counted in the window, and its start.
    store: ExpiringCounters,
    /// Maximum number of requests allowed in the window
    pub max_requests: u32,
    /// Window duration
    pub window: Duration,
    /// If set, only these HTTP methods are counted (others pass through freely)
    pub methods: Option<Vec<Method>>,
}

impl RateLimiter {
    /// Creates a rate limiter with default values (60 Req / 60 s).
    ///
    /// # Example
    /// ```rust,ignore
    /// RateLimiter::new()
    ///     .max_requests(100)
    ///     .retry_after(60)
    /// ```
    pub fn new() -> Self {
        Self {
            store: ExpiringCounters::default(),
            max_requests: 60,
            window: Duration::from_secs(60),
            methods: None,
        }
    }

    /// Restricts rate limiting to the given HTTP methods.
    /// GET requests are never counted if POST is the only method listed.
    #[must_use]
    pub fn only_methods(mut self, methods: Vec<Method>) -> Self {
        self.methods = Some(methods);
        self
    }

    /// Maximum number of requests allowed in the window
    #[must_use]
    pub fn max_requests(mut self, max: u32) -> Self {
        self.max_requests = max;
        self
    }

    /// Window duration in seconds
    #[must_use]
    pub fn retry_after(mut self, secs: u64) -> Self {
        self.window = Duration::from_secs(secs);
        self
    }

    /// Cleanup cadence, capped so expired keys aren't retained for a full
    /// long window. Tokio intervals require a non-zero duration.
    pub(crate) fn cleanup_interval(&self) -> tokio::time::Duration {
        self.window
            .clamp(Duration::from_secs(1), Duration::from_secs(60))
    }

    /// Spawns a Tokio task that periodically purges expired entries.
    /// Should be called once at application startup for manual integrations.
    /// The route extensions and admin builder start it automatically.
    pub fn spawn_cleanup(&self, period: tokio::time::Duration) {
        self.store.spawn_cleanup(self.window, period);
    }

    /// Seconds remaining before window reset for this key.
    /// Returns `0` if the key is unknown or if the window is already expired.
    #[must_use]
    pub fn retry_after_secs(&self, key: &str) -> u64 {
        self.store
            .current(key, self.window)
            .map_or(0, |(_, start)| {
                self.window.saturating_sub(start.elapsed()).as_secs()
            })
    }

    /// Returns `true` if the key is under the limit, `false` if exceeded
    #[must_use]
    pub fn is_allowed(&self, key: &str) -> bool {
        let mut store = self.store.lock();
        let now = Instant::now();
        // The key is only copied for a client not seen yet.
        let entry = match store.get_mut(key) {
            Some(entry) => {
                if now.duration_since(entry.1) >= self.window {
                    *entry = (0, now);
                }
                entry
            }
            None => store.entry(key.to_string()).or_insert((0, now)),
        };

        if entry.0 < self.max_requests {
            entry.0 = entry.0.saturating_add(1);
            true
        } else {
            false
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for RateLimiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateLimiter")
            .field("max_requests", &self.max_requests)
            .field("window", &self.window)
            .field("methods", &self.methods)
            .finish()
    }
}

/// The limiter's key for a client. An IPv6 subscriber holds a whole /64:
/// keyed on the full address, each of its addresses would get an allowance of
/// its own, and a row in the store. One key per /64 instead.
fn limiter_key(ip: IpAddr) -> String {
    // An IPv4 client seen through an IPv6 socket (`::ffff:1.2.3.4`) is an
    // IPv4 client: left as IPv6, all of them would share one /64.
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
    }
}

/// The client's address: the one `trusted_proxies` resolved, else the peer's.
fn client_ip(req: &Request<Body>) -> Option<IpAddr> {
    req.extensions().get::<ClientIp>().map(|c| c.0).or_else(|| {
        req.extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip())
    })
}

/// Rate limiting middleware, to be applied on sensitive routes (login, etc.)
///
/// # Example
/// ```rust,ignore
/// use runique::prelude::*;
/// use std::sync::Arc;
///
/// let limiter = Arc::new(RateLimiter::new().max_requests(5).retry_after(60));
///
/// Router::new()
///     .route("/login", post(login_view))
///     .layer(axum::middleware::from_fn_with_state(
///         limiter,
///         rate_limit_middleware,
///     ))
/// ```
pub async fn rate_limit_middleware(
    State(limiter): State<Arc<RateLimiter>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    if let Some(ref methods) = limiter.methods
        && !methods.contains(req.method())
    {
        return next.run(req).await;
    }
    let ip = client_ip(&req).map_or_else(|| "unknown".to_string(), limiter_key);
    if limiter.is_allowed(&ip) {
        next.run(req).await
    } else {
        let retry_after_secs = limiter.retry_after_secs(&ip);
        if let Some(level) = crate::log::log_level!(middleware.rate_limit) {
            crate::runique_log!(level, %ip, retry_after = retry_after_secs, "{}", crate::translation::t(runique_i18n::keys::framework::middleware::log::RATE_LIMITED));
        }
        (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, retry_after_secs.to_string())],
            t(runique_i18n::keys::framework::http::error::CODE_429).into_owned(),
        )
            .into_response()
    }
}

#[cfg(test)]
#[path = "tests/expiration_tests.rs"]
mod expiration_tests;

#[cfg(test)]
#[path = "tests/rate_limit.rs"]
mod tests;
