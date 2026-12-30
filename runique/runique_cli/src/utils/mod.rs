//! What the commands take from `runique::utils`, copied so that the command
//! builds without the framework; and what the commands at the root of the
//! crate share: the migration crate of a project (`migration_crate`).
pub(crate) mod aliases;
/// Runs a test again in a child process, for what a thread can't see of
/// itself: what the process writes to its own stdout and stderr, its working
/// folder, its environment, and the lock files it waits on.
#[cfg(test)]
pub(crate) mod child_process;
#[cfg(test)]
mod env_lookup;
mod flag_from;
pub(crate) mod migration_crate;
mod packages_named;
pub mod password;
mod project_language;
mod project_lock;
mod refusal;
mod user_pk_reference;

#[cfg(test)]
pub(crate) use env_lookup::env_lookup;
pub(crate) use flag_from::flag_from;
pub(crate) use packages_named::packages_named;
pub use project_language::project_language;
pub(crate) use project_lock::{Locked, lock_project};
pub(crate) use refusal::{About, Refusal};
pub(crate) use user_pk_reference::user_pk_reference;
