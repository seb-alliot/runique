//! Content Security Policy Middleware: generates CSP headers with nonce per request.
use axum::http::header::{
    CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY_REPORT_ONLY, HOST, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};

use crate::{
    http::RequestExtensions, security::csp_nonce::CspNonce, translation::t, utils::aliases::AEngine,
};

/// Hashes of inline styles injected by htmx (embedded version: 2.0.11).
///
/// These hashes are deterministic: SHA-256 of the exact injected style value
/// (e.g., `display:none`). They do not change for a given value, but must
/// be updated if the htmx version changes and injects different values.
///
/// Reference: `runique/templates/admin/pages/list.html`
/// → `runique/static/js/htmx.min.js`
///
/// To add a missing hash: the browser indicates it in the CSP console.
pub const HTMX_STYLE_HASHES: &[&str] = &["'sha256-faU7yAF8NxuMTNEwVmBz+VcYeIoBQ2EMHW3WaVxCvnk='"];
use axum::{
    body::Body,
    extract::State,
    http::{HeaderValue, Request},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use serde::{Deserialize, Serialize};

/// Content-Security-Policy directive set rendered into the
/// `Content-Security-Policy` header. Use `SecurityPolicy::default()` for the
/// framework's baseline policy, `strict()` for a tighter preset, or
/// `permissive()` for local development.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SecurityPolicy {
    pub default_src: Vec<String>,
    pub script_src: Vec<String>,
    pub style_src: Vec<String>,
    pub img_src: Vec<String>,
    pub font_src: Vec<String>,
    pub connect_src: Vec<String>,
    /// Authorized sources for embedded objects (plugins, applets)
    pub object_src: Vec<String>,
    /// Authorized sources for audio/video media
    pub media_src: Vec<String>,
    /// Authorized sources for iframes
    pub frame_src: Vec<String>,
    pub frame_ancestors: Vec<String>,
    pub base_uri: Vec<String>,
    pub form_action: Vec<String>,
    /// Workers and service workers. Empty: they follow `script-src`.
    #[serde(default)]
    pub worker_src: Vec<String>,
    /// The web app manifest. Empty: it follows `default-src`.
    #[serde(default)]
    pub manifest_src: Vec<String>,
    /// Adds the `upgrade-insecure-requests` directive when `true`.
    pub upgrade_insecure_requests: bool,
    /// Sends `Content-Security-Policy-Report-Only`: the browser reports what
    /// the policy would block, without blocking it.
    #[serde(default)]
    pub report_only: bool,
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            default_src: vec!["'none'".into()],
            script_src: vec!["'self'".into()],
            // 'unsafe-inline' required for libraries like htmx that inject
            // inline styles (e.g., style="display:none") without nonce.
            style_src: vec!["'self'".into(), "'unsafe-inline'".into()],
            // Only `'self'` by default.
            // To allow inline base64 images (avatars, rich-text editors),
            // add `data:` in the builder:
            //   .with_csp(|c| c.images(vec!["'self'", "data:"]))
            img_src: vec!["'self'".into()],
            font_src: vec!["'self'".into()],
            connect_src: vec!["'self'".into()],
            // Block all embedded objects by default
            object_src: vec!["'none'".into()],
            // Allow media from the same domain
            media_src: vec!["'self'".into()],
            // Block iframes by default
            frame_src: vec!["'none'".into()],
            frame_ancestors: vec!["'none'".into()],
            base_uri: vec!["'self'".into()],
            form_action: vec!["'self'".into()],
            worker_src: Vec::new(),
            manifest_src: Vec::new(),
            upgrade_insecure_requests: false,
            report_only: false,
        }
    }
}

impl SecurityPolicy {
    /// A tighter preset: no `'unsafe-inline'` anywhere and
    /// `upgrade-insecure-requests` enabled. Note this drops the
    /// `'unsafe-inline'` style-src fallback htmx relies on for its injected
    /// inline styles; pair with `merge_htmx_hashes()` if htmx is in use.
    pub fn strict() -> Self {
        Self {
            default_src: vec!["'none'".into()],
            script_src: vec!["'self'".into()],
            style_src: vec!["'self'".into()],
            img_src: vec!["'self'".into()],
            font_src: vec!["'self'".into()],
            connect_src: vec!["'self'".into()],
            object_src: vec!["'none'".into()],
            media_src: vec!["'self'".into()],
            frame_src: vec!["'none'".into()],
            frame_ancestors: vec!["'none'".into()],
            base_uri: vec!["'self'".into()],
            form_action: vec!["'self'".into()],
            worker_src: Vec::new(),
            manifest_src: Vec::new(),
            upgrade_insecure_requests: true,
            report_only: false,
        }
    }
    /// A looser preset for local development: allows `'unsafe-inline'` and
    /// `'unsafe-eval'` in `script-src` and `https:`/`data:` in a few source
    /// lists. Not intended for production.
    pub fn permissive() -> Self {
        Self {
            default_src: vec!["'none'".into()],
            script_src: vec![
                "'self'".into(),
                "'unsafe-inline'".into(),
                "'unsafe-eval'".into(),
            ],
            style_src: vec!["'self'".into(), "'unsafe-inline'".into()],
            img_src: vec!["'self'".into(), "data:".into(), "https:".into()],
            font_src: vec!["'self'".into(), "data:".into()],
            connect_src: vec!["'self'".into()],
            object_src: vec!["'self'".into()],
            media_src: vec!["'self'".into(), "https:".into()],
            frame_src: vec!["'self'".into()],
            frame_ancestors: vec!["'self'".into()],
            base_uri: vec!["'self'".into()],
            form_action: vec!["'self'".into()],
            worker_src: Vec::new(),
            manifest_src: Vec::new(),
            upgrade_insecure_requests: false,
            report_only: false,
        }
    }

