//! Content Security Policy declaration, passed by closure to `.with_csp(|c| ...)`.
//!
//! A single posture is chosen — `strict` (the default), `permissive` or
//! `none` — and declaring two is a compile error: the posture methods exist
//! only before one is set. Inside a posture's closure, thematic items override
//! the preset one at a time:
//!
//! ```rust,ignore
//! m.with_csp(|c| c.strict(|t| t
//!     .styles(|s| s.inline(false))
//!     .images(|i| i.data(true))
//!     .connections(|x| x.from("https://api.example.com"))
//!     .upgrade_insecure(true)
//! ))
//! ```
//!
//! Each item maps to an exact set of directive sources (see the methods of
//! each theme). An item set to opposite values in the same posture (for
//! example `.inline(true).inline(false)`) is refused at startup with a
//! `BuildError`.
use std::marker::PhantomData;

use crate::middleware::SecurityPolicy;

/// Posture not chosen yet.
pub struct Unset;
/// A posture has been chosen.
pub struct Set;

/// The CSP declaration under construction. `State` tracks whether a posture has
/// been set, so a second posture call does not compile:
///
/// ```compile_fail
/// use runique::middleware::CspConfig;
/// let _ = CspConfig::default().strict(|t| t).permissive(|t| t);
/// ```
pub struct CspConfig<State = Unset> {
    pub(crate) policy: SecurityPolicy,
    pub(crate) conflicts: Vec<String>,
    _state: PhantomData<State>,
}

impl Default for CspConfig<Unset> {
    /// No posture yet means the strict preset: a closure that chooses none
    /// still renders `strict`.
    fn default() -> Self {
        Self {
            policy: SecurityPolicy::strict(),
            conflicts: Vec::new(),
            _state: PhantomData,
        }
    }
}

impl CspConfig<Unset> {
    /// The strict preset, tightened item by item in the closure.
    #[must_use]
    pub fn strict(self, f: impl FnOnce(CspThemes) -> CspThemes) -> CspConfig<Set> {
        Self::settle(f(CspThemes::new(SecurityPolicy::strict())))
    }

    /// The permissive preset (local development), adjusted in the closure.
    #[must_use]
    pub fn permissive(self, f: impl FnOnce(CspThemes) -> CspThemes) -> CspConfig<Set> {
        Self::settle(f(CspThemes::new(SecurityPolicy::permissive())))
    }

    /// No policy at all: the `Content-Security-Policy` header is not sent. A
    /// deliberate downgrade, never a default.
    #[must_use]
    pub fn none(self) -> CspConfig<Set> {
        CspConfig {
            policy: SecurityPolicy::disabled(),
            conflicts: Vec::new(),
            _state: PhantomData,
        }
    }

    fn settle(themes: CspThemes) -> CspConfig<Set> {
        CspConfig {
            policy: themes.policy,
            conflicts: themes.conflicts,
            _state: PhantomData,
        }
    }
}

impl<State> CspConfig<State> {
    /// The policy built so far.
    pub fn get_policy(&self) -> &SecurityPolicy {
        &self.policy
    }
}

// ═══════════════════════════════════════════════════════════════
// Themes
// ═══════════════════════════════════════════════════════════════

/// The themes of a posture. Each `with`-style method edits one theme; two
/// transverse toggles sit here directly.
pub struct CspThemes {
    policy: SecurityPolicy,
    conflicts: Vec<String>,
}

impl CspThemes {
    fn new(policy: SecurityPolicy) -> Self {
        Self {
            policy,
            conflicts: Vec::new(),
        }
    }

    /// Edits `script-src`.
    #[must_use]
    pub fn scripts(mut self, f: impl FnOnce(Scripts) -> Scripts) -> Self {
        let edit = Edit::new("scripts", std::mem::take(&mut self.policy.script_src));
        let Scripts(edit) = f(Scripts(edit));
        self.absorb(edit, |p, sources| p.script_src = sources)
    }

    /// Edits `style-src`.
    #[must_use]
    pub fn styles(mut self, f: impl FnOnce(Styles) -> Styles) -> Self {
        let edit = Edit::new("styles", std::mem::take(&mut self.policy.style_src));
        let Styles(edit) = f(Styles(edit));
        self.absorb(edit, |p, sources| p.style_src = sources)
    }

    /// Edits `img-src`.
    #[must_use]
    pub fn images(mut self, f: impl FnOnce(Images) -> Images) -> Self {
        let edit = Edit::new("images", std::mem::take(&mut self.policy.img_src));
        let Images(edit) = f(Images(edit));
        self.absorb(edit, |p, sources| p.img_src = sources)
    }

    /// Edits `font-src`.
    #[must_use]
    pub fn fonts(mut self, f: impl FnOnce(Fonts) -> Fonts) -> Self {
        let edit = Edit::new("fonts", std::mem::take(&mut self.policy.font_src));
        let Fonts(edit) = f(Fonts(edit));
        self.absorb(edit, |p, sources| p.font_src = sources)
    }

