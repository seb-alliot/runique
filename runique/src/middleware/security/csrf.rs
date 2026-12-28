//! CSRF Middleware: generates and stores the token in session, validates mutating requests.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderValue, Method, Request, StatusCode, header::LOCATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use subtle::ConstantTimeEq;
use tera::{Function, Kwargs, TeraResult, Value, escape_html};
use tower_sessions::Session;

use crate::{
    auth::{constants::SESSION_USER_ID_KEY, session::is_authenticated},
    forms::prisme::extractor::{csrf_required, is_csrf_exempt},
    http::RequestExtensions,
    log::TraceResult,
    middleware::security::allowed_hosts::FromLinkedHost,
    schema::pk::Pk,
    security::{
        constants::CSRF_TOKEN_KEY,
        csrf::{CsrfContext, CsrfToken, note_token_handed_out, watch_token_hand_out},
    },
    translation::t,
    utils::aliases::AEngine,
};

/// Tera function backing the `{{ csrf_token(...) }}` template call: renders
/// the current request's CSRF token as a hidden `<input>`, HTML-escaping it
/// before emitting the unescaped tag markup.
pub struct CsrfTokenFunction;

// `tera::State` is aliased locally: `axum::extract::State` is already imported above.
impl Function<TeraResult<Value>> for CsrfTokenFunction {
    fn is_safe(&self) -> bool {
        true
    }

    fn call(&self, kwargs: Kwargs, _: &tera::State) -> TeraResult<Value> {
        let token = kwargs.get::<&str>(CSRF_TOKEN_KEY)?.unwrap_or("");
        note_token_handed_out();

        // Escaped even though the generator only emits attribute-safe characters:
        // the tag is emitted unescaped, so it must not depend on a guarantee made
        // elsewhere. Mirrors the `csrf_field` filter.
        let mut escaped = Vec::new();
        escape_html(token, &mut escaped).map_err(|e| {
            tera::Error::chain(
                crate::translation::t(
                    runique_i18n::keys::framework::csrf::error::ESCAPE_TOKEN_FAILED,
                ),
                e,
            )
        })?;
        let token = String::from_utf8(escaped)?;

        Ok(Value::safe_string(&format!(
            r#"<input type="hidden" name="csrf_token" value="{token}">"#
        )))
    }
}

