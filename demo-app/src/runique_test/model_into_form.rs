//! What each column of `test_all_fields` becomes on its way through an edit
//! page: the row, the form `from_model` fills, `save`, the row again. Each value
//! prints its line, whatever the result:
//! `cargo test -p demo-app model_into_form -- --nocapture --test-threads=1`
//!
//! The one check: the row holds after the save what was inserted.
use runique::{
    chrono::NaiveTime,
    forms::constants::FORM_NAME_KEY,
    prelude::*,
    runique_test::{TestFailure, runique_test},
    security::constants::CSRF_TOKEN_KEY,
    serde_json::json,
};
use sea_orm::{ColumnTrait, DbErr, ModelTrait, QuerySelect, Value, prelude::Decimal};

use super::form_save::named_request;
use crate::entities::test_all_field::{
    self, ActiveModel as AllFieldsActiveModel, Column, Entity as AllFieldsEntity,
    Model as AllFields,
};

/// Starts every line printed here.
const PREFIX: &str = "[model_into_form]";
const NAME: &str = "all_fields";
/// Where `save` reads the row's key: `{<name>_<pk>}`.
const ROW_KEY: &str = "all_fields_id";

#[form(schema = test_all_field, exclude = [created_at, updated_at])]
pub struct AllFieldsForm;

impl RuniqueForm for AllFieldsForm {}

/// The GET that shows the page: it sends no form back.
fn first_display(db: &ADb) -> Request {
    let mut req = named_request(db, NAME, &[], &[]);
    req.method = Method::GET;
    req.prisme = Prisme::for_test(StrMap::new(), true);
    req
}

async fn row_of(db: &ADb, id: Uuid) -> Result<AllFields, DbErr> {
    AllFieldsEntity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(|| DbErr::Custom("the row should be found".to_string()))
}

fn value_of(form: &AllFieldsForm, name: &str) -> Option<String> {
    form.forms()
        .fields()
        .get(name)
        .map(|field| field.value().to_string())
}

/// What the page sends back for `value`: a time input doesn't show the fraction
/// of a second.
fn as_shown<'a>(name: &str, value: &'a str) -> &'a str {
    let times = [Column::FTime, Column::FDatetime].map(|column| column.json_key());
    match value.split_once('.') {
        Some((shown, _)) if times.contains(&name) => shown,
        _ => value,
    }
}

/// The row read as JSON, the way the admin's edit page reads it, then put in
/// the form by the same code. The admin's own handler isn't run.
async fn show_read_as_json(db: &ADb, id: Uuid, column: Column) {
    let name = column.json_key();
    let read = AllFieldsEntity::find_by_id(id)
        .select_only()
        .column(column)
        .into_json()
        .one(db)
        .await;
    match read {
        Ok(Some(row)) => {
            let form = AllFieldsForm::from_model(&first_display(db), NAME, &row);
            println!(
                "{PREFIX} {name} | read as JSON: {:?} | field: {:?}",
                row.get(name),
                value_of(&form, name)
            );
        }
        other => println!("{PREFIX} {name} | read as JSON: {other:?}"),
    }
}

/// Takes `inserted` through the whole way and prints it. `Some` says how the
/// row differs in the end.
async fn round_trip(db: &ADb, column: Column, inserted: &Value) -> Result<Option<String>, DbErr> {
    let name = column.json_key();
    let mut new: AllFieldsActiveModel = Default::default();
    new.set(column, inserted.clone());
    let id = new.insert(db).await?.id;
    let row = row_of(db, id).await?;
    let held = row.get(column);

    let form = AllFieldsForm::from_model(&first_display(db), NAME, &row);
    let field = value_of(&form, name);

    // Every field goes back with the value its input shows.
    let body: Vec<(&str, &str)> = form
        .forms()
        .fields()
        .iter()
        .filter(|(name, _)| ![FORM_NAME_KEY, CSRF_TOKEN_KEY].contains(&name.as_str()))
        .map(|(name, field)| (name.as_str(), as_shown(name, field.value())))
        .collect();
    let key = id.to_string();
    let req = named_request(db, NAME, &[(ROW_KEY, key.as_str())], &body);
    let sent = req.form::<AllFieldsForm>(NAME);
    let refused = match ValidationForm::try_form(sent, &req).await {
        Ok(form) => form.save(db).await.err(),
        Err(form) => Some(form),
    };
    let errors = refused.map(|form| form.forms().errors());
    let saved = row_of(db, id).await?.get(column);

    println!(
        "{PREFIX} {name} | inserted: {inserted:?} | read: {held:?} | field: {field:?} | \
         after save: {saved:?} | errors: {errors:?}"
    );
    // The admin never reads a password column.
    if !matches!(column, Column::FPassword) {
        show_read_as_json(db, id, column).await;
    }

    if held != *inserted {
        println!("{PREFIX} {name} | not checked: this engine's column gives back another value");
        return Ok(None);
    }
    // A refused save leaves the row as it was: equal, but nothing was saved.
    Ok(match errors {
        Some(errors) => Some(format!("{name}: {inserted:?} refused, {errors:?}")),
        None if saved != *inserted => Some(format!("{name}: {inserted:?} became {saved:?}")),
        None => None,
    })
}

/// Every case is printed before the test fails on those that differ.
async fn round_trips(cases: Vec<(Column, Value)>) -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let mut differing = Vec::new();
        for (column, inserted) in &cases {
            differing.extend(round_trip(db, *column, inserted).await?);
        }
        match differing.is_empty() {
            true => Ok(()),
            false => Err(DbErr::Custom(differing.join("\n"))),
        }
    })
    .await
}

