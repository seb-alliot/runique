use axum::{http::StatusCode, response::IntoResponse};
use tracing_test::traced_test;

use super::AppError;
use crate::errors::debug::error_context::{ErrorContext, ErrorType};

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
