use runique_i18n::{keys::cli::migrate::error, t, tf};
use sea_orm::DbErr;

use super::{definition::Tables, names::Names, statement::Read};

/// What became of a migration that failed.
#[derive(Debug, PartialEq)]
pub(crate) enum Told {
    /// It had changed no table: its own error says it all.
    Nothing,
    /// It ran a statement Runique can't follow: nothing was undone.
    NotFollowed(Option<String>),
    /// The tables could not be read again.
    NotRead(String),
    Undone {
        /// The rows that are gone or changed: `books`, `books.title`.
        rows: Vec<String>,
        /// The tables that are not as they were, and why.
        different: Vec<String>,
        failed: Vec<String>,
    },
}

/// `error`, with what became of the migration it stopped.
pub(super) fn with_what_was_undone(failure: DbErr, told: &Told) -> DbErr {
    // The line starts with the kind of the error: it is said once.
    let mut lines = vec![match &failure {
        DbErr::Custom(message) => message.clone(),
        other => other.to_string(),
    }];
    match told {
        Told::Nothing => return failure,
        Told::NotFollowed(statement) => lines.push(match statement {
            Some(statement) => tf(error::MYSQL_NOT_UNDONE, &[statement]),
            None => t(error::MYSQL_NOT_SEEN).to_string(),
        }),
        Told::NotRead(reason) => lines.push(tf(error::MYSQL_NOT_READ, &[reason])),
        Told::Undone {
            rows,
            different,
            failed,
        } => {
            lines.push(if different.is_empty() {
                t(error::MYSQL_UNDONE).to_string()
            } else {
                tf(
                    error::MYSQL_DIFFERENT,
                    &[different.join(", "), failed.join("\n  ")],
                )
            });
            if !rows.is_empty() {
                lines.push(tf(error::MYSQL_ROWS_NOT_BACK, &[rows.join(", ")]));
            }
        }
    }
    DbErr::Custom(lines.join("\n"))
}

/// What the migration did to the rows that were there before it: a table or
/// a column dropped, a table written in. A change of the type of a column is
/// not among them: MySQL refuses a value the type can't take.
pub(super) fn rows_not_given_back(
    before: &Tables,
    names: &Names,
    statements: &[Read],
) -> Vec<String> {
    let mut rows = Vec::new();
    for (table, definition) in before {
        let Some(followed) = names.now(table) else {
            rows.push(table.clone());
            continue;
        };
        for (column, _) in &definition.columns {
            if followed.column_now(column).is_none() {
                rows.push(format!("{table}.{column}"));
            }
        }
    }
    let mut then = Names::of(before);
    for statement in statements {
        if let Read::Rows(written) = statement
            && let Some(before) = then.named(written).and_then(|table| table.before.clone())
            && !rows.contains(&before)
        {
            rows.push(before);
        }
        if then.follow(statement).is_none() {
            break;
        }
    }
    rows
}
