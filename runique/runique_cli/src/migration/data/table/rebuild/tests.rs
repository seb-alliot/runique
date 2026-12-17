use runique_i18n::{keys::cli::migrate::error, tf};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbErr, TryGetable, Value};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, Order, Query, Table};
use uuid::Uuid;

use super::{execute, stored::create_table_of};

/// `books`, with everything a table can hold, and `pages`, whose rows go
/// with their book. The foreign keys are off, as `migration up` sets them.
const BOOKS: [&str; 8] = [
    "PRAGMA foreign_keys = OFF",
    r#"CREATE TABLE "books" ( "id" integer NOT NULL PRIMARY KEY AUTOINCREMENT, "title" varchar NULL DEFAULT 'a, (b''c', "old" text, "next" integer, "slug" varchar UNIQUE, CONSTRAINT "short" CHECK (length("title") < 10), CONSTRAINT "fk" FOREIGN KEY ("next") REFERENCES "books" ("id") ON DELETE CASCADE )"#,
    r#"ALTER TABLE "books" ADD COLUMN "year" varchar DEFAULT 'x,y'"#,
    r#"ALTER TABLE "books" RENAME COLUMN "old" TO "note""#,
    r#"CREATE INDEX "idx_books_next" ON "books" ("next")"#,
    r#"CREATE TABLE "pages" ( "id" integer PRIMARY KEY, "book_id" integer NOT NULL REFERENCES "books" ("id") ON DELETE CASCADE )"#,
    r#"INSERT INTO "books" ("id", "title", "next", "year") VALUES (1, 'one', NULL, '1990'), (2, 'two', 1, '2001'), (9, 'gone', NULL, '0')"#,
    r#"INSERT INTO "pages" VALUES (10, 1), (11, 2)"#,
];

async fn books() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    for sql in BOOKS {
        db.execute_unprepared(sql).await.unwrap();
    }
    db
}

fn title() -> ColumnDef {
    ColumnDef::new(Alias::new("title"))
        .string()
        .not_null()
        .to_owned()
}

