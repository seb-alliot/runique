//! The question asked for each table a run would change for good.
use std::fs;

use sea_orm::ConnectionTrait;

use super::{
    super::*,
    database_first::metadata_with,
    dropped_models::{CATEGORIES, MENUS_ALONE, MENUS_IN_CATEGORY},
    enum_migrations::{BOOKS, books_applied, migration, migration_names},
    removed_extend_block::PROFILE_BIO,
    renamed_tables::shop_project,
    test_engines::{TestEngine, block_on, nothing_applied, paths, run_on},
    waiting_replaced::{
        POSTS, USERS, USERS_BIO, USERS_NO_EMAIL, applied, assert_needs_force, generated, project,
    },
};
use crate::{
    atomic::tests::TempDir,
    master::{BuilderMaster, Command},
    migration::utils::treat::destructive::validate::Answer,
};

/// `makemigrations` with a console that answers `answer` about each table;
/// with the tables it was asked about, in order.
fn run_asking(
    entities: &str,
    path: &str,
    engine: &TestEngine,
    answer: impl Fn(&str) -> Answer + Send + Sync + 'static,
) -> (Result<()>, Vec<String>) {
    use std::sync::{Arc, Mutex};

    use crate::migration::utils::treat::destructive::validate::Console;
    let url = engine.url.clone();
    let metadata = metadata_with(engine.features);
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&asked);
    let console = Console::Ask(Box::new(move |table: &str, _: &[DestructiveItem]| {
        seen.lock().unwrap().push(table.to_string());
        answer(table)
    }));
    let done = block_on(
        BuilderMaster::new()
            .env(move |key: &str| (key == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .console(console)
            .execute(
                Command::MakeMigrations { force: false },
                Some(paths(entities, path)),
            ),
    );
    let asked = asked.lock().unwrap().clone();
    (done, asked)
}

/// [`run_asking`], with a console that lets through the tables of `yes` and
/// refuses any other.
fn run_answering(
    entities: &str,
    path: &str,
    engine: &TestEngine,
    yes: &[&str],
) -> (Result<()>, Vec<String>) {
    let yes: Vec<String> = yes.iter().map(|table| table.to_string()).collect();
    run_asking(entities, path, engine, move |table| {
        yes.iter().any(|known| known == table).into()
    })
}

/// [`run_asking`], with a console that gives `values` (column, value as
/// typed) to the new required columns of every table.
fn run_giving(
    entities: &str,
    path: &str,
    engine: &TestEngine,
    values: &[(&str, &str)],
) -> (Result<()>, Vec<String>) {
    let values: Vec<(String, String)> = values
        .iter()
        .map(|(column, value)| (column.to_string(), value.to_string()))
        .collect();
    run_asking(entities, path, engine, move |_| {
        Answer::LetThrough(values.clone())
    })
}

/// `users` and `posts` applied, then `users` loses `email` and `posts` goes.
fn users_and_posts_lose_data(dir: &TempDir, engine: &TestEngine) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    (entities, path)
}

// One question per table, in the order their files run (a table that stays
// before a table dropped); the table refused gets no file, the other goes
// on. Its changes are still there on the next run.
fn a_refused_table_is_set_aside_and_the_others_go_on(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_and_posts_lose_data(&dir, engine);
    let before = generated(&path);

    let (done, asked) = run_answering(&entities, &path, engine, &["posts"]);
    done.unwrap();

    assert_eq!(asked, ["users", "posts"]);
    let new: Vec<String> = generated(&path)
        .into_iter()
        .filter(|file| !before.contains(file))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(new[0].ends_with("_drop_posts_table.rs"), "{new:?}");

    applied(&entities, &path, engine);
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
}
on_every_engine!(a_refused_table_is_set_aside_and_the_others_go_on);

// Every table refused: nothing to migrate, no file written.
fn every_table_refused_writes_no_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_and_posts_lose_data(&dir, engine);
    let before = generated(&path);

    let (done, asked) = run_answering(&entities, &path, engine, &[]);
    done.unwrap();

    assert_eq!(asked, ["users", "posts"]);
    assert_eq!(generated(&path), before);
}
on_every_engine!(every_table_refused_writes_no_migration);

