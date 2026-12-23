//! Main Runique application configuration.
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{
    component::Replacements,
    config::{security::SecurityConfig, server::ServerConfig, static_files::StaticConfig},
    log::RuniqueLog,
    middleware::{MiddlewareConfig, lang::SiteLangs},
    security::password::PasswordConfig,
    templates::loader::BlockDispatch,
};

/// Aggregated global configuration: server, middleware, security, passwords, static files.
/// Built via [`RuniqueConfig::from_env`] which reads environment variables.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuniqueConfig {
    pub server: ServerConfig,
    pub middleware: MiddlewareConfig,
    pub security: SecurityConfig,
    pub password: PasswordConfig,
    pub static_files: StaticConfig,
    /// Log configuration by category, initialized via `.with_log()`.
    #[serde(skip)]
    pub log: RuniqueLog,
    pub base_dir: String,
    /// Shows the detailed error pages and turns every log channel on (env: `DEBUG`).
    pub debug: bool,
    /// Development mode (env: `RUNIQUE_ENV=dev`); `false` means production.
    pub dev: bool,
    /// IANA timezone name, read from `TIME_ZONE` env var. Default: `"UTC"`.
    /// Parse with `chrono-tz`: `config.timezone.parse::<chrono_tz::Tz>()`.
    pub timezone: String,
    /// The language of the site, as the code asked for it (`.with_lang("fr")`).
    /// `None` follows `LANG` in the `.env`, then English.
    pub lang: Option<String>,
    /// The admin blocks the developer replaced, served in place of Runique's
    /// whenever Tera loads the templates, the debug reload included. Set by
    /// the builder, never by hand.
    #[doc(hidden)]
    #[serde(skip)]
    pub block_dispatch: Vec<BlockDispatch>,
    /// The components the project replaced and the blocks it composed, served
    /// in place of Runique's whenever Tera loads the templates. Filled by
    /// `.with_component(…)` and `.with_block(…)` only.
    #[doc(hidden)]
    #[serde(skip)]
    pub components: Replacements,
    /// The languages of `.middleware(|m| m.with_lang(vec![…]))`, for
    /// `{% link %}` to write its `{lang}` routes whenever Tera loads the
    /// templates. `None` without that call. Set by the builder, never by hand.
    #[doc(hidden)]
    #[serde(skip)]
    pub site_langs: Option<Arc<SiteLangs>>,
}

impl RuniqueConfig {
    /// Loads configuration from environment variables (reads `.env` via `dotenvy`).
    pub fn from_env() -> Self {
        use crate::config::env::{debug_from, dev_from, runique_env_is_known};

        dotenvy::dotenv().ok();

        let runique_env = std::env::var("RUNIQUE_ENV").ok();
        if let Some(value) = &runique_env
            && !runique_env_is_known(value)
        {
            eprintln!(
                "{}",
                crate::translation::tf(
                    runique_i18n::keys::framework::app::log::RUNIQUE_WARNING_RUNIQUE_ENV_NEITHER_DEV,
                    &[format!("{:?}", value)]
                )
            );
        }

        Self {
            server: ServerConfig::from_env(),
            middleware: MiddlewareConfig::from_env(),
            security: SecurityConfig::from_env(),
            password: PasswordConfig::auto(),
            static_files: StaticConfig::from_env(),
            base_dir: std::env::var("BASE_DIR").unwrap_or_else(|_| ".".to_string()),
            debug: debug_from(std::env::var("DEBUG").ok().as_deref()),
            dev: dev_from(runique_env.as_deref()),
            timezone: std::env::var("TIME_ZONE").unwrap_or_else(|_| "UTC".to_string()),
            block_dispatch: Vec::new(),
            components: Replacements::default(),
            site_langs: None,
            log: RuniqueLog::default(),
            lang: None,
        }
    }
}
