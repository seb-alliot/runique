//! Indexes and keys.
use super::{
    super::*,
    changed_column::altered,
    statement_steps::{applied_models, both, steps, write_and_run, written},
};

const POSTS_PLAIN: &str = r#"model! { Post, table: "posts", pk: id => i32, { title: text [required], author_id: int [required], } }"#;

fn posts_with(meta: &str, relations: &str) -> String {
    format!(
        r#"model! {{ Post, table: "posts", pk: id => i32, {{ title: text [required], author_id: int [required], }}{relations}{meta} }}"#
    )
}

/// An index of `posts`, as the file writes it.
fn index_statement(name: &str, columns: &[&str], unique: bool) -> String {
    let columns: String = columns
        .iter()
        .map(|column| format!("                    .col(Alias::new(\"{column}\"))\n"))
        .collect();
    let unique = if unique {
        "                    .unique()\n"
    } else {
        ""
    };
    format!(
        "                Index::create()\n                    .name(\"{name}\")\n                    .table(Alias::new(\"posts\"))\n{columns}{unique}                    .to_owned(),\n"
    )
}

// An index created is dropped by its way back, and one dropped is created
// again with its columns and its uniqueness. The name tells the columns.
fn an_index_is_created_and_dropped_with_its_way_back(engine: &TestEngine) {
    let simple = posts_with(", meta: { indexes: [(title)] }", "");
    let pair = posts_with(", meta: { indexes: [(title, author_id)] }", "");
    let unique = posts_with(", meta: { unique_together: [(title, author_id)] }", "");
    let cases = [
        (&simple, "idx_posts_title", vec!["title"], false),
        (
            &pair,
            "idx_posts_title_author_id",
            vec!["title", "author_id"],
            false,
        ),
        (
            &unique,
            "posts_title_author_id_uniq",
            vec!["title", "author_id"],
            true,
        ),
    ];
    for (model, name, columns, is_unique) in cases {
        let statement = index_statement(name, &columns, is_unique);
        let create = [format!("add index {name}")];
        let drop = [format!("drop index {name}")];

        let (up, down) = altered("posts", POSTS_PLAIN, model, false, engine);
        assert!(up.contains(&statement), "{statement} in {up}");
        assert_eq!((steps(&up), steps(&down)), (create.to_vec(), drop.to_vec()));
        assert!(
            down.contains(&format!(
                "runtime::drop_index(manager, \"posts\", \"{name}\")"
            )),
            "{down}"
        );
        assert_eq!(up.contains(".unique()"), is_unique);

        let (up, down) = altered("posts", model, POSTS_PLAIN, false, engine);
        assert_eq!((steps(&up), steps(&down)), (drop.to_vec(), create.to_vec()));
        assert!(down.contains(&statement), "{statement} in {down}");
    }
}
on_every_engine!(an_index_is_created_and_dropped_with_its_way_back);

