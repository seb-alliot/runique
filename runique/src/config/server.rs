//! HTTP server configuration (address, port, secret key).
use std::{env, fmt};

use serde::{Deserialize, Serialize};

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

/// HTTP server binding parameters and HMAC secret key.
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct ServerConfig {
    /// Listening IP address (env: `IP_SERVER`, default: `127.0.0.1`).
    pub ip_server: String,
    /// Full `ip:port` domain built automatically.
    pub domain_server: String,
    /// Listening port (env: `PORT`, default: `3000`).
    pub port: u16,
    /// Secret key for HMAC/CSRF (env: `SECRET_KEY`). A warning is issued if missing.
    /// Never serialized, and shown as `***` by `Debug`. Read back without it, a
    /// configuration has an empty key, which production refuses at startup.
    #[serde(skip_serializing, default)]
    pub secret_key: String,
    /// Public URL of the application, without trailing slash
    /// (`https://mysite.com`), set with the builder's `.with_public_url()`. The base of every absolute
    /// link sent out of the app, password reset links among them. Required in
    /// production when the password reset or the admin is enabled; with
    /// `RUNIQUE_ENV=dev`, the build replaces it with `http://127.0.0.1:{port}`.
    pub public_url: Option<String>,
}

/// Written by hand: the secret key never reaches a log.
impl fmt::Debug for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServerConfig")
            .field("ip_server", &self.ip_server)
            .field("domain_server", &self.domain_server)
            .field("port", &self.port)
            .field("secret_key", &"***")
            .field("public_url", &self.public_url)
            .finish()
    }
}

impl ServerConfig {
    /// Loads configuration from environment variables.
    pub fn from_env() -> Self {
        let ip = env::var("IP_SERVER").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port: u16 = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);

        ServerConfig {
            ip_server: ip.clone(),
            domain_server: format!("{}:{}", ip, port),
            port,
            secret_key: {
                let key = env::var("SECRET_KEY").unwrap_or_else(|_| DEFAULT_SECRET_KEY.to_string());
                if key == DEFAULT_SECRET_KEY {
                    eprintln!(
                        "{}",
                        crate::translation::t(
                            runique_i18n::keys::framework::server::error::SECRET_KEY_DEFAULT
                        )
                    );
                }
                key
            },
            public_url: None,
        }
    }
}

#[cfg(test)]
mod secret_key_tests {
    use super::{MIN_SECRET_KEY_LEN, secret_key_is_weak};

    #[test]
    fn weak_keys_are_rejected() {
        assert!(secret_key_is_weak(""), "vide");
        assert!(secret_key_is_weak("   "), "blancs uniquement");
        assert!(secret_key_is_weak("default_secret_key"), "clé par défaut");
        assert!(secret_key_is_weak("short"), "trop courte");
        assert!(
            secret_key_is_weak(&"a".repeat(MIN_SECRET_KEY_LEN - 1)),
            "31 < 32"
        );
    }

    #[test]
    fn the_key_is_neither_printed_nor_serialized() {
        let key = "kZ9!xQ2_7pLmW4vR8nB1tY6cD3eF0sHj";
        let config = crate::config::RuniqueConfig {
            server: super::ServerConfig {
                secret_key: key.to_string(),
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(!format!("{config:?}").contains(key));
        assert!(!serde_json::to_string(&config).unwrap().contains(key));
    }

    #[test]
    fn strong_key_is_accepted() {
        assert!(
            !secret_key_is_weak(&"a".repeat(MIN_SECRET_KEY_LEN)),
            "32 OK"
        );
        assert!(!secret_key_is_weak("kZ9!xQ2_7pLmW4vR8nB1tY6cD3eF0sHj")); // 32 chars
    }
}
