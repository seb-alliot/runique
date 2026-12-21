//! `array(text)` and `array(i32)` on a real PostgreSQL, the only engine to
//! have them: written and read by the entity, `NULL` and the default of the
//! column, and a value typed in a form.
//!
//! Needs `docker compose up -d` and `DATABASE_URL_PG` in `.env.test`; without
//! it, the test returns early.
use std::collections::HashMap;

use runique::sea_orm::{
    ActiveModelTrait, ConnectionTrait, EntityTrait, Set,
    sea_query::{Alias, ColumnDef, ColumnType, Expr, ExprTrait, Query, Table},
};
use serial_test::serial;

use crate::helpers::db_postgres;

mod guild {
    use runique::prelude::*;

    model! {
        Guild,
        table: "rq_array_guilds",
        pk: id => i32,
        {
            role_ids: array(text) [nullable, default: []],
            emojis: array(text) [default: ["👍", "a \"b\" \\, c"]],
            days: array(i32) [nullable, default: [150, -100]],
        }
    }
}

const TABLE: &str = "rq_array_guilds";

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

#[tokio::test]
#[serial]
async fn arrays_are_kept_by_postgres() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    let drop = Table::drop()
        .table(Alias::new(TABLE))
        .if_exists()
        .to_owned();
    db.execute(&drop).await.unwrap();
    // The definitions `makemigrations` writes for these fields.
    db.execute(
        &Table::create()
            .table(Alias::new(TABLE))
            .col(
                ColumnDef::new(Alias::new("id"))
                    .integer()
                    .not_null()
                    .auto_increment()
                    .primary_key(),
            )
            .col(
                ColumnDef::new(Alias::new("role_ids"))
                    .array(ColumnType::Text)
                    .null()
                    .default("{}"),
            )
            .col(
                ColumnDef::new(Alias::new("emojis"))
                    .array(ColumnType::Text)
                    .not_null()
                    .default(r#"{"👍","a \"b\" \\, c"}"#),
            )
            .col(
                ColumnDef::new(Alias::new("days"))
                    .array(ColumnType::Integer)
                    .null()
                    .default("{150,-100}"),
            )
            .to_owned(),
    )
    .await
    .unwrap();

    // Nothing given: the defaults of the columns.
    let row = <guild::ActiveModel as Default>::default()
        .insert(&db)
        .await
        .unwrap();
    assert_eq!(row.role_ids, Some(Vec::new()));
    assert_eq!(row.emojis, texts(&["👍", r#"a "b" \, c"#]));
    assert_eq!(row.days, Some(vec![150, -100]));

    // Given values, and NULL.
    let row = guild::ActiveModel {
        role_ids: Set(Some(texts(&["1", "it's, \"2\""]))),
        emojis: Set(Vec::new()),
        days: Set(None),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();
    let read = guild::Entity::find_by_id(row.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.role_ids, Some(texts(&["1", "it's, \"2\""])));
    assert!(read.emojis.is_empty());
    assert_eq!(read.days, None);

    // The admin reads rows as JSON.
    let json = guild::Entity::find_by_id(row.id)
        .into_json()
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(json["role_ids"], serde_json::json!(["1", "it's, \"2\""]));
    assert_eq!(json["days"], serde_json::Value::Null);

    // Typed in a form as a JSON list.
    let form = HashMap::from([
        ("emojis".to_string(), r#"["x"]"#.to_string()),
        ("days".to_string(), "[7, 30]".to_string()),
    ]);
    let row = guild::admin_from_form(&form, None)
        .unwrap()
        .insert(&db)
        .await
        .unwrap();
    assert_eq!(row.emojis, texts(&["x"]));
    assert_eq!(row.days, Some(vec![7, 30]));
    let words = HashMap::from([("emojis".to_string(), "x, y".to_string())]);
    assert!(guild::admin_from_form(&words, None).is_err());

    // What a migration gives the rows of a column made required.
    db.execute(
        &Query::update()
            .table(Alias::new(TABLE))
            .value(
                Alias::new("days"),
                Expr::val("{1,2}").cast_as(Alias::new("integer[]")),
            )
            .to_owned(),
    )
    .await
    .unwrap();
    for row in guild::Entity::find().all(&db).await.unwrap() {
        assert_eq!(row.days, Some(vec![1, 2]));
    }
    db.execute(&drop).await.unwrap();
}
