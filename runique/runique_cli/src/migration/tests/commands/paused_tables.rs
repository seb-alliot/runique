//! `managed: false`: a table set aside.
use std::{fs, path::Path};

use super::{
    super::*,
    plan_helpers::schema,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{POSTS, USERS, USERS_BIO, applied, everything, generated, project},
};
use crate::{atomic::tests::TempDir, migration::data::table};

pub(super) const USERS_PAUSED: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], }, meta: { managed: false } }"#;
const USERS_BIO_PAUSED: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], bio: text [nullable], }, meta: { managed: false } }"#;

// A model is managed unless its `meta` says `managed: false`: no `meta`, a
// `meta` without the key and `managed: true` all leave it managed.
#[test]
fn a_model_is_managed_unless_its_meta_says_otherwise() {
    let managed = |source: &str| {
        crate::migration::parse_model_from_source(source)
            .unwrap()
            .unwrap()
            .managed
    };
    assert!(managed(USERS));
    assert!(managed(
        r#"model! { User, table: "users", pk: id => i32, { username: text [required] }, meta: { ordering: [username] } }"#
    ));
    assert!(managed(
        r#"model! { User, table: "users", pk: id => i32, { username: text [required] }, meta: { managed: true } }"#
    ));
    assert!(!managed(USERS_PAUSED));
}

// A paused table is the only one a snapshot without a schema keeps: it is
// not dropped, the other tables without a model still are.
#[test]
fn a_paused_table_is_not_to_drop() {
    let snapshots = || vec![schema("plats", &[]), schema("menus", &[])];
    let names = |dropped: Vec<DeleteTable>| -> Vec<String> {
        dropped.into_iter().map(|d| d.table.table_name).collect()
    };

    assert_eq!(
        names(table::delete::find(
            snapshots(),
            &[],
            &["menus".to_string()]
        )),
        ["plats"]
    );
    assert_eq!(
        names(table::delete::find(
            snapshots(),
            &[],
            &["other".to_string()]
        )),
        ["menus", "plats"]
    );
}

// The scan sets a paused model aside by its table; the others are returned
// as before.
#[test]
fn the_scan_sets_a_paused_model_aside() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    let tables: Vec<&str> = schemas.iter().map(|s| s.table_name.as_str()).collect();
    assert_eq!(tables, ["posts"]);
    assert_eq!(paused, ["users"]);
    let scanned = scan_entities(&entities).unwrap();
    assert_eq!(scanned.len(), 1);
    assert_eq!(scanned[0].table_name, "posts");
}

// Without a paused model the list is empty.
#[test]
fn the_scan_of_managed_models_pauses_nothing() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert_eq!(schemas.len(), 1);
    assert!(paused.is_empty());
}

// A key to a paused model still finds its real table and primary key.
#[test]
fn a_key_to_a_paused_model_is_still_resolved() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(
        format!("{entities}/shelf.rs"),
        r#"model! { Shelf, table: "library_shelves", pk: code => i32, { label: text [required] }, meta: { managed: false } }"#,
    )
    .unwrap();
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "library_books", pk: id => i32, { shelf_code: int [required] },
            relations: { belongs_to: shelf via shelf_code [cascade] } }"#,
    )
    .unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert_eq!(paused, ["library_shelves"]);
    assert_eq!(schemas.len(), 1);
    let fk = &schemas[0].foreign_keys[0];
    assert_eq!(
        (fk.to_table.as_str(), fk.to_column.as_str()),
        ("library_shelves", "code")
    );
}

// A model put in a sub-folder is organised, not taken away: it is read, at
// any depth, and a key from another folder finds its real table and primary
// key, by the name of its file.
#[test]
fn the_models_of_the_sub_folders_are_read_and_their_keys_resolved() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::create_dir_all(format!("{entities}/users")).unwrap();
    fs::create_dir_all(format!("{entities}/blog/drafts")).unwrap();
    fs::write(format!("{entities}/blog/mod.rs"), "pub mod post;").unwrap();
    fs::write(
        format!("{entities}/users/author.rs"),
        r#"model! { Author, table: "authors", pk: code => i32, { name: text [required] } }"#,
    )
    .unwrap();
    fs::write(
        format!("{entities}/blog/post.rs"),
        r#"model! { Post, table: "posts", pk: id => i32, { author_code: int [required] },
            relations: { belongs_to: author via author_code [cascade] } }"#,
    )
    .unwrap();
    fs::write(
        format!("{entities}/blog/drafts/draft.rs"),
        r#"model! { Draft, table: "drafts", pk: id => i32, { title: text [required] } }"#,
    )
    .unwrap();

    let ScannedEntities { schemas, .. } = scan_models(&entities).unwrap();

    let mut tables: Vec<&str> = schemas.iter().map(|s| s.table_name.as_str()).collect();
    tables.sort();
    assert_eq!(tables, ["authors", "drafts", "posts"]);
    let posts = schemas.iter().find(|s| s.table_name == "posts").unwrap();
    let fk = &posts.foreign_keys[0];
    assert_eq!(
        (fk.to_table.as_str(), fk.to_column.as_str()),
        ("authors", "code")
    );
}

// Two model files of one name in two sub-folders are refused, both named:
// a `belongs_to` couldn't tell which one it names.
#[test]
fn two_model_files_of_one_name_in_two_sub_folders_are_refused() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (folder, table) in [("blog", "blog_posts"), ("forum", "forum_posts")] {
        fs::create_dir_all(format!("{entities}/{folder}")).unwrap();
        fs::write(
            format!("{entities}/{folder}/post.rs"),
            format!(r#"model! {{ Post, table: "{table}", pk: id => i32, {{ title: text [required] }} }}"#),
        )
        .unwrap();
    }

    let error = scan_models(&entities).err().unwrap().to_string();

    let file = |folder: &str| {
        format!(
            "  {}",
            Path::new(&entities).join(folder).join("post.rs").display()
        )
    };
    let listed = format!("{}\n{}", file("blog"), file("forum"));
    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::makemigrations::error::ENTITY_FILE_TWICE,
            &["post", listed.as_str()]
        )
    );
}

