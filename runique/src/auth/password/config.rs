//! What a project sets: templates, URLs, link lifetime, extra context.
use std::{sync::Arc, time::Duration};

use futures_util::future::BoxFuture;

use crate::http::request::Request;

// ─── Config ───────────────────────────────────────────────────────────────────

/// Hook run just before rendering, letting the host app inject template
/// context this generic flow has no way to know about (e.g. site branding
/// pulled from the app's own DB tables). Runs for both the forgot and reset
/// templates.
pub type ExtraContextFn = Arc<dyn for<'a> Fn(&'a mut Request) -> BoxFuture<'a, ()> + Send + Sync>;

/// Password reset flow configuration registered via the builder.
#[derive(Clone)]
pub struct PasswordResetConfig {
    /// Path of the "forgot password" GET/POST route. Default: `/forgot-password`.
    pub forgot_route: String,
    /// Path prefix of the reset route; the token is appended as a path
    /// segment (`{reset_route}/{token}`). Default: `/reset-password`.
    pub reset_route: String,
    /// Template rendered for the "forgot password" page.
    pub forgot_template: String,
    /// Template rendered for the reset-password page (both the form and the
    /// post-reset success state).
    pub reset_template: String,
    /// Template used to render the reset email body. When `None`, a plain
    /// HTML body is built from the `reset.email_body` translation string instead.
    pub email_template: Option<String>,
    /// Maximum number of requests allowed per rate-limit window on the
    /// forgot/reset routes.
    pub max_requests: u64,
    /// Rate-limit window length, in seconds, paired with `max_requests`.
    pub retry_after: u64,
    /// Lifetime of a reset token before it expires. Default: 1 hour.
    pub token_ttl: Duration,
    /// Optional hook to inject extra template context before rendering.
    pub extra_context: Option<ExtraContextFn>,
}

impl Default for PasswordResetConfig {
    fn default() -> Self {
        Self {
            forgot_route: "/forgot-password".to_string(),
            reset_route: "/reset-password".to_string(),
            forgot_template: "auth/forgot_password.html".to_string(),
            reset_template: "auth/reset_password.html".to_string(),
            email_template: None,
            max_requests: 5,
            retry_after: 300,
            token_ttl: Duration::from_secs(3600),
            extra_context: None,
        }
    }
}

impl PasswordResetConfig {
    /// Creates a config with the default routes, templates and rate limits.
    pub fn new() -> Self {
        Self::default()
    }
    /// Overrides the "forgot password" route path (default: `/forgot-password`).
    #[must_use]
    pub fn forgot_route(mut self, route: &str) -> Self {
        self.forgot_route = route.to_string();
        self
    }
    /// Overrides the reset route path prefix (default: `/reset-password`).
    #[must_use]
    pub fn reset_route(mut self, route: &str) -> Self {
        self.reset_route = route.to_string();
        self
    }
    /// Overrides the template rendered for the "forgot password" page.
    #[must_use]
    pub fn forgot_template(mut self, template: &str) -> Self {
        self.forgot_template = template.to_string();
        self
    }
    /// Overrides the template rendered for the reset-password page.
    #[must_use]
    pub fn reset_template(mut self, template: &str) -> Self {
        self.reset_template = template.to_string();
        self
    }
    /// Sets the template used to render the reset email body.
    #[must_use]
    pub fn email_template(mut self, template: &str) -> Self {
        self.email_template = Some(template.to_string());
        self
    }
    /// Sets how long a reset token stays valid (default: 1 hour).
    #[must_use]
    pub fn token_ttl(mut self, ttl: Duration) -> Self {
        self.token_ttl = ttl;
        self
    }
    /// Registers a hook run before each render, to inject app-specific
    /// template context (e.g. site branding) this generic flow can't
    /// provide on its own.
    #[must_use]
    pub fn extra_context(mut self, hook: ExtraContextFn) -> Self {
        self.extra_context = Some(hook);
        self
    }
}

// ─── The reset link ───────────────────────────────────────────────────────────

/// Where a reset link leads and how long it works: `with_password_reset`'s
/// `reset_route` and `token_ttl`, the same for the site and the admin.
#[derive(Clone, Debug)]
pub struct ResetLinkConfig {
    pub reset_route: String,
    pub token_ttl: Duration,
}

impl ResetLinkConfig {
    /// The link's lifetime as the emails announce it, in whole minutes.
    #[must_use]
    pub fn minutes(&self) -> u64 {
        self.token_ttl.as_secs().div_ceil(60).max(1)
    }
}

impl From<&PasswordResetConfig> for ResetLinkConfig {
    fn from(config: &PasswordResetConfig) -> Self {
        Self {
            reset_route: config.reset_route.clone(),
            token_ttl: config.token_ttl,
        }
    }
}

/// Staging stored in the builder before construction.
pub struct PasswordResetStaging {
    /// Resolved configuration applied when the router is built.
    pub config: PasswordResetConfig,
}
