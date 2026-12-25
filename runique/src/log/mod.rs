//! Centralized Runique log configuration: a tree of per-module tracing categories,
//! the `runique_log!` macro, and the global subscriber init.
//!
//! The configuration mirrors the framework module map: one sub-struct per subsystem
//! (`forms`, `middleware`, `session`, `auth`, `admin`, `db`, `mailer`, `migration`,
//! `templates`, `errors`, `builder`, `subprocess`). Each leaf is an `Option<Level>`; `None` means
//! the event is disabled (zero cost).
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
};

use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    EnvFilter, Layer, Registry, filter::LevelFilter, fmt, fmt::format::FmtSpan,
    fmt::time::ChronoLocal, layer::SubscriberExt, util::SubscriberInitExt,
};

use crate::config::env::{is_debug, is_dev};
use file_format::{FileFields, MarkdownEvent};

mod admin;
mod auth;
mod builder;
mod db;
mod errors;
mod file_format;
mod forms;
mod init;
mod mailer;
mod middleware;
mod migration;
mod output;
mod session;
mod subprocess;
mod templates;
pub mod trace_ext;

pub use admin::AdminTracing;
pub use auth::AuthTracing;
pub use builder::BuilderTracing;
pub use db::DbTracing;
pub use errors::ErrorsTracing;
pub use file_format::LogFormat;
pub use forms::FormTracing;
pub use init::init_logging;
pub use mailer::MailerTracing;
pub use middleware::MiddlewareTracing;
pub use migration::MigrationTracing;
pub use output::{LogOutput, LogRecord, LogRotation, LogSink};
pub use session::SessionTracing;
pub use subprocess::SubprocessTracing;
pub use templates::TemplatesTracing;
pub use trace_ext::TraceResult;

/// A log destination, with the least severe level it gets when it has one.
#[derive(Debug, Clone)]
struct Destination {
    output: LogOutput,
    level: Option<Level>,
}

