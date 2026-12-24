//! Content Security Policy configuration passed via closure to the builder.
use super::csp_sources::CspSources;
use crate::middleware::SecurityPolicy;

// ═══════════════════════════════════════════════════════════════
// CspConfig — CSP configuration passed via closure to the builder
// ═══════════════════════════════════════════════════════════════
//
// Used exclusively in the `with_csp` closure:
//
//   .middleware(|m| {
//       m.with_csp(|c| {
//           c.scripts(vec!["'self'", "https://cdn.jsdelivr.net"])
//            .images(vec!["'self'", "data:"])
//       })
//   })
//
// CSP (and HSTS, X-Frame-Options, COEP, COOP, CORP, ...) is always active,
// regardless of whether `.with_csp` is called — this closure only lets you
// customize the policy's directives.
//
// TOGGLES:
//   .with_upgrade_insecure(bool) → upgrade-insecure-requests
//
// PRESET:
//   .policy(SecurityPolicy::strict())
//
// DIRECTIVES:
//   .scripts(vec!["'self'"])
//   .styles(vec!["'self'"])
//   .images(vec!["'self'", "data:"])
//   .fonts / .connect / .objects / .media / .frames / .frame_ancestors
//   .base_uri / .form_action / .default_src
//
// ITEM BY ITEM (keeps what the directive already allows):
//   .with_images(|i| i.data(true).https(true))
//   .with_fonts(|f| f.from("https://fonts.gstatic.com"))
//
// ═══════════════════════════════════════════════════════════════

/// Content Security Policy configuration, passed via closure to `.with_csp(|c| { ... })`.
///
/// CSP is always active: this closure only lets you customize the policy's
/// directives; there is currently no way to disable CSP entirely.
///
/// # Full Example
/// ```rust,ignore
/// .middleware(|m| {
///     m.with_csp(|c| {
///         c.with_upgrade_insecure(true)
///          .scripts(vec!["'self'", "https://cdn.jsdelivr.net"])
///          .styles(vec!["'self'", "https://cdn.jsdelivr.net"])
///          .images(vec!["'self'", "data:"])
///     })
/// })
/// ```
///
/// # Example: strict preset
/// ```rust,ignore
/// .middleware(|m| {
///     m.with_csp(|c| {
///         c.policy(SecurityPolicy::strict())
///     })
/// })
/// ```
///
/// # Example: a policy of its own file, turned on item by item
///
/// Each `with_*` method starts from what the directive already allows, with
/// the default policy as with a preset, and only changes what is asked.
/// ```rust,ignore
/// // src/csp.rs
/// pub fn config(csp: CspConfig) -> CspConfig {
///     csp.report_only(true)
///         .with_images(|i| i.data(true).https(true))
///         .with_fonts(|f| f.data(true).from("https://fonts.gstatic.com"))
///         .with_styles(|s| s.from("https://fonts.googleapis.com"))
///         .with_frames(|f| f.same_site(true))
/// }
///
/// // src/main.rs
/// .middleware(|m| m.with_csp(csp::config))
/// ```
#[derive(Default)]
pub struct CspConfig {
    pub(crate) policy: SecurityPolicy,
}

impl CspConfig {
    // ═══════════════════════════════════════════════════
    // TOGGLES — true/false
    // ═══════════════════════════════════════════════════

    /// Enables or disables `upgrade-insecure-requests`. Always off with
    /// `RUNIQUE_ENV=dev`: a local server only speaks HTTP.
    pub fn with_upgrade_insecure(mut self, enable: bool) -> Self {
        self.policy.upgrade_insecure_requests = enable;
        self
    }

    // ═══════════════════════════════════════════════════
    // PRESET
    // ═══════════════════════════════════════════════════

    /// Replaces the entire policy with a preset or a custom policy.
    ///
    /// ```rust,ignore
    /// c.policy(SecurityPolicy::strict())
    /// c.policy(SecurityPolicy::permissive())
    /// ```
    pub fn policy(mut self, policy: SecurityPolicy) -> Self {
        self.policy = policy;
        self
    }