/// Gives every request its CSRF token (exempt or not) and enforces it on
/// every non-safe method (`csrf_required`: everything except GET/HEAD, so
/// also OPTIONS/TRACE, fail-closed), unless
/// the path is in `csrf.exempt_paths` (`is_csrf_exempt`). Both checks are
/// shared with `Request::form()`'s own guard (`forms/extractor.rs`) so this
/// middleware and the extractor can never silently diverge. OPTIONS
/// preflight never actually reaches this far when CORS is configured: see
/// `SLOT_CORS`'s doc comment.
///
/// A session is never opened only to hold a token nobody received. A
/// session that exists keeps its token, or gets one when it has none. A
/// visitor without a session gets a token that waits: it is written to a
/// session, opening it, only once it has been handed out (a form, a page
/// carrying it, `CsrfToken::masked`), or once the handler has put something
/// else in the session. Until then no token of that visitor can be valid, so
/// its writes are refused as before.
///
/// `exempt_paths` only skips *validation*: the token is still
/// generated and injected into request extensions for exempt paths too, so
/// `Request`/`RuniqueContext` (which unconditionally expect a `CsrfToken`
/// extension) keep working for a handler that's exempt from CSRF but still
/// wants everything else `Request` provides (session, template context, …).
///
/// An `X-CSRF-Token` header is checked with a constant-time comparison
/// (`ct_eq`) against the session token, so a wrong guess can't be
/// distinguished from a right one by response timing. Requests without that
/// header are only allowed through when they are form submissions
/// (urlencoded/multipart); Prisme then validates the `csrf_token` form field
/// itself; a JSON request with no header is rejected outright, and so is a form
/// sent from another site. The
/// token exposed back to the client via the `X-CSRF-Token` response header,
/// when the session holds one,
/// is masked per response as a BREACH mitigation,
/// and a GET/HEAD request's own `csrf_token` query parameter is stripped via
/// redirect so a token never lingers in browser history or referrer headers.
pub async fn csrf_middleware(
    State(engine): State<AEngine>,
    session: Session,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    // Strip csrf_token from GET query params to avoid token exposure in URLs
    if matches!(req.method(), &Method::GET | &Method::HEAD) {
        let uri = req.uri();
        if let Some(query) = uri.query()
            && query.split('&').any(|p| p.starts_with("csrf_token="))
        {
            let clean_query: String = query
                .split('&')
                .filter(|p| !p.starts_with("csrf_token="))
                .collect::<Vec<_>>()
                .join("&");

            let new_uri = if clean_query.is_empty() {
                uri.path().to_string()
            } else {
                format!("{}?{}", uri.path(), clean_query)
            };

            if let Ok(location) = HeaderValue::from_str(&new_uri) {
                let mut res = (StatusCode::FOUND, "").into_response();
                res.headers_mut().insert(LOCATION, location);
                return res;
            }
        }
    }

    // Exempt paths (webhooks with their own signature verification) still get a token
    // generated and injected below — only the *validation* is skipped further down.
    // Bailing out here entirely used to also skip token generation, which meant
    // `Request`/`RuniqueContext` (which unconditionally expect a `CsrfToken` extension)
    // failed with a 500 on any exempt handler that used them for anything else
    // (session access, template context, …) — exempting a path from CSRF checks
    // shouldn't also break an unrelated feature.
    let exempt = is_csrf_exempt(req.uri().path(), &engine.config.server.csrf.exempt_paths);

    let secret = &engine.config.server.security.secret_key;

    let Some(request_token) = request_csrf_token(&session, secret).await else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            t(runique_i18n::keys::framework::csrf::error::SESSION_WRITE),
        )
            .into_response();
    };
    // A waiting token is in no session: nothing the client sends can match it.
    let (session_token, waiting_token) = match request_token {
        RequestToken::Kept(token) => (token, None),
        RequestToken::Waiting(token) => (token.clone(), Some(token)),
    };

    if !exempt && csrf_required(req.method()) {
        let has_header = req.headers().contains_key("X-CSRF-Token");

        // If header present, we validate (AJAX request)
        if has_header {
            let header_token = req
                .headers()
                .get("X-CSRF-Token")
                .and_then(|h| h.to_str().ok())
                .and_then(|masked| CsrfToken::unmasked(masked).ok());

            match header_token {
                Some(token)
                    if token
                        .as_str()
                        .as_bytes()
                        // ct_eq: constant-time comparison — prevents an attacker
                        // from guessing the token byte by byte via response time
                        .ct_eq(session_token.as_str().as_bytes())
                        .into() =>
                {
                    // OK, continue
                }
                _ => {
                    log_refusal(
                        req.uri().path(),
                        runique_i18n::keys::framework::csrf::log::REASON_HEADER_INVALID,
                    );
                    return (
                        StatusCode::FORBIDDEN,
                        t(runique_i18n::keys::framework::csrf::error::INVALID),
                    )
                        .into_response();
                }
            }
        } else {
            // No CSRF header: allowed only for HTML form submissions
            // (urlencoded / multipart). JSON requests without header are blocked.
            let ct = req
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            let is_form = ct.starts_with("application/x-www-form-urlencoded")
                || ct.starts_with("multipart/form-data");
            if !is_form {
                log_refusal(
                    req.uri().path(),
                    runique_i18n::keys::framework::csrf::log::REASON_NOT_A_FORM,
                );
                return (
                    StatusCode::FORBIDDEN,
                    t(runique_i18n::keys::framework::csrf::error::REQUIRED),
                )
                    .into_response();
            }
            // A form posted from another site is refused here, before any
            // handler: one reading its body with an Axum extractor rather than
            // `Request::form()` would never check the token.
            if from_another_site(&req) {
                log_refusal(
                    req.uri().path(),
                    runique_i18n::keys::framework::csrf::log::REASON_CROSS_SITE,
                );
                return (
                    StatusCode::FORBIDDEN,
                    t(runique_i18n::keys::framework::csrf::error::CROSS_SITE),
                )
                    .into_response();
            }
            // Otherwise, we let Prisme validate the form field
        }
    }

    // Inject the raw session token for the request pipeline (form() validation).
    let extensions = RequestExtensions::new().with_csrf_token(session_token.clone());
    extensions.inject_request(&mut req);

    let (mut res, handed_out) = watch_token_hand_out(next.run(req)).await;

    // Read the token again: the handler may have rotated it (`login()` and
    // `logout()` do), and handing the old one back would leave the
    // frontend with a token the session no longer accepts. If the session
    // can't be written, no header at all rather than a stale token.
    let handed_out_token = waiting_token.filter(|_| handed_out);
    let exposed = response_csrf_token(&session, secret, handed_out_token).await;

    // Expose the token to the frontend, masked per-response (BREACH mitigation).
    // If masking ever fails (would only happen on a non-hex token, which the
    // generator never produces), skip the header rather than leaking the raw
    // unmasked session token in the response.
    if let Some(token) = exposed
        && let Ok(masked) = token.masked_unnoted()
        && let Ok(hv) = HeaderValue::from_str(masked.as_str())
    {
        res.headers_mut().insert("X-CSRF-Token", hv);
    }

    res
}

