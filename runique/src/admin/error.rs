//! What stops an admin page: a refusal of the gate, the database, or the page
//! itself. A handler returns it with `?`.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;

use crate::{
    admin::router::AdminState,
    auth::gate::{GateError, Refusal, decision::refusal::RefusalReason},
    errors::{AppError, ErrorContext},
    flash::Message,
};

/// Why an admin request couldn't be served.
#[derive(Debug)]
pub(crate) enum AdminError {
    /// The gate said no: the same answer whatever the reason.
    Refused(Refusal),
    /// The database failed: logged with the error page, never shown as is.
    Db(DbErr),
    /// An error page: a model that doesn't exist, a template that fails.
    Page(Box<AppError>),
}

/// What an admin page answers.
pub(crate) type AdminResult = Result<Response, AdminError>;

impl AdminError {
    /// A resource key that matches no registered model.
    pub(crate) fn unknown_resource(resource: &str) -> Self {
        Self::Page(Box::new(AppError::new(ErrorContext::not_found(resource))))
    }
}

impl From<Refusal> for AdminError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<RefusalReason> for AdminError {
    #[track_caller]
    fn from(reason: RefusalReason) -> Self {
        Self::Refused(Refusal::new(reason))
    }
}

impl From<GateError> for AdminError {
    fn from(error: GateError) -> Self {
        match error {
            GateError::Refused(refusal) => Self::Refused(refusal),
            GateError::Db(error) => Self::Db(error),
        }
    }
}

impl From<DbErr> for AdminError {
    fn from(error: DbErr) -> Self {
        Self::Db(error)
    }
}

impl From<Box<AppError>> for AdminError {
    fn from(error: Box<AppError>) -> Self {
        Self::Page(error)
    }
}

/// The sentence of a refusal, carried by its response up to
/// [`refused_to_dashboard`].
#[derive(Clone)]
struct RefusedSentence(String);

/// A refusal is a 403 until [`refused_to_dashboard`] turns it into a message:
/// a response is built without waiting, the message is written in the session.
impl IntoResponse for AdminError {
    fn into_response(self) -> Response {
        match self {
            Self::Refused(refusal) => {
                let mut response = StatusCode::FORBIDDEN.into_response();
                response
                    .extensions_mut()
                    .insert(RefusedSentence(refusal.message()));
                response
            }
            Self::Db(error) => AppError::new(ErrorContext::database(error)).into_response(),
            Self::Page(error) => error.into_response(),
        }
    }
}

/// Around the admin's pages: a refusal becomes a message on the dashboard.
pub(crate) async fn refused_to_dashboard(
    Extension(admin): Extension<Arc<AdminState>>,
    notices: Message,
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    let Some(RefusedSentence(sentence)) = response.extensions_mut().remove() else {
        return response;
    };
    notices.error(sentence).await;
    Redirect::to(&admin.paths.dashboard).into_response()
}

#[cfg(test)]
#[path = "tests/error.rs"]
mod tests;
