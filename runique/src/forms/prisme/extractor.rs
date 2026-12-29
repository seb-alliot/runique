//! Prisme: non-generic CSRF + body extractor integrated into the Request pipeline.
use std::sync::Arc;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};

use crate::{
    aliases::{AEngine, StrMap, StrVecMap},
    forms::prisme::{BodyRefusal, aegis, staging::StagingDir},
    security::csrf::{CSRF_TOKEN_KEY, CsrfToken, csrf_required, is_csrf_exempt, verify_token},
    translation::t,
};

/// Parsed and CSRF-validated form data extracted from the request.
/// On GET: contains query params, csrf_valid = true.
/// On POST: contains body params, csrf_valid = CSRF check result.
#[derive(Clone)]
pub struct Prisme {
    /// Parsed body/query data. **Crate-private**: user code can NOT read the raw
    /// body without going through the CSRF gate (see anomaly C2). External access
    /// only via `checked_data()` (fail-closed) or `req.form()`.
    pub(crate) data: StrMap,
    pub csrf_valid: bool,
    /// `.staging-*` directory this request created. `None` when the body wrote
    /// no file. [`Request`](crate::http::Request) drops it when the request
    /// ends; the last clone removes the directory.
    pub(crate) staging: Option<Arc<StagingDir>>,
}

impl Prisme {
    /// What a request read from its URL holds (GET, HEAD): its parameters,
    /// already parsed. There is no body, and no token to ask for.
    pub(crate) fn from_query(query: StrMap) -> Self {
        Self {
            data: query,
            csrf_valid: true,
            staging: None,
        }
    }

    /// **Fail-closed** accessor: returns the body data only if CSRF is valid.
    /// The only door into the body for a user handler that doesn't go through
    /// `req.form()`. On invalid CSRF → `None` (a forged request sees no data).
    pub fn checked_data(&self) -> Option<&StrMap> {
        if self.csrf_valid {
            Some(&self.data)
        } else {
            None
        }
    }

    /// **Test-only** (`test-utils` feature). Builds a `Prisme` with arbitrary data.
    ///
    /// The real pipeline goes through [`prisme_pipeline`]; this constructor only
    /// exists for integration tests (a separate crate) that build a `Request` by
    /// hand. It bypasses CSRF validation, hence out of normal builds.
    #[cfg(feature = "test-utils")]
    #[doc(hidden)]
    pub fn for_test(data: StrMap, csrf_valid: bool) -> Self {
        Self {
            data,
            csrf_valid,
            staging: None,
        }
    }
}

/// Non-generic pipeline: Aegis → CSRF check.
/// Aegis handles GET (query params) and POST (body). `Request` only comes here
/// for a body: its query is parsed already (`Prisme::from_query`).
pub async fn prisme_pipeline<S>(req: Request<Body>, state: &S) -> Result<Prisme, BodyRefusal>
where
    S: Send + Sync,
{
    // The config comes with the engine: without it, the body can't be read.
    let engine = req.extensions().get::<AEngine>().cloned().ok_or_else(|| {
        BodyRefusal::Status(
            StatusCode::INTERNAL_SERVER_ERROR,
            t(runique_i18n::keys::framework::forms::error::CONFIG_NOT_FOUND).to_string(),
        )
    })?;
    let config = engine.config.clone();

    let csrf_session = req
        .extensions()
        .get::<CsrfToken>()
        .cloned()
        .ok_or_else(|| {
            BodyRefusal::Status(
                StatusCode::INTERNAL_SERVER_ERROR,
                t(runique_i18n::keys::framework::csrf::error::MISSING).to_string(),
            )
        })?;

    let method = req.method().clone();

    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    // Read before `aegis` consumes the request body. Header names are
    // case-insensitive lookups on `HeaderMap`, so this matches `X-CSRF-Token`
    // regardless of the casing a client sends.
    let header_token = req
        .headers()
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    // A multipart body writes its files to disk while it's read: without a
    // valid header token, the `csrf_token` field must come before the first
    // file, or nothing is written (an exempt path keeps its own check).
    let exempt = is_csrf_exempt(req.uri().path(), &engine.config.server.csrf.exempt_paths);
    let header_valid = header_token
        .as_deref()
        .is_some_and(|token| verify_token(token, csrf_session.as_str()));
    let upload_gate =
        (csrf_required(&method) && !exempt && !header_valid).then(|| csrf_session.as_str());

    let (parsed, staging) =
        aegis::aegis_guarded(req, state, config, &content_type, upload_gate).await?;

    let csrf_valid = check_csrf(
        &parsed,
        csrf_session.as_str(),
        &method,
        header_token.as_deref(),
    );
    let data = convert_for_form(parsed);

    Ok(Prisme {
        data,
        csrf_valid,
        staging: staging.map(|lease| Arc::new(StagingDir::from_lease(lease))),
    })
}

/// Returns true if CSRF is valid or not required (safe method).
///
/// The token is read from the `csrf_token` body/query field first, falling back to the
/// `X-CSRF-Token` header when absent, needed for JSON/fetch clients that can't add a
/// hidden form field. Safe: a plain cross-site `<form>` can't set custom headers at all,
/// and a `fetch`/XHR that does triggers a CORS preflight the browser only lets through
/// for origins the app explicitly allowed (`CorsConfig`, disabled by default, and its
/// `any_origin() + allow_credentials(true)` combination is a build-time error), so this
/// fallback opens no path a body-only check didn't already have to guard against.
fn check_csrf(
    parsed: &StrVecMap,
    csrf_session: &str,
    method: &Method,
    header_token: Option<&str>,
) -> bool {
    if !csrf_required(method) {
        return true;
    }
    let body_token = parsed
        .get(CSRF_TOKEN_KEY)
        .and_then(|v| v.last())
        .map(String::as_str);
    body_token
        .or(header_token)
        .is_some_and(|token| verify_token(token, csrf_session))
}

fn convert_for_form(parsed: StrVecMap) -> StrMap {
    parsed
        .into_iter()
        .map(|(k, mut v)| {
            if k == CSRF_TOKEN_KEY {
                // The last one, the token `check_csrf` judged.
                (k, v.pop().unwrap_or_default())
            } else {
                (k, v.join(","))
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/checked_data_tests.rs"]
mod checked_data_tests;

/// Written from cargo-mutants survivors (2026-10-02): the CSRF check that
/// protects every HTML form going through Prisme had no POST test at all:
/// it could have accepted anything without a test failing.
#[cfg(test)]
#[path = "tests/csrf_tests.rs"]
mod csrf_tests;
