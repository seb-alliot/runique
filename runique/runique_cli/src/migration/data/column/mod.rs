//! A column: added to an existing table, renamed, redefined, its uniqueness
//! taken away, removed; and what several of these share, the columns of a table by name, its
//! `ColumnDef` type method and its full definition.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod drop_unique;
pub(crate) mod rename;
pub(crate) mod update;

mod by_name;
mod col_type_method;
mod parsed_column;
mod render_column_def;

pub(crate) use by_name::{Columns, by_name};
pub use col_type_method::col_type_method;
pub use parsed_column::ParsedColumn;
pub(crate) use render_column_def::render_column_def;

#[cfg(test)]
pub(crate) fn sample_column(name: &str) -> crate::migration::types::ParsedColumn {
    crate::migration::types::ParsedColumn {
        name: name.into(),
        ..Default::default()
    }
}
