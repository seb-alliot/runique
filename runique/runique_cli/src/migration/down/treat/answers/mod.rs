//! `migration down` 2.1: the value each group of rows takes, asked in the
//! order the migrations are rolled back.
use anyhow::Result;
use sea_orm::ConnectionTrait;

use crate::{
    migration::{
        data::column::create::one_value,
        down::collect_data::{Action, RowsToFill, Undone, hold_text, rows_hold},
        types::ParsedColumn,
        utils::has_rows,
    },
    utils::Refusal,
};

/// What is asked of the developer.
#[derive(Debug, PartialEq)]
pub(in crate::migration::down) enum Question<'a> {
    /// What the `rows` empty rows of `column` take.
    Column {
        table: &'a str,
        column: &'a ParsedColumn,
        rows: u64,
    },
    /// What the rows on `value` take, one of `former_values`.
    EnumValue {
        name: &'a str,
        value: &'a str,
        former_values: &'a [String],
    },
}

/// Gives the answer to a question, `None` when the developer stops there.
pub(in crate::migration::down) type AskValue = dyn Fn(&Question) -> Option<String> + Send + Sync;

/// What is known of the value an action needs.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::migration::down) enum Answer {
    /// No row needs one.
    NotNeeded,
    Given(String),
    Missing,
}

impl Answer {
    /// Whether rows took `value`.
    pub(in crate::migration::down) fn is(&self, value: &str) -> bool {
        matches!(self, Self::Given(given) if given == value)
    }

    fn of(typed: Option<String>) -> Self {
        typed.map_or(Self::Missing, Self::Given)
    }
}

/// One answer for each action of `undone`. Without `ask`, what is needed is
/// missing. The first question left without an answer ends the questions.
pub(in crate::migration::down) async fn answers(
    db: &impl ConnectionTrait,
    undone: &[Undone],
    to_fill: &[RowsToFill],
    ask: Option<&AskValue>,
) -> Result<Vec<Answer>> {
    let mut answers: Vec<Answer> = Vec::new();
    let mut stopped = ask.is_none();
    for (index, step) in undone.iter().enumerate() {
        let question = match &step.action {
            Action::ColumnToFill { table, column } => to_fill
                .iter()
                .find(|found| found.index == index)
                .map(|found| Question::Column {
                    table,
                    column,
                    rows: found.rows,
                }),
            Action::EnumValueToRemove {
                name,
                value,
                former_values,
                places,
            } => {
                let mut held = false;
                for place in places {
                    held = held || rows_hold(db, undone, &answers, name, value, place).await?;
                }
                held.then_some(Question::EnumValue {
                    name,
                    value,
                    former_values,
                })
            }
            _ => None,
        };
        let answer = match (question, ask) {
            (None, _) => Answer::NotNeeded,
            (Some(question), Some(ask)) if !stopped => {
                Answer::of(ask(&question).filter(|typed| takes(&question, typed)))
            }
            (Some(_), _) => Answer::Missing,
        };
        stopped |= answer == Answer::Missing;
        if let (Answer::Given(value), Action::ColumnToFill { table, column }) =
            (&answer, &step.action)
            && column.unique
        {
            refuse_held(db, to_fill, index, (table, column), value).await?;
        }
        answers.push(answer);
    }
    Ok(answers)
}

/// Whether `typed` answers `question`.
fn takes(question: &Question, typed: &str) -> bool {
    match question {
        Question::Column { column, .. } => one_value(&not_unique(column), typed).is_some(),
        Question::EnumValue { former_values, .. } => {
            former_values.iter().any(|value| value == typed)
        }
    }
}

/// `column` for a single row, which shares its value with no other.
pub(in crate::migration::down) fn not_unique(column: &ParsedColumn) -> ParsedColumn {
    ParsedColumn {
        unique: false,
        ..column.clone()
    }
}

/// A unique column takes no value one of its rows already has.
async fn refuse_held(
    db: &impl ConnectionTrait,
    to_fill: &[RowsToFill],
    index: usize,
    (table, column): (&str, &ParsedColumn),
    value: &str,
) -> Result<()> {
    let Some(place) = to_fill
        .iter()
        .find(|found| found.index == index)
        .and_then(|found| found.place.as_ref())
    else {
        return Ok(());
    };
    let held = hold_text(db.get_database_backend(), &place.column, value);
    if has_rows(db, &place.table, held).await? {
        return Err(Refusal::new(
            runique_i18n::keys::cli::migrate::error::DOWN_VALUE_HELD,
            [value, table, column.name.as_str()],
        )
        .about_table(table)
        .into());
    }
    Ok(())
}

#[cfg(all(test, feature = "sqlite"))]
mod tests;
