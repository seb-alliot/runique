//! The `tracing` subscriber built from the configuration.
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    EnvFilter, Layer, Registry,
    filter::LevelFilter,
    fmt::{self, format::FmtSpan, time::ChronoLocal},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use super::{
    LogFormat, LogOutput, LogRotation, RuniqueLog,
    output::{
        destination,
        file_format::{FileFields, MarkdownEvent},
    },
};
use crate::config::env::{is_debug, is_dev};

/// A log destination, with the least severe level it gets when it has one.
#[derive(Debug, Clone)]
pub(super) struct Destination {
    pub(super) output: LogOutput,
    pub(super) level: Option<Level>,
}

impl From<LogOutput> for Destination {
    fn from(output: LogOutput) -> Self {
        Self {
            output,
            level: None,
        }
    }
}

impl RuniqueLog {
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
        let filter = std::env::var("RUST_LOG").map_or_else(
            |_| EnvFilter::new(self.default_filter(is_dev() || is_debug())),
            EnvFilter::new,
        );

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

    /// The filter used without `RUST_LOG`: one level for everything, and the
    /// one of `session.library` for `tower_sessions`, never louder than the
    /// first. A `subscriber_level` that names targets is kept as written.
    pub(super) fn default_filter(&self, verbose: bool) -> String {
        let general =
            self.subscriber_level
                .as_deref()
                .unwrap_or(if verbose { "debug" } else { "warn" });
        let Ok(loudest) = general.parse::<LevelFilter>() else {
            return general.to_owned();
        };
        let sessions = self
            .session
            .as_ref()
            .and_then(|session| session.library)
            .map_or(LevelFilter::WARN, LevelFilter::from_level)
            .min(loudest);
        // A target matches by prefix: `tower_sessions_core` is in it too.
        format!("{general},tower_sessions={sessions}")
    }

    /// Builds one `fmt` layer per output plus the matching non-blocking file
    /// guards. Split out from [`init_subscriber`](Self::init_subscriber) so it can
    /// be exercised with a thread-local subscriber in tests (the global one can
    /// only be installed once per process).
    pub(super) fn build_layers(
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
                LogOutput::Custom(sink) => destination::SinkLayer::new(sink).boxed(),
            };
            layers.push(match level {
                Some(level) => layer.with_filter(LevelFilter::from_level(level)).boxed(),
                None => layer,
            });
        }
        (layers, guards)
    }
}