impl From<LogOutput> for Destination {
    fn from(output: LogOutput) -> Self {
        Self {
            output,
            level: None,
        }
    }
}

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
    subscriber_level: Option<String>,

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
    outputs: Vec<Destination>,

    /// When `true`, the application owns the subscriber: Runique installs nothing
    /// (see [`external`](RuniqueLog::external)). Runique still emits its events.
    external: bool,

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

    /// Initializes the global tracing subscriber and returns the file-writer
    /// guards. Called automatically by `build()`; no effect if already initialized.
    ///
    /// The returned [`WorkerGuard`]s keep the non-blocking file-writer threads
    /// alive: they **must** be held for the lifetime of the app (stored in
    /// `RuniqueApp`), otherwise buffered log lines are dropped on shutdown.
    #[must_use]
    pub fn init_subscriber(&self) -> Vec<WorkerGuard> {
        // The application owns the subscriber: install nothing, keep emitting.
        if self.external && !self.outputs.is_empty() {
            tracing::warn!(
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED
                )
            );
        }
        if self.external {
            return Vec::new();
        }

        // `DEBUG=true` has to let its channels through in production too.
        let default = self.subscriber_level.as_deref().unwrap_or_else(|| {
            if is_dev() || is_debug() {
                "debug"
            } else {
                "warn"
            }
        });

        let filter =
            std::env::var("RUST_LOG").map_or_else(|_| EnvFilter::new(default), EnvFilter::new);

        // Configured outputs, defaulting to a single stdout. The RUNIQUE_LOG_FILE
        // env var adds a file output at runtime (ops override, no recompile).
        let mut outputs = if self.outputs.is_empty() {
            vec![LogOutput::Stdout.into()]
        } else {
            self.outputs.clone()
        };
        if let Ok(path) = std::env::var("RUNIQUE_LOG_FILE")
            && !path.is_empty()
        {
            outputs.push(LogOutput::file(path).into());
        }

        let (layers, guards) = Self::build_layers(outputs);

        let already_installed = tracing_subscriber::registry()
            .with(layers)
            .with(filter)
            .try_init()
            .is_err();

        // A global tracing subscriber can only be set once per process, and the library
        // forbids replacing it. If the host app already installed one, Runique's config
        // is inactive — surface it instead of failing silently (the warning is captured
        // by the already-installed subscriber).
        if already_installed {
            tracing::warn!(
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::build::error::SUBSCRIBER_ALREADY_INSTALLED
                )
            );
            return Vec::new();
        }
        guards
    }

    /// Builds one `fmt` layer per output plus the matching non-blocking file
    /// guards. Split out from [`init_subscriber`](Self::init_subscriber) so it can
    /// be exercised with a thread-local subscriber in tests (the global one can
    /// only be installed once per process).
    fn build_layers(
        outputs: Vec<impl Into<Destination>>,
    ) -> (
        Vec<Box<dyn Layer<Registry> + Send + Sync>>,
        Vec<WorkerGuard>,
    ) {
        let mut guards: Vec<WorkerGuard> = Vec::new();
        let mut layers: Vec<Box<dyn Layer<Registry> + Send + Sync>> = Vec::new();

        for destination in outputs {
            let Destination { output, level } = destination.into();
            let layer: Box<dyn Layer<Registry> + Send + Sync> = match output {
                LogOutput::Stdout => fmt::layer()
                    // Read by a person: local time, to the second. The
                    // files keep the offset and the fractions.
                    .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S".to_owned()))
                    .with_span_events(FmtSpan::CLOSE)
                    .boxed(),
                LogOutput::File {
                    path,
                    rotation,
                    format,
                } => {
                    let dir = path
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
                    let Some(prefix) = path.file_name().map(OsStr::to_owned) else {
                        continue;
                    };
                    let appender = match rotation {
                        LogRotation::Daily => tracing_appender::rolling::daily(&dir, &prefix),
                        LogRotation::Hourly => tracing_appender::rolling::hourly(&dir, &prefix),
                        LogRotation::Never => tracing_appender::rolling::never(&dir, &prefix),
                    };
                    let (writer, guard) = tracing_appender::non_blocking(appender);
                    guards.push(guard);

                    let layer = fmt::layer()
                        .with_timer(ChronoLocal::rfc_3339())
                        .with_ansi(false)
                        .with_writer(writer)
                        .with_span_events(FmtSpan::CLOSE);
                    match format {
                        LogFormat::Json => layer.json().boxed(),
                        LogFormat::Text => layer.fmt_fields(FileFields::new()).boxed(),
                        LogFormat::Markdown => layer
                            .fmt_fields(FileFields::new())
                            .event_format(MarkdownEvent::new())
                            .boxed(),
                    }
                }
                LogOutput::Custom(sink) => output::SinkLayer::new(sink).boxed(),
            };
            layers.push(match level {
                Some(level) => layer.with_filter(LevelFilter::from_level(level)).boxed(),
                None => layer,
            });
        }
        (layers, guards)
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

static LOG_CONFIG: RwLock<Option<Arc<RuniqueLog>>> = RwLock::new(None);

/// Initializes the log configuration, called once during `build()`.
/// Silent no-op if already initialized.
pub fn log_init(config: RuniqueLog) {
    if let Ok(mut guard) = LOG_CONFIG.write()
        && guard.is_none()
    {
        *guard = Some(Arc::new(config));
    }
}

/// Returns the active log configuration.
/// Returns an empty config (all disabled) if `log_init` hasn't been called.
pub fn get_log() -> Arc<RuniqueLog> {
    LOG_CONFIG
        .read()
        .ok()
        .and_then(|g| g.as_ref().cloned())
        .unwrap_or_default()
}

/// Reads one level of the active configuration in place: asked several times
/// per request, it neither copies the configuration nor makes the other
/// requests wait. `None` if `log_init` hasn't been called.
pub(crate) fn configured_level(read: impl FnOnce(&RuniqueLog) -> Option<Level>) -> Option<Level> {
    LOG_CONFIG
        .read()
        .ok()
        .and_then(|config| config.as_deref().and_then(read))
}

/// The level of a query that lasted `elapsed` (`db.slow`), `None` when it is
/// off or the query isn't slow.
pub(crate) fn slow_query_level(elapsed: std::time::Duration) -> Option<Level> {
    configured_level(|log| log.db.as_ref().and_then(|db| db.level_of(elapsed)))
}

/// Whole milliseconds, for a duration written in a log line.
pub(crate) fn millis(duration: std::time::Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// The level a log channel is set to, `None` when it is off:
/// `log_level!(session.store)` reads the configuration's `session`, then its
/// `store`.
macro_rules! log_level {
    ($domain:ident . $channel:ident) => {
        $crate::log::configured_level(|log| log.$domain.as_ref().and_then(|domain| domain.$channel))
    };
}
pub(crate) use log_level;

/// Resets the log configuration. Only call from tests.
pub fn reset_log_for_test() {
    if let Ok(mut guard) = LOG_CONFIG.write() {
        *guard = None;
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
mod tests {
    use tracing_subscriber::layer::SubscriberExt;

    use super::*;
    use crate::utils::test_dir;

    #[test]
    fn output_is_repeatable_and_cumulative() {
        let log = RuniqueLog::new()
            .output(LogOutput::stdout())
            .output(LogOutput::file("logs/app.json"));
        assert_eq!(log.outputs.len(), 2);
    }

    #[test]
    #[serial_test::serial]
    fn a_level_is_read_from_the_active_configuration_only() {
        reset_log_for_test();
        assert_eq!(log_level!(session.store), None, "nothing configured");
        log_init(RuniqueLog::new().session(|s| s.store(Level::WARN)));
        assert_eq!(log_level!(session.store), Some(Level::WARN));
        assert_eq!(log_level!(session.cleanup), None, "a channel left out");
        assert_eq!(log_level!(admin.list), None, "a domain left out");
        reset_log_for_test();
        assert_eq!(log_level!(session.store), None);
    }

    #[test]
    fn external_installs_no_subscriber() {
        // external() must not call try_init (the app owns the subscriber): no guards.
        let guards = RuniqueLog::new().external().init_subscriber();
        assert!(guards.is_empty());
    }

    #[test]
    fn file_defaults_to_daily_rotation() {
        match LogOutput::file("logs/app.log") {
            LogOutput::File {
                path,
                rotation,
                format,
            } => {
                assert_eq!(path, PathBuf::from("logs/app.log"));
                assert_eq!(rotation, LogRotation::Daily);
                assert_eq!(format, LogFormat::Text);
            }
            other => panic!("expected a File output, got {other:?}"),
        }
    }

    #[test]
    fn rotation_overrides_file_and_noops_on_stdout() {
        match LogOutput::file("a.log").rotation(LogRotation::Never) {
            LogOutput::File { rotation, .. } => assert_eq!(rotation, LogRotation::Never),
            other => panic!("expected a File output, got {other:?}"),
        }
        assert!(matches!(
            LogOutput::stdout().rotation(LogRotation::Hourly),
            LogOutput::Stdout
        ));
    }

    #[test]
    fn format_overrides_the_extension_and_noops_on_stdout() {
        match LogOutput::file("logs/app.json").format(LogFormat::Text) {
            LogOutput::File { format, .. } => assert_eq!(format, LogFormat::Text),
            other => panic!("expected a File output, got {other:?}"),
        }
        assert!(matches!(
            LogOutput::stdout().format(LogFormat::Json),
            LogOutput::Stdout
        ));
    }

    /// The console comes first and colors the fields of the spans: the files
    /// after it write their own.
    #[test]
    fn files_after_the_console_have_no_color_in_their_spans() {
        let dir = test_dir("spans");
        let (text, markdown) = (dir.join("app.log"), dir.join("app.md"));
        let (layers, guards) = RuniqueLog::build_layers(vec![
            LogOutput::stdout(),
            LogOutput::file(&text).rotation(LogRotation::Never),
            LogOutput::file(&markdown).rotation(LogRotation::Never),
        ]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            let _request = tracing::info_span!("request", method = "GET").entered();
            tracing::warn!(user = 42, "inside the span");
        });
        drop(guards);

        for path in [&text, &markdown] {
            let content = std::fs::read_to_string(path).expect("log file written");
            assert!(!content.contains('\u{1b}'), "ANSI escape: {content}");
            assert!(content.contains("request{method=\"GET\"}"), "{content}");
            assert!(content.contains("inside the span user=42"), "{content}");
        }
        let content = std::fs::read_to_string(&markdown).expect("log file written");
        for line in content.lines() {
            assert!(line.starts_with("- **"), "not a list item: {line}");
            assert!(line.ends_with('`'), "not in a code span: {line}");
        }
        assert!(content.starts_with("- **WARN** "), "{content}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn plain_file_receives_events_and_fields() {
        let dir = test_dir("plain");
        let path = dir.join("app.log");
        // Never rotation → the file name is exactly `path` (no date suffix to resolve).
        let output = LogOutput::file(&path).rotation(LogRotation::Never);
        let (layers, guards) = RuniqueLog::build_layers(vec![output]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!(user = 42, "boom in plain file");
        });
        drop(guards); // flushes the non-blocking writer thread before we read

        let content = std::fs::read_to_string(&path).expect("log file written");
        assert!(content.contains("boom in plain file"), "got: {content}");
        assert!(content.contains("user"), "field missing: {content}");
        assert!(!content.contains('\u{1b}'), "ANSI escape leaked into file");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn json_file_is_structured() {
        let dir = test_dir("json");
        let path = dir.join("app.json");
        let output = LogOutput::file(&path).rotation(LogRotation::Never);
        let (layers, guards) = RuniqueLog::build_layers(vec![output]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            tracing::warn!(code = 7, "structured line");
        });
        drop(guards);

        let content = std::fs::read_to_string(&path).expect("log file written");
        let first = content.lines().next().expect("at least one line");
        let v: serde_json::Value = serde_json::from_str(first).expect("each line is valid JSON");
        assert_eq!(v["level"], "WARN");
        assert_eq!(v["fields"]["message"], "structured line");
        assert_eq!(v["fields"]["code"], 7);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_sink_receives_records() {
        type CapturedRecord = (tracing::Level, String, Vec<(&'static str, String)>);

        #[derive(Clone, Default)]
        struct Capture(Arc<std::sync::Mutex<Vec<CapturedRecord>>>);
        impl LogSink for Capture {
            fn log(&self, record: &LogRecord<'_>) {
                self.0.lock().unwrap().push((
                    record.level,
                    record.message.clone(),
                    record.fields.clone(),
                ));
            }
        }

        let cap = Capture::default();
        let (layers, guards) = RuniqueLog::build_layers(vec![LogOutput::sink(cap.clone())]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(answer = 42, "hello sink");
        });
        drop(guards);

        let recs = cap.0.lock().unwrap();
        assert_eq!(recs.len(), 1);
        let (level, message, fields) = &recs[0];
        assert_eq!(*level, tracing::Level::INFO);
        assert_eq!(message, "hello sink");
        // `message` is split out; only `answer` remains in fields.
        assert_eq!(fields.as_slice(), &[("answer", "42".to_string())]);
    }

    /// What `.env` turns on for the channels left unset: nothing in
    /// production, the useful ones in development, all of them with `DEBUG`.
    #[test]
    fn env_levels_follow_debug_and_runique_env() {
        use tracing::Level;
        let (info, debug) = (Some(Level::INFO), Some(Level::DEBUG));
        // (useful channel, chatty channel) of a configuration.
        let seen = |log: &RuniqueLog| {
            (
                log.auth.as_ref().and_then(|a| a.login),
                log.forms.as_ref().and_then(|f| f.set_value),
                log.admin.as_ref().and_then(|a| a.list),
            )
        };

        let prod = RuniqueLog::new().with_env_levels(false, false);
        assert_eq!(seen(&prod), (None, None, None));

        let dev = RuniqueLog::new().with_env_levels(true, false);
        assert_eq!(seen(&dev), (info, None, None));

        for dev_too in [false, true] {
            let all = RuniqueLog::new().with_env_levels(dev_too, true);
            assert_eq!(seen(&all), (info, debug, debug), "dev = {dev_too}");
        }
    }

    #[test]
    fn a_level_set_by_hand_survives_the_env_levels() {
        use tracing::Level;
        let log = RuniqueLog::new()
            .auth(|a| a.login(Level::ERROR))
            .forms(|f| f.set_value(Level::TRACE))
            .with_env_levels(true, true);
        assert_eq!(log.auth.as_ref().and_then(|a| a.login), Some(Level::ERROR));
        assert_eq!(
            log.forms.as_ref().and_then(|f| f.set_value),
            Some(Level::TRACE)
        );
        // The channels beside them, left unset, still follow `.env`.
        assert_eq!(log.auth.as_ref().and_then(|a| a.reset), Some(Level::INFO));
        assert_eq!(log.forms.as_ref().and_then(|f| f.field), Some(Level::DEBUG));
    }

    #[test]
    fn manual_keeps_only_what_was_set_by_hand() {
        use tracing::Level;
        let log = RuniqueLog::new()
            .manual()
            .auth(|a| a.login(Level::WARN))
            .with_env_levels(true, true);
        assert_eq!(log.auth.as_ref().and_then(|a| a.login), Some(Level::WARN));
        assert_eq!(log.auth.as_ref().and_then(|a| a.reset), None);
        assert!(log.forms.is_none() && log.session.is_none());
    }

    // Written from cargo-mutants survivors (2026-10-08): each `dev()` turns
    // every channel of its category on, through each setter.
    #[test]
    fn dev_turns_every_channel_on() {
        use tracing::Level;
        let d = Some(Level::DEBUG);
        let a = AdminTracing::new().dev();
        assert_eq!([a.auth, a.crud, a.list, a.bulk], [d; 4]);
        let m = MiddlewareTracing::new().dev();
        assert_eq!(
            [
                m.csrf,
                m.csp,
                m.cors,
                m.rate_limit,
                m.host_validation,
                m.open_redirect,
                m.anti_bot,
                m.https
            ],
            [d; 8]
        );
        let db = DbTracing::new().dev();
        assert_eq!([db.connect, db.query, db.slow], [d; 3]);
        let e = ErrorsTracing::new().dev();
        assert_eq!([e.http, e.render, e.request], [d; 3]);
        assert_eq!(MailerTracing::new().dev().send, d);
        let s = SessionTracing::new().dev();
        assert_eq!([s.store, s.cleanup, s.exclusive_login], [d; 3]);
        // The failures of a subprocess keep a level louder than DEBUG.
        let p = SubprocessTracing::new().dev();
        assert_eq!(
            [p.spawn, p.exit, p.restart, p.upstream, p.refused],
            [d, None, None, None, None]
        );
    }

    #[test]
    fn a_query_is_slow_from_the_limit_on() {
        use std::time::Duration;
        let (second, almost) = (Duration::from_secs(1), Duration::from_millis(999));
        let warn = Some(tracing::Level::WARN);
        let db = DbTracing::new().slow(tracing::Level::WARN);
        assert_eq!([db.level_of(second), db.level_of(almost)], [warn, None]);
        let db = db.slow_after(Duration::from_millis(200));
        assert_eq!(db.level_of(Duration::from_millis(200)), warn);
        assert_eq!(db.level_of(Duration::from_millis(199)), None);
        let off = DbTracing::new().slow_after(Duration::ZERO);
        assert_eq!(off.level_of(second), None);
    }

    #[test]
    fn subprocess_category_keeps_its_levels() {
        use tracing::Level;
        let log = RuniqueLog::new()
            .subprocess(|s| s.spawn(Level::INFO).exit(Level::ERROR))
            .subprocess(|s| s.restart(Level::DEBUG).upstream(Level::TRACE))
            .subprocess(|s| s.refused(Level::WARN));
        let p = log.subprocess.expect("configured");
        assert_eq!(
            [p.spawn, p.exit, p.restart, p.upstream, p.refused],
            [
                Some(Level::INFO),
                Some(Level::ERROR),
                Some(Level::DEBUG),
                Some(Level::TRACE),
                Some(Level::WARN)
            ]
        );
    }

    /// `.env` turns the starts on, and leaves alone what already speaks.
    #[test]
    fn env_levels_never_quieten_a_subprocess_failure() {
        let log = RuniqueLog::new().with_env_levels(true, true);
        let p = log.subprocess.expect("filled");
        assert_eq!(p.spawn, Some(tracing::Level::INFO));
        assert_eq!([p.exit, p.restart, p.upstream, p.refused], [None; 4]);
    }

    /// One line per request and per page: `DEBUG` only.
    #[test]
    fn env_levels_keep_the_lines_of_every_request_for_debug() {
        use tracing::Level;
        let seen = |debug| {
            let log = RuniqueLog::new().with_env_levels(true, debug);
            (
                log.errors.as_ref().and_then(|e| e.request),
                log.templates.as_ref().and_then(|t| t.render),
                log.db.as_ref().and_then(|d| d.slow),
            )
        };
        assert_eq!(seen(false), (None, None, Some(Level::INFO)));
        assert_eq!(
            seen(true),
            (Some(Level::DEBUG), Some(Level::DEBUG), Some(Level::INFO))
        );
    }

    #[test]
    fn an_output_with_a_level_only_gets_what_reaches_it() {
        let (everything, errors) = (Seen::default(), Seen::default());
        let log = RuniqueLog::new()
            .output(LogOutput::sink(everything.clone()))
            .output_at(tracing::Level::ERROR, LogOutput::sink(errors.clone()));
        let (layers, guards) = RuniqueLog::build_layers(log.outputs);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!("broken");
            tracing::warn!("odd");
            tracing::info!("fine");
        });
        drop(guards);
        let messages = |seen: &Seen| -> Vec<String> {
            let seen = seen.0.lock().unwrap();
            seen.iter().map(|(_, message)| message.clone()).collect()
        };
        assert_eq!(messages(&everything), ["broken", "odd", "fine"]);
        assert_eq!(messages(&errors), ["broken"]);
    }

    #[test]
    fn migration_category_keeps_its_levels() {
        use tracing::Level;
        let log = RuniqueLog::new().migration(|m| m.plan(Level::INFO).rollback(Level::WARN));
        let m = log.migration.expect("configured");
        assert_eq!(
            (m.plan, m.apply, m.rollback),
            (Some(Level::INFO), None, Some(Level::WARN))
        );
    }

    #[test]
    fn sink_records_text_and_boolean_fields() {
        type Captured = Vec<(&'static str, String)>;
        #[derive(Clone, Default)]
        struct Capture(Arc<std::sync::Mutex<Vec<Captured>>>);
        impl LogSink for Capture {
            fn log(&self, record: &LogRecord<'_>) {
                self.0.lock().unwrap().push(record.fields.clone());
            }
        }
        let cap = Capture::default();
        let (layers, guards) = RuniqueLog::build_layers(vec![LogOutput::sink(cap.clone())]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(who = "alice", ok = true, "fields");
        });
        drop(guards);
        let recs = cap.0.lock().unwrap();
        assert_eq!(
            recs[0].as_slice(),
            &[("who", "alice".to_string()), ("ok", "true".to_string())]
        );
    }

    // Each builder step hands back the configuration it was given, with its
    // own change: a step that rebuilt a default one would lose the others.
    #[test]
    fn subscriber_level_is_kept_with_the_rest_of_the_configuration() {
        use tracing::Level;
        assert_eq!(RuniqueLog::new().subscriber_level, None);
        let log = RuniqueLog::new()
            .db(|d| d.connect(Level::WARN))
            .output(LogOutput::stdout())
            .subscriber_level("info");
        assert_eq!(log.subscriber_level.as_deref(), Some("info"));
        assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
        assert_eq!(log.outputs.len(), 1);
        // Set again, the last one wins; an owned string is accepted too.
        let log = log.subscriber_level(String::from("trace"));
        assert_eq!(log.subscriber_level.as_deref(), Some("trace"));
    }

    #[test]
    fn external_is_off_by_default_and_keeps_the_rest_of_the_configuration() {
        use tracing::Level;
        assert!(!RuniqueLog::new().external);
        let log = RuniqueLog::new()
            .db(|d| d.connect(Level::WARN))
            .output(LogOutput::stdout())
            .subscriber_level("info")
            .external();
        assert!(log.external);
        assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
        assert_eq!(log.outputs.len(), 1);
        assert_eq!(log.subscriber_level.as_deref(), Some("info"));
    }

    #[test]
    fn admin_and_templates_keep_their_levels_and_the_rest() {
        use tracing::Level;
        let log = RuniqueLog::new()
            .db(|d| d.connect(Level::WARN))
            .admin(|a| a.crud(Level::INFO))
            .admin(|a| a.list(Level::ERROR))
            .templates(|t| t.load(Level::INFO))
            .templates(|t| t.render(Level::TRACE));
        let admin = log.admin.as_ref().expect("admin configured");
        assert_eq!(
            (admin.auth, admin.crud, admin.list, admin.bulk),
            (None, Some(Level::INFO), Some(Level::ERROR), None)
        );
        let templates = log.templates.as_ref().expect("templates configured");
        assert_eq!(
            (templates.load, templates.render),
            (Some(Level::INFO), Some(Level::TRACE))
        );
        assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
        // What was never configured stays off.
        assert!(log.forms.is_none() && log.session.is_none());
    }

    // `dev()` follows `RUNIQUE_ENV` as this process read it: every category
    // at DEBUG in development, the configuration untouched otherwise. The
    // test checks the side the process is on; the other side is the one of
    // `tests/log_subscriber_prod.rs` and `log_subscriber_dev.rs`, one process each.
    #[test]
    fn dev_turns_the_categories_on_only_in_development() {
        use tracing::Level;
        let log = RuniqueLog::new()
            .db(|d| d.connect(Level::WARN))
            .output(LogOutput::stdout())
            .dev();
        assert_eq!(log.outputs.len(), 1, "the outputs are kept either way");
        if is_dev() {
            assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::DEBUG));
            assert!(log.forms.is_some() && log.builder.is_some() && log.errors.is_some());
        } else {
            assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
            assert_eq!(log.db.as_ref().and_then(|d| d.query), None);
            assert!(log.forms.is_none() && log.builder.is_none() && log.errors.is_none());
        }
    }

    #[derive(Clone, Default)]
    struct Seen(Arc<std::sync::Mutex<Vec<(tracing::Level, String)>>>);

    impl LogSink for Seen {
        fn log(&self, record: &LogRecord<'_>) {
            self.0
                .lock()
                .unwrap()
                .push((record.level, record.message.clone()));
        }
    }

    /// What `init_subscriber` returns and says, for a configuration that
    /// installs nothing (`external`), under a thread-local subscriber.
    fn init_and_listen(log: &RuniqueLog) -> (usize, Vec<(tracing::Level, String)>) {
        let seen = Seen::default();
        let (layers, guards) = RuniqueLog::build_layers(vec![LogOutput::sink(seen.clone())]);
        let subscriber = tracing_subscriber::registry().with(layers);
        let given = tracing::subscriber::with_default(subscriber, || log.init_subscriber());
        drop(guards);
        let said = seen.0.lock().unwrap().clone();
        (given.len(), said)
    }

    #[test]
    fn external_with_outputs_warns_that_they_are_ignored() {
        let ignored = crate::translation::t(
            runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED,
        )
        .to_string();
        for output in [
            LogOutput::stdout(),
            LogOutput::file("logs/ignored.log"),
            LogOutput::sink(Seen::default()),
        ] {
            let (guards, said) = init_and_listen(&RuniqueLog::new().output(output).external());
            assert_eq!(guards, 0);
            assert_eq!(said, vec![(tracing::Level::WARN, ignored.clone())]);
        }
    }

    // The other side: nothing to ignore, nothing to say.
    #[test]
    fn external_without_outputs_says_nothing() {
        let (guards, said) = init_and_listen(&RuniqueLog::new().external());
        assert_eq!(guards, 0);
        assert!(said.is_empty(), "{said:?}");
    }

    #[test]
    fn sink_records_unsigned_float_and_signed_fields() {
        type Captured = Vec<(&'static str, String)>;
        #[derive(Clone, Default)]
        struct Capture(Arc<std::sync::Mutex<Vec<Captured>>>);
        impl LogSink for Capture {
            fn log(&self, record: &LogRecord<'_>) {
                self.0.lock().unwrap().push(record.fields.clone());
            }
        }
        let cap = Capture::default();
        let (layers, guards) = RuniqueLog::build_layers(vec![LogOutput::sink(cap.clone())]);
        let subscriber = tracing_subscriber::registry().with(layers);
        tracing::subscriber::with_default(subscriber, || {
            // `u64::MAX` fits no `i64`: it can only come through `record_u64`.
            tracing::info!(
                big = u64::MAX,
                ratio = 1.5f64,
                neg = -3i64,
                count = 0u64,
                "numbers"
            );
        });
        drop(guards);
        let recs = cap.0.lock().unwrap();
        assert_eq!(
            recs[0].as_slice(),
            &[
                ("big", u64::MAX.to_string()),
                ("ratio", "1.5".to_string()),
                ("neg", "-3".to_string()),
                ("count", "0".to_string()),
            ]
        );
    }

    #[test]
    fn log_outputs_describe_themselves() {
        assert_eq!(format!("{:?}", LogOutput::Stdout), "Stdout");
        let file = format!("{:?}", LogOutput::file("logs/app.log"));
        assert!(file.contains("logs/app.log"), "{file}");
    }
}
