//! `SessionCookie`: the one place where the session cookie is described,
//! whichever store holds the sessions.
use tower_sessions::{
    Expiry, SessionManagerLayer, SessionStore,
    cookie::{SameSite, time::Duration},
};

/// The cookie of a session its host keeps to itself.
const HOST_COOKIE: &str = "id";
/// The cookie of a session several hosts share. A name of its own: a browser
/// still holding the host's cookie would send both, and nothing tells two
/// cookies of one name apart.
const SHARED_COOKIE: &str = "shared_id";

/// Whether `name` is a session cookie: `Upstream` keeps them from ever
/// leaving Runique.
#[cfg(feature = "subprocess")]
pub(crate) fn is_session_cookie(name: &str) -> bool {
    name == HOST_COOKIE || name == SHARED_COOKIE
}

/// What the browser is told of the session cookie.
#[derive(Debug, Clone)]
pub struct SessionCookie {
    lifetime: Duration,
    domain: Option<String>,
    https_only: bool,
}

impl SessionCookie {
    pub(crate) fn new(lifetime: Duration, domain: Option<String>, https_only: bool) -> Self {
        Self {
            lifetime,
            domain,
            https_only,
        }
    }

    /// The domain the cookie is given to; `None` keeps it on the host that
    /// set it.
    #[must_use]
    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }

    /// The session layer over `store`. The cookie is out of reach of scripts
    /// and of other sites, whatever the settings.
    pub(crate) fn layer<S: SessionStore>(self, store: S) -> SessionManagerLayer<S> {
        let layer = SessionManagerLayer::new(store)
            .with_secure(self.https_only)
            .with_http_only(true)
            .with_same_site(SameSite::Strict)
            .with_expiry(Expiry::OnInactivity(self.lifetime));
        match self.domain {
            Some(domain) => layer.with_name(SHARED_COOKIE).with_domain(domain),
            None => layer.with_name(HOST_COOKIE),
        }
    }
}
