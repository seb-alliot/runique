//! HTTP error management middleware: renders the HTML error pages (`{code}.html`, the debug page).
use std::{sync::Arc, time::Instant};

use axum::{
    body::Body,
    extract::Extension,
    http::{
        HeaderMap, HeaderValue, Method, Request, StatusCode, Uri,
        header::{CONTENT_TYPE, HeaderName, RETRY_AFTER},
    },
    middleware::Next,
    response::Response,
};
use tera::Tera;
use tracing::{Level, Span, error, instrument};
use tracing_futures::Instrument;

use super::render::{render_debug_error_from_context, render_status_page};
use crate::{
    aliases::AEngine,
    auth::session::store::cleaning_store::watch_session_refusal,
    config::RuniqueConfig,
    errors::{
        ErrorContext, ErrorType, FrameworkTooLarge, RequestSnapshot, RuniqueError,
        debug_templates_dirs,
    },
    security::csrf::CsrfToken,
    translation::t,
};

/// Level for non-critical HTTP error diagnostics (status/path of handled errors).
/// `None` (disabled) by default; opt-in observability via `errors.http`.
fn errors_http_level() -> Option<Level> {
    crate::log::log_level!(errors.http)
}

/// A header whose name holds one of these is left off the debug page: such a
/// page ends up in screenshots, shared screens and issues. `auth` also covers
/// `authorization` and `authenticate`.
const SENSITIVE_HEADER_WORDS: &[&str] = &[
    "auth",
    "cookie",
    "session",
    "token",
    "key",
    "secret",
    "password",
    "passwd",
    "credential",
    "signature",
];

pub(crate) fn redact_sensitive_path(path: &str) -> String {
    let mut parts: Vec<&str> = path.split('/').collect();
    if let Some(index) = parts.iter().position(|part| {
        let part = part.to_ascii_lowercase();
        ["reset", "token", "password", "forgot", "invite", "verify"]
            .iter()
            .any(|marker| part.contains(marker))
    }) && let Some(secret) = parts.get_mut(index + 1)
    {
        *secret = "[redacted]";
    }
    parts.join("/")
}

/// What an error page shows of the request, its secrets left out.
fn snapshot_of(method: &Method, uri: &Uri, headers: &HeaderMap) -> RequestSnapshot {
    RequestSnapshot {
        method: method.to_string(),
        path: redact_sensitive_path(uri.path()),
        query: None,
        headers: headers
            .iter()
            .filter(|(name, _)| {
                // A header name is always lowercase here.
                !SENSITIVE_HEADER_WORDS
                    .iter()
                    .any(|word| name.as_str().contains(word))
            })
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect(),
    }
}

/// Principal Runique middleware with tracing + debug.
///
/// The span records only `method` + `uri`, never the full `request` Debug, which
/// would dump every header onto every child log line and drown the console.
#[instrument(
    name = "RuniqueRequest",
    skip(engine, next, request),
    fields(method = %request.method(), uri = %redact_sensitive_path(request.uri().path()))
)]
pub async fn error_handler_middleware(
    Extension(engine): Extension<AEngine>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let Some(level) = crate::log::log_level!(errors.request) else {
        return answer(engine, request, next).await;
    };
    let method = request.method().clone();
    let path = redact_sensitive_path(request.uri().path());
    let started = Instant::now();
    let response = answer(engine, request, next).await;
    crate::runique_log!(
        level,
        method = %method,
        path = %path,
        status = response.status().as_u16(),
        duration_ms = crate::log::millis(started.elapsed()),
        "{}", t(runique_i18n::keys::framework::http::log::REQUEST_ANSWERED)
    );
    response
}

/// The handler's response, or the error page that takes its place.
async fn answer(engine: AEngine, request: Request<Body>, next: Next) -> Response {
    let (tera, config) = (engine.tera.clone(), engine.config.clone());
    // --- Collect request info ---
    let csrf_token: Option<String> = request.extensions().get::<CsrfToken>().map(|t| t.0.clone());
    // Kept as received: only an error page turns them into a snapshot.
    let (method, uri, headers) = (
        request.method().clone(),
        request.uri().clone(),
        request.headers().clone(),
    );

    // --- Execute request within tracing span ---
    let span = Span::current();
    let (mut response, session_refused) =
        watch_session_refusal(next.run(request).instrument(span.clone())).await;

    // The session layer answers a bare 500 when the store is full: it is an
    // overload, which the 503 page says with the time to wait.
    if session_refused && response.status() == StatusCode::INTERNAL_SERVER_ERROR {
        *response.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
    }
    let status = response.status();

    // Only the 400s Runique built itself (`ErrorType::BadRequest`, e.g. a bad
    // query string): an API's own 400 body is left untouched.
    let framework_bad_request = status == StatusCode::BAD_REQUEST
        && response
            .extensions()
            .get::<Arc<ErrorContext>>()
            .is_some_and(|ctx| matches!(ctx.error_type, ErrorType::BadRequest));

    // A 413 Runique built (an upload or a form over its limit): direct
    // rendering, like the 429. The debug page would add nothing to it.
    if status == StatusCode::PAYLOAD_TOO_LARGE
        && let Some(FrameworkTooLarge(reason)) = response.extensions().get::<FrameworkTooLarge>()
    {
        return render_status_page(&tera, &config, csrf_token, status, Some(reason.as_str()));
    }

    // An API's own error: whoever reads JSON gets it as the handler wrote it.
    if is_json(&response) {
        return response;
    }

    // --- Error handling ---
    if status.is_server_error()
        || status == StatusCode::NOT_FOUND
        || status == StatusCode::TOO_MANY_REQUESTS
        || framework_bad_request
    {
        // 429: direct rendering, no debug page. The wait the limiter advertised
        // stays on the page: this replacement would otherwise drop it.
        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response.headers().get(RETRY_AFTER).cloned();
            let mut page = render_status_page(&tera, &config, csrf_token, status, None);
            if let Some(value) = retry_after {
                page.headers_mut().insert(RETRY_AFTER, value);
            }
            return page;
        }

        // 503: capacity/overload — direct rendering with Retry-After, no debug page
        if status == StatusCode::SERVICE_UNAVAILABLE {
            let mut page = render_status_page(&tera, &config, csrf_token, status, None);
            page.headers_mut().insert(
                RETRY_AFTER,
                HeaderValue::from(SERVICE_UNAVAILABLE_RETRY_AFTER_SECS),
            );
            return page;
        }

        let error_ctx = build_error_context(
            &response,
            &snapshot_of(&method, &uri, &headers),
            &tera,
            debug_templates_dirs(&config),
        );

        // --- Render according to debug or production mode ---
        if config.debug {
            return render_debug_error_from_context(&tera, &config, &error_ctx, csrf_token);
        } else {
            return match error_ctx.error_type {
                ErrorType::NotFound => {
                    render_status_page(&tera, &config, csrf_token, StatusCode::NOT_FOUND, None)
                }
                ErrorType::BadRequest => {
                    render_status_page(&tera, &config, csrf_token, StatusCode::BAD_REQUEST, None)
                }
                _ => render_status_page(
                    &tera,
                    &config,
                    csrf_token,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                ),
            };
        }
    }

    // --- No error: return normal response ---
    response
}

