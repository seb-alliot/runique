//! The builder of a rollback: what a migration changed, taken back where
//! the database doesn't do it by itself.
//!
//! - `changes`: a migration file read back into the changes it makes;
//! - `snapshots`: the snapshots as they were before the migrations a
//!   `migration down` took back;
//! - `changed_from`: the `changed_from` those migrations had taken out of the
//!   models, put back;
//! - `mysql`: a migration MySQL stopped halfway, undone.
pub(crate) mod changed_from;
pub(crate) mod changes;
pub(crate) mod mysql;
pub(crate) mod snapshots;
