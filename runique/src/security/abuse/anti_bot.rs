//! Anti-bot middleware: injects a session-bound random honeypot field name into every request.
//! The field name is generated for a session that has none, with no recognizable prefix, and
//! stored in it once a form may carry it: a page without a form opens no session.
//! On POST, `Request::form()` checks if the field was filled and sets `force_invalid`.
use axum::{body::Body, http::Request, middleware::Next, response::Response};
use tower_sessions::Session;

use crate::security::csrf::token_handed_out;

/// Session key under which the anti-bot middleware keeps the name it drew
/// for the honeypot field of this session.
const HP_FIELD_KEY: &str = "_hp";

/// Axum extension injected by the anti-bot middleware.
/// Contains the honeypot field name for this session.
#[derive(Clone, Debug)]
pub struct HoneypotFieldName(pub String);

fn generate_field_name() -> String {
    let bytes: [u8; 8] = rand::random();
    hex::encode(bytes)
}

/// Gives every request the name of its honeypot field: the session's own, or
/// a new one for a session that has none. The new name is written to the
/// session once the handler has run, and only when a form may carry it (the
/// CSRF token was handed out) or the session holds something already: a
/// visitor without a session gets none for a page without a form.
pub async fn anti_bot_middleware(session: Session, mut req: Request<Body>, next: Next) -> Response {
    let kept_name = session
        .get::<String>(HP_FIELD_KEY)
        .await
        .inspect_err(|error| crate::log::middleware::honeypot_name_not_read(error))
        .ok();
    let is_kept = matches!(kept_name, Some(Some(_)));
    let field_name = kept_name.flatten().unwrap_or_else(generate_field_name);

    req.extensions_mut()
        .insert(HoneypotFieldName(field_name.clone()));
    let res = next.run(req).await;

    if !is_kept
        && (token_handed_out() || !session.is_empty().await)
        && let Err(e) = session.insert(HP_FIELD_KEY, &field_name).await
    {
        crate::log::middleware::honeypot_name_not_kept(&e);
    }
    res
}

#[cfg(test)]
#[path = "tests/anti_bot.rs"]
mod tests;