    /// Edits `media-src` (audio and video).
    #[must_use]
    pub fn media(mut self, f: impl FnOnce(Media) -> Media) -> Self {
        let edit = Edit::new("media", std::mem::take(&mut self.policy.media_src));
        let Media(edit) = f(Media(edit));
        self.absorb(edit, |p, sources| p.media_src = sources)
    }

    /// Edits `connect-src` (`fetch`, WebSocket, `EventSource`).
    #[must_use]
    pub fn connections(mut self, f: impl FnOnce(Connections) -> Connections) -> Self {
        let edit = Edit::new("connections", std::mem::take(&mut self.policy.connect_src));
        let Connections(edit) = f(Connections(edit));
        self.absorb(edit, |p, sources| p.connect_src = sources)
    }

    /// Edits `form-action` (where this site's forms may be sent).
    #[must_use]
    pub fn forms(mut self, f: impl FnOnce(Forms) -> Forms) -> Self {
        let edit = Edit::new("forms", std::mem::take(&mut self.policy.form_action));
        let Forms(edit) = f(Forms(edit));
        self.absorb(edit, |p, sources| p.form_action = sources)
    }

    /// Edits `object-src` (plugins, applets).
    #[must_use]
    pub fn objects(mut self, f: impl FnOnce(Objects) -> Objects) -> Self {
        let edit = Edit::new("objects", std::mem::take(&mut self.policy.object_src));
        let Objects(edit) = f(Objects(edit));
        self.absorb(edit, |p, sources| p.object_src = sources)
    }

    /// Edits framing: `frame-src` (pages this site embeds) and
    /// `frame-ancestors` (sites that may embed this one).
    #[must_use]
    pub fn framing(mut self, f: impl FnOnce(Framing) -> Framing) -> Self {
        let embed = Edit::new("framing", std::mem::take(&mut self.policy.frame_src));
        let ancestors = Edit::new("framing", std::mem::take(&mut self.policy.frame_ancestors));
        let framing = f(Framing { embed, ancestors });
        self.policy.frame_src = framing.embed.sources;
        self.policy.frame_ancestors = framing.ancestors.sources;
        self.conflicts.extend(framing.embed.conflicts);
        self.conflicts.extend(framing.ancestors.conflicts);
        self
    }

    /// Adds `upgrade-insecure-requests`. Forced off with `RUNIQUE_ENV=dev`.
    #[must_use]
    pub fn upgrade_insecure(mut self, on: bool) -> Self {
        self.policy.upgrade_insecure_requests = on;
        self
    }

    /// Sends `Content-Security-Policy-Report-Only`: the browser reports what
    /// the policy would block, without blocking it.
    #[must_use]
    pub fn report_only(mut self, on: bool) -> Self {
        self.policy.report_only = on;
        self
    }

    fn absorb(mut self, edit: Edit, write: impl FnOnce(&mut SecurityPolicy, Vec<String>)) -> Self {
        write(&mut self.policy, edit.sources);
        self.conflicts.extend(edit.conflicts);
        self
    }
}

// ═══════════════════════════════════════════════════════════════
// One directive's edit
// ═══════════════════════════════════════════════════════════════

/// Edits one directive's sources: toggles a known token on or off and records a
/// contradiction (the same item set both ways), or adds a named host.
struct Edit {
    theme: &'static str,
    sources: Vec<String>,
    set: Vec<(&'static str, bool)>,
    conflicts: Vec<String>,
}

impl Edit {
    fn new(theme: &'static str, sources: Vec<String>) -> Self {
        Self {
            theme,
            sources,
            set: Vec::new(),
            conflicts: Vec::new(),
        }
    }

    /// Turns `token` on or off for item `item`. A second call with the opposite
    /// value is a contradiction, recorded for the startup check.
    fn toggle(&mut self, item: &'static str, token: &str, on: bool) {
        match self.set.iter().find(|(name, _)| *name == item) {
            Some((_, previous)) if *previous != on => {
                self.conflicts.push(format!("{}.{}", self.theme, item));
            }
            Some(_) => {}
            None => self.set.push((item, on)),
        }
        if on {
            self.add(token);
        } else {
            self.sources.retain(|s| s != token);
        }
    }

    /// Adds a named host (the escape hatch for what no item names).
    fn host(&mut self, host: String) {
        self.add(&host);
    }

