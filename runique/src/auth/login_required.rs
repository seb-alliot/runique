//! The middleware behind `login_required`: no page without an account.
use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use crate::auth::user::current_user::CurrentUser;

/// Middleware that redirects to `redirect_url` if the user is not authenticated.
pub(crate) async fn login_required_middleware(
    State(redirect_url): State<Arc<String>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    // The auth middleware puts a `CurrentUser` only for an account the database
    // still accepts. The session alone says who signed in, not that they still
    // may: it survives a logout the store refused.
    if req.extensions().get::<CurrentUser>().is_some() {
        next.run(req).await
    } else {
        Redirect::to(redirect_url.as_str()).into_response()
    }
}