// The run declares the files of the sub-folders in the `mod.rs` of the
// entities folder, by their path: what the developer wrote is kept, a `mod`
// whose file is gone is taken away.
fn the_run_declares_the_files_of_the_sub_folders(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::create_dir_all(format!("{entities}/users")).unwrap();
    fs::create_dir_all(format!("{entities}/blog")).unwrap();
    fs::write(
        format!("{entities}/users/author.rs"),
        r#"model! { Author, table: "authors", pk: code => i32, { name: text [required] } }"#,
    )
    .unwrap();
    fs::write(
        format!("{entities}/blog/post.rs"),
        r#"model! { Post, table: "posts", pk: id => i32, { author_code: int [required] },
            relations: { belongs_to: author via author_code [cascade] } }"#,
    )
    .unwrap();
    let mod_file = format!("{entities}/mod.rs");
    fs::write(&mod_file, "//! The entities.\npub mod gone;\n").unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        fs::read_to_string(&mod_file).unwrap(),
        "//! The entities.\n\
         #[path = \"blog/post.rs\"]\n\
         pub mod post;\n\
         #[path = \"users/author.rs\"]\n\
         pub mod author;\n"
    );
}
on_every_engine!(the_run_declares_the_files_of_the_sub_folders);

// A file that declares no model is a module of the entities folder too: one
// of the name of a model file, in another folder, is refused with it.
#[test]
fn a_file_without_a_model_of_the_name_of_a_model_file_is_refused() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::create_dir_all(format!("{entities}/blog")).unwrap();
    fs::write(
        format!("{entities}/post.rs"),
        r#"model! { Post, table: "posts", pk: id => i32, { title: text [required] } }"#,
    )
    .unwrap();
    fs::write(format!("{entities}/blog/post.rs"), "pub fn helper() {}").unwrap();

    let error = scan_models(&entities).err().unwrap().to_string();

    let listed = format!(
        "  {}
  {}",
        Path::new(&entities).join("blog").join("post.rs").display(),
        Path::new(&entities).join("post.rs").display()
    );
    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::makemigrations::error::ENTITY_FILE_TWICE,
            &["post", listed.as_str()]
        )
    );
}

// The tables of a paused model's list fields are paused with it.
#[test]
fn the_list_tables_of_a_paused_model_are_paused_with_it() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
            { title: text [required], genres: checkbox [enum(Genre)] }, meta: { managed: false } }"#,
    )
    .unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert!(schemas.is_empty(), "{schemas:?}");
    assert_eq!(paused, ["books", "books_genres"]);
}

// One model, one table: a second model for the same table is refused, whether
// the paused one is read first, read last, or both are paused.
fn two_models_for_one_table_are_refused_even_when_one_is_paused(engine: &TestEngine) {
    const OTHER: &str =
        r#"model! { Member, table: "users", pk: id => i32, { name: text [required] } }"#;
    const OTHER_PAUSED: &str = r#"model! { Member, table: "users", pk: id => i32, { name: text [required] }, meta: { managed: false } }"#;

    for (user, member) in [
        (USERS_PAUSED, OTHER),
        (USERS, OTHER_PAUSED),
        (USERS_PAUSED, OTHER_PAUSED),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), user).unwrap();
        fs::write(format!("{entities}/member.rs"), member).unwrap();

        let duplicate = tf(
            runique_i18n::keys::cli::makemigrations::error::DUPLICATE_TABLE,
            &["users"],
        );
        let err = scan_models(&entities).err().expect("two `users`");
        assert_eq!(err.to_string(), duplicate);
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(error.to_string(), duplicate);
        assert!(generated(&path).is_empty());
    }
}
on_every_engine!(two_models_for_one_table_are_refused_even_when_one_is_paused);

// A new model that is paused: no migration, with or without `--force`, and
// the managed model next to it is migrated as usual.
fn nothing_is_generated_for_a_paused_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();

    run_on(&entities, &path, false, engine).unwrap();
    assert!(generated(&path).is_empty());
    run_on(&entities, &path, true, engine).unwrap();
    assert!(generated(&path).is_empty());

    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_posts_table.rs"), "{files:?}");
}
on_every_engine!(nothing_is_generated_for_a_paused_model);

// A migrated table whose model is paused: not dropped, even with `--force`,
// and a change to the model generates nothing. Its snapshot stays as it was.
fn a_migrated_table_put_on_pause_is_neither_dropped_nor_altered(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    // Everything but the models, which the test rewrites itself.
    let migration_side = || -> Vec<(String, String)> {
        everything(&dir)
            .into_iter()
            .filter(|(file, _)| !file.starts_with("entities"))
            .collect()
    };
    let before = migration_side();
    assert!(before.iter().any(|(file, _)| file.contains("snapshots")));

    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(migration_side(), before);

    fs::write(format!("{entities}/user.rs"), USERS_BIO_PAUSED).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(migration_side(), before);
}
on_every_engine!(a_migrated_table_put_on_pause_is_neither_dropped_nor_altered);

// The pause is lifted: the difference between the snapshot and the model
// comes out as an alteration, as for any table.
fn a_table_taken_off_pause_is_migrated_from_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_BIO_PAUSED).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 2, "{files:?}");
    let alter = files
        .iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .expect("an alteration");
    assert!(alter.1.contains("bio"), "{}", alter.1);
}
on_every_engine!(a_table_taken_off_pause_is_migrated_from_its_snapshot);
