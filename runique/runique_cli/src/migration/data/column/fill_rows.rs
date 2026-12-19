use crate::migration::data::text;

/// The rows of `table` given `value` in `column`: every row, or those that
/// have nothing in it (`empty_only`).
pub(crate) fn fill_rows(
    table: &str,
    column: &str,
    value: &str,
    empty_only: bool,
    indent: &str,
) -> String {
    let column = text(column);
    let rows = if empty_only {
        format!("{indent}            .and_where(Expr::col(Alias::new({column})).is_null())\n")
    } else {
        String::new()
    };
    format!(
        "{indent}manager\n{indent}    .get_connection()\n{indent}    .execute(\n{indent}        &Query::update()\n{indent}            .table(Alias::new({}))\n{indent}            .value(Alias::new({column}), {value})\n{rows}{indent}            .to_owned(),\n{indent}    )\n{indent}    .await?;\n",
        text(table)
    )
}
