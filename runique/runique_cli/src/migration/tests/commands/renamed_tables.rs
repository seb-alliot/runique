//! A table renamed with `changed_from`.
use std::{fs, path::Path};

use super::{
    super::*,
    dropped_models::{kind_of, run_order},
    plan_helpers::{built, files_of, schema},
    test_engines::{TestEngine, nothing_applied, run_on},
    waiting_replaced::{applied, assert_needs_force, everything, generated, project},
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        builder_data::read::collect_data::snapshots::*,
        tests::{alter_file, compare_renamed},
        types::ParsedFk,
    },
};

pub(super) const OWNER: &str =
    r#"model! { Owner, table: "owner", pk: id => i32, { name: text [required], } }"#;
const SHOP: &str = r#"model! { Shop, table: "shop", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
// The same model once its table is called `bakery`.
pub(super) const BAKERY: &str = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
// The new table name without saying where it comes from.
const BAKERY_UNDECLARED: &str = r#"model! { Shop, table: "bakery", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
const PRODUCT: &str = r#"model! { Product, table: "product", pk: id => i32, { label: text [required], shop_id: int [required] },
    relations: { belongs_to: shop via shop_id [cascade] } }"#;

/// A project whose `owner`, `shop` and `product` tables are applied.
pub(super) fn shop_project(dir: &TempDir, engine: &TestEngine) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/owner.rs"), OWNER).unwrap();
    fs::write(format!("{entities}/shop.rs"), SHOP).unwrap();
    fs::write(format!("{entities}/product.rs"), PRODUCT).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    (entities, path)
}

/// The generated migration of `path` whose file name ends with `suffix`.
pub(super) fn generated_file(path: &str, suffix: &str) -> String {
    generated(path)
        .into_iter()
        .find(|(name, _)| name.ends_with(suffix))
        .unwrap_or_else(|| panic!("no `{suffix}` in {:?}", generated(path)))
        .1
}

pub(super) fn up_and_down(content: &str) -> (&str, &str) {
    content.split_once("async fn down").expect("a `down`")
}

