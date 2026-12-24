//! Centralized configuration of Runique middlewares: session, CSP, CSRF, debug errors, rate limit.
//!
//! The settings a developer writes in `.middleware(|m| ...)` are here too, one
//! file per middleware: the application's builder (`app::staging`) takes them
//! from this folder.
use crate::config::env::dev_from;
pub mod compression_config;
pub mod cors_config;
pub mod csp_config;
pub mod csp_sources;
pub mod extensions;
pub mod host_config;
pub mod permissions_policy_config;
pub mod trusted_proxies_config;

pub use compression_config::CompressionConfig;
pub use cors_config::CorsConfig;
pub use csp_config::CspConfig;
pub use csp_sources::CspSources;
pub use host_config::HostConfig;
pub use permissions_policy_config::PermissionsPolicyConfig;
/// Centralized configuration of all Runique middlewares
///
/// Note: CSRF is ALWAYS enabled (imposed by the framework for security)
///
/// ## Error page management
/// `enable_debug_errors` controls whether the `error_handler` middleware is added to the router.
/// When active, error pages are rendered by Tera:
/// - With `DEBUG=true`: full traces.
/// - Otherwise: clean 404/500 pages without traces.
///
use serde::{Deserialize, Serialize};
pub use trusted_proxies_config::TrustedProxiesConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiddlewareConfig {
    /// Enables `Host` header validation against the allowed hosts list.
    pub enable_host_validation: bool,
    /// Enables `error_handler` middleware which intercepts 4xx/5xx errors.
    /// Disable only if you handle errors manually in each handler.
    pub enable_debug_errors: bool,
    /// Enables the HTTP cache middleware.
    pub enable_cache: bool,
    /// When `true`, a new login invalidates the user's other active sessions
    /// (only one device connected at a time).
    pub exclusive_login: bool,
}

impl Default for MiddlewareConfig {
    fn default() -> Self {
        Self {
            enable_host_validation: true,
            enable_debug_errors: true,
            enable_cache: true,
            exclusive_login: false,
        }
    }
}

impl MiddlewareConfig {
    /// Builds a config from the environment, with host validation left
    /// disabled (configured only through the builder). The HTTP cache follows
    /// `RUNIQUE_ENV`: off in development (no-cache headers), on otherwise.
    pub fn from_env() -> Self {
        Self {
            // Host validation configured only via the builder
            enable_host_validation: false,
            enable_debug_errors: true, // always mounted — config.debug handles content
            enable_cache: !dev_from(std::env::var("RUNIQUE_ENV").ok().as_deref()),
            exclusive_login: false,
        }
    }

    /// Production: `Host` checked against the allowed hosts, error pages
    /// mounted, HTTP cache on, exclusive login off. The same as [`Default`].
    pub fn production() -> Self {
        Self {
            enable_host_validation: true,
            enable_debug_errors: true,
            enable_cache: true,
            exclusive_login: false,
        }
    }

    /// Development: no `Host` check, error pages mounted, HTTP cache off (the
    /// pages are never served stale), exclusive login off.
    pub fn development() -> Self {
        Self {
            enable_host_validation: false,
            enable_debug_errors: true,
            enable_cache: false,
            exclusive_login: false,
        }
    }

    /// The production settings, to adjust one by one with the methods below.
    pub fn custom() -> Self {
        Self::default()
    }

    // Chainable methods for fine-grained configuration

    /// Enables or disables debug error pages (4xx/5xx intercepted by `error_handler`).
    #[must_use]
    pub fn with_debug_errors(mut self, enable: bool) -> Self {
        self.enable_debug_errors = enable;
        self
    }

    /// Enables or disables the HTTP cache middleware.
    #[must_use]
    pub fn with_cache(mut self, enable: bool) -> Self {
        self.enable_cache = enable;
        self
    }
}
