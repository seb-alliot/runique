//! A table renamed: the declared renames that hold and their refusal, the
//! former name of a table compared to the snapshot of that name, the
//! statement.
mod check;
mod effective_renames;
mod find;
mod former_name;
mod renamed_table_marker;
mod write;

pub use effective_renames::effective_renames;
pub(crate) use former_name::former_name;
pub use renamed_table_marker::RENAMED_TABLE;
pub(crate) use write::write;
