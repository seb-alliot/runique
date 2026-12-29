//! `HeadersConfig`: the security headers of the responses.
use serde::{Deserialize, Serialize};

use super::{
    CorsConfig, EmbedderPolicy, OpenerPolicy, PermissionsPolicy, ResourcePolicy, SecurityPolicy,
};
use crate::{
    errors::types::build_error::BuildError,
    translation::{t, tf},
};

/// The policies sent with every page.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HeadersConfig {
    /// What a page may load (`Content-Security-Policy`), set with
    /// `.with_csp()`.
    pub content_security_policy: SecurityPolicy,
    /// The browser features a page may use (`Permissions-Policy`), set with
    /// `.with_permissions_policy()`.
    pub permissions_policy: PermissionsPolicy,
    /// The other sites whose scripts may read the answers (CORS), set with
    /// `.with_cors()`. `None`: no other site.
    pub cross_origin: Option<CorsConfig>,
    /// `Cross-Origin-Embedder-Policy`, set with `.with_embedder_policy()`.
    /// Default `Off`: the header is not sent.
    pub embedder_policy: EmbedderPolicy,
    /// `Cross-Origin-Opener-Policy`, set with `.with_opener_policy()`.
    /// Default `same-origin`.
    pub opener_policy: OpenerPolicy,
    /// `Cross-Origin-Resource-Policy`, set with `.with_resource_policy()`.
    /// Default `same-origin`.
    pub resource_policy: ResourcePolicy,
    /// CSP items set to opposite values in the same posture (e.g.
    /// `images.data(true).data(false)`). Recorded by `.with_csp()` and
    /// turned into a `BuildError` at startup. Never serialized.
    #[serde(skip)]
    pub(crate) csp_conflicts: Vec<String>,
}

impl HeadersConfig {
    pub(in crate::config::server) fn validate(&self) -> Result<(), BuildError> {
        if let Some(item) = self.csp_conflicts.first() {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::CSP_ITEM_CONFLICT,
                &[item.as_str()],
            )));
        }
        if let Some(cors) = &self.cross_origin
            && cors.is_wildcard()
            && cors.allow_credentials
        {
            return Err(BuildError::validation(t(
                runique_i18n::keys::framework::build::error::CORS_WILDCARD_CREDENTIALS,
            )));
        }
        Ok(())
    }
}
