//! Content Security Policy Middleware: generates CSP headers with nonce per request.
use axum::{
    body::Body,
    extract::State,
    http::{
        HeaderValue, Request,
        header::{
            CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY_REPORT_ONLY, REFERRER_POLICY,
            X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
        },
    },
    middleware::Next,
    response::Response,
};

use crate::{aliases::AEngine, http::RequestExtensions, security::headers::csp_nonce::CspNonce};

/// Global security middleware (CSP + miscellaneous headers)
pub async fn security_headers_middleware(
    State(engine): State<AEngine>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    // Generate a unique nonce for this request
    let nonce = CspNonce::generate();

    // Injection via centralized structure
    let extensions = RequestExtensions::new().with_csp_nonce(nonce.clone());

    extensions.inject_request(&mut req);

    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    // A response that brings its own policy keeps it: a proxied page or a
    // handler that knows what its page loads.
    let has_own_policy = headers.contains_key(CONTENT_SECURITY_POLICY)
        || headers.contains_key(CONTENT_SECURITY_POLICY_REPORT_ONLY);
    // Use the nonce to build the CSP
    let policy = &engine.config.server.headers.content_security_policy;
    let csp_value = engine
        .security
        .csp_header
        .with_nonce(policy, nonce.as_str());
    // The `none` posture emits no policy of its own; a response that brought
    // its own one still keeps it.
    if let (true, false, Ok(header)) = (
        policy.enabled,
        has_own_policy,
        HeaderValue::from_str(&csp_value),
    ) {
        let name = if policy.report_only {
            CONTENT_SECURITY_POLICY_REPORT_ONLY
        } else {
            CONTENT_SECURITY_POLICY
        };
        headers.insert(name, header);
    }

    // Other security headers
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));

    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));

    headers.insert(
        "x-xss-protection",
        HeaderValue::from_static("1; mode=block"),
    );

    headers.insert(
        REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );

    let pp = engine
        .config
        .server
        .headers
        .permissions_policy
        .to_header_value();
    if let Ok(v) = HeaderValue::from_str(&pp) {
        headers.insert("permissions-policy", v);
    }

    headers.insert(
        "cross-origin-embedder-policy",
        HeaderValue::from_static("require-corp"),
    );

    headers.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );

    headers.insert(
        "cross-origin-resource-policy",
        HeaderValue::from_static("same-origin"),
    );

    // HSTS only when Runique actually serves HTTPS (ACME / enforce_https):
    // sending it over plain HTTP is useless (ignored) and risky (one-year HTTPS lock-in).
    // Configurable value (max-age/includeSubDomains/preload) through `hsts_header_value`.
    if let Some(hsts) = engine.config.server.tls.hsts_header_value()
        && let Ok(val) = HeaderValue::from_str(&hsts)
    {
        headers.insert("strict-transport-security", val);
    }

    response
}
