//! RuniqueAppBuilder: collection phase, stores configuration without executing it.
use std::any::Any;
mod build;
mod checks;
mod routes;
mod start;
mod static_files;
#[cfg(feature = "subprocess")]
mod subprocess;
mod templates;

use std::{marker::PhantomData, mem::take};

use axum::Router;
#[cfg(feature = "orm")]
use sea_orm::DatabaseConnection;
use tera::{Tera, TeraResult};
use tower_sessions::cookie::time::Duration;

#[cfg(feature = "admin")]
use super::staging::AdminStaging;
#[cfg(feature = "subprocess")]
use super::staging::SubProcessStaging;
use super::staging::{CoreStaging, MiddlewareStaging, StaticStaging};
#[cfg(feature = "orm")]
use crate::db::DatabaseConfig;
use crate::{
    auth::{PasswordResetConfig, PasswordResetStaging},
    component::{BlockEntry, BlockKey, ComponentKey, Part},
    config::{RuniqueConfig, ServerConfig},
    log::RuniqueLog,
    router::Routes,
};

/// Which once-only settings the builder already holds, carried in its type:
/// calling one of them a second time doesn't compile, rather than silently
/// replacing the first call.
///
/// The state is a tuple with one slot per setting (public URL, routes, logs,
/// password reset, database, session duration), each [`No`] until
/// set, [`Yes`] after. Settings that compose (`core`, `middleware`,
/// `static_files`, `with_admin`, `with_custom_db`, `statics`) take no slot.
///
/// [`No`]: state::No
/// [`Yes`]: state::Yes
pub mod state {
    /// The setting isn't set yet.
    pub struct No;
    /// The setting is set: it can't be set again.
    pub struct Yes;

    /// A builder that holds none of the once-only settings yet.
    pub type Fresh = (No, No, No, No, No, No);

    mod sealed {
        pub trait Sealed {}
        impl Sealed for super::No {}
    }

