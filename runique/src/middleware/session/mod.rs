//! Session management: stores (memory, DB), automatic cleanup, and the two
//! middlewares that run right after the session layer.
pub(crate) mod auth;
pub mod cleaning_store;
mod freed_memory;
pub mod session_db;
pub(crate) mod ttl_upgrade;

pub(crate) use auth::auth_middleware;
#[cfg(feature = "admin")]
pub(crate) use auth::{AccountRead, read_account};
pub use cleaning_store::CleaningMemoryStore;
pub use session_db::RuniqueSessionStore;
pub(crate) use ttl_upgrade::session_ttl_upgrade;
