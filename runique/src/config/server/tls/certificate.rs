//! The certificate Runique asks Let's Encrypt for (ACME).
use std::env;

use serde::{Deserialize, Serialize};

use crate::config::env::env_flag;

const DEFAULT_FOLDER: &str = "./certs";

/// Whom the certificate is for, and where it is kept.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateConfig {
    /// Runique gets and renews the certificate itself, and serves HTTPS (env:
    /// `ACME_ENABLED`, default: `false`; needs the `acme` feature).
    pub automatic: bool,
    /// The domain it is made for (env: `ACME_DOMAIN`).
    pub domain: Option<String>,
    /// The address Let's Encrypt writes to (env: `ACME_EMAIL`).
    pub contact_email: Option<String>,
    /// The folder the certificate and its key are kept in (env:
    /// `ACME_CERTS_DIR`, default: `./certs`).
    pub folder: String,
}

impl Default for CertificateConfig {
    fn default() -> Self {
        Self {
            automatic: false,
            domain: None,
            contact_email: None,
            folder: DEFAULT_FOLDER.to_string(),
        }
    }
}

impl CertificateConfig {
    /// Reads the `ACME_*` variables; an empty one counts as unset.
    pub fn from_env() -> Self {
        let filled = |key| env::var(key).ok().filter(|value| !value.is_empty());
        Self {
            automatic: env_flag("ACME_ENABLED", false),
            domain: filled("ACME_DOMAIN"),
            contact_email: filled("ACME_EMAIL"),
            folder: filled("ACME_CERTS_DIR").unwrap_or_else(|| DEFAULT_FOLDER.to_string()),
        }
    }
}