    /// Adds a source, keeping it unique. A real source and `'none'` cannot sit
    /// together, so adding anything else drops `'none'`; an emptied directive
    /// is simply left out of the header and falls back to `default-src`.
    fn add(&mut self, source: &str) {
        if source != "'none'" {
            self.sources.retain(|s| s != "'none'");
        }
        if !self.sources.iter().any(|s| s == source) {
            self.sources.push(source.to_string());
        }
    }
}

// ═══════════════════════════════════════════════════════════════
// Theme builders
// ═══════════════════════════════════════════════════════════════

/// `script-src`.
pub struct Scripts(Edit);
impl Scripts {
    /// `'unsafe-inline'`: inline `<script>` and `on*=` handlers.
    #[must_use]
    pub fn inline(mut self, on: bool) -> Self {
        self.0.toggle("inline", "'unsafe-inline'", on);
        self
    }
    /// `'unsafe-eval'`: `eval`, `new Function`, `setTimeout("…")`.
    #[must_use]
    pub fn eval(mut self, on: bool) -> Self {
        self.0.toggle("eval", "'unsafe-eval'", on);
        self
    }
    /// `https:`: scripts from any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host, e.g. `https://cdn.example.com`.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `style-src`.
pub struct Styles(Edit);
impl Styles {
    /// `'unsafe-inline'`: inline `<style>` and `style=` attributes.
    #[must_use]
    pub fn inline(mut self, on: bool) -> Self {
        self.0.toggle("inline", "'unsafe-inline'", on);
        self
    }
    /// `https:`: styles from any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host, e.g. `https://fonts.googleapis.com`.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `img-src`.
pub struct Images(Edit);
impl Images {
    /// `data:`: inline base64 images (avatars, rich-text editors).
    #[must_use]
    pub fn data(mut self, on: bool) -> Self {
        self.0.toggle("data", "data:", on);
        self
    }
    /// `https:`: images from any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `font-src`.
pub struct Fonts(Edit);
impl Fonts {
    /// `data:`: inline base64 fonts.
    #[must_use]
    pub fn data(mut self, on: bool) -> Self {
        self.0.toggle("data", "data:", on);
        self
    }
    /// `https:`: fonts from any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host, e.g. `https://fonts.gstatic.com`.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `media-src`.
pub struct Media(Edit);
impl Media {
    /// `data:`: inline base64 audio/video.
    #[must_use]
    pub fn data(mut self, on: bool) -> Self {
        self.0.toggle("data", "data:", on);
        self
    }
    /// `https:`: media from any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `connect-src`.
pub struct Connections(Edit);
impl Connections {
    /// `https:`: connections to any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host, e.g. `https://api.example.com`.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `form-action`.
pub struct Forms(Edit);
impl Forms {
    /// `https:`: forms may post to any HTTPS origin.
    #[must_use]
    pub fn external(mut self, on: bool) -> Self {
        self.0.toggle("external", "https:", on);
        self
    }
    /// A named host a form may post to.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `object-src`.
pub struct Objects(Edit);
impl Objects {
    /// `'self'`: embedded objects from the site itself.
    #[must_use]
    pub fn allow(mut self, on: bool) -> Self {
        self.0.toggle("allow", "'self'", on);
        self
    }
    /// A named host for an embedded object.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `frame-src` (what this site embeds) and `frame-ancestors` (who may embed
/// this site).
pub struct Framing {
    embed: Edit,
    ancestors: Edit,
}
impl Framing {
    /// `frame-src 'self'`: this site may embed its own pages in a frame.
    #[must_use]
    pub fn embed(mut self, on: bool) -> Self {
        self.embed.toggle("embed", "'self'", on);
        self
    }
    /// A named host this site may embed.
    #[must_use]
    pub fn embed_from(mut self, host: impl Into<String>) -> Self {
        self.embed.host(host.into());
        self
    }
    /// `frame-ancestors 'self'`: this site's own pages may embed it.
    #[must_use]
    pub fn embedded_by(mut self, on: bool) -> Self {
        self.ancestors.toggle("embedded_by", "'self'", on);
        self
    }
    /// A named host allowed to embed this site.
    #[must_use]
    pub fn embedded_by_from(mut self, host: impl Into<String>) -> Self {
        self.ancestors.host(host.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_item_opposite_values_is_a_conflict() {
        let csp = CspConfig::default().strict(|t| t.styles(|s| s.inline(true).inline(false)));
        assert_eq!(csp.conflicts, vec!["styles.inline".to_string()]);
    }

    #[test]
    fn same_item_same_value_twice_is_no_conflict() {
        let csp = CspConfig::default().strict(|t| t.styles(|s| s.inline(true).inline(true)));
        assert!(csp.conflicts.is_empty());
    }

    #[test]
    fn an_item_overrides_the_preset_and_keeps_the_rest() {
        // Permissive style-src is ['self', 'unsafe-inline']; inline(false) drops
        // the override, 'self' stays.
        let csp = CspConfig::default().permissive(|t| t.styles(|s| s.inline(false)));
        assert_eq!(csp.get_policy().style_src, vec!["'self'".to_string()]);
    }

    #[test]
    fn none_posture_is_disabled() {
        assert!(!CspConfig::default().none().get_policy().enabled);
    }

    #[test]
    fn framing_tracks_its_two_items_apart() {
        let csp = CspConfig::default().strict(|t| t.framing(|f| f.embed(true).embedded_by(true)));
        assert_eq!(csp.conflicts, Vec::<String>::new());
        assert_eq!(csp.get_policy().frame_src, vec!["'self'".to_string()]);
        assert_eq!(csp.get_policy().frame_ancestors, vec!["'self'".to_string()]);
    }
}