// Every table let through: the same files as with `--force`.
fn every_table_let_through_is_migrated(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_and_posts_lose_data(&dir, engine);
    let before = generated(&path);

    let (done, asked) = run_answering(&entities, &path, engine, &["users", "posts"]);
    done.unwrap();

    assert_eq!(asked, ["users", "posts"]);
    let new: Vec<String> = generated(&path)
        .into_iter()
        .filter(|file| !before.contains(file))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(new.len(), 2, "{new:?}");
}
on_every_engine!(every_table_let_through_is_migrated);

/// `Policier` merged into `Roman`, and nothing else.
fn policier_merged() -> String {
    let merged = BOOKS.replace("[Roman, Policier]", r#"[Roman [changed_from: "Policier"]]"#);
    assert_ne!(merged, BOOKS);
    merged
}

// A merge loses what tells the rows apart: without `--force` and without a
// console, the run stops and nothing is written.
fn a_merged_value_needs_force_or_an_answer(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/book.rs"), policier_merged()).unwrap();
    let before = generated(&path);

    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(generated(&path), before);

    let (done, asked) = run_answering(&entities, &path, engine, &["books"]);
    done.unwrap();
    // Once for the enum, though `books_genres` uses it too.
    assert_eq!(asked, ["books"]);
    assert_eq!(migration_names(&path).last().unwrap(), "alter_genre_enum");
}
on_every_engine!(a_merged_value_needs_force_or_an_answer);

// The merge refused: every table that uses the enum is set aside, without
// another question, and the migrations are worked out again: what the other
// tables change is written. The merge is asked again on the next run.
fn a_refused_merge_sets_the_tables_of_the_enum_aside(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let book = policier_merged().replace(
        "{ title: text [required],",
        "{ title: text [required], summary: text [nullable],",
    );
    assert!(book.contains("summary"));
    fs::write(format!("{entities}/book.rs"), &book).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    let before = migration_names(&path).len();

    let (done, asked) = run_answering(&entities, &path, engine, &[]);
    done.unwrap();

    assert_eq!(asked, ["books"]);
    assert_eq!(
        migration_names(&path)[before..],
        ["alter_users_table".to_string()]
    );
    applied(&entities, &path, engine);
    assert!(
        fs::read_to_string(format!("{entities}/book.rs"))
            .unwrap()
            .contains(r#"changed_from: "Policier""#),
        "the declaration waits for the merge"
    );
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
}
on_every_engine!(a_refused_merge_sets_the_tables_of_the_enum_aside);

/// `users` and `posts` applied, then `users` gains `added` and `posts` a
/// nullable column.
fn users_gain(dir: &TempDir, engine: &TestEngine, added: &str) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let user = USERS.replace(
        "email: text [required],",
        &format!("email: text [required], {added},"),
    );
    assert_ne!(user, USERS);
    fs::write(format!("{entities}/user.rs"), user).unwrap();
    let post = POSTS.replace(
        "title: text [required],",
        "title: text [required], summary: text [nullable],",
    );
    assert_ne!(post, POSTS);
    fs::write(format!("{entities}/post.rs"), post).unwrap();
    (entities, path)
}

// The rows have nothing to put in a required column without a default: the
// run stops without an answer; with a value, the migration adds the column
// nullable, fills it, then makes it required, and the value is no default.
fn a_required_column_is_filled_with_the_value_given(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_gain(&dir, engine, "age: int [required]");
    let before = generated(&path);
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(generated(&path), before);

    let (done, asked) = run_giving(&entities, &path, engine, &[("age", "18")]);
    done.unwrap();

    assert_eq!(asked, ["users"]);
    let alter = migration(&path, "alter_users_table");
    let up = alter.split("async fn down").next().unwrap();
    let at = |text: &str| up.find(text).unwrap_or_else(|| panic!("{text} in {up}"));
    let nullable = at(r#".add_column(ColumnDef::new(Alias::new("age")).integer().null())"#);
    let filled = at(r#".value(Alias::new("age"), Expr::val(18i64))"#);
    let required = at(r#".modify_column(ColumnDef::new(Alias::new("age")).integer().not_null())"#);
    assert!(nullable < filled && filled < required, "{up}");
    assert!(!up.contains(".default("), "{up}");
    assert!(migration_names(&path).contains(&"alter_posts_table".to_string()));

    applied(&entities, &path, engine);
    let settled = generated(&path);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path), settled, "nothing left to migrate");
}
on_every_engine!(a_required_column_is_filled_with_the_value_given);

// The table set aside, or a value its column doesn't take: the others go on,
// and the question comes back on the next run.
fn a_required_column_left_without_a_value_sets_its_table_aside(engine: &TestEngine) {
    for (added, given) in [
        ("age: int [required]", None),
        ("age: int [required]", Some("many")),
        ("age: int [required, unique]", Some("18")),
    ] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = users_gain(&dir, engine, added);
        let before = migration_names(&path).len();

        let (done, asked) = match given {
            Some(value) => run_giving(&entities, &path, engine, &[("age", value)]),
            None => run_answering(&entities, &path, engine, &[]),
        };
        done.unwrap();

        assert_eq!(asked, ["users"], "{added}, {given:?}");
        assert_eq!(
            migration_names(&path)[before..],
            ["alter_posts_table".to_string()],
            "{added}, {given:?}"
        );
        applied(&entities, &path, engine);
        assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    }
}
on_every_engine!(a_required_column_left_without_a_value_sets_its_table_aside);

// A default, or no row to fill: nothing to ask.
fn a_column_with_something_to_put_in_the_rows_asks_nothing(engine: &TestEngine) {
    for added in [
        "age: int [nullable]",
        "age: int [required, default: 18]",
        "seen: datetime [auto_now]",
        "age: int [nullable, unique]",
    ] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = users_gain(&dir, engine, added);
        run_on(&entities, &path, false, engine).unwrap_or_else(|error| panic!("{added}: {error}"));
    }
}
on_every_engine!(a_column_with_something_to_put_in_the_rows_asks_nothing);

