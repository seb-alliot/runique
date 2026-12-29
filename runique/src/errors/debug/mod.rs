//! What the debug page shows: the context of the error, its source, its template.
pub(super) mod dev_templates;
pub mod error_context;
pub mod page_source;
pub mod request_snapshot;
pub(super) mod template_dirs;
pub(super) mod tera_error_template;

pub(crate) use dev_templates::dev_templates;
pub(crate) use template_dirs::debug_templates_dirs;
pub(crate) use tera_error_template::tera_error_template;
