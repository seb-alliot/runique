//! Admin module: administration interface (routes, configuration, permissions).
pub mod builder;
pub mod config;
pub mod constants;
pub(crate) mod error;
pub mod middleware;
pub mod router;
pub mod template;
pub mod translation;

pub use builder::{model_admin::ModelAdmin, site::AdminSite};
pub use config::AdminConfig;
pub use config::admin_staging::AdminStaging;
pub(crate) use router::build_admin_router;
pub(crate) use router::ticked_boxes::ticked_boxes;
pub use router::{AdminView, admin_page_context, routes::AdminState};
pub use translation::{inject_admin_prefix, insert_admin_messages};

pub use crate::auth::{gate::decision::operation::CrudOperation, model_meta::ModelMeta};
