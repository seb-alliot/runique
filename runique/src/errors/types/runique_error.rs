//! `RuniqueError`: what went wrong inside the framework, by kind, with the
//! level it is logged at and the response it becomes.
use std::sync::Arc;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tera::ErrorKind;
use thiserror::Error;
use tracing::{error, info};

use super::build_error::BuildError;
use crate::errors::debug::error_context::{ErrorContext, ErrorType};
use crate::{
    errors::debug::tera_error_template,
    translation::{t, tf},
};

/// Global `Result` alias for the framework.
pub type RuniqueResult<T> = Result<T, RuniqueError>;

/// Centralized application errors of the framework.
#[derive(Debug, Error)]
pub enum RuniqueError {
    #[error("{}", tf(runique_i18n::keys::framework::app::error::BUILD, &[.0]))]
    Build(BuildError),
    #[error("{}", t(runique_i18n::keys::framework::app::error::INTERNAL))]
    Internal,
    #[error("{}", t(runique_i18n::keys::framework::app::error::ACCESS_DENIED))]
    Forbidden,
    #[error("{}", t(runique_i18n::keys::framework::app::error::NOT_FOUND))]
    NotFound,
    #[error("{}", tf(runique_i18n::keys::framework::app::error::VALIDATION, &[.0]))]
    Validation(String),
    #[error("{}", tf(runique_i18n::keys::framework::app::error::DATABASE, &[.0]))]
    Database(String),
    #[error("{}", tf(runique_i18n::keys::framework::app::error::IO, &[.0]))]
    Io(String),
    #[error("{}", tf(runique_i18n::keys::framework::app::error::TEMPLATE, &[.message]))]
    Template {
        message: String,
        /// 1-based line of the failing template source, read from the Tera
        /// error's span (`None` when the error carries no span).
        line: Option<usize>,
        /// The template the error was raised in, read from the Tera error's
        /// report: with `{% extends %}` or `{% include %}` it is not the page
        /// asked for, and `line` belongs to it (`None` when there is no report).
        template: Option<String>,
    },
    #[error("{message}")]
    Custom {
        message: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
}

impl Clone for RuniqueError {
    fn clone(&self) -> Self {
        match self {
            RuniqueError::Build(e) => RuniqueError::Build(e.clone()),
            RuniqueError::Internal => RuniqueError::Internal,
            RuniqueError::Forbidden => RuniqueError::Forbidden,
            RuniqueError::NotFound => RuniqueError::NotFound,
            RuniqueError::Validation(msg) => RuniqueError::Validation(msg.clone()),
            RuniqueError::Database(msg) => RuniqueError::Database(msg.clone()),
            RuniqueError::Io(msg) => RuniqueError::Io(msg.clone()),
            RuniqueError::Template {
                message,
                line,
                template,
            } => RuniqueError::Template {
                message: message.clone(),
                line: *line,
                template: template.clone(),
            },
            RuniqueError::Custom { message, source: _ } => RuniqueError::Custom {
                message: message.clone(),
                source: None,
            },
        }
    }
}

impl From<std::io::Error> for RuniqueError {
    fn from(err: std::io::Error) -> Self {
        RuniqueError::Io(err.to_string())
    }
}

/// The 1-based line a Tera error points at, read from its span. Tera 2 no longer
/// puts a line in the `Display` text (it emits a codespan report), so the span
/// on the error kind is the only reliable source. `#[non_exhaustive]` on
/// `ErrorKind` forces the catch-all arm.
#[must_use]
pub fn tera_error_line(error: &tera::Error) -> Option<usize> {
    match error.kind() {
        ErrorKind::RenderingError(report) | ErrorKind::SyntaxError(report) => {
            Some(report.span().start_line)
        }
        _ => None,
    }
}

impl RuniqueError {
    /// Builds a `Template` error from a Tera error, preserving the failing
    /// template and line.
    #[must_use]
    pub fn template(error: &tera::Error) -> Self {
        RuniqueError::Template {
            message: error.to_string(),
            line: tera_error_line(error),
            template: tera_error_template(error).map(str::to_string),
        }
    }
}

impl From<BuildError> for RuniqueError {
    fn from(err: BuildError) -> Self {
        RuniqueError::Build(err)
    }
}
impl RuniqueError {
    /// Logs the error with the appropriate tracing level (error/info).
    pub fn log(&self) {
        match self {
            RuniqueError::Build(e) => error!(
                "{}",
                tf(
                    runique_i18n::keys::framework::app::error::BUILD,
                    &[&e.to_string()]
                )
            ),
            RuniqueError::Internal => {
                error!("{}", t(runique_i18n::keys::framework::app::error::INTERNAL))
            }
            RuniqueError::Forbidden => info!(
                "{}",
                t(runique_i18n::keys::framework::app::error::FORBIDDEN)
            ),
            RuniqueError::NotFound => info!(
                "{}",
                t(runique_i18n::keys::framework::app::error::NOT_FOUND)
            ),
            RuniqueError::Validation(msg) => {
                info!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::app::error::VALIDATION,
                        &[msg]
                    )
                )
            }
            RuniqueError::Database(msg) => {
                error!(
                    "{}",
                    tf(runique_i18n::keys::framework::app::error::DATABASE, &[msg])
                )
            }
            RuniqueError::Io(msg) => error!(
                "{}",
                tf(runique_i18n::keys::framework::app::error::IO, &[msg])
            ),
            RuniqueError::Template { message, .. } => {
                error!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::app::error::TEMPLATE,
                        &[message]
                    )
                );
            }
            RuniqueError::Custom { message, source } => {
                error!(
                    "{}",
                    tf(
                        runique_i18n::keys::framework::app::error::CUSTOM,
                        &[message]
                    )
                );
                if let Some(source) = source.as_ref() {
                    error!(
                        "{}",
                        tf(
                            runique_i18n::keys::framework::app::error::SOURCE,
                            &[&source.to_string()]
                        )
                    );
                }
            }
        }
    }

    /// Converts the error to `ErrorContext` for rich rendering.
    pub fn to_error_context(&self) -> ErrorContext {
        let (status, error_type, title) = match self {
            RuniqueError::NotFound => (
                StatusCode::NOT_FOUND,
                ErrorType::NotFound,
                (
                    "{}",
                    t(runique_i18n::keys::framework::app::error::NOT_FOUND),
                ),
            ),
            RuniqueError::Forbidden => (
                StatusCode::FORBIDDEN,
                ErrorType::Internal,
                (
                    "{}",
                    t(runique_i18n::keys::framework::app::error::FORBIDDEN),
                ),
            ),
            RuniqueError::Validation(_) => (
                StatusCode::BAD_REQUEST,
                ErrorType::Validation,
                (
                    "{}",
                    t(runique_i18n::keys::framework::app::error::VALIDATION),
                ),
            ),
            RuniqueError::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorType::Database,
                ("{}", t(runique_i18n::keys::framework::app::error::DATABASE)),
            ),
            RuniqueError::Template { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorType::Template,
                ("{}", t(runique_i18n::keys::framework::app::error::TEMPLATE)),
            ),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorType::Internal,
                ("{}", t(runique_i18n::keys::framework::app::error::INTERNAL)),
            ),
        };

        let mut ctx = ErrorContext::new(error_type, status, &title.1, &self.to_string());
        ctx.build_stack_trace(self);
        ctx
    }
}

impl IntoResponse for RuniqueError {
    fn into_response(self) -> Response {
        self.log();

        // Create a rich ErrorContext instead of a simple message
        let error_context = self.to_error_context();
        let status = StatusCode::from_u16(error_context.status_code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        // Attach the ErrorContext to the response so the middleware can retrieve it
        let mut response = status.into_response();
        response.extensions_mut().insert(Arc::new(self));
        response
    }
}

// Written from a cargo-mutants survivor (2026-12-02): the only test of `log`
// checked that it doesn't panic.
#[cfg(test)]
#[path = "tests/runique_error.rs"]
mod tests;
