use dialoguer::{Select, theme::ColorfulTheme};
use runique_i18n::{t, tf};

use super::{Question, answers::not_unique};
use crate::migration::utils::treat::destructive::validate::value_of;

/// Asks `question` in the terminal. `None` when the developer stops there.
pub(in crate::migration::down) fn ask_in_terminal(question: &Question) -> Option<String> {
    use runique_i18n::keys::cli::{makemigrations, migrate::label};
    let stop = t(label::DOWN_STOP);
    match question {
        Question::Column {
            table,
            column,
            rows,
        } => value_of(
            &tf(
                label::DOWN_REQUIRED_COLUMN,
                &[*table, column.name.as_str(), &rows.to_string()],
            ),
            &not_unique(column),
            [&t(makemigrations::label::GIVE_VALUE_TO_EMPTY), &stop],
        ),
        Question::EnumValue {
            name,
            value,
            former_values,
        } => {
            let mut choices: Vec<&str> = former_values.iter().map(String::as_str).collect();
            choices.push(&stop);
            let chosen = Select::with_theme(&ColorfulTheme::default())
                .with_prompt(tf(label::DOWN_ENUM_VALUE, &[name, value]))
                .items(&choices)
                .default(0)
                .interact()
                .ok()?;
            former_values.get(chosen).cloned()
        }
    }
}
