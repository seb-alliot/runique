use super::cast::cast;
use crate::migration::{
    data::{
        alter_table,
        column::{
            Fill, col_type_method, create::default_value, default_of, drop_unique, fill_empty_rows,
            fill_rows,
        },
        enum_column::enum_column_type,
        runtime_call_lines, text, unless_sqlite,
    },
    orchestrator::instruction::File,
    types::{ColumnType, ParsedColumn},
    utils::enum_name_of,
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

/// Whether the type of the column changes: it enters an enum, leaves it or
/// moves to another, or takes another type. An enum column is of the type of
/// its enum, whatever `col_type` an older snapshot gives it.
fn retyped(from: &ParsedColumn, to: &ParsedColumn) -> bool {
    match (
        from.enum_string_values.is_empty(),
        to.enum_string_values.is_empty(),
    ) {
        (true, true) => from.col_type != to.col_type,
        (false, false) => {
            let is_array = |column: &ParsedColumn| column.col_type == ColumnType::EnumArray;
            enum_name_of(from) != enum_name_of(to) || is_array(from) != is_array(to)
        }
        _ => true,
    }
}

/// The column with its type alone, without its length or its precision: an
/// enum has none, and a `char` is a `char(1)`, so without it, it is a text.
fn bare(column: &ParsedColumn) -> String {
    if !column.enum_string_values.is_empty() {
        return definition(column);
    }
    let method = match column.col_type {
        ColumnType::Char => "text()",
        other => other.method(),
    };
    format!("ColumnDef::new(Alias::new(\"{}\")).{method}", column.name)
}

/// The change of type under PostgreSQL, in three statements: the default
/// goes, since it would have to be cast too; the type changes, its values
/// cast; then the rest of the definition (`rest`) is set.
///
/// The default goes with the length: on a `varchar(10)`, a default set to
/// `NULL` stays as `NULL::character varying`, which is refused like another.
/// One may be left there by an earlier migration, so this is always written.
/// The type is alone in its statement: sea-query writes `USING` at the very
/// end, after whatever the statement holds.
fn retype_postgres(table: &str, from: &ParsedColumn, to: &ParsedColumn, rest: &str) -> String {
    let indent = "                ";
    let column = format!("ColumnDef::new(Alias::new(\"{}\"))", to.name);
    [
        format!("{}.default(Option::<String>::None)", bare(from)),
        format!("{}.using({})", definition(to), cast(from, to)),
        format!("{column}{rest}"),
    ]
    .iter()
    .map(|change| alter_table(table, &format!("modify_column({change})"), indent))
    .collect()
}

/// A column that changes from `from` to `to`. One that becomes required has
/// its empty rows filled first, with the value given by the developer, its
/// default, or the value `migration down` asks for. With a new type or length, the column takes it while still
/// nullable: only then does it hold the value.
pub(crate) fn write(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    let Some(filled) = empty_rows_filled(table, from, to) else {
        return redefine(table, from, to);
    };
    if definition(from) == definition(to) {
        return format!("{filled}{}", redefine(table, from, to));
    }
    let nullable = ParsedColumn {
        nullable: true,
        ..to.clone()
    };
    format!(
        "{}{filled}{}",
        redefine(table, from, &nullable),
        redefine(table, &nullable, to)
    )
}

/// The rows without a value given one, when the column becomes required;
/// `None` when it doesn't, or when nothing was given and it has no default.
fn empty_rows_filled(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> Option<String> {
    if !from.nullable || to.nullable {
        return None;
    }
    let value = match &to.fill {
        Some(Fill::AskedByDown) => return Some(fill_empty_rows::write(table, to)),
        Some(Fill::Given(value)) => value.clone(),
        None => default_value(to)?,
    };
    Some(fill_rows(table, &to.name, &value, true, "        "))
}

/// A column redefined, from what it was (`from`) to what it is (`to`): its
/// type, its length, its precision, whether it is required or unique, its
/// default.
/// MySQL redefines the whole column, so a default taken away goes with it;
/// PostgreSQL only sets a default it is given: one taken away is set to
/// `NULL`, which is the same as none. SQLite changes no column in place, and
/// sea-query panics on a `modify_column` there: the `runtime` rebuilds the
/// table with the same definition, and does nothing on the other engines.
///
/// PostgreSQL and MySQL keep the uniqueness apart from the column: written
/// again, it would be there twice, and left out, it would stay. It is written
/// in place only when the column becomes unique, and dropped by the `runtime`
/// when it no longer is, before the rest: the values a new type or a shorter
/// length makes equal must be taken.
pub(crate) fn redefine(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    let null = if to.nullable {
        ".null()"
    } else {
        ".not_null()"
    };
    let required = |unique: bool| {
        let uniq = if unique { ".unique_key()" } else { "" };
        format!("{null}{uniq}{}", default_of(to, File::Migration))
    };
    let rest = required(to.unique && !from.unique);
    let column = format!("{}{rest}", definition(to));
    let whole = |indent: &str| alter_table(table, &format!("modify_column({column})"), indent);
    let mut body = if retyped(from, to) {
        format!(
            "            if {POSTGRES} {{\n{}            }} else {{\n{}            }}\n",
            retype_postgres(table, from, to, &rest),
            whole("                ")
        )
    } else {
        whole("            ")
    };
    if !retyped(from, to)
        && !default_of(from, File::Migration).is_empty()
        && default_of(to, File::Migration).is_empty()
    {
        let unset = format!(
            "modify_column({}.default(Option::<String>::None))",
            definition(to)
        );
        body.push_str(&format!(
            "            if {POSTGRES} {{\n{}            }}\n",
            alter_table(table, &unset, "                ")
        ));
    }
    let rebuilt = runtime_call_lines(
        "rebuild_table",
        &[
            format!("            {}", text(table)),
            format!(
                "            vec![{}{}.to_owned()]",
                definition(to),
                required(to.unique)
            ),
        ],
    );
    let dropped = if from.unique && !to.unique {
        drop_unique::write(table, &to.name)
    } else {
        String::new()
    };
    format!("{dropped}{}{rebuilt}", unless_sqlite(&body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::column::sample_column;

    fn written(column: &ParsedColumn, in_place: &str, rebuilt: &str) -> String {
        format!(
            "        if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {{\n            manager\n                .alter_table(\n                    Table::alter()\n                        .table(Alias::new(\"books\"))\n                        .modify_column(ColumnDef::new(Alias::new(\"title\")).{0}{in_place})\n                        .to_owned(),\n                )\n                .await?;\n        }}\n        runique_cli::migration::runtime::rebuild_table(\n            manager,\n            \"books\",\n            vec![ColumnDef::new(Alias::new(\"title\")).{0}{rebuilt}.to_owned()],\n        )\n        .await?;\n\n",
            col_type_method(column)
        )
    }

    // Required or not, and unique or not before and after: SQLite is always
    // given the whole definition; in place, the uniqueness is written only
    // when the column takes it, and dropped first when it loses it.
    #[test]
    fn the_column_is_redefined_and_rebuilt_on_sqlite_with_what_it_requires() {
        for (nullable, null) in [(false, ".not_null()"), (true, ".null()")] {
            for (was, is) in [(false, false), (false, true), (true, true), (true, false)] {
                let column = |unique| ParsedColumn {
                    nullable,
                    unique,
                    ..sample_column("title")
                };
                let with = |unique| {
                    let uniq = if unique { ".unique_key()" } else { "" };
                    format!("{null}{uniq}")
                };
                let dropped = if was && !is {
                    "        runique_cli::migration::runtime::drop_unique(manager, \"books\", \"title\").await?;\n\n"
                } else {
                    ""
                };
                assert_eq!(
                    write("books", &column(was), &column(is)),
                    format!(
                        "{dropped}{}",
                        written(&column(is), &with(is && !was), &with(is))
                    ),
                    "{was} -> {is}"
                );
            }
        }
    }

    fn empty_filled(value: &str) -> String {
        fill_rows("books", "title", value, true, "        ")
    }

    // The value given goes first, then the default; without either, or when
    // the column doesn't become required, no row is touched.
    #[test]
    fn the_empty_rows_are_filled_before_the_column_is_required() {
        let column = |nullable, default: Option<&str>, given: Option<&str>| ParsedColumn {
            nullable,
            fill: given.map(|value| Fill::Given(value.to_string())),
            ..with_default(default)
        };
        let given = r#"Expr::val("given")"#;
        for (default, typed, value) in [
            (None, Some(given), given),
            (Some("\"draft\""), None, r#"Expr::val("draft")"#),
            (Some("\"draft\""), Some(given), given),
        ] {
            let (from, to) = (column(true, default, None), column(false, default, typed));
            let written = write("books", &from, &to);
            assert_eq!(
                written,
                format!("{}{}", empty_filled(value), redefine("books", &from, &to))
            );
            assert!(
                written.contains(".and_where(Expr::col(Alias::new(\"title\")).is_null())"),
                "{written}"
            );
        }
        for (was, is) in [(false, true), (false, false), (true, true)] {
            let written = write(
                "books",
                &column(was, Some("\"draft\""), None),
                &column(is, Some("\"draft\""), Some(given)),
            );
            assert!(
                !written.contains("Query::update"),
                "{was} -> {is}: {written}"
            );
        }
        let written = write(
            "books",
            &column(true, None, None),
            &column(false, None, None),
        );
        assert!(!written.contains("Query::update"), "{written}");
    }

    // The value is one of the new type, or may only fit the new length.
    #[test]
    fn a_new_type_or_length_comes_before_the_value() {
        let (seven, longer_text) = ("Expr::val(7i64)", r#"Expr::val("longer")"#);
        let to = ParsedColumn {
            fill: Some(Fill::Given(seven.into())),
            max_length: None,
            ..typed(ColumnType::Integer, None)
        };
        let longer = ParsedColumn {
            fill: Some(Fill::Given(longer_text.into())),
            max_length: Some(10),
            ..with_default(None)
        };
        let from = ParsedColumn {
            nullable: true,
            max_length: Some(3),
            ..with_default(None)
        };
        for (to, value) in [(to, seven), (longer, longer_text)] {
            let nullable = ParsedColumn {
                nullable: true,
                ..to.clone()
            };
            assert_eq!(
                write("books", &from, &to),
                format!(
                    "{}{}{}",
                    redefine("books", &from, &nullable),
                    empty_filled(value),
                    redefine("books", &nullable, &to)
                )
            );
        }
    }

    // Made required again by `down`: the value is asked for, under the new
    // type; nothing is asked when the column stays nullable.
    #[test]
    fn a_column_made_required_again_asks_for_its_value() {
        let asked = |nullable| ParsedColumn {
            nullable,
            fill: Some(Fill::AskedByDown),
            ..typed(ColumnType::Integer, None)
        };
        let from = ParsedColumn {
            nullable: true,
            ..with_default(None)
        };
        let to = asked(false);
        let nullable = asked(true);
        assert_eq!(
            write("books", &from, &to),
            format!(
                "{}{}{}",
                redefine("books", &from, &nullable),
                fill_empty_rows::write("books", &to),
                redefine("books", &nullable, &to)
            )
        );
        assert_eq!(
            write("books", &from, &nullable),
            redefine("books", &from, &nullable)
        );
    }

    // The type changes once the uniqueness is gone, and a uniqueness that
    // comes with it is set once the values are cast.
    #[test]
    fn a_type_and_a_uniqueness_change_together() {
        let column = |col_type, unique| ParsedColumn {
            unique,
            ..typed(col_type, None)
        };
        let lost = write(
            "books",
            &column(ColumnType::String, true),
            &column(ColumnType::Integer, false),
        );
        assert!(
            lost.trim_start()
                .starts_with("runique_cli::migration::runtime::drop_unique("),
            "{lost}"
        );
        assert!(!lost.contains(".unique_key()"), "{lost}");

        let taken = write(
            "books",
            &column(ColumnType::Integer, false),
            &column(ColumnType::String, true),
        );
        assert!(!taken.contains("drop_unique"), "{taken}");
        assert_eq!(
            changes(&taken)
                .iter()
                .map(|change| change.contains(".unique_key()"))
                .collect::<Vec<_>>(),
            [false, false, true, true],
            "{taken}"
        );
    }

    fn with_default(default_value: Option<&str>) -> ParsedColumn {
        ParsedColumn {
            default_value: default_value.map(str::to_string),
            ..sample_column("title")
        }
    }

    fn changes(written: &str) -> Vec<&str> {
        written
            .lines()
            .filter_map(|line| line.trim().strip_prefix(".modify_column("))
            .collect()
    }

    fn typed(col_type: ColumnType, default_value: Option<&str>) -> ParsedColumn {
        ParsedColumn {
            col_type,
            ..with_default(default_value)
        }
    }

    // PostgreSQL casts the values, the former default out of the way; MySQL
    // takes the column whole, and SQLite has its table rebuilt with it.
    #[test]
    fn a_type_changes_with_the_rest_of_the_column() {
        let from = ParsedColumn {
            max_length: Some(10),
            ..typed(ColumnType::String, Some("\"0\""))
        };
        let to = ParsedColumn {
            nullable: true,
            ..typed(ColumnType::Integer, Some("3"))
        };
        let written = write("books", &from, &to);
        assert_eq!(
            changes(&written),
            [
                r#"ColumnDef::new(Alias::new("title")).string().default(Option::<String>::None))"#,
                r#"ColumnDef::new(Alias::new("title")).integer().using(Expr::col(Alias::new("title")).cast_as(Alias::new("integer"))))"#,
                r#"ColumnDef::new(Alias::new("title")).null().default(3))"#,
                r#"ColumnDef::new(Alias::new("title")).integer().null().default(3))"#,
            ],
            "{written}"
        );
        let (_, postgres) = written
            .split_once("== sea_orm::DbBackend::Postgres {")
            .expect("a PostgreSQL branch");
        let (postgres, others) = postgres.split_once("} else {").expect("the others");
        assert_eq!(changes(postgres).len(), 3, "{postgres}");
        assert_eq!(changes(others).len(), 1, "{others}");
        assert!(
            others.contains(
                r#"vec![ColumnDef::new(Alias::new("title")).integer().null().default(3).to_owned()]"#
            ),
            "{others}"
        );
    }

    // The default is taken away once, under PostgreSQL, whether the snapshot
    // knows of one or not.
    #[test]
    fn the_default_is_taken_away_once_before_the_type() {
        for (from, to) in [
            (None, None),
            (None, Some("3")),
            (Some("3"), None),
            (Some("3"), Some("3")),
        ] {
            let written = write(
                "books",
                &typed(ColumnType::Integer, from),
                &typed(ColumnType::BigInteger, to),
            );
            assert_eq!(
                changes(&written)[0],
                r#"ColumnDef::new(Alias::new("title")).integer().default(Option::<String>::None))"#
            );
            assert_eq!(
                written.matches("Option::<String>::None").count(),
                1,
                "{from:?} -> {to:?}: {written}"
            );
        }
    }

    #[test]
    fn a_type_is_bare_without_its_length() {
        for (col_type, method) in [
            (ColumnType::String, "string()"),
            (ColumnType::Decimal, "decimal()"),
            (ColumnType::Char, "text()"),
        ] {
            let column = ParsedColumn {
                max_length: Some(10),
                decimal_len: Some((10, 2)),
                ..typed(col_type, None)
            };
            assert_eq!(
                bare(&column),
                format!("ColumnDef::new(Alias::new(\"title\")).{method}")
            );
        }
    }

    // A column that enters an enum, or leaves it, keeps what it requires and
    // its default, on every engine.
    #[test]
    fn a_column_enters_an_enum_and_leaves_it_with_the_rest_of_its_definition() {
        let text = with_default(Some("\"Roman\""));
        let genre = ParsedColumn {
            enum_name: Some("Genre".into()),
            enum_string_values: vec!["Roman".into()],
            ..with_default(Some("\"Roman\""))
        };
        for (from, to, target) in [(&text, &genre, "Genre"), (&genre, &text, "text")] {
            let written = write("books", from, to);
            let (was, is) = (bare(from), definition(to));
            assert_eq!(
                changes(&written),
                [
                    format!("{was}.default(Option::<String>::None))"),
                    format!(
                        r#"{is}.using(Expr::col(Alias::new("title")).cast_as(Alias::new("{target}"))))"#
                    ),
                    r#"ColumnDef::new(Alias::new("title")).not_null().default("Roman"))"#
                        .to_string(),
                    format!(r#"{is}.not_null().default("Roman"))"#),
                ],
                "{written}"
            );
            assert!(
                written.contains(&format!(
                    r#"vec![{is}.not_null().default("Roman").to_owned()]"#
                )),
                "{written}"
            );
        }
    }

    // An older snapshot names the type of an enum column otherwise: the
    // column is still of its enum, and nothing is cast.
    #[test]
    fn an_enum_column_is_not_of_another_type_for_its_snapshot() {
        let genre = |col_type| ParsedColumn {
            col_type,
            enum_name: Some("genre".into()),
            enum_string_values: vec!["Roman".into()],
            ..sample_column("genre")
        };
        let written = write(
            "books",
            &genre(ColumnType::Enum),
            &genre(ColumnType::String),
        );
        assert_eq!(changes(&written).len(), 1, "{written}");
        assert!(!written.contains(".using("), "{written}");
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
