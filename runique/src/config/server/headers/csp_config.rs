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

use super::SecurityPolicy;

/// Posture not chosen yet.
pub struct Unset;
/// A posture has been chosen.
pub struct Set;

/// The CSP declaration under construction. `State` tracks whether a posture has
/// been set, so a second posture call does not compile:
///
/// ```compile_fail
/// use runique::config::server::headers::CspConfig;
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
    pub fn scripts(self, f: impl FnOnce(Scripts) -> Scripts) -> Self {
        self.edit(
            "scripts",
            |p| &mut p.script_src,
            Scripts,
            |Scripts(edit)| edit,
            f,
        )
    }

    /// Edits `style-src`.
    #[must_use]
    pub fn styles(self, f: impl FnOnce(Styles) -> Styles) -> Self {
        self.edit(
            "styles",
            |p| &mut p.style_src,
            Styles,
            |Styles(edit)| edit,
            f,
        )
    }

    /// Edits `img-src`.
    #[must_use]
    pub fn images(self, f: impl FnOnce(Images) -> Images) -> Self {
        self.edit("images", |p| &mut p.img_src, Images, |Images(edit)| edit, f)
    }

    /// Edits `font-src`.
    #[must_use]
    pub fn fonts(self, f: impl FnOnce(Fonts) -> Fonts) -> Self {
        self.edit("fonts", |p| &mut p.font_src, Fonts, |Fonts(edit)| edit, f)
    }

    /// Edits `media-src` (audio and video).
    #[must_use]
    pub fn media(self, f: impl FnOnce(Media) -> Media) -> Self {
        self.edit("media", |p| &mut p.media_src, Media, |Media(edit)| edit, f)
    }

    /// Edits `connect-src` (`fetch`, WebSocket, `EventSource`).
    #[must_use]
    pub fn connections(self, f: impl FnOnce(Connections) -> Connections) -> Self {
        self.edit(
            "connections",
            |p| &mut p.connect_src,
            Connections,
            |Connections(edit)| edit,
            f,
        )
    }

    /// Edits `form-action` (where this site's forms may be sent).
    #[must_use]
    pub fn forms(self, f: impl FnOnce(Forms) -> Forms) -> Self {
        self.edit(
            "forms",
            |p| &mut p.form_action,
            Forms,
            |Forms(edit)| edit,
            f,
        )
    }

    /// Edits `object-src` (plugins, applets).
    #[must_use]
    pub fn objects(self, f: impl FnOnce(Objects) -> Objects) -> Self {
        self.edit(
            "objects",
            |p| &mut p.object_src,
            Objects,
            |Objects(edit)| edit,
            f,
        )
    }

    /// Edits `worker-src` (workers and service workers). Left untouched it
    /// stays empty and follows `script-src`.
    #[must_use]
    pub fn workers(self, f: impl FnOnce(Workers) -> Workers) -> Self {
        self.edit(
            "workers",
            |p| &mut p.worker_src,
            Workers,
            |Workers(edit)| edit,
            f,
        )
    }

    /// Edits `manifest-src` (the web app manifest). Left untouched it stays
    /// empty and follows `default-src`, which blocks it.
    #[must_use]
    pub fn manifest(self, f: impl FnOnce(Manifest) -> Manifest) -> Self {
        self.edit(
            "manifest",
            |p| &mut p.manifest_src,
            Manifest,
            |Manifest(edit)| edit,
            f,
        )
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

    /// Runs `f` on the theme of one directive, opened from its sources and
    /// closed back into them.
    fn edit<T>(
        mut self,
        theme: &'static str,
        directive: fn(&mut SecurityPolicy) -> &mut Vec<String>,
        open: fn(Edit) -> T,
        close: fn(T) -> Edit,
        f: impl FnOnce(T) -> T,
    ) -> Self {
        let edit = Edit::new(std::mem::take(directive(&mut self.policy)));
        let edit = close(f(open(edit)));
        self.record(theme, &edit.toggles);
        *directive(&mut self.policy) = edit.sources;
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

/// The items several themes offer, each with the text it shows in that theme.
macro_rules! shared_items {
    ($theme:ident { $($(#[$doc:meta])+ $item:ident)+ }) => {
        impl $theme {
            $(shared_items!(@$item $(#[$doc])+);)+
        }
    };
    (@data $(#[$doc:meta])+) => {
        $(#[$doc])+
        #[must_use]
        pub fn data(mut self, on: bool) -> Self {
            self.0.toggle("data", "data:", on);
            self
        }
    };
    (@external $(#[$doc:meta])+) => {
        $(#[$doc])+
        #[must_use]
        pub fn external(mut self, on: bool) -> Self {
            self.0.toggle("external", "https:", on);
            self
        }
    };
    (@allow $(#[$doc:meta])+) => {
        $(#[$doc])+
        #[must_use]
        pub fn allow(mut self, on: bool) -> Self {
            self.0.toggle("allow", "'self'", on);
            self
        }
    };
    (@from $(#[$doc:meta])+) => {
        $(#[$doc])+
        #[must_use]
        pub fn from(mut self, host: impl Into<String>) -> Self {
            self.0.host(host.into());
            self
        }
    };
}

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
}
shared_items!(Scripts {
    /// `https:`: scripts from any HTTPS origin.
    external
    /// A named host, e.g. `https://cdn.example.com`.
    from
});

/// `style-src`. Inline styles are not an item: see [`Scripts`].
pub struct Styles(Edit);
shared_items!(Styles {
    /// `https:`: styles from any HTTPS origin.
    external
    /// A named host, e.g. `https://fonts.googleapis.com`.
    from
});

/// `img-src`.
pub struct Images(Edit);
shared_items!(Images {
    /// `data:`: inline base64 images (avatars, rich-text editors).
    data
    /// `https:`: images from any HTTPS origin.
    external
    /// A named host.
    from
});

/// `font-src`.
pub struct Fonts(Edit);
shared_items!(Fonts {
    /// `data:`: inline base64 fonts.
    data
    /// `https:`: fonts from any HTTPS origin.
    external
    /// A named host, e.g. `https://fonts.gstatic.com`.
    from
});

/// `media-src`.
pub struct Media(Edit);
shared_items!(Media {
    /// `data:`: inline base64 audio/video.
    data
    /// `https:`: media from any HTTPS origin.
    external
    /// A named host.
    from
});

/// `connect-src`.
pub struct Connections(Edit);
shared_items!(Connections {
    /// `https:`: connections to any HTTPS origin.
    external
    /// A named host, e.g. `https://api.example.com`.
    from
});

/// `form-action`.
pub struct Forms(Edit);
shared_items!(Forms {
    /// `https:`: forms may post to any HTTPS origin.
    external
    /// A named host a form may post to.
    from
});

/// `object-src`.
pub struct Objects(Edit);
shared_items!(Objects {
    /// `'self'`: embedded objects from the site itself.
    allow
    /// A named host for an embedded object.
    from
});

/// `worker-src`.
pub struct Workers(Edit);
impl Workers {
    /// `blob:`: workers created from a `Blob` URL.
    #[must_use]
    pub fn blob(mut self, on: bool) -> Self {
        self.0.toggle("blob", "blob:", on);
        self
    }
}
shared_items!(Workers {
    /// `'self'`: workers and service workers from the site itself.
    allow
    /// A named host a worker may be loaded from.
    from
});

/// `manifest-src`.
pub struct Manifest(Edit);
shared_items!(Manifest {
    /// `'self'`: the web app manifest from the site itself.
    allow
    /// A named host the manifest may be loaded from.
    from
});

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
#[path = "tests/csp_config.rs"]
mod tests;