// A name given by the model says nothing of the columns nor the uniqueness:
// a change of either under the same name drops the index and creates it again.
fn an_index_redefined_under_its_given_name_is_created_again(engine: &TestEngine) {
    let one = posts_with(r#", meta: { indexes: [(title) as "posts_key"] }"#, "");
    let two = posts_with(
        r#", meta: { indexes: [(title, author_id) as "posts_key"] }"#,
        "",
    );
    let unique = posts_with(
        r#", meta: { unique_together: [(title) as "posts_key"] }"#,
        "",
    );
    let again = ["drop index posts_key", "add index posts_key"];
    let first = index_statement("posts_key", &["title"], false);
    for (after, columns, is_unique) in [
        (&two, vec!["title", "author_id"], false),
        (&unique, vec!["title"], true),
    ] {
        let (up, down) = altered("posts", &one, after, false, engine);
        assert_eq!(
            (steps(&up), steps(&down)),
            (
                again.map(String::from).to_vec(),
                again.map(String::from).to_vec()
            )
        );
        let now = index_statement("posts_key", &columns, is_unique);
        assert!(up.contains(&now), "{now} in {up}");
        assert!(down.contains(&first), "{first} in {down}");
    }
}
on_every_engine!(an_index_redefined_under_its_given_name_is_created_again);

// A name given to an index that had the built one only renames it.
fn an_index_given_a_name_is_renamed(engine: &TestEngine) {
    let built = posts_with(", meta: { indexes: [(title)] }", "");
    let given = posts_with(r#", meta: { indexes: [(title) as "posts_by_title"] }"#, "");
    let (up, _) = altered("posts", &built, &given, false, engine);
    assert!(
        up.contains(&index_statement("posts_by_title", &["title"], false)),
        "{up}"
    );
    assert!(
        up.contains("runtime::drop_index(manager, \"posts\", \"idx_posts_title\")"),
        "{up}"
    );
}
on_every_engine!(an_index_given_a_name_is_renamed);

// A key dropped goes before its own index, and comes back after it.
fn a_key_dropped_is_added_again_by_its_way_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let with_key = posts_with(
        "",
        r#", relations: { belongs_to: users via author_id [set_default, restrict] }"#,
    );
    let (entities, path) = applied_models(&dir, &[("users", USERS), ("post", &with_key)], engine);
    write_and_run(&entities, &path, &[("post", POSTS_PLAIN)], true, engine);

    let alter = migration(&path, "alter_posts_table");
    let (up, down) = up_and_down(&alter);
    assert_eq!(
        steps(up),
        [
            "drop key posts_author_id_users_fkey",
            "drop index idx_posts_author_id"
        ]
    );
    assert_eq!(
        steps(down),
        [
            "add index idx_posts_author_id",
            "add key posts_author_id_users_fkey"
        ]
    );
    assert!(
        up.contains(r#".name("posts_author_id_users_fkey")"#),
        "{up}"
    );
    assert!(
        down.contains("                .on_delete(ForeignKeyAction::SetDefault)\n                .on_update(ForeignKeyAction::Restrict)\n"),
        "{down}"
    );
}
on_every_engine!(a_key_dropped_is_added_again_by_its_way_back);

// The name given to a key is the one the database gets, whatever the length
// of the built one; the snapshot keeps it, so the next run has nothing to do.
fn a_key_is_created_under_the_name_it_is_given(engine: &TestEngine) {
    let dir = TempDir::new();
    // The built name of the key is too long, the one of its index just fits.
    let table = "t".repeat(49);
    let named = format!(
        r#"model! {{ Post, table: "{table}", pk: id => i32, {{ author_id: int [required] }}, relations: {{ belongs_to: users via author_id [cascade] as "posts_authorId_fkey" }} }}"#
    );
    let models = [("users", USERS), ("post", named.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    let create = migration(&path, &format!("create_{table}_table"));
    assert!(
        create.contains(r#".name("posts_authorId_fkey")"#),
        "{create}"
    );
    assert!(!create.contains("_users_fkey"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);
}
on_every_engine!(a_key_is_created_under_the_name_it_is_given);

// Giving a key a name, changing it or taking it back renames the key, both
// ways, and needs no `--force`.
fn a_key_given_another_name_is_renamed(engine: &TestEngine) {
    let built = "posts_author_id_users_fkey";
    let model = |name: &str| {
        posts_with(
            "",
            &format!(", relations: {{ belongs_to: users via author_id [cascade]{name} }}"),
        )
    };
    for (before, after, old, new) in [
        ("", r#" as "by_author""#, built, "by_author"),
        (
            r#" as "by_author""#,
            r#" as "by_writer""#,
            "by_author",
            "by_writer",
        ),
        (r#" as "by_author""#, "", "by_author", built),
    ] {
        let dir = TempDir::new();
        let (entities, path) =
            applied_models(&dir, &[("users", USERS), ("post", &model(before))], engine);
        write_and_run(&entities, &path, &[("post", &model(after))], false, engine);
        let (up, down) = both(&migration(&path, "alter_posts_table"));
        assert_eq!(up, [format!("rename key {old} {new}")]);
        assert_eq!(down, [format!("rename key {new} {old}")]);
    }
}
on_every_engine!(a_key_given_another_name_is_renamed);

// A given name holds no table name: renaming the table leaves it alone.
fn a_named_key_keeps_its_name_when_its_table_is_renamed(engine: &TestEngine) {
    let dir = TempDir::new();
    let model = |table: &str| {
        format!(
            r#"model! {{ Post, table: {table}, pk: id => i32, {{ author_id: int [required] }}, relations: {{ belongs_to: users via author_id [cascade] as "by_author" }} }}"#
        )
    };
    let (entities, path) = applied_models(
        &dir,
        &[("users", USERS), ("post", &model(r#""posts""#))],
        engine,
    );
    let renamed = model(r#""articles", changed_from: "posts""#);
    write_and_run(&entities, &path, &[("post", &renamed)], false, engine);
    let (up, _) = both(&migration(&path, "rename_articles_table"));
    assert_eq!(up[0], "rename table posts articles");
    assert!(up.iter().all(|step| !step.contains("key")), "{up:?}");
}
on_every_engine!(a_named_key_keeps_its_name_when_its_table_is_renamed);
