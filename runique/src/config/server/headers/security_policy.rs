//! The `Content-Security-Policy` sent with every page: its presets and its header.
use serde::{Deserialize, Serialize};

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

/// Content-Security-Policy directive set rendered into the
/// `Content-Security-Policy` header. The postures build on three presets:
/// `strict()` (also the framework default), `permissive()` for local
/// development, and `disabled()` for the `none` posture, which sends no header.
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
    /// Whether the `Content-Security-Policy` header is sent at all. `false` for
    /// the `none` posture, which emits no policy. Defaults to `true`, including
    /// for a config deserialized before this field existed.
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

/// `enabled` is on unless a `none` posture turns it off.
fn enabled_by_default() -> bool {
    true
}

/// The framework default is the strict preset: a project that never calls
/// `.with_csp()` is served `strict`, like one that enters the closure without
/// choosing a posture.
impl Default for SecurityPolicy {
    fn default() -> Self {
        Self::strict()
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
            enabled: true,
        }
    }

    /// The `none` posture: a policy that emits no `Content-Security-Policy`
    /// header at all. A deliberate, explicit downgrade (debugging, embedding),
    /// never a default.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::strict()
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
            enabled: true,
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

#[cfg(test)]
#[path = "tests/security_policy.rs"]
mod tests;
