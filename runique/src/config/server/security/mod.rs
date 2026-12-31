//! The secret key, and what catches bots: a hidden field, a captcha.
use std::{fmt, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::env::env_or;

const DEFAULT_SECRET_KEY: &str = "default_secret_key";

/// Minimum length for a usable `SECRET_KEY` (HMAC-SHA256 = 256 bits = 32 bytes).
pub const MIN_SECRET_KEY_LEN: usize = 32;

/// A key is **unusable** for HMAC/CSRF if it's empty, equals the default value, or is
/// shorter than [`MIN_SECRET_KEY_LEN`] characters. Boot validation uses this to refuse
/// starting in production (in debug: just a warning).
#[must_use]
pub fn secret_key_is_weak(key: &str) -> bool {
    let k = key.trim();
    k.is_empty() || k == DEFAULT_SECRET_KEY || k.chars().count() < MIN_SECRET_KEY_LEN
}

/// What proves a token is ours, and what tells a bot from a visitor.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// Secret key for HMAC/CSRF (env: `SECRET_KEY`). A warning is issued if missing.
    /// Never serialized, and shown as `***` by `Debug`. Read back without it, a
    /// configuration has an empty key, which production refuses at startup.
    #[serde(skip_serializing, default)]
    pub secret_key: String,
    /// Adds a hidden field to every form and refuses the ones that fill it
    /// (default: `false`), set with `.with_anti_bot()`.
    pub anti_bot_field: bool,
    /// Serves the puzzles of the captcha fields (default: `false`), set with
    /// `.with_captcha()`.
    #[serde(default)]
    pub captcha: bool,
    /// The folder of the images the puzzles are cut in, set with
    /// `.with_captcha_images(…)`; `None`: Runique draws them.
    #[serde(default)]
    pub captcha_images: Option<PathBuf>,
}

/// Written by hand: the secret key never reaches a log.
impl fmt::Debug for SecurityConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecurityConfig")
            .field("secret_key", &"***")
            .field("anti_bot_field", &self.anti_bot_field)
            .field("captcha", &self.captcha)
            .field("captcha_images", &self.captcha_images)
            .finish()
    }
}

impl SecurityConfig {
    /// Reads `SECRET_KEY`, and says so when it is missing.
    pub fn from_env() -> Self {
        let secret_key = env_or("SECRET_KEY", DEFAULT_SECRET_KEY);
        if secret_key == DEFAULT_SECRET_KEY {
            eprintln!(
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::server::error::SECRET_KEY_DEFAULT
                )
            );
        }
        Self {
            secret_key,
            anti_bot_field: false,
            captcha: false,
            captcha_images: None,
        }
    }
}

#[cfg(test)]
#[path = "tests/security.rs"]
mod secret_key_tests;
