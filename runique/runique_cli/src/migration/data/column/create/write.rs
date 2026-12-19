use crate::migration::{
    data::{
        NOT_SQLITE, alter_table,
        column::{Fill, fill_empty_rows, fill_rows, render_column_def, update},
        runtime_call_lines, text,
    },
    orchestrator::instruction::File,
    types::ParsedColumn,
};

/// The column `column` added to the table `table`, which may have rows.
///
/// When those rows take a value that is no default (`fill`), the column is
/// added nullable and not unique, the rows are filled, then it is made what
/// it is: the value never becomes a default.
///
/// SQLite adds neither a unique column nor one whose default is the current
/// time: there, it is added without either, filled, and the `runtime`
/// rebuilds the table with the whole definition.
pub(crate) fn write(table: &str, column: &ParsedColumn) -> String {
    if let Some(fill) = &column.fill {
        let empty = ParsedColumn {
            nullable: true,
            unique: false,
            ..column.clone()
        };
        let filled = match fill {
            Fill::Given(value) => fill_rows(table, &column.name, value, false, "        "),
            Fill::AskedByDown => fill_empty_rows::write(table, column),
        };
        return format!(
            "{}{}{}",
            add(table, &empty, "        "),
            filled,
            update::redefine(table, &empty, column)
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
        fill_rows(
            table,
            &column.name,
            "Expr::current_timestamp()",
            false,
            indent,
        )
    } else {
        String::new()
    };
    let rebuilt = runtime_call_lines(
        "rebuild_table",
        &[
            format!("{indent}{}", text(table)),
            format!(
                "{indent}vec![{}.to_owned()]",
                render_column_def(column, File::Migration)
            ),
        ],
    );
    format!(
        "        if {NOT_SQLITE} {{\n{}        }} else {{\n{}{now}        }}\n{rebuilt}",
        add(table, column, indent),
        add(table, &plain, indent)
    )
}

fn add(table: &str, column: &ParsedColumn, indent: &str) -> String {
    let change = format!("add_column({})", render_column_def(column, File::Migration));
    alter_table(table, &change, indent)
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
                render_column_def(&column, File::Migration)
            )
        );
    }

    // Added nullable, filled, then made required on every engine; the value
    // is in the rows only.
    #[test]
    fn a_given_value_fills_the_rows_before_the_column_is_required() {
        let column = ParsedColumn {
            col_type: ColumnType::Integer,
            fill: Some(Fill::Given("Expr::val(7i64)".into())),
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
                update::redefine("books", &empty, &column)
            )
        );
        assert!(
            written.contains("ColumnDef::new(Alias::new(\"pages\")).integer().not_null()"),
            "{written}"
        );
        assert!(!written.contains(".default("), "{written}");
    }

    // Brought back by `down`: what the rows take is asked for then, and a
    // unique column is made so once they are filled.
    #[test]
    fn a_column_brought_back_asks_for_its_value_before_it_is_required() {
        for unique in [false, true] {
            let column = ParsedColumn {
                col_type: ColumnType::Integer,
                unique,
                fill: Some(Fill::AskedByDown),
                ..sample_column("pages")
            };
            let empty = ParsedColumn {
                nullable: true,
                unique: false,
                ..column.clone()
            };
            assert_eq!(
                write("books", &column),
                format!(
                    "{}{}{}",
                    added(
                        "ColumnDef::new(Alias::new(\"pages\")).integer().null()",
                        "        "
                    ),
                    fill_empty_rows::write("books", &column),
                    update::redefine("books", &empty, &column)
                ),
                "unique {unique}"
            );
        }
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
            let whole = render_column_def(&column, File::Migration);
            let filled = if now {
                fill_rows(
                    "books",
                    "c",
                    "Expr::current_timestamp()",
                    false,
                    "            ",
                )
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
