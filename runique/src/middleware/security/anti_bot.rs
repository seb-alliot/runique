//! Anti-bot middleware: injects a session-bound random honeypot field name into every request.
//! The field name is generated for a session that has none, with no recognizable prefix, and
//! stored in it once a form may carry it: a page without a form opens no session.
//! On POST, `Request::form()` checks if the field was filled and sets `force_invalid`.
use axum::{body::Body, extract::State, http::Request, middleware::Next, response::Response};
use tower_sessions::Session;

use crate::{log::TraceResult, security::csrf::token_handed_out, utils::aliases::AEngine};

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
pub async fn anti_bot_middleware(
    State(_engine): State<AEngine>,
    session: Session,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let kept_name = session.get::<String>(HP_FIELD_KEY).await.trace(
        crate::log::log_level!(middleware.anti_bot),
        runique_i18n::keys::framework::forms::log::ANTI_BOT_READ_NAME,
    );
    let is_kept = matches!(kept_name, Some(Some(_)));
    let field_name = kept_name.flatten().unwrap_or_else(generate_field_name);

    req.extensions_mut()
        .insert(HoneypotFieldName(field_name.clone()));
    let res = next.run(req).await;

    if !is_kept
        && (token_handed_out() || !session.is_empty().await)
        && let Err(e) = session.insert(HP_FIELD_KEY, &field_name).await
    {
        tracing::warn!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::middleware::log::HONEYPOT_FIELD_NAME_INSERT_INTO_SESSION));
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_field_name_is_hex16() {
        let name = generate_field_name();
        assert_eq!(name.len(), 16, "field name must be 16 hex chars");
        assert!(
            name.chars().all(|c| c.is_ascii_hexdigit()),
            "field name must be hex: {name}"
        );
    }

    #[test]
    fn test_generate_field_name_is_random() {
        let names: std::collections::HashSet<String> =
            (0..20).map(|_| generate_field_name()).collect();
        assert!(names.len() > 1, "field names should be random");
    }

    #[test]
    fn test_honeypot_field_name_clone() {
        let hp = HoneypotFieldName("abc123".to_string());
        let hp2 = hp.clone();
        assert_eq!(hp.0, hp2.0);
    }
}
