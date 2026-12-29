//! Centralized Runique log configuration: a tree of per-module tracing categories,
//! the `runique_log!` macro, and the global subscriber init.
//!
//! The configuration mirrors the framework module map: one sub-struct per subsystem
//! (`forms`, `middleware`, `session`, `auth`, `admin`, `db`, `mailer`, `migration`,
//! `templates`, `errors`, `builder`, `subprocess`). Each leaf is an `Option<Level>`; `None` means
//! the event is disabled (zero cost).
mod config;
pub use config::RuniqueLog;

mod global;
mod subscriber;
pub(crate) use global::{configured_level, log_level, millis, slow_query_level};
pub use global::{get_log, log_init, reset_log_for_test};

mod init;
mod messages;
mod output;
mod themes;
pub mod trace_ext;

pub use init::init_logging;
pub use output::destination::{LogOutput, LogRecord, LogRotation, LogSink};
pub use output::file_format::LogFormat;
#[cfg(feature = "admin")]
pub(crate) use themes::admin;
pub use themes::admin::AdminTracing;
pub use themes::auth::AuthTracing;
pub use themes::builder::BuilderTracing;
pub use themes::db::DbTracing;
pub use themes::errors::ErrorsTracing;
pub use themes::forms::FormTracing;
pub use themes::mailer::MailerTracing;
pub use themes::middleware::MiddlewareTracing;
pub use themes::migration::MigrationTracing;
pub use themes::session::SessionTracing;
#[cfg(feature = "subprocess")]
pub(crate) use themes::subprocess;
pub use themes::subprocess::SubprocessTracing;
pub use themes::templates::TemplatesTracing;
pub(crate) use themes::{auth, builder, db, errors, forms, mailer, middleware, session, templates};
pub use trace_ext::TraceResult;