/// One line per CSRF refusal, whoever decides it (this middleware, a form,
/// the admin, an upload). Without it, nothing says the token is why a request
/// or a form was turned down. `at` is the path, or the form's name.
pub(crate) fn log_refusal(at: &str, reason: &'static str) {
    if let Some(level) = crate::log::log_level!(middleware.csrf) {
        crate::runique_log!(
            level,
            at = %at,
            reason = %t(reason),
            "{}",
            t(runique_i18n::keys::framework::csrf::log::REFUSED)
        );
    }
}

/// `Sec-Fetch-Site` says the request comes from a page of another site
/// (`cross-site`) or of a subdomain (`same-site`). The browser sets it, a page
/// can neither set nor remove it; a client that doesn't send it (an old
/// browser, curl) is left to the token. A page of a linked host is at home:
/// the hosts middleware recognized it, and its token is still checked.
fn from_another_site(req: &Request<Body>) -> bool {
    if req.extensions().get::<FromLinkedHost>().is_some() {
        return false;
    }
    req.headers()
        .get("sec-fetch-site")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            let v = v.trim();
            v.eq_ignore_ascii_case("cross-site") || v.eq_ignore_ascii_case("same-site")
        })
}

/// Drops the session's CSRF token so the next one is a new one. Call it
/// whenever the privilege level changes: `login()` and `logout()` do. The CSRF
/// middleware issues the replacement before the response leaves, so a custom
/// auth flow only has to call this.
pub async fn rotate_csrf_token(session: &Session) -> Result<(), tower_sessions::session::Error> {
    if let Some(level) = crate::log::log_level!(middleware.csrf) {
        crate::runique_log!(
            level,
            "{}",
            t(runique_i18n::keys::framework::csrf::log::TOKEN_DROPPED)
        );
    }
    session.remove_value(CSRF_TOKEN_KEY).await.map(|_| ())
}

/// The token a request is checked against.
enum RequestToken {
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
async fn request_csrf_token(session: &Session, secret: &str) -> Option<RequestToken> {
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
async fn response_csrf_token(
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

/// The CSRF token the session holds, if any. Reading it opens no session.
async fn stored_csrf_token(session: &Session) -> Option<CsrfToken> {
    session
        .get::<CsrfToken>(CSRF_TOKEN_KEY)
        .await
        .trace(
            crate::log::log_level!(middleware.csrf),
            runique_i18n::keys::framework::csrf::log::READ_TOKEN,
        )
        .flatten()
}

/// A new token, bound to the user when someone is logged in, to the session
/// otherwise. Written nowhere.
async fn new_csrf_token(session: &Session, secret: &str) -> CsrfToken {
    if is_authenticated(session).await {
        let user_id: Pk = session
            .get::<Pk>(SESSION_USER_ID_KEY)
            .await
            .trace(
                crate::log::log_level!(middleware.csrf),
                runique_i18n::keys::framework::csrf::log::READ_ACCOUNT,
            )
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
async fn store_csrf_token(session: &Session, token: &CsrfToken) -> Option<()> {
    // A new token means the session had none: a first form, a rotation, or a
    // session that expired — the forms of pages opened before it will be refused.
    if let Some(level) = crate::log::log_level!(middleware.csrf) {
        crate::runique_log!(
            level,
            "{}",
            t(runique_i18n::keys::framework::csrf::log::TOKEN_NEW)
        );
    }
    session.insert(CSRF_TOKEN_KEY, token).await.trace(
        crate::log::log_level!(middleware.csrf),
        runique_i18n::keys::framework::csrf::log::WRITE_TOKEN,
    )
}

#[cfg(test)]
mod log_refusal_tests {
    use tracing::Level;
    use tracing_test::traced_test;

    use super::log_refusal;
    use crate::log::{RuniqueLog, log_init, reset_log_for_test};

    #[traced_test]
    #[test]
    #[serial_test::serial]
    fn a_refusal_is_logged_only_when_the_csrf_channel_is_set() {
        let reason = runique_i18n::keys::framework::csrf::log::REASON_NOT_A_FORM;

        reset_log_for_test();
        log_init(RuniqueLog::new());
        log_refusal("/csrf-off", reason);
        assert!(!logs_contain("/csrf-off"));

        reset_log_for_test();
        log_init(RuniqueLog::new().middleware(|m| m.csrf(Level::WARN)));
        log_refusal("/csrf-on", reason);
        assert!(logs_contain("/csrf-on"));
        reset_log_for_test();
    }
}
