//! A new token for a session.
use tower_sessions::Session;

use super::token::CSRF_TOKEN_KEY;

/// Drops the session's CSRF token so the next one is a new one. Call it
/// whenever the privilege level changes: `login()` and `logout()` do. The CSRF
/// middleware issues the replacement before the response leaves, so a custom
/// auth flow only has to call this.
pub async fn rotate_csrf_token(session: &Session) -> Result<(), tower_sessions::session::Error> {
    crate::log::middleware::csrf_token_dropped();
    session.remove_value(CSRF_TOKEN_KEY).await.map(|_| ())
}
