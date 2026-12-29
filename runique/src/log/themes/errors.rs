//! HTTP answers tracing (error_handler_middleware).
use runique_i18n::keys;
use tracing::Level;

use crate::log::messages::messages;

const TARGET: &str = "runique::log::errors";

/// HTTP answers tracing.
#[derive(Debug, Clone, Default)]
pub struct ErrorsTracing {
    /// HTTP error responses caught by the error middleware (status, path).
    pub http: Option<Level>,
    /// Error page rendering (debug diagnostic vs production page).
    pub render: Option<Level>,
    /// Every request answered, with its status and how long it took.
    pub request: Option<Level>,
}

impl ErrorsTracing {
    /// Creates a config with all error-handling channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for HTTP error responses caught by the error middleware (status, path).
    #[must_use]
    pub fn http(mut self, level: Level) -> Self {
        self.http = Some(level);
        self
    }
    /// Sets the level for error-page rendering (debug diagnostic vs production page).
    #[must_use]
    pub fn render(mut self, level: Level) -> Self {
        self.render = Some(level);
        self
    }
    /// Sets the level for the line of each request answered (status, duration).
    #[must_use]
    pub fn request(mut self, level: Level) -> Self {
        self.request = Some(level);
        self
    }
    /// Enables every channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.http(Level::DEBUG)
            .render(Level::DEBUG)
            .request(Level::DEBUG)
    }
}

messages! {
    fn template_rendering_error(template, ?error) [ERROR] => keys::framework::debug::log::TEMPLATE_RENDERING_ERROR;
    fn build_error({error}) [ERROR] => keys::framework::app::error::BUILD;
    fn internal_error() [ERROR] => keys::framework::app::error::INTERNAL;
    fn forbidden() [INFO] => keys::framework::app::error::FORBIDDEN;
    fn not_found() [INFO] => keys::framework::app::error::NOT_FOUND;
    fn validation_error({message}) [INFO] => keys::framework::app::error::VALIDATION;
    fn database_error({message}) [ERROR] => keys::framework::app::error::DATABASE;
    fn io_error({message}) [ERROR] => keys::framework::app::error::IO;
    fn template_error({message}) [ERROR] => keys::framework::app::error::TEMPLATE;
    fn custom_error({message}) [ERROR] => keys::framework::app::error::CUSTOM;
    fn error_source({source}) [ERROR] => keys::framework::app::error::SOURCE;
    fn request_answered(%method, %path, status, duration_ms) [errors.request] => keys::framework::http::log::REQUEST_ANSWERED;
    fn error_with_context(%method, %path, ?error_type) [errors.http] => keys::framework::debug::log::ERROR_FULL_CONTEXT;
    fn critical_error(%method, %path, %error) [ERROR] => keys::framework::debug::log::CRITICAL_ERROR_OCCURRED;
    fn handled_error(%method, %path, %error) [errors.http] => keys::framework::debug::log::HANDLED_ERROR;
    fn error_page_not_rendered(%error, %template) [errors.render or WARN] => keys::framework::debug::log::FAILED_RENDER_ERROR_TEMPLATE;
    fn error_context_not_serialized({error}) [ERROR] => keys::framework::debug::log::FAILED_SERIALIZE_ERROR_CONTEXT;
    fn debug_page_not_rendered({error}) [ERROR] => keys::framework::debug::log::FAILED_RENDER_DEBUG_TEMPLATE;
    fn server_error(status, ?error_type, %message) [ERROR] => keys::framework::debug::log::APPERROR_OCCURRED;
    fn client_error(status, ?error_type, %message) [INFO] => keys::framework::debug::log::APPERROR_OCCURRED;
}
