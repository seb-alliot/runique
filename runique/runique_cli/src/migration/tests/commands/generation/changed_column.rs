//! A column that changes.
use super::{
    super::*,
    statement_steps::{applied_models, steps, strings, write_and_run},
};

/// `before` migrated and applied, then `after`: the alteration of `table`.
pub(super) fn altered(
    table: &str,
    before: &str,
    after: &str,
    force: bool,
    engine: &TestEngine,
) -> (String, String) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("model", before)], engine);
    write_and_run(&entities, &path, &[("model", after)], force, engine);
    let alter = migration(&path, &format!("alter_{table}_table"));
    let (up, down) = up_and_down(&alter);
    (up.to_string(), down.to_string())
}

pub(super) const SQLITE_CANNOT_MODIFY: &str =
    "if manager.get_connection().get_database_backend() != sea_orm::DbBackend::Sqlite {";

// What changes in a column's definition is one `modify_column`, written with
// the whole new definition; `down` gives the old one back. SQLite cannot alter
// a column: the statement is written, guarded, and the file says so.
fn a_redefined_column_is_written_with_its_new_definition_and_its_old_one_back(engine: &TestEngine) {
    let prices = r#"model! { Item, table: "items", pk: id => i32, { price: decimal [required, max_digits: 10, decimal_places: 2], } }"#;
    let unique = USERS.replace("email: text [required]", "email: text [required, unique]");
    let cases: [(&str, String, String, &str, &str, &str); 7] = [
        (
            "users",
            USERS.to_string(),
            USERS.replace(
                "username: text [required]",
                "username: text [required, max_length: 30]",
            ),
            "username",
            "string_len(30).not_null()",
            "string().not_null()",
        ),
        (
            "users",
            USERS.to_string(),
            USERS.replace("email: text [required]", "email: text [nullable]"),
            "email",
            "string().null()",
            "string().not_null()",
        ),
        (
            "users",
            USERS.replace("email: text [required]", "email: text [nullable]"),
            USERS.to_string(),
            "email",
            "string().not_null()",
            "string().null()",
        ),
        (
            "users",
            USERS.to_string(),
            unique.clone(),
            "email",
            "string().not_null().unique_key()",
            "string().not_null()",
        ),
        (
            "users",
            unique,
            USERS.to_string(),
            "email",
            "string().not_null()",
            "string().not_null().unique_key()",
        ),
        (
            "items",
            prices.to_string(),
            prices.replace(
                "max_digits: 10, decimal_places: 2",
                "max_digits: 12, decimal_places: 3",
            ),
            "price",
            "decimal_len(12, 3).not_null()",
            "decimal_len(10, 2).not_null()",
        ),
        (
            "users",
            USERS.replace(
                "username: text [required]",
                "username: text [required, max_length: 30]",
            ),
            USERS.to_string(),
            "username",
            "string().not_null()",
            "string_len(30).not_null()",
        ),
    ];
    for (table, before, after, column, now, was) in cases {
        let (up, down) = altered(table, &before, &after, true, engine);
        let statement = |definition: &str| {
            format!(".modify_column(ColumnDef::new(Alias::new(\"{column}\")).{definition})")
        };
        assert!(up.contains(&statement(now)), "{now}: {up}");
        assert!(down.contains(&statement(was)), "{was}: {down}");
        // A uniqueness lost is dropped apart, before the column is redefined.
        let expected = |from: &str, to: &str| {
            let lost = from.contains(".unique_key()") && !to.contains(".unique_key()");
            lost.then(|| format!("drop unique {column}"))
                .into_iter()
                .chain([format!("modify column {column}")])
                .collect::<Vec<_>>()
        };
        assert_eq!(steps(&up), expected(was, now), "{up}");
        // Required again: its empty rows are filled first.
        let required_again = now.contains(".null()") && !was.contains(".null()");
        let back: Vec<String> = required_again
            .then(|| format!("fill empty {table} {column}"))
            .into_iter()
            .chain(expected(now, was))
            .collect();
        assert_eq!(steps(&down), back, "{down}");
        for body in [&up, &down] {
            assert!(body.contains(SQLITE_CANNOT_MODIFY), "{body}");
            assert!(
                body.contains("runique_cli::migration::runtime::rebuild_table("),
                "{body}"
            );
        }
    }
}
on_every_engine!(a_redefined_column_is_written_with_its_new_definition_and_its_old_one_back);