/// `users` applied with `before` as its third field, which becomes `after`.
fn users_change(dir: &TempDir, engine: &TestEngine, before: &str, after: &str) -> (String, String) {
    let (entities, path) = project(dir);
    let with = |field: &str| {
        let user = USERS.replace(
            "email: text [required],",
            &format!("email: text [required], {field},"),
        );
        assert_ne!(user, USERS);
        user
    };
    fs::write(format!("{entities}/user.rs"), with(before)).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::write(format!("{entities}/user.rs"), with(after)).unwrap();
    (entities, path)
}

// A nullable column becomes required: its rows without a value take the one
// given, or the default, before the column is made required, and the rows
// that have one keep it. A unique column takes no common value: the
// developer has filled it, and nothing is written in its rows.
fn a_column_made_required_fills_its_empty_rows(engine: &TestEngine) {
    let only_empty = r#".and_where(Expr::col(Alias::new("age")).is_null())"#;
    for (before, after, given, filled) in [
        (
            "age: int [nullable]",
            "age: int [required]",
            Some("18"),
            Some("Expr::val(18i64)"),
        ),
        (
            "age: text [nullable]",
            "age: int [required]",
            Some("18"),
            Some("Expr::val(18i64)"),
        ),
        (
            "age: int [nullable]",
            "age: int [required, default: 21]",
            None,
            Some("Expr::val(21i64)"),
        ),
        (
            "age: int [nullable, unique]",
            "age: int [required, unique]",
            None,
            None,
        ),
    ] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) = users_change(&dir, engine, before, after);
        assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());

        let (done, asked) = match given {
            Some(value) => run_giving(&entities, &path, engine, &[("age", value)]),
            None => run_answering(&entities, &path, engine, &["users"]),
        };
        done.unwrap();

        assert_eq!(asked, ["users"], "{after}");
        let alter = migration(&path, "alter_users_table");
        let (up, down) = alter.split_once("async fn down").unwrap();
        match filled {
            Some(value) => {
                let at = |text: &str| up.find(text).unwrap_or_else(|| panic!("{text} in {up}"));
                let set = at(&format!(r#".value(Alias::new("age"), {value})"#));
                assert!(set < at(only_empty), "{up}");
                assert!(set < at(".not_null()"), "{up}");
            }
            None => assert!(!up.contains("Query::update"), "{up}"),
        }
        assert!(!down.contains("Query::update"), "{down}");

        applied(&entities, &path, engine);
        let settled = generated(&path);
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(generated(&path), settled, "nothing left to migrate");
    }
}
on_every_engine!(a_column_made_required_fills_its_empty_rows);

