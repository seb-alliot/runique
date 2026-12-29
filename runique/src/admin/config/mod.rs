//! Admin interface configuration: `AdminConfig` (title, auth, pagination, roles...).
pub mod admin_staging;
pub(crate) mod declared_route;
pub mod settings;
pub use settings::AdminConfig;
