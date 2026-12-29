//! `RuniqueLog`: the configuration, one field per category.
use tracing::Level;

use super::{
    AdminTracing, AuthTracing, BuilderTracing, DbTracing, ErrorsTracing, FormTracing, LogOutput,
    MailerTracing, MiddlewareTracing, MigrationTracing, SessionTracing, SubprocessTracing,
    TemplatesTracing, subscriber::Destination,
};
use crate::config::env::is_dev;

/// Unified Runique log configuration: a tree of per-module categories.
///
/// # Exemple
/// ```rust,ignore
/// RuniqueApp::builder(config)
///     .with_log(|l| l
///         .subscriber_level("info")              // global default — RUST_LOG always wins
///         .middleware(|m| m.csrf(LogLevel::WARN).host_validation(LogLevel::INFO))
///         .session(|s| s.store(LogLevel::INFO))
///         .forms(|f| f.validate(LogLevel::DEBUG))
///         .admin(|a| a.crud(LogLevel::INFO))
///     )
/// ```
#[derive(Debug, Clone, Default)]
pub struct RuniqueLog {
    /// Tracing subscriber level. `RUST_LOG` takes priority if defined.
    /// Default: `"debug"` if `RUNIQUE_ENV=dev` or `DEBUG=true`, else `"warn"`.
    pub(super) subscriber_level: Option<String>,

    /// Form pipeline tracing (`#[form]` fields, validation, render, finalize).
    pub forms: Option<FormTracing>,
    /// Middleware/security tracing (csrf, csp, cors, rate_limit, host_validation, …).
    pub middleware: Option<MiddlewareTracing>,
    /// Session lifecycle tracing (store, cleanup, exclusive_login).
    pub session: Option<SessionTracing>,
    /// Auth tracing (login, reset, password_init).
    pub auth: Option<AuthTracing>,
    /// Admin panel tracing (auth, crud, list, bulk).
    pub admin: Option<AdminTracing>,
    /// Database tracing (connect, query, slow).
    pub db: Option<DbTracing>,
    /// Mailer tracing (email dispatch results).
    pub mailer: Option<MailerTracing>,
    /// Migration / makemigrations tracing (plan, apply, rollback).
    pub migration: Option<MigrationTracing>,
    /// Template engine tracing (load, render).
    pub templates: Option<TemplatesTracing>,
    /// HTTP answers tracing (http, render, request).
    pub errors: Option<ErrorsTracing>,
    /// Builder startup tracing (templates, registry, middleware slots).
    pub builder: Option<BuilderTracing>,
    /// Tracing of the process started beside the application (feature `subprocess`).
    pub subprocess: Option<SubprocessTracing>,

    /// Log destinations. Empty means a single colored `Stdout` (the default).
    /// Add with [`output`](RuniqueLog::output) to fan out to console + file(s).
    pub(super) outputs: Vec<Destination>,

    /// When `true`, the application owns the subscriber: Runique installs nothing
    /// (see [`external`](RuniqueLog::external)). Runique still emits its events.
    pub(super) external: bool,

    /// When `true`, only the channels set by hand are on: the levels `.env`
    /// would give are not applied (see [`manual`](RuniqueLog::manual)).
    manual: bool,
}

impl RuniqueLog {
    /// Creates an empty log configuration: every category disabled, single colored stdout output.
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the tracing subscriber level.
    /// `RUST_LOG` always has priority over this value.
    #[must_use]
    pub fn subscriber_level(mut self, level: impl Into<String>) -> Self {
        self.subscriber_level = Some(level.into());
        self
    }

    /// Adds a log destination. Repeatable: outputs are cumulative.
    ///
    /// With no `output`, logs go to a single colored `Stdout`. The
    /// `RUNIQUE_LOG_FILE` env var adds a file output at runtime without recompiling.
    ///
    /// ```rust,ignore
    /// .with_log(|l| l
    ///     .output(LogOutput::stdout())
    ///     .output(LogOutput::file("logs/app.json")))
    /// ```
    #[must_use]
    pub fn output(mut self, output: LogOutput) -> Self {
        self.outputs.push(output.into());
        self
    }

    /// Adds a log destination that only gets the events of `level` and above:
    /// every event on the console, the errors alone in a file.
    ///
    /// It can only narrow: what `RUST_LOG` or
    /// [`subscriber_level`](RuniqueLog::subscriber_level) leaves out reaches
    /// no destination.
    ///
    /// ```rust,ignore
    /// .with_log(|l| l
    ///     .output(LogOutput::stdout())
    ///     .output_at(LogLevel::ERROR, LogOutput::file("logs/errors.log")))
    /// ```
    #[must_use]
    pub fn output_at(mut self, level: Level, output: LogOutput) -> Self {
        self.outputs.push(Destination {
            output,
            level: Some(level),
        });
        self
    }

