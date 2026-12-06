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

use super::{
    build::BuildError,
    context::{ErrorContext, ErrorType},
};
use crate::{
    translation::{t, tf},
    utils::tera_error_template,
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
mod tests {
    use tracing_test::traced_test;

    use super::RuniqueError;
    use crate::{
        errors::build::BuildError,
        translation::{Lang, with_lang},
    };

    /// One captured line at `level` carrying `message`.
    fn logged(lines: &[&str], level: &str, message: &str) -> Result<(), String> {
        if lines
            .iter()
            .any(|line| line.contains(level) && line.contains(message))
        {
            Ok(())
        } else {
            Err(format!("no {level} line with {message:?} in {lines:#?}"))
        }
    }

    #[traced_test]
    #[tokio::test]
    async fn each_kind_is_logged_at_its_level_with_its_message() {
        // In English, whatever language another test has set for the process.
        with_lang(Lang::En, async {
            RuniqueError::Build(BuildError::validation("v")).log();
            RuniqueError::Internal.log();
            RuniqueError::Forbidden.log();
            RuniqueError::NotFound.log();
            RuniqueError::Validation("champ".into()).log();
            RuniqueError::Database("perdue".into()).log();
            RuniqueError::Io("disque".into()).log();
            RuniqueError::Template {
                message: "tmpl".into(),
                line: None,
                template: None,
            }
            .log();
            RuniqueError::Custom {
                message: "msg".into(),
                source: Some("cause".into()),
            }
            .log();
        })
        .await;

        for (level, message) in [
            ("ERROR", "Build error: Build validation failed"),
            ("ERROR", "Internal error"),
            ("INFO", "Access forbidden"),
            ("INFO", "Resource not found"),
            ("INFO", "Validation error: champ"),
            ("ERROR", "Database error: perdue"),
            ("ERROR", "IO error: disque"),
            ("ERROR", "Template error: tmpl"),
            ("ERROR", "Custom error: msg"),
            ("ERROR", "Source: cause"),
        ] {
            logs_assert(|lines: &[&str]| logged(lines, level, message));
        }
    }

    #[traced_test]
    #[test]
    fn an_error_without_a_source_logs_no_source_line() {
        RuniqueError::Custom {
            message: "msg".into(),
            source: None,
        }
        .log();
        logs_assert(|lines: &[&str]| match lines.len() {
            1 => Ok(()),
            n => Err(format!("{n} lines: {lines:#?}")),
        });
    }
}
