//! `build`: the order in which the application is put together. Each step is
//! a function of its own, in this file or beside it (`start`, `checks`,
//! `templates`, `routes`, `static_files`).
use std::sync::Arc;

use axum::{Router, extract::DefaultBodyLimit};

use super::{
    super::runique_app::RuniqueApp,
    RuniqueAppBuilder, routes,
    start::{check_timezone, load_project_locales, start_logging},
    templates,
};
#[cfg(feature = "orm")]
use crate::auth::session::store::session_db::RuniqueSessionStore;
use crate::{
    aliases::{ADb, AEngine, new},
    config::{RuniqueConfig, server::headers::SecurityPolicy},
    engine::{RuniqueEngine, SecurityPolicies},
    errors::types::build_error::BuildError,
    router::add_urls,
    security::password::{password_init, sign_in_dummy_hash},
    translation::{t, tf},
};

impl<P> RuniqueAppBuilder<P> {
    /// Validates and builds the application.
    ///
    /// # Construction Pipeline
    /// 1. **Traces**, the project's translations, the time zone
    /// 2. **Validation** of all components (Core, Middleware, Statics, Admin)
    /// 3. **Database** connection
    /// 4. **Templates**, then the **engine** (config, Tera, security policies)
    /// 5. **Routes** Runique adds: welcome page, password reset, admin
    /// 6. **Middlewares**, sorted by slot, with the session stores created before the engine
    /// 7. **Static files**, the body size limit, the admin's `no-store`
    pub async fn build(mut self) -> Result<RuniqueApp, BuildError> {
        let log_guards = start_logging(&mut self.config);
        // The project's own translations, before anything is said in its
        // language: the checks below answer in it.
        self.middleware.project_langs = load_project_locales(self.config.lang.as_deref())?;
        check_timezone(&self.config.timezone)?;
        self.config.site_langs = self.middleware.site_langs()?;
        #[cfg(feature = "admin")]
        {
            self.admin.site.site_langs = self.config.site_langs.clone();
        }

        self.validate()?;
        if !self.all_ready() {
            return Err(BuildError::validation(crate::translation::t(
                runique_i18n::keys::framework::build::error::NOT_READY,
            )));
        }

        //   - `with_database(db)`        → already connected, taken as is
        //   - `with_database_config(cfg)` → `connect()` during build
        #[cfg(feature = "orm")]
        let db = self.core.connect().await?;

        #[cfg(feature = "admin")]
        let admin_cache_policy = routes::admin_cache_policy(&self.admin);
        #[cfg(feature = "admin")]
        let admin_enabled = self.admin.enabled;
        #[cfg(not(feature = "admin"))]
        let admin_enabled = false;

        let mut config = self.config;
        links_to_this_machine(&mut config);
        complete_csp(&mut config, admin_enabled);
        let url_registry = self.core.url_registry;
        let middleware = self.middleware;

        #[cfg(feature = "admin")]
        templates::add_admin_models(&self.admin, &mut config)?;
        #[cfg_attr(not(feature = "admin"), allow(unused_variables))]
        let (tera, integrity) = templates::load_templates(&config, &url_registry)?;
        #[cfg(feature = "admin")]
        templates::check_admin_models(&self.admin, &config)?;

        let config = new(config);
        password_init(config.password.clone());
        // Made here, not at the first unknown name: that request would
        // spend a hash more than the others.
        let _ = sign_in_dummy_hash();
        warn_hsts_preload(&config);
        warn_debug_in_prod(&config);

        #[cfg(feature = "orm")]
        let db = ADb::from_connection(db);
        // One database store, shared by the engine and the memory store's
        // fallback: it holds only the connection and the derived key.
        #[cfg(feature = "orm")]
        let database_sessions = Some(Arc::new(RuniqueSessionStore::new(
            db.clone(),
            &config.server.security.secret_key,
        )));
        #[cfg(not(feature = "orm"))]
        let database_sessions = None;
        let sessions = middleware.session_stores(&config.server.session, database_sessions);

        let engine = new(RuniqueEngine {
            config: config.clone(),
            tera: new(tera),
            #[cfg(feature = "orm")]
            db,
            url_registry,
            security: SecurityPolicies::prepared(&config.server, config.dev),
            sessions,
            extensions: self.core.extensions,
            page_defaults: Default::default(),
        });
        add_urls(&engine);

        let router = self.router.unwrap_or_default();
        // A home page written with `{lang}` takes `/`: no welcome page there.
        let has_home = config.site_langs.as_ref().is_some_and(|s| s.has_home());
        let router = routes::welcome_page(
            router,
            config.dev,
            self.root_free && !has_home,
            self.password_reset.as_ref(),
        );
        #[cfg(feature = "admin")]
        let admin_reset = routes::admin_reset_page(&mut self.admin, self.password_reset.as_ref());
        #[cfg(not(feature = "admin"))]
        let admin_reset = None;
        let router =
            routes::router_reset_password(router, &engine, self.password_reset, admin_reset);
        #[cfg(feature = "admin")]
        let router = routes::router_admin(router, &engine, self.admin, &integrity).await?;
        // Mounted before the middlewares: they all apply to it.
        #[cfg(feature = "subprocess")]
        let (router, upstreams) = super::subprocess::mount(router, self.subprocesses).await?;
        routes::log_url_registry(&engine);

        let router = middleware.apply_middleware(router, engine.clone())?;

        let router = if self.statics.enabled {
            Self::attach_static_files(
                router,
                &engine.config,
                self.statics.static_cache,
                self.statics.media_cache,
            )
        } else {
            router
        };
        let router = limit_body(router, &engine);
        #[cfg(feature = "admin")]
        let router = routes::no_store_on_admin(router, admin_cache_policy);

        Ok(RuniqueApp {
            engine,
            router,
            _log_guards: log_guards,
            #[cfg(feature = "subprocess")]
            upstreams,
        })
    }
}

