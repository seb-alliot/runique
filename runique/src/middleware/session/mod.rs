//! The two middlewares that run right after the session layer. The stores are
//! in [`auth::session::store`](crate::auth::session::store).

pub(crate) mod current_account;
pub(crate) mod lifetime_upgrade;
pub(crate) use current_account::auth_middleware;
#[cfg(feature = "admin")]
pub(crate) use current_account::{AccountRead, read_account};
pub(crate) use lifetime_upgrade::session_ttl_upgrade;
