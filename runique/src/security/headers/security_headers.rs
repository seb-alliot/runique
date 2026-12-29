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
    // The `none` posture emits no policy of its own; a response that brought
    // its own one still keeps it.
    let policy = &engine.config.server.headers.content_security_policy;
    if policy.enabled && !has_own_policy {
        let csp_value = engine
            .security
            .csp_header
            .with_nonce(policy, nonce.as_str());
        if let Ok(header) = HeaderValue::from_str(&csp_value) {
            let name = if policy.report_only {
                CONTENT_SECURITY_POLICY_REPORT_ONLY
            } else {
                CONTENT_SECURITY_POLICY
            };
            headers.insert(name, header);
        }
    }

    // Other security headers
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));

    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));

    headers.insert(
        REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );

    let server = &engine.config.server;
    let fixed = &engine.security.fixed_headers;
    if let Some(value) = fixed.permissions(&server.headers.permissions_policy) {
        headers.insert("permissions-policy", value);
    }

    // Cross-Origin-* headers, each configurable; a policy left Off is not sent.
    if let Some(value) = server.headers.embedder_policy.header_value() {
        headers.insert(
            "cross-origin-embedder-policy",
            HeaderValue::from_static(value),
        );
    }
    if let Some(value) = server.headers.opener_policy.header_value() {
        headers.insert(
            "cross-origin-opener-policy",
            HeaderValue::from_static(value),
        );
    }
    if let Some(value) = server.headers.resource_policy.header_value() {
        headers.insert(
            "cross-origin-resource-policy",
            HeaderValue::from_static(value),
        );
    }

    // HSTS only when Runique actually serves HTTPS (ACME / enforce_https):
    // sending it over plain HTTP is useless (ignored) and risky (one-year HTTPS lock-in).
    // Configurable value (max-age/includeSubDomains/preload) through `hsts_header_value`.
    if let Some(value) = fixed.strict_transport(&server.tls) {
        headers.insert("strict-transport-security", value);
    }

    response
}
