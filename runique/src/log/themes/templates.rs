//! Template engine (Tera) tracing.
use runique_i18n::keys;

use super::channels::channels;
use crate::log::messages::messages;

const TARGET: &str = "runique::log::templates";

channels! {
    /// Template engine (Tera) tracing.
    TemplatesTracing {
        /// Template loading at startup (internal + user templates registered).
        load: Useful,
        /// Every page rendered, with how long it took. A page that fails to
        /// render is always logged, at `ERROR`.
        render: Chatty,
    }
}

messages! {
    fn csrf_script_not_rendered(%error) [ERROR] => keys::framework::http::log::CSRF_JS_TAG_NOT_RENDERED;
    fn page_not_rendered(template, ?error_kind, %error_message) [ERROR] => keys::framework::http::log::TERA_RENDERING_FAILED_DEVELOPMENT;
    fn page_not_rendered_source(%source_error) [ERROR] => keys::framework::http::log::TERA_ERROR_SOURCE;
    fn template_loader_failed(template, %error) [ERROR] => keys::framework::http::log::FAILED_INITIALIZE_TEMPLATELOADER_DEVELOPMENT;
    fn page_rendered(template, duration_ms) [templates.render] => keys::framework::http::log::PAGE_RENDERED;
    fn loaded(internal, user, total) [templates.load, builder.templates] => keys::framework::build::log::TEMPLATES_LOADED;
    fn load_failed(%error) [ERROR] => keys::framework::build::log::TEMPLATES_FAILED_LOAD;
}