    /// Adds known htmx inline style hashes to `style_src`.
    ///
    /// Called automatically by the builder when `.with_admin()` is activated.
    /// Avoids opening `'unsafe-inline'` on `style-src` while allowing
    /// dynamically injected styles by htmx.
    pub fn merge_htmx_hashes(&mut self) {
        for hash in HTMX_STYLE_HASHES {
            let s = hash.to_string();
            if !self.style_src.contains(&s) {
                self.style_src.push(s);
            }
        }
    }
    /// Renders this policy into a `Content-Security-Policy` header value,
    /// joining non-empty directives with `; `. Whenever a non-empty `nonce`
    /// is given, it is appended to `script-src`/`style-src` and
    /// `'unsafe-inline'` (and, for styles, `'unsafe-hashes'`) is stripped
    /// from those directives.
    #[must_use]
    pub fn to_header_value(&self, nonce: Option<&str>) -> String {
        let nonce = nonce.filter(|n| !n.is_empty());
        let mut header: Vec<String> = Vec::new();
        for (name, sources) in self.directives() {
            if sources.is_empty() {
                continue;
            }
            // What the nonce replaces, in the two directives it is given to.
            let replaced: &[&str] = match name {
                "script-src" => &["'unsafe-inline'"],
                "style-src" => &["'unsafe-inline'", "'unsafe-hashes'"],
                _ => &[],
            };
            let mut directive = name.to_string();
            for source in sources {
                if nonce.is_none() || !replaced.contains(&source.as_str()) {
                    directive.push(' ');
                    directive.push_str(source);
                }
            }
            if let (Some(nonce), false) = (nonce, replaced.is_empty()) {
                directive.push_str(&format!(" 'nonce-{nonce}'"));
            }
            header.push(directive);
        }
        if self.upgrade_insecure_requests {
            header.push("upgrade-insecure-requests".to_string());
        }
        header.join("; ")
    }

    /// Every directive with its sources, in the order of the header.
    fn directives(&self) -> [(&'static str, &[String]); 14] {
        [
            ("default-src", &self.default_src),
            ("script-src", &self.script_src),
            ("style-src", &self.style_src),
            ("img-src", &self.img_src),
            ("font-src", &self.font_src),
            ("connect-src", &self.connect_src),
            ("object-src", &self.object_src),
            ("media-src", &self.media_src),
            ("frame-src", &self.frame_src),
            ("frame-ancestors", &self.frame_ancestors),
            ("base-uri", &self.base_uri),
            ("form-action", &self.form_action),
            ("worker-src", &self.worker_src),
            ("manifest-src", &self.manifest_src),
        ]
    }

    /// The sources a browser would not read as they were meant, with their
    /// directive: a keyword without its quotes is taken for a site's name, and
    /// a separator cuts the policy in two.
    pub(crate) fn unusable_sources(&self) -> Vec<(&'static str, &str)> {
        self.directives()
            .into_iter()
            .flat_map(|(name, sources)| sources.iter().map(move |s| (name, s.as_str())))
            .filter(|(_, source)| is_unusable(source))
            .collect()
    }
}

const KEYWORDS: &[&str] = &[
    "self",
    "none",
    "unsafe-inline",
    "unsafe-eval",
    "unsafe-hashes",
    "wasm-unsafe-eval",
    "strict-dynamic",
    "report-sample",
];

fn is_unusable(source: &str) -> bool {
    KEYWORDS.contains(&source)
        || ["nonce-", "sha256-", "sha384-", "sha512-"]
            .iter()
            .any(|start| source.starts_with(start))
        || source.contains([';', ','])
        // Refused in a header: the whole policy would be left out.
        || !source.chars().all(|c| matches!(c, ' '..='~'))
}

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
    if let (false, Ok(header)) = (has_own_policy, HeaderValue::from_str(&csp_value)) {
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

#[cfg(test)]
mod tests {
    use super::SecurityPolicy;

    #[test]
    fn a_source_browsers_misread_is_named_with_its_directive() {
        let policy = SecurityPolicy {
            script_src: vec!["self".into(), "nonce-abc".into(), "'self'".into()],
            img_src: vec!["https://a.example; script-src *".into(), "data:".into()],
            font_src: vec!["https://é.example".into()],
            ..SecurityPolicy::default()
        };
        assert_eq!(
            policy.unusable_sources(),
            [
                ("script-src", "self"),
                ("script-src", "nonce-abc"),
                ("img-src", "https://a.example; script-src *"),
                ("font-src", "https://é.example"),
            ]
        );
    }

    #[test]
    fn the_presets_and_usual_sources_are_all_readable() {
        let mut usual = SecurityPolicy::default();
        usual.merge_htmx_hashes();
        usual.connect_src = [
            "'self'",
            "wss://live.example.com",
            "*.example.com",
            "http://localhost:3000",
        ]
        .map(String::from)
        .to_vec();
        for policy in [
            usual,
            SecurityPolicy::strict(),
            SecurityPolicy::permissive(),
        ] {
            assert!(policy.unusable_sources().is_empty(), "{policy:?}");
        }
    }
}
