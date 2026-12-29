//! How long sessions live, the memory they may take, their cookie.
mod session_config;
pub use session_config::SessionConfig;

mod cookie;

pub use cookie::SessionCookie;
#[cfg(feature = "subprocess")]
pub(crate) use cookie::is_session_cookie;
