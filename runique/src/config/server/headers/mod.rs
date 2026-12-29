//! The headers telling a browser what a page may load, use and share.
mod headers_config;
pub use headers_config::HeadersConfig;

pub mod cors_config;
pub mod cross_origin;
pub mod csp_config;
pub mod permissions_policy;
pub mod permissions_policy_config;
pub mod security_policy;

pub use cors_config::CorsConfig;
pub use cross_origin::{EmbedderPolicy, OpenerPolicy, ResourcePolicy};
pub use csp_config::{CspConfig, Set};
pub use permissions_policy::{PermissionValue, PermissionsPolicy};
pub use permissions_policy_config::PermissionsPolicyConfig;
pub use security_policy::{HTMX_STYLE_HASHES, SecurityPolicy};
