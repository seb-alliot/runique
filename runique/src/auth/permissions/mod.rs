//! Admin permissions: groups and rights loaded from the database.
mod load;
mod permission;
pub use load::{
    Group, delete_rights_of_removed_resources, load_account_rights, load_rights, load_user_groups,
};
#[cfg(feature = "admin")]
pub(crate) use permission::group_rows_within;
pub use permission::{ColumnRight, Permission};

pub mod group;
pub mod group_rights;
pub mod rank;
pub mod rights;
pub mod user_groups;
