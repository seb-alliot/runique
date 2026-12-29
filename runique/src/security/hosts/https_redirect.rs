//! Sends an `http://` request to its `https://` address.
use axum::{
    body::Body,
    extract::State,
    http::{Request, header::HOST},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use crate::{aliases::AEngine, translation::t};

/// HTTPS redirection behind a TLS-terminating proxy (`ENFORCE_HTTPS`): a
/// request the proxy received over HTTP gets a 308 to the same URL in HTTPS.
/// Not mounted when ACME is active: Runique then serves TLS itself and its
/// port-80 listener already redirects.
pub async fn https_redirect_middleware(
    State(engine): State<AEngine>,
    req: Request<Body>,
    next: Next,
) -> Response {
    // Check if enforce_https is enabled
    if !engine.config.server.tls.redirect_to_https {
        return next.run(req).await;
    }

    // Only a proxy saying `X-Forwarded-Proto: http` triggers the redirect. A
    // request without the header can't be told apart from one a proxy forwarded
    // over HTTPS without saying so: redirecting it would loop forever.
    // The header is trusted unconditionally on purpose — gating it on a trusted
    // peer would break public-IP proxies (e.g. Cloudflare) into a redirect loop,
    // and forging it over plain HTTP only affects the attacker's own connection.
    // With several proxies the first value is the client-facing one.
    let forwarded_over_http = req
        .headers()
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .is_some_and(|proto| proto.trim().eq_ignore_ascii_case("http"));

    if !forwarded_over_http {
        return next.run(req).await;
    }

    // Build the HTTPS URL
    let host = req
        .headers()
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .or_else(|| req.uri().authority().map(|a| a.as_str()))
        .unwrap_or("localhost");

    let uri = req.uri();
    let https_url = format!(
        "https://{}{}",
        host,
        uri.path_and_query().map_or("", |pq| pq.as_str())
    );

    if let Some(level) = crate::log::log_level!(middleware.https) {
        crate::runique_log!(level, host = %host, "{}", t(runique_i18n::keys::framework::server::log::HTTPS_REDIRECTED));
    }
    Redirect::permanent(&https_url).into_response()
}