// Without a value its column takes, the table is set aside and the question
// comes back on the next run.
fn a_column_made_required_without_a_value_sets_its_table_aside(engine: &TestEngine) {
    let nothing: &[(&str, &str)] = &[];
    for given in [nothing, &[("age", "many")]] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, path) =
            users_change(&dir, engine, "age: int [nullable]", "age: int [required]");
        let before = generated(&path);

        let (done, asked) = run_giving(&entities, &path, engine, given);
        done.unwrap();

        assert_eq!(asked, ["users"], "{given:?}");
        assert_eq!(generated(&path), before, "{given:?}");
        assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    }
}
on_every_engine!(a_column_made_required_without_a_value_sets_its_table_aside);

// A framework table the database doesn't have yet has no rows: a required
// column its `extend!{}` block adds asks nothing. Once it is there, it does.
fn a_framework_table_still_to_come_has_no_row_to_fill(engine: &TestEngine) {
    for field in ["age: int [required]", "age: int [required, unique]"] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(
            format!("{entities}/profile.rs"),
            format!(r#"extend! {{ table: "eihwaz_users", fields: {{ {field} }} }}"#),
        )
        .unwrap();
        run_on(&entities, &path, false, engine).unwrap();
        assert_eq!(migration_names(&path), ["extend_eihwaz_users_table"]);
    }

    block_on(async {
        use sea_orm_migration::prelude::{Alias, ColumnDef, Table};
        let db = sea_orm::Database::connect(&engine.url).await.unwrap();
        db.execute(
            &Table::create()
                .table(Alias::new("eihwaz_users"))
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .to_owned(),
        )
        .await
        .unwrap();
        db.close().await.unwrap();
    });
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/profile.rs"), PROFILE_BIO).unwrap();
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    let (done, asked) = run_giving(&entities, &path, engine, &[("bio", "-")]);
    done.unwrap();
    assert_eq!(asked, ["eihwaz_users"]);
}
on_every_engine!(a_framework_table_still_to_come_has_no_row_to_fill);

// Case 1: `menus` drops its key to `categories`, which goes. `menus`
// refused keeps the key: the drop of `categories` would fail, it follows
// without a question.
fn a_dropped_table_follows_the_refused_table_that_references_it(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    fs::remove_file(format!("{entities}/categorie.rs")).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_ALONE).unwrap();
    let before = generated(&path);

    let (done, asked) = run_answering(&entities, &path, engine, &["categories"]);
    done.unwrap();

    assert_eq!(asked, ["menus"]);
    assert_eq!(generated(&path), before);
}
on_every_engine!(a_dropped_table_follows_the_refused_table_that_references_it);

const BAKERY_NO_CITY: &str = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { name: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] } }"#;
const REVIEW: &str = r#"model! { Review, table: "review", pk: id => i32, { note: text [required], shop_id: int [required] },
    relations: { belongs_to: shop via shop_id [cascade] } }"#;

// Case 3: `shop` becomes `bakery` and loses `city`; refused, it stays
// `shop`. `review`, created with a key to `bakery`, and `product`, whose key
// now points to `bakery`, follow: `bakery` doesn't exist.
fn a_table_keyed_to_a_refused_rename_follows_it(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    fs::write(format!("{entities}/shop.rs"), BAKERY_NO_CITY).unwrap();
    fs::write(format!("{entities}/review.rs"), REVIEW).unwrap();
    let before = generated(&path);

    let (done, asked) = run_answering(&entities, &path, engine, &["review", "product"]);
    done.unwrap();

    assert_eq!(asked, ["bakery"]);
    assert_eq!(generated(&path), before);
}
on_every_engine!(a_table_keyed_to_a_refused_rename_follows_it);
