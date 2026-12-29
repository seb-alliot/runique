//! The `Cross-Origin-*` response headers: COEP, COOP, CORP. Each is set on its
//! own through the middleware builder. They are separate headers, not
//! directives of one, so they stay independent — unlike the CSP.
//!
//! A policy left `Off` sends no header at all.
use serde::{Deserialize, Serialize};

/// `Cross-Origin-Embedder-Policy`. Governs whether every cross-origin
/// subresource must opt in (through CORP or CORS).
///
/// Default `Off`: the header is not sent. `require-corp` only serves
/// cross-origin isolation (`SharedArrayBuffer`, high-resolution timers) and
/// blocks every cross-origin resource that does not opt in, so it is opt-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EmbedderPolicy {
    /// Header not sent.
    #[default]
    Off,
    /// `require-corp`: every cross-origin subresource must carry CORP or CORS.
    RequireCorp,
    /// `credentialless`: cross-origin subresources load without credentials.
    Credentialless,
}

impl EmbedderPolicy {
    /// The header value, or `None` when the header is not sent.
    pub(crate) fn header_value(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::RequireCorp => Some("require-corp"),
            Self::Credentialless => Some("credentialless"),
        }
    }
}

/// `Cross-Origin-Opener-Policy`. Governs whether this page shares a browsing
/// context group with the windows it opens or that open it.
///
/// Default `same-origin`: the page is isolated from cross-origin windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OpenerPolicy {
    /// Header not sent.
    Off,
    /// `unsafe-none`: no isolation (the browser default without the header).
    UnsafeNone,
    /// `same-origin`: full isolation from cross-origin windows.
    #[default]
    SameOrigin,
    /// `same-origin-allow-popups`: isolation, but popups this page opens keep
    /// their `window.opener` (OAuth or payment popups).
    SameOriginAllowPopups,
}

impl OpenerPolicy {
    /// The header value, or `None` when the header is not sent.
    pub(crate) fn header_value(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::UnsafeNone => Some("unsafe-none"),
            Self::SameOrigin => Some("same-origin"),
            Self::SameOriginAllowPopups => Some("same-origin-allow-popups"),
        }
    }
}

/// `Cross-Origin-Resource-Policy`. Governs which origins may embed this site's
/// own resources.
///
/// Default `same-origin`: only this site may embed them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResourcePolicy {
    /// Header not sent.
    Off,
    /// `same-site`: same site (any subdomain) may embed the resource.
    SameSite,
    /// `same-origin`: only the exact origin may embed the resource.
    #[default]
    SameOrigin,
    /// `cross-origin`: any origin may embed the resource (for a CDN-style host).
    CrossOrigin,
}

impl ResourcePolicy {
    /// The header value, or `None` when the header is not sent.
    pub(crate) fn header_value(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::SameSite => Some("same-site"),
            Self::SameOrigin => Some("same-origin"),
            Self::CrossOrigin => Some("cross-origin"),
        }
    }
}
