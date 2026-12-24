//! Middleware staging: configuration API for the middleware stack.
use axum::Router;
use tower_sessions::{
    Expiry, SessionManagerLayer, SessionStore,
    cookie::{SameSite, time::Duration},
};

use crate::{
    config::RuniqueConfig,
    errors::build::BuildError,
    middleware::{
        CompressionConfig, CorsConfig, CspConfig, HostConfig, MiddlewareConfig, PermissionsPolicy,
        PermissionsPolicyConfig, SecurityPolicy, TrustedProxiesConfig, session::SESSION_COOKIE,
    },
};

// ─── Internal type aliases ────────────────────────────────────────────────────

/// Type-erased closure for a custom session store.
/// Params: (Router, debug: bool, duration: Duration) -> Router
pub(crate) type SessionApplicator = Box<dyn FnOnce(Router, bool, Duration) -> Router + Send>;

/// Type-erased closure for a developer's custom middleware.
pub(crate) type CustomMiddleware = Box<dyn FnOnce(Router) -> Router + Send>;

// ═══════════════════════════════════════════════════════════════
// MiddlewareStaging
// ═══════════════════════════════════════════════════════════════

/// Middleware stack configuration staged before the app is built: security
/// features (CSP, host validation, CORS, permissions policy, trusted
/// proxies), session parameters, CSRF exemptions, and developer-added custom
/// middlewares.
pub struct MiddlewareStaging {
    /// Development mode: `.with_allowed_hosts` doesn't validate by default
    dev: bool,

    /// Middleware features configuration (CSP, Host, Cache, etc.)
    pub(crate) features: MiddlewareConfig,

    /// Inactivity duration before session expiration
    pub(crate) session_duration: Duration,

    /// Anonymous session duration => anonymous session lifetime
    pub(crate) anonymous_session_duration: Duration,
    /// Custom session applicator (None = default MemoryStore)
    pub(crate) session_applicator: Option<SessionApplicator>,

    /// `CleaningMemoryStore` memory watermarks (low, high) in bytes
    pub(crate) session_low_watermark: usize,
    pub(crate) session_high_watermark: usize,

    /// Periodic cleanup interval in seconds (default: 60s, via `RUNIQUE_SESSION_CLEANUP_SECS`)
    pub(crate) session_cleanup_interval_secs: u64,

    /// Only one device connected at a time per user (default: false)
    pub(crate) exclusive_login: bool,

    /// Developer's custom middlewares (order of addition preserved)
    pub(crate) custom_middlewares: Vec<CustomMiddleware>,

    /// CSP policy defined via the builder (None = read from `.env`)
    pub(crate) security_policy: Option<SecurityPolicy>,

    /// Allowed hosts defined via the builder
    pub(crate) allowed_hosts: Vec<String>,

    /// Response compression (on by default)
    pub(crate) compression_config: CompressionConfig,

    /// CORS configuration (None = CORS disabled)
    pub(crate) cors_config: Option<CorsConfig>,
    /// Paths exempt from CSRF validation (e.g., webhook endpoints)
    pub(crate) csrf_exempt_paths: Vec<String>,
    /// Permissions-Policy header configuration (None = default secure preset)
    pub(crate) permissions_policy: Option<PermissionsPolicy>,
    /// Trusted proxies configuration (None = trust nothing; a proxy deployment
    /// declares its own with `with_trusted_proxies`)
    pub(crate) trusted_proxies_config: Option<TrustedProxiesConfig>,
    /// Anti-bot honeypot middleware (false by default)
    pub(crate) anti_bot: bool,
    /// Each visitor in the language of its browser, among these codes; empty
    /// for every loaded one (`None` by default: one language for all)
    pub(crate) lang: Option<Vec<String>>,
    /// The languages of the project's `locales/` folder
    pub(crate) project_langs: Vec<crate::translation::Lang>,
    /// The home page's route when it is written with `{lang}`
    pub(crate) lang_home: Option<String>,
}

