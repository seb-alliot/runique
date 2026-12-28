//! `SecurityPolicies`: what the security middlewares read from the engine,
//! worked out once from the configuration.
use crate::{
    config::server::{ServerConfig, domains::LinkedHosts},
    middleware::security::csp_header::CspHeader,
    utils::aliases::{ASecurityHosts, new},
};

/// The settings that need preparing before a request reads them. The others
/// are read where they are, in `config.server`.
#[derive(Debug, Default)]
pub struct SecurityPolicies {
    /// Policy for validating allowed hosts.
    pub hosts: ASecurityHosts,
    /// The hosts sharing one session.
    #[doc(hidden)]
    pub linked_hosts: LinkedHosts,
    /// The Content Security Policy's header, prepared by the first response.
    #[doc(hidden)]
    pub csp_header: CspHeader,
}

impl SecurityPolicies {
    /// Prepares what `server` says, for this mode.
    pub(crate) fn prepared(server: &ServerConfig, dev: bool) -> Self {
        Self {
            hosts: new(server.host_policy(dev)),
            linked_hosts: server.domains.linked_hosts(dev),
            csp_header: CspHeader::default(),
        }
    }
}
