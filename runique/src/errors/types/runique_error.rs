//! `RuniqueError`: what went wrong inside the framework, by kind, with the
//! level it is logged at and the response it becomes.
use std::sync::Arc;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tera::ErrorKind;
use thiserror::Error;

use super::build_error::BuildError;
use crate::errors::debug::error_context::ErrorType;
use crate::{
    errors::debug::tera_error_template,
    translation::{t, tf},
};

/// Global `Result` alias for the framework.
pub type RuniqueResult<T> = Result<T, RuniqueError>;

/// Centralized application errors of the framework.
#[derive(Debug, Clone, Error)]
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
        /// Shared, so that a clone keeps the cause.
        source: Option<Arc<dyn std::error::Error + Send + Sync>>,
    },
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
    #[track_caller]
    pub fn log(&self) {
        match self {
            RuniqueError::Build(e) => crate::log::errors::build_error(e),
            RuniqueError::Internal => crate::log::errors::internal_error(),
            RuniqueError::Forbidden => crate::log::errors::forbidden(),
            RuniqueError::NotFound => crate::log::errors::not_found(),
            RuniqueError::Validation(msg) => crate::log::errors::validation_error(msg),
            RuniqueError::Database(msg) => crate::log::errors::database_error(msg),
            RuniqueError::Io(msg) => crate::log::errors::io_error(msg),
            RuniqueError::Template { message, .. } => {
                crate::log::errors::template_error(message);
            }
            RuniqueError::Custom { message, source } => {
                crate::log::errors::custom_error(message);
                if let Some(source) = source.as_ref() {
                    crate::log::errors::error_source(source);
                }
            }
        }
    }

    /// The status it is answered with.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::Build(_)
            | Self::Internal
            | Self::Database(_)
            | Self::Io(_)
            | Self::Template { .. }
            | Self::Custom { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub(crate) fn error_type(&self) -> ErrorType {
        match self {
            Self::NotFound => ErrorType::NotFound,
            Self::Validation(_) => ErrorType::Validation,
            Self::Database(_) => ErrorType::Database,
            Self::Template { .. } => ErrorType::Template,
            Self::Build(_)
            | Self::Internal
            | Self::Forbidden
            | Self::Io(_)
            | Self::Custom { .. } => ErrorType::Internal,
        }
    }
}

/// A bare response of its status, carrying the error: the error middleware
/// makes the page of it.
impl IntoResponse for RuniqueError {
    fn into_response(self) -> Response {
        self.log();
        let mut response = self.status().into_response();
        response.extensions_mut().insert(Arc::new(self));
        response
    }
}

// Written from a cargo-mutants survivor (2026-12-02): the only test of `log`
// checked that it doesn't panic.
#[cfg(test)]
#[path = "tests/runique_error.rs"]
mod tests;
