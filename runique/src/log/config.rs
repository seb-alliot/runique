//! `RuniqueLog`: the configuration, one field per category.
use tracing::Level;

use super::{
    AdminTracing, AuthTracing, BuilderTracing, DbTracing, ErrorsTracing, FormTracing, LogOutput,
    MailerTracing, MiddlewareTracing, MigrationTracing, SessionTracing, SubprocessTracing,
    TemplatesTracing, subscriber::Destination,
};
use crate::config::env::is_dev;

/// Declares the configuration: the categories, each named here only, and the
/// settings that are none. A category is a field, its setter, and a place in
/// what `.env` and `dev()` turn on.
macro_rules! categories {
    (
        $(#[$doc:meta])*
        $log:ident {
            $( $(#[$category_doc:meta])+ $category:ident: $tracing:ty, )+
        }
        settings { $( $(#[$setting_doc:meta])+ $access:vis $setting:ident: $type:ty, )+ }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Default)]
        pub struct $log {
            $( $(#[$category_doc])+ pub $category: Option<$tracing>, )+
            $( $(#[$setting_doc])+ $access $setting: $type, )+
        }

        impl $log {
            $(
                #[doc = concat!("Configures the `", stringify!($category), "` category.")]
                ///
                $(#[$category_doc])+
                #[must_use]
                pub fn $category(mut self, f: impl FnOnce($tracing) -> $tracing) -> Self {
                    self.$category = Some(f(self.$category.take().unwrap_or_default()));
                    self
                }
            )+

            /// Gives every channel left unset the level `.env` asks for.
            fn fill(&mut self, debug: bool) {
                $( self.$category.get_or_insert_default().fill(debug); )+
            }

            /// Turns every category on, as its own `dev()` does.
            fn every_category(self) -> Self {
                self$( .$category(|category| category.dev()) )+
            }
        }
    };
}

categories! {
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
    RuniqueLog {
        /// Form pipeline tracing (`#[form]` fields, validation, render, finalize).
        forms: FormTracing,
        /// Middleware/security tracing (csrf, csp, cors, rate_limit, host_validation, …).
        middleware: MiddlewareTracing,
        /// Session lifecycle tracing (store, cleanup, exclusive_login).
        session: SessionTracing,
        /// Auth tracing (login, reset, password_init).
        auth: AuthTracing,
        /// Admin panel tracing (auth, crud, list, bulk).
        admin: AdminTracing,
        /// Database tracing (connect, query, slow).
        db: DbTracing,
        /// Mailer tracing (email dispatch results).
        mailer: MailerTracing,
        /// Migration / makemigrations tracing (plan, apply, rollback).
        migration: MigrationTracing,
        /// Template engine tracing (load, render).
        templates: TemplatesTracing,
        /// HTTP answers tracing (http, render, request).
        errors: ErrorsTracing,
        /// Builder startup tracing (templates, registry, middleware slots).
        builder: BuilderTracing,
        /// Tracing of the process started beside the application (feature `subprocess`).
        subprocess: SubprocessTracing,
    }
    settings {
        /// Tracing subscriber level. `RUST_LOG` takes priority if defined.
        /// Default: `"debug"` if `DEBUG=true`, `"info"` if `RUNIQUE_ENV=dev`, else
        /// `"warn"`. In dev, the channels set to `DEBUG` and the queries of
        /// `DB_LOGGING` still show.
        /// The lines of `tower_sessions` follow `session.library` instead.
        pub(super) subscriber_level: Option<String>,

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
        self.fill(debug);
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
        self.every_category()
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