impl MiddlewareStaging {
    /// Creates a `MiddlewareStaging` adapted to the mode (development/production)
    pub fn new(dev: bool) -> Self {
        let features = if dev {
            MiddlewareConfig::development()
        } else {
            MiddlewareConfig::production()
        };

        Self {
            dev,
            features,
            session_duration: Duration::seconds(86400),
            anonymous_session_duration: Duration::seconds(300),
            session_applicator: None,
            session_low_watermark: 128 * 1024 * 1024,
            session_high_watermark: 256 * 1024 * 1024,
            session_cleanup_interval_secs: 60,
            exclusive_login: false,
            custom_middlewares: Vec::new(),
            security_policy: None,
            allowed_hosts: Vec::new(),
            compression_config: CompressionConfig::default(),
            cors_config: None,
            csrf_exempt_paths: Vec::new(),
            permissions_policy: None,
            trusted_proxies_config: None,
            anti_bot: false,
            lang: None,
            project_langs: Vec::new(),
            lang_home: None,
        }
    }

    /// Creates a `MiddlewareStaging` from `RuniqueConfig`.
    ///
    /// `RUNIQUE_ENV` picks the defaults:
    ///   - dev  → `development()` profile (permissive, no-cache headers)
    ///   - prod → `production()` profile (strict)
    ///
    /// The dev can then override via `.middleware(|m| m.with_csp(|c| c))`.
    pub fn from_config(config: &RuniqueConfig) -> Self {
        // Base profile according to mode
        let defaults = if config.dev {
            MiddlewareConfig::development()
        } else {
            MiddlewareConfig::production()
        };

        let features = MiddlewareConfig {
            // host validation configured only via the builder (.with_allowed_hosts)
            enable_host_validation: false,
            enable_debug_errors: true, // always mounted — config.debug manages the content
            enable_cache: defaults.enable_cache,
            exclusive_login: false, // propagated via `apply_middleware` from `self.exclusive_login`
        };

        Self {
            dev: config.dev,
            features,
            session_duration: Duration::seconds(86400),
            anonymous_session_duration: Duration::seconds(300),
            session_applicator: None,
            session_low_watermark: 128 * 1024 * 1024,
            session_high_watermark: 256 * 1024 * 1024,
            session_cleanup_interval_secs: 60,
            exclusive_login: false,
            custom_middlewares: Vec::new(),
            security_policy: None,
            allowed_hosts: Vec::new(),
            compression_config: CompressionConfig::default(),
            cors_config: None,
            csrf_exempt_paths: Vec::new(),
            permissions_policy: None,
            trusted_proxies_config: None,
            anti_bot: false,
            lang: None,
            project_langs: Vec::new(),
            lang_home: None,
        }
    }

    // ═══════════════════════════════════════════════════
    // Features configuration
    // ═══════════════════════════════════════════════════