// A column added, dropped or renamed is the statement of that action alone.
// The way back of a dropped column brings its whole definition back; required
// without a default, it is filled before it is required.
fn a_column_added_dropped_or_renamed_is_one_statement_and_its_inverse(engine: &TestEngine) {
    let renamed = USERS.replace(
        "email: text [required]",
        r#"contact: text [required, changed_from: "email"]"#,
    );
    let dropped = USERS.replace("email: text [required], ", "");
    let mut cases = vec![
        (
            USERS.to_string(),
            USERS_BIO.to_string(),
            strings(&["add column bio"]),
            strings(&["drop column bio"]),
            r#".add_column(ColumnDef::new(Alias::new("bio")).string().null())"#,
            r#"runtime::drop_column(manager, "users", "bio")"#,
        ),
        (
            USERS.to_string(),
            dropped.clone(),
            strings(&["drop column email"]),
            strings(&[
                "add column email",
                "fill empty users email",
                "modify column email",
            ]),
            r#"runtime::drop_column(manager, "users", "email")"#,
            r#".add_column(ColumnDef::new(Alias::new("email")).string().null())"#,
        ),
        (
            USERS.to_string(),
            renamed,
            strings(&["rename column email contact"]),
            strings(&["rename column contact email"]),
            r#".rename_column(Alias::new("email"), Alias::new("contact"))"#,
            r#".rename_column(Alias::new("contact"), Alias::new("email"))"#,
        ),
    ];
    // A column that is dropped and defined as it was: its way back is its
    // whole definition.
    cases.push((
        USERS.replace("email: text [required]", "email: text [required, max_length: 90, unique, default: \"a@b\"]"),
        dropped,
        strings(&["drop column email"]),
        // SQLite, which refuses the uniqueness there, has its own.
        strings(&["add column email", "add column email"]),
        r#"runtime::drop_column(manager, "users", "email")"#,
        r#".add_column(ColumnDef::new(Alias::new("email")).string_len(90).not_null().unique_key().default("a@b"))"#,
    ));
    for (before, after, up_steps, down_steps, up_text, down_text) in cases {
        let (up, down) = altered("users", &before, &after, true, engine);
        assert_eq!(steps(&up), up_steps, "{up}");
        assert_eq!(steps(&down), down_steps, "{down}");
        assert!(up.contains(up_text), "{up_text} in {up}");
        assert!(down.contains(down_text), "{down_text} in {down}");
    }
}
on_every_engine!(a_column_added_dropped_or_renamed_is_one_statement_and_its_inverse);

// A column whose type changes is cast under PostgreSQL, the rest of it set
// after, taken whole under MySQL and rebuilt under SQLite; its way back is
// the same, the other way.
fn a_type_change_is_migrated_both_ways(engine: &TestEngine) {
    let before = r#"model! { Item, table: "items", pk: id => i32, { n: int [required], } }"#;
    let (up, down) = altered(
        "items",
        before,
        &before.replace("int [", "bigint ["),
        true,
        engine,
    );
    for (body, former, method, name) in [
        (&up, "integer()", "big_integer()", "bigint"),
        (&down, "big_integer()", "integer()", "integer"),
    ] {
        assert_eq!(steps(body), ["modify column n"; 4], "{body}");
        for written in [
            format!(
                r#".modify_column(ColumnDef::new(Alias::new("n")).{former}.default(Option::<String>::None))"#
            ),
            format!(
                r#".modify_column(ColumnDef::new(Alias::new("n")).{method}.using(Expr::col(Alias::new("n")).cast_as(Alias::new("{name}"))))"#
            ),
            r#".modify_column(ColumnDef::new(Alias::new("n")).not_null())"#.to_string(),
            format!(r#".modify_column(ColumnDef::new(Alias::new("n")).{method}.not_null())"#),
            format!(r#"vec![ColumnDef::new(Alias::new("n")).{method}.not_null().to_owned()]"#),
        ] {
            assert!(body.contains(&written), "{written} in {body}");
        }
        assert!(!body.contains("WARNING"), "{body}");
    }
}
on_every_engine!(a_type_change_is_migrated_both_ways);
