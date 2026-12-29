//! The token a request carries, and the one sent back with the response.
use tower_sessions::Session;

use super::session_token::{new_csrf_token, store_csrf_token, stored_csrf_token};
use crate::{
    log::TraceResult,
    security::csrf::{CSRF_TOKEN_KEY, CsrfToken},
};

/// The token a request is checked against.
pub(crate) enum RequestToken {
    /// The session holds it.
    Kept(CsrfToken),
    /// The visitor has no session: the token is written to one only once it
    /// has been handed out.
    Waiting(CsrfToken),
}

/// The token of the request. A session that exists keeps its own, or gets
/// one when it has none (a token just rotated). A visitor without a session
/// (no cookie, or one whose session expired) gets a token that waits: no
/// session is opened for it here. `None` when the session can't be written.
pub(crate) async fn request_csrf_token(session: &Session, secret: &str) -> Option<RequestToken> {
    if let Some(token) = stored_csrf_token(session).await {
        session.insert(CSRF_TOKEN_KEY, &token).await.trace(
            crate::log::log_level!(middleware.csrf),
            runique_i18n::keys::framework::csrf::log::KEEP_TOKEN,
        )?;
        return Some(RequestToken::Kept(token));
    }
    let token = new_csrf_token(session, secret).await;
    if session.is_empty().await {
        return Some(RequestToken::Waiting(token));
    }
    store_csrf_token(session, &token).await?;
    Some(RequestToken::Kept(token))
}

/// The token the response hands back in `X-CSRF-Token`, once the handler has
/// run: the session's own; else `handed_out`, the waiting token a page or a
/// form of this response carries, written to the session now (which opens
/// it); else a new one when the session holds something (a sign-in that
/// rotated the token, a flash message). `None` for a visitor still without a
/// session, or when the session can't be written.
pub(crate) async fn response_csrf_token(
    session: &Session,
    secret: &str,
    handed_out: Option<CsrfToken>,
) -> Option<CsrfToken> {
    if let Some(token) = stored_csrf_token(session).await {
        return Some(token);
    }
    let token = match handed_out {
        Some(token) => token,
        None => {
            if session.is_empty().await {
                return None;
            }
            new_csrf_token(session, secret).await
        }
    };
    store_csrf_token(session, &token).await?;
    Some(token)
}