    /// Delegates the tracing subscriber to the application: Runique will **not**
    /// install one (no `try_init`), so you can build and install your own
    /// `tracing-subscriber` stack in `main`. Runique still emits its events to the
    /// `tracing` facade, so your subscriber receives them; filter the `runique`
    /// target out if you don't want them.
    ///
    /// Any [`output`](RuniqueLog::output) configured here is ignored in this mode
    /// (your subscriber decides where logs go).
    ///
    /// ```rust,ignore
    /// // main.rs — you own the subscriber
    /// tracing_subscriber::fmt()
    ///     .with_max_level(tracing::Level::INFO)
    ///     .init();
    ///
    /// RuniqueApp::builder(config)
    ///     .with_log(|l| l.external())
    ///     .build().await?
    ///     .run().await
    /// ```
    #[must_use]
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }

    /// Keeps only the channels set here: `DEBUG` and `RUNIQUE_ENV` no longer
    /// turn any channel on by themselves.
    ///
    /// ```rust,ignore
    /// .with_log(|l| l.manual().auth(|a| a.login(LogLevel::INFO)))
    /// ```
    #[must_use]
    pub fn manual(mut self) -> Self {
        self.manual = true;
        self
    }

    /// Turns on, for the channels left unset, what `.env` asks for. A channel
    /// set by hand keeps its level; [`manual`](RuniqueLog::manual) skips this.
    ///
    /// - `DEBUG=true`: every channel. The useful ones at `INFO`, the chatty
    ///   ones at `DEBUG`: each form field **with its value**, each request
    ///   answered, each page rendered, each admin request and list. Passwords stay hidden; everything else a visitor
    ///   types is written to the logs, in production too.
    /// - `RUNIQUE_ENV=dev` without `DEBUG`: the useful ones only (sign-ins,
    ///   refusals, admin writes, HTTP errors, boot).
    /// - production without `DEBUG`: nothing more than what is set by hand.
    #[must_use]
    pub(crate) fn with_env_levels(mut self, dev: bool, debug: bool) -> Self {
        if self.manual || !(dev || debug) {
            return self;
        }
        use tracing::Level;
        fn fill(slot: &mut Option<Level>, level: Option<Level>) {
            if slot.is_none() {
                *slot = level;
            }
        }
        let useful = Some(Level::INFO);
        let chatty = debug.then_some(Level::DEBUG);

        let forms = self.forms.get_or_insert_with(Default::default);
        fill(&mut forms.field, chatty);
        fill(&mut forms.set_value, chatty);
        fill(&mut forms.validate, chatty);
        fill(&mut forms.render, chatty);
        fill(&mut forms.finalize, chatty);

        let middleware = self.middleware.get_or_insert_with(Default::default);
        fill(&mut middleware.csrf, useful);
        fill(&mut middleware.csp, useful);
        fill(&mut middleware.cors, useful);
        fill(&mut middleware.rate_limit, useful);
        fill(&mut middleware.host_validation, useful);
        fill(&mut middleware.open_redirect, useful);
        fill(&mut middleware.anti_bot, useful);
        fill(&mut middleware.https, useful);

        let session = self.session.get_or_insert_with(Default::default);
        fill(&mut session.store, useful);
        fill(&mut session.cleanup, useful);
        fill(&mut session.exclusive_login, useful);

        let auth = self.auth.get_or_insert_with(Default::default);
        fill(&mut auth.login, useful);
        fill(&mut auth.reset, useful);
        fill(&mut auth.password_init, useful);

        let admin = self.admin.get_or_insert_with(Default::default);
        fill(&mut admin.auth, chatty);
        fill(&mut admin.crud, useful);
        fill(&mut admin.list, chatty);
        fill(&mut admin.bulk, useful);

        let db = self.db.get_or_insert_with(Default::default);
        fill(&mut db.connect, useful);
        fill(&mut db.query, useful);
        fill(&mut db.slow, useful);

        let mailer = self.mailer.get_or_insert_with(Default::default);
        fill(&mut mailer.send, useful);

        let migration = self.migration.get_or_insert_with(Default::default);
        fill(&mut migration.plan, useful);
        fill(&mut migration.apply, useful);
        fill(&mut migration.rollback, useful);

        let templates = self.templates.get_or_insert_with(Default::default);
        fill(&mut templates.load, useful);
        fill(&mut templates.render, chatty);

        let errors = self.errors.get_or_insert_with(Default::default);
        fill(&mut errors.http, useful);
        fill(&mut errors.render, useful);
        fill(&mut errors.request, chatty);

        let builder = self.builder.get_or_insert_with(Default::default);
        fill(&mut builder.templates, useful);
        fill(&mut builder.registry, useful);
        fill(&mut builder.middleware, useful);
        fill(&mut builder.statics, useful);
        fill(&mut builder.routes, useful);

        // Its other channels speak without being asked: filled here, they
        // would only lose their level.
        let subprocess = self.subprocess.get_or_insert_with(Default::default);
        fill(&mut subprocess.spawn, useful);

        self
    }

    /// Configures form pipeline tracing.
    #[must_use]
    pub fn forms(mut self, f: impl FnOnce(FormTracing) -> FormTracing) -> Self {
        self.forms = Some(f(self.forms.take().unwrap_or_default()));
        self
    }

    /// Configures middleware/security tracing.
    #[must_use]
    pub fn middleware(mut self, f: impl FnOnce(MiddlewareTracing) -> MiddlewareTracing) -> Self {
        self.middleware = Some(f(self.middleware.take().unwrap_or_default()));
        self
    }

    /// Configures session lifecycle tracing.
    #[must_use]
    pub fn session(mut self, f: impl FnOnce(SessionTracing) -> SessionTracing) -> Self {
        self.session = Some(f(self.session.take().unwrap_or_default()));
        self
    }

    /// Configures auth tracing.
    #[must_use]
    pub fn auth(mut self, f: impl FnOnce(AuthTracing) -> AuthTracing) -> Self {
        self.auth = Some(f(self.auth.take().unwrap_or_default()));
        self
    }

    /// Configures admin panel tracing.
    #[must_use]
    pub fn admin(mut self, f: impl FnOnce(AdminTracing) -> AdminTracing) -> Self {
        self.admin = Some(f(self.admin.take().unwrap_or_default()));
        self
    }

    /// Configures database tracing.
    #[must_use]
    pub fn db(mut self, f: impl FnOnce(DbTracing) -> DbTracing) -> Self {
        self.db = Some(f(self.db.take().unwrap_or_default()));
        self
    }

    /// Configures mailer dispatch tracing.
    #[must_use]
    pub fn mailer(mut self, f: impl FnOnce(MailerTracing) -> MailerTracing) -> Self {
        self.mailer = Some(f(self.mailer.take().unwrap_or_default()));
        self
    }

    /// Configures migration / makemigrations tracing.
    #[must_use]
    pub fn migration(mut self, f: impl FnOnce(MigrationTracing) -> MigrationTracing) -> Self {
        self.migration = Some(f(self.migration.take().unwrap_or_default()));
        self
    }

    /// Configures template engine tracing.
    #[must_use]
    pub fn templates(mut self, f: impl FnOnce(TemplatesTracing) -> TemplatesTracing) -> Self {
        self.templates = Some(f(self.templates.take().unwrap_or_default()));
        self
    }

    /// Configures HTTP error-handling tracing.
    #[must_use]
    pub fn errors(mut self, f: impl FnOnce(ErrorsTracing) -> ErrorsTracing) -> Self {
        self.errors = Some(f(self.errors.take().unwrap_or_default()));
        self
    }

    /// Configures builder startup tracing.
    #[must_use]
    pub fn builder(mut self, f: impl FnOnce(BuilderTracing) -> BuilderTracing) -> Self {
        self.builder = Some(f(self.builder.take().unwrap_or_default()));
        self
    }

    /// Configures the tracing of the process started beside the application.
    #[must_use]
    pub fn subprocess(mut self, f: impl FnOnce(SubprocessTracing) -> SubprocessTracing) -> Self {
        self.subprocess = Some(f(self.subprocess.take().unwrap_or_default()));
        self
    }

    /// Enables all categories at `DEBUG` level.
    ///
    /// No effect unless `RUNIQUE_ENV=dev`, so it
    /// can be used unconditionally in `.with_log()`.
    ///
    /// ```rust,ignore
    /// .with_log(|l| l.dev())
    /// // or with override
    /// .with_log(|l| l.dev().db(|d| d.connect(LogLevel::INFO)))
    /// ```
    #[must_use]
    pub fn dev(self) -> Self {
        if !is_dev() {
            return self;
        }
        self.forms(|f| f.dev())
            .middleware(|m| m.dev())
            .session(|s| s.dev())
            .auth(|a| a.dev())
            .admin(|a| a.dev())
            .db(|d| d.dev())
            .mailer(|m| m.dev())
            .migration(|m| m.dev())
            .templates(|t| t.dev())
            .errors(|e| e.dev())
            .builder(|b| b.dev())
            .subprocess(|s| s.dev())
    }
}

/// Emits a tracing event at the configured dynamic level.
///
/// # Exemple
/// ```rust,ignore
/// if let Some(level) = get_log().middleware.as_ref().and_then(|m| m.csrf) {
///     runique_log!(level, path = %path, "csrf_token detected in a GET URL");
/// }
/// ```
#[macro_export]
macro_rules! runique_log {
    ($level:expr, $($args:tt)*) => {
        match $level {
            ::tracing::Level::ERROR => ::tracing::error!($($args)*),
            ::tracing::Level::WARN  => ::tracing::warn!($($args)*),
            ::tracing::Level::INFO  => ::tracing::info!($($args)*),
            ::tracing::Level::DEBUG => ::tracing::debug!($($args)*),
            _                       => ::tracing::trace!($($args)*),
        }
    };
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
