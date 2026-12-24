//! An `array(timestamp)` column on its way through an edit page: the row, the
//! form `from_model` fills, `save`, the row again. Each value prints its lines,
//! whatever the result:
//! `cargo test -p demo-app timestamp_array -- --nocapture --test-threads=1`
//!
//! The one check: what is read is what was inserted.
//!
//! The model is declared here, not in `entities`: only PostgreSQL has arrays,
//! and that folder is compiled and migrated on every engine. Its table is
//! created in the transaction of the test, and goes with it.
use runique::{
    forms::constants::FORM_NAME_KEY,
    prelude::*,
    runique_test::{TestFailure, runique_test},
    security::constants::CSRF_TOKEN_KEY,
};
use sea_orm::{
    ConnectionTrait, DbErr,
    sea_query::{Alias, ColumnDef, ColumnType, Table},
};

use super::form_save::named_request;

/// Starts every line printed here.
const PREFIX: &str = "[timestamp_array]";
const NAME: &str = "agenda";
/// Where `save` reads the row's key: `{<name>_<pk>}`.
const ROW_KEY: &str = "agenda_id";
const TABLE: &str = "runique_test_timestamp_array";

mod agenda {
    use runique::prelude::*;

    model! {
        Agenda,
        table: "runique_test_timestamp_array",
        pk: id => i32,
        {
            dates: array(timestamp) [nullable],
        }
    }
}

#[form(schema = agenda, fields = [dates])]
pub struct AgendaForm;

impl RuniqueForm for AgendaForm {}

type Dates = Option<Vec<NaiveDateTime>>;

/// The definition `makemigrations` writes for this model.
async fn create_table(db: &ADb) -> Result<(), DbErr> {
    let table = Table::create()
        .table(Alias::new(TABLE))
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("dates"))
                .array(ColumnType::DateTime)
                .null(),
        )
        .to_owned();
    db.execute(&table).await?;
    Ok(())
}

async fn dates_of(db: &ADb, id: i32) -> Result<Dates, DbErr> {
    agenda::Entity::find_by_id(id)
        .one(db)
        .await?
        .map(|row| row.dates)
        .ok_or_else(|| DbErr::Custom("the row should be found".to_string()))
}

/// The GET that shows the page: it sends no form back.
fn first_display(db: &ADb) -> Request {
    let mut req = named_request(db, NAME, &[], &[]);
    req.method = Method::GET;
    req.prisme = Prisme::for_test(StrMap::new(), true);
    req
}

/// Takes `inserted` through the whole way, and prints each step.
async fn round_trip(inserted: Dates) -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        create_table(db).await?;
        println!("{PREFIX} inserted: {inserted:?}");
        let new = agenda::ActiveModel {
            dates: Set(inserted.clone()),
            ..Default::default()
        };
        let id = new.insert(db).await?.id;
        let row = agenda::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| DbErr::Custom("the row should be found".to_string()))?;
        println!("{PREFIX} read: {:?}", row.dates);

        let form = AgendaForm::from_model(&first_display(db), NAME, &row);
        let field = form.forms().fields().get("dates").map(|f| f.value());
        println!("{PREFIX} form field: {field:?}");

        // Every field goes back with the value its input shows.
        let body: Vec<(&str, &str)> = form
            .forms()
            .fields()
            .iter()
            .filter(|(name, _)| ![FORM_NAME_KEY, CSRF_TOKEN_KEY].contains(&name.as_str()))
            .map(|(name, field)| (name.as_str(), field.value()))
            .collect();
        let key = id.to_string();
        let req = named_request(db, NAME, &[(ROW_KEY, key.as_str())], &body);
        let refused = match ValidationForm::try_form(req.form::<AgendaForm>(NAME), &req).await {
            Ok(form) => form.save(db).await.err(),
            Err(form) => Some(form),
        };
        let errors = refused.map(|form| form.forms().errors());
        println!("{PREFIX} errors: {errors:?}");
        let saved = dates_of(db, id).await?;
        println!("{PREFIX} read after save: {saved:?}");

        // A refused save leaves the row as it was: equal, but nothing was saved.
        if errors.is_none() && row.dates == inserted && saved == inserted {
            return Ok(());
        }
        Err(DbErr::Custom(format!(
            "inserted {inserted:?}, read {:?}, read after save {saved:?}, errors {errors:?}",
            row.dates
        )))
    })
    .await
}

fn at(date: &str) -> NaiveDateTime {
    date.parse().expect("a date with its time")
}

#[tokio::test]
async fn several_dates_one_with_a_fraction_of_a_second() -> Result<(), TestFailure> {
    round_trip(Some(vec![
        at("2026-03-04T05:06:00"),
        at("2026-03-04T05:06:07.123456"),
        at("1999-12-31T23:59:59"),
    ]))
    .await
}

#[tokio::test]
async fn an_empty_array() -> Result<(), TestFailure> {
    round_trip(Some(Vec::new())).await
}

#[tokio::test]
async fn a_null() -> Result<(), TestFailure> {
    round_trip(None).await
}
