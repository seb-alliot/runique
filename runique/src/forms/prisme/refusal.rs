//! Why a request body was refused, kept small until it becomes the response.
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::errors::{ErrorContext, too_large};

/// A body Aegis refused. The response is only built when Axum asks for it:
/// a `Response` as the error of every function reading the body would make
/// each of their results as large as a response, refused or not.
#[derive(Debug)]
pub enum BodyRefusal {
    /// A status and its message as the body.
    Status(StatusCode, String),
    /// A 413 of the framework: the message is also the text of the error page.
    TooLarge(String),
    /// An error with its context, for the error page or the debug page.
    Context(Box<ErrorContext>),
}

impl IntoResponse for BodyRefusal {
    fn into_response(self) -> Response {
        match self {
            Self::Status(status, message) => (status, message).into_response(),
            Self::TooLarge(message) => too_large(message),
            Self::Context(context) => (*context).into_error_response(),
        }
    }
}

#[cfg(test)]
#[path = "tests/refusal.rs"]
mod tests;
