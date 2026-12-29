//! The CSRF middleware: refuses a write request without a valid token.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderValue, Method, Request, StatusCode, header::LOCATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tower_sessions::Session;

use super::request_token::{RequestToken, request_csrf_token, response_csrf_token};
use crate::{
    aliases::AEngine,
    http::RequestExtensions,
    security::{
        csrf::{csrf_required, is_csrf_exempt, log_refusal, verify_token, watch_token_hand_out},
        hosts::allowed_hosts::FromLinkedHost,
    },
    translation::t,
};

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
            let valid = req
                .headers()
                .get("X-CSRF-Token")
                .and_then(|h| h.to_str().ok())
                .is_some_and(|masked| verify_token(masked, session_token.as_str()));

            if !valid {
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
