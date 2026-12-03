use crate::migration::{
    data::{alter_table, column::col_type_method, enum_column::enum_column_type, unless_sqlite},
    types::ParsedColumn,
};

/// What a migration asks its connection to tell PostgreSQL from the others.
const POSTGRES: &str =
    "manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres";

/// The column as `modify_column` takes it: its name and its type, the type
/// of its enum for an enum column (never `string()`: under PostgreSQL that
/// would turn the column into text).
fn definition(column: &ParsedColumn) -> String {
    if column.enum_string_values.is_empty() {
        format!(
            "ColumnDef::new(Alias::new(\"{}\")).{}",
            column.name,
            col_type_method(column)
        )
    } else {
        format!(
            "ColumnDef::new_with_type(Alias::new(\"{}\"), {})",
            column.name,
            enum_column_type(column)
        )
    }
}

/// Its default, as `.default(...)`; nothing when it has none.
fn default_of(column: &ParsedColumn) -> String {
    if column.has_default_now {
        ".default(Expr::current_timestamp())".to_string()
    } else if let Some(value) = &column.default_value {
        format!(".default({value})")
    } else {
        String::new()
    }
}

/// A column redefined, from what it was (`from`) to what it is (`to`): its
/// length, its precision, whether it is required or unique, its default.
/// MySQL redefines the whole column, so a default taken away goes with it;
/// PostgreSQL only sets a default it is given: one taken away is set to
/// `NULL`, which is the same as none.
pub(crate) fn write(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    let null = if to.nullable {
        ".null()"
    } else {
        ".not_null()"
    };
    let uniq = if to.unique { ".unique_key()" } else { "" };
    let change = format!(
        "modify_column({}{null}{uniq}{})",
        definition(to),
        default_of(to)
    );
    let mut body = alter_table(table, &change, "            ");
    if !default_of(from).is_empty() && default_of(to).is_empty() {
        let unset = format!(
            "modify_column({}.default(Option::<String>::None))",
            definition(to)
        );
        body.push_str(&format!(
            "            if {POSTGRES} {{\n{}            }}\n",
            alter_table(table, &unset, "                ")
        ));
    }
    // sea-query's SQLite backend `panic!`s unconditionally on ANY `modify_column`
    // (its ALTER TABLE only ever supports ADD/RENAME/DROP COLUMN — a real SQLite
    // limitation, not a sea-query gap), so this ALTER must be skipped there rather
    // than merely guarded. Unlike the enum-transition case, skipping here genuinely
    // loses the constraint change on SQLite (nullable/unique/type stays whatever it
    // was) — flagged with a warning comment in the generated file rather than
    // silently dropped, since there is no equivalent SQLite statement to fall back to.
    format!(
        "        // WARNING: SQLite cannot ALTER a column's type/nullable/unique constraint\n        // (sea-query panics on any `modify_column` there) — this change only applies on\n        // Postgres/MySQL; on SQLite the column keeps its current definition unchanged.\n{}\n",
        unless_sqlite(&body)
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
            assert_eq!(
                write("books", &column, &column),
                written(&column, definition)
            );
        }
    }
    fn with_default(default_value: Option<&str>) -> ParsedColumn {
        ParsedColumn {
            default_value: default_value.map(str::to_string),
            ..sample_column("title")
        }
    }

    // A default set or changed is written with the column: `SET DEFAULT`
    // under PostgreSQL, part of the column under MySQL.
    #[test]
    fn a_default_set_or_changed_is_written_with_the_column() {
        for from in [None, Some("\"draft\"")] {
            let written = write(
                "books",
                &with_default(from),
                &with_default(Some("\"live\"")),
            );
            assert!(
                written.contains(".not_null().default(\"live\"))\n"),
                "{from:?}: {written}"
            );
            assert!(!written.contains("Option::<String>::None"), "{written}");
        }
    }

    // A default taken away: MySQL loses it with the column redefined; under
    // PostgreSQL alone, it is set to NULL.
    #[test]
    fn a_default_taken_away_is_set_to_null_under_postgres_only() {
        let written = write(
            "books",
            &with_default(Some("\"draft\"")),
            &with_default(None),
        );
        let (first, unset) = written
            .split_once("if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {")
            .expect("a PostgreSQL branch");
        assert!(
            first.contains(
                ".modify_column(ColumnDef::new(Alias::new(\"title\")).string().not_null())"
            ),
            "{first}"
        );
        assert!(unset.contains(".modify_column(ColumnDef::new(Alias::new(\"title\")).string().default(Option::<String>::None))"), "{unset}");
        assert_eq!(
            written.matches("if manager.get_connection()").count(),
            2,
            "{written}"
        );
    }

    // A timestamp default is the column's own: written as it is created.
    #[test]
    fn a_timestamp_default_is_written_as_at_creation() {
        let now = ParsedColumn {
            has_default_now: true,
            ..sample_column("title")
        };
        let written = write("books", &with_default(None), &now);
        assert!(
            written.contains(".default(Expr::current_timestamp()))"),
            "{written}"
        );
        let gone = write("books", &now, &with_default(None));
        assert!(gone.contains("Option::<String>::None"), "{gone}");
    }

    // An enum column keeps the type of its enum: under PostgreSQL, `string()`
    // would turn it into text.
    #[test]
    fn an_enum_column_keeps_the_type_of_its_enum() {
        let genre = ParsedColumn {
            enum_name: Some("genre".into()),
            enum_string_values: vec!["Roman".into(), "Policier".into()],
            default_value: Some("\"Roman\"".into()),
            ..sample_column("genre")
        };
        let written = write("books", &genre, &genre);
        assert!(
            written.contains(&format!(
                ".modify_column(ColumnDef::new_with_type(Alias::new(\"genre\"), {}).not_null().default(\"Roman\"))",
                enum_column_type(&genre)
            )),
            "{written}"
        );
        assert!(!written.contains(".string()"), "{written}");
    }
}
