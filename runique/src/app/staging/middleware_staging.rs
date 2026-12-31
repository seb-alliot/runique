//! Middleware staging: configuration API for the middleware stack.
use axum::Router;
use tower_sessions::{SessionStore, cookie::time::Duration};

use crate::config::server::{
    ServerConfig, SessionCookie,
    delivery::CompressionConfig,
    domains::{HostConfig, TrustedProxiesConfig},
    headers::{
        CorsConfig, CspConfig, EmbedderPolicy, OpenerPolicy, PermissionsPolicyConfig,
        ResourcePolicy,
    },
};

// ─── Internal type aliases ────────────────────────────────────────────────────

/// Type-erased closure for a custom session store: poses the session layer over
/// it, with the cookie the configuration describes.
pub(crate) type SessionApplicator = Box<dyn FnOnce(Router, SessionCookie) -> Router + Send>;

/// Type-erased closure for a developer's custom middleware.
pub(crate) type CustomMiddleware = Box<dyn FnOnce(Router) -> Router + Send>;

// ═══════════════════════════════════════════════════════════════
// MiddlewareStaging
// ═══════════════════════════════════════════════════════════════

/// The settings of the middlewares, collected before the app is built. What a
/// setting says goes to its theme of [`ServerConfig`]; only what no
/// configuration can hold stays here: the developer's middlewares, a session
/// store, the languages waiting for the `locales/` folder.
pub struct MiddlewareStaging {
    /// The configuration being written, lent by the builder while the closure
    /// of `.middleware(…)` runs.
    pub(crate) server: ServerConfig,

    /// Custom session applicator (None = default MemoryStore)
    pub(crate) session_applicator: Option<SessionApplicator>,

    /// Developer's custom middlewares (order of addition preserved)
    pub(crate) custom_middlewares: Vec<CustomMiddleware>,
    /// The same, for those that read the session (order of addition preserved)
    pub(crate) custom_after_session: Vec<CustomMiddleware>,

    /// Each visitor in the language of its browser, among these codes; empty
    /// for every loaded one (`None` by default: one language for all)
    pub(crate) lang: Option<Vec<String>>,
    /// The languages of the project's `locales/` folder
    pub(crate) project_langs: Vec<crate::translation::Lang>,
    /// The home page's route when it is written with `{lang}`
    pub(crate) lang_home: Option<String>,
    /// What `with_trusted_proxies` was given that names no proxy
    pub(crate) refused_proxies: Vec<String>,
}

impl MiddlewareStaging {
    /// Starts from `server`, which the methods below change.
    pub fn new(server: ServerConfig) -> Self {
        Self {
            server,
            session_applicator: None,
            custom_middlewares: Vec::new(),
            custom_after_session: Vec::new(),
            lang: None,
            project_langs: Vec::new(),
            lang_home: None,
            refused_proxies: Vec::new(),
        }
    }

    /// The configuration as the methods called so far leave it.
    pub fn server(&self) -> &ServerConfig {
        &self.server
    }

    // ═══════════════════════════════════════════════════
    // Features configuration
    // ═══════════════════════════════════════════════════