/// In development, links and assets must lead back to this machine, never
/// to the production site a hard-coded `.with_public_url()` names.
fn links_to_this_machine(config: &mut RuniqueConfig) {
    if config.dev {
        config.server.listen.public_url =
            Some(format!("http://127.0.0.1:{}", config.server.listen.port));
    }
}

/// HSTS `preload` requires `includeSubDomains` + `max-age ≥ 1 an` to be
/// accepted on the browser preload list: warn once at boot if the combo
/// is invalid (the header would otherwise be silently ignored for preload).
fn warn_hsts_preload(config: &RuniqueConfig) {
    let hsts = &config.server.tls.strict_transport;
    if hsts.preload_misconfigured() {
        tracing::warn!(
            max_age = hsts.max_age_seconds,
            include_subdomains = hsts.include_subdomains,
            "{}",
            crate::translation::t(
                runique_i18n::keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID
            )
        );
    }
}

fn warn_debug_in_prod(config: &RuniqueConfig) {
    if config.debug && !config.dev {
        tracing::warn!(
            "{}",
            t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
        );
    }
}

/// Completes the policy the project wrote: what this machine can't follow
/// goes, what the admin needs comes.
fn complete_csp(config: &mut RuniqueConfig, admin_enabled: bool) {
    let csp = &mut config.server.headers.content_security_policy;
    // `strict()` turns it on, and a local server only speaks HTTP.
    if config.dev {
        csp.upgrade_insecure_requests = false;
    }
    // Only the admin adds to the policy.
    if admin_enabled {
        csp.merge_htmx_hashes();
    }
    log_csp(csp);
}

/// Says the policy in force (`middleware.csp`), and always what no browser
/// would read as it was meant.
fn log_csp(csp: &SecurityPolicy) {
    for (directive, source) in csp.unusable_sources() {
        tracing::warn!(
            "{}",
            tf(
                runique_i18n::keys::framework::middleware::log::CSP_SOURCE_UNUSABLE,
                &[directive, source]
            )
        );
    }
    if let Some(level) = crate::log::log_level!(middleware.csp) {
        crate::runique_log!(
            level,
            report_only = csp.report_only,
            policy = %csp.to_header_value(Some("…")),
            "{}", t(runique_i18n::keys::framework::middleware::log::CSP_ACTIVE)
        );
    }
}

/// A multipart body streams to disk, each file held to `uploaded_file_mb` by
/// `parse_multipart`, the whole request to `whole_request_mb`. Bodies read into
/// memory (urlencoded, JSON) are held to `form_without_file_kb` by Aegis.
fn limit_body(router: Router, engine: &AEngine) -> Router {
    let bytes = engine.config.server.request_size.whole_request_bytes();
    router.layer(DefaultBodyLimit::max(
        usize::try_from(bytes).unwrap_or(usize::MAX),
    ))
}

#[cfg(test)]
#[path = "tests/build.rs"]
mod tests;
