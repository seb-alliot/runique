//! The token kept in the session.
use tower_sessions::Session;

use crate::{
    auth::{constants::SESSION_USER_ID_KEY, session::is_authenticated},
    schema::pk_type::Pk,
    security::csrf::{CSRF_TOKEN_KEY, CsrfContext, CsrfToken},
};

/// The CSRF token the session holds, if any. Reading it opens no session.
pub(crate) async fn stored_csrf_token(session: &Session) -> Option<CsrfToken> {
    session
        .get::<CsrfToken>(CSRF_TOKEN_KEY)
        .await
        .inspect_err(|error| crate::log::middleware::csrf_token_not_read(error))
        .ok()
        .flatten()
}

/// A new token, bound to the user when someone is logged in, to the session
/// otherwise. Written nowhere.
pub(crate) async fn new_csrf_token(session: &Session, secret: &str) -> CsrfToken {
    if is_authenticated(session).await {
        let user_id: Pk = session
            .get::<Pk>(SESSION_USER_ID_KEY)
            .await
            .inspect_err(|error| crate::log::middleware::csrf_account_not_read(error))
            .ok()
            .flatten()
            .unwrap_or_default();
        CsrfToken::generate_with_context(&CsrfContext::Authenticated { user_id }, secret)
    } else {
        let session_id = session.id().map(|id| id.to_string()).unwrap_or_default();
        CsrfToken::generate_with_context(
            &CsrfContext::Anonymous {
                session_id: &session_id,
            },
            secret,
        )
    }
}

/// Writes `token` to the session, which opens it when the visitor had none.
/// `None` when the session can't be written.
pub(crate) async fn store_csrf_token(session: &Session, token: &CsrfToken) -> Option<()> {
    // A new token means the session had none: a first form, a rotation, or a
    // session that expired — the forms of pages opened before it will be refused.
    crate::log::middleware::csrf_token_new();
    session
        .insert(CSRF_TOKEN_KEY, token)
        .await
        .inspect_err(|error| crate::log::middleware::csrf_token_not_written(error))
        .ok()
}