    /// Configures the Content Security Policy via a closure.
    ///
    /// One posture is chosen — `strict` (the framework default), `permissive`
    /// or `none` — and declaring two does not compile. Inside a posture's
    /// closure, thematic items override the preset one at a time; an item set
    /// to opposite values in the same posture is refused at startup.
    ///
    /// # Example: strict, adjusted item by item
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_csp(|c| c.strict(|t| t
    ///         .scripts(|s| s.from("https://cdn.jsdelivr.net"))
    ///         .styles(|s| s.from("https://fonts.googleapis.com"))
    ///         .images(|i| i.data(true))
    ///     ))
    /// })
    /// ```
    ///
    /// # Example: permissive (local development)
    /// ```rust,ignore
    /// .middleware(|m| m.with_csp(|c| c.permissive(|t| t)))
    /// ```
    ///
    /// # Example: no policy at all
    /// ```rust,ignore
    /// .middleware(|m| m.with_csp(|c| c.none()))
    /// ```
    ///
    /// # Example: strict, no override
    /// ```rust,ignore
    /// .middleware(|m| m.with_csp(|c| c.strict(|t| t)))
    /// ```
    pub fn with_csp<State>(mut self, f: impl FnOnce(CspConfig) -> CspConfig<State>) -> Self {
        let csp = f(CspConfig::default());
        self.server.headers.content_security_policy = csp.policy;
        self.server.headers.csp_conflicts = csp.conflicts;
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
        let hosts = f(HostConfig::default());
        self.server.domains.check_hosts = hosts.enabled;
        self.server.domains.accepted_hosts = hosts.hosts;
        self
    }

    /// Keeps a visitor signed in from one of these hosts to the others: they
    /// share one session, and a page of one may send a form to another.
    ///
    /// List every host, the parent domain included: the session cookie is given
    /// to that domain, so the browser sends it to all its subdomains, listed or
    /// not. Each one must be as trusted as the site itself. From the list come
    /// the cookie's domain, the hosts accepted (see
    /// [`Self::with_allowed_hosts`]), the pages whose forms are accepted and
    /// the origins CORS answers to. The CSRF token is still checked.
    ///
    /// The start is refused when no host of the list is the parent of the
    /// others. A Content Security Policy only lets a page call its own host:
    /// add the others to `connect_src` or `form_action` with
    /// [`Self::with_csp`] when a page does call them.
    ///
    /// With `RUNIQUE_ENV=dev` each host keeps its own session: a browser
    /// refuses a cookie of `mysite.com` coming from `localhost`.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| m.share_session_between(vec!["mysite.com", "app.mysite.com"]))
    /// ```
    pub fn share_session_between(mut self, hosts: Vec<impl Into<String>>) -> Self {
        self.server.domains.hosts_sharing_session = hosts.into_iter().map(Into::into).collect();
        self
    }

    /// Enables or disables debug error pages
    pub fn with_debug_errors(mut self, enable: bool) -> Self {
        self.server.delivery.error_pages = enable;
        self
    }

    /// Enables or disables HTTP cache
    pub fn with_cache(mut self, enable: bool) -> Self {
        self.server.delivery.browser_cache = Some(enable);
        self
    }

    // ═══════════════════════════════════════════════════
    // Session configuration
    // ═══════════════════════════════════════════════════

    /// Configures the inactivity duration before session expiration
    pub fn with_session_duration(mut self, duration: Duration) -> Self {
        self.server.session.signed_in_duration = duration;
        self
    }

    /// Configures the inactivity duration before anonymous session expiration
    pub fn with_anonymous_session_duration(mut self, duration: Duration) -> Self {
        self.server.session.visitor_duration = duration;
        self
    }

    /// Configures the `CleaningMemoryStore` memory watermarks.
    ///
    /// - `low`: triggers a proactive (non-blocking) cleanup of expired anonymous sessions
    /// - `high`: synchronous emergency cleanup + refusal if still exceeded (503)
    ///
    pub fn with_session_memory_limit(mut self, low: usize, high: usize) -> Self {
        self.server.session.cleanup_starts_at_bytes = low;
        self.server.session.new_sessions_refused_at_bytes = high;
        self
    }

    /// Configures the periodic cleanup interval.
    ///
    pub fn with_session_cleanup_interval(mut self, secs: u64) -> Self {
        self.server.session.cleanup_every_seconds = secs;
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
        self.server.session.one_device_at_a_time = exclusive;
        self
    }

    /// Keeps visitors signed in when they arrive from another site: a link, or
    /// the way back from a sign-in (Discord, Google) or a payment page.
    ///
    /// Defaults to `false`: the session cookie is `SameSite=Strict`, and a page
    /// opened from another site sees nobody signed in. With `true` it is
    /// `SameSite=Lax`: links carry it, the forms and calls of other sites still
    /// don't, and the CSRF token is still checked. A `GET` route must then
    /// change nothing: any site can link to it.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| m.with_session_from_links(true))
    /// ```
    pub fn with_session_from_links(mut self, kept: bool) -> Self {
        self.server.session.kept_from_links = kept;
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
        self.session_applicator = Some(Box::new(move |router: Router, cookie: SessionCookie| {
            router.layer(cookie.layer(store))
        }));
        self
    }

    // ═══════════════════════════════════════════════════
    // Developer's custom middlewares
    // ═══════════════════════════════════════════════════

    /// Adds a custom middleware.
    ///
    /// It runs early, before the session is loaded: it sees neither the session,
    /// nor the signed-in account, nor the CSRF token. For those, use
    /// [`Self::add_custom_after_session`].
    ///
    /// Several run in the order they were added.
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

    /// Adds a custom middleware that runs last, right before the handler: the
    /// session, the signed-in account (`CurrentUser`) and the CSRF token are
    /// already in the request.
    ///
    /// Several run in the order they were added.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.add_custom_after_session(|router| {
    ///         router.layer(axum::middleware::from_fn(only_for_members))
    ///     })
    /// })
    /// ```
    pub fn add_custom_after_session(
        mut self,
        mw: impl FnOnce(Router) -> Router + Send + 'static,
    ) -> Self {
        self.custom_after_session.push(Box::new(mw));
        self
    }

    /// Enables the anti-bot honeypot middleware.
    ///
    /// Injects a rotating hidden field into every form. On POST, if the field
    /// is filled the form is automatically marked invalid, with no handler change needed.
    pub fn with_anti_bot(mut self) -> Self {
        self.server.security.anti_bot_field = true;
        self
    }

    /// Serves the puzzles of [`CaptchaField`](crate::forms::fields::CaptchaField),
    /// under `/runique/captcha`. Without it, a form with such a field shows an
    /// error in its place. One address gets 30 puzzles a minute.
    pub fn with_captcha(mut self) -> Self {
        self.server.security.captcha = true;
        self
    }

    /// [`with_captcha`](Self::with_captcha), its puzzles cut in the images of
    /// `folder` instead of the ones Runique draws. A relative path starts from
    /// the folder the application runs in.
    ///
    /// The images (JPEG, PNG, GIF, WebP) are read once, at startup, which stops
    /// on an empty folder or a file that is no image. They are best many, and
    /// changed from time to time: a robot can learn a small set.
    pub fn with_captcha_images(mut self, folder: impl Into<std::path::PathBuf>) -> Self {
        self.server.security.captcha_images = Some(folder.into());
        self.with_captcha()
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
        self.server.csrf.exempt_paths = paths.into_iter().map(Into::into).collect();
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
        self.server.delivery.compression = f(CompressionConfig::default());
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
        self.server.headers.cross_origin = Some(f(CorsConfig::default()));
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
        self.server.headers.permissions_policy = f(PermissionsPolicyConfig::default()).build();
        self
    }

    // ═══════════════════════════════════════════════════
    // Cross-Origin-* headers (COEP / COOP / CORP)
    // ═══════════════════════════════════════════════════

    /// Sets the `Cross-Origin-Embedder-Policy` header.
    ///
    /// Default `EmbedderPolicy::Off` (header not sent). `RequireCorp` only
    /// serves cross-origin isolation (`SharedArrayBuffer`) and blocks every
    /// cross-origin resource that does not opt in, so it stays opt-in.
    pub fn with_embedder_policy(mut self, policy: EmbedderPolicy) -> Self {
        self.server.headers.embedder_policy = policy;
        self
    }

    /// Sets the `Cross-Origin-Opener-Policy` header. Default `SameOrigin`.
    pub fn with_opener_policy(mut self, policy: OpenerPolicy) -> Self {
        self.server.headers.opener_policy = policy;
        self
    }

    /// Sets the `Cross-Origin-Resource-Policy` header. Default `SameOrigin`.
    pub fn with_resource_policy(mut self, policy: ResourcePolicy) -> Self {
        self.server.headers.resource_policy = policy;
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
        (self.server.domains.trusted_proxies, self.refused_proxies) =
            f(TrustedProxiesConfig::default()).build();
        self
    }
}
