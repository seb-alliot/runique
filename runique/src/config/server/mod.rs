//! Server configuration, one folder per theme. A theme holds its settings,
//! their defaults, what it reads from the environment and its own checks; it
//! knows nothing of the others. What links two of them (a cookie read on every
//! linked host, the origins CORS answers to) is worked out here.
pub mod csrf;
pub mod delivery;
pub mod domains;
pub mod headers;
pub mod limits;
pub mod listen;
pub mod security;
pub mod session;
pub mod tls;

pub use csrf::CsrfConfig;
pub use delivery::DeliveryConfig;
pub use domains::DomainsConfig;
pub use headers::HeadersConfig;
pub use limits::LimitsConfig;
pub use listen::ListenConfig;
pub use security::{MIN_SECRET_KEY_LEN, SecurityConfig, secret_key_is_weak};
use serde::{Deserialize, Serialize};
pub use session::{SessionConfig, SessionCookie};
pub use tls::{CertificateConfig, StrictTransportConfig, TlsConfig};
use tower_http::cors::CorsLayer;

use crate::{errors::build::BuildError, middleware::HostPolicy};

/// Everything the server obeys, by theme. The builder's methods write here,
/// the middlewares read here: a setting lives in one place.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Where the server listens, and the address the public knows.
    pub listen: ListenConfig,
    /// The hosts it answers to, those sharing the session, its proxies.
    pub domains: DomainsConfig,
    /// How long a session lives and how much memory sessions may take.
    pub session: SessionConfig,
    /// The paths that check their own requests instead of the CSRF token.
    pub csrf: CsrfConfig,
    /// The headers telling a browser what a page may do.
    pub headers: HeadersConfig,
    /// HTTPS: the redirect, the certificate, HSTS.
    pub tls: TlsConfig,
    /// The secret key and the anti-bot field.
    pub security: SecurityConfig,
    /// The size a request may have.
    pub limits: LimitsConfig,
    /// How answers leave: compression, browser cache, error pages.
    pub delivery: DeliveryConfig,
}

impl ServerConfig {
    /// Reads the environment, theme by theme.
    pub fn from_env() -> Self {
        Self {
            listen: ListenConfig::from_env(),
            domains: DomainsConfig::default(),
            session: SessionConfig::default(),
            csrf: CsrfConfig::default(),
            headers: HeadersConfig::default(),
            tls: TlsConfig::from_env(),
            security: SecurityConfig::from_env(),
            limits: LimitsConfig::from_env(),
            delivery: DeliveryConfig::default(),
        }
    }

    /// Refuses the settings no server can run with, whatever the mode.
    pub fn validate(&self) -> Result<(), BuildError> {
        self.domains.validate()?;
        self.headers.validate()
    }

    /// The session cookie: its lifetime comes from the session, the hosts it
    /// is sent to from the domains.
    ///
    /// In development it stays with the host that set it: a browser refuses a
    /// cookie of `site.com` coming from `localhost`.
    pub(crate) fn session_cookie(&self, dev: bool) -> SessionCookie {
        let domain = if dev {
            None
        } else {
            self.domains.session_domain()
        };
        SessionCookie::new(self.session.visitor_duration, domain, !dev)
    }

    /// The hosts a request may name, linked ones included.
    pub(crate) fn host_policy(&self, dev: bool) -> HostPolicy {
        HostPolicy::new(self.domains.all_hosts(), self.domains.checks_host(dev))
    }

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

#[cfg(test)]
mod tests {
    use super::ServerConfig;

    fn linked() -> ServerConfig {
        let mut server = ServerConfig::default();
        server.domains.hosts_sharing_session = vec!["site.fr".into(), "app.site.fr".into()];
        server
    }

    #[test]
    fn the_session_cookie_stays_on_its_host_unless_hosts_are_linked() {
        assert_eq!(ServerConfig::default().session_cookie(false).domain(), None);
        assert_eq!(linked().session_cookie(false).domain(), Some("site.fr"));
        assert_eq!(linked().session_cookie(true).domain(), None, "development");
    }

    #[test]
    fn a_linked_host_is_answered_without_being_listed_twice() {
        let mut server = linked();
        server.domains.accepted_hosts = vec!["other.fr".into()];
        let policy = server.host_policy(false);
        assert!(policy.enabled);
        assert!(policy.is_host_allowed("app.site.fr"));
        assert!(policy.is_host_allowed("other.fr"));
        assert!(!policy.is_host_allowed("blog.site.fr"), "never linked");
    }

    #[test]
    fn accepting_a_host_links_nothing() {
        let mut server = ServerConfig::default();
        server.domains.accepted_hosts = vec![".site.fr".into()];
        assert_eq!(server.session_cookie(false).domain(), None);
        assert!(server.cors_layer(false).is_none());
    }
}
