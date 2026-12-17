use std::io::IsTerminal;

use dialoguer::{Input, Select, theme::ColorfulTheme};
use runique_i18n::{t, tf};

use crate::migration::{
    data::column::create::{expected, one_value, takes_one_value},
    types::ParsedColumn,
    utils::treat::destructive::treat::DestructiveItem,
};

/// What the developer answers about one table.
pub(crate) enum Answer {
    /// The table is set aside for this run.
    SetAside,
    /// Its changes go on; with, by name, the value typed for each required
    /// column added without a default.
    LetThrough(Vec<(String, String)>),
}

/// A "yes" that types no value, or a "no".
#[cfg(test)]
impl From<bool> for Answer {
    fn from(yes: bool) -> Self {
        if yes {
            Self::LetThrough(Vec::new())
        } else {
            Self::SetAside
        }
    }
}

/// Asks about one table, given its destructive elements.
pub(crate) type Ask = Box<dyn Fn(&str, &[DestructiveItem]) -> Answer + Send + Sync>;

/// Who answers the question per table.
pub(crate) enum Console {
    /// No one: a run with destructive elements stops, unless `--force`.
    None,
    /// The developer in the terminal, or the answers a test gives.
    Ask(Ask),
}

impl Console {
    /// The terminal the command runs in; none when its input or its output
    /// is redirected (a CI, a script).
    pub(crate) fn terminal() -> Self {
        if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
            Self::Ask(Box::new(ask_in_terminal))
        } else {
            Self::None
        }
    }
}

/// Asks about `table`: first its destructive elements, listed, then each
/// required column added without a default. Anything but a "yes" or a value,
/// a question left (Esc) included, sets the table aside. So does a column
/// that can't be given one value for every row: no question is asked then.
fn ask_in_terminal(table: &str, items: &[DestructiveItem]) -> Answer {
    use runique_i18n::keys::cli::makemigrations::info;
    let mut required = Vec::new();
    let mut lost = Vec::new();
    for item in items {
        match item {
            DestructiveItem::AddRequired { column, .. } => required.push(column.as_ref()),
            _ => lost.push(item),
        }
    }

    if let Some(column) = required.iter().find(|column| !takes_one_value(column)) {
        eprintln!("\n{}", tf(info::NO_COMMON_VALUE, &[table, &column.name]));
        return Answer::SetAside;
    }
    if !lost.is_empty() && !lost_accepted(table, &lost) {
        return Answer::SetAside;
    }
    let mut values = Vec::new();
    for column in required {
        let Some(value) = value_of(table, column) else {
            return Answer::SetAside;
        };
        values.push((column.name.clone(), value));
    }
    Answer::LetThrough(values)
}

/// Lists what `table` would lose, then asks whether to go on.
fn lost_accepted(table: &str, lost: &[&DestructiveItem]) -> bool {
    use runique_i18n::keys::cli::makemigrations::{info, label};
    eprintln!("\n{}", tf(info::DESTRUCTIVE_TABLE, &[table]));
    for item in lost {
        eprintln!("{item}");
    }
    let choices = [
        t(label::ANSWER_YES).to_string(),
        t(label::ANSWER_NO).to_string(),
    ];
    matches!(
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt(t(label::DESTRUCTIVE_APPLY))
            .items(&choices)
            .default(1)
            .interact(),
        Ok(0)
    )
}

/// Asks for the value the rows of `table` take in its new `column`, again
/// until the column takes it; `None` when the table is set aside.
fn value_of(table: &str, column: &ParsedColumn) -> Option<String> {
    use runique_i18n::keys::cli::makemigrations::{error, label};
    let theme = ColorfulTheme::default();
    let choices = [
        t(label::GIVE_VALUE).to_string(),
        t(label::SET_ASIDE).to_string(),
    ];
    let choice = Select::with_theme(&theme)
        .with_prompt(tf(label::REQUIRED_COLUMN, &[table, &column.name]))
        .items(&choices)
        .default(0)
        .interact();
    if !matches!(choice, Ok(0)) {
        return None;
    }
    Input::<String>::with_theme(&theme)
        .with_prompt(tf(label::COLUMN_VALUE, &[&column.name, &expected(column)]))
        .allow_empty(true)
        .validate_with(|typed: &String| match one_value(column, typed) {
            Some(_) => Ok(()),
            None => Err(tf(error::VALUE_NOT_TAKEN, &[typed, &expected(column)])),
        })
        .interact_text()
        .ok()
}