    // ═══════════════════════════════════════════════════
    // CSP DIRECTIVES
    // ═══════════════════════════════════════════════════

    /// Configures `default-src`.
    pub fn default_src(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.default_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `script-src`.
    pub fn scripts(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.script_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `style-src`.
    pub fn styles(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.style_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Reports what the policy would block without blocking it
    /// (`Content-Security-Policy-Report-Only`), to try a policy first.
    pub fn report_only(mut self, enable: bool) -> Self {
        self.policy.report_only = enable;
        self
    }

    /// Configures `img-src`.
    pub fn images(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.img_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `font-src`.
    pub fn fonts(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.font_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `connect-src`.
    pub fn connect(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.connect_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `object-src`.
    pub fn objects(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.object_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `media-src`.
    pub fn media(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.media_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `frame-src`.
    pub fn frames(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.frame_src = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `frame-ancestors`.
    pub fn frame_ancestors(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.frame_ancestors = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `base-uri`.
    pub fn base_uri(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.base_uri = src.into_iter().map(Into::into).collect();
        self
    }

    /// Configures `form-action`.
    pub fn form_action(mut self, src: Vec<impl Into<String>>) -> Self {
        self.policy.form_action = src.into_iter().map(Into::into).collect();
        self
    }

    // ═══════════════════════════════════════════════════
    // ITEM BY ITEM
    // ═══════════════════════════════════════════════════

    /// Turns items of `default-src`: what the directives left out fall back on.
    #[must_use]
    pub fn with_default_src(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.default_src, f);
        self
    }

    /// Turns items of `script-src`.
    #[must_use]
    pub fn with_scripts(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.script_src, f);
        self
    }

    /// Turns items of `style-src`.
    #[must_use]
    pub fn with_styles(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.style_src, f);
        self
    }

    /// Turns items of `img-src`.
    #[must_use]
    pub fn with_images(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.img_src, f);
        self
    }

    /// Turns items of `font-src`.
    #[must_use]
    pub fn with_fonts(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.font_src, f);
        self
    }

    /// Turns items of `connect-src`: `fetch`, WebSocket, `EventSource`.
    #[must_use]
    pub fn with_connect(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.connect_src, f);
        self
    }

    /// Turns items of `media-src`: audio and video.
    #[must_use]
    pub fn with_media(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.media_src, f);
        self
    }

    /// Turns items of `frame-src`: the pages this site embeds.
    #[must_use]
    pub fn with_frames(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.frame_src, f);
        self
    }

    /// Turns items of `frame-ancestors`: the sites that may embed this one.
    #[must_use]
    pub fn with_frame_ancestors(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.frame_ancestors, f);
        self
    }

    /// Turns items of `object-src`.
    #[must_use]
    pub fn with_objects(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.object_src, f);
        self
    }

    /// Turns items of `worker-src`: workers and service workers. Left out, they
    /// follow `script-src`.
    #[must_use]
    pub fn with_workers(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.worker_src, f);
        self
    }

    /// Turns items of `manifest-src`: the web app manifest. Left out, it
    /// follows `default-src`, which blocks it by default.
    #[must_use]
    pub fn with_manifest(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.manifest_src, f);
        self
    }

    /// Turns items of `base-uri`.
    #[must_use]
    pub fn with_base_uri(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.base_uri, f);
        self
    }

    /// Turns items of `form-action`: where forms may be sent.
    #[must_use]
    pub fn with_form_action(mut self, f: impl FnOnce(CspSources) -> CspSources) -> Self {
        adjust(&mut self.policy.form_action, f);
        self
    }

    // ═══════════════════════════════════════════════════
    // ACCESSORS (used in tests)
    // ═══════════════════════════════════════════════════

    /// Returns the current CSP policy.
    pub fn get_policy(&self) -> &SecurityPolicy {
        &self.policy
    }
}

fn adjust(directive: &mut Vec<String>, f: impl FnOnce(CspSources) -> CspSources) {
    *directive = f(CspSources::starting_from(std::mem::take(directive))).into_list();
}
