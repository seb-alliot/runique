use super::{col_type_method, default_of};
use crate::migration::{
    data::enum_column::enum_column_type, orchestrator::instruction::File, types::ParsedColumn,
};

/// The whole definition of the column, as `file` holds it.
pub(crate) fn render_column_def(col: &ParsedColumn, file: File) -> String {
    let null = if col.nullable {
        ".null()"
    } else {
        ".not_null()"
    };
    let uniq = if col.unique { ".unique_key()" } else { "" };
    let default = default_of(col, file);

    if !col.enum_string_values.is_empty() {
        format!(
            "ColumnDef::new_with_type(Alias::new(\"{name}\"), {ty}){null}{uniq}{default}",
            name = col.name,
            ty = enum_column_type(col),
            null = null,
            uniq = uniq,
            default = default,
        )
    } else {
        let ty = col_type_method(col);
        format!(
            "ColumnDef::new(Alias::new(\"{name}\")).{ty}{null}{uniq}{default}",
            name = col.name,
            ty = ty,
            null = null,
            uniq = uniq,
            default = default,
        )
    }
}
