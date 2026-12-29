//! The CORS layer, built from [`CorsConfig`] and the linked hosts.
use axum::http::{HeaderValue, header::HOST, request::Parts};
use tower_http::cors::CorsLayer;

use crate::{
    config::server::{ServerConfig, domains::LinkedHosts, headers::CorsConfig},
    middleware::errors::error_pages::redact_sensitive_path,
    translation::t,
};

impl ServerConfig {
    /// The CORS layer: the origins the headers list, and the linked hosts,
    /// which are the only ones to add credentials nobody asked for. `None`
    /// when no other origin is answered.
    pub(crate) fn cors_layer(&self, dev: bool) -> Option<CorsLayer> {
        let linked = self.domains.linked_hosts(dev);
        if self.headers.cross_origin.is_none() && linked.is_empty() {
            return None;
        }
        let cors = self.headers.cross_origin.clone().unwrap_or_default();
        cors.log_active();
        Some(cors.layer(linked))
    }
}

impl CorsConfig {
    /// The layer: the listed origins, and the `linked` hosts, which share the
    /// session and so may always send their cookies.
    pub(crate) fn layer(&self, linked: LinkedHosts) -> tower_http::cors::CorsLayer {
        use std::time::Duration;

        use tower_http::cors::{
            AllowCredentials, AllowHeaders, AllowMethods, AllowOrigin, Any, CorsLayer,
        };

        let max_age = Duration::from_secs(if self.max_age_secs > 0 {
            self.max_age_secs
        } else {
            3600
        });

        let any_origin = self.is_wildcard();
        if any_origin && linked.is_empty() {
            return CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
                .max_age(max_age);
        }
        let origins: Vec<HeaderValue> = self
            .origins
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect();
        // With credentials, the CORS rules forbid the `*` wildcard (tower-http
        // refuses it at startup): the preflight's own method and headers are
        // echoed back instead, still for the listed origins only.
        let (methods, headers) = if self.allow_credentials || !linked.is_empty() {
            (
                AllowMethods::mirror_request(),
                AllowHeaders::mirror_request(),
            )
        } else {
            (AllowMethods::from(Any), AllowHeaders::from(Any))
        };
        // A listed origin gets what `allow_credentials` says, never more
        // because other hosts are linked.
        let credentials = if linked.is_empty() {
            AllowCredentials::from(self.allow_credentials)
        } else {
            let (linked, listed) = (
                linked.clone(),
                self.allow_credentials.then(|| origins.clone()),
            );
            AllowCredentials::predicate(move |origin, _| {
                is_linked(&linked, origin)
                    || listed
                        .as_ref()
                        .is_some_and(|origins| origins.contains(origin))
            })
        };
        CorsLayer::new()
            .allow_origin(AllowOrigin::predicate(move |origin, request| {
                let allowed = any_origin || origins.contains(origin) || is_linked(&linked, origin);
                if !allowed {
                    log_refused_origin(origin, request);
                }
                allowed
            }))
            .allow_methods(methods)
            .allow_headers(headers)
            .allow_credentials(credentials)
            .max_age(max_age)
    }
}

fn is_linked(linked: &LinkedHosts, origin: &HeaderValue) -> bool {
    origin
        .to_str()
        .is_ok_and(|origin| linked.contains_origin(origin))
}

/// Says which origin was refused (`middleware.cors`). The site's own forms
/// send an `Origin` too: they are no other site's request.
fn log_refused_origin(origin: &HeaderValue, request: &Parts) {
    let Some(level) = crate::log::log_level!(middleware.cors) else {
        return;
    };
    let own_host = request
        .headers
        .get(HOST)
        .and_then(|host| host.to_str().ok())
        .or_else(|| request.uri.authority().map(|authority| authority.as_str()));
    let asking_host = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.split_once("://"))
        .map(|(_, host)| host);
    if own_host.is_some() && own_host == asking_host {
        return;
    }
    crate::runique_log!(
        level,
        origin = ?origin,
        method = %request.method,
        path = %redact_sensitive_path(request.uri.path()),
        "{}", t(runique_i18n::keys::framework::middleware::log::CORS_ORIGIN_REFUSED)
    );
}

#[cfg(test)]
#[path = "tests/cors.rs"]
mod tests;
