//! A column: added to an existing table, renamed, redefined, its uniqueness
//! taken away, removed; and what several of these share, the columns of a table by name, its
//! `ColumnDef` type method, its full definition and the value its rows are given.
mod by_name;
mod col_type_method;
pub(crate) mod create;
mod default_of;
pub(crate) mod delete;
pub(crate) mod drop_unique;
mod fill;
pub(crate) mod fill_empty_rows;
mod fill_rows;
mod parsed_column;
pub(crate) mod rename;
mod render_column_def;
mod sample_column;
mod text_default;
pub(crate) mod update;

pub(crate) use by_name::{Columns, by_name};
pub use col_type_method::col_type_method;
use default_of::default_of;
pub use fill::Fill;
pub(crate) use fill_rows::fill_rows;
pub use parsed_column::ParsedColumn;
pub(crate) use render_column_def::render_column_def;
#[cfg(test)]
pub(crate) use sample_column::sample_column;
pub use text_default::text_default;
