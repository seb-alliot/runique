//! A value removed from an enum: merged into another, its rows take that
//! one; without a word on its rows, the file only says it is gone.
mod array_rows;
mod delete_enum_value;
mod execute;
mod find;
mod list_table;
mod postgres;
mod rows;
mod write;

pub(super) use array_rows::array_holds;
pub use delete_enum_value::DeleteEnumValue;
pub use execute::execute;
pub(crate) use find::find;
pub(super) use postgres::merge_in_type;
pub(super) use rows::{holds, merge_rows};
pub(crate) use write::write;

#[cfg(all(test, any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
mod tests;
