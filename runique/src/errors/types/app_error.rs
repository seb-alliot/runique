//! `AppError`: the error a handler returns. It carries an [`ErrorContext`] and
//! becomes the HTTP response, which the error middleware then renders.
use axum::response::{IntoResponse, Response};
use sea_orm::DbErr;
use tera::Tera;

use crate::errors::debug::error_context::ErrorContext;
use crate::impl_from_error;

/// Application error returned by handlers: encapsulates an [`ErrorContext`] and implements [`IntoResponse`].
#[derive(Debug)]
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
        crate::log::errors::template_rendering_error(route, &e);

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
        let status = self.context.status_code;

        // A 4xx is the client's doing: logged at ERROR, a bot probing unknown
        // URLs would flood the log of a healthy server.
        let (error_type, message) = (&self.context.error_type, &self.context.message);
        if status.is_server_error() {
            crate::log::errors::server_error(status.as_u16(), error_type, message);
        } else {
            crate::log::errors::client_error(status.as_u16(), error_type, message);
        }

        self.context.into_error_response()
    }
}

impl IntoResponse for Box<AppError> {
    fn into_response(self) -> Response {
        (*self).into_response()
    }
}

#[cfg(test)]
#[path = "tests/app_error.rs"]
mod tests;