    macro_rules! once_only {
        ($(#[$doc:meta])* $name:ident, $message:literal, $label:literal, $note:literal) => {
            $(#[$doc])*
            #[diagnostic::on_unimplemented(message = $message, label = $label, note = $note)]
            pub trait $name: sealed::Sealed {}
            impl $name for No {}
        };
    }

    once_only!(
        /// `with_public_url()` not called yet.
        PublicUrlUnset,
        "`with_public_url()` has already been called on this builder",
        "a second `with_public_url()` would silently replace the first",
        "keep a single `.with_public_url(...)` with the production address; `RUNIQUE_ENV=dev` uses the local server instead"
    );
    once_only!(
        /// `routes()` not called yet.
        RoutesUnset,
        "`routes()` has already been called on this builder",
        "a second `routes()` would replace every route of the first",
        "build a single `Router` (merge or nest the others into it) and pass it once"
    );
    once_only!(
        /// `with_log()` not called yet.
        LogUnset,
        "`with_log()` has already been called on this builder",
        "a second `with_log()` would start again from an empty log configuration",
        "set every category in a single `.with_log(|l| ...)`"
    );
    once_only!(
        /// `with_password_reset()` not called yet.
        PasswordResetUnset,
        "`with_password_reset()` has already been called on this builder",
        "a second `with_password_reset()` would start again from the default configuration",
        "configure everything in a single `.with_password_reset(|pr| ...)`"
    );
    once_only!(
        /// Neither `with_database()` nor `with_database_config()` called yet.
        DatabaseUnset,
        "the database has already been set on this builder",
        "`with_database()` and `with_database_config()` set the same database: a second call would replace the first",
        "pass a single connection or a single configuration"
    );
    once_only!(
        /// `with_session_duration()` not called yet.
        SessionDurationUnset,
        "`with_session_duration()` has already been called on this builder",
        "a second `with_session_duration()` would silently replace the first",
        "keep a single `.with_session_duration(...)`"
    );
}

use state::{Fresh, Yes};

/// Intelligent application builder for Runique
///
/// One application per process: the password configuration, the session
/// duration, the mailer, the logs and the route names are shared by the whole
/// process, so two applications in one would mix theirs.
///
#[doc = include_str!("../../../doc-tests/builder/builder_basic.md")]
pub struct RuniqueAppBuilder<S = Fresh> {
    pub(super) config: RuniqueConfig,
    pub(super) core: CoreStaging,
    pub(super) middleware: MiddlewareStaging,
    pub(super) statics: StaticStaging,
    pub(super) router: Option<Router>,
    /// Whether the routes surely leave `/` free for the default index.
    pub(super) root_free: bool,
    #[cfg(feature = "admin")]
    pub(super) admin: AdminStaging,
    pub(super) password_reset: Option<PasswordResetStaging>,
    /// The TypeScript APIs, in the order they were declared.
    #[cfg(feature = "subprocess")]
    pub(super) subprocesses: Vec<SubProcessStaging>,
    pub(super) state: PhantomData<S>,
}

impl RuniqueAppBuilder<Fresh> {
    /// Creates a new intelligent builder with the given configuration.
    ///
    /// `.middleware(|m| ...)` and the other methods change it: what they set
    /// goes to `config.server`, by theme.
    pub fn new(config: RuniqueConfig) -> Self {
        Self {
            config,
            core: CoreStaging::new(),
            middleware: MiddlewareStaging::new(ServerConfig::default()),
            statics: StaticStaging::new(),
            router: None,
            root_free: true,
            #[cfg(feature = "admin")]
            admin: AdminStaging::new(),
            password_reset: None,
            #[cfg(feature = "subprocess")]
            subprocesses: Vec::new(),
            state: PhantomData,
        }
    }
}

impl<S> RuniqueAppBuilder<S> {
    /// The same builder, holding the state `T`.
    fn retype<T>(self) -> RuniqueAppBuilder<T> {
        RuniqueAppBuilder {
            config: self.config,
            core: self.core,
            middleware: self.middleware,
            statics: self.statics,
            router: self.router,
            root_free: self.root_free,
            #[cfg(feature = "admin")]
            admin: self.admin,
            password_reset: self.password_reset,
            #[cfg(feature = "subprocess")]
            subprocesses: self.subprocesses,
            state: PhantomData,
        }
    }
}

// ═══════════════════════════════════════════════════════════
// ONCE-ONLY SETTINGS
//
// Each one fills its slot of the state: a second call doesn't compile.
// ═══════════════════════════════════════════════════════════

impl<PU, RT, LG, PR, DB, SD> RuniqueAppBuilder<(PU, RT, LG, PR, DB, SD)> {
    /// Sets the public URL of the application (`https://mysite.com`): the
    /// address a visitor types, base of every absolute link the app sends out
    /// (password reset links among them) and of the admin's "view site"
    /// link unless the admin sets its own. Required in production when the
    /// password reset or the admin is enabled. Ignored with `RUNIQUE_ENV=dev`,
    /// where the public URL is always `http://127.0.0.1:{port}`.
    ///
    /// Called once: a second call doesn't compile, rather than silently
    /// replacing the first.
    ///
    /// ```
    /// # use runique::{app::RuniqueApp, config::RuniqueConfig};
    /// let builder = RuniqueApp::builder(RuniqueConfig::default())
    ///     .with_public_url("https://mysite.com");
    /// ```
    ///
    /// ```compile_fail,E0277
    /// # use runique::{app::RuniqueApp, config::RuniqueConfig};
    /// let builder = RuniqueApp::builder(RuniqueConfig::default())
    ///     .with_public_url("http://localhost:3000")
    ///     .with_public_url("https://mysite.com");
    /// ```
    pub fn with_public_url(mut self, url: &str) -> RuniqueAppBuilder<(Yes, RT, LG, PR, DB, SD)>
    where
        PU: state::PublicUrlUnset,
    {
        let url = url.trim().trim_end_matches('/');
        self.config.server.listen.public_url = (!url.is_empty()).then(|| url.to_string());
        self.retype()
    }

    /// Defines the application routes, once. Accepts a `Router` or the
    /// declaration set returned by `urlpatterns!`; a second call doesn't compile.
    ///
    /// ```compile_fail,E0277
    /// # use runique::{app::RuniqueApp, config::RuniqueConfig};
    /// let builder = RuniqueApp::builder(RuniqueConfig::default())
    ///     .routes(axum::Router::new())
    ///     .routes(axum::Router::new());
    /// ```
    pub fn routes(
        mut self,
        routes: impl Into<Routes>,
    ) -> RuniqueAppBuilder<(PU, Yes, LG, PR, DB, SD)>
    where
        RT: state::RoutesUnset,
    {
        let routes = routes.into();
        self.root_free = routes.root_is_free();
        self.middleware.lang_home = routes.lang_home();
        self.router = Some(routes.router);
        #[cfg(feature = "admin")]
        self.admin.public_route_paths.extend(routes.public_paths);
        #[cfg(feature = "admin")]
        self.admin.declared_routes.extend(routes.admin_routes);
        self.retype()
    }

    /// Configures Runique logs by category, once: a second call doesn't compile.
    ///
    /// Each category is disabled by default. Calling the corresponding
    /// method with a tracing level enables the category.
    ///
    /// # Example
    /// ```rust,ignore
    /// use tracing::Level;
    ///
    /// RuniqueApp::builder(config)
    ///     .with_log(|l| l
    ///         .csrf(Level::WARN)
    ///         .exclusive_login(Level::INFO)
    ///     )
    /// ```
    pub fn with_log(
        mut self,
        f: impl FnOnce(RuniqueLog) -> RuniqueLog,
    ) -> RuniqueAppBuilder<(PU, RT, Yes, PR, DB, SD)>
    where
        LG: state::LogUnset,
    {
        self.config.log = f(RuniqueLog::new());
        self.retype()
    }

    /// Enables the built-in password reset flow (accounts of `eihwaz_users`),
    /// once: a second call doesn't compile.
    ///
    /// Automatically registers two routes:
    ///   - `{config.forgot_route}`: email form (step 1)
    ///   - `{config.reset_route}/{token}`: new password (step 2)
    ///
    /// Minimal example (built-in entity):
    /// ```rust,ignore
    /// .with_password_reset(|pr| pr)
    /// ```
    ///
    /// With custom config:
    /// ```rust,ignore
    /// .with_password_reset(|pr| pr
    ///     .forgot_route("/forgot-password")
    ///     .reset_route("/reset")
    /// )
    /// ```
    pub fn with_password_reset(
        mut self,
        f: impl FnOnce(PasswordResetConfig) -> PasswordResetConfig,
    ) -> RuniqueAppBuilder<(PU, RT, LG, Yes, DB, SD)>
    where
        PR: state::PasswordResetUnset,
    {
        let config = f(PasswordResetConfig::default());
        self.password_reset = Some(PasswordResetStaging { config });
        self.retype()
    }

    /// Shortcut: adds an already established DB connection without going
    /// through `.core()`. The database is set once, by this method or
    /// [`with_database_config`](Self::with_database_config): a second call
    /// doesn't compile.
    ///
    /// ```rust,ignore
    /// let db = DatabaseConfig::from_env()?.build().connect().await?;
    /// RuniqueApp::builder(config).with_database(db)
    /// ```
    ///
    /// ```compile_fail,E0277
    /// # use runique::{app::RuniqueApp, config::RuniqueConfig, db::DatabaseConfig};
    /// # fn conn() -> runique::sea_orm::DatabaseConnection { unimplemented!() }
    /// # fn cfg() -> DatabaseConfig { unimplemented!() }
    /// let builder = RuniqueApp::builder(RuniqueConfig::default())
    ///     .with_database(conn())
    ///     .with_database_config(cfg());
    /// ```
    #[cfg(feature = "orm")]
    pub fn with_database(
        mut self,
        db: DatabaseConnection,
    ) -> RuniqueAppBuilder<(PU, RT, LG, PR, Yes, SD)>
    where
        DB: state::DatabaseUnset,
    {
        self.core = self.core.with_database(db);
        self.retype()
    }

    /// Shortcut: adds a DB configuration, connected automatically during `build()`.
    /// The database is set once, by this method or
    /// [`with_database`](Self::with_database).
    ///
    /// ```rust,ignore
    /// let db_config = DatabaseConfig::from_env()?.build();
    /// RuniqueApp::builder(config).with_database_config(db_config)
    /// ```
    #[cfg(feature = "orm")]
    pub fn with_database_config(
        mut self,
        config: DatabaseConfig,
    ) -> RuniqueAppBuilder<(PU, RT, LG, PR, Yes, SD)>
    where
        DB: state::DatabaseUnset,
    {
        self.core = self.core.with_database_config(config);
        self.retype()
    }

    /// Duration of an **authenticated** session (Django's `SESSION_COOKIE_AGE` equivalent),
    /// set once: a second call doesn't compile.
    ///
    /// Single source, settable **only here** (no `.env`): applies to the cookie, to the
    /// `eihwaz_sessions` row (`expires_at`), and to the per-request refresh; `login()`
    /// reads the same value, so nothing can drift. Default when not called: **24h**.
    /// Anonymous sessions:
    /// [`with_anonymous_session_duration`](MiddlewareStaging::with_anonymous_session_duration).
    /// Full docs (including "remember me"): `docs/*/middleware/sessions`.
    pub fn with_session_duration(
        mut self,
        duration: Duration,
    ) -> RuniqueAppBuilder<(PU, RT, LG, PR, DB, Yes)>
    where
        SD: state::SessionDurationUnset,
    {
        self.config.server.session.signed_in_duration = duration;
        self.retype()
    }
}

// ═══════════════════════════════════════════════════════════
// SETTINGS THAT COMPOSE
//
// A second call continues from the first: no slot.
// ═══════════════════════════════════════════════════════════

impl<S> RuniqueAppBuilder<S> {
    // ═══════════════════════════════════════════════════════════
    // PHASE 1: FLEXIBLE COLLECTION
    //
    // Each method stores the data without executing it.
    // Regardless of the call order by a dev.
    // ═══════════════════════════════════════════════════════════

    // ─── Core ────────────────────────────────────────────────────────────────

    /// Configures the core via a closure.
    ///
    /// # Example
    /// ```rust,ignore
    /// .core(|c| c.with_database(db))
    /// ```
    pub fn core(mut self, f: impl FnOnce(CoreStaging) -> CoreStaging) -> Self {
        self.core = f(self.core);
        self
    }

    /// Shortcut: registers a custom external database (MongoDB, Redis, etc.).
    ///
    /// ```rust,ignore
    /// let mongo = mongodb::Client::with_options(opts)?.into();
    /// RuniqueApp::builder(config).with_custom_db(mongo)
    /// ```
    pub fn with_custom_db<T: Any + Send + Sync + 'static>(mut self, db: T) -> Self {
        self.core = self.core.with_extra_db(db);
        self
    }

    // ─── Middleware ───────────────────────────────────────────────────────────

    /// Sets the language of the site: `"fr"`, `"pt-BR"`, or a language of the
    /// project's `locales/` folder. Comes before `LANG` in the `.env`; without
    /// either, the site is in English. A code no loaded language answers to
    /// stops the start.
    pub fn with_lang(mut self, code: &str) -> Self {
        self.config.lang = Some(code.to_string());
        self
    }

    /// Configures middlewares via a closure.
    ///
    /// The order of calls inside the closure does not matter:
    /// the framework will apply middlewares in the optimal guaranteed order
    /// thanks to the slots system.
    ///
    /// # Example
    /// ```rust,ignore
    /// .middleware(|m| {
    ///     m.with_csp(|c| c.strict(|t| t.images(|i| i.data(true))))
    ///      .with_session_store(RedisStore::new(client))
    ///      .with_session_duration(Duration::hours(2))
    ///      .add_custom(|router| router.layer(my_layer))
    /// })
    /// ```
    pub fn middleware(mut self, f: impl FnOnce(MiddlewareStaging) -> MiddlewareStaging) -> Self {
        // Lent for the time of the closure: the configuration keeps one copy.
        self.middleware.server = take(&mut self.config.server);
        self.middleware = f(self.middleware);
        self.config.server = take(&mut self.middleware.server);
        self
    }

    // ─── Components ───────────────────────────────────────────────────────────

    /// Replaces a component of Runique by the project's, compiled with it:
    /// `content` defines a Tera component of the same name, and takes what
    /// Runique passes to its own. The start is refused otherwise, or if a
    /// component is replaced twice.
    ///
    /// ```rust,ignore
    /// .with_component(component::form::Field::Text, include_str!("../components/text.html"))
    /// ```
    ///
    /// ```html
    /// {% component form.component.text(field: map, form: map, input_type: string, ...rest) %}
    /// <input type="{{ input_type }}" name="{{ field.name }}" id="id_{{ form.name }}-{{ field.name }}">
    /// {% endcomponent form.component.text %}
    /// ```
    pub fn with_component(mut self, key: impl ComponentKey, content: &str) -> Self {
        self.config.components.add(key.component(), content);
        self
    }

    /// Changes the components a block of Runique is made of: `parts`, in order,
    /// in place of its own. Each is a component of Runique (its key) or of the
    /// project ([`component::own`](crate::component::own)), and receives the
    /// parameters of the block that have the name of its own. The start is
    /// refused if one of them needs more, if a component the block can't do
    /// without is missing, or if the block is composed twice.
    ///
    /// ```rust,ignore
    /// .with_block(admin::Block::Topbar, vec![
    ///     admin::Component::ThemeToggle.into(),
    ///     component::own("shop.component.stock", include_str!("../components/stock.html")),
    ///     admin::Component::Logout.into(),
    /// ])
    /// ```
    ///
    /// The HTML around them is the frame of the block, replaced by
    /// [`with_component`](Self::with_component); it holds `{% components %}`
    /// where they go.
    pub fn with_block(mut self, key: impl BlockKey, parts: Vec<Part>) -> Self {
        self.config.components.compose(BlockEntry::of(key), parts);
        self
    }

    /// Adds a Tera library to the templates: the function by which it registers
    /// its filters, its functions and its components. Called at startup, before
    /// the project's templates are loaded, and on every render in development.
    /// The start is refused if it fails, or if one of its components has the name
    /// of another.
    ///
    /// Its templates are loaded as it wrote them: Runique's tags
    /// (`{% static %}`, `{% csp %}`…) aren't rewritten there.
    ///
    /// ```rust,ignore
    /// .with_tera(shop_components::register)
    /// ```
    pub fn with_tera(mut self, register: fn(&mut Tera) -> TeraResult<()>) -> Self {
        self.config.tera_libraries.push(register);
        self
    }

    // ─── Static files ─────────────────────────────────────────────────────────

    /// Configures static files via a closure.
    ///
    /// # Example
    /// ```rust,ignore
    /// .static_files(|s| s.enabled(false))
    /// ```
    pub fn static_files(mut self, f: impl FnOnce(StaticStaging) -> StaticStaging) -> Self {
        self.statics = f(self.statics);
        self
    }

    /// Shortcut: enables the static files service (enabled by default).
    pub fn statics(mut self) -> Self {
        self.statics = self.statics.enabled(true);
        self
    }

    // ─── Admin panel ──────────────────────────────────────────────────────────

    /// Configures and enables the `AdminPanel` via a closure.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a
    ///     .prefix("/admin")
    ///     .site_title("My Admin")
    /// )
    /// ```
    #[cfg(feature = "admin")]
    pub fn with_admin(mut self, f: impl FnOnce(AdminStaging) -> AdminStaging) -> Self {
        self.admin = f(self.admin.enable());
        self
    }

    // ─── TypeScript API ───────────────────────────────────────────────────────

    #[cfg(feature = "subprocess")]
    pub fn with_subprocess(
        mut self,
        prefix: &str,
        f: impl FnOnce(SubProcessStaging) -> SubProcessStaging,
    ) -> Self {
        self.subprocesses.push(f(SubProcessStaging::new(prefix)));
        self
    }
}
