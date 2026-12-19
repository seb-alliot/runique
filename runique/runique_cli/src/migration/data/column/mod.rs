//! A column: added to an existing table, renamed, redefined, its uniqueness
//! taken away, removed; and what several of these share, the columns of a table by name, its
//! `ColumnDef` type method, its full definition and the value its rows are given.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod drop_unique;
pub(crate) mod rename;
pub(crate) mod update;

mod by_name;
mod col_type_method;
mod default_of;
mod fill;
pub(crate) mod fill_empty_rows;
mod fill_rows;
mod parsed_column;
mod render_column_def;
mod text_default;

pub(crate) use by_name::{Columns, by_name};
pub use col_type_method::col_type_method;
use default_of::default_of;
pub use fill::Fill;
pub(crate) use fill_rows::fill_rows;
pub use parsed_column::ParsedColumn;
pub(crate) use render_column_def::render_column_def;
pub use text_default::text_default;

#[cfg(test)]
pub(crate) fn sample_column(name: &str) -> crate::migration::types::ParsedColumn {
    crate::migration::types::ParsedColumn {
        name: name.into(),
        ..Default::default()
    }
}
