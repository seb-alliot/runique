//! The hosts the server answers to, those sharing one session, its proxies.
mod domains_config;
pub use domains_config::DomainsConfig;

pub mod cidr;
pub mod host_config;
pub mod host_policy;
mod linked_hosts;
pub mod trusted_proxies;
pub mod trusted_proxies_config;

pub use cidr::Cidr;
pub use host_config::HostConfig;
pub use host_policy::HostPolicy;
pub(crate) use linked_hosts::LinkedHosts;
pub use trusted_proxies::TrustedProxies;
pub use trusted_proxies_config::TrustedProxiesConfig;