/// The `CREATE TABLE` of `table`, its spaces made the same everywhere.
async fn kept(db: &DatabaseConnection, table: &str) -> String {
    let manager = SchemaManager::new(db);
    create_table_of(manager.get_connection(), table)
        .await
        .unwrap()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn ids(db: &DatabaseConnection, table: &str) -> Vec<i32> {
    db.query_all(
        &Query::select()
            .column(Alias::new("id"))
            .from(Alias::new(table))
            .order_by(Alias::new("id"), Order::Asc)
            .to_owned(),
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.try_get_by_index(0).unwrap())
    .collect()
}

/// `columns` refused with `refusal`, the table left as it was.
async fn refused(db: &DatabaseConnection, columns: Vec<ColumnDef>, refusal: String) {
    let before = (kept(db, "books").await, ids(db, "books").await);
    let failure = execute(&SchemaManager::new(db), "books", columns)
        .await
        .unwrap_err();
    assert_eq!(failure.to_string(), DbErr::Custom(refusal).to_string());
    assert_eq!((kept(db, "books").await, ids(db, "books").await), before);
}

// Only the columns given change: the others, the constraints, the index,
// the rows and the rows that point at them stay.
#[tokio::test]
async fn only_the_columns_given_change() {
    let db = books().await;
    let before = kept(&db, "books").await;
    let year = ColumnDef::new(Alias::new("year"))
        .integer()
        .not_null()
        .to_owned();

    let manager = SchemaManager::new(&db);
    execute(&manager, "books", vec![title(), year])
        .await
        .unwrap();

    assert_eq!(
        kept(&db, "books").await,
        before
            .replace(
                r#""title" varchar NULL DEFAULT 'a, (b''c'"#,
                r#""title" varchar NOT NULL"#
            )
            .replace(
                r#""year" varchar DEFAULT 'x,y'"#,
                r#""year" integer NOT NULL"#
            )
    );
    assert_eq!(ids(&db, "books").await, [1, 2, 9]);
    assert_eq!(ids(&db, "pages").await, [10, 11]);
    assert!(manager.has_index("books", "idx_books_next").await.unwrap());
    assert!(!manager.has_table("new__books").await.unwrap());
    // The text of a year became a number with its column.
    let year: i32 = db
        .query_one(
            &Query::select()
                .column(Alias::new("year"))
                .from(Alias::new("books"))
                .and_where(Expr::col(Alias::new("id")).eq(2))
                .to_owned(),
        )
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap();
    assert_eq!(year, 2001);
    // The constraints hold: the new one and the one that was there.
    for refused in ["NULL", "'far too long a title'"] {
        let sql = format!(r#"INSERT INTO "books" ("title", "year") VALUES ({refused}, 1)"#);
        assert!(db.execute_unprepared(&sql).await.is_err(), "{refused}");
    }
}

// The same call with the former definition is the way back.
#[tokio::test]
async fn the_former_definition_gives_the_table_back() {
    let db = books().await;
    let before = kept(&db, "books").await;
    let manager = SchemaManager::new(&db);
    let former = ColumnDef::new(Alias::new("title"))
        .string()
        .null()
        .default("a, (b'c")
        .to_owned();

    execute(&manager, "books", vec![title()]).await.unwrap();
    assert_ne!(kept(&db, "books").await, before);
    execute(&manager, "books", vec![former]).await.unwrap();

    assert_eq!(kept(&db, "books").await, before);
}

// The key of a deleted row isn't given again, be there rows left or none.
#[tokio::test]
async fn the_last_key_given_is_kept() {
    for (delete, left) in [
        (r#"DELETE FROM "books" WHERE "id" = 9"#, vec![1, 2, 10]),
        (r#"DELETE FROM "books""#, vec![10]),
    ] {
        let db = books().await;
        db.execute_unprepared(delete).await.unwrap();

        execute(&SchemaManager::new(&db), "books", vec![title()])
            .await
            .unwrap();

        db.execute_unprepared(r#"INSERT INTO "books" ("title") VALUES ('new')"#)
            .await
            .unwrap();
        assert_eq!(ids(&db, "books").await, left);
    }
}

// What is written in a default is only ever a value.
#[tokio::test]
async fn a_default_can_not_run_anything() {
    let db = books().await;
    let written = r#"'); DROP TABLE "pages"; --"#;
    let hostile = title().default(written).to_owned();

    execute(&SchemaManager::new(&db), "books", vec![hostile])
        .await
        .unwrap();

    assert_eq!(ids(&db, "pages").await, [10, 11]);
    assert!(
        kept(&db, "books")
            .await
            .contains(r#"DEFAULT '''); DROP TABLE "pages"; --'"#)
    );
}

// A name with quotes stays a name, from one end of the rebuild to the other.
#[tokio::test]
async fn a_name_with_quotes_stays_a_name() {
    let db = books().await;
    db.execute_unprepared(r#"CREATE TABLE "a""b'c" ( "id" integer, "x""y" text )"#)
        .await
        .unwrap();
    db.execute_unprepared(r#"INSERT INTO "a""b'c" VALUES (1, 'kept')"#)
        .await
        .unwrap();
    let column = ColumnDef::new(Alias::new("x\"y"))
        .string()
        .not_null()
        .to_owned();

    execute(&SchemaManager::new(&db), "a\"b'c", vec![column])
        .await
        .unwrap();

    assert_eq!(ids(&db, "a\"b'c").await, [1]);
    assert!(
        kept(&db, "a\"b'c")
            .await
            .contains(r#""x""y" varchar NOT NULL"#)
    );
}

#[tokio::test]
async fn a_column_or_a_table_that_is_not_there_is_refused() {
    let db = books().await;
    let absent = ColumnDef::new(Alias::new("absent")).string().to_owned();
    refused(
        &db,
        vec![title(), absent],
        tf(error::REBUILD_COLUMN_MISSING, &["books", "absent"]),
    )
    .await;

    let failure = execute(&SchemaManager::new(&db), "nowhere", vec![title()]).await;
    assert_eq!(
        failure.unwrap_err().to_string(),
        DbErr::Custom(tf(error::REBUILD_COLUMN_MISSING, &["nowhere", "title"])).to_string()
    );
}

// A trigger goes with its table and holds statements of its own.
#[tokio::test]
async fn a_table_with_a_trigger_is_refused() {
    let db = books().await;
    db.execute_unprepared(
        r#"CREATE TRIGGER "watch" AFTER INSERT ON "books" BEGIN DELETE FROM "pages"; END"#,
    )
    .await
    .unwrap();
    refused(
        &db,
        vec![title()],
        tf(error::REBUILD_NOT_CARRIED, &["books", "watch"]),
    )
    .await;
}

// With the foreign keys enforced, dropping the table would delete the pages
// of its books: refused, unless the table has no row to lose.
#[tokio::test]
async fn a_table_with_rows_is_refused_while_the_keys_are_enforced() {
    let db = books().await;
    db.execute_unprepared("PRAGMA foreign_keys = ON")
        .await
        .unwrap();
    refused(
        &db,
        vec![title()],
        tf(error::REBUILD_KEYS_ENFORCED, &["books"]),
    )
    .await;
    assert_eq!(ids(&db, "pages").await, [10, 11]);

    db.execute_unprepared(r#"DELETE FROM "books""#)
        .await
        .unwrap();
    execute(&SchemaManager::new(&db), "books", vec![title()])
        .await
        .unwrap();
}

// No column to change, nothing to do: not even a look at the table.
#[tokio::test]
async fn no_column_is_nothing_to_do() {
    let db = books().await;
    execute(&SchemaManager::new(&db), "nowhere", Vec::new())
        .await
        .unwrap();
}

/// A table `tokens`, whose column `value` is `column` and holds `values`, as
/// the application writes them.
async fn tokens(column: ColumnDef, values: Vec<Value>) -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared("PRAGMA foreign_keys = OFF")
        .await
        .unwrap();
    SchemaManager::new(&db)
        .create_table(
            Table::create()
                .table(Alias::new("tokens"))
                .col(column)
                .to_owned(),
        )
        .await
        .unwrap();
    for value in values {
        db.execute(
            &Query::insert()
                .into_table(Alias::new("tokens"))
                .columns([Alias::new("value")])
                .values_panic([Expr::val(value)])
                .to_owned(),
        )
        .await
        .unwrap();
    }
    db
}

fn value() -> ColumnDef {
    ColumnDef::new(Alias::new("value"))
}

/// The values of `tokens`, read as the application reads them, in the order
/// they were written.
async fn read<T: TryGetable>(db: &DatabaseConnection) -> Vec<T> {
    db.query_all(
        &Query::select()
            .column(Alias::new("value"))
            .from(Alias::new("tokens"))
            .to_owned(),
    )
    .await
    .unwrap()
    .iter()
    .map(|row| row.try_get_by_index(0).unwrap())
    .collect()
}

// A column that was a uuid from the start is read as one once rebuilt.
#[tokio::test]
async fn a_uuid_stays_readable() {
    let id = Uuid::now_v7();
    let db = tokens(value().uuid().null().to_owned(), vec![id.into()]).await;
    let required = value().uuid().not_null().to_owned();
    execute(&SchemaManager::new(&db), "tokens", vec![required])
        .await
        .unwrap();
    assert_eq!(read::<Uuid>(&db).await, [id]);
}

// The rows written before the column became a uuid are read as uuids,
// however they were written; a row without a value still has none.
#[tokio::test]
async fn a_uuid_kept_as_text_is_readable_once_its_column_is_a_uuid() {
    let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
    let db = tokens(
        value().string().null().to_owned(),
        vec![
            first.to_string().into(),
            Value::String(None),
            second.to_string().to_uppercase().into(),
            first.to_string().into(),
        ],
    )
    .await;
    let manager = SchemaManager::new(&db);
    execute(&manager, "tokens", vec![value().uuid().null().to_owned()])
        .await
        .unwrap();
    assert_eq!(
        read::<Option<Uuid>>(&db).await,
        [Some(first), None, Some(second), Some(first)]
    );
    // The index the rewriting used is gone.
    for table in ["tokens", "new__tokens"] {
        assert!(!manager.has_index(table, "new__tokens_value").await.unwrap());
    }
}

// The other way: the rows written as uuids are read as text.
#[tokio::test]
async fn a_uuid_is_readable_as_text_once_its_column_is_a_text() {
    let id = Uuid::now_v7();
    let db = tokens(
        value().uuid().null().to_owned(),
        vec![id.into(), Value::Uuid(None)],
    )
    .await;
    let text = value().string().null().to_owned();
    execute(&SchemaManager::new(&db), "tokens", vec![text])
        .await
        .unwrap();
    assert_eq!(
        read::<Option<String>>(&db).await,
        [Some(id.to_string()), None]
    );
}

// What is no uuid is refused, the table left as it was. Sixteen letters are
// as long as the bytes of a uuid, and are none.
#[tokio::test]
async fn a_text_that_is_no_uuid_is_refused() {
    for text in ["abc", "", "abcdefghijklmnop"] {
        let written = vec![Uuid::now_v7().to_string(), text.to_string()];
        let db = tokens(
            value().string().not_null().to_owned(),
            written.iter().cloned().map(Value::from).collect(),
        )
        .await;
        let before = kept(&db, "tokens").await;
        let uuid = value().uuid().not_null().to_owned();
        let failure = execute(&SchemaManager::new(&db), "tokens", vec![uuid])
            .await
            .unwrap_err();
        assert_eq!(
            failure.to_string(),
            DbErr::Custom(tf(error::REBUILD_NOT_UUID, &["tokens", "value"])).to_string()
        );
        assert_eq!(kept(&db, "tokens").await, before);
        assert_eq!(read::<String>(&db).await, written);
    }
}

// Bytes that are no uuid are not taken for a text: only a column that was a
// uuid has its bytes written as one.
#[tokio::test]
async fn bytes_that_were_no_uuid_stay_bytes() {
    let bytes = vec![7_u8; 16];
    let db = tokens(
        value().blob().not_null().to_owned(),
        vec![bytes.clone().into()],
    )
    .await;
    let text = value().text().not_null().to_owned();
    execute(&SchemaManager::new(&db), "tokens", vec![text])
        .await
        .unwrap();
    assert_eq!(read::<Vec<u8>>(&db).await, [bytes]);
}
