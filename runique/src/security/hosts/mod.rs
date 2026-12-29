//! The hosts and proxies trusted: the `Host` header, redirects, the address of the client.
pub mod allowed_hosts;
pub mod https_redirect;
pub mod open_redirect;
pub mod trusted_proxies;
