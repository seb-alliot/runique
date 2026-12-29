use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use sea_orm::sea_query::ColumnType;
use serde::Serialize;
use serde_json::json;

use super::Forms;
use crate::{
    forms::{
        constants::FORM_NAME_KEY,
        fields::{
            BooleanField, DateField, DateTimeField, JSONField, NumericField, TextField, TimeField,
        },
    },
    security::csrf::CSRF_TOKEN_KEY,
};

fn article() -> Forms {
    let mut form = Forms::new("csrf");
    form.set_name("article");
    form.field(&TextField::text("title"));
    form.field(&TextField::text("summary"));
    form.field(&NumericField::integer("views"));
    form.field(&BooleanField::new("published"));
    form
}

fn value<'a>(form: &'a Forms, name: &str) -> &'a str {
    form.fields()[name].value()
}

#[test]
fn json_fills_the_fields_of_the_same_name() {
    let mut form = article();
    form.fill_from_model(&json!({
        "title": "Hello", "views": 3, "published": true, "author_id": 7
    }));
    assert_eq!(value(&form, "title"), "Hello", "no quotes around a text");
    assert_eq!(value(&form, "views"), "3");
    assert_eq!(value(&form, "published"), "true");
    assert!(!form.fields().contains_key("author_id"));
    assert!(form.code_values.is_empty(), "`save` writes no other column");
}

/// Each field reads back the value the row held.
#[test]
fn a_struct_fills_the_fields_with_values_they_read_back() {
    #[derive(Serialize)]
    struct Row {
        views: i32,
        published: bool,
        born: NaiveDate,
        seen: NaiveDateTime,
        sent: DateTime<Utc>,
        opens: NaiveTime,
        options: serde_json::Value,
    }
    let born = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    let seen = born.and_hms_opt(3, 4, 5).unwrap();
    let row = Row {
        views: 3,
        published: false,
        born,
        seen,
        sent: seen.and_utc(),
        opens: NaiveTime::from_hms_micro_opt(3, 4, 5, 123_456).unwrap(),
        options: json!({ "a": [1] }),
    };

    let mut form = article();
    form.field(&DateField::new("born"));
    form.field(&DateTimeField::new("seen"));
    form.field(&DateTimeField::new("sent"));
    form.field(&TimeField::new("opens"));
    form.field(&JSONField::new("options"));
    form.field_mut("views")
        .unwrap()
        .apply_column_type(&ColumnType::Integer);
    form.field_mut("sent")
        .unwrap()
        .apply_column_type(&ColumnType::TimestampWithTimeZone);
    form.fill_from_model(&row);

    let read = |name: &str| form.fields()[name].to_value().unwrap().unwrap();
    assert_eq!(read("views"), sea_orm::Value::from(row.views));
    assert_eq!(read("published"), sea_orm::Value::from(row.published));
    assert_eq!(read("born"), sea_orm::Value::from(row.born));
    assert_eq!(read("seen"), sea_orm::Value::from(row.seen));
    assert_eq!(read("sent"), sea_orm::Value::from(row.sent));
    assert_eq!(read("opens"), sea_orm::Value::from(row.opens));
    assert_eq!(read("options"), sea_orm::Value::from(row.options.clone()));
}

#[test]
fn a_json_column_holding_a_text_alone_reads_back_as_that_text() {
    for text in ["abc", "12", "true", "null", ""] {
        let mut form = Forms::new("csrf");
        form.field(&JSONField::new("options"));
        form.fill_from_model(&json!({ "options": text }));
        assert_eq!(
            form.fields()["options"].to_value(),
            Ok(Some(sea_orm::Value::from(json!(text)))),
            "{text:?}"
        );
    }
}

/// Only a time the request sent counts: one the code set is written as is.
#[test]
fn only_a_time_the_request_sent_is_sent_to_the_second() {
    let mut form = Forms::new("csrf");
    for name in ["sent", "empty", "code"] {
        form.field(&TimeField::new(name));
    }
    form.field(&DateTimeField::new("seen"));
    form.field(&TextField::text("title"));
    let body = [
        ("sent", "03:04:05"),
        ("empty", ""),
        ("code", "03:04:05"),
        ("seen", "2026-01-02T03:04:05"),
        ("title", "03:04:05"),
    ]
    .map(|(name, value)| (name.to_string(), value.to_string()));
    form.fill(&body.into_iter().collect(), axum::http::Method::POST);
    form.add_value("code", "03:04:05");

    let mut names = form.sent_to_the_second();
    names.sort_unstable();
    assert_eq!(names, ["seen", "sent"]);
}

#[test]
fn a_null_or_missing_column_leaves_its_field_empty() {
    let mut form = article();
    form.fill_from_model(&json!({ "title": "Hello", "summary": null }));
    assert_eq!(value(&form, "summary"), "");
    assert_eq!(value(&form, "views"), "");
}

#[test]
fn passwords_the_token_and_the_form_name_are_never_filled() {
    let mut form = article();
    form.field(&TextField::password("password"));
    form.field(&TextField::text("api_key"));
    form.field_mut("api_key")
        .unwrap()
        .get_field_config_mut()
        .mark_password();

    form.fill_from_model(&json!({
        "title": "Hello",
        "password": "$argon2id$hash",
        "api_key": "secret",
        CSRF_TOKEN_KEY: "other",
        FORM_NAME_KEY: "other",
    }));

    assert_eq!(value(&form, "title"), "Hello");
    assert_eq!(value(&form, "password"), "");
    assert_eq!(value(&form, "api_key"), "");
    assert_eq!(value(&form, CSRF_TOKEN_KEY), "csrf");
    assert_eq!(value(&form, FORM_NAME_KEY), "article");
}

#[test]
fn a_filled_form_is_not_submitted() {
    let mut form = article();
    form.fill_from_model(&json!({ "title": "Hello" }));
    assert!(!form.is_submitted());
}

#[test]
fn a_row_that_is_no_object_changes_nothing() {
    let mut form = article();
    form.fill_from_model(&json!(["Hello"]));
    assert_eq!(value(&form, "title"), "");
}
