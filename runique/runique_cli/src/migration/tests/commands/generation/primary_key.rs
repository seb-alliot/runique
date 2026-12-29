//! The key of a table.
use super::super::*;

const THING: &str =
    r#"model! { Thing, table: "thing", pk: id => KEY, { label: text [required], } }"#;

// The key follows the model: what it says (`i64`, `uuid`), or the feature of
// the project when it says `Pk`; only an integer key counts up by itself.
fn the_key_of_a_table_follows_the_model_and_the_project(engine: &TestEngine) {
    let counting = ".not_null().auto_increment().primary_key())";
    let plain = ".not_null().primary_key())";
    let cases: [(&str, &[&str], String); 7] = [
        ("Pk", &[], format!("integer(){counting}")),
        ("i32", &[], format!("integer(){counting}")),
        ("i64", &[], format!("big_integer(){counting}")),
        ("uuid", &[], format!("uuid(){plain}")),
        ("Pk", &["big-pk"], format!("big_integer(){counting}")),
        ("Pk", &["pk-uuid"], format!("uuid(){plain}")),
        ("i32", &["big-pk"], format!("integer(){counting}")),
    ];
    for (key, features, definition) in cases {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/thing.rs"), THING.replace("KEY", key)).unwrap();
        run_with(&entities, &path, false, engine, features).unwrap();

        let file = migration(&path, "create_thing_table");
        let line =
            format!(r#"                    .col(ColumnDef::new(Alias::new("id")).{definition}"#);
        assert!(
            file.contains(&format!("{line}\n")),
            "{key} {features:?}: {file}"
        );
        assert_eq!(
            file.matches("auto_increment").count(),
            usize::from(!definition.starts_with("uuid"))
        );
    }
}
on_every_engine!(the_key_of_a_table_follows_the_model_and_the_project);