    /// Configures the Content Security Policy via a closure.
    ///
    /// The closure receives a [`CspConfig`] and returns the configured `CspConfig`.
    /// CSP is always active (`security_headers_middleware` runs unconditionally):
    /// this only lets you customize the policy's directives; there is currently
    /// no way to disable CSP entirely.
    ///
    /// # Example: custom configuration
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_csp(|c| {
    ///         c.scripts(vec!["'self'", "https://cdn.jsdelivr.net"])
    ///          .styles(vec!["'self'", "https://cdn.jsdelivr.net"])
    ///          .images(vec!["'self'", "data:"])
    ///     })
    /// })
    /// ```
    ///
    /// # Example: strict preset
    /// ```rust,ignore
    /// use runique::middleware::SecurityPolicy;
    ///
    /// .middleware(|m| {
    ///     m.with_csp(|c| {
    ///         c.policy(SecurityPolicy::strict())
    ///     })
    /// })
    /// ```
    ///
    /// # Example: CSP with defaults only
    /// ```rust,ignore
    /// .middleware(|m| m.with_csp(|c| c))
    /// ```
    pub fn with_csp(mut self, f: impl FnOnce(CspConfig) -> CspConfig) -> Self {
        let csp = f(CspConfig::default());
        self.security_policy = Some(csp.policy);
        self
    }

    /// Configures allowed hosts validation via a closure.
    ///
    /// The closure receives a [`HostConfig`] and returns the configured `HostConfig`.
    /// Validation follows `RUNIQUE_ENV`: on in production as soon as a host is
    /// listed, off in development. `.enabled(...)` overrides both.
    /// Without `.with_allowed_hosts`, nothing is validated.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_allowed_hosts(|h| {
    ///         h.host("mysite.com")
    ///          .host("www.mysite.com")
    ///     })
    /// })
    /// ```
    ///
    /// # Wildcard subdomains
    /// ```rust,ignore
    /// m.with_allowed_hosts(|h| h.host(".mysite.com"))
    /// ```
    pub fn with_allowed_hosts(mut self, f: impl FnOnce(HostConfig) -> HostConfig) -> Self {
        let config: HostConfig = f(HostConfig::default());
        // An empty list validates only on request: it would refuse every request.
        self.features.enable_host_validation = config
            .enabled
            .unwrap_or(!self.dev && !config.hosts.is_empty());
        self.allowed_hosts = config.hosts;
        self
    }

    /// Enables or disables debug error pages
    pub fn with_debug_errors(mut self, enable: bool) -> Self {
        self.features.enable_debug_errors = enable;
        self
    }

    /// Enables or disables HTTP cache
    pub fn with_cache(mut self, enable: bool) -> Self {
        self.features.enable_cache = enable;
        self
    }

    // ═══════════════════════════════════════════════════
    // Session configuration
    // ═══════════════════════════════════════════════════

    /// Configures the inactivity duration before session expiration
    pub fn with_session_duration(mut self, duration: Duration) -> Self {
        self.session_duration = duration;
        self
    }

    /// Configures the inactivity duration before anonymous session expiration
    pub fn with_anonymous_session_duration(mut self, duration: Duration) -> Self {
        self.anonymous_session_duration = duration;
        self
    }

    /// Configures the `CleaningMemoryStore` memory watermarks.
    ///
    /// - `low`: triggers a proactive (non-blocking) cleanup of expired anonymous sessions
    /// - `high`: synchronous emergency cleanup + refusal if still exceeded (503)
    ///
    pub fn with_session_memory_limit(mut self, low: usize, high: usize) -> Self {
        self.session_low_watermark = low;
        self.session_high_watermark = high;
        self
    }

    /// Configures the periodic cleanup interval.
    ///
    pub fn with_session_cleanup_interval(mut self, secs: u64) -> Self {
        self.session_cleanup_interval_secs = secs;
        self
    }

    /// Enables or disables exclusive login (only one device at a time).
    ///
    /// Defaults to `false`. If `true`, any new connection automatically invalidates
    /// existing sessions of the same user, without modifying handlers.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| m.with_exclusive_login(true))
    /// ```
    pub fn with_exclusive_login(mut self, exclusive: bool) -> Self {
        self.exclusive_login = exclusive;
        self
    }

    /// Configures a custom session store (Redis, PostgreSQL, etc.)
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_session_store(RedisStore::new(client))
    ///      .with_session_duration(Duration::hours(2))
    /// })
    /// ```
    pub fn with_session_store<S: SessionStore + Clone + Send + Sync + 'static>(
        mut self,
        store: S,
    ) -> Self {
        self.session_applicator = Some(Box::new(
            move |router: Router, dev: bool, duration: Duration| {
                let layer = SessionManagerLayer::new(store)
                    .with_name(SESSION_COOKIE)
                    .with_secure(!dev)
                    .with_http_only(true)
                    .with_same_site(SameSite::Strict)
                    .with_expiry(Expiry::OnInactivity(duration));
                router.layer(layer)
            },
        ));
        self
    }

    // ═══════════════════════════════════════════════════
    // Developer's custom middlewares
    // ═══════════════════════════════════════════════════

    /// Adds a custom middleware.
    ///
    /// Automatic position: `len + 1`, always AFTER all
    /// built-in middlewares, closest to the handler.
    ///
    /// If multiple customs are added, they are placed in
    /// the order of addition (slot 100, 101, 102...).
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.add_custom(|router| {
    ///         router.layer(my_auth_layer)
    ///     })
    /// })
    /// ```
    pub fn add_custom(mut self, mw: impl FnOnce(Router) -> Router + Send + 'static) -> Self {
        self.custom_middlewares.push(Box::new(mw));
        self
    }

    /// Enables the anti-bot honeypot middleware.
    ///
    /// Injects a rotating hidden field into every form. On POST, if the field
    /// is filled the form is automatically marked invalid, with no handler change needed.
    pub fn with_anti_bot(mut self) -> Self {
        self.anti_bot = true;
        self
    }

    /// Answers each visitor in the language of its browser, among `langs`.
    ///
    /// The `Accept-Language` header of the request picks the language; when
    /// none of `langs` is asked for, the application's own stays (the one of
    /// the builder's `.with_lang()` or of `LANG` in the `.env`), which counts
    /// even left out of the list. `vec![]` lists none: every loaded language
    /// is served, Runique's and the ones of the project's `locales/` folder.
    /// A code no loaded language answers to stops the start.
    ///
    /// A `lang` cookie holding one of the site's codes (`lang=en`) comes before
    /// the browser: the project writes it when a visitor picks a language.
    ///
    /// On a route written with `{lang}`, the address picks the language
    /// before the cookie and the browser, and a language the site doesn't have is a 404.
    /// `{% link %}` writes such a route in the language being answered, unless
    /// the tag gives a `lang`; `{% hreflang %}` links the page in the others.
    /// With a home page at `/{lang}` declared in `urlpatterns!` and no route
    /// at `/`, `/` redirects to it in the visitor's language. With `vec![]`,
    /// `{lang}` takes the languages of the `locales/` folder, or every loaded
    /// one without a folder.
    ///
    /// Without this call, every visitor gets the application's language.
    ///
    /// ```rust,ignore
    /// .middleware(|m| m.with_lang(vec!["fr", "en", "de"]))
    /// ```
    pub fn with_lang(mut self, langs: Vec<&str>) -> Self {
        self.lang = Some(langs.into_iter().map(str::to_string).collect());
        self
    }

    // ═══════════════════════════════════════════════════
    // CSRF exemptions
    // ═══════════════════════════════════════════════════

    /// Exempts paths from CSRF validation.
    ///
    /// Use this for endpoints that receive signed third-party requests
    /// (Stripe, GitHub webhooks, etc.); these endpoints must implement their
    /// own signature check in place of CSRF.
    ///
    /// A path is exempt as it is written, or through the syntax of the routes:
    /// `{name}` for one segment, `{*name}` at the end for all that is left.
    /// Every path the pattern describes loses its check: keep it narrow.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.csrf_exempt(vec!["/webhook/stripe", "/webhook/votes/{site_id}"])
    /// })
    /// ```
    pub fn csrf_exempt(mut self, paths: Vec<impl Into<String>>) -> Self {
        self.csrf_exempt_paths = paths.into_iter().map(Into::into).collect();
        self
    }

    // ═══════════════════════════════════════════════════
    // Compression
    // ═══════════════════════════════════════════════════

    /// Configures response compression via a closure.
    ///
    /// Without this call, compression stays on with tower-http's defaults.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_compression(|c| c.min_size(1024).level(CompressionLevel::Fastest))
    /// })
    /// ```
    pub fn with_compression(
        mut self,
        f: impl FnOnce(CompressionConfig) -> CompressionConfig,
    ) -> Self {
        self.compression_config = f(CompressionConfig::default());
        self
    }

    // ═══════════════════════════════════════════════════
    // CORS
    // ═══════════════════════════════════════════════════

    /// Configures CORS via a closure.
    ///
    /// Disabled by default. Call `.origin()` or `.any_origin()` to enable it.
    /// Combining `any_origin()` + `allow_credentials(true)` triggers a `BuildError`.
    ///
    /// # Example: authenticated cross-origin frontend
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_cors(|c| {
    ///         c.origin("https://app.mysite.com")
    ///          .allow_credentials(true)
    ///     })
    /// })
    /// ```
    ///
    /// # Example: public API without a session
    /// ```rust,ignore
    /// m.with_cors(|c| c.any_origin())
    /// ```
    pub fn with_cors(mut self, f: impl FnOnce(CorsConfig) -> CorsConfig) -> Self {
        self.cors_config = Some(f(CorsConfig::default()));
        self
    }

    // ═══════════════════════════════════════════════════
    // Permissions-Policy
    // ═══════════════════════════════════════════════════

    /// Configures the Permissions-Policy header via a closure.
    ///
    /// Starts from a secure default (denies geolocation, camera, microphone,
    /// payment, usb, bluetooth, etc.). Call methods to override individual directives.
    /// To keep the default: do not call `.with_permissions_policy` at all.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_permissions_policy(|p| {
    ///         p.deny("geolocation")
    ///          .allow_self("fullscreen")
    ///          .allow("payment", vec!["https://pay.example.com"])
    ///     })
    /// })
    /// ```
    pub fn with_permissions_policy(
        mut self,
        f: impl FnOnce(PermissionsPolicyConfig) -> PermissionsPolicyConfig,
    ) -> Self {
        self.permissions_policy = Some(f(PermissionsPolicyConfig::default()).build());
        self
    }

    // ═══════════════════════════════════════════════════
    // Trusted Proxies
    // ═══════════════════════════════════════════════════

    /// Configures trusted proxies via a closure.
    ///
    /// Without this call the app trusts no forwarded header (the direct peer is
    /// the client). Calling it opts into proxy trust: the closure starts empty,
    /// and you add the sources to trust — `.private_networks()` (RFC 1918 +
    /// loopback), `.cidr(...)` or `.proxy(...)`.
    /// The middleware always runs and injects `ClientIp` into every request.
    ///
    /// # Example: behind nginx + Cloudflare
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_trusted_proxies(|t| {
    ///         t.private_networks()
    ///          .cidr("103.21.244.0/22")   // Cloudflare range
    ///     })
    /// })
    /// ```
    ///
    /// # Example: direct internet exposure (no proxy)
    /// ```rust,ignore
    /// m.with_trusted_proxies(|t| t.none())
    /// ```
    pub fn with_trusted_proxies(
        mut self,
        f: impl FnOnce(TrustedProxiesConfig) -> TrustedProxiesConfig,
    ) -> Self {
        self.trusted_proxies_config = Some(f(TrustedProxiesConfig::default()));
        self
    }

    // ═══════════════════════════════════════════════════
    // Validation
    // ═══════════════════════════════════════════════════

    /// Validates the consistency of the middleware configuration
    pub fn validate(&self) -> Result<(), BuildError> {
        if let Some(cors) = &self.cors_config
            && cors.is_wildcard()
            && cors.allow_credentials
        {
            return Err(BuildError::validation(crate::translation::t(
                runique_i18n::keys::framework::build::error::CORS_WILDCARD_CREDENTIALS,
            )));
        }
        if let Some(proxies) = &self.trusted_proxies_config
            && proxies.trusts_every_address()
        {
            return Err(BuildError::validation(
                "Trusted proxies: a /0 range (0.0.0.0/0, ::/0) trusts every address, so any \
                 client could forge X-Forwarded-For and dodge rate limits. List your reverse \
                 proxies instead: .proxy(\"203.0.113.5\") or .cidr(\"10.0.0.0/8\")",
            ));
        }
        Ok(())
    }

    /// Middlewares are always ready
    pub fn is_ready(&self) -> bool {
        true
    }

    /// Returns the active middleware features configuration
    pub fn features(&self) -> &MiddlewareConfig {
        &self.features
    }

    /// Returns the list of configured allowed hosts
    pub fn allowed_hosts(&self) -> &[String] {
        &self.allowed_hosts
    }

    /// Returns the configured session duration
    pub fn session_duration(&self) -> Duration {
        self.session_duration
    }
}

/// Written from cargo-mutants survivors (2026-10-08): the session store
/// watermarks the docs promise (128 MB / 256 MB), whichever way the staging
/// is built. A wrong default either purges sessions constantly or lets
/// memory grow unbounded.
#[cfg(test)]
mod tests {
    use super::*;

    const LOW: usize = 128 * 1024 * 1024;
    const HIGH: usize = 256 * 1024 * 1024;

    #[test]
    fn default_session_watermarks_are_128_and_256_mb() {
        for dev in [true, false] {
            let staging = MiddlewareStaging::new(dev);
            assert_eq!(
                (
                    staging.session_low_watermark,
                    staging.session_high_watermark
                ),
                (LOW, HIGH)
            );
            let config = RuniqueConfig {
                dev,
                ..RuniqueConfig::default()
            };
            let staging = MiddlewareStaging::from_config(&config);
            assert_eq!(
                (
                    staging.session_low_watermark,
                    staging.session_high_watermark
                ),
                (LOW, HIGH)
            );
        }
    }
}