/// `application/json`, or a format built on it (`application/problem+json`).
fn is_json(response: &Response) -> bool {
    let Some(content_type) = response.headers().get(CONTENT_TYPE) else {
        return false;
    };
    let content_type = content_type.to_str().unwrap_or_default();
    let format = content_type.split(';').next().unwrap_or_default().trim();
    let format = format.to_ascii_lowercase();
    format == "application/json" || format.ends_with("+json")
}

/// Builds the `ErrorContext` from the response
fn build_error_context(
    response: &Response,
    request_snapshot: &RequestSnapshot,
    tera: &Tera,
    templates_dirs: &[String],
) -> ErrorContext {
    let error_context_from_app = response.extensions().get::<Arc<ErrorContext>>().cloned();
    let error_runique = response
        .extensions()
        .get::<Arc<RuniqueError>>()
        .map(|err| (**err).clone());

    if let Some(ctx) = error_context_from_app {
        if let Some(level) = errors_http_level() {
            crate::runique_log!(
                level,
                method = %request_snapshot.method,
                path = %request_snapshot.path,
                error_type = ?ctx.error_type,
                "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::ERROR_FULL_CONTEXT));
        }

        let mut ctx = (*ctx).clone();
        if ctx.request_info.is_none() {
            ctx = ctx.with_request_snapshot(request_snapshot);
        }
        return ctx;
    }

    if let Some(err) = error_runique {
        log_runique_error(&err, request_snapshot);
        return ErrorContext::from_runique_error(
            &err,
            Some(&request_snapshot.path),
            Some(request_snapshot),
            None,
            Some(tera),
            templates_dirs,
        );
    }

    // No explicit error, create a basic context
    if response.status() == StatusCode::NOT_FOUND {
        ErrorContext::not_found(&request_snapshot.path).with_request_snapshot(request_snapshot)
    } else {
        ErrorContext::generic(
            response.status(),
            &t(runique_i18n::keys::framework::app::error::INTERNAL_OCCURRED),
        )
        .with_request_snapshot(request_snapshot)
    }
}

/// Logs Runique error according to its severity
pub(super) fn log_runique_error(err: &RuniqueError, request_snapshot: &RequestSnapshot) {
    match err {
        RuniqueError::Internal
        | RuniqueError::Database(_)
        | RuniqueError::Io(_)
        | RuniqueError::Template { .. }
        | RuniqueError::Custom { .. }
        | RuniqueError::Build(_) => {
            error!(
                method = %request_snapshot.method,
                path = %request_snapshot.path,
                error = %err,
                "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::CRITICAL_ERROR_OCCURRED));
        }
        RuniqueError::Validation(_) | RuniqueError::Forbidden | RuniqueError::NotFound => {
            if let Some(level) = errors_http_level() {
                crate::runique_log!(
                    level,
                    method = %request_snapshot.method,
                    path = %request_snapshot.path,
                    error = %err,
                    "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::HANDLED_ERROR));
            }
        }
    }
}

pub(super) fn inject_security_headers(headers: &mut HeaderMap, config: &RuniqueConfig) {
    let headers_to_add = [
        (
            "content-security-policy",
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self';",
        ),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
    ];

    for (key, value) in headers_to_add {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(key.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            headers.insert(name, val);
        }
    }

    // HSTS is gated and configurable (same source as the rest of the framework).
    if let Some(hsts) = config.server.tls.hsts_header_value()
        && let Ok(val) = HeaderValue::from_str(&hsts)
    {
        headers.insert(HeaderName::from_static("strict-transport-security"), val);
    }
}

// --- Render Helpers ---

/// Retry delay (seconds) advertised on a 503 so clients back off before retrying.
const SERVICE_UNAVAILABLE_RETRY_AFTER_SECS: u32 = 30;

#[cfg(test)]
#[path = "tests/error_pages.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/snapshot_tests.rs"]
mod snapshot_tests;
