//! `ServerConfig`: every server setting, read from the environment and checked.
use serde::{Deserialize, Serialize};

use super::{
    CsrfConfig, DeliveryConfig, DomainsConfig, HeadersConfig, ListenConfig, RequestSizeConfig,
    SecurityConfig, SessionConfig, SessionCookie, TlsConfig, domains::HostPolicy,
};
use crate::errors::types::build_error::BuildError;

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
    pub request_size: RequestSizeConfig,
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
            request_size: RequestSizeConfig::from_env(),
            delivery: DeliveryConfig::default(),
        }
    }

    /// Refuses the settings no server can run with, whatever the mode.
    pub fn validate(&self) -> Result<(), BuildError> {
        // The automatic certificate listens on 80 and 443, never on `PORT`.
        let acme_active = cfg!(feature = "acme") && self.tls.certificate.automatic;
        if !acme_active {
            self.listen.validate()?;
        }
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
        SessionCookie::new(
            self.session.visitor_duration,
            domain,
            !dev,
            self.session.kept_from_links,
        )
    }

    /// The hosts a request may name, linked ones included.
    pub(crate) fn host_policy(&self, dev: bool) -> HostPolicy {
        HostPolicy::new(self.domains.all_hosts(), self.domains.checks_host(dev))
    }
}

#[cfg(test)]
#[path = "tests/server_config.rs"]
mod tests;
