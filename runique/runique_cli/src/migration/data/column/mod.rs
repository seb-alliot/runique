//! A column: added to an existing table, renamed, redefined, removed; and
//! what several of these share, its `ColumnDef` type method and its full
//! definition.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod rename;
pub(crate) mod update;

mod col_type_method;
mod render_column_def;

pub use col_type_method::col_type_method;
pub(crate) use render_column_def::render_column_def;

#[cfg(test)]
pub(crate) fn sample_column(name: &str) -> crate::migration::types::ParsedColumn {
    crate::migration::types::ParsedColumn {
        name: name.into(),
        ..Default::default()
    }
}
