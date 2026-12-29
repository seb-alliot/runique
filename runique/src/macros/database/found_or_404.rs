//! A row looked up for a page: the row, a 404 without one, a 500 when the
//! database fails.
use axum::http::StatusCode;
use sea_orm::DbErr;

use crate::{
    aliases::AppResult,
    errors::{AppError, ErrorContext, ErrorType},
    translation::t,
};

/// The error carries its context: once it is the response, the error
/// middleware renders the page (`404.html` / `500.html`, or the debug page
/// with the reason).
pub(super) fn found_or_404<T>(row: Result<Option<T>, DbErr>, error_msg: &str) -> AppResult<T> {
    match row {
        Ok(Some(row)) => Ok(row),
        Ok(None) => Err(Box::new(AppError::new(ErrorContext::new(
            ErrorType::NotFound,
            StatusCode::NOT_FOUND,
            &t(runique_i18n::keys::framework::app::label::NOT_FOUND),
            error_msg,
        )))),
        Err(e) => Err(Box::new(AppError::new(ErrorContext::database(e)))),
    }
}
