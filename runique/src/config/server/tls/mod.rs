//! HTTPS: the redirect, the automatic certificate, HSTS.
mod tls_config;
pub use tls_config::TlsConfig;

mod certificate;
mod strict_transport;

pub use certificate::CertificateConfig;
pub use strict_transport::StrictTransportConfig;
