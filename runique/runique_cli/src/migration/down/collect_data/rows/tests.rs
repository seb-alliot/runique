use sea_orm::{Database, DatabaseConnection};

use super::*;
use crate::migration::data::column::sample_column;

/// A database where `statements` ran.
pub(in crate::migration::down) async fn database(statements: &[&str]) -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    for statement in statements {
        db.execute_unprepared(statement).await.unwrap();
    }
    db
}

async fn books() -> DatabaseConnection {
    database(&[
        "CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT, genre TEXT)",
        "INSERT INTO books (id, title, genre) VALUES (1, 'Gavroche', 'Roman'), (2, NULL, 'Conte'), (3, NULL, NULL)",
    ])
    .await
}

/// The actions of one migration.
pub(in crate::migration::down) fn steps(actions: Vec<Action>) -> Vec<Undone> {
    actions
        .into_iter()
        .map(|action| Undone {
            migration: "m1".into(),
            action,
        })
        .collect()
}

fn place(table: &str, column: &str) -> EnumPlace {
    EnumPlace {
        table: table.into(),
        column: column.into(),
    }
}

fn to_fill(table: &str, column: &str) -> Action {
    Action::ColumnToFill {
        table: table.into(),
        column: sample_column(column),
    }
}

fn added(table: &str, column: ParsedColumn) -> Action {
    Action::ColumnAdded {
        table: table.into(),
        column,
    }
}

fn nullable(column: &str) -> ParsedColumn {
    ParsedColumn {
        nullable: true,
        ..sample_column(column)
    }
}

fn table_renamed(from: &str, to: &str) -> Action {
    Action::TableRenamed {
        from: from.into(),
        to: to.into(),
    }
}

fn column_renamed(table: &str, from: &str, to: &str) -> Action {
    Action::ColumnRenamed {
        table: table.into(),
        from: from.into(),
        to: to.into(),
    }
}

/// The rows the last of `actions` finds empty, and the place they are in.
async fn empty(actions: Vec<Action>) -> Option<(u64, Option<EnumPlace>)> {
    let undone = steps(actions);
    let found = rows_to_fill(&books().await, &undone).await.unwrap();
    found
        .into_iter()
        .find(|found| found.index + 1 == undone.len())
        .map(|found| (found.rows, found.place))
}

#[tokio::test]
async fn a_column_of_the_database_is_empty_where_it_is_null() {
    assert_eq!(
        empty(vec![to_fill("books", "title")]).await,
        Some((2, Some(place("books", "title"))))
    );
    assert_eq!(empty(vec![to_fill("books", "id")]).await, None);
}

// The names of the migration are those of the moment it runs: the database
// still has the ones given by the migrations after it.
#[tokio::test]
async fn a_column_renamed_before_is_looked_for_under_its_present_name() {
    let actions = vec![
        column_renamed("books", "title", "name"),
        table_renamed("books", "shelf"),
        table_renamed("other", "books"),
        to_fill("shelf", "name"),
    ];
    assert_eq!(
        empty(actions).await,
        Some((2, Some(place("books", "title"))))
    );
}

// Not there yet: every row of its table needs the value, the table being
// looked for under its present name.
#[tokio::test]
async fn a_column_brought_back_is_empty_in_every_row() {
    let actions = vec![
        table_renamed("books", "shelf"),
        added("shelf", nullable("pages")),
        to_fill("shelf", "pages"),
    ];
    assert_eq!(empty(actions).await, Some((3, None)));
}

