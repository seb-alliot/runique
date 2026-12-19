//! A foreign key renamed, through Runique (`migration::runtime`).
mod check;
mod execute;
mod find;
mod rename_key;
mod write;

pub(crate) use check::check;
pub use execute::execute;
pub(crate) use find::find;
pub use rename_key::RenameKey;
pub(crate) use write::write;
