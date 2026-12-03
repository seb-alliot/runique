//! A value renamed in an enum that two columns use.
//!
//! Under PostgreSQL an enum is one type, shared by every column that uses
//! it: two list fields of a model on the same enum are two tables on one
//! type. The enum is compared once, as the object it is, and its rename is
//! written once, in its own migration, with every place: the tables have
//! nothing to migrate.
//!
//! The last test is why: asked a second time, as it was when each table's
//! migration carried the rename, PostgreSQL refuses it, the former value
//! being gone.
//!
//! Postgres needs `docker compose -f docker-compose.yml up -d` and its URL in
//! `.env.test`; without it, that test returns early.

use crate::helpers::db_postgres;
use crate::migration::compare;
use runique::sea_orm::ConnectionTrait;
use runique_cli::{
    db::DatabaseEngine,
    migration::{
        CreateFound, DeleteFound, EnumStorage, RenameFound, enums_of_schemas,
        generate_enum_alter_file, previous_enums, scan_entities,
    },
};
use sea_query::{Alias, extension::postgres::Type};
use serial_test::serial;
use std::fs;

fn model(first_value: &str) -> String {
    format!(
        r#"model! {{ Book, table: "sh_books", pk: id => i64, enums: {{ Genre: [{first_value}, Policier] }},
    {{ title: text [required], genres: checkbox [enum(Genre)], moods: multichoice [enum(Genre)] }} }}"#
    )
}

fn scanned(suffix: &str, source: &str) -> Vec<runique_cli::migration::ParsedSchema> {
    let dir = crate::utils::clean_tpm_test::TestTempDir::new("runique_test_shared_enum", suffix);
    fs::write(dir.join("book.rs"), source).unwrap();
    scan_entities(dir.to_str().unwrap()).unwrap()
}

// `Roman` becomes `Novel`: neither list table has a migration of its own,
// and the enum has one, which renames the value once and names both places.
#[test]
fn the_rename_is_written_once_for_the_enum_with_every_place() {
    let before = scanned("before", &model("Roman"));
    let after = scanned("after", &model(r#"Novel [changed_from: "Roman"]"#));

    for current in &after {
        let previous = before
            .iter()
            .find(|s| s.table_name == current.table_name)
            .expect("the same tables before and after");
        assert!(
            compare(previous, current).is_empty(),
            "{} has nothing to migrate",
            current.table_name
        );
    }

    let (previous, declared) = (previous_enums(&before, &[]), enums_of_schemas(&after));
    let renamed = RenameFound::collect_enums(&previous, &declared);
    let created = CreateFound::collect_enums(&previous, &declared, &renamed);
    let deleted = DeleteFound::collect_enums(&previous, &declared, &renamed);
    assert_eq!(renamed.0.len(), 1, "{renamed:?}");
    assert!(created.0.is_empty() && deleted.0.is_empty());
    let values = renamed.enum_values("genre");
    assert_eq!(values.len(), 1, "{renamed:?}");
    assert_eq!(
        (values[0].from.as_str(), values[0].to.as_str()),
        ("Roman", "Novel")
    );

    for engine in [
        DatabaseEngine::PostgreSQL,
        DatabaseEngine::MySQL,
        DatabaseEngine::SQLite,
    ] {
        let file = generate_enum_alter_file("genre", &values, &[], &[], EnumStorage::of(&engine));
        let up = file.split("async fn down").next().unwrap();
        // Once on the way up, whatever the number of tables.
        assert_eq!(up.matches("rename_enum_value").count(), 1, "{file}");
        assert!(
            up.contains(r#"rename_enum_value(manager, "genre", "Roman", "Novel", &["#),
            "{file}"
        );
        for place in [
            r#"("sh_books_genres", "value")"#,
            r#"("sh_books_moods", "value")"#,
        ] {
            assert!(up.contains(place), "{place} in {file}");
        }
    }
}

const TYPE: &str = "rq_shared_genre";

fn rename() -> sea_query::extension::postgres::TypeAlterStatement {
    Type::alter()
        .name(Alias::new(TYPE))
        .rename_value(Alias::new("Roman"), Alias::new("Novel"))
        .to_owned()
}

// The statement of the first migration passes; the same statement, as the
// second migration runs it, is refused.
#[tokio::test]
#[serial]
async fn postgres_refuses_the_same_rename_a_second_time() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    let drop = Type::drop().if_exists().name(Alias::new(TYPE)).to_owned();
    db.execute(&drop).await.expect("drop the probe type");
    db.execute(
        &Type::create()
            .as_enum(Alias::new(TYPE))
            .values([Alias::new("Roman"), Alias::new("Policier")])
            .to_owned(),
    )
    .await
    .expect("create the probe type");

    let first = db.execute(&rename()).await;
    let second = db.execute(&rename()).await;
    db.execute(&drop).await.expect("drop the probe type");

    assert!(first.is_ok(), "{first:?}");
    let refusal = second.expect_err("the former value is gone").to_string();
    assert!(refusal.contains("Roman"), "{refusal}");
}
