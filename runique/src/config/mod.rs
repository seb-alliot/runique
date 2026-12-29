//! Application configuration: server, static files, environment.
pub mod app;
pub mod asset_token;
pub mod env;
pub mod lang;
pub mod server;
pub mod static_files;

pub use app::*;
pub use server::{MIN_SECRET_KEY_LEN, SecurityConfig, ServerConfig, secret_key_is_weak};
pub use static_files::*;
