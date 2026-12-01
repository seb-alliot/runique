use crate::migration::{
    data::{alter_table, column::col_type_method, unless_sqlite},
    types::ParsedColumn,
};

/// A column redefined: its length, its precision, whether it is required or
/// unique.
pub(crate) fn write(table: &str, column: &ParsedColumn) -> String {
    let null = if column.nullable {
        ".null()"
    } else {
        ".not_null()"
    };
    let uniq = if column.unique { ".unique_key()" } else { "" };
    let change = format!(
        "modify_column(ColumnDef::new(Alias::new(\"{}\")).{}{null}{uniq})",
        column.name,
        col_type_method(column),
    );
    // sea-query's SQLite backend `panic!`s unconditionally on ANY `modify_column`
    // (its ALTER TABLE only ever supports ADD/RENAME/DROP COLUMN — a real SQLite
    // limitation, not a sea-query gap), so this ALTER must be skipped there rather
    // than merely guarded. Unlike the enum-transition case, skipping here genuinely
    // loses the constraint change on SQLite (nullable/unique/type stays whatever it
    // was) — flagged with a warning comment in the generated file rather than
    // silently dropped, since there is no equivalent SQLite statement to fall back to.
    format!(
        "        // WARNING: SQLite cannot ALTER a column's type/nullable/unique constraint\n        // (sea-query panics on any `modify_column` there) — this change only applies on\n        // Postgres/MySQL; on SQLite the column keeps its current definition unchanged.\n{}\n",
        unless_sqlite(&alter_table(table, &change, "            "))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::column::sample_column;

    fn written(column: &ParsedColumn, definition: &str) -> String {
        format!(
            "        // WARNING: SQLite cannot ALTER a column's type/nullable/unique constraint\n        // (sea-query panics on any `modify_column` there) — this change only applies on\n        // Postgres/MySQL; on SQLite the column keeps its current definition unchanged.\n        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {{\n            manager\n                .alter_table(\n                    Table::alter()\n                        .table(Alias::new(\"books\"))\n                        .modify_column(ColumnDef::new(Alias::new(\"title\")).{}{definition})\n                        .to_owned(),\n                )\n                .await?;\n        }}\n\n",
            col_type_method(column)
        )
    }

    // Required or not, unique or not: the four definitions a column can take.
    #[test]
    fn the_column_is_redefined_off_sqlite_with_what_it_requires() {
        for (nullable, unique, definition) in [
            (false, false, ".not_null()"),
            (true, false, ".null()"),
            (false, true, ".not_null().unique_key()"),
            (true, true, ".null().unique_key()"),
        ] {
            let column = ParsedColumn {
                nullable,
                unique,
                ..sample_column("title")
            };
            assert_eq!(write("books", &column), written(&column, definition));
        }
    }
}
