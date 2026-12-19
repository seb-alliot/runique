//! A table renamed: the declared renames that hold and their refusal, the
//! former name of a table compared to the snapshot of that name, the
//! statement.
mod check;
mod find;
mod name_at;
mod rename_table;
mod renamed_table_marker;
mod write;

pub(crate) use check::check;
pub(crate) use find::find;
pub(crate) use name_at::name_at;
pub use rename_table::RenameTable;
pub use renamed_table_marker::RENAMED_TABLE;
pub(crate) use renamed_table_marker::renamed_table_line;
pub(crate) use write::write;
