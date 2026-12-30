//! Admin permissions: groups and rights loaded from the database.
mod load;
mod permission;
pub use load::{
    Group, delete_rights_of_removed_resources, load_account_rights, load_rights, load_user_groups,
};
#[cfg(all(test, feature = "admin"))]
pub(crate) use permission::assemble;
pub use permission::{ColumnRight, Permission};
#[cfg(feature = "admin")]
pub(crate) use permission::{grid_within, what_opens};
#[cfg(feature = "admin")]
pub(crate) use rights_owner::{RightsOwner, cut_groups_to};

pub mod group;
pub mod group_rights;
pub mod rank;
pub mod rights;
mod rights_owner;
pub mod user_groups;