// The rename is one alteration of the table under its new name, without
// `--force`: the table is renamed, nothing is dropped, nothing is created.
fn a_renamed_table_is_one_alteration_and_loses_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    let before = generated(&path).len();

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    // `bakery` itself, and `product`, whose key points to it.
    assert_eq!(files.len(), before + 2, "{files:?}");
    assert!(
        !files
            .iter()
            .any(|(name, _)| name.contains("_drop_") || name.ends_with("_create_bakery_table.rs")),
        "{files:?}"
    );
    let alter = generated_file(&path, "_rename_bakery_table.rs");
    assert!(has_marker(&alter, WAIT_MIGRATION));
    assert_eq!(renamed_table(&alter), Some("shop"));
    let (up, down) = up_and_down(&alter);
    assert!(
        up.contains(r#".table(Alias::new("shop"), Alias::new("bakery"))"#),
        "{up}"
    );
    assert!(
        down.contains(r#".table(Alias::new("bakery"), Alias::new("shop"))"#),
        "{down}"
    );
    assert!(!alter.contains("drop_table") && !alter.contains("create_table"));
    assert!(!alter.contains("drop_column") && !alter.contains("add_column"));
}
on_every_engine!(a_renamed_table_is_one_alteration_and_loses_nothing);

// The indexes and keys named after the former table take the new name, in
// `up`, and their former one back in `down`. Nothing asks the engine whether
// it can change keys: SQLite renames a table with its keys.
fn the_indexes_and_keys_of_a_renamed_table_take_its_name(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let alter = generated_file(&path, "_rename_bakery_table.rs");
    let (up, down) = up_and_down(&alter);
    // The index of the model, and the one of its key.
    for index in ["city", "owner_id"] {
        let (old, new) = (format!("idx_shop_{index}"), format!("idx_bakery_{index}"));
        let created = up
            .find(&format!(r#".name("{new}")"#))
            .expect("created in up");
        let dropped = up
            .find(&format!(
                r#"runtime::drop_index(manager, "bakery", "{old}")"#
            ))
            .expect("dropped in up");
        assert!(created < dropped, "the new index before the old one goes");
        assert!(down.contains(&format!(r#".name("{old}")"#)), "{down}");
        assert!(
            down.contains(&format!(
                r#"runtime::drop_index(manager, "bakery", "{new}")"#
            )),
            "{down}"
        );
    }
    // Every index statement runs on the table as it is called at that moment.
    assert!(!up.contains(r#".table(Alias::new("shop"))"#), "{up}");
    assert!(!down.contains(r#".table(Alias::new("shop"))"#), "{down}");

    let renamed_key = |body: &str, from: &str, to: &str| {
        body.contains(&format!(
            "rename_foreign_key(\n            manager,\n            \"bakery\",\n            \"{from}\",\n            ForeignKey::create()\n                .name(\"{to}\")"
        ))
    };
    assert!(
        renamed_key(up, "shop_owner_id_owner_fkey", "bakery_owner_id_owner_fkey"),
        "{up}"
    );
    assert!(
        renamed_key(
            down,
            "bakery_owner_id_owner_fkey",
            "shop_owner_id_owner_fkey"
        ),
        "{down}"
    );
    for other_key in ["remove_foreign_key", "add_foreign_key"] {
        assert!(!alter.contains(other_key), "{alter}");
    }

    // In `up` the table is renamed first, in `down` last.
    let rename_up = up.find("rename_table").unwrap();
    assert!(rename_up < up.find("create_index").unwrap());
    assert!(rename_up < up.find("rename_foreign_key").unwrap());
    let rename_down = down.find("rename_table").unwrap();
    assert!(rename_down > down.rfind("drop_index").unwrap());
    assert!(rename_down > down.rfind("rename_foreign_key").unwrap());
}
on_every_engine!(the_indexes_and_keys_of_a_renamed_table_take_its_name);

// A table that points to the renamed one: its key is renamed too, by its own
// migration, which runs after the rename and names the table as it is then.
fn the_key_of_a_table_pointing_to_a_renamed_one_follows(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let product = generated_file(&path, "_alter_product_table.rs");
    assert_eq!(renamed_table(&product), None);
    let (up, down) = up_and_down(&product);
    assert!(up.contains(r#""product_shop_id_shop_fkey","#), "{up}");
    assert!(
        up.contains(r#".name("product_shop_id_bakery_fkey")"#),
        "{up}"
    );
    assert!(
        up.contains(r#".to(Alias::new("bakery"), Alias::new("id"))"#),
        "{up}"
    );
    assert!(down.contains(r#""product_shop_id_bakery_fkey","#), "{down}");
    assert!(
        down.contains(r#".name("product_shop_id_shop_fkey")"#),
        "{down}"
    );
    // Undone before the table takes its former name back.
    assert!(
        down.contains(r#".to(Alias::new("bakery"), Alias::new("id"))"#),
        "{down}"
    );
    assert!(!product.contains("rename_table"), "{product}");
    // Its own index doesn't hold the renamed table's name: left alone.
    assert!(!product.contains("create_index") && !product.contains("drop_index"));

    let order = run_order(&path);
    let at = |kind: &str| order.iter().position(|m| m.ends_with(kind)).unwrap();
    assert!(
        at("_rename_bakery_table") < at("_alter_product_table"),
        "{order:?}"
    );
}
on_every_engine!(the_key_of_a_table_pointing_to_a_renamed_one_follows);

// Applied: the snapshot is under the new name, none is left under the former
// one, and the declaration left in the model does nothing any more.
fn an_applied_rename_moves_the_snapshot_and_is_not_generated_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    // Run again before applying: nothing rewritten.
    let waiting = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), waiting);
    assert!(Path::new(&snapshot_file_path(&path, "shop")).exists());

    applied(&entities, &path, engine);
    assert!(!Path::new(&snapshot_file_path(&path, "shop")).exists());
    assert!(Path::new(&snapshot_file_path(&path, "bakery")).exists());
    let product = fs::read_to_string(snapshot_file_path(&path, "product")).unwrap();
    assert!(product.contains(r#"Alias::new("bakery")"#), "{product}");
    assert!(!product.contains(r#"Alias::new("shop")"#), "{product}");

    let settled = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(an_applied_rename_moves_the_snapshot_and_is_not_generated_again);

const LEFT: &str =
    r#"model! { Left, table: "left_side", pk: id => i32, { weight: int [required] } }"#;
const RIGHT: &str =
    r#"model! { Right, table: "right_side", pk: id => i32, { label: text [required] } }"#;

// Two tables exchange their names: once applied, each snapshot is the one of
// the table that has the name now, and nothing is found again.
fn tables_that_exchange_their_names_are_recorded_under_the_new_ones(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/left.rs"), LEFT).unwrap();
    fs::write(format!("{entities}/right.rs"), RIGHT).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    let exchanged = |model: &str, from: &str, to: &str| {
        model.replace(
            &format!(r#"table: "{from}""#),
            &format!(r#"table: "{to}", changed_from: "{from}""#),
        )
    };
    fs::write(
        format!("{entities}/left.rs"),
        exchanged(LEFT, "left_side", "right_side"),
    )
    .unwrap();
    fs::write(
        format!("{entities}/right.rs"),
        exchanged(RIGHT, "right_side", "left_side"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    for (table, column) in [("right_side", "weight"), ("left_side", "label")] {
        let columns = parse_create_file(&snapshot_file_path(&path, table))
            .unwrap()
            .columns;
        assert_eq!(columns.len(), 1, "{table}");
        assert_eq!(columns[0].name, column, "{table}");
    }
    let settled = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(tables_that_exchange_their_names_are_recorded_under_the_new_ones);

// Without the declaration the same change is a table dropped and another
// created: blocked without `--force`, and nothing is written.
fn a_table_name_changed_without_saying_so_is_a_drop_and_a_creation(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    let before = everything(&dir);

    fs::write(format!("{entities}/shop.rs"), BAKERY_UNDECLARED).unwrap();
    // The list (`shop: DROP TABLE`) goes to the console.
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_needs_force(&error);

    let after: Vec<_> = everything(&dir)
        .into_iter()
        .filter(|(file, _)| !file.ends_with("shop.rs"))
        .collect();
    let before: Vec<_> = before
        .into_iter()
        .filter(|(file, _)| !file.ends_with("shop.rs"))
        .collect();
    assert_eq!(after, before);
}
on_every_engine!(a_table_name_changed_without_saying_so_is_a_drop_and_a_creation);

// A rename and a real change in the same run: the rename first, with every
// other rename of the run, then the change under the table's new name.
fn a_table_renamed_and_changed_has_a_file_for_each(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(
        format!("{entities}/shop.rs"),
        BAKERY.replace(
            "city: text [required],",
            "city: text [required], phone: text [nullable],",
        ),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let renaming = generated_file(&path, "_rename_bakery_table.rs");
    assert!(!renaming.contains("add_column"), "{renaming}");
    let alter = generated_file(&path, "_alter_bakery_table.rs");
    let (up, _) = up_and_down(&alter);
    assert!(up.contains(r#"Alias::new("phone")"#), "{up}");
    assert!(!up.contains("rename_table"), "{up}");
    let order = run_order(&path);
    let at = |kind: &str| order.iter().position(|m| m.ends_with(kind)).unwrap();
    assert!(
        at("_rename_bakery_table") < at("_alter_bakery_table"),
        "{order:?}"
    );
    assert!(
        !generated(&path)
            .iter()
            .any(|(name, _)| name.ends_with("_alter_shop_table.rs"))
    );
}
on_every_engine!(a_table_renamed_and_changed_has_a_file_for_each);

pub(super) const BOOK_GENRES: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genres: checkbox [enum(Genre)] } }"#;

/// A project whose `books` and `books_genres` tables are applied, then the
/// model replaced by `model` and the command run again.
fn renamed_list(dir: &TempDir, model: &str, engine: &TestEngine) -> String {
    nothing_applied(engine);
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/book.rs"), BOOK_GENRES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/book.rs"), model).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    path
}

// The table of a list field is named after its model's table and after the
// field: it follows the rename of either, and of both at once.
fn a_list_table_follows_its_model_and_its_field(engine: &TestEngine) {
    for (model, table) in [
        (
            BOOK_GENRES.replace(
                r#"table: "books""#,
                r#"table: "library", changed_from: "books""#,
            ),
            "library_genres",
        ),
        (
            BOOK_GENRES.replace(
                "genres: checkbox [enum(Genre)]",
                r#"styles: checkbox [enum(Genre), changed_from: "genres"]"#,
            ),
            "books_styles",
        ),
        (
            BOOK_GENRES
                .replace(
                    r#"table: "books""#,
                    r#"table: "library", changed_from: "books""#,
                )
                .replace(
                    "genres: checkbox [enum(Genre)]",
                    r#"styles: checkbox [enum(Genre), changed_from: "genres"]"#,
                ),
            "library_styles",
        ),
    ] {
        let dir = TempDir::new();
        let path = renamed_list(&dir, &model, engine);

        let list = generated_file(&path, &format!("_rename_{table}_table.rs"));
        assert_eq!(renamed_table(&list), Some("books_genres"), "{table}");
        let (up, _) = up_and_down(&list);
        assert!(
            up.contains(&format!(
                r#".table(Alias::new("books_genres"), Alias::new("{table}"))"#
            )),
            "{up}"
        );
        assert!(
            up.contains(&format!(r#".name("{table}_owner_id_value_uniq")"#)),
            "{up}"
        );
        assert!(
            up.contains(r#""books_genres_owner_id_value_uniq")"#),
            "{up}"
        );
        assert!(!list.contains("drop_table") && !list.contains("create_table"));
        let files = generated(&path);
        assert!(
            !files.iter().any(|(name, _)| name.contains("_drop_")),
            "{files:?}"
        );
    }
}
on_every_engine!(a_list_table_follows_its_model_and_its_field);

// A list field renamed without saying so: its table is dropped and another
// created, blocked without `--force`.
fn a_list_field_renamed_without_saying_so_is_a_drop(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOK_GENRES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);

    fs::write(
        format!("{entities}/book.rs"),
        BOOK_GENRES.replace("genres: checkbox", "styles: checkbox"),
    )
    .unwrap();
    let before = generated(&path);

    // The list (`books_genres: DROP TABLE`) goes to the console.
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(generated(&path), before);

    // Forced: the former table is dropped, the new one created.
    run_on(&entities, &path, true, engine).unwrap();
    let files = generated(&path);
    assert!(
        files
            .iter()
            .any(|(name, _)| name.ends_with("_drop_books_genres_table.rs")),
        "{files:?}"
    );
    assert!(
        files
            .iter()
            .any(|(name, _)| name.ends_with("_create_books_styles_table.rs")),
        "{files:?}"
    );
}
on_every_engine!(a_list_field_renamed_without_saying_so_is_a_drop);

// A declared rename holds only while the former name has a snapshot and no
// model, and the new name has no snapshot.
#[test]
fn a_declared_rename_holds_against_the_snapshots() {
    let declared = [NameChange {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];
    let held = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];
    let holds = |snapshots: &[&str], schemas: &[ParsedSchema], paused: &[String]| {
        let snapshots: Vec<ParsedSchema> = snapshots.iter().map(|t| schema(t, &[])).collect();
        RenameFound::collect_tables(&declared, schemas, paused, &snapshots).tables()
    };

    assert_eq!(holds(&["shop"], &[schema("bakery", &[])], &[]), held);
    // Applied already: the snapshot is under the new name.
    assert!(holds(&["bakery"], &[schema("bakery", &[])], &[]).is_empty());
    assert!(holds(&["shop", "bakery"], &[schema("bakery", &[])], &[]).is_empty());
    // Never migrated under the former name.
    assert!(holds(&[], &[schema("bakery", &[])], &[]).is_empty());
    // The former name still has a model, managed or paused.
    assert!(
        holds(
            &["shop"],
            &[schema("bakery", &[]), schema("shop", &[])],
            &[]
        )
        .is_empty()
    );
    assert!(holds(&["shop"], &[schema("bakery", &[])], &["shop".to_string()]).is_empty());
}

// Two tables can't both come from one: the error names the three.
#[test]
fn two_tables_changed_from_one_are_refused() {
    let declared = [
        NameChange {
            from: "shop".to_string(),
            to: "bakery".to_string(),
        },
        NameChange {
            from: "shop".to_string(),
            to: "pastry".to_string(),
        },
    ];

    let error = RenameFound::collect_tables(
        &declared,
        &[schema("bakery", &[]), schema("pastry", &[])],
        &[],
        &[schema("shop", &[])],
    )
    .treat()
    .validate()
    .unwrap_err()
    .to_string();

    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
            &["shop", "bakery", "pastry"]
        )
    );
}

pub(super) fn named_index(
    name: &str,
    columns: &[&str],
    unique: bool,
) -> crate::migration::types::ParsedIndex {
    crate::migration::types::ParsedIndex {
        name: name.to_string(),
        columns: columns.iter().map(|c| (*c).to_string()).collect(),
        unique,
        ..crate::migration::types::ParsedIndex::default()
    }
}

// What a rename explains leaves the diff: the snapshot of the former name,
// brought in line, shows no change.
#[test]
fn a_rename_alone_leaves_the_diff_empty() {
    let previous = ParsedSchema {
        indexes: vec![
            named_index("idx_shop_title", &["title"], false),
            named_index("shop_title_uniq", &["title"], true),
        ],
        ..schema("shop", &["owner", "shop"])
    };
    let current = ParsedSchema {
        indexes: vec![
            named_index("idx_bakery_title", &["title"], false),
            named_index("bakery_title_uniq", &["title"], true),
        ],
        ..schema("bakery", &["owner"])
    };
    // The key a table has to itself points to its new name.
    let current = ParsedSchema {
        foreign_keys: vec![
            current.foreign_keys[0].clone(),
            ParsedFk {
                from_column: "shop_id".into(),
                to_table: "bakery".into(),
                ..current.foreign_keys[0].clone()
            },
        ],
        ..current
    };
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert_eq!(diff.rename.tables(), renames);
    let renamed_keys = diff.rename.keys();
    let keys: Vec<(&str, &str, &str, &str)> = renamed_keys
        .iter()
        .map(|k| {
            (
                k.key.old_name.as_str(),
                k.key.old_target.as_str(),
                k.key.key.to_table.as_str(),
                k.key.target_at_run.as_str(),
            )
        })
        .collect();
    assert_eq!(
        keys,
        [
            ("shop_owner_id_owner_fkey", "owner", "owner", "owner"),
            ("shop_shop_id_shop_fkey", "shop", "bakery", "bakery")
        ]
    );
    let renamed_indexes = diff.rename.indexes();
    let indexes: Vec<(&str, &str)> = renamed_indexes
        .iter()
        .map(|renamed| (renamed.from.name.as_str(), renamed.to.name.as_str()))
        .collect();
    assert_eq!(
        indexes,
        [
            ("idx_shop_title", "idx_bakery_title"),
            ("shop_title_uniq", "bakery_title_uniq")
        ]
    );
    assert!(diff.create.0.is_empty() && diff.update.0.is_empty() && diff.delete.0.is_empty());
    // Not empty as a whole: the rename is a change.
    assert!(!diff.is_empty());
}

// A table that isn't renamed: only its keys to a renamed table follow, its
// indexes and its other keys are left to the diff.
#[test]
fn a_table_that_keeps_its_name_only_renames_its_keys_to_a_renamed_one() {
    let previous = ParsedSchema {
        indexes: vec![named_index("idx_product_old", &["title"], false)],
        ..schema("product", &["shop", "owner"])
    };
    let current = ParsedSchema {
        indexes: vec![named_index("idx_product_new", &["title"], false)],
        foreign_keys: vec![
            ParsedFk {
                from_column: "shop_id".into(),
                to_table: "bakery".into(),
                to_column: "id".into(),
                more_columns: Vec::new(),
                on_delete: crate::migration::FkAction::Cascade,
                on_update: crate::migration::FkAction::NoAction,
                name: None,
            },
            schema("product", &["owner"]).foreign_keys[0].clone(),
        ],
        ..schema("product", &[])
    };
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert!(diff.rename.tables().is_empty());
    let renamed_keys = diff.rename.keys();
    assert_eq!(renamed_keys.len(), 1);
    assert_eq!(
        (
            renamed_keys[0].key.old_name.as_str(),
            renamed_keys[0].key.old_target.as_str(),
            renamed_keys[0].key.key.from_column.as_str()
        ),
        ("product_shop_id_shop_fkey", "shop", "shop_id")
    );
    assert!(diff.rename.indexes().is_empty());
    assert!(diff.create.keys().is_empty() && diff.delete.keys().is_empty());
    assert_eq!(diff.delete.indexes().len(), 1);
    assert_eq!(diff.create.indexes().len(), 1);

    // Without any rename nothing follows.
    let untouched = schema("product", &["owner"]);
    let same = schema("product", &["owner"]);
    assert!(compare_renamed(&untouched, &same, &[]).is_empty());
    assert!(compare_renamed(&untouched, &same, &renames).is_empty());
}

// A key that changed otherwise is not a renamed key: the diff removes it
// under its old name and adds it under the new one. An index whose columns
// or uniqueness changed is not a renamed index either.
#[test]
fn a_key_or_an_index_that_really_changed_is_left_to_the_diff() {
    let previous = ParsedSchema {
        indexes: vec![
            named_index("idx_shop_title", &["title"], false),
            named_index("idx_shop_owner_id", &["owner_id"], false),
        ],
        ..schema("shop", &["owner"])
    };
    let mut current = ParsedSchema {
        indexes: vec![
            named_index("idx_bakery_title", &["title"], true),
            named_index("idx_bakery_owner_id", &["owner_id", "title"], false),
        ],
        ..schema("bakery", &["owner"])
    };
    current.foreign_keys[0].on_delete = crate::migration::FkAction::SetNull;
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert_eq!(diff.rename.tables(), renames);
    assert!(diff.rename.keys().is_empty());
    assert!(diff.rename.indexes().is_empty());
    assert_eq!((diff.delete.keys().len(), diff.create.keys().len()), (1, 1));
    assert_eq!(
        (diff.delete.indexes().len(), diff.create.indexes().len()),
        (2, 2)
    );

    // In the file, the key that goes still has the name of the former table.
    let alter = alter_file("bakery", &diff);
    let (up, down) = up_and_down(&alter);
    assert!(up.contains(r#".name("shop_owner_id_owner_fkey")"#), "{up}");
    assert!(
        up.contains(r#".name("bakery_owner_id_owner_fkey")"#),
        "{up}"
    );
    assert!(
        down.contains(r#".name("shop_owner_id_owner_fkey")"#),
        "{down}"
    );
    assert!(
        down.contains(r#".name("bakery_owner_id_owner_fkey")"#),
        "{down}"
    );
}

fn rename_of(from: &str, to: &str) -> RenameTable {
    RenameTable {
        from: from.to_string(),
        to: to.to_string(),
    }
}

// A renamed key, and one that goes, name their target as it is called when
// their migration runs: by its former name while it isn't renamed yet.
#[test]
fn a_key_names_its_target_as_it_is_at_that_moment() {
    let renames = [rename_of("a_old", "a"), rename_of("b_old", "b")];
    // A schema as its snapshot has it: `a` and `b` under their former names,
    // the columns under the ones they keep.
    let named_before = |mut schema: ParsedSchema| {
        let former = |name: &str| {
            renames
                .iter()
                .find(|rename| rename.to == name)
                .map_or(name.to_string(), |rename| rename.from.clone())
        };
        schema.table_name = former(&schema.table_name);
        for key in &mut schema.foreign_keys {
            key.to_table = former(&key.to_table);
        }
        schema
    };
    let state = ReadState {
        models: vec![
            schema("a", &["b", "c"]),
            schema("b", &["a"]),
            schema("z", &["a"]),
        ],
        snapshots: vec![
            named_before(schema("a", &["b", "c"])),
            named_before(schema("b", &["a"])),
            named_before(schema("z", &["a", "b"])),
        ],
        renames: renames
            .iter()
            .map(|rename| NameChange {
                from: rename.from.clone(),
                to: rename.to.clone(),
            })
            .collect(),
        ..ReadState::default()
    };
    let files = files_of(&state, EnumStorage::Text).unwrap();
    let names: Vec<&str> = files.iter().map(|(module, _)| kind_of(module)).collect();
    assert_eq!(names, ["rename_a_table", "rename_b_table", "alter_z_table"]);
    let points_to = |file: usize, target: &str| {
        files[file]
            .1
            .contains(&format!(r#".to(Alias::new("{target}")"#))
    };
    assert!(points_to(0, "b_old") && points_to(0, "c") && !points_to(0, "b"));
    assert!(points_to(1, "a") && !points_to(1, "a_old"));
    assert!(points_to(2, "a") && points_to(2, "b") && !points_to(2, "b_old"));
}

// Renamed tables run before the tables created and the other alterations.
#[test]
fn renamed_tables_run_first() {
    let sorted = SortOrder {
        renamed: vec![rename_of("r_old", "r"), rename_of("z_old", "z")],
        created: vec![CreateTable {
            table: schema("a", &[]),
        }],
        existing: vec!["m".to_string()],
        ..SortOrder::default()
    };
    let plan = built(&Diff::default(), &sorted, "m", &[]);
    let order: Vec<&str> = plan
        .lib_modules
        .iter()
        .map(|module| migration_target(module).unwrap().1)
        .collect();
    assert_eq!(order, ["r", "z", "a", "m"]);
    // The file of a renamed table says the name it had, under the tag.
    assert!(
        plan.files[0].1.starts_with(&format!(
            "{WAIT_MIGRATION}\n{FROM_MIGRATION}none\n{RENAMED_TABLE}r_old\n"
        )),
        "{}",
        plan.files[0].1
    );
}

// The marker of a renamed table: read wherever it is, and only when what
// follows is a plain table name, which becomes a file path.
#[test]
fn the_former_name_of_a_renamed_table_is_read_from_its_migration() {
    assert_eq!(
        renamed_table("// runique: waiting migrate up\n// runique: renamed table shop\nuse x;"),
        Some("shop")
    );
    assert_eq!(
        renamed_table("  // runique: renamed table shop_2  \n"),
        Some("shop_2")
    );
    assert_eq!(renamed_table("use x;\n// runique: from none\n"), None);
    for bad in ["../shop", "shop/x", "shop.rs", "", "a b"] {
        assert_eq!(
            renamed_table(&format!("{RENAMED_TABLE}{bad}\n")),
            None,
            "{bad:?}"
        );
    }
}

// The names a rename gives are checked like the others.
#[test]
fn a_rename_giving_a_name_too_long_is_reported() {
    use crate::migration::builder_data::rename::validate::name_too_long::long_names;
    let long = "t".repeat(40);
    let short = RenameFound(vec![renamed_key("bakery", "shop", "owner")]);
    assert!(long_names(short.0.iter()).is_empty());
    assert!(short.treat().validate().is_ok());

    let key_too_long = RenameFound(vec![renamed_key(&long, "shop", &long)]);
    assert_eq!(long_names(key_too_long.0.iter()).len(), 1);
    assert_eq!(
        key_too_long.treat().validate().unwrap_err().to_string(),
        t(runique_i18n::keys::cli::makemigrations::error::LONG_IDENTIFIER_RENAME_REQUIRED)
    );

    let index_too_long = RenameFound(vec![Rename::Index(RenameIndex {
        table: "bakery".into(),
        from: named_index("idx_shop_title", &["title"], false),
        to: named_index(&"i".repeat(64), &["title"], false),
    })]);
    assert_eq!(long_names(index_too_long.0.iter()).len(), 1);
    assert!(index_too_long.treat().validate().is_err());
}

/// The key of `table` to `target` that changes its name: `table` was named
/// `from`.
fn renamed_key(table: &str, from: &str, target: &str) -> Rename {
    let key = schema(table, &[target]).foreign_keys.remove(0);
    Rename::Key(RenameKey {
        table: table.to_string(),
        key: crate::migration::types::RenamedKey {
            old_name: format!("{from}_owner_id_{target}_fkey"),
            name: format!("{table}_owner_id_{target}_fkey"),
            old_target: key.to_table.clone(),
            target_at_run: key.to_table.clone(),
            key,
        },
    })
}

// 63 characters is the last length accepted for the name of a renamed key.
#[test]
fn a_renamed_key_name_is_accepted_up_to_63_characters() {
    use crate::migration::builder_data::rename::validate::name_too_long::long_names;
    // `{table}_{from}_{to}_fkey`, the key being `owner_id` to `owner`.
    let around = "owner_id".len() + "owner".len() + "__".len() + "_fkey".len();

    let at_limit = renamed_key(&"t".repeat(63 - around), "shop", "owner");
    assert!(long_names([at_limit].iter()).is_empty());

    let one_over = renamed_key(&"t".repeat(64 - around), "shop", "owner");
    assert_eq!(long_names([one_over].iter()).len(), 1);
}
