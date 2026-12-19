use std::sync::{Arc, Mutex};

use super::*;
use crate::migration::{
    data::column::sample_column,
    down::collect_data::{database, rows_to_fill, steps},
    types::{ColumnType, EnumPlace},
};

async fn books() -> sea_orm::DatabaseConnection {
    database(&[
        "CREATE TABLE books (id INTEGER PRIMARY KEY, pages INTEGER, genre TEXT)",
        "INSERT INTO books (id, pages, genre) VALUES (1, 7, 'Roman'), (2, NULL, 'Conte')",
    ])
    .await
}

fn pages(unique: bool) -> Action {
    Action::ColumnToFill {
        table: "books".into(),
        column: ParsedColumn {
            col_type: ColumnType::Integer,
            unique,
            ..sample_column("pages")
        },
    }
}

fn genre(value: &str, former: &[&str]) -> Action {
    Action::EnumValueToRemove {
        name: "genre".into(),
        value: value.into(),
        former_values: former.iter().map(|value| value.to_string()).collect(),
        places: vec![EnumPlace {
            table: "books".into(),
            column: "genre".into(),
        }],
    }
}

/// The answers when the developer types `typed`, one after the other, and
/// how many questions were asked.
async fn answered(actions: Vec<Action>, typed: &[&str]) -> (Result<Vec<Answer>>, usize) {
    let db = books().await;
    let undone = steps(actions);
    let to_fill = rows_to_fill(&db, &undone).await.unwrap();
    let typed: Vec<String> = typed.iter().map(|value| value.to_string()).collect();
    let asked = Arc::new(Mutex::new(0));
    let counted = asked.clone();
    let ask = move |_: &Question| {
        let mut asked = counted.lock().unwrap();
        *asked += 1;
        typed.get(*asked - 1).cloned()
    };
    let found = answers(&db, &undone, &to_fill, Some(&ask)).await;
    let asked = *asked.lock().unwrap();
    (found, asked)
}

fn given(value: &str) -> Answer {
    Answer::Given(value.into())
}

#[tokio::test]
async fn what_the_rows_need_is_asked_in_order() {
    let (found, asked) = answered(
        vec![pages(false), genre("Conte", &["Roman"])],
        &["5", "Roman"],
    )
    .await;
    assert_eq!(found.unwrap(), [given("5"), given("Roman")]);
    assert_eq!(asked, 2);
}

#[tokio::test]
async fn nothing_is_asked_when_no_row_needs_a_value() {
    let (found, asked) = answered(vec![genre("Essai", &["Roman"])], &[]).await;
    assert_eq!(found.unwrap(), [Answer::NotNeeded]);
    assert_eq!(asked, 0);
}

// The rows given `Essai` need another value when it leaves in its turn.
#[tokio::test]
async fn a_value_given_that_leaves_too_is_asked_for_again() {
    let actions = || {
        vec![
            genre("Conte", &["Roman", "Essai"]),
            genre("Essai", &["Roman"]),
        ]
    };
    let (found, _) = answered(actions(), &["Essai", "Roman"]).await;
    assert_eq!(found.unwrap(), [given("Essai"), given("Roman")]);
    let (found, asked) = answered(actions(), &["Roman"]).await;
    assert_eq!(found.unwrap(), [given("Roman"), Answer::NotNeeded]);
    assert_eq!(asked, 1);
}

// A value the column or the enum doesn't take is no answer, and the
// questions end there.
#[tokio::test]
async fn an_answer_that_does_not_fit_ends_the_questions() {
    for typed in [&["five"][..], &[]] {
        let (found, asked) = answered(vec![pages(false), genre("Conte", &["Roman"])], typed).await;
        assert_eq!(found.unwrap(), [Answer::Missing, Answer::Missing]);
        assert_eq!(asked, 1);
    }
    let (found, _) = answered(vec![genre("Conte", &["Roman"])], &["Poesie"]).await;
    assert_eq!(found.unwrap(), [Answer::Missing]);
}

#[tokio::test]
async fn without_anyone_to_answer_every_value_is_missing() {
    let db = books().await;
    let undone = steps(vec![pages(false), genre("Conte", &["Roman"])]);
    let to_fill = rows_to_fill(&db, &undone).await.unwrap();
    assert_eq!(
        answers(&db, &undone, &to_fill, None).await.unwrap(),
        [Answer::Missing, Answer::Missing]
    );
}

#[tokio::test]
async fn a_unique_column_refuses_a_value_one_of_its_rows_has() {
    let (found, _) = answered(vec![pages(true)], &["5"]).await;
    assert_eq!(found.unwrap(), [given("5")]);

    let refused = answered(vec![pages(true)], &["7"]).await.0.unwrap_err();
    let refusal = refused.downcast_ref::<Refusal>().unwrap();
    assert_eq!(
        refusal.key,
        runique_i18n::keys::cli::migrate::error::DOWN_VALUE_HELD
    );
    assert_eq!(refusal.args, ["7", "books", "pages"]);
}
