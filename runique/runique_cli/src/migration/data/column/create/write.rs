use crate::migration::{
    data::{
        NOT_SQLITE, alter_table,
        column::{render_column_def, update},
        runtime_call_lines, text,
    },
    types::ParsedColumn,
};

/// The column `column` added to the table `table`, which may have rows.
///
/// When the developer gave the value those rows take (`fill`), the column is
/// added nullable, the rows are filled, then it is made required: the value
/// never becomes a default.
///
/// SQLite adds neither a unique column nor one whose default is the current
/// time: there, it is added without either, filled, and the `runtime`
/// rebuilds the table with the whole definition.
pub(crate) fn write(table: &str, column: &ParsedColumn) -> String {
    if let Some(value) = &column.fill {
        let empty = ParsedColumn {
            nullable: true,
            ..column.clone()
        };
        return format!(
            "{}{}{}",
            add(table, &empty, "        "),
            fill(table, &column.name, value, "        "),
            update::write(table, &empty, column)
        );
    }
    if !column.unique && !column.has_default_now {
        return format!("{}\n", add(table, column, "        "));
    }
    let plain = ParsedColumn {
        nullable: true,
        unique: false,
        has_default_now: false,
        ..column.clone()
    };
    let indent = "            ";
    let now = if column.has_default_now {
        fill(table, &column.name, "Expr::current_timestamp()", indent)
    } else {
        String::new()
    };
    let rebuilt = runtime_call_lines(
        "rebuild_table",
        &[
            format!("{indent}{}", text(table)),
            format!("{indent}vec![{}.to_owned()]", render_column_def(column)),
        ],
    );
    format!(
        "        if {NOT_SQLITE} {{\n{}        }} else {{\n{}{now}        }}\n{rebuilt}",
        add(table, column, indent),
        add(table, &plain, indent)
    )
}

fn add(table: &str, column: &ParsedColumn, indent: &str) -> String {
    let change = format!("add_column({})", render_column_def(column));
    alter_table(table, &change, indent)
}

/// Every row of `table` given `value` in `column`.
fn fill(table: &str, column: &str, value: &str, indent: &str) -> String {
    format!(
        "{indent}manager\n{indent}    .get_connection()\n{indent}    .execute(\n{indent}        &Query::update()\n{indent}            .table(Alias::new({}))\n{indent}            .value(Alias::new({}), {value})\n{indent}            .to_owned(),\n{indent}    )\n{indent}    .await?;\n",
        text(table),
        text(column)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::column::sample_column, types::ColumnType};

    fn added(definition: &str, indent: &str) -> String {
        alter_table("books", &format!("add_column({definition})"), indent)
    }

    #[test]
    fn the_column_is_added_with_its_whole_definition() {
        let column = sample_column("title");
        assert_eq!(
            write("books", &column),
            format!(
                "        manager\n            .alter_table(\n                Table::alter()\n                    .table(Alias::new(\"books\"))\n                    .add_column({})\n                    .to_owned(),\n            )\n            .await?;\n\n",
                render_column_def(&column)
            )
        );
    }

    // Added nullable, filled, then made required on every engine; the value
    // is in the rows only.
    #[test]
    fn a_given_value_fills_the_rows_before_the_column_is_required() {
        let column = ParsedColumn {
            col_type: ColumnType::Integer,
            fill: Some("Expr::val(7i64)".into()),
            ..sample_column("pages")
        };
        let empty = ParsedColumn {
            nullable: true,
            ..column.clone()
        };
        let written = write("books", &column);
        assert_eq!(
            written,
            format!(
                "{}        manager\n            .get_connection()\n            .execute(\n                &Query::update()\n                    .table(Alias::new(\"books\"))\n                    .value(Alias::new(\"pages\"), Expr::val(7i64))\n                    .to_owned(),\n            )\n            .await?;\n{}",
                added(
                    "ColumnDef::new(Alias::new(\"pages\")).integer().null()",
                    "        "
                ),
                update::write("books", &empty, &column)
            )
        );
        assert!(
            written.contains("ColumnDef::new(Alias::new(\"pages\")).integer().not_null()"),
            "{written}"
        );
        assert!(!written.contains(".default("), "{written}");
    }

    // What SQLite refuses to add is left out there, then given by the
    // rebuild; the other engines add the column at once.
    #[test]
    fn a_unique_column_and_the_current_time_are_rebuilt_under_sqlite() {
        let name = "ColumnDef::new(Alias::new(\"c\"))";
        for (unique, now, nullable) in [
            (true, false, true),
            (true, false, false),
            (false, true, false),
            (false, true, true),
            (true, true, false),
        ] {
            let column = ParsedColumn {
                col_type: ColumnType::DateTime,
                unique,
                has_default_now: now,
                nullable,
                ..sample_column("c")
            };
            let whole = render_column_def(&column);
            let filled = if now {
                fill("books", "c", "Expr::current_timestamp()", "            ")
            } else {
                String::new()
            };
            assert_eq!(
                write("books", &column),
                format!(
                    "        if {NOT_SQLITE} {{\n{}        }} else {{\n{}{filled}        }}\n        runique_cli::migration::runtime::rebuild_table(\n            manager,\n            \"books\",\n            vec![{whole}.to_owned()],\n        )\n        .await?;\n\n",
                    added(&whole, "            "),
                    added(&format!("{name}.date_time().null()"), "            ")
                ),
                "unique {unique}, now {now}, nullable {nullable}"
            );
        }
    }

    // A constant default is one SQLite takes: the rows are filled by it.
    #[test]
    fn a_unique_column_keeps_its_constant_default_under_sqlite() {
        let column = ParsedColumn {
            unique: true,
            default_value: Some("\"x\"".into()),
            ..sample_column("c")
        };
        assert!(
            write("books", &column).contains(".string().null().default(\"x\")"),
            "{}",
            write("books", &column)
        );
    }
}
