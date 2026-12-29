//! Builder startup tracing: one-time events during `build()`.
use std::fmt::Display;

use runique_i18n::keys;
use tracing::Level;

use crate::log::messages::{messages, write_line};

const TARGET: &str = "runique::log::builder";

/// Builder startup tracing: one-time events during `build()`.
#[derive(Debug, Clone, Default)]
pub struct BuilderTracing {
    /// Template loading: nb internal + user templates registered in Tera.
    pub templates: Option<Level>,
    /// Admin registry: nb resources registered at startup.
    pub registry: Option<Level>,
    /// Middleware stack: each slot name + number assigned at startup.
    pub middleware: Option<Level>,
    /// Static files: static_url + path + media_url + path.
    pub statics: Option<Level>,
    /// URL routes: nb named routes in registry after `add_urls()`.
    pub routes: Option<Level>,
}

impl BuilderTracing {
    /// Creates a config with all builder startup channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for template-loading events (nb internal + user templates registered).
    #[must_use]
    pub fn templates(mut self, level: Level) -> Self {
        self.templates = Some(level);
        self
    }
    /// Sets the level for admin registry events (nb resources registered at startup).
    #[must_use]
    pub fn registry(mut self, level: Level) -> Self {
        self.registry = Some(level);
        self
    }
    /// Sets the level for middleware stack events (each slot name + number assigned at startup).
    #[must_use]
    pub fn middleware(mut self, level: Level) -> Self {
        self.middleware = Some(level);
        self
    }
    /// Sets the level for static-files setup events (static_url + path + media_url + path).
    #[must_use]
    pub fn statics(mut self, level: Level) -> Self {
        self.statics = Some(level);
        self
    }
    /// Sets the level for URL route registration events (nb named routes after `add_urls()`).
    #[must_use]
    pub fn routes(mut self, level: Level) -> Self {
        self.routes = Some(level);
        self
    }
    /// Enables every builder startup channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.templates(Level::DEBUG)
            .registry(Level::DEBUG)
            .middleware(Level::DEBUG)
            .statics(Level::DEBUG)
            .routes(Level::DEBUG)
    }
}

messages! {
    fn hsts_preload_ignored(max_age, include_subdomains) [WARN] => keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID;
    fn debug_in_prod() [WARN] => keys::framework::build::log::DEBUG_IN_PROD;
    fn named_urls(routes) [builder.routes] => keys::framework::build::log::URL_REGISTRY;
    fn translations_missing({language}, {count}, {subjects}) [WARN] => keys::framework::build::log::LOCALES_MISSING;
    fn translations_unknown({language}, {keys}) [WARN] => keys::framework::build::log::LOCALES_UNKNOWN;
    fn translations_with_other_parameters({language}, {keys}) [WARN] => keys::framework::build::log::LOCALES_PLACEHOLDERS;
    fn static_files(%static_url, %static_dir, %media_url, %media_dir) [builder.statics] => keys::framework::build::log::STATIC_FILES_ATTACHED;
    fn ctrl_c_not_installed(%error) [WARN] => keys::framework::server::log::CTRL_C_NOT_INSTALLED;
    fn sigterm_not_installed(%error) [WARN] => keys::framework::server::log::SIGTERM_NOT_INSTALLED;
    fn middleware_stack(count) [builder.middleware] => keys::framework::middleware::log::MIDDLEWARE_STACK;
    fn middleware_slot(slot, %name) [builder.middleware] => keys::framework::middleware::log::MIDDLEWARE_SLOT;
}

#[cfg(feature = "admin")]
messages! {
    fn admin_served(%prefix, models, page_size, filter_size, search_max_len, robots_txt, ?sitemap) [builder.registry] => keys::admin::log::BOOT_ADMIN;
    fn admin_route_declared(%path, %name, %model, ?overrides) [builder.registry] => keys::admin::log::BOOT_ROUTE;
    fn sign_in_without_limit() [builder.registry or WARN] => keys::admin::log::BOOT_NO_GUARD;
    fn list_options_without_effect(key, %options) [builder.registry or WARN] => keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT;
    fn stylesheets_missing(?sheets) [builder.statics or WARN] => keys::admin::log::BOOT_STYLESHEETS_MISSING;
    fn orphan_rights_deleted(pruned) [builder.registry] => keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT;
    fn orphan_rights_not_deleted(%error) [builder.registry or WARN] => keys::framework::build::log::PRUNE_FAILED;
}

/// A value of the `.env` left aside for its default: `reason` says why.
#[track_caller]
pub(crate) fn env_value_unreadable(key: &str, value: &str, default: &dyn Display, reason: &str) {
    write_line!(
        Level::WARN,
        [key = key, value = %value, default = %default,],
        "{}",
        reason
    );
}

/// A model the admin serves. `columns` is written as `display`, a name
/// `tracing` keeps for itself.
#[cfg(feature = "admin")]
#[track_caller]
pub(crate) fn model_served(
    key: &str,
    title: &str,
    columns: usize,
    filters: usize,
    actions: usize,
    form_fields: usize,
) {
    if let Some(level) = crate::log::log_level!(builder.registry) {
        write_line!(
            level,
            [key = key, title = %title, display = columns, filters = filters, actions = actions, form_fields = form_fields,],
            "{}",
            crate::translation::t(keys::admin::log::BOOT_MODEL)
        );
    }
}
