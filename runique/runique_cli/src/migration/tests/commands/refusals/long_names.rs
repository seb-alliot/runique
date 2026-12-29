//! Names too long for the database.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;

/// A model whose key to `owner` is named `{table}_owner_id_owner_fkey`.
fn child_of_owner(table: &str) -> String {
    format!(
        r#"model! {{ Child, table: "{table}", pk: id => i32, {{ owner_id: int [nullable] }},
    relations: {{ belongs_to: owner via owner_id [set_null] }} }}"#
    )
}

/// A model whose index is named `idx_{table}_city`.
fn indexed(table: &str) -> String {
    format!(
        r#"model! {{ Shelf, table: "{table}", pk: id => i32, {{ city: text [required] }},
    meta: {{ indexes: [(city)] }} }}"#
    )
}

// 63 characters pass, 64 don't, whichever engine the project runs on, and
// `--force` doesn't lift it: nothing is written.
fn a_name_of_64_characters_is_refused_and_one_of_63_is_not(engine: &TestEngine) {
    let key_table = |len: usize| "t".repeat(len - "_owner_id_owner_fkey".len());
    let index_table = |len: usize| "t".repeat(len - "idx__city".len());
    // A table, and the entity files that declare it, as (name, source).
    type Declared = (String, Vec<(String, String)>);
    let cases: [(&str, &dyn Fn(usize) -> Declared); 2] = [
        ("key", &|len| {
            let table = key_table(len);
            (
                table.clone(),
                vec![
                    ("owner.rs".into(), OWNER.into()),
                    ("child.rs".into(), child_of_owner(&table)),
                ],
            )
        }),
        ("index", &|len| {
            let table = index_table(len);
            (table.clone(), vec![("shelf.rs".into(), indexed(&table))])
        }),
    ];

    for (what, build) in cases {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        let (_, refused) = build(64);
        for (name, source) in &refused {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        // The empty `snapshots` folder is made before any check: files only.
        let before = everything(&dir);

        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                t(key::LONG_IDENTIFIER_RENAME_REQUIRED),
                "{what}, force: {force}"
            );
            assert_eq!(everything(&dir), before, "{what}, force: {force}");
        }

        let (_, accepted) = build(63);
        for (name, source) in &accepted {
            fs::write(format!("{entities}/{name}"), source).unwrap();
        }
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path).len(), accepted.len(), "{what}");
    }
}
on_every_engine!(a_name_of_64_characters_is_refused_and_one_of_63_is_not);

// The lines told for each name that is added: the name, its length, the limit,
// and what to shorten. A key or an index that is dropped is never refused for
// its name.
#[test]
fn the_names_too_long_are_listed_with_their_length() {
    let tail = "_owner_id_owner_fkey";
    let at_limit = "t".repeat(63 - tail.len());
    let over = "t".repeat(64 - tail.len());
    use crate::migration::builder_data::create::validate::name_too_long::long_names;
    let owner_key = |table: &str| schema(table, &["owner"]).foreign_keys.remove(0);
    let key_created = |table: &str| {
        Create::Key(CreateKey {
            table: table.to_string(),
            key: owner_key(table),
        })
    };
    assert!(long_names([key_created(&at_limit)].iter()).is_empty());
    let name = format!("{over}{tail}");
    assert_eq!(
        long_names([key_created(&over)].iter()),
        [tf(
            key::KEY_NAME_TOO_LONG,
            &[name.as_str(), "64", "63", "owner_id"]
        )]
    );
    // The variant `delete` has no such validation.
    let key_dropped = DeleteFound(vec![Delete::Key(DeleteKey {
        table: over.clone(),
        key: owner_key(&over),
        named_for: over.clone(),
        target_at_run: "owner".to_string(),
    })]);
    assert_eq!(
        key_dropped.treat().validate().unwrap().apply().keys().len(),
        1
    );

    let index_created = |name: &str| {
        Create::Index(CreateIndex {
            table: "t".to_string(),
            index: named_index(name, &["city"], false),
        })
    };
    let (short, long) = ("i".repeat(63), "i".repeat(64));
    assert!(long_names([index_created(&short)].iter()).is_empty());
    assert_eq!(
        long_names([index_created(&long)].iter()),
        [tf(key::INDEX_NAME_TOO_LONG, &[long.as_str(), "64", "63"])]
    );
    let index_dropped = DeleteFound(vec![Delete::Index(DeleteIndex {
        table: "t".to_string(),
        index: named_index(&long, &["city"], false),
    })]);
    assert_eq!(
        index_dropped
            .treat()
            .validate()
            .unwrap()
            .apply()
            .indexes()
            .len(),
        1
    );

    // Every couple is looked at, and the keys of a table that is created
    // come before its indexes.
    let both = Create::Table(CreateTable {
        table: ParsedSchema {
            indexes: vec![named_index(&long, &["city"], false)],
            ..schema(&over, &["owner"])
        },
    });
    let lines = long_names([key_created(&at_limit), both, index_created(&long)].iter());
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].contains(&over), "{lines:?}");
    assert!(lines[1].contains(&long), "{lines:?}");
}
