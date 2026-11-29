//! Renaming a table (`renamed_from`): what follows it.
mod follow_renames;
mod resolve_renamed_keys;

pub use follow_renames::follow_renames;
pub use resolve_renamed_keys::resolve_renamed_keys;
