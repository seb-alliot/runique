//! Content Security Policy declaration, passed by closure to `.with_csp(|c| ...)`.
//!
//! A single posture is chosen — `strict` (the default), `permissive` or
//! `none` — and declaring two is a compile error: the posture methods exist
//! only before one is set. Inside a posture's closure, thematic items override
//! the preset one at a time:
//!
//! ```rust,ignore
//! m.with_csp(|c| c.strict(|t| t
//!     .images(|i| i.data(true))
//!     .connections(|x| x.from("https://api.example.com"))
//!     .upgrade_insecure(true)
//! ))
//! ```
//!
//! Each item maps to an exact set of directive sources (see the methods of
//! each theme). An item set to opposite values in the same posture (for
//! example `.data(true).data(false)`, even across two calls to the same theme)
//! is refused at startup with a `BuildError`.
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
        let mut policy = themes.policy;
        // `base-uri`, `form-action` and `frame-ancestors` do not fall back to
        // `default-src`: left empty, a browser reads them as "no restriction"
        // (for `frame-ancestors`, that is open clickjacking). So an item that
        // empties one floors it to `'none'` rather than dropping the directive.
        for directive in [
            &mut policy.base_uri,
            &mut policy.form_action,
            &mut policy.frame_ancestors,
        ] {
            if directive.is_empty() {
                directive.push("'none'".to_string());
            }
        }
        CspConfig {
            policy,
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
/// transverse toggles sit here directly. Items set across every theme call are
/// tracked together, so a contradiction split over two calls is still caught.
pub struct CspThemes {
    policy: SecurityPolicy,
    set_items: Vec<(&'static str, &'static str, bool)>,
    conflicts: Vec<String>,
}

impl CspThemes {
    fn new(policy: SecurityPolicy) -> Self {
        Self {
            policy,
            set_items: Vec::new(),
            conflicts: Vec::new(),
        }
    }

    /// Edits `script-src`.
    #[must_use]
    pub fn scripts(mut self, f: impl FnOnce(Scripts) -> Scripts) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.script_src));
        let Scripts(edit) = f(Scripts(edit));
        self.absorb("scripts", edit, |p, sources| p.script_src = sources)
    }

    /// Edits `style-src`.
    #[must_use]
    pub fn styles(mut self, f: impl FnOnce(Styles) -> Styles) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.style_src));
        let Styles(edit) = f(Styles(edit));
        self.absorb("styles", edit, |p, sources| p.style_src = sources)
    }

    /// Edits `img-src`.
    #[must_use]
    pub fn images(mut self, f: impl FnOnce(Images) -> Images) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.img_src));
        let Images(edit) = f(Images(edit));
        self.absorb("images", edit, |p, sources| p.img_src = sources)
    }

    /// Edits `font-src`.
    #[must_use]
    pub fn fonts(mut self, f: impl FnOnce(Fonts) -> Fonts) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.font_src));
        let Fonts(edit) = f(Fonts(edit));
        self.absorb("fonts", edit, |p, sources| p.font_src = sources)
    }

    /// Edits `media-src` (audio and video).
    #[must_use]
    pub fn media(mut self, f: impl FnOnce(Media) -> Media) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.media_src));
        let Media(edit) = f(Media(edit));
        self.absorb("media", edit, |p, sources| p.media_src = sources)
    }

    /// Edits `connect-src` (`fetch`, WebSocket, `EventSource`).
    #[must_use]
    pub fn connections(mut self, f: impl FnOnce(Connections) -> Connections) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.connect_src));
        let Connections(edit) = f(Connections(edit));
        self.absorb("connections", edit, |p, sources| p.connect_src = sources)
    }

    /// Edits `form-action` (where this site's forms may be sent).
    #[must_use]
    pub fn forms(mut self, f: impl FnOnce(Forms) -> Forms) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.form_action));
        let Forms(edit) = f(Forms(edit));
        self.absorb("forms", edit, |p, sources| p.form_action = sources)
    }

    /// Edits `object-src` (plugins, applets).
    #[must_use]
    pub fn objects(mut self, f: impl FnOnce(Objects) -> Objects) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.object_src));
        let Objects(edit) = f(Objects(edit));
        self.absorb("objects", edit, |p, sources| p.object_src = sources)
    }

    /// Edits `worker-src` (workers and service workers). Left untouched it
    /// stays empty and follows `script-src`.
    #[must_use]
    pub fn workers(mut self, f: impl FnOnce(Workers) -> Workers) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.worker_src));
        let Workers(edit) = f(Workers(edit));
        self.absorb("workers", edit, |p, sources| p.worker_src = sources)
    }

    /// Edits `manifest-src` (the web app manifest). Left untouched it stays
    /// empty and follows `default-src`, which blocks it.
    #[must_use]
    pub fn manifest(mut self, f: impl FnOnce(Manifest) -> Manifest) -> Self {
        let edit = Edit::new(std::mem::take(&mut self.policy.manifest_src));
        let Manifest(edit) = f(Manifest(edit));
        self.absorb("manifest", edit, |p, sources| p.manifest_src = sources)
    }

    /// Edits framing: `frame-src` (pages this site embeds) and
    /// `frame-ancestors` (sites that may embed this one).
    #[must_use]
    pub fn framing(mut self, f: impl FnOnce(Framing) -> Framing) -> Self {
        let embed = Edit::new(std::mem::take(&mut self.policy.frame_src));
        let ancestors = Edit::new(std::mem::take(&mut self.policy.frame_ancestors));
        let framing = f(Framing { embed, ancestors });
        self.record("framing", &framing.embed.toggles);
        self.record("framing", &framing.ancestors.toggles);
        self.policy.frame_src = framing.embed.sources;
        self.policy.frame_ancestors = framing.ancestors.sources;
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

    fn absorb(
        mut self,
        theme: &'static str,
        edit: Edit,
        write: impl FnOnce(&mut SecurityPolicy, Vec<String>),
    ) -> Self {
        self.record(theme, &edit.toggles);
        write(&mut self.policy, edit.sources);
        self
    }

    /// Records each item an edit set, flagging a contradiction when the same
    /// item of the same theme was already set to the opposite value — in this
    /// call or an earlier one.
    fn record(&mut self, theme: &'static str, toggles: &[(&'static str, bool)]) {
        for &(item, on) in toggles {
            match self
                .set_items
                .iter()
                .find(|(t, i, _)| *t == theme && *i == item)
            {
                Some((_, _, previous)) if *previous != on => {
                    let label = format!("{theme}.{item}");
                    if !self.conflicts.contains(&label) {
                        self.conflicts.push(label);
                    }
                }
                Some(_) => {}
                None => self.set_items.push((theme, item, on)),
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════
// One directive's edit
// ═══════════════════════════════════════════════════════════════

/// Edits one directive's sources: toggles a known token on or off (recording
/// the request for the contradiction check) or adds a named host.
struct Edit {
    sources: Vec<String>,
    toggles: Vec<(&'static str, bool)>,
}

impl Edit {
    fn new(sources: Vec<String>) -> Self {
        Self {
            sources,
            toggles: Vec::new(),
        }
    }

    /// Turns `token` on or off for item `item`, keeping the request for the
    /// contradiction check done once every theme has run.
    fn toggle(&mut self, item: &'static str, token: &str, on: bool) {
        self.toggles.push((item, on));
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
    /// together, so adding anything else drops `'none'`.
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

/// `script-src`. Inline scripts are not an item: a nonce is always issued, and
/// a nonce makes the browser ignore `'unsafe-inline'`, so it could never apply.
pub struct Scripts(Edit);
impl Scripts {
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

/// `style-src`. Inline styles are not an item: see [`Scripts`].
pub struct Styles(Edit);
impl Styles {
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

/// `worker-src`.
pub struct Workers(Edit);
impl Workers {
    /// `'self'`: workers and service workers from the site itself.
    #[must_use]
    pub fn allow(mut self, on: bool) -> Self {
        self.0.toggle("allow", "'self'", on);
        self
    }
    /// `blob:`: workers created from a `Blob` URL.
    #[must_use]
    pub fn blob(mut self, on: bool) -> Self {
        self.0.toggle("blob", "blob:", on);
        self
    }
    /// A named host a worker may be loaded from.
    #[must_use]
    pub fn from(mut self, host: impl Into<String>) -> Self {
        self.0.host(host.into());
        self
    }
}

/// `manifest-src`.
pub struct Manifest(Edit);
impl Manifest {
    /// `'self'`: the web app manifest from the site itself.
    #[must_use]
    pub fn allow(mut self, on: bool) -> Self {
        self.0.toggle("allow", "'self'", on);
        self
    }
    /// A named host the manifest may be loaded from.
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
        let csp = CspConfig::default().strict(|t| t.images(|i| i.data(true).data(false)));
        assert_eq!(csp.conflicts, vec!["images.data".to_string()]);
    }

    #[test]
    fn a_contradiction_split_over_two_calls_is_caught() {
        let csp = CspConfig::default()
            .strict(|t| t.styles(|s| s.external(true)).styles(|s| s.external(false)));
        assert_eq!(csp.conflicts, vec!["styles.external".to_string()]);
    }

    #[test]
    fn same_item_same_value_twice_is_no_conflict() {
        let csp = CspConfig::default().strict(|t| t.images(|i| i.data(true).data(true)));
        assert!(csp.conflicts.is_empty());
    }

    #[test]
    fn an_item_overrides_the_preset_and_keeps_the_rest() {
        // Permissive img-src is ['self', data:, https:]; data(false) drops data:,
        // 'self' and https: stay.
        let csp = CspConfig::default().permissive(|t| t.images(|i| i.data(false)));
        assert_eq!(
            csp.get_policy().img_src,
            vec!["'self'".to_string(), "https:".to_string()]
        );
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

    #[test]
    fn emptying_frame_ancestors_floors_to_none() {
        // Permissive frame-ancestors is ['self']; embedded_by(false) empties it,
        // and a no-fallback directive must not render absent.
        let csp = CspConfig::default().permissive(|t| t.framing(|f| f.embedded_by(false)));
        assert_eq!(csp.get_policy().frame_ancestors, vec!["'none'".to_string()]);
    }

    #[test]
    fn workers_and_manifest_are_configurable() {
        let csp = CspConfig::default().strict(|t| {
            t.workers(|w| w.allow(true).from("https://w.example"))
                .manifest(|m| m.allow(true))
        });
        assert!(csp.get_policy().worker_src.contains(&"'self'".to_string()));
        assert!(
            csp.get_policy()
                .worker_src
                .contains(&"https://w.example".to_string())
        );
        assert_eq!(csp.get_policy().manifest_src, vec!["'self'".to_string()]);
    }
}
