//! The destructive changes: one line each, refused until `--force`.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;

/// A destructive change: the models before and after (file name, source), the
/// table it happens to, and the line it is reported by.
struct Case {
    what: &'static str,
    before: Vec<(&'static str, String)>,
    after: Vec<(&'static str, String)>,
    table: &'static str,
    line: String,
}

fn item(body: &str) -> String {
    format!(r#"model! {{ Item, table: "items", pk: id => i32, {body} }}"#)
}

fn destructive_cases() -> Vec<Case> {
    let alone = |body: &str| vec![("item.rs", item(body))];
    let with_categories = |menu: &str| {
        vec![
            ("categorie.rs", CATEGORIES.to_string()),
            ("menu.rs", menu.to_string()),
        ]
    };
    let kind = "enums: { Kind: [A, B] }, { kind: choice [enum(Kind), required] }";
    let default_length = t(runique_i18n::keys::cli::makemigrations::label::DEFAULT_LENGTH);
    vec![
        Case {
            what: "a dropped column",
            before: alone("{ name: text [required], note: text [nullable] }"),
            after: alone("{ name: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_DROP_COLUMN, &["items", "note"]),
        },
        Case {
            what: "a changed type",
            before: alone("{ qty: text [required] }"),
            after: alone("{ qty: int [required] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_CHANGE_TYPE,
                &["items", "qty", "String", "Integer"],
            ),
        },
        Case {
            what: "a column leaving its enum",
            before: alone(kind),
            after: alone("{ kind: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_LEAVE_ENUM, &["items", "kind", "String"]),
        },
        Case {
            what: "a column entering an enum",
            before: alone("{ kind: text [required] }"),
            after: alone(kind),
            table: "items",
            line: tf(key::DESTRUCTIVE_ENTER_ENUM, &["items", "kind", "String"]),
        },
        Case {
            what: "a column made required",
            before: alone("{ name: text [required], note: text [nullable] }"),
            after: alone("{ name: text [required], note: text [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_MAKE_REQUIRED, &["items", "note"]),
        },
        Case {
            what: "a required column added without a default",
            before: alone("{ name: text [required] }"),
            after: alone("{ name: text [required], pages: int [required] }"),
            table: "items",
            line: tf(key::DESTRUCTIVE_ADD_REQUIRED, &["items", "pages"]),
        },
        Case {
            what: "a length narrowed",
            before: alone("{ name: text [required, max_length: 100] }"),
            after: alone("{ name: text [required, max_length: 50] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_LENGTH,
                &["items", "name", "100", "50"],
            ),
        },
        Case {
            what: "a default length given a limit",
            before: alone("{ name: text [required] }"),
            after: alone("{ name: text [required, max_length: 50] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_LENGTH,
                &["items", "name", default_length.as_ref(), "50"],
            ),
        },
        Case {
            what: "a decimal narrowed",
            before: alone("{ price: decimal [required, max_digits: 10, decimal_places: 2] }"),
            after: alone("{ price: decimal [required, max_digits: 10, decimal_places: 1] }"),
            table: "items",
            line: tf(
                key::DESTRUCTIVE_NARROW_DECIMAL,
                &["items", "price", "(10, 2)", "(10, 1)"],
            ),
        },
        Case {
            what: "a dropped key",
            before: with_categories(MENUS_IN_CATEGORY),
            after: with_categories(MENUS_ALONE),
            table: "menus",
            line: tf(
                key::DESTRUCTIVE_DROP_KEY,
                &["menus", "categorie_id", "categories"],
            ),
        },
        Case {
            what: "a cascade key added",
            before: with_categories(MENUS_ALONE),
            after: with_categories(&MENUS_IN_CATEGORY.replace("[set_null]", "[cascade]")),
            table: "menus",
            line: tf(
                key::DESTRUCTIVE_ADD_CASCADE_KEY,
                &["menus", "categorie_id", "categories"],
            ),
        },
    ]
}

// A missing length or precision is shown as the default one, on either side.
#[test]
fn a_narrowing_with_no_limit_names_the_default() {
    use crate::migration::DestructiveItem;
    let default = t(runique_i18n::keys::cli::makemigrations::label::DEFAULT_LENGTH);
    let line = |item: DestructiveItem| item.to_string();
    assert_eq!(
        line(DestructiveItem::NarrowLength {
            table: "items".into(),
            column: "name".into(),
            from: Some(300),
            to: None,
        }),
        tf(
            key::DESTRUCTIVE_NARROW_LENGTH,
            &["items", "name", "300", default.as_ref()]
        )
    );
    assert_eq!(
        line(DestructiveItem::NarrowDecimal {
            table: "items".into(),
            column: "price".into(),
            from: None,
            to: Some((10, 2)),
        }),
        tf(
            key::DESTRUCTIVE_NARROW_DECIMAL,
            &["items", "price", default.as_ref(), "(10, 2)"]
        )
    );
    assert_eq!(
        line(DestructiveItem::NarrowDecimal {
            table: "items".into(),
            column: "price".into(),
            from: Some((10, 2)),
            to: None,
        }),
        tf(
            key::DESTRUCTIVE_NARROW_DECIMAL,
            &["items", "price", "(10, 2)", default.as_ref()]
        )
    );
}

fn schemas_of(models: &[(&str, String)]) -> Vec<ParsedSchema> {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (name, source) in models {
        fs::write(format!("{entities}/{name}"), source).unwrap();
    }
    scan_models(&entities).unwrap().schemas
}

// Each case is reported by its own line, and by it alone: no other kind of
// line comes with it.
#[test]
fn each_destructive_change_is_reported_by_its_own_line() {
    for case in destructive_cases() {
        let find = |schemas: Vec<ParsedSchema>| {
            schemas
                .into_iter()
                .find(|s| s.table_name == case.table)
                .unwrap_or_else(|| panic!("{}: no `{}`", case.what, case.table))
        };
        let (before, after) = (
            find(schemas_of(&case.before)),
            find(schemas_of(&case.after)),
        );
        assert_eq!(
            crate::migration::tests::destructive_lines(&compare(&before, &after)),
            [case.line],
            "{}",
            case.what
        );
    }

    // A table dropped, found by its name alone.
    assert_eq!(
        crate::migration::DestructiveItem::DropTable {
            table: "items".into()
        }
        .to_string(),
        tf(key::DESTRUCTIVE_DROP_TABLE, &["items"])
    );
}

// The whole command, on every engine: without `--force` the run is refused
// with the same message whatever the change, and the project is as it was; with
// it, the migration is written.
fn every_destructive_change_is_refused_without_force_and_written_with_it(engine: &TestEngine) {
    for case in destructive_cases() {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        for (name, source) in &case.before {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        run_on(&entities, &path, false, engine).unwrap();
        applied(&entities, &path, engine);
        for (name, source) in &case.after {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        let before = everything(&dir);
        let modules = lib_modules(&path).unwrap().len();

        let error = run_on(&entities, &path, false, engine).unwrap_err();
        assert_eq!(
            error.to_string(),
            t(key::DESTRUCTIVE_REQUIRE_FORCE),
            "{}",
            case.what
        );
        assert_eq!(everything(&dir), before, "{}", case.what);

        run_on(&entities, &path, true, engine).unwrap();
        assert!(
            lib_modules(&path).unwrap().len() > modules,
            "{}: nothing written with --force",
            case.what
        );
    }
}
on_every_engine!(every_destructive_change_is_refused_without_force_and_written_with_it);

// A change that is not destructive is never refused: the pendant of the above.
fn a_harmless_change_needs_no_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(a_harmless_change_needs_no_force);
