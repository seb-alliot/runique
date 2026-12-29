//! `ListenConfig`: the address and the port the server listens on.
use std::env;

use serde::{Deserialize, Serialize};

use crate::config::env::env_number;

const DEFAULT_IP_ADDRESS: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 3000;

/// The address of the server, seen from the machine and from outside.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenConfig {
    /// The IP address it listens on (env: `IP_SERVER`, default: `127.0.0.1`).
    pub ip_address: String,
    /// The port it listens on (env: `PORT`, default: `3000`).
    pub port: u16,
    /// Public URL of the application, without trailing slash
    /// (`https://mysite.com`), set with the builder's `.with_public_url()`. The base of every absolute
    /// link sent out of the app, password reset links among them. Required in
    /// production when the password reset or the admin is enabled; with
    /// `RUNIQUE_ENV=dev`, the build replaces it with `http://127.0.0.1:{port}`.
    pub public_url: Option<String>,
}

impl Default for ListenConfig {
    fn default() -> Self {
        Self {
            ip_address: DEFAULT_IP_ADDRESS.to_string(),
            port: DEFAULT_PORT,
            public_url: None,
        }
    }
}

impl ListenConfig {
    /// Reads `IP_SERVER` and `PORT`.
    pub fn from_env() -> Self {
        Self {
            ip_address: env::var("IP_SERVER").unwrap_or_else(|_| DEFAULT_IP_ADDRESS.to_string()),
            port: env_number("PORT", DEFAULT_PORT),
            public_url: None,
        }
    }

    /// The address to listen on, `ip:port`.
    #[must_use]
    pub fn address(&self) -> String {
        format!("{}:{}", self.ip_address, self.port)
    }
}
