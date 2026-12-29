//! Admin permissions: groups and rights loaded from the database.
mod load;
mod permission;
pub use load::{Groupe, load_rights, prune_orphan_droits, pull_droits_compte, pull_groupes_db};
#[cfg(feature = "admin")]
pub(crate) use permission::group_rows_within;
pub use permission::{ColumnRight, Permission};

pub mod group;
pub mod group_rights;
pub mod rank;
pub mod rights;
pub mod user_groups;
