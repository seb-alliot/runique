//! The session mechanics: login, logout, the authenticated session's lifetime and protection.
mod lifetime;
mod login;
mod logout;
mod protect;
pub mod store;
pub use lifetime::set_auth_session_ttl_secs;
pub use login::{ExclusiveLogin, LoginError, is_authenticated, login};
pub(crate) use login::{get_user_id, session_is_current};
pub use logout::logout;
pub use protect::{protect_session, unprotect_session};