fn time(at: &str) -> Value {
    Value::from(at.parse::<NaiveTime>().expect("a time"))
}

fn datetime(at: &str) -> Value {
    Value::from(at.parse::<NaiveDateTime>().expect("a datetime"))
}

#[tokio::test]
async fn text_columns() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FText, Value::from("L'été & après")),
        (Column::FTextarea, Value::from("Ligne 1\nLigne 2")),
        (Column::FSelect, Value::from("choix")),
        (Column::FRadioGroup, Value::from("choix")),
    ])
    .await
}

#[tokio::test]
async fn richtext_column() -> Result<(), TestFailure> {
    let html = "<p>Un <strong>texte</strong> riche</p>";
    round_trips(vec![(Column::FRichtext, Value::from(html))]).await
}

#[tokio::test]
async fn text_columns_with_a_format() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FEmail, Value::from("model.into.form@example.com")),
        (Column::FUrl, Value::from("https://example.com/a?b=1&c=2")),
        (Column::FColor, Value::from("#1a2B3c")),
        (Column::FSlug, Value::from("un-slug_1")),
        (Column::FIp, Value::from("192.168.1.10")),
        (Column::FIp, Value::from("2001:db8::1")),
    ])
    .await
}

/// `from_model` never fills a password: the field goes back empty.
#[tokio::test]
async fn password_column() -> Result<(), TestFailure> {
    round_trips(vec![(Column::FPassword, Value::from("not-a-real-hash"))]).await
}

#[tokio::test]
async fn integer_columns() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FInteger, Value::from(i32::MAX)),
        (Column::FInteger, Value::from(i32::MIN)),
        (Column::FRange, Value::from(0_i32)),
        (Column::FDuration, Value::from(i64::MAX)),
    ])
    .await
}

#[tokio::test]
async fn float_columns() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FFloat, Value::from(0.1_f64)),
        (Column::FFloat, Value::from(5.0_f64)),
        (Column::FFloat, Value::from(0.1_f64 + 0.2_f64)),
        (Column::FPercent, Value::from(12.5_f64)),
        (Column::FPercent, Value::from(100.0_f64)),
    ])
    .await
}

/// `decimal(10, 2)`: the most digits it holds, a whole number, trailing zeros.
#[tokio::test]
async fn decimal_column() -> Result<(), TestFailure> {
    round_trips(vec![
        (
            Column::FDecimal,
            Value::from(Decimal::new(1_234_567_891, 2)),
        ),
        (Column::FDecimal, Value::from(Decimal::new(500, 2))),
        (Column::FDecimal, Value::from(Decimal::new(10, 2))),
        (Column::FDecimal, Value::from(Decimal::new(-1, 2))),
    ])
    .await
}

#[tokio::test]
async fn boolean_columns() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FCheckbox, Value::from(true)),
        (Column::FCheckbox, Value::from(false)),
        (Column::FRadioSingle, Value::from(true)),
        (Column::FRadioSingle, Value::from(false)),
    ])
    .await
}

#[tokio::test]
async fn date_column() -> Result<(), TestFailure> {
    let day = NaiveDate::from_ymd_opt(2024, 2, 29).expect("a date");
    round_trips(vec![(Column::FDate, Value::from(day))]).await
}

#[tokio::test]
async fn time_column() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FTime, time("03:04:00")),
        (Column::FTime, time("03:04:05")),
    ])
    .await
}

#[tokio::test]
async fn time_column_with_a_fraction_of_a_second() -> Result<(), TestFailure> {
    round_trips(vec![(Column::FTime, time("03:04:05.123456"))]).await
}

#[tokio::test]
async fn datetime_column() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FDatetime, datetime("2026-03-04T05:06:00")),
        (Column::FDatetime, datetime("2026-03-04T05:06:07")),
    ])
    .await
}

#[tokio::test]
async fn datetime_column_with_a_fraction_of_a_second() -> Result<(), TestFailure> {
    round_trips(vec![(
        Column::FDatetime,
        datetime("2026-03-04T05:06:07.123456"),
    )])
    .await
}

#[tokio::test]
async fn uuid_column() -> Result<(), TestFailure> {
    let id = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
    round_trips(vec![(Column::FUuid, Value::from(id))]).await
}

#[tokio::test]
async fn json_column_with_an_object_a_list_or_a_number() -> Result<(), TestFailure> {
    round_trips(vec![
        (
            Column::FJson,
            Value::from(json!({ "a": [1, null], "b": "c" })),
        ),
        (Column::FJson, Value::from(json!(["a", "b"]))),
        (Column::FJson, Value::from(json!(12))),
    ])
    .await
}

/// A text alone, one of them reading as a number.
#[tokio::test]
async fn json_column_with_a_text_alone() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FJson, Value::from(json!("abc"))),
        (Column::FJson, Value::from(json!("12"))),
    ])
    .await
}

/// The other `json` columns of the model: lists and files.
#[tokio::test]
async fn json_columns_of_lists_and_files() -> Result<(), TestFailure> {
    round_trips(vec![
        (Column::FSelectMultiple, Value::from(json!(["a", "b"]))),
        (Column::FCheckboxGroup, Value::from(json!([]))),
        (
            Column::FFileImage,
            Value::from(json!({ "path": "a/b.png" })),
        ),
        (
            Column::FFileDocument,
            Value::from(json!({ "path": "a/b.pdf" })),
        ),
        (
            Column::FFileAny,
            Value::from(json!([{ "path": "a/b.txt" }])),
        ),
    ])
    .await
}
