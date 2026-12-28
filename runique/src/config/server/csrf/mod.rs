//! What the CSRF check leaves aside. The check itself can't be turned off.
use serde::{Deserialize, Serialize};

/// The exemptions from the CSRF token.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CsrfConfig {
    /// Paths whose requests carry a signature of their own instead of the
    /// token (webhooks), written like routes: `/webhook/votes/{site_id}`. Set
    /// with `.csrf_exempt()`.
    pub exempt_paths: Vec<String>,
}