#[tokio::test]
async fn nothing_is_empty_in_a_table_or_a_column_the_run_fills() {
    let with_default = ParsedColumn {
        default_value: Some("\"x\"".into()),
        ..nullable("pages")
    };
    for before in [
        Action::TableCreated {
            table: "books".into(),
        },
        Action::ColumnRequired {
            table: "books".into(),
            column: "title".into(),
        },
        Action::EmptyRowsFilled {
            table: "books".into(),
            column: "title".into(),
            value: None,
        },
    ] {
        assert_eq!(
            empty(vec![before.clone(), to_fill("books", "title")]).await,
            None,
            "{before:?}"
        );
    }
    assert_eq!(
        empty(vec![
            added("books", with_default),
            to_fill("books", "pages")
        ])
        .await,
        None
    );
    assert_eq!(
        empty(vec![
            Action::TableCreated {
                table: "notes".into()
            },
            added("notes", nullable("pages")),
            to_fill("notes", "pages"),
        ])
        .await,
        None
    );
}

/// Whether a row of `books.genre` holds `value` after `actions`, answered
/// with `answers`.
async fn held(actions: Vec<Action>, answers: &[Answer], value: &str) -> bool {
    let undone = steps(actions);
    rows_hold(
        &books().await,
        &undone,
        answers,
        "genre",
        value,
        &place("books", "genre"),
    )
    .await
    .unwrap()
}

fn value_renamed(from: &str, to: &str) -> Action {
    Action::EnumValueRenamed {
        name: "genre".into(),
        from: from.into(),
        to: to.into(),
        places: vec![place("books", "genre")],
    }
}

#[tokio::test]
async fn a_value_is_held_by_the_rows_of_the_database() {
    assert!(held(Vec::new(), &[], "Conte").await);
    assert!(!held(Vec::new(), &[], "Essai").await);
}

// `Conte` takes the name `Tale` back, then is taken out under it: no row is
// on `Conte` any more.
#[tokio::test]
async fn a_renamed_value_is_looked_for_under_its_present_name() {
    let one = [Answer::NotNeeded];
    assert!(held(vec![value_renamed("Conte", "Tale")], &one, "Tale").await);
    assert!(!held(vec![value_renamed("Conte", "Tale")], &one, "Conte").await);
}

#[tokio::test]
async fn an_enum_renamed_before_is_the_same_one() {
    let mut renamed = value_renamed("Conte", "Tale");
    if let Action::EnumValueRenamed { name, places, .. } = &mut renamed {
        *name = "kind".into();
        places.clear();
    }
    let actions = vec![
        renamed,
        Action::EnumTypeRenamed {
            from: "kind".into(),
            to: "genre".into(),
        },
    ];
    let two = [Answer::NotNeeded, Answer::NotNeeded];
    assert!(held(actions, &two, "Tale").await);
}

// The rows of a value taken out before are on the one they were given.
#[tokio::test]
async fn the_rows_follow_the_answers_given_before() {
    let removed = || {
        vec![Action::EnumValueToRemove {
            name: "genre".into(),
            value: "Conte".into(),
            former_values: vec!["Roman".into(), "Essai".into()],
            places: vec![place("books", "genre")],
        }]
    };
    let essai = [Answer::Given("Essai".into())];
    assert!(held(removed(), &essai, "Essai").await);
    assert!(!held(removed(), &essai, "Conte").await);

    let filled = || vec![to_fill("books", "genre")];
    assert!(held(filled(), &essai, "Essai").await);
    assert!(!held(filled(), &[Answer::NotNeeded], "Essai").await);
}

// A column that comes back holds its default, or nothing; the empty rows of
// one made required hold its default.
#[tokio::test]
async fn the_default_of_a_column_is_held_by_its_rows() {
    let back = |default: Option<&str>| {
        vec![added(
            "books",
            ParsedColumn {
                default_value: default.map(str::to_string),
                ..nullable("genre")
            },
        )]
    };
    let one = [Answer::NotNeeded];
    assert!(held(back(Some("\"Essai\"")), &one, "Essai").await);
    assert!(!held(back(Some("\"Essai\"")), &one, "Conte").await);
    assert!(!held(back(None), &one, "Conte").await);

    let filled = vec![Action::EmptyRowsFilled {
        table: "books".into(),
        column: "genre".into(),
        value: Some("Essai".into()),
    }];
    assert!(held(filled, &one, "Essai").await);
}
