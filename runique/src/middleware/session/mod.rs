//! Session management — stores (memory, DB), automatic cleanup, and the two
//! middlewares that run right after the session layer.
pub(crate) mod auth;
pub mod cleaning_store;
pub mod session_db;
pub(crate) mod ttl_upgrade;

pub(crate) use auth::auth_middleware;
pub use cleaning_store::CleaningMemoryStore;
pub use session_db::RuniqueSessionStore;
pub(crate) use ttl_upgrade::session_ttl_upgrade;

/// Name of the session cookie, given to the session layer: the proxy keeps
/// a cookie of this name from ever leaving Runique.
pub(crate) const SESSION_COOKIE: &str = "id";
