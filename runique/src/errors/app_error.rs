//! `AppError`: the error a handler returns. It carries an [`ErrorContext`] and
//! becomes the HTTP response, which the error middleware then renders.
use std::sync::Arc;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::DbErr;
use tera::Tera;
use tracing::error;

use super::context::ErrorContext;
use crate::impl_from_error;

/// Application error returned by handlers: encapsulates an [`ErrorContext`] and implements [`IntoResponse`].
pub struct AppError {
    /// Error context: status code, message, type.
    pub context: ErrorContext,
}

impl AppError {
    /// Wraps an [`ErrorContext`] into an `AppError`.
    pub fn new(context: ErrorContext) -> Self {
        Self { context }
    }

    /// Converts a Tera rendering error into an `AppError`, logging detail in debug mode.
    pub fn map_tera(
        e: tera::Error,
        route: &str,
        tera: &Tera,
        templates_dirs: &[String],
    ) -> Box<Self> {
        // Log the detailed error in the console
        error!(
            template = route,
            error = ?e,
            "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::TEMPLATE_RENDERING_ERROR));

        Box::new(Self {
            context: ErrorContext::from_tera_error(&e, route, tera, templates_dirs),
        })
    }
}

impl_from_error!(
    anyhow::Error => from_anyhow,
    DbErr => database,
    tower_sessions::session::Error => database
);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.context.status_code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        // A 4xx is the client's doing: logged at ERROR, a bot probing unknown
        // URLs would flood the log of a healthy server.
        let level = if status.is_server_error() {
            tracing::Level::ERROR
        } else {
            tracing::Level::INFO
        };
        crate::runique_log!(
            level,
            status = status.as_u16(),
            error_type = ?self.context.error_type,
            message = %self.context.message,
            "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::APPERROR_OCCURRED));

        let mut res = status.into_response();
        //  Insert ErrorContext so that the middleware can retrieve it
        res.extensions_mut().insert(Arc::new(self.context));
        res
    }
}

impl IntoResponse for Box<AppError> {
    fn into_response(self) -> Response {
        (*self).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::{http::StatusCode, response::IntoResponse};
    use tracing_test::traced_test;

    use super::AppError;
    use crate::errors::context::{ErrorContext, ErrorType};

    #[traced_test]
    #[test]
    fn a_client_error_is_info_and_a_server_error_is_error() {
        let _ = AppError::new(ErrorContext::not_found("users")).into_response();
        let _ = AppError::new(ErrorContext::new(
            ErrorType::Internal,
            StatusCode::INTERNAL_SERVER_ERROR,
            "title",
            "boom",
        ))
        .into_response();

        logs_assert(|lines: &[&str]| {
            let at = |level: &str, status: &str| {
                lines
                    .iter()
                    .any(|l| l.contains(level) && l.contains(status))
            };
            match (
                at("INFO", "status=404"),
                at("ERROR", "status=404"),
                at("ERROR", "status=500"),
            ) {
                (true, false, true) => Ok(()),
                _ => Err(format!("{lines:#?}")),
            }
        });
    }
}
